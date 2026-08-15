%ifndef DRIVE_ASM
%define DRIVE_ASM

%include "devices/serial.asm"

section .data
    drive_extensions_bitmask:       db 0        ; bitmask containing drive extension support values (INT 13h, 41)
    drive_extensions_major_version: db 0        ; major version of drive extension support
    lba_support:                    db 0        ; whether LBA is supported

section .text

;
; get_drive_extensions: gets drive extensions for the boot drive using a BIOS interrupt.
;
; REQUIRED:
;   [boot_drive] = DL value at bootloader entry
;
; IN:
;   
;
; OUT:
;   AH = error code if failure
;   CF = set if unsupported or on failure
;
; CLOBBERS:
;   AX, DX, CL, DL, CF
;
get_drive_extensions:
    clc                                                 ; clear CF

    ; call interrupt
    push        bx                                      ; save BX value to comply with CC
    mov         ah, 0x41                                ; check extensions present
    mov         dl, [boot_drive]                        ; boot drive index
    mov         bx, 0x55AA                              ; to be flipped.. i guess?
    int         13h                                     ; call BIOS interrupt
    xor         dl, dl                                  ; discard boot drive value
    jc          .cf_set                                 ; extensions not present

    cmp         bx, 0xAA55                              ; verify BIOS flipped BX input
    jne         .error                                  ; jump if it didn't
    pop         bx                                      ; restore BX value to comply with CC

    mov         [drive_extensions_major_version], al    ; store the drive extension major version
    mov         [drive_extensions_bitmask], cl          ; store the drive extension bitmask

    ret
.error:
    stc
.cf_set:
    pop         bx                                      ; restore BX value to comply with CC
    ret

;
; check_lba_support: checks whether the boot drive supports LBA or must fallback 
;                       to legacy CHS addressing.
;
; REQUIRED:
;   [drive_extensions_bitmask] = bitmask containing drive extension features for the boot drive
;
; IN:
;   
;
; OUT:
;   AH = whether LBA is supported
;
; CLOBBERS:
;   AH
;
check_lba_support:
    mov         ah, [drive_extensions_bitmask]  ; copy bitmask to the AH register
    and         ah, 0001b                       ; retrieve bit 1 only
    mov         [lba_support], ah               ; store LBA support result in global
    
    ret

%endif
