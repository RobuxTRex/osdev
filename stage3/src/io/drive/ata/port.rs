use core::fmt::Display;

use crate::io::serial::{convert_hex, write_hex};

pub const ATA_PRIMARY_BASE: u16 = 0x1F0;
pub const ATA_PRIMARY_CONTROL: u16 = 0x3F6;
pub const ATA_SECONDARY_BASE: u16 = 0x170;
pub const ATA_SECONDARY_CONTROL: u16 = 0x376;

/// The base and control I/O ports used to access a drive.
#[derive(Clone, Copy)]
pub struct AtaDrivePorts {
    /// The base port used to address this drive.
    pub base: u16,

    /// The control port used to address this drive.
    pub control: u16,
}

const impl AtaDrivePorts {
    /// Constructs an [AtaDrivePorts] with the PIO legacy values depending
    /// on whether it is a `primary` or `secondary` drive on the controller.
    pub fn default(primary: bool) -> Self {
        if primary {
            Self {
                base: ATA_PRIMARY_BASE,
                control: ATA_PRIMARY_CONTROL,
            }
        } else {
            Self {
                base: ATA_SECONDARY_BASE,
                control: ATA_SECONDARY_CONTROL,
            }
        }
    }
}

impl Display for AtaDrivePorts {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let base = convert_hex(self.base);
        let control = convert_hex(self.control);
        write!(f, "B/C {base}/{control}")
    }
}
