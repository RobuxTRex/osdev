#![no_std]
#![no_main]

use core::panic::PanicInfo;

// Halt execution on panic
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // hlt
    loop {}
}

// Entry point
#[unsafe(no_mangle)]
#[unsafe(link_section = ".boot")]
pub extern "C" fn _start() -> ! {
    // temp hlt
    loop {}
}
