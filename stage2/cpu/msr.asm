%ifndef MSR_ASM
%define MSR_ASM

%include "cpu/cpuid.asm"

section .data
    msr_supported     db 0        ; 0 = no, 1 = yes

;
; detect_msr: sets AH = 1 if CPUID is supported, 
; else 0 if not. also sets [msr_supported].
;
; TODO: actually... store this somewhere?
; TODO: this is not really tested yet FYI
detect_msr:
    mov [cpuid_features_edx], edx   ; load CPUID features (EDX)

    shr edx, 5                      ; shift 5 right
    and edx, 1                      ; AND bit 1 (prev. bit 5)
    mov ah, edx                     ; move value to AH

    mov [msr_supported], ah         ; record and cache

    ret

%endif
