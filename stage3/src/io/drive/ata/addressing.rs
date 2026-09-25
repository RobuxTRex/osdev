use core::cmp::min;

use crate::{io::drive::ata::drive::AtaDriveGeometryChs, scanner::ScannerRead};

/// The CHS value wrriten by modern formatting tools whereby the LBA exceeds
/// the CHS limit.
pub const OVERLOADED_CHS: AtaDriveChsAddress = AtaDriveChsAddress::new(1023, 254, 63);

/// The CHS value wrriten to the protective MBR as required by Intel's EFI
/// specification.
pub const PROTECTIVE_CHS: AtaDriveChsAddress = AtaDriveChsAddress::new(1023, 255, 63);

/// The assumed heads per cylinder index for any given ATA drive.
const HPC_INDEX: u32 = 16;
/// The maximum LBA value allowed. (`1008 * 65535`)
const LBA_MAX: u32 = 66_059_280;

/// Addressing mode of an ATA drive.
#[derive_const(PartialEq, Eq)]
#[derive(Clone, Copy, Debug)]
pub enum AtaDriveAddressingMode {
    /// The drive supports up to legacy CHS addressing.
    Chs,

    /// The drive supports up to LBA28/48 addresing.
    Lba,
}

/// Address to a sector on an ATA drive.
#[derive_const(PartialEq, Eq)]
#[derive(Clone, Copy, Debug)]
pub enum AtaDriveAddress {
    Chs(AtaDriveChsAddress),
    Lba(AtaDriveLbaAddress),
}

/// CHS address of a sector.
#[derive_const(PartialEq, Eq)]
#[derive(Clone, Copy, Debug)]
pub struct AtaDriveChsAddress {
    /// Cylinder the sector is present in.
    ///
    /// This field has no universal maximum value, however MBR partitions
    /// have a max cylinder index of 1023, which will be respected in this case.
    pub cylinder: u16,

    /// Head that reads the cylinder and sector indexes.
    ///
    /// This field has a maximum index of 255 (meaning 256 heads).
    pub head: u8,

    /// Sector index.
    ///
    /// This field has a maximum index of the sectors per track value of
    /// the corresponding drive. Traditionally, this is either `63` SPT or
    /// `255` SPT.
    pub sector: u8,
}

const impl AtaDriveChsAddress {
    /// Constructs a new [AtaDriveChsAddress] with a given cylinder, head, and
    /// sector index.
    ///
    /// Values that exceed the maximum for each field will be automatically
    /// truncated:
    /// - cylinder -> 1023
    /// - head -> 255
    /// - sector -> no enforced max, 255
    #[inline]
    pub fn new(cylinder: u16, head: u8, sector: u8) -> Self {
        Self {
            cylinder: min(cylinder, 0x03FF),
            head,
            sector,
        }
    }
}

impl ScannerRead for AtaDriveChsAddress {
    const SIZE: usize = 4;

    // NOTE: wouldn't it actually make more sense if the trait exposed the scanner instance itself?
    fn from_sized_le(bytes: [u8; Self::SIZE]) -> Self {
        // byte 1 -> head
        let head = bytes[0];

        // byte 2 -> sector, cylinder high
        // bits 0..5 -> sector
        // bits 6..7 -> high 8..9 bits of cylinder
        let byte_2 = bytes[1];
        let sector = byte_2 & 0x3F;
        let cyl_hi = byte_2 & 0xC0;

        // byte 3 -> cylinder low
        let cyl_lo = bytes[2];

        Self {
            head,
            sector,
            cylinder: u16::from_le_bytes([cyl_lo, cyl_hi]),
        }
    }
}

/// Logical block address of a sector.
#[derive_const(PartialEq, Eq)]
#[derive(Clone, Copy, Debug)]
pub struct AtaDriveLbaAddress(pub u32);

const impl AtaDriveLbaAddress {
    /// Constructs a new [AtaDriveLbaAddress] with a given LBA address.
    ///
    /// The maximum bit size of this value is 28; callers should be aware
    /// that bits 28-31 are set to `0`.
    #[inline]
    pub fn new(lba: u32) -> Self {
        Self(lba & 0x0FFFFFFF)
    }

    /// Convert an [LBA28](AtaDriveLbaAddress) address to a [CHS](AtaDriveChsAddress)
    /// address.
    ///
    /// Callers should note that this method makes no attempt to validate the result
    /// because the maximum cylinder count is unknown.
    ///
    /// The heads per cylinder for any drive is assumed to be `16`.
    ///
    /// # Panics
    /// This method panics when the resulting `cylinder` value is greater than the
    /// 16-bit unsigned integer limit, [`65535`](u16::MAX).
    // BUG(sulphur): assuming the HPC may be REALLY bad here, but I'm not sure... allowing
    // any head index but assuming 16 seems like a perfect recipe for disaster!
    pub fn to_chs(&self, geometry: &AtaDriveGeometryChs) -> AtaDriveChsAddress {
        // TODO(sulphur): please just fix this for the love of god stop making assumptions
        assert!(
            self.0 < LBA_MAX,
            "expected the LBA address to map to a cylinder index less than 65535"
        );

        // cast SPT to u32 for simplicity
        let spt = geometry.spt as u32;

        // convert
        let cylinder = (self.0 / (HPC_INDEX * spt)) as u16; // safe cast because of assert statement
        let head = ((self.0 / spt) % 16) as u8; // safe cast
        let sector = ((self.0 % spt) + 1) as u8; // safe cast

        // construct result
        AtaDriveChsAddress {
            cylinder,
            head,
            sector,
        }
    }
}

impl ScannerRead for AtaDriveLbaAddress {
    const SIZE: usize = 4;

    fn from_sized_le(bytes: [u8; Self::SIZE]) -> Self {
        // SAFETY: must be an LE platform :3
        Self(u32::from_le_bytes(bytes))
    }
}
