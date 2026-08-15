%ifndef COMPATIBLE_ASM
%define COMPATIBLE_ASM

%include "log.asm"
%include "cpu/a20.asm"
%include "cpu/cpuid.asm"
%include "cpu/msr.asm"
%include "devices/drive.asm"
%include "devices/pci.asm"

section .rodata
    cpuid_unsupported_error: 
        db "Your CPU is unsupported because of a lack of CPUID support!", 0x0D, 0x0A, 0
    cpuid_unsupported_length: equ $ - cpuid_unsupported_error - 3

    cpuid_config_error:
        db "Unable to configure CPUID!", 0x0D, 0x0A, 0
    cpuid_config_length: equ $ - cpuid_config_error - 3

    drive_extensions_error:
        db "Unable to retrieve drive extensions!", 0x0D, 0x0A, 0
    drive_extensions_length: equ $ - drive_extensions_error - 3

    no_lba_error:
        db "Your system does not support LBA addressing!", 0x0D, 0x0A, 0
    lba_length: equ $ - no_lba_error - 3

section .text

;
; setup_features: handles the detection and configuration of various I/O and CPU features,
;                  and collects them in globals, ready to hand off to the stage 3 of the
;                  bootloader in protected mode.
;
; REQUIRED:
;   [boot_drive] = DL value at bootloader entry
;
; IN:
;   
;
; OUT:
;   
;
; CLOBBERS:
;   
;
setup_features:
    pushad                                  ; push ALL 32-bit registers to the stack (avoids a clobbery mess)

    oserialstr  .entry_str                  ; write entry string to serial

    call        setup_cpuid
    call        setup_drive
    call        setup_pci
    call        setup_a20
    call        setup_msr

    oserialstr  .success_str                ; write success string to serial

    popad                                   ; restore ALL 32-bit registers from the stack

    ret

.entry_str:     db "Detecting and configuring features on this machine...", 0x0D, 0x0A, 0
.success_str:   db "Successfully detected, configured, and set up all necessary features on this machine!", 0x0D, 0x0A, 0

;
; setup_cpuid: verifies the machine is compatible with CPUID, throwing an error
;              and halting bootloader execution if not because of an incompatibility.
;
;              Afterwards, this configures CPUID to supply the bitflag
;              globals with supported features.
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
;   EAX, ECX, EDX, CF
;
setup_cpuid:
    oserialstr  .entry_str                  ; write entry string to serial

    ; check CPUID support
%ifdef FORCE_NO_CPUID
    oserialstr  .bypass_str                 ; write bypass warning string to serial

    ; debug flag that forces the CPUID check to fail, regardless of the real hardware
    mov         byte [cpuid_supported], 0   ; set global to 0
%else
    ; regular code path
    call        detect_cpuid                ; detect CPUID support properly
%endif

    cmp         byte [cpuid_supported], 0   ; check if CPUID is supported
    je          .unsupported                ; if CPUID is unsupported, throw an error to the output and hang

    ; !! cpuid_supported global always set at this point

    oserialstr  .configure_str              ; write config string to serial

    call        configure_cpuid             ; configure CPUID
    jc          .config_fail                ; jump to error if configuring CPUID failed

    ret
.unsupported:
    oerror      cpuid_unsupported_error, cpuid_unsupported_length
    ret
.config_fail:
    oerror      cpuid_config_error, cpuid_config_length
    ret

.entry_str:     db "Verifying the CPU supports CPUID...", 0x0A, 0x0D, 0
.bypass_str:    db "[!!] FORCE_NO_CPUID flag set, meaning the CPUID check will always fail!", 0x0A, 0x0D, 0
.configure_str: db "CPUID is supported! It is now being configured...", 0x0A, 0x0D, 0

;
; setup_drive: gets drive extensions for the boot drive, erroring and hanging if failed.
;              Next, the routine checks whether LBA or CHS is supported by the boot drive.
;              This is crucial because the [future] disk_read routine will use this to
;              determine how to load the stage 3 bootloader (and kernel).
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
;   AX, DX, CL, DL, CF
;
setup_drive:
    oserialstr  .entry_str                  ; write entry string to serial

    ; retrieve drive extensions to check for LBA/CHS support
%ifdef FORCE_NO_DRIVE_EXTS
    oserialstr  .bypass_exts_str            ; write bypass warning string to serial

    ; set the carry flag to simulate failure/exts unsupported
    stc
%else
    ; regular code path
    call        get_drive_extensions        ; call routine
%endif
    jc          .failed                     ; log error and hang on failure

    oserialstr  .addressing_str             ; write LBA/CHS check string to serial

    ; check whether LBA is supported, or CHS must be used instead
%ifdef FORCE_NO_DRIVE_LBA
    oserialstr  .bypass_lba_str             ; write bypass warning string to serial

    xor         ah, ah                      ; zero AH register, simulating LBA being unsupported
%else
    call        check_lba_support           ; call LBA check routine
%endif
    cmp         ah, 0                       ; compare the result to 0 (meaning unsupported)
    je          .unsupported                ; LBA is not supported (CHS only) throw error
.supported:
    oserialstr  .supported_str              ; write supported string to serial :>>
    ret
.unsupported:
    oserialstr  .unsupported_str            ; write unsupported string to serial :<<
    ret
.failed:
    oerror      drive_extensions_error, drive_extensions_length
    ret

.entry_str:         db "Retrieving drive extensions for the boot drive...", 0x0A, 0x0D, 0
.bypass_exts_str:   db "[!!] FORCE_NO_DRIVE_EXTS flag set, meaning the drive extension check will always fail!", 0x0A, 0x0D, 0
.bypass_lba_str:    db "[!!] FORCE_NO_DRIVE_LBA flag set, meaning the LBA support check will always fail, and legacy CHS addressing will be used instead!", 0x0A, 0x0D, 0
.addressing_str:    db "Success! Now checking whether the drive supports LBA or legacy CHS addressing...", 0x0A, 0x0D, 0 
.supported_str:     db "Successfully confirmed the drive supports LBA!", 0x0A, 0x0D, 0
.unsupported_str:   db "Successfully confirmed the drive does not support LBA and must fallback to legacy CHS addressing!", 0x0A, 0x0D, 0

;
; setup_pci: checks whether PCI is supported, and supplies crucial PCI
;            values to globals.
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
;   EAX, ECX, EDX, EFLAGS excl. IF
;
setup_pci:
    oserialstr  .entry_str                  ; write entry string to serial
    
    call        check_pci_support           ; check 
    jc          .failed

    oserialstr  .supported_str              ; write supported string to serial

    ret
.failed:
    oserialstr  .unsupported_str            ; write unsupported string to serial :<
    ret

.entry_str:         db "Detecting PCI support...", 0x0D, 0x0A, 0
.unsupported_str:   db "PCI is either unsupported on this system, or an error occurred during the check!", 0x0D, 0x0A, 0
.supported_str:     db "Successfully confirmed that PCI is supported on this system!", 0x0D, 0x0A, 0

;
; setup_a20: enables and configures the A20 line, erroring and halting if it
;            cannot be enabled.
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
;   AX, DX, CF
;
setup_a20:
    oserialstr  .entry_str                  ; write entry string to serial
    call        enable_a20                  ; attempt to enable the A20 line
    oserialstr  .success_str                ; write success string to serial

.entry_str:     db "Attempting to enable the A20 line...", 0x0D, 0x0A, 0
.success_str:   db "Successfully enabled the A20 line!", 0x0D, 0x0A, 0

;
; setup_msr: detects and stores support for any MSRs, if applicable.
;
; REQUIRED:
;   [cpuid_features_edx] = global bitmask set by the detect_cpuid routine
;
; IN:
;   
;
; OUT:
;   
;
; CLOBBERS:
;   AX, EDX
;
setup_msr:
    oserialstr  .entry_str                  ; write entry string to serial

    call        detect_msr                  ; detect any MSRs
    cmp         ah, 0                       ; check the result
    jz          .failure                    ; 0 -> unsupported!!
.success:
    oserialstr  .success_str                ; write success string to serial
    ret
.failure:
    oserialstr  .failure_str                ; write failure string to serial
    ret

.entry_str:     db "Detecting MSRs...", 0x0D, 0x0A, 0
.success_str:   db "Determined that MSRs are supported by this CPU!", 0x0D, 0x0A, 0
.failure_str:   db "Determined that MSRs are not supported by this CPU!", 0x0D, 0x0A, 0

%endif
