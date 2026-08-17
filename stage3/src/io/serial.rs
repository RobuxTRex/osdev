use core::{arch::asm, fmt::Write};

/// The I/O port of which the COM1 serial interface can be found.
const COM1_PORT: u16 = 0x3F8;

/// Writer that allows directly writing formatted text to the serial
/// output.
pub struct SerialWriter;

/// Writes a provided string slice directly to the COM1 serial port,
/// character-by-character.
pub fn write_serial(s: &str) {
    // Output string contents
    for byte in s.bytes() {
        unsafe { outb(COM1_PORT, byte) }; // COM1
    }
}

/// Converts a [u32] into hexadecimal in the form of a string, and prints
/// it to the serial output via [write_serial], prepending `0x` and
/// appending CRLF.
pub fn write_hex(val: u32) {
    write_serial("0x");

    for i in (0..8).rev() {
        let nibble = (val >> (i * 4)) & 0xF;

        let ch = b"0123456789ABCDEF"[nibble as usize] as char;

        let mut buf = [0u8; 1];
        buf[0] = ch as u8;

        write_serial(core::str::from_utf8(&buf).unwrap());
    }

    write_serial("\r\n");
}

unsafe fn outb(port: u16, val: u8) {
    unsafe { asm!("out dx, al", in("dx") port, in("al") val) };
}

impl Write for SerialWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        write_serial(s);
        Ok(())
    }
}
