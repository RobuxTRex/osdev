bits 16
org 0x8000

jmp main

%include "features.asm"
%include "info.asm"
%include "log.asm"
%include "devices/serial.asm"
%include "memory/gdt.asm"

section .rodata
    init_message: 
        db "Performing basic initialization...", 0x0D, 0x0A, 0
        
    init_message_len: equ $ - init_message - 3

section .data
    boot_drive: db 0

section .text

main:
    mov     [boot_drive], dl        ; store boot drive indicator in global

    ; ensure registers are usable
    xor     ax, ax
    mov     ds, ax
    mov     es, ax

    ; clear screen, reset cursor position to (0,0)
    xor     ah, ah              ; AH=0 (set video mode)
    mov     al, 0x0003          ; AL=3 (80x25, 16-color text)
    int     10h                 ; call interrupt and clear screen

    ; initialize serial devices
    call    init_serial

    ; print initialization string
    oprint   init_message, init_message_len

    ; setup and configure machine features
    call    setup_features

    ; read stage 3 from disk
    call    load_stage3

    ; populate boot info struct
    call    populate_bootinfo    ; call routine to populate; returns address in EAX
    push    eax                  ; push address to stack; later restored in EBX

    ; == ENTERING PROTECTED MODE
    ; disable interrupts
    cli

    ; construct and install GDT
    call    gdt_install

    ; set CR0.PE=1
    mov     eax, cr0
    or      al, 1               ; set PE (Protection Enable) bit in CR0 (Control Register 0)
    mov     cr0, eax

    jmp     0x08:p_gdt_flush    ; jump to the GDT flush
    ret                         ; unreachable !!

[BITS 32]

p_gdt_flush:
    ; configure our CS
    mov     ax, 0x10            ; 0x10 is the offset in the GDT to our data segment
    mov     ds, ax
    mov     es, ax
    mov     fs, ax
    mov     gs, ax
    mov     ss, ax
    jmp     0x08:p_main         ; jump to our protected main

p_main:
    oserialstr32 .entry_str
.hang:
    hlt
    jmp     .hang

.entry_str: db "Jumped into protected mode! We are now preparing to jump to stage 3...", 0x0D, 0x0A, 0
