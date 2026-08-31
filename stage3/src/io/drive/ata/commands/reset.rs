use crate::{
    inb,
    io::drive::ata::{commands::AtaCommandResult, controller::AtaController, poll::poll_bsy},
    outb,
};

use super::AtaCommand;

pub struct AtaCommandReset;

impl AtaCommand for AtaCommandReset {
    const PORT: u16 = 0x00;

    type Params = ();

    unsafe fn execute(controller: &mut AtaController, _: Self::Params) -> AtaCommandResult<Self> {
        // software reset
        outb!(controller.ports.control + Self::PORT, 0x04u8); // set SRST
        // poll briefly
        for _ in 0..4 {
            inb!(controller.ports.control);
        }
        // complete
        outb!(controller.ports.control + Self::PORT, 0x00u8); // clear SRST

        // poll for BSY clear
        // the result is ignored because the BSY bit may never clear if no drives are present
        let _ = poll_bsy(controller.ports.base);

        Ok(AtaCommandReset)
    }
}
