%ifndef DRIVE_ASM
%define DRIVE_ASM

%include "devices/serial.asm"

section .data
    drive_cx_bitmask: db 0

;
; get_drive_extensions: checks whether drive extensions are present using
;                       interrupt 13h, AH -> 41h
;
; input -> none, however [boot_drive] variable must be set
;
; returns -> CF set when not present, clear when present,
;            AH contains error code if applicable, else major version number
;            CX returns bitmask with extension support; also set in [drive_cx_bitmask] variable
;
get_drive_extensions:
    cli
    clc

    mov si, .str
    call serial_write_string

    mov ah, 0x41            ; check extensions present
    mov dl, [boot_drive]    ; boot drive index
    mov bx, 0x55
    int 13h

    ; verify BIOS flipped BX input
    cmp bx, 0xAA55
    jne .not_flipped

    sti
    ret
.not_flipped:
    stc                     ; something went wrong
    ret
.str: db "Retrieving present drive extensions...", 0x0D, 0x0A, 0

%endif
