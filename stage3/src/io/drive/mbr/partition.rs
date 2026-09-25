use crate::{
    io::drive::ata::addressing::{AtaDriveChsAddress, AtaDriveLbaAddress, PROTECTIVE_CHS},
    scanner::Scanner,
};

#[derive(Debug, Clone, Copy)]
pub enum MbrPartitionAddress {
    Lba(AtaDriveLbaAddress),
    Chs {
        first: AtaDriveChsAddress,
        last: AtaDriveChsAddress,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum MbrPartitionError {
    /// The buffer provided was not at least 16 bytes in length.
    InsufficientBufLength(usize),

    /// The scanner failed to read one or more bytes.
    ///
    /// This error should realistically *never* occur, because it
    /// signals that a read overran the buffer. Given the prior
    /// check of the buffer length, this *should* be impossible.
    ScannerFail,
}

/// A partition entry in the MBR sector.
#[derive(Debug, Clone, Copy)]
pub struct MbrPartition {
    /// The address of the absolute first sector in the partition.
    pub address: MbrPartitionAddress,

    /// The number of sectors in the partition.
    pub size: u32,

    /// Whether the partition is active or not.
    pub active: bool,

    /// The Physical Boot Unit value of the partition.
    pub pbu: u8,

    /// The kind of partition.
    pub kind: u8,
}

impl MbrPartition {
    /// Parses a byte buffer slice into an MBR partition.
    ///
    /// This returns [None] if the slice is smaller than 16 bytes, or
    /// the partition is empty (kind `0x00`).
    ///
    /// This function **assumes** the provided slice is a valid MBR
    /// partition. If this cannot be guaranteed, you may prefer to
    /// use the [load](MbrPartition::load) function instead, which
    /// guarantees significantly more safety.
    pub fn parse(buf: &[u8]) -> Result<Option<MbrPartition>, MbrPartitionError> {
        // edge: validate buffer length, return None if read will overrun buffer
        if buf.len() < 16 {
            // this should rarely happen because we would hope the caller would
            // provide a slice of a buffer they already hold (e.g. &data[..16]),
            // so we'll mark this as a cold path in the name of cache friendliness.
            core::hint::cold_path();
            return Err(MbrPartitionError::InsufficientBufLength(buf.len()));
        }

        // if the length of buf is greater than 16, that is not an issue; the scanner
        // simply will not reach that position.
        let mut scanner = Scanner::new(buf);

        // bit 7 -> active bit
        // bits 0..6 -> physical boot unit
        let byte_0 = scanner.read::<u8>().ok_or(MbrPartitionError::ScannerFail)?;
        let active = (byte_0 & 0x80) != 0;
        let pbu = byte_0 & 0x7F;

        // set when LBA is guaranteed
        // this signals the use of the Lba enum type
        // this should probablyy be refactored; find a reliable way to detect LBA/CBS MBR
        // our only clue so far is an invalid CHS/LBA (0) and Microsoft's partition types
        let mut lba_guaranteed;

        // CHS address of the first absolute sector in this partition
        let chs_start = scanner
            .read::<AtaDriveChsAddress>()
            .ok_or(MbrPartitionError::ScannerFail)?;
        lba_guaranteed = chs_start == PROTECTIVE_CHS;

        // the type/kind of partition
        let kind = scanner.read::<u8>().ok_or(MbrPartitionError::ScannerFail)?;
        // empty partition?
        if kind == 0x00 {
            return Ok(None);
        }

        // CHS address of the last absolute sector in this partition
        let chs_end = scanner
            .read::<AtaDriveChsAddress>()
            .ok_or(MbrPartitionError::ScannerFail)?;
        if !lba_guaranteed {
            // do not override valid lba guaranteed value
            lba_guaranteed = chs_end == PROTECTIVE_CHS;
        }

        // the LBA of the absolute first sector in this partition
        let lba = scanner
            .read::<AtaDriveLbaAddress>()
            .ok_or(MbrPartitionError::ScannerFail)?;

        // the number of sectors present in this partition
        let size = scanner
            .read::<u32>()
            .ok_or(MbrPartitionError::ScannerFail)?;

        // return result
        let address = if lba_guaranteed {
            MbrPartitionAddress::Lba(lba)
        } else {
            MbrPartitionAddress::Chs {
                first: chs_start,
                last: chs_end,
            }
        };

        Ok(Some(MbrPartition {
            address,
            size,
            active,
            pbu,
            kind,
        }))
    }
}
