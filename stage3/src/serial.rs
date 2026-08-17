use core::arch::asm;

const COM1_PORT: u16 = 0x3F8;

unsafe fn outb(port: u16, val: u8) {
    unsafe { asm!("out dx, al", in("dx") port, in("al") val) };
}

pub extern "C" fn write_serial(s: &str) {
    for byte in s.bytes() {
        unsafe { outb(COM1_PORT, byte) }; // COM1
    }
}
