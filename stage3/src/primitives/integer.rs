use core::ops::{Shl, Shr};

/// Implements the [UnsignedNativeInteger] trait for a sized
/// primitive.
macro_rules! uni {
    ($type:ident, $size:expr) => {
        const impl crate::primitives::UnsignedNativeInteger for $type {
            const SIZE: u8 = $size;

            // this is so backwards?????
            // why doesn't u32 implement Into<usize> at all but allow a prim cast ?????
            fn as_usize(self) -> usize {
                self as usize
            }
        }
    };
}

/// Describes an unsigned integer that is natively available
/// on this platform (<= 32 bits).
pub const trait UnsignedNativeInteger : Shr + Shl + Sized {
    /// Size of this primitive, in bytes.
    const SIZE: u8;

    /// Converts the primitive to a [usize].
    fn as_usize(self) -> usize;
}

uni!(u8, 1);
uni!(u16, 2);
uni!(u32, 4);
