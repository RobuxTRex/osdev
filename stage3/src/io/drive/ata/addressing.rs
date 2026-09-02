use crate::io::drive::ata::drive::AtaDriveGeometryChs;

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
#[derive(Clone, Copy, Debug)]
pub enum AtaDriveAddress {
    Chs(AtaDriveChsAddress),
    Lba(AtaDriveLbaAddress),
}

/// Logical block address of a sector.
#[derive(Clone, Copy, Debug)]
pub struct AtaDriveLbaAddress(pub u32);

/// CHS address of a sector.
#[derive(Clone, Copy, Debug)]
pub struct AtaDriveChsAddress {
    /// Cylinder the sector is present in.
    ///
    /// This field has no universal maximum value, typically a very large
    /// number up to `65535`.
    pub cylinder: u16,

    /// Head the sector is present in.
    ///
    /// This field has a maximum index of `15`, giving 16 possible heads.
    pub head: u8,

    /// Sector index.
    ///
    /// This field has a maximum index of the sectors per track value of
    /// the corresponding drive. Traditionally, this is either `63` SPT or
    /// `255` SPT.
    pub sector: u8,
}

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
    pub fn to_chs(&self, geometry: &AtaDriveGeometryChs) -> AtaDriveChsAddress {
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

const impl AtaDriveChsAddress {
    /// Constructs a new [AtaDriveChsAddress] with a given cylinder, head, and
    /// sector index.
    ///
    /// Note the maximum value of each field is present in the documentation
    /// of this struct.
    ///
    /// # Safety
    /// It is the caller's responsibility to ensure the CHS fields' values
    /// are below their maximum index.
    ///
    /// An invalid value supplied to this method **may cause UB in drive calls
    /// with this address**.
    #[inline]
    pub unsafe fn new(cylinder: u16, head: u8, sector: u8) -> Self {
        Self {
            cylinder,
            head,
            sector,
        }
    }
}
