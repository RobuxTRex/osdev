bits 16
org 0x8000

jmp main

%include "compatible.asm"
%include "log.asm"

main:
    xor     ax, ax
    mov     ds, ax
    mov     es, ax

    call    newline
    mov     cx, init_string_len
    mov     bp, init_string
    add     dh, 1                   ; increment column by one to separate from BIOS text
    call    print

    call    check_compatibility

    cli
.hang:
    hlt
    jmp .hang

init_string: 
    db "Performing basic initialization...", 0
    
init_string_len: equ $ - init_string - 1
