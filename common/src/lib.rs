#![no_std]

use core::panic::PanicInfo;

// Why does a slib need a panichandler??
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // hlt
    loop {}
}
