use core::fmt::Display;

use crate::scanner::ScannerReadVar;

/// A fixed-length, stack-allocated string.
pub struct FixedString<const N: usize> {
    buffer: [u8; N],
    length: usize,
}

impl<const N: usize> FixedString<N> {
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buffer[..self.length]).unwrap()
    }
}

impl<const N: usize> ScannerReadVar<N> for FixedString<N> {
    fn from_sized_le(bytes: [u8; N]) -> Self {
        // Validate UTF-8
        core::str::from_utf8(&bytes[..N]).unwrap();

        // Build string
        Self {
            buffer: bytes,
            length: N,
        }
    }
}

impl<const N: usize> Display for FixedString<N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl<const N: usize> From<[u8; N]> for FixedString<N> {
    fn from(value: [u8; N]) -> Self {
        Self {
            buffer: value,
            length: N,
        }
    }
}
