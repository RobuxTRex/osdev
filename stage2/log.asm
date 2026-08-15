%ifndef LOG_ASM
%define LOG_ASM

section .rodata
    serial_prefix_print:
        db "[LOG] ", 0

    serial_prefix_warn:
        db "[WARN] ", 0

    serial_prefix_error:
        db "[ERROR] ", 0

section .data
    cursor_row db 0                 ; software-tracked cursor row; starts at 0 after cursor reset in boot.asm

%include "devices/serial.asm"

section .text

;
; MACRO olog: internal logging macro that logs string %1 of length %2 to routine %3
;
; PARAMETERS:
;   %1 = memory location of string to log
;   %2 = length of string, excluding NULL-terminator
;   %3 = routine to log with (print/warn/error)
;
; CLOBBERS:
;   DX, CX, AX, ES
;
%macro olog 3
    push    bp                      ; save BP to comply with CC

    mov     cx, %2                  ; length of error
    mov     bp, %1                  ; error string
    xor     ax, ax                  ; zero ah register for zero'ing es
    mov     es, ax                  ; segment 0
    call    %3

    pop     bp                      ; restore BP to comply with CC
%endmacro

;
; MACRO oprint: prints white text of string %1 and length %2 to the output
;
; PARAMETERS:
;   %1 = memory location of string to print
;   %2 = length of string, excluding NULL-terminator
;
; CLOBBERS:
;   DX, CX, AX, ES
;
%macro oprint 2
    olog    %1, %2, print
%endmacro

;
; MACRO owarn: prints yellow text of string %1 and length %2 to the output
;
; PARAMETERS:
;   %1 = memory location of string to warn
;   %2 = length of string, excluding NULL-terminator
;
; CLOBBERS:
;   DX, CX, AX, ES
;
%macro owarn 2
    olog    %1, %2, warn
%endmacro

;
; MACRO oerror: prints red text of string %1 and length %2 to the output, and then
;               hangs the CPU.
;
; PARAMETERS:
;   %1 = memory location of string to error
;   %2 = length of string, excluding NULL-terminator
;
; CLOBBERS:
;   DX, CX, AX, ES
;
%macro oerror 2
    olog    %1, %2, error
%endmacro

;
; write_line: internal helper that writes a string to the screen, then advances to the next row.
;
; REQUIRED:
;   
;
; IN:
;   CX = length of the string to print
;   BL = string color
;   ES:BP = location of the string to print
;
; OUT:
;   
;
; CLOBBERS:
;   AX, DX
;
write_line:
    push    bx                      ; save color to preserve across the position call

    ; directly set the cursor to (row, 0), ignoring the BIOS
    xor     al, al                  ; page 0
    mov     dh, [cursor_row]        ; set row
    xor     dl, dl                  ; column 0
    call    set_cursor_position     ; set cursor position

    pop     bx                      ; restore color from stack

    mov     ah, 0x13                ; write string to screen function
    xor     al, al                  ; write mode 0 - BIOS is not allowed to move cursor
    xor     bh, bh                  ; page number 0
    int     10h                     ; call interrupt to write string

    inc     byte [cursor_row]       ; always advance a singular row
    
    ret

;
; set_cursor_position: sets the current cursor position using a BIOS interrupt.
;
; REQUIRED:
;   
;
; IN:
;   AL = page number
;   DH = cursor row
;   DL = cursor column
;
; OUT:
;   
;
; CLOBBERS:
;   AH
;
set_cursor_position:
    push    bx                      ; save BX to comply with CC

    ; set cursor position
    mov     bh, al                  ; move page number from input to target register
    mov     ah, 0x02                ; AH = 2 -> set cursor position (10h)
    int     10h                     ; call interrupt

    pop     bx                      ; restore BX to comply with CC

    ret

;
; print: writes white text to the screen using a BIOS interrupt, and increments
;        the cursor column.
;
; REQUIRED:
;   
;
; IN:
;   CX = length of the string to print
;   ES:BP = location of the string to print
;
; OUT:
;   
;
; CLOBBERS:
;   AX, DX
;
print:  
    push        bx                          ; save BX to comply with CC

    oserialstr  serial_prefix_print         ; prepend prefix to serial output
    call        serial_write_string_esbp    ; write string to serial (converts ES:BP to DS:SI)

    ; write string
    mov         bl, 0x0F                    ; set color to white
    call        write_line                  ; write string

    pop         bx                          ; restore BX to comply with CC

    ret

;
; warn: writes yellow text to the screen using a BIOS interrupt, and increments
;        the cursor column.
;
; REQUIRED:
;   
;
; IN:
;   CX = length of the string to warn
;   ES:BP = location of the string to warn
;
; OUT:
;   
;
; CLOBBERS:
;   AX, DX
;
warn:
    push    bx                          ; save BX to comply with CC

    oserialstr  serial_prefix_warn      ; prepend prefix to serial output
    call    serial_write_string_esbp    ; write string to serial (converts ES:BP to DS:SI)

    ; write string
    mov     bl, 0x0E                    ; set color to yellow
    call    write_line                  ; write string

    pop     bx                          ; restore BX to comply with CC

    ret

;
; error: writes red text to the screen using a BIOS interrupt and hangs.
;
; REQUIRED:
;   
;
; IN:
;   CX = length of the string to error
;   ES:BP = location of the string to error
;
; OUT:
;   
;
; CLOBBERS:
;   AX, DX
;
; NOTE: this routine ALWAYS hangs
;
error:
    push    bx                          ; save BX to comply with CC

    oserialstr  serial_prefix_error     ; prepend prefix to serial output
    call    serial_write_string_esbp    ; write string to serial (converts ES:BP to DS:SI)

    inc     [cursor_row]                ; increment to create a 1 gap

    ; write string
    mov     bl, 0x0C                    ; set color to red
    call    write_line                  ; write string

    pop     bx                          ; restore BX to comply with CC

.continue:
    cli
.hang:
    hlt
    jmp     .hang

%endif
