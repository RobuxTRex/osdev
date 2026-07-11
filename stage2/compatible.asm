%ifndef COMPATIBLE_ASM
%define COMPATIBLE_ASM

%include "log.asm"
%include "cpu/cpuid.asm"
;%include "devices/pci.asm"

section .data
    cpuid_error: 
        db "Your CPU is unsupported because of a lack of CPUID support!", 0

    cpuid_length: equ $ - cpuid_error - 1

;
; validates CPU's compatibility with the kernel.
; if an incompatibility is recognised, it will halt the loader and log an error.
;
check_compatibility:

    ; check CPUID support
%ifdef FORCE_NO_CPUID
    ; test: pretend detection failed, skipping real probing
    mov     byte [cpuid_supported], 0
%else
    ; real detection (production)
    call    detect_cpuid
%endif

    cmp     byte [cpuid_supported], 0
    je      .no_cpuid_available

    xor     ah, ah
    ret

.no_cpuid_available:
    call    newline
    mov     cx, cpuid_length        ; length of error
    mov     bp, cpuid_error         ; error string
    xor     ax, ax                  ; zero ah register for zero'ing es
    mov     es, ax                  ; segment 0
    add     dh, 1                   ; create gap
    call    log_error

%endif
