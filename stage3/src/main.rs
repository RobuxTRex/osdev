#![no_std]
#![no_main]

mod info;
mod serial;

use core::{arch::asm, panic::PanicInfo};

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text._start")]
pub extern "C" fn _start() -> ! {
    // stage2 jumps here after enabling 32-bit protected mode
    serial::write_serial("hello world :3");

    loop {
        unsafe { asm!("hlt") }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // forever hlt if a panic occurs
    loop {
        unsafe { asm!("hlt") }
    }
}
