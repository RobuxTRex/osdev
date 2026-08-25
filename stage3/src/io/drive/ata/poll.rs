use crate::inb;

/// Reads the `Alternate Status` port (`CONTROL+0`) **14** times, giving the
/// controller enough time to initiate a voltage change.
///
/// It is assumed that an I/O read will take *at least* 30ns, and that a
/// 420ns delay is suffice for certain disks to respond to some commands,
/// such as select.
pub fn ata_wait(port: u16) {
    for _ in 0..14 {
        inb!(port + 0);
    }
}

/// Polls with the `Alternate Status` port (`CONTROL+0`) port until the BSY
/// bit clears (bit 7).
pub fn poll_busy(port: u16) {
    let mut status: u8 = inb!(port + 0);
    while status & 0x80 != 0 {
        status = inb!(port + 0)
    }
}
