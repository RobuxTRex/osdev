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
pub extern "C" fn efi_main() -> ! {
    // temp hlt
    loop {}
}
