%ifndef COMPATIBLE_ASM
%define COMPATIBLE_ASM

%include "log.asm"
%include "cpu/cpuid.asm"
%include "cpu/long.asm"
%include "cpu/msr.asm"
%include "cpu/target.asm"
%include "devices/drive.asm"
%include "devices/pci.asm"
%include "devices/serial.asm"
%include "memory/a20.asm"
%include "memory/mmap.asm"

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

    mmap_failure_error:
        db "Failed to map memory through BIOS interrupts! Your system is extremely old and I have no idea how you've reached this point of setup.", 0x0D, 0x0A, 0
    mmap_failure_length: equ $ - mmap_failure_error - 3

    lba_read_failure_error:
        db "There was a disk read error while attempting to load stage 3 of the bootloader using LBA!", 0x0D, 0x0A, 0
    lba_read_failure_length: equ $ - lba_read_failure_error - 3

    chs_unknown_error:
        db "An unknown error occurred while loading stage 3 of the bootloader!", 0x0D, 0x0A, 0
    chs_unknown_length: equ $ - chs_unknown_error - 3

    chs_invalid_geometry_warn:
        db "The CHS geometry values were not set at the time of a CHS disk read, which is bad!", 0x0D, 0x0A, 0
    chs_invalid_geometry_length: equ $ - chs_invalid_geometry_warn - 3

    chs_cylinder_limit_error:
        db "The CHS cylinder limit was reached while attempting to read the disk! If LBA was supposed to be used, this was probably expected.", 0x0D, 0x0A, 0
    chs_cylinder_limit_length: equ $ - chs_cylinder_limit_error - 3

    chs_read_failure_error:
        db "The CHS disk read error limit was exhausted (3) while attempting to load stage 3 of the bootloader, meaning you're either incredibly unlucky or there's something wrong with your disk or something...", 0x0D, 0x0A, 0
    chs_read_failure_length: equ $ - chs_read_failure_error - 3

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
    call        setup_mmap

    call        probe_long_mode

    call        setup_long_mode_hint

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

    oserialstr  .ext_check_str              ; write extended check string to serial
    
    call        configure_cpuid_extended    ; configure extended CPUID leaves
    jc          .extended_fail              ; jump if extended CPUID is unsupported; this is not concerning, just signals a legacy chip

    oserialstr  .ext_succ_str               ; write extended check success string to serial!

    ret
.unsupported:
    oerror      cpuid_unsupported_error, cpuid_unsupported_length
    ret
.config_fail:
    oerror      cpuid_config_error, cpuid_config_length
    ret
.extended_fail:
    oserialstr  .ext_fail_str
    ret

.entry_str:     db "Verifying the CPU supports CPUID...", 0x0D, 0x0A, 0
.bypass_str:    db "[!!] FORCE_NO_CPUID flag set, meaning the CPUID check will always fail!", 0x0D, 0x0A, 0
.configure_str: db "CPUID is supported! It is now being configured...", 0x0D, 0x0A, 0
.ext_check_str: db "Regular CPUID has been configured successfully! Now probing for extended leaves...", 0x0D, 0x0A, 0
.ext_succ_str:  db "Successfully confirmed the CPU supports extended CPUID leaves!", 0x0D, 0x0A, 0
.ext_fail_str:  db "Successfully confirmed the CPU does not support extended CPUID leaves.", 0x0D, 0x0A, 0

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
    je          .unsupported                ; LBA is not supported (CHS only) throw error and get geometry
.supported:
    oserialstr  .supported_str              ; write supported string to serial :>>
    ret
.unsupported:
    oserialstr  .unsupported_str            ; write unsupported string to serial :<<

    call        get_chs_geometry

    ret
.failed:
    oerror      drive_extensions_error, drive_extensions_length
    ret

.entry_str:         db "Retrieving drive extensions for the boot drive...", 0x0D, 0x0A, 0
.bypass_exts_str:   db "[!!] FORCE_NO_DRIVE_EXTS flag set, meaning the drive extension check will always fail!", 0x0D, 0x0A, 0
.bypass_lba_str:    db "[!!] FORCE_NO_DRIVE_LBA flag set, meaning the LBA support check will always fail, and legacy CHS addressing will be used instead!", 0x0D, 0x0A, 0
.addressing_str:    db "Success! Now checking whether the drive supports LBA or legacy CHS addressing...", 0x0D, 0x0A, 0 
.supported_str:     db "Successfully confirmed the drive supports LBA!", 0x0D, 0x0A, 0
.unsupported_str:   db "Successfully confirmed the drive does not support LBA and must fallback to legacy CHS addressing!", 0x0D, 0x0A, 0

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
    ret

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
.success_str:   db "Determined that MSRs are supported by the CPU!", 0x0D, 0x0A, 0
.failure_str:   db "Determined that MSRs are not supported by the CPU!", 0x0D, 0x0A, 0

;
; setup_mmap: probes the system using BIOS interrupts for a memory map.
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
setup_mmap:
    oserialstr  .entry_str                  ; write entry string to serial

    call        detect_memory_map           ; detect any MSRs
    jc          .failure                    ; CF set means completely unable to map memory

    oserialstr  .success_str
    ret
.failure:
    ; unrecoverable :c
    oerror      mmap_failure_error, mmap_failure_length
    ret

.entry_str:     db "Probing memory mapping through the BIOS...", 0x0D, 0x0A, 0
.success_str:   db "Successfully probed and configured the memory map!", 0x0D, 0x0A, 0

;
; probe_long_mode: detects and stores support for long mode by the CPU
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
probe_long_mode:
    oserialstr  .entry_str                  ; write entry string to serial

    call        detect_long_mode            ; detect long mode support
    cmp         ah, 0                       ; check the result
    jz          .failure                    ; 0 -> unsupported!!
.success:
    oserialstr  .success_str                ; write success string to serial
    ret
.failure:
    oserialstr  .failure_str                ; write failure string to serial
    ret

.entry_str:     db "Checking whether long mode is supported...", 0x0D, 0x0A, 0
.success_str:   db "Determined that long mode is supported by the CPU!", 0x0D, 0x0A, 0
.failure_str:   db "Determined that long mode is not supported by the CPU!", 0x0D, 0x0A, 0

;
; load_stage3: uses the most effective method of loading stage 3 of the bootloader, preferring
;              LBA if supported, and falling back to CHS on legacy systems.
;
;              The result is always loaded to 0x20000, and should be relocated to 0x100000 when
;              in protected mode.
;
; REQUIRED:
;   [lba_supported] = whether LBA is supported or not
;   [chs_sectors_per_track] = number of sectors per track
;   [chs_heads] = number of heads
;
; IN:
;   
;
; OUT:
;   
;
; CLOBBERS:
;   AX, DX, CX, ES, CF
;
; NOTE: this routine may call the oerror macro on failure, which hangs.
;
load_stage3:
    oserialstr  .entry_str

    cmp         [lba_support], 1    ; determine which loading path is the most optimal
    je          .lba                ; load using LBA
    jne         .chs                ; load using CHS

.lba:
    oserialstr  .lba_str

    call        load_disk_stage3_lba ; call the LBA load routine
    jc          .lba_failure        ; if an error has occurred, jump to the failure subroutine 
    jmp         .done               ; if we're all good, let's continue!
.lba_failure:
    cmp         ah, 0               ; check if the error code is 0 or 1
    jne         .lba_failure_1      ; jump to failure code 1

    ; this error should not have happened.
    ; this is unreachable, but we're still going to fix up the error anyway:
    mov         [lba_support], 0    ; LBA is NOT supported
    clc                             ; clear the carry flag; we're okay now
    call        get_chs_geometry    ; get CHS geometry so this doesn't... well
    jmp         .chs                ; try CHS and pretend like nothing happened!
.lba_failure_1:
    ; we cannot fallback to CHS due to a lack of CHS geometry set
    oerror       lba_read_failure_error, lba_read_failure_length
    jmp         .fail

.chs:
    oserialstr  .chs_str

    call        load_disk_stage3_chs ; call the CHS load routine
    jc          .chs_failure        ; if an error has occurred, jump to the failure subroutine
    jmp         .done               ; if we're all good, let's continue!!
.chs_failure:
    cmp         ah, 3               ; bound check
    ja          .chs_failure_0      ; just default to unknown error if the error code isn't known

    push        bx                  ; use BX as a scratch register; reserve as per CC
    xor         bx, bx              ; discard BX
    mov         bl, ah              ; move error code to BL
    shl         bx, 1               ; shift value to the left by one, multiplying by a factor of 2 (addresses are 16 bit)
    jmp         [.chs_jt + bx]      ; jump table!
.chs_failure_0:
    ; this is likely unrecoverable
    oerror      chs_unknown_error, chs_unknown_length
    jmp         .fail
.chs_failure_1:
    ; we'll just make it known and retry with the correct geometry (or the BIOS is lying to us and we're about to loop forever XD)
    owarn       chs_invalid_geometry_warn, chs_invalid_geometry_length
    call        get_chs_geometry
    jmp         .chs
.chs_failure_2:
    ; unrecoverable; either CHS shouldn't've been used, or the disk is just too large :<
    oerror      chs_cylinder_limit_error, chs_cylinder_limit_length
    jmp         .fail
.chs_failure_3:
    ; unrecoverable; there's just something wrong I guess
    oerror      chs_read_failure_error, chs_read_failure_length
    jmp         .fail

.done:
    oserialstr  .success_str
    clc
    ret
.fail:
    cli
.hang:
    hlt
    jmp         .hang

.chs_jt:
    dw .chs_failure_0
    dw .chs_failure_1
    dw .chs_failure_2
    dw .chs_failure_3

.entry_str:     db "Attempting to load stage 3 of the bootloader from disk...", 0x0D, 0x0A, 0
.lba_str:       db "The boot drive supports LBA; this will be used first!", 0x0D, 0x0A, 0
.chs_str:       db "LBA is unsupported or failed!", 0x0D, 0x0A, 0
.success_str:   db "Successfully loaded stage 3 of the bootloader! This will be moved to its correct location shortly.", 0x0D, 0x0A, 0

%endif
