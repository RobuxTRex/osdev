#![no_std]
#![no_main]
#![allow(incomplete_features)]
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
        drive::{ata::master, mbr::MbrSector},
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

    // get MBR from each drive
    let master_table = master::get_controllers();

    let _ = writeln!(
        writer,
        "[ATA] Successfully probed {} ATA master controller device(s)!",
        master_table.length()
    );

    // iterate through master controllers
    let (mut boot_controller, mut boot_drive) = (None, None);
    for m in 0..master_table.length() {
        let master = master_table
            .read(m)
            .expect("inaccurate ATA controller table length");

        // iterate through both controllers on this master
        for c in 0..2 {
            // 0 -> primary, 1 -> secondary
            let mut controller = if c == 0 {
                master.primary
            } else {
                master.secondary
            };

            // iterate through drives on this controller
            for d in 0..2 {
                let kind = d.try_into().expect("unreachable");

                // read the MBR sector
                let mbr = MbrSector::new(&mut controller, kind);
                // if it errored, simply skip
                if mbr.is_err() {
                    continue;
                }
                let mbr = mbr.unwrap();

                // check whether the signatures match
                // if so, this is the boot drive, and the kernel is present here
                let is_boot = mbr.signature_match(bootinfo.mbr_signature);

                // we have a match!
                if is_boot {
                    boot_controller = Some(controller);
                    boot_drive = Some(kind);

                    break;
                }
            }

            // stop probing if we found it already
            if boot_controller.is_some() || boot_drive.is_some() {
                break;
            }
        }

        // stop probing if we found it already
        if boot_controller.is_some() || boot_drive.is_some() {
            break;
        }
    }

    // aaaand the MBR signature
    let _ = write!(
        writer,
        "Boot Drive MBR Signature = {}\n",
        convert_hex(bootinfo.mbr_signature)
    );

    if boot_controller.is_none() || boot_drive.is_none() {
        panic!("Unable to determine the boot drive from the MBR signature!");
    }

    let _ = writeln!(writer, "[ATA] Determined the boot drive successfully!");

    // hang
    loop {
        unsafe { asm!("hlt") }
    }
}

#[panic_handler]
#[inline(never)]
#[cold]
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
