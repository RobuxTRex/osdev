#![no_std]
#![no_main]

mod info;

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text._start")]
pub extern "C" fn _start() -> ! {
    // stage2 jumps here after enabling 32-bit protected mode
    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // forever hlt if a panic occurs
    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}
