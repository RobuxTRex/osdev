%ifndef TARGET_ASM
%define TARGET_ASM

%include "cpu/long.asm"
%include "devices/serial.asm"

;
; setup_long_mode_hint: declare to the CPU (AMD) that the target operating mode is mixed, and could
;                       either be protected mode or long mode.
;
; REQUIRED:
;   
;
; IN:
;   
;
; OUT:
;   
;
; CLOBBERS:
;   CF
;
setup_long_mode_hint:
    test        byte [long_mode_supported], 1   ; check if long mode is even supported
    jz          .done                           ; if not, don't even bother

    push        ax                              ; preserve AX for simplicity
    push        bx                              ; preserve BX as per CC

    mov         ax, 0xEC00                      ; function code
    mov         bl, 0x03                        ; mixed mode target; kernel will switch to long mode if supported
    int         0x15                            ; call interrupt
    ; result is disregarded

    oserialstr  .success_str

    pop         ax                              ; restore AX
    pop         bx                              ; restore BX as per CC
.done:
    ret

.success_str: db "Successfully declared a mixed mode target intention to the BIOS!", 0x0D, 0x0A, 0

%endif
