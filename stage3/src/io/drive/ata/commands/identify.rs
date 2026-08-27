use core::fmt::Display;

use crate::{
    inb, inw,
    io::{
        drive::ata::{
            commands::{AtaCommandError, AtaCommandResult},
            controller::AtaController,
            drive::AtaDrive,
            poll::{poll_bsy, poll_drq},
        },
        serial::SerialWriter,
    },
    outb,
};

use super::AtaCommand;

pub struct AtaCommandIdentify(pub AtaDrive);

#[derive_const(PartialEq, Eq)]
#[derive(Clone, Copy)]
pub enum AtaCommandIdentifyError {
    /// No drive was found.
    ///
    /// This is determined by the IDENTIFY command providing `0x00` in
    /// the offset `0x07` port.
    NoDrivePresent,

    /// The drive supports an unimplemented standard, as defined by
    /// [AtaDriveStandard].
    ///
    /// The enum contains which drive standard the device follows,
    /// if any.
    UnimplementedDeviceStandard(AtaDriveStandard),

    /// The drive is not a valid ATA device.
    ///
    /// This is determined by the ERR bit being set after waiting for
    /// BSY to clear from an IDENTIFY call.
    InvalidAtaDevice,

    /// An ambiguous failure occurred while calling the IDENTIFY command.
    ///
    /// This is determined by the ERR bit being set while polling for the
    /// DRQ bit to be cleared.
    IdentifyFailure,

    /// Malformed result data from the IDENTIFY command.
    ///
    /// This is determined by the data read from the 256-word IDENTIFY buffer
    /// being malformed, with that being differing from what the
    /// [read function](AtaDrive::read) expects.
    MalformedData,
}

#[derive_const(PartialEq, Eq)]
#[derive(Clone, Copy)]
pub enum AtaDriveStandard {
    /// The drive is an ATAPI device.
    AtaPi,

    /// The drive is a legacy/Parallel ATA (PATA) device.
    Pata,

    /// The drive is a Serial ATA (SATA) device.
    Sata,

    /// The drive standard is unknown.
    ///
    /// The enum contains the device signature that is
    /// unrecognisable, if any.
    Unknown(u16),
}

impl AtaCommand for AtaCommandIdentify {
    const PORT: u16 = 0x06;

    type Params = ();

    fn execute(controller: &mut AtaController, _: Self::Params) -> AtaCommandResult<Self> {
        // zero all applicable ports to make the result unambiguous
        let base = controller.ports.base;
        outb!(base + 2, 0x00u8); // sector count
        outb!(base + 3, 0x00u8); // LBA low
        outb!(base + 4, 0x00u8); // LBA mid
        outb!(base + 5, 0x00u8); // LBA high

        // send the IDENTIFY command
        outb!(base + 7, 0xECu8);

        let mut writer = SerialWriter;

        // validate the result of the command
        let status = inb!(base + 7);
        // if status == 0, there is no drive on this channel
        if status == 0x00 {
            return Err(AtaCommandIdentifyError::NoDrivePresent.into());
        }

        // poll for BSY clear
        let status = poll_bsy(controller.ports.base)?;

        // check if the ERR bit is set
        if status & 0x01 != 0 {
            // not a valid ATA device...
            return Err(AtaCommandIdentifyError::InvalidAtaDevice.into());
        }

        // check what type of drive this is from the signature
        let middle = inb!(base + 4); // LBA mid
        let high = inb!(base + 5); // LBA high
        let signature = u16::from_be_bytes([middle, high]);

        match signature {
            0x14EB => Err(AtaCommandIdentifyError::UnimplementedDeviceStandard(
                AtaDriveStandard::AtaPi,
            )),
            0x3CC3 => Err(AtaCommandIdentifyError::UnimplementedDeviceStandard(
                AtaDriveStandard::Sata,
            )),
            0x0000 => Ok(()),
            _ => Err(AtaCommandIdentifyError::UnimplementedDeviceStandard(
                AtaDriveStandard::Unknown(signature),
            )),
        }?;

        // poll for DRQ set OR ERR set
        let status = poll_drq(controller.ports.base)?;

        // check if the ERR bit is set
        if status & 0x01 != 0 {
            // something happened
            return Err(AtaCommandIdentifyError::IdentifyFailure.into());
        }

        // read the 256-word block (512 bytes) from the result port
        // this is an array of u8s instead to make it compatible with our scanner
        let mut data: [u8; 512] = [0u8; 512];
        for i in 0..256 {
            let i = i * 2; // multiply by 2 because our array is in bytes
            let res = inw!(base).to_le_bytes(); // read from the IO port
            data[i] = res[0]; // set index i (word * 2) to byte 1 of our response
            data[i + 1] = res[1]; // set index i + 1 (word * 2 + 1) to byte 2 of our response
        }

        // construct a new drive based on the data we just gathered!
        // this read function will scan the data for us and construct an instance from it.
        // None will be returned if something goes wrong; we can just map that into an error + propagate
        let drive = AtaDrive::read(data).ok_or(AtaCommandIdentifyError::MalformedData)?;

        Ok(AtaCommandIdentify(drive))
    }
}

const impl From<AtaCommandIdentifyError> for AtaCommandError {
    fn from(value: AtaCommandIdentifyError) -> Self {
        Self::Identify(value)
    }
}

impl Display for AtaCommandIdentifyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::IdentifyFailure => write!(
                f,
                "[ATA] An error occurred whilst issuing the IDENTIFY command\n"
            ),
            Self::InvalidAtaDevice => {
                write!(f, "[ATA] The device selected is not a valid ATA drive.\n")
            }
            Self::MalformedData => write!(
                f,
                "[ATA] The data provided by the IDENTIFY command was malformed, or othewise not what we expected.\n"
            ),
            Self::NoDrivePresent => write!(f, "[ATA] No device is present at this location.\n"),
            Self::UnimplementedDeviceStandard(s) => write!(
                f,
                "[ATA] An unrecognised device standard is implemented by this device: {s}\n"
            ),
        }
    }
}

const impl Default for AtaDriveStandard {
    fn default() -> Self {
        Self::Unknown(0)
    }
}

impl Display for AtaDriveStandard {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::AtaPi => write!(f, "ATAPI"),
            Self::Pata => write!(f, "PATA"),
            Self::Sata => write!(f, "SATA"),
            Self::Unknown(u) => write!(f, "Unknown '{u}'"),
        }
    }
}
