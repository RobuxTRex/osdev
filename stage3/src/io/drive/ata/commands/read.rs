use core::fmt::{Display, Write};

use crate::{
    inw,
    io::{
        drive::ata::{
            addressing::{AtaDriveChsAddress, AtaDriveLbaAddress},
            commands::{AtaCommandError, AtaCommandResult},
            controller::AtaController,
            drive::AtaDriveGeometry,
            poll::{poll_bsy, poll_drq},
        },
        serial::SerialWriter,
    },
    outb,
};

use super::AtaCommand;

/// Reads `amount` sectors from the currently active drive on an
/// [AtaController], and writes them to the provided pointer.
///
/// Provides the number of **words** (2 bytes) read and appropriately
/// written into the buffer located at the provided pointer.
pub struct AtaCommandRead(pub usize);

// TODO: map errors to
#[derive_const(PartialEq, Eq)]
#[derive(Debug, Clone, Copy)]
pub struct AtaCommandReadError;

pub struct AtaCommandReadParams {
    /// The LBA address of the sector that the read should start from,
    /// inclusive.
    ///
    /// On CHS-only drives, this is converted automatically.
    pub address: AtaDriveLbaAddress,

    /// The geometry of the target ATA drive.
    pub geometry: AtaDriveGeometry,

    /// The address of the buffer to put data obtained from the disk into.
    pub data: *mut u16,

    /// The number of sectors to read.
    ///
    /// A value of 0 means **256 sectors**, not 0.
    pub amount: u8,
}

impl AtaCommand for AtaCommandRead {
    const PORT: u16 = 0x07;

    type Params = AtaCommandReadParams;

    unsafe fn execute(
        controller: &mut AtaController,
        params: Self::Params,
    ) -> AtaCommandResult<Self> {
        // The actual amount of sectors that are to be read.
        // Note that this is not passed to hardware.
        let amount = if params.amount == 0 {
            256u16
        } else {
            params.amount as u16
        };

        // initialize the sector read
        // logic after the read is the same
        unsafe {
            match params.geometry {
                AtaDriveGeometry::Chs(chs) => {
                    let address = params.address.to_chs(&chs);
                    init_read_chs(address, controller.ports.base, params.amount)
                }
                AtaDriveGeometry::Lba(_) => {
                    init_read_lba(params.address, controller.ports.base, params.amount)
                }
            }
        };

        // get the drive sector size in words
        let sector_size = match params.geometry {
            AtaDriveGeometry::Chs(_) => 256, // assume 512 bytes (256 words)
            AtaDriveGeometry::Lba(lba) => (lba.sector_size as usize) / 2,
        };

        for sector in 0..amount as usize {
            // poll BSY
            poll_bsy(controller.ports.base)?;

            // poll DRQ
            let status = poll_drq(controller.ports.base)?;

            // check if the ERR bit is set
            if status & 0x01 != 0 {
                // TODO: determine the error kind and translate to error enum
                return Err(AtaCommandReadError.into());
            }

            // read sectors
            for w in 0..sector_size {
                let word = inw!(controller.ports.base);
                unsafe {
                    core::ptr::write(params.data.add(sector * (sector_size / 2) + w), word);
                }
            }
        }

        // calculate the amount of words read
        let words = (amount as usize) * sector_size;

        // write to the serial what we've achieved!!
        let mut writer = SerialWriter;
        let _ = writeln!(
            writer,
            "[ATA] Successfully read {words} words ({} bytes) from {amount} sector(s).",
            words * 2
        );

        // and we're done
        Ok(AtaCommandRead(words as usize))
    }
}

const impl From<AtaCommandReadError> for AtaCommandError {
    fn from(value: AtaCommandReadError) -> Self {
        Self::Read(value)
    }
}

impl Display for AtaCommandReadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "[ATA] An error occurred whilst reading a drive.")
    }
}

unsafe fn init_read_chs(chs: AtaDriveChsAddress, port: u16, amount: u8) {
    // send sector count to base + 2
    outb!(port + 0x02, amount);

    // send sector number to base + 3
    outb!(port + 0x03, chs.sector);

    // send bits 0->7 of the cylinder index to base + 4
    let cylinder_low = (chs.cylinder & 0xFF) as u8;
    outb!(port + 0x04, cylinder_low);

    // send bits 8->15 of the cylinder index to base + 5
    let cylinder_high = ((chs.cylinder >> 8) & 0xFF) as u8;
    outb!(port + 0x05, cylinder_high);

    // send drive & head numbers to base + 6
    // head is only 1 nibble long; default to 0b1010 for high nibble
    let drive_head = ((chs.head & 0x0F) | 0b10100000) as u8;
    outb!(port + 0x06, drive_head);

    // send command
    outb!(port + 0x07, 0x20u8); // read with retry
}

unsafe fn init_read_lba(lba: AtaDriveLbaAddress, port: u16, amount: u8) {
    let lba = lba.0; // extract LBA28 address

    // send sector count to base + 2
    outb!(port + 0x02, amount);

    // send bits 0->7 of the LBA to base + 3
    let lba_low = (lba & 0xFF) as u8;
    outb!(port + 0x03, lba_low);

    // send bits 8->15 of the LBA to base + 4
    let lba_low_mid = ((lba >> 8) & 0xFF) as u8;
    outb!(port + 0x04, lba_low_mid);

    // send bits 16->23 of the LBA to base + 5
    let lba_high_mid = ((lba >> 16) & 0xFF) as u8;
    outb!(port + 0x05, lba_high_mid);

    // send bits 24->27 of the LBA to base + 6
    // bit 6 is set for LBA mode
    let lba_high = (((lba >> 24) & 0xFF) | 0b11100000) as u8;
    outb!(port + 0x06, lba_high);

    // send command
    outb!(port + 0x07, 0x20u8); // read with retry
}
