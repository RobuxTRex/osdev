/// Trait that, when implemented, makes it accessible to be read by
/// the [Scanner] using the appropriate [read](Scanner::read) function.
///
/// Note that this requires the type be statically sized.
/// For dynamically-sized types (DSTs), refer to the appropriate variable
/// version of this trait, [ScannerReadVar].
pub trait ScannerRead {
    /// Constant size of this type, in bytes.
    const SIZE: usize;

    /// Converts the little-endian bytes supplied to this type.
    ///
    /// Note that this is functionally equivalent to the [from_le_bytes](usize::from_le_bytes) function
    /// present on most primitive types.
    fn from_sized_le(bytes: [u8; Self::SIZE]) -> Self;
}

/// Trait that, when implemented, makes it accessible to be read by
/// the [Scanner] using the appropriate [read](Scanner::read) function.
///
/// Note that this trait is designed for DSTs whereby the size is known
/// at compile time, such as a [FixedString](crate::primitives::FixedString).
/// For primitives and other statically-sized types, refer to [ScannerRead] instead.
pub trait ScannerReadVar<const N: usize> {
    /// Converts the little-endian bytes supplied to this type.
    fn from_sized_le(bytes: [u8; N]) -> Self;
}

/// Walks through a byte buffer, reading it sequentially, keeping a cursor
/// to keep track of direction, and converting the read results to a defined
/// type.
pub struct Scanner<'a> {
    bytes: &'a [u8],
    position: usize,
    reference: Option<*const u8>,
}

impl<'a> Scanner<'a> {
    /// Constructs a new [Scanner] using a supplied byte buffer.
    pub fn new(bytes: &'a [u8]) -> Scanner<'a> {
        Self {
            bytes,
            position: 0,
            reference: None,
        }
    }

    /// Constructs a new [Scanner] using a supplied byte buffer
    /// and pointer.
    pub fn new_with_ref(ptr: *const u8, bytes: &'a [u8]) -> Scanner<'a> {
        Self {
            bytes,
            position: 0,
            reference: Some(ptr),
        }
    }

    /// Gets the pointer/reference.
    pub fn get_ref(&self) -> Option<*const u8> {
        self.reference
    }

    /// Reads a constant number of bytes, `N`, from the buffer.
    ///
    /// An `Option<T>` is returned because there is no guarantee the buffer can supply `N`
    /// bytes.
    ///
    /// ## Panics
    /// This function can panic when:
    /// - The position of the [Scanner] in the buffer overflows [the 32-bit unsigned integer limit](u32::MAX).
    pub fn read_buffer<const N: usize>(&mut self) -> Option<[u8; N]> {
        let res = self.bytes.get(self.position..self.position + N);
        if res.is_none() {
            return None;
        }

        self.position += N;

        let res = res.unwrap(); // unreachable panic
        Some(res.try_into().unwrap()) // unreachable panic
    }

    /// Reads a [ScannerRead]-compatible type from the buffer.
    ///
    /// More specifically, the value of [Size](ScannerRead::SIZE) is used as the amount
    /// of bytes to read, and the result is mapped to the supplied type using the
    /// [casting function](ScannerRead::from_sized_le).
    ///
    /// An `Option<T>` is returned because there is no guarantee the buffer can supply `N`
    /// bytes.
    ///
    /// ## Panics
    /// Refer to [read_buffer](Self::read_buffer) for more information regarding panics.
    pub fn read<T>(&mut self) -> Option<T>
    where
        T: ScannerRead,
        [(); T::SIZE]:,
    {
        self.read_buffer::<{ T::SIZE }>()
            .map(|b| T::from_sized_le(b))
    }

    /// Reads a [ScannerReadVar]-compatible type from the buffer.
    ///
    /// More specifically, the value of `N` is used as the amount
    /// of bytes to read, and the result is mapped to the supplied type using the
    /// [casting function](ScannerRead::from_sized_le).
    ///
    /// An `Option<T>` is returned because there is no guarantee the buffer can supply `N`
    /// bytes.
    ///
    /// ## Panics
    /// Refer to [read_buffer](Self::read_buffer) for more information regarding panics.
    pub fn read_var<T, const N: usize>(&mut self) -> Option<T>
    where
        T: ScannerReadVar<N>,
    {
        self.read_buffer::<N>().map(|b| T::from_sized_le(b))
    }

    /// Skips `N` words by adding `N*2` to the cursor.
    #[inline]
    pub fn skip_words<const N: usize>(&mut self) {
        self.position += N * 2;
    }

    /// Skips `N` bytes by adding `N` to the cursor.
    #[inline]
    pub fn skip<const N: usize>(&mut self) {
        self.position += N;
    }
}

// Implement the ScannerRead trait for static-sized types

impl ScannerRead for u64 {
    const SIZE: usize = 8;

    fn from_sized_le(bytes: [u8; Self::SIZE]) -> Self {
        Self::from_le_bytes(bytes)
    }
}

impl ScannerRead for u32 {
    const SIZE: usize = 4;

    fn from_sized_le(bytes: [u8; Self::SIZE]) -> Self {
        Self::from_le_bytes(bytes)
    }
}

impl ScannerRead for u16 {
    const SIZE: usize = 2;

    fn from_sized_le(bytes: [u8; Self::SIZE]) -> Self {
        Self::from_le_bytes(bytes)
    }
}

impl ScannerRead for u8 {
    const SIZE: usize = 1;

    fn from_sized_le(bytes: [u8; Self::SIZE]) -> Self {
        Self::from_le_bytes(bytes)
    }
}

impl ScannerRead for bool {
    const SIZE: usize = 1;

    fn from_sized_le(bytes: [u8; Self::SIZE]) -> Self {
        let val = bytes[0];
        Self::try_from(val).expect("expected a valid byte representation of a bool")
    }
}
