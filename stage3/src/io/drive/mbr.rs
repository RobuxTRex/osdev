use core::fmt::Write;

use crate::io::{
    drive::ata::{
        addressing::AtaDriveLbaAddress,
        controller::{AtaController, AtaDriveKind},
    },
    serial::SerialWriter,
};

/// The memory address to write the MBR sector into.
///
/// This is the first part of low memory that we can safely use (excluding
/// the Real Mode IVT because the sector size may be >1KiB), and, assuming
/// there are no holes, we should have access to around 29.75KiB of memory
/// before reaching our bootsector at `0x7C00`.
///
/// It is assumed that the sector size be no greater than 4KiB, and definitely
/// no greater than 29KiB, making this safe.
// TODO: document all usages of arbitrary memory addresses across bootloader stages
pub const MBR_SECTOR_ADDRESS: usize = 0x500;

/// The address within the sector that contains the MBR signature.
pub const MBR_SIGNATURE_ADDRESS: usize = 0x1B8;

/// The LBA of the MBR sector.
const MBR_LBA_ADDRESS: AtaDriveLbaAddress = AtaDriveLbaAddress(0);

/// Reads the MBR sector of the [AtaDriveKind] drive present on an
/// [AtaController] into the [MBR_SECTOR_ADDRESS] and returns whether
/// the MBR signature present in the sector matches the one provided.
///
/// On a read error, this will return `false` and log the error to
/// serial.
pub fn read_mbr(controller: &mut AtaController, drive: AtaDriveKind, signature: u32) -> bool {
    // edge case: what if the sector size somehow happens to be <512?
    // read the MBR sector into the MBR_SECTOR_ADDRESS
    let read =
        unsafe { controller.read(drive, MBR_LBA_ADDRESS, MBR_SECTOR_ADDRESS as *mut u16, 1) };

    let mut writer = SerialWriter;

    // at this stage, either an error has occurred, or the sector is written
    // into the MBR_SECTOR_ADDRESS
    match read {
        // written to address
        Ok(_) => parse_mbr(signature),

        // not written
        Err(e) => {
            let _ = write!(
                // no newline because the error already appends one
                writer,
                "[ATA] Error whilst reading the MBR sector of a drive:\n{e}"
            );
            false
        }
    }
}

/// Parses the MBR sector read into the [MBR_SECTOR_ADDRESS] and
/// returns whether the signature provided matches that in the
/// sector.
pub fn parse_mbr(signature: u32) -> bool {
    let ptr = (MBR_SECTOR_ADDRESS + MBR_SIGNATURE_ADDRESS) as *mut u16;

    // read back the provided signature
    let provided = unsafe {
        // read lower word of signature
        let low = core::ptr::read(ptr) as u32;
        // read upper word of signature
        let high = core::ptr::read(ptr.add(0x01)) as u32;

        // concatenate values into u32
        (high << 16) | low
    };

    // compare and provide result
    signature == provided
}
