%ifndef SERIAL_ASM
%define SERIAL_ASM

section .text

; Universal location of the COM1 serial port
%define COM1 0x3F8

;
; MACRO outb: copies value of %2 to the I/O port located at %1
;
; PARAMETERS:
;   %1 = location of the I/O port to copy to (must be in processor I/O address space)
;   %2 = source to copy into the I/O port
;
; CLOBBERS:
;   AL, DX
;
%macro outb 2
    mov     dx, %1          ; move operand 1 into I/O port source
    mov     al, %2          ; move operand 2 into value to copy
    out     dx, al          ; copy value in AL to I/O port located at DX
%endmacro

;
; MACRO inb: copies value of the I/O port located at %1 into AL
;
; PARAMETERS:
;   %1 = location of the I/O port to copy from (must be in processor I/O address space)
;
; OUT:
;   AL = value copied from the I/O port
;
; CLOBBERS:
;   DX
;
%macro inb 1
    mov     dx, %1          ; move operand 1 into I/O port soure
    in      al, dx          ; copy value in I/O port located at DX into AL
%endmacro

;
; MACRO oserialstr: writes string located at %1 to the COM1 serial port
;
; PARAMETERS:
;   %1 = memory location of the string to write
;
; CLOBBERS:
;   AX, DX
;
; NOTE: this routine depends on serial_write_char, which waits until the line status register is empty 
;       IF it is not already.
;
%macro oserialstr 1
    push si                             ; save SI (CC)
    mov si, %1                          ; write string source to SI
    call serial_write_string            ; write string contents to serial output
    pop si                              ; restore SI (CC)
%endmacro

;
; serial_init: initializes the serial device on COM1 if connected.
;
; REQUIRED:
;   
;
; IN:
;   
;
; OUT:
;   CF = set if serial initialization failed
;
; CLOBBERS:
;   AL, DX, CF
;
init_serial:
    clc                     ; clear carry flag

    outb    COM1 + 1, 0x00  ; disable all interrupts
    outb    COM1 + 3, 0x80  ; enable DLAB (set daub rate divisor)
    outb    COM1 + 0, 0x03  ; set divisor to 3 (lo byte) 38400 baud
    outb    COM1 + 1, 0x00  ;                  (hi byte)
    outb    COM1 + 3, 0x03  ; 8 bits, no parity, one stop bit
    outb    COM1 + 2, 0xC7  ; enable FIFO, clear them, with 14-byte threshold
    outb    COM1 + 4, 0x0B  ; IRQs enabled, RTS/DSR set
    outb    COM1 + 4, 0x1E  ; set in loopback mode, test the serial chip
    
    outb    COM1 + 0, 0xAE  ; test serial chip (send byte 0xAE)
    inb     COM1 + 0        ; read value on serial port   
    cmp     al, 0xAE        ; compare if the value matches what we sent (in loopback mode)
    jne     .failed         ; if NOT, setup went wrong and we set carry flag

    ; if not faulty set in normal operation mode
    ; (non-loopback, IRQs enabled, OUT#1, OUT#2 enabled)
    outb    COM1 + 4, 0x0F  ; set in normal mode

    ret
.failed:
    stc                     ; set carry flag
    ret

;
; serial_write_char: writes a singular byte ASCII character to the COM1 serial port
;
; REQUIRED:
;   init_serial be run BEFORE this routine
;
; IN:
;   AH = ASCII character to write to serial
;
; OUT:
;   
;
; CLOBBERS:
;   AX, DX
;
; NOTE: this routine waits until the line status register is empty IF it is not already.
;
serial_write_char:
.wait:
    inb     COM1 + 5        ; read line status register
    test    al, 0x20        ; is transit holding register empty?
    jz      .wait           ; if it is not, re-run this subroutine (perpetually wait until empty)
.continue:
    mov     al, ah          ; move character into AL
    mov     dx, COM1        ; serial write I/O port location
    out     dx, al          ; send character

    ret

;
; serial_write_string: writes a NULL-terminated ASCII string to the COM1 serial port.
;                      The string must be referenced in DS:SI.
;
; REQUIRED:
;   init_serial be run BEFORE this routine
;
; IN:
;   DS:SI = location of ASCII string to write; must be NULL-terminated
;
; OUT:
;   
;
; CLOBBERS:
;   AX, DX
;
; NOTE: this routine depends on serial_write_char, which waits until the line status register is empty 
;       IF it is not already.
;
serial_write_string:
    lodsb                           ; load DS:SI into AL
    test    al, al                  ; AND of character loaded
    jz      .done                   ; if the character is a NULL terminator (0x00), we're done!!

    mov     ah, al                  ; moves the character into AH
    call    serial_write_char       ; writes the character in AH to serial
    jmp     serial_write_string     ; loop, repeating until NULL terminator is found
.done:
    ret                             ; NULL terminator has been reached

;
; serial_write_string_esbp: writes a NULL-terminated ASCII string to the COM1 serial port.
;
; REQUIRED:
;   init_serial be run BEFORE this routine
;
; IN:
;   ES:BP = location of ASCII string to write; must be NULL-terminated
;
; OUT:
;   
;
; CLOBBERS:
;   AX, DX
;
; NOTE: this routine waits depends on serial_write_char, until the line status register is empty 
;       IF it is not already.
;
serial_write_string_esbp:
    push    ds                      ; save DS to comply with CC
    push    si                      ; save SI to comply with CC

    ; swap ES:BP to DS:SI
    mov     ax, es                  ; move ES to intermediary register
    mov     ds, ax                  ; move ES (AX) to DS (swaps)
    mov     si, bp                  ; move SI to BP (swaps)

    ; write
    call    serial_write_string     ; write string as usual (but located at DS:SI)

    pop     si                      ; restore DS to comply with CC
    pop     ds                      ; restore SI to comply with CC

    ret

[BITS 32]

;
; 32 BITS
; MACRO oserialstr32: writes string located at %1 to the COM1 serial port
;
; PARAMETERS:
;   %1 = memory location of the string to write
;
; CLOBBERS:
;   AX, DX
;
; NOTE: this routine depends on serial_write_char, which waits until the line status register is empty 
;       IF it is not already.
;
%macro oserialstr32 1
    push esi                            ; save ESI (CC)
    mov esi, %1                         ; write string source to ESI
    call serial_write_string32          ; write string contents to serial output
    pop esi                             ; restore ESI (CC)
%endmacro

;
; 32 BITS
; serial_write_char32: writes a singular byte ASCII character to the COM1 serial port
;
; REQUIRED:
;   init_serial be run BEFORE this routine
;
; IN:
;   AH = ASCII character to write to serial
;
; OUT:
;   
;
; CLOBBERS:
;   AX, DX
;
; NOTE: this routine waits until the line status register is empty IF it is not already.
;
serial_write_char32:
.wait:
    mov     dx, COM1 + 5
    in      al, dx          ; read line status register
    test    al, 0x20        ; is transit holding register empty?
    jz      .wait           ; if it is not, re-run this subroutine (perpetually wait until empty)
.continue:
    mov     al, ah          ; move character into AL
    mov     dx, COM1        ; serial write I/O port location
    out     dx, al          ; send character

    ret


;
; 32 BITS
; serial_write_string32: writes a NULL-terminated ASCII string to the COM1 serial port.
;                        The string must be referenced in DS:ESI.
;
; REQUIRED:
;   init_serial be run BEFORE this routine
;
; IN:
;   DS:ESI = location of ASCII string to write; must be NULL-terminated
;
; OUT:
;   
;
; CLOBBERS:
;   AX, DX
;
; NOTE: this routine depends on serial_write_char32, which waits until the line status register is empty 
;       IF it is not already.
;
serial_write_string32:
    lodsb                           ; load DS:SI into AL
    test    al, al                  ; AND of character loaded
    jz      .done                   ; if the character is a NULL terminator (0x00), we're done!!

    mov     ah, al                  ; moves the character into AH
    call    serial_write_char32     ; writes the character in AH to serial
    jmp     serial_write_string32   ; loop, repeating until NULL terminator is found
.done:
    ret                             ; NULL terminator has been reached

[BITS 16]

%endif
