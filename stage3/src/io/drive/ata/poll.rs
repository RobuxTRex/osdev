use crate::{
    inb,
    io::drive::ata::commands::{AtaCommandError, AtaCommandResult},
};

/// After how many IO hits a poll should timeout.
pub const POLL_TIMEOUT: usize = 100_000;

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

/// Polls the status port until, either, the `BSY` bit is *unset*, or the
/// [polling timeout](POLL_TIMEOUT) is exhausted.
///
/// The result of this function is either [Ok] if the `BSY` bit clears
/// in time, or a [timeout error](AtaCommandError::Timeout) if it doesn't.
pub fn poll_bsy(base: u16) -> AtaCommandResult<u8> {
    let mut timeout = POLL_TIMEOUT;
    let mut status = 0x80;
    while status & 0x80 != 0 {
        status = inb!(base + 0x07);

        timeout -= 1;
        if timeout == 0 {
            return Err(AtaCommandError::Timeout);
        }
    }

    Ok(status)
}

/// Polls the status port until, either, the `DRQ` bit is *set*, the `ERR` bit is
/// *set*, or the [polling timeout](POLL_TIMEOUT) is exhausted.
///
/// The result of this function is either [Ok] containing the status register on
/// `DRQ`/`ERR` clear, or a [timeout error](AtaCommandError::Timeout) if neither do.
/// Callers should check whether the `ERR` bit is set before continuing, and if it is,
/// they should handle it appropriately.
pub fn poll_drq(base: u16) -> AtaCommandResult<u8> {
    let mut timeout = POLL_TIMEOUT;
    let mut status = 0x00;
    while (status & 0x08) | (status & 0x01) == 0 {
        status = inb!(base + 7);

        timeout -= 1;
        if timeout == 0 {
            return Err(AtaCommandError::Timeout.into());
        }
    }

    Ok(status)
}
