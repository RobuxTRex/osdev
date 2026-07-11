bits 16
org 0x8000

jmp main

%include "compatible.asm"
%include "log.asm"
%include "cpu/a20.asm"

main:
    ; ensure registers are stable
    xor     ax, ax
    mov     ds, ax
    mov     es, ax

    ; print initialization string
    call    newline
    mov     cx, init_string_len
    mov     bp, init_string
    add     dh, 1                   ; increment column by one to separate from BIOS text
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

init_string: 
    db "Performing basic initialization...", 0
    
init_string_len: equ $ - init_string - 1
