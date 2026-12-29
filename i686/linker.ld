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
    .text 0x8000 :
    {
        *(.text .text.*)
    }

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
