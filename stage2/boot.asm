bits 16
org 0x8000

main:
    xor     ax, ax
    mov     ds, ax
    mov     es, ax

    call    PrintInitString

    cli
.hang:
    hlt
    jmp .hang

PrintInitString:
    ; cli is assumed to have already been called by the time this is executed

    ; get page column info
    mov     ah, 0x03                ; AH = 3 -> page info (10h)
    xor     bh, bh                  ; BH = 0 -> default page
    int     10h

    ; write string

    mov     ah, 0x13                ; AH = 19 -> write string function (10h)
    mov     al, 0x01                ; AL = 1 -> write mode
    xor     bh, bh                  ; BH = 0 -> default page
    mov     bl, 0x02                ; BL = 2 -> green :3
    mov     cx, init_string_len     ; set the string length to the pre-calculated length of the init string
    add     dh, 1                   ; add 1 to the current column
    mov     bp, init_string         ; ES:BP to location of the init string
    int     10h
    jc      write_error

    ret

write_error:
    cli
.hang:
    hlt
    jmp     .hang

init_string: 
    db "Performing basic initialization...", 0

init_string_len: equ $ - init_string - 1        ; determines the string length for CX
