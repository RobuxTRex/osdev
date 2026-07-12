%ifndef SERIAL_ASM
%define SERIAL_ASM

%define COM1 0x3F8

%macro outb 2
    mov dx, %1
    mov al, %2
    out dx, al
%endmacro

%macro inb 1
    mov dx, %1
    in al, dx
%endmacro

%macro SERIAL_PRINT 1
    section .rodata
%%str:
    db %1, 0x0D, 0x0A 0 ; inserts newline and null terminator

    section .text
    mov si, %%str
    call serial_write_string
%endmacro

%macro SERIAL_CHAR 1
    mov al, %1
    call serial_write_char
%endmacro

;
; serial_init: initializes the serial device on COM1 if connected.
;
; out -> cf set on error
;
serial_init:
    clc                 ; clear carry flag

    outb COM1 + 1, 0x00 ; disable all interrupts
    outb COM1 + 3, 0x80 ; enable DLAB (set daub rate divisor)
    outb COM1 + 0, 0x03 ; set divisor to 3 (lo byte) 38400 baud
    outb COM1 + 1, 0x00 ;                  (hi byte)
    outb COM1 + 3, 0x03 ; 8 bits, no parity, one stop bit
    outb COM1 + 2, 0xC7 ; enable FIFO, clear them, with 14-byte threshold
    outb COM1 + 4, 0x0B ; IRQs enabled, RTS/DSR set
    outb COM1 + 4, 0x1E ; set in loopback mode, test the serial chip
    outb COM1 + 0, 0xAE ; test serial chip (send byte 0xAE)

    inb COM1 + 0
    cmp al, 0xAE
    jne .failed

    ; if not faulty set in normal operation mode
    ; (non-loopback, IRQs enabled, OUT#1, OUT#2 enabled)
    outb COM1 + 4, 0x0F

    ret
.failed:
    stc                 ; set carry flag
    ret

;
; serial_write_char: writes a single character to the COM1 serial port
;
; al -> character to send (input)
;
serial_write_char:
    push dx
    push ax                 ; save character
.wait:
    mov dx, COM1 + 5        ; line status register
    in al, dx               ; read status
    test al, 0x20           ; is transit holding register empty?
    jz .wait

    pop ax                  ; restore character into al
    mov dx, COM1            ; COM1 data register
    out dx, al              ; send character

    pop dx
    ret

serial_write_string:
    lodsb
    test al, al
    jz .done

    call serial_write_char
    jmp serial_write_string
.done:
    ret

%endif
