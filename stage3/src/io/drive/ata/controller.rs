use core::fmt::{Display, Write};

use crate::io::{
    drive::ata::{
        commands::{AtaCommand, AtaCommandDriveSelect, AtaCommandIdentify, AtaCommandReset},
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
#[derive(Clone, Copy)]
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
#[derive(Clone, Copy)]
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
    pub fn new(ports: AtaDrivePorts) -> Self {
        let mut controller = Self {
            drives: [None; 2],
            ports,
            active: AtaDriveKind::Master,
        };

        let mut writer = SerialWriter;

        // Software reset controller
        let _ = AtaCommandReset::execute(&mut controller, ());

        // query both drives
        for i in (0..2).rev() {
            let kind = AtaDriveKind::try_from(i).unwrap();
            let _ = AtaCommandDriveSelect::execute(&mut controller, kind); // infalliable
            let _ = write!(
                writer,
                "[ATA] Attempting to query the '{}' drive on an ATA controller.\n",
                kind
            );

            let result = match AtaCommandIdentify::execute(&mut controller, ()) {
                Ok(r) => r,
                Err(e) => {
                    let _ = write!(
                        writer,
                        "[ATA] An error occurred while attempting to query the '{kind}' drive on an ATA controller:\n{e}"
                    );
                    continue;
                }
            };

            controller.drives[i as usize] = Some(result.0);

            let _ = write!(
                writer,
                "[ATA] Successfully queried the '{}' drive on an ATA controller!\n",
                kind
            );

            let _ = write!(writer, "[ATA] Drive dump: {}", result.0);
        }

        // drive should be Master at this stage

        controller
    }

    /// Executes the `DRIVE SELECT` command for this controller.
    ///
    /// This will not execute the command *if* the target drive is
    /// equivalent to the drive already selected.
    pub fn drive_select(&mut self, drive: AtaDriveKind) {
        // if the drive is equivalent to the currently selected drive, then
        // return and do nothing
        if drive == self.active {
            return;
        }

        // update the active drive
        let _ = AtaCommandDriveSelect::execute(self, drive); // send command to the ATA controller
        self.active = drive; // update the active drive locally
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
