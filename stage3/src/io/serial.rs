use core::fmt::Write;

use crate::{
    outb,
    primitives::{FixedString, UnsignedNativeInteger},
};

/// The I/O port of which the COM1 serial interface can be found.
const COM1_PORT: u16 = 0x3F8;
/// Hex translation lookup table.
const HEX: &[u8; 16] = b"0123456789ABCDEF";

/// Writer that allows directly writing formatted text to the serial
/// output.
pub struct SerialWriter;

impl Write for SerialWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        write_serial(s);
        Ok(())
    }
}

/// Writes a provided string slice directly to the COM1 serial port,
/// character-by-character.
pub fn write_serial(s: &str) {
    // Output string contents
    for byte in s.bytes() {
        outb!(COM1_PORT, byte); // COM1
    }
}

/// Writes the result of [convert_hex] to serial, appending a newline.
///
/// The result returned is the result of the final `write!` call.
pub fn write_hex<T: UnsignedNativeInteger>(value: T) -> core::fmt::Result
where
    [(); (2 + (T::SIZE * 2)) as usize]:,
{
    let hex = convert_hex(value);

    let mut writer = SerialWriter;
    write!(writer, "{}\n", hex.as_str())
}

/// Converts a [u32] into a [FixedString] of length `10` displaying the
/// value in big-endian hexadecimal, prepended with the hexadecimal
/// `0x` signature.
pub fn convert_hex<T: UnsignedNativeInteger>(
    value: T,
) -> FixedString<{ (2 + (T::SIZE * 2)) as usize }> {
    let mut buffer = [0u8; { (2 + (T::SIZE * 2)) as usize }]; // create the string buffer
    buffer[..2].copy_from_slice(b"0x"); // prepends '0x' to the translation

    // iterate through each byte in the value.
    let value: usize = value.as_usize(); // convert to a usize to stop rust from complaining
    let nibbles = (T::SIZE * 2) as usize;
    for i in 0..nibbles {
        let shift = (nibbles - 1 - i) * 4;
        let index = (value >> shift) & 0xF;
        buffer[i + 2] = HEX[index as usize];
    }

    buffer.into()
}
