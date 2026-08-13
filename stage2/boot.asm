bits 16
org 0x8000

jmp main

%include "compatible.asm"
%include "log.asm"
%include "cpu/a20.asm"
%include "devices/serial.asm"

section .data
    init_message: 
        db "Performing basic initialization...", 0x0D, 0x0A, 0
        
    init_message_len: equ $ - init_message

    boot_drive: db 0

main:
    ; cache boot_drive
    mov     [boot_drive], dx

    ; ensure registers are usable
    xor     ax, ax
    mov     ds, ax
    mov     es, ax

    ; initialize serial devices
    call serial_init

    ; print initialization string
    call    newline
    mov     cx, init_message_len
    mov     bp, init_message
    inc     dh                      ; increment column by one to separate from BIOS text
    call    print

    ; check system compatibility before continuing;
    ; errors and halts if incompatible
    call    check_compatibility

    ; check and set the A20 line
    call    get_a20_state
    cmp     ax, 1
    je      .continue_a20

    call enable_a20

.continue_a20:
    cli
.hang:
    hlt
    jmp .hang
