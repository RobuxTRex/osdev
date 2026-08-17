use core::arch::asm;

macro_rules! idt_append {
    ($idt:ident, $int:ident) => {
        $idt.append(crate::int::IDTEntry::new(
            (crate::int::vectors::$int as *const u32) as u32,
            KERNEL_CS,
            INT_GATE,
        ))
    };
}

const KERNEL_CS: u16 = 0x08;
const INT_GATE: u8 = 0x8E; // present, ring 0, 32-bit int gate

#[repr(C, packed)]
pub struct IDTEntry {
    pub base_low: u16,

    /// The kernel segment.
    pub sel: u16,

    /// Always zero.
    pub null: u8,

    /// IDT flags.
    pub flags: u8,

    pub base_high: u16,
}

#[repr(C)]
pub struct IDT<const N: usize> {
    entries: [IDTEntry; N],
    cursor: usize,
}

#[repr(C, packed)]
pub struct IDTReference {
    pub limit: u16,
    /// 32-bit address of the IDT entries array.
    pub base: u32,
}

impl IDTEntry {
    pub fn new(base: u32, sel: u16, flags: u8) -> Self {
        Self {
            base_low: (base & 0xFFFF) as u16,
            base_high: ((base >> 16) & 0xFFFF) as u16,
            sel,
            null: 0,
            flags,
        }
    }

    pub fn null() -> Self {
        Self {
            base_low: 0,
            base_high: 0,
            sel: 0,
            null: 0,
            flags: 0,
        }
    }
}

impl<const N: usize> IDT<N> {
    /// Creates a new [IDT] with all entries being null.
    pub fn new() -> Self {
        IDT {
            entries: core::array::from_fn(|_| IDTEntry::null()),
            cursor: 0,
        }
    }

    /// Appends a new [IDTEntry] to this [IDT].
    pub fn append(&mut self, entry: IDTEntry) {
        self.entries[self.cursor] = entry;
        self.inc_cursor::<1>();
    }

    /// Skips `X` amount of entries, leaving them null.
    pub fn skip<const X: usize>(&mut self) {
        self.inc_cursor::<X>();
    }

    /// Installs the IDT to the CPU, consuming this instance in the
    /// process.
    ///
    /// # Safety
    /// - `self` must live for `'static` - the CPU maintains a raw pointer to
    /// `self.entries` and dereferences it every interrupt for as long as the
    /// IDT is loaded, so the caller must guarantee the memory is never freed
    /// and/or reused.
    pub unsafe fn install(&'static self) {
        let reference = IDTReference {
            limit: ((size_of::<IDTEntry>() * N) - 1) as u16,
            base: self.entries.as_ptr() as u32,
        };

        unsafe {
            asm!(
                "lidt [{}]",
                in(reg) &reference,
                options(readonly, nostack),
            )
        }
    }

    /// Safely increments the cursor, with a panic occurring
    /// if the new value overflows the size of the IDT.
    #[inline(always)]
    fn inc_cursor<const X: usize>(&mut self) {
        // if cursor + increment > size of the IDT
        if self.cursor + X > N {
            panic!(
                "IDT cursor overflown the bounds of the IDT at {} (inc {}; bounds ..{})",
                self.cursor, X, N
            );
        }
        self.cursor += X;
    }
}

pub fn build_idt<const N: usize>(idt: &mut IDT<N>) {
    idt_append!(idt, divide_by_zero); // 0
    idt_append!(idt, debug); // 1
    idt_append!(idt, nmi); // 2
    idt_append!(idt, breakpoint); // 3
    idt_append!(idt, overflow); // 4
    idt_append!(idt, bound_range); // 5
    idt_append!(idt, invalid_opcode); // 6
    idt_append!(idt, device_not_available); // 7
    idt_append!(idt, double_fault); // 8

    idt.skip::<1>(); // 9 [RESERVED]

    idt_append!(idt, invalid_tss); // 10
    idt_append!(idt, segment_not_present); // 11
    idt_append!(idt, stack_segment_fault); // 12
    idt_append!(idt, general_protection_fault); // 13
    idt_append!(idt, page_fault); // 14

    idt.skip::<1>(); // 15 [RESERVED]

    idt_append!(idt, x87_fp); // 16
    idt_append!(idt, alignment_check); // 17
    idt_append!(idt, machine_check); // 18
    idt_append!(idt, simd_fp); // 19

    idt.skip::<12>(); // 20->32 [RESERVED]

    // IRQs / User Vectors
    idt.skip::<32>(); // 32->64 [RESERVED]
}
