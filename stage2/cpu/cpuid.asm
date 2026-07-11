%ifndef CPUID_ASM
%define CPUID_ASM

section .data
    cpuid_supported     db 0        ; 0 = no, 1 = yes
    cpuid_max_leaf      dd 0
    cpuid_features_edx  dd 0
    cpuid_features_ecx  dd 0

;
; detect_cpuid: sets AL = 1 if CPUID is supported, 
; else 0 if not. Also stores result in [cpuid_supported]
;
detect_cpuid:
    pushfd                  ; save EFLAGS
    pushfd                  ; store EFLAGS

    pop     eax             ; eax = orignal flags
    mov     ecx, eax        ; maintain a copy to compare later
    xor     eax, 0x200000   ; flip bit 21 (CPUID flag)
    push    eax
    popfd                   ; try to load back modified flags
    pushfd
    pop     eax             ; read back whatever the CPU actually maintained
    popfd                   ; restore the original CPU flags from the very first push

    xor     eax, ecx        ; if bit 21 has changed, this bit will be set
    and     eax, 0x200000
    shr     eax, 21         ; eax = 1 if CPUID is supported

    mov     [cpuid_supported], al
    
    ret

;
; configures CPUID max leaf and feature bit values.
; assumes the current CPU supports CPUID.
;
configure_cpuid:
    xor     eax, eax
    cpuid
    mov     [cpuid_max_leaf], eax

    mov     eax, 1
    cpuid
    mov     [cpuid_features_ecx], ecx
    mov     [cpuid_features_edx], edx
    
    ret

%endif
