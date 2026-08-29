#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]
#![feature(const_cmp)]
#![feature(const_convert)]
#![feature(const_default)]
#![feature(const_trait_impl)]
#![feature(derive_const)]
#![feature(generic_const_exprs)]
#![feature(int_roundings)]
#![feature(stmt_expr_attributes)]

mod acpi;
mod info;
mod int;
mod io;
mod mem;
mod primitives;
mod scanner;

use io::serial::write_serial;

use core::{arch::asm, cell::LazyCell, fmt::Write, panic::PanicInfo};

use crate::{
    acpi::{SdtStructure, rsdp::Rsdp, rsdt::SdtRsdt},
    info::BootInfo,
    int::{build_idt, idt::IDT},
    io::{
        drive::ata::master,
        pci,
        serial::{SerialWriter, convert_hex},
    },
};

static mut IDT_TABLE: LazyCell<IDT<64>> = LazyCell::new(|| IDT::new());

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text._start")]
pub extern "C" fn _start() -> ! {
    // stage2 jumps here after enabling 32-bit protected mode

    // create a new serial writer for serial writing purposes
    let mut writer = SerialWriter;

    // Read the boot info size and address values
    let bootinfo_size = unsafe { core::ptr::read(0x50000 as *const u32) };
    let bootinfo_addr = unsafe { core::ptr::read(0x50004 as *const u32) };

    let _ = write!(
        writer,
        "Boot Info Address = {}\n",
        convert_hex(bootinfo_addr)
    );
    let _ = write!(writer, "Boot Info Size = {}\n", convert_hex(bootinfo_size));

    let bootinfo = BootInfo::build(bootinfo_addr as *const u8, bootinfo_size as usize);

    // write the boot info!!
    let _ = write!(writer, "{}", bootinfo);

    // aaaand the MBR signature
    let _ = write!(
        writer,
        "Boot Drive MBR Signature = {}\n",
        convert_hex(bootinfo.mbr_signature)
    );

    // initialize the IDT
    unsafe {
        // SAFETY: this mutable reference is safe because (a) nothing else will
        // attempt to access the static and (b) the size does not change whatsoever,
        // only the contents.
        #[allow(static_mut_refs)]
        let idt = &mut IDT_TABLE;
        build_idt(idt);
        idt.install();
    }

    // write a funky message to serial!!
    write_serial("hello world :3\r\n");

    // scan for the RSDP
    let rsdp = Rsdp::scan().expect("expected an RSDP pointer");
    let _ = write!(writer, "{}", rsdp);

    match rsdp {
        Rsdp::V1(v) => {
            let rsdt = SdtRsdt::build(v.rsdt_address as *const u8);
            let _ = write!(writer, "{}", rsdt);
        }
        Rsdp::V2(_) => {
            let _ = write!(writer, "XSDP is not supported, yet");
        }
    }

    // enumerate PCI devices and address ATA controllers
    pci::start_enumeration();

    // check the result
    let drives = master::get_controllers();
    let length = drives.length();

    let _ = write!(
        writer,
        "[ATA] Successfully probed {} ATA controller PCI device(s)!\n",
        length
    );

    // hang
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

    let _ = write!(writer, "\r\n");

    // forever hlt if a panic occurs
    loop {
        unsafe { asm!("hlt") }
    }
}
