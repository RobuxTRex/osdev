ENTRY(_start)

SECTIONS
{
    /* BIOS boot sector */
    .boot 0x7c00 :
    {
        KEEP(*(.text._start))
    }

    /* Validate sector size & entry offset to avoid UB */
    ASSERT(_start == 0x7c00, "_start must be at offset 0x7c00")
    ASSERT(ADDR(.boot) + SIZEOF(.boot) <= 0x7DFE, "stage 1 instructions exceed 510 bytes - UB!")

    /* Insert BIOS signature 0x55 0xaa */
    .sig 0x7dfe :
    {
        SHORT(0xaa55)
    }

    /* Begin stage 2 - FOR NOW */
    .text 0x8000 : ALIGN(4K)
    {
        KEEP(*(.stage2))
        *(.text .text.*)
    }

    /* Validate stage 2 entry point to avoid UB */
    ASSERT(_init == 0x8000, "stage 2 entry offset must be 0x8000")

    .rodata : ALIGN(4K) {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(4K) {
        *(.data .data.*)
    }

    .bss : ALIGN(4K) {
        *(.bss .bss.*)
        *(COMMON)
    }

    /DISCARD/ : {
        *(.eh_frame)
        *(.comment)
    }
}
