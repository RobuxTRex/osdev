use core::fmt::Write;

use crate::{
    io::{
        drive::ata::{
            commands::AtaCommandResult,
            controller::{AtaController, AtaDriveKind},
            poll,
        },
        serial::SerialWriter,
    },
    outb,
};

use super::AtaCommand;

/// Sends the DRIVE SELECT command to the ATA controller, changing the currently
/// active drive to either the `Master` or `Slave` drive (values `0x00` and
/// `0x01` respectively).
///
/// Callers should prefer to cache the currently selected drive on a drive-by-drive
/// basis to avoid redundant calls, especially considering this command wastes a
/// large amount of CPU cycles.
pub struct AtaCommandDriveSelect;

impl AtaCommand for AtaCommandDriveSelect {
    const PORT: u16 = 0x06;

    type Params = AtaDriveKind;

    unsafe fn execute(
        controller: &mut AtaController,
        drive: Self::Params,
    ) -> AtaCommandResult<Self> {
        // select drive
        let value = 0xA0 | ((drive as u8) << 4);
        outb!(controller.ports.base + Self::PORT, value);

        let mut writer = SerialWriter;
        let _ = write!(
            writer,
            "[ATA] Selected the '{}' drive on the controller at ports {}.\n",
            drive, controller.ports
        );

        // wait for >400ns to allow time for a voltage shift
        poll::ata_wait(controller.ports.control);

        Ok(AtaCommandDriveSelect)
    }
}
