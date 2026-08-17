#![no_std]
#![no_main]
#![feature(generic_const_exprs)]

mod info;
mod io;
mod mem;
mod scanner;

use io::serial::write_serial;

use core::{arch::asm, fmt::Write, panic::PanicInfo};

use crate::{
    info::BootInfo,
    io::serial::{SerialWriter, write_hex},
};

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text._start")]
pub extern "C" fn _start() -> ! {
    // stage2 jumps here after enabling 32-bit protected mode

    // Read the boot info size and address values
    let bootinfo_size = unsafe { core::ptr::read(0x50000 as *const u32) };
    let bootinfo_addr = unsafe { core::ptr::read(0x50004 as *const u32) };

    write_serial("Boot Info Address = ");
    write_hex(bootinfo_addr);
    write_serial("Boot Info Size = ");
    write_hex(bootinfo_size);

    let bootinfo = BootInfo::build(bootinfo_addr as *const u8, bootinfo_size as usize);

    // write the boot info!!
    let mut writer = SerialWriter;
    let _ = write!(writer, "{}", bootinfo);

    // write a funky message to serial!!
    write_serial("hello world :3\r\n");

    loop {
        unsafe { asm!("hlt") }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut writer = SerialWriter;
    let _ = write!(writer, "[PANIC]: {}", info.message());

    if let Some(location) = info.location() {
        let _ = write!(writer, " at {}:{}", location.file(), location.line());
    }

    // forever hlt if a panic occurs
    loop {
        unsafe { asm!("hlt") }
    }
}
