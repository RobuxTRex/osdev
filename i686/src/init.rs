use core::arch::asm;

// Stage 2 entry point.
// TODO: stack alignment with jumping to extern "C" ? ABI compat ?
#[unsafe(no_mangle)]
#[unsafe(link_section = ".stage2")]
pub extern "C" fn _init() -> ! {
    let example_str = "Hello, world!\n";
    write_str(example_str, 0x0f);

    loop {
        core::hint::spin_loop();
    }
}

#[inline]
fn write_char(char: u8, color: u8) {
    // AL = character
    // AH = 0Eh - teletype output INT
    let ax = (char as u16) | 0x0e00;
    // BH = 0 - page no.
    // BL = color
    let bx = color as u16;

    unsafe {
        asm!(
            "push   bp",    // Some BIOSes like to destroy BP after video operations!
            "int    0x10",
            "pop    bp",
            in("ax") ax,
            in("bx") bx,
        )
    }
}

fn write_str(str: &str, color: u8) {
    // It's easier to split the string in characters rather than perform an AH=13h 'Write String'
    // interrupt because, this way, we do not have to keep track of the position of the cursor.
    for char in str.chars() {
        // We can only teletype ASCII characters...
        if char.is_ascii() {
            write_char(char as u8, color);
            // Some platforms may require a carriage return character also; we want parity with
            // C-like strings, so let's also write a CR character to the output.
            if char == '\n' {
                write_char(b'\r', color);
            }
        } else {
            // Simply replace the character with a placeholder.
            write_char(b'?', color);
        }
    }
}
