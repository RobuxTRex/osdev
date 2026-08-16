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

    ; construct and install GDT
    call    gdt_install
.continue:
    cli
.hang:
    hlt
    jmp .hang
