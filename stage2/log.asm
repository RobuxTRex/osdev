%ifndef LOG_ASM
%define LOG_ASM

%include "devices/serial.asm"

;
; calls 10h 03h interrupt to get current page column info,
; acting as a newline
;
newline:
    ; get page column info
    mov     ah, 0x03                ; AH = 3 -> page info (10h)
    xor     bh, bh                  ; BH = 0 -> default page
    int     10h

    ret

; 
; sets the cursor position via the 10h 02h
; uses the currently set BH and DX values
;
set_cursor:
    ; set cursor position
    mov ah, 0x02                    ; AH = 2 -> set cursor position (10h)
    int 10h
    
    ret

;
; calls 10h 13h interrupt to print white text to the screen.
; before calling, the following registers MUST be set:
; * CX -> length of string to print
; * ES:BP -> location of string to print
; * DH, DL -> page number; call newline routine for newline
;
; hangs on write error
;
print:
    cli    

    push ds
    push es
    pop  ds                         ; ds = es, so DS:SI now matches ES:BP
    mov  si, bp
    call serial_write_string
    pop  ds                         ; restore caller's ds

    ; write string
    mov     ah, 0x13                ; AH = 19 -> write string function (10h)
    mov     al, 0x01                ; AL = 1 -> write mode
    xor     bh, bh                  ; BH = 0 -> default page
    mov     bl, 0x0F                ; BL = 15 -> white foreground, black background
    int     10h
    jc      error                   ; jump to error loop if write fails

    add     dh, 1                   ; add 1 to the current column
    call    set_cursor              ; set the new cursor position

    sti
    ret

; calls 10h 13h interrupt to print yellow text to the screen.
; before calling, the following registers MUST be set:
; * CX -> length of string to print
; * ES:BP -> location of string to print
; * DH, DL -> page number; call newline routine for newline
;
; hangs on write error
;
warn:
    cli    

    ; write string
    mov     ah, 0x13                ; AH = 19 -> write string function (10h)
    mov     al, 0x01                ; AL = 1 -> write mode
    xor     bh, bh                  ; BH = 0 -> default page
    mov     bl, 0x0E                ; BL = 15 -> yellow foreground, black background
    int     10h
    jc      error                   ; jump to error loop if write fails

    add     dh, 1                   ; add 1 to the current column
    call    set_cursor              ; set the new cursor position

    sti
    ret

;
; calls 10h 13h interrupt to log red text to the screen.
; before calling, the following registers MUST be set:
; * CX -> length of error string to log
; * ES:BP -> location of error string to log
; * DH, DL -> page number; call newline routine for newline
;
; hangs after logging
;
log_error:
    cli    

    ; write error
    mov     ah, 0x13                ; AH = 19 -> write string function (10h)
    mov     al, 0x01                ; AL = 1 -> write mode
    xor     bh, bh                  ; BH = 0 -> default page
    mov     bl, 0x0C                ; BL = 12 -> red foreground, black background
    int     10h

    add     dh, 1                   ; add 1 to the current column
    call    set_cursor              ; set the new cursor position
    
    jmp     error                   ; jump to error loop regardless of interrupt result

error:
    cli
.hang:
    hlt
    jmp     .hang

%endif
