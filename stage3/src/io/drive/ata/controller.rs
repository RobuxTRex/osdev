use core::fmt::{Display, Write};

use crate::io::{
    drive::ata::{
        addressing::AtaDriveLbaAddress,
        commands::{
            AtaCommand, AtaCommandDriveSelect, AtaCommandError, AtaCommandIdentify, AtaCommandRead,
            AtaCommandReadParams, AtaCommandReset, AtaCommandResult,
        },
        drive::AtaDrive,
        port::AtaDrivePorts,
    },
    serial::SerialWriter,
};

/// Represents an ATA controller.
///
/// This is discovered through PCI, where an IDE controller contains both a
/// primary and secondary ATA controller. Each ATA controller can then contain
/// two drives, meaning every IDE controller can provide an interface to up to
/// four drives.
///
/// Only one drive may be active at a time on an ATA controller.
#[derive(Clone, Copy, Debug)]
pub struct AtaController {
    /// The drives present on this controller.
    ///
    /// No amount of drives are guaranteed to be present, as a controller may
    /// fullfil both potential drives, one, or neither.
    pub drives: [Option<AtaDrive>; 2],

    /// Determines which I/O ports to target against in order
    /// to interface with this [AtaController].
    pub ports: AtaDrivePorts,

    /// Whether the `Master` or `Slave` drive is currently active on this
    /// controller.
    ///
    /// This is primarily used to cache the result of a `DRIVE SELECT` command,
    /// reducing wasted CPU cycles by preventing a redundant call if the required
    /// drive is already selected.
    pub active: AtaDriveKind,
}

/// The currently selected drive kind on an [AtaController].
///
/// ATA controllers may only have one of two drives active at one time,
/// with their names being conventially [Master](AtaDriveKind::Master) and
/// [Slave](AtaDriveKind::Slave) respectively.
#[derive_const(Default, PartialEq, Eq)]
#[derive(Clone, Copy, Debug)]
pub enum AtaDriveKind {
    #[default]
    Master = 0x00,

    Slave = 0x01,
}

const impl AtaController {
    /// Default values for the [AtaController], dependent on whether it is
    /// a primary or secondary ATA controller within the IDE controller.
    pub fn default(primary: bool) -> Self {
        Self {
            drives: [None; 2],
            ports: AtaDrivePorts::default(primary),
            active: AtaDriveKind::Master,
        }
    }
}

impl AtaController {
    /// Constructs a new [AtaController].
    ///
    /// This function guarantees the provided ATA controller is at a standardised
    /// state:
    /// - The active drive is set to the [Master](AtaDriveKind::Master).
    pub unsafe fn new(ports: AtaDrivePorts) -> Self {
        let mut controller = Self {
            drives: [None; 2],
            ports,
            active: AtaDriveKind::Master,
        };

        // Software reset controller
        let _ = unsafe { AtaCommandReset::execute(&mut controller, ()) };

        // IDENTIFY command on both drives
        // this leaves the active drive kind as master
        unsafe {
            controller.identify();
        }

        controller
    }

    /// Executes the `DRIVE SELECT` command for this controller.
    ///
    /// This will not execute the command *if* the target drive is
    /// equivalent to the drive already selected.
    pub unsafe fn drive_select(&mut self, drive: AtaDriveKind) {
        // if the drive is equivalent to the currently selected drive, then
        // return and do nothing
        if drive == self.active {
            return;
        }

        // update the active drive
        let _ = unsafe { AtaCommandDriveSelect::execute(self, drive) }; // send command to the ATA controller
        self.active = drive; // update the active drive locally
    }

    /// Executes the `IDENTIFY` command for each drive on this controller.
    ///
    /// This will supply the `drives` field upon completion.
    /// The currently selected drive will be changed to [Master](AtaDriveKind::Master).
    // TODO(sulphur): clean this up
    pub unsafe fn identify(&mut self) {
        let mut writer = SerialWriter;

        // execute for the slave drive first
        // we are identifying in reverse order to leave the master drive selected
        unsafe {
            self.drive_select(AtaDriveKind::Slave);
        };
        let slave = match unsafe { AtaCommandIdentify::execute(self, ()) } {
            Ok(d) => Some(d.0),
            Err(e) => {
                let _ = writeln!(writer, "[ATA] Unable to identify drive: {}", e);
                None
            }
        };

        // execute for the slave drive next
        unsafe {
            self.drive_select(AtaDriveKind::Master);
        };
        let master = match unsafe { AtaCommandIdentify::execute(self, ()) } {
            Ok(d) => Some(d.0),
            Err(e) => {
                let _ = writeln!(writer, "[ATA] Unable to identify drive: {}", e);
                None
            }
        };

        // set the drives in the controller
        self.drives = [master, slave];
    }

    /// Executes the `READ` command for a specific drive on this controller.
    ///
    /// This writes the result to a specified memory address, `address`.
    pub unsafe fn read(
        &mut self,
        drive: AtaDriveKind,
        address: AtaDriveLbaAddress,
        result: *mut u16,
        amount: u8,
    ) -> AtaCommandResult<AtaCommandRead> {
        // select drive
        unsafe { self.drive_select(drive) };

        // retrieve the selected drive
        let selected = self.map(drive).ok_or(AtaCommandError::NoDrivePresent)?;

        // construct read params
        let params = AtaCommandReadParams {
            address,
            geometry: selected.geometry,
            data: result,
            amount,
        };

        // execute command and return result
        unsafe { AtaCommandRead::execute(self, params) }
    }

    /// Executes the `READ` command for a specific drive on this controller.
    ///
    /// This writes the first `N` bytes of the result to a stack-allocated `u8` buffer
    /// (of size `N`), initially writing the sector size in bytes to the scrap memory
    /// address provided.
    ///
    /// Note that, in the case that `read` > `N` is satisfied, the result will
    /// be truncated to `N`. However the bytes written to `scrap` will *not*.
    /// On the other hand, if the opposite is true (`N` > `read`), the remaining
    /// bytes will be supplied as `0`.
    ///
    /// # Safety
    /// This method will cause UB when the provided scrap buffer is sufficient in length
    /// to contain the read result of this method. This means that, if `sector_size`
    /// \> `buf_len` (in bytes), the memory range will be overrun (this method does not
    /// against protect this), and may overwrite allocated memory.
    ///
    /// The buffer written to `scrap` may be discarded.
    pub unsafe fn read_buffer<const N: usize>(
        &mut self,
        drive: AtaDriveKind,
        address: AtaDriveLbaAddress,
        scrap: *mut u16,
        amount: u8,
    ) -> AtaCommandResult<[u8; N]> {
        // reads the bytes to the scrap address, returning the number of *words* read
        // (and subsequently written).
        let raw_read = unsafe { self.read(drive, address, scrap, amount)? };
        let read = N.min(raw_read.0 * 2); // whichever is smaller: N or the read bytes (words * 2)

        // construct buffer
        let mut buf = [0u8; N];

        // read from scrap address into buffer
        unsafe {
            let raw_buf = core::slice::from_raw_parts(scrap.cast::<u8>(), read);
            // allocate because the buffer is discarded immediately after
            // if this is not desired then `read` should be called instead.
            buf.copy_from_slice(raw_buf);
        }

        Ok(buf)
    }

    /// Maps an [AtaDriveKind] to the appropriate drive on this controller,
    /// if any.
    fn map(&self, drive: AtaDriveKind) -> Option<AtaDrive> {
        self.drives[drive as usize]
    }
}

const impl TryFrom<u8> for AtaDriveKind {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x00 => Ok(Self::Master),
            0x01 => Ok(Self::Slave),
            _ => Err(()),
        }
    }
}

impl Display for AtaDriveKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Master => write!(f, "Master"),
            Self::Slave => write!(f, "Slave"),
        }
    }
}
