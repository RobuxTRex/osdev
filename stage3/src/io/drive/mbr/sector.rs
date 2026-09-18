use crate::io::drive::ata::{
    addressing::AtaDriveLbaAddress,
    commands::AtaCommandResult,
    controller::{AtaController, AtaDriveKind},
};

/// The LBA of the MBR sector.
///
/// This is always 0x00; it's only really here for consistency...
// TODO(sulphur): abstract the whole LBA and drive reading thing from just 'ATA"
const MBR_LBA: AtaDriveLbaAddress = AtaDriveLbaAddress::new(0x00);

/// The memory address to write the MBR sector into, temporarily.
///
/// This is the first part of low memory that we can safely use (excluding
/// the Real Mode IVT because the sector size may be >1KiB), and, assuming
/// there are no holes, we should have access to around 29.75KiB of memory
/// before reaching our bootsector at `0x7C00`.
///
/// It is assumed that the sector size be no greater than 4KiB, and definitely
/// no greater than 29KiB, making this safe.
// TODO: document all usages of arbitrary memory addresses across bootloader stages
const MBR_SCRATCH_ADDRESS: usize = 0x500;

/// The address within the MBR that contains the drive signature.
const MBR_SIGNATURE_ADDRESS: usize = 0x1B8;

pub struct MbrSector([u8; 512]);

const impl MbrSector {
    /// Provides the 4-byte signature at the MBR drive signature address.
    ///
    /// This can be used to identify the drive, or confirm it is the boot
    /// drive.
    #[inline]
    pub fn signature(&self) -> u32 {
        u32::from_le_bytes([
            self.0[MBR_SIGNATURE_ADDRESS],
            self.0[MBR_SIGNATURE_ADDRESS + 1],
            self.0[MBR_SIGNATURE_ADDRESS + 2],
            self.0[MBR_SIGNATURE_ADDRESS + 3],
        ])
    }

    /// Verifies the provided `signature` matches the MBR drive signature
    /// present in the MBR.
    #[inline]
    pub fn signature_match(&self, signature: u32) -> bool {
        self.signature() == signature
    }
}

impl MbrSector {
    #[inline]
    pub fn new(controller: &mut AtaController, drive: AtaDriveKind) -> AtaCommandResult<MbrSector> {
        // TODO: validate the scratch address can hold the sector size in bytes
        // maybeee just make an allocator at this point?
        let read = unsafe {
            // we actually only care about the first 512 bytes
            // MBRs should not persist past 512b, even if the SS is gt 512b
            controller.read_buffer::<512>(drive, MBR_LBA, MBR_SCRATCH_ADDRESS as *mut u16, 0x01)
        }?;

        Ok(MbrSector(read))
    }
}
