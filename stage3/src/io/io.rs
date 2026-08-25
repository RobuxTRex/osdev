/// Inputs a byte into the specified I/O port.
#[macro_export]
macro_rules! outb {
    ($port:expr, $value:expr) => {
        unsafe {
            core::arch::asm!(
                "out dx, al",
                in("dx") $port,
                in("al") $value,
            );
        };
    };
}

/// Inputs a word (two bytes) into the specified I/O port.
#[macro_export]
macro_rules! outw {
    ($port:expr, $value:expr) => {
        unsafe {
            core::arch::asm!(
                "out dx, ax",
                in("dx") $port,
                in("ax") $value,
            );
        };
    };
}

/// Inputs a dword (four bytes) into the specified I/O port.
#[macro_export]
macro_rules! outd {
    ($port:expr, $value:expr) => {
        unsafe {
            core::arch::asm!(
                "out dx, eax",
                in("dx") $port,
                in("eax") $value,
            );
        };
    };
}

/// Outputs a byte from the specified I/O port.
#[macro_export]
macro_rules! inb {
    ($port:expr) => {{
        let result: u8;
        unsafe {
            core::arch::asm!(
                "in al, dx",
                in("dx") $port,
                out("al") result,
            );
        };
        result
    }};
}

/// Outputs a word (two bytes) from the specified I/O port.
#[macro_export]
macro_rules! inw {
    ($port:expr) => {{
        let result: u16;
        unsafe {
            core::arch::asm!(
                "in ax, dx",
                in("dx") $port,
                out("ax") result,
            );
        };
        result
    }};
}

/// Outputs a dword (four bytes) from the specified I/O port.
#[macro_export]
macro_rules! ind {
    ($port:expr) => {{
        let result: u32;
        unsafe {
            core::arch::asm!(
                "in eax, dx",
                in("dx") $port,
                out("eax") result,
            );
        };
        result
    }};
}
