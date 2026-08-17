use core::fmt::Display;

use crate::scanner::ScannerRead;

/// Enum that declares the source of the memory mapping from stage 2.
#[repr(C)]
pub enum MMapSource {
    /// The INT 15h, AX=E820h interrupt was used for memory mapping.
    ///
    /// This is the most reliable option, present on all modern systems
    /// and explicitly declares unsafe/unusuable regions.
    IntE820h,

    /// The INT 15h, AX=E801h interrupt was used for memory mapping.
    ///
    /// This is a more unreliable option, but is present on older systems.
    ///
    /// Unfortunately, this interrupt does not properly declare unusable
    /// regions and therefore usage is on a best-effort basis for older
    /// systems.
    IntE801h,

    /// The INT 15h, AH=88h interrupt was used for memory mapping.
    ///
    /// This is an extremely unreliable option and is only used in extreme
    /// cases on highly legacy systems.
    ///
    /// Any mapping above 15-64MB, depending on the BIOS implementation,
    /// should be deemed unreliable, and, therefore, no memory above 16MB
    /// is addressable.
    Int88h,
}

impl ScannerRead for MMapSource {
    const SIZE: usize = 1;

    fn from_sized_le(bytes: [u8; Self::SIZE]) -> Self {
        let val = u8::from_sized_le(bytes);
        Self::from(val)
    }
}

impl From<u8> for MMapSource {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::IntE820h,
            0x01 => Self::IntE801h,
            0x02 => Self::Int88h,
            _ => panic!("expected valid MMapSource identifier, found {}", value),
        }
    }
}

impl Display for MMapSource {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::IntE820h => f.write_str("INT 15h, AX=E820h"),
            Self::IntE801h => f.write_str("INT 15h, AX=E801h"),
            Self::Int88h => f.write_str("INT 15h, AH=88h"),
        }
    }
}
