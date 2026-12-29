#![no_std]
#![no_main]

mod init;

use core::{arch::naked_asm, panic::PanicInfo};

// Halt execution on panic
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // hlt
    loop {
        // We're not going anywhere
        core::hint::spin_loop();
    }
}

// Stage 1 entry point.
#[unsafe(no_mangle)]
#[unsafe(naked)]
#[unsafe(link_section = ".boot")]
pub extern "C" fn _start() -> ! {
    // >> i686 REAL MODE <<
    naked_asm!(
        ".code16", // Emit 16-bit instructions (kinda).
        "cli",     // Disable hardware interrupts - avoid breaking state.
        // Setup registers to consistent state.
        // (some systems clobber some/all of these registers)
        "xor    ax, ax", // AX = 0
        "mov    ds, ax", // DS = 0
        "mov    es, ax", // ES = 0
        // Setup the stack
        "mov    ss, ax",      // SS = 0
        "mov    esp, 0x7c00", // Ensure the stack grows downwards from the boot sector to avoid UB.
        // Read stage 2 from disk.
        "mov    ah, 0x02",   // AH = 0x02 - Disk read function.
        "mov    al, 0x10",   // AL = 0x10 - Number of sectors to read (8192 bytes at 512P/S).
        "mov    cx, 0x03",   // CH = 0x00, CL = 0x03 - Cylinder and sector to read.
        "xor    dh, dh",     // DH = 0x00 - Head to read.
        "mov    bx, 0x8000", // BX = 0x8000 - Offset to read into (address of stage 2).
        "int    0x13",       // Disk read interrupt.
        "jc     1f",         // Jump to error subroutine if CF = 1.
        "cld",
        // Jump to the loaded stage 2
        "sti",                    // Re-enable hardware interrupts now our disk read is complete
        "ljmp    0x0000, 0x8000", // Far jump to loaded sector.
        // .error
        "1:",
        "cli", // Ensure interrupts are disabled.
        // .hang (FT)
        "2:",
        "hlt",    // Halt all instructions - HANG
        "jmp 2b", // Jump to .hang subroutine
    )
}
