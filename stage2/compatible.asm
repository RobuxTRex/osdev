%ifndef COMPATIBLE_ASM
%define COMPATIBLE_ASM

%include "log.asm"
%include "cpu/cpuid.asm"
%include "devices/drive.asm"

section .rodata
    cpuid_error: 
        db "Your CPU is unsupported because of a lack of CPUID support!", 0

    cpuid_length: equ $ - cpuid_error - 1

    lba_error:
        db "Your system does not support LBA addressing!", 0
    
    lba_length:   equ $ - lba_error - 1

;
; validates CPU's compatibility with the kernel.
; if an incompatibility is identified, it will halt the loader and log an error.
;
check_compatibility:
    mov si, .str
    call serial_write_string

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

    ; check packet structure support (required for LBA)
    call    get_drive_extensions
    and     cx, 00000001b           ; AND with mask on 1st bit only
    cmp     cx, 0                   ; check if bit 1 is set
    je      .no_lba_support         ; LBA is not supported, CHS only, throw error

    ;xor     ah, ah
    ret
.no_cpuid_available:
    call    newline
    mov     cx, cpuid_length        ; length of error
    mov     bp, cpuid_error         ; error string
    xor     ax, ax                  ; zero ah register for zero'ing es
    mov     es, ax                  ; segment 0
    add     dh, 1                   ; create gap
    call    log_error
    jmp     .continue               ; unreachable?
.no_lba_support:
    call    newline
    mov     cx, lba_length          ; length of error
    mov     bp, lba_error           ; error string
    xor     ax, ax                  ; zero ah register for zero'ing es
    mov     es, ax                  ; segment 0
    add     dh, 1                   ; create gap
    call    log_error
    jmp     .continue               ; unreachable?
.str: db "Verifying initial system compatibility metrics...", 0x0D, 0x0A, 0
.continue:

%endif
