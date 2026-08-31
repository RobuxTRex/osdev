/// Addressing mode of an ATA drive.
#[derive_const(PartialEq, Eq)]
#[derive(Clone, Copy)]
pub enum AtaDriveAddressingMode {
    /// The drive supports up to legacy CHS addressing.
    Chs,

    /// The drive supports up to LBA28/48 addresing.
    Lba,
}

/// Address to a sector on an ATA drive.
#[derive(Clone, Copy)]
pub enum AtaDriveAddress {
    Chs(AtaDriveChsAddress),
    Lba(AtaDriveLbaAddress),
}

/// Logical block address of a sector.
#[derive(Clone, Copy)]
pub struct AtaDriveLbaAddress(pub u32);

/// CHS address of a sector.
#[derive(Clone, Copy)]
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
    pub fn new(lba: u32) -> Self {
        Self(lba & 0x0FFFFFFF)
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
    pub unsafe fn new(cylinder: u16, head: u8, sector: u8) -> Self {
        Self {
            cylinder,
            head,
            sector,
        }
    }
}
