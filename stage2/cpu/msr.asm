%ifndef MSR_ASM
%define MSR_ASM

%include "cpu/cpuid.asm"

section .data
    msr_supported: db 0        ; 0 = no, 1 = yes

section .text

;
; detect_msr: uses bit 5 on the EDX CPUID feature mask to determine whether MSR
;             is supported or not.
;
; REQUIRED:
;   [cpuid_features_edx] = global bitmask set by the detect_cpuid routine
;
; IN:
;   
;
; OUT:
;   AH = set if MSR is supported
;
; CLOBBERS:
;   EDX, AH
;
detect_msr:
    mov     edx, [cpuid_features_edx]   ; load CPUID features into EDX

    shr     edx, 5                      ; shift 5 right
    and     edx, 1                      ; AND bit 1 (prev. bit 5)
    mov     ah, dl                      ; move result to AH (will always be in lower 8 bits)

    mov     [msr_supported], ah         ; record result in global

    ret

%endif
