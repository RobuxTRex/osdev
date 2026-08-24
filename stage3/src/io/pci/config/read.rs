use core::arch::asm;

const CONFIG_ADDRESS_PORT: u32 = 0xCF8;
const CONFIG_DATA_PORT: u32 = 0xCFC;

/// Read result of offset `O` in the PCI configuration space of a device located at B:S:F.
///
/// This reads the whole dword register at the provided offset, but provides an interface
/// to read a byte or word within the dword.
pub struct PciConfigRead(pub u32);

impl PciConfigRead {
    /// Reads a dword at offset from a PCI bus, slot, and function address,
    /// and constructs a [PciConfigRead] with the result.
    #[inline] // We'd really enjoy inlining; this is called potentially hundreds of times on a hot path
    pub fn read(bus: u8, slot: u8, func: u8, offset: u8) -> Self {
        // Convert parameters to unsigned 32-bit integers to be compatible with
        // the following bit shifts. Note that the function signature still requires
        // an unsigned 8-bit integer because a value higher than that is always unsafe.
        let bus = bus as u32;
        let slot = slot as u32;
        let func = func as u32;
        let offset = offset as u32;

        // Create the PCI configuration space address
        // Formatting: bits...
        // 0 through 7 = register offset (must point to consecutive dwords)
        // 8 through 10 = function number
        // 11 through 15 = device number
        // 16 through 23 = bus number
        // 24 through 30 = //
        // 31 = enable bit (always set)
        let address =
            ((bus << 16) | (slot << 11) | (func << 8) | (offset & 0xFC)) as u32 | 0x80000000;
        unsafe {
            asm!(
                "out dx, eax",
                in("edx") CONFIG_ADDRESS_PORT,
                in("eax") address,
            );
        };

        Self::io_wait(); // small delay to give slow systems time

        // Read out the dword result from the data port (register contents)
        let result: u32;
        unsafe {
            asm!(
                "in eax, dx",
                in("edx") CONFIG_DATA_PORT,
                out("eax") result,
            );
        };

        Self(result)
    }

    /// Retrieves the raw dword value of this register.
    ///
    /// This is a more direct way of, and is functionally equivalent to, simply
    /// using `PciConfigRead.0`.
    #[inline(always)]
    pub const fn get(&self) -> u32 {
        self.0
    }

    /// Reads `N` bytes at byte offset `O` from the value of this [PciConfigRead].
    ///
    /// PCI registers often contain multiple values in a singular dword, and this
    /// function allows the values at an offset to be access dynamically. Values are
    /// always byte-aligned.
    ///
    /// The method returns a [u32] because the largest allowed read size (`N`) is 3.
    /// In cases where `N` is 4, prefer the appropriate [get](Self::get) method.
    /// The values of `N` and `O` must be known at compile-time; this is an intentional
    /// limitation because there is no real-world usage for this to be dynamic (the
    /// specification doesn't change mid-execution!).
    ///
    /// # Panics
    /// This panics at compile-time when:
    /// - N is larger than 4 or less than 1;
    /// - The sum of N and O is greater than 4.
    pub const fn read_bytes<const O: u8, const N: u8>(&self) -> u32 {
        let _ = ByteAssert::<O, N>::CHECK;

        // If N==4, we can simply return self.0
        if N == 4 {
            return self.get();
        }

        // Calculate the required bitshift amount to isolate the bytes we want.
        // This should never overflow because O+N cannot be greater than 4 at this point.
        let shift = O * 8;
        let mask = ((1 << (N * 8)) - 1) as u32;

        // Perform the bitshift and apply the bitmask
        (self.get() >> shift) & mask
    }

    /// Reads `N` bits from bit offset `O`.
    ///
    /// # Panics
    /// This panics at compile-time when:
    /// - N is larger than 32 or less than 1;
    /// - The sum of O and N is greater than 32;
    /// - The combination of O and N overruns a byte boundary.
    pub const fn read_bits<const O: u8, const N: u8>(&self) -> u8 {
        let _ = BitAssert::<O, N>::CHECK;

        // If N==8, we can simply return the whole byte the offset is present at.
        // O is guaranteed to be divisible by 8 here because of the byte alignment assert.
        if N == 8 {
            return ((self.get() >> O) & 0xFF) as u8;
        }

        // Calculate the required bitshift amount to isolate the bits we want.
        // This should never overflow because N cannot be greater than 7 at this point.
        let mask = (1 << N) - 1;

        // Perform the bitshift and apply the bitmask
        ((self.get() >> O) & mask) as u8
    }

    #[inline(always)]
    fn io_wait() {
        unsafe {
            asm!(
                "out dx, al",
                in("edx") 0x80,
                in("al") 0u8,
            );
        }
    }
}

impl Into<u32> for PciConfigRead {
    fn into(self) -> u32 {
        self.get()
    }
}

// Const assert pattern for compile-time assertions.
//
// This a similar method to that present before Rust 1.79, used because the 'generic_const_exprs'
// nightly feature (as of now) seems to break standard const logic.

struct BitAssert<const O: u8, const N: u8>;

impl<const O: u8, const N: u8> BitAssert<O, N> {
    const CHECK: () = {
        assert!(
            N >= 1 && N <= 32,
            "expected N to be a value between 1 and 32"
        );

        let sum = O.checked_add(N);
        assert!(
            match sum {
                Some(r) => r <= 32,
                None => false,
            },
            "expected O + N to be less than or equal to 32"
        );
        assert!(
            (O >> 3) == ((O + N - 1) >> 3),
            "expected the combination of O and N to not overrun a byte boundary"
        );
    };
}

struct ByteAssert<const O: u8, const N: u8>;

impl<const O: u8, const N: u8> ByteAssert<O, N> {
    const CHECK: () = {
        assert!(N >= 1 && N <= 4, "expected N to be a value between 1 and 4");
        assert!(
            match O.checked_add(N) {
                Some(r) => r <= 4, // A result of 4 only occurs when O=0, N=4, which returns the input value
                None => false,
            },
            "expected O + N to be less than or equal to 4"
        );
    };
}
