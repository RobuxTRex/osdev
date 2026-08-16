%ifndef LONG_ASM
%define LONG_ASM

%include "cpu/cpuid.asm"

section .data
    long_mode_supported: db 0     ; 0 = no, 1 = yes

section .text

;
; detect_long_mode: uses bit 29 on the extended EDX CPUID feature mask to determine whether long mode
;                   is supported or not.
;
; REQUIRED:
;   [cpuid_ext_supported] = 1
;   [cpuid_ext_features_edx] = global bitmask set by the detect_cpuid routine
;
; IN:
;   
;
; OUT:
;   AH = set if long mode is supported
;
; CLOBBERS:
;   EDX, AH
;
detect_long_mode:
    test    byte [cpuid_ext_supported], 1   ; check if extended CPUID leaves are supported
    jz      .unsupported                    ; they are unsupported :C

    mov     edx, [cpuid_ext_features_edx]   ; load extended CPUID features into EDX
    shr     edx, 29                         ; shift 29 bits right
    and     edx, 1                          ; AND bit 1 (prev. bit 29)
    mov     ah, dl                          ; move result to AH (will always be in lower 8 bits)

    mov     [long_mode_supported], ah       ; record result in global

    ret
.unsupported:
    xor     ah, ah                          ; discard AH; long mode is not supported
    mov     [long_mode_supported], ah       ; record result in global
    ret

%endif
