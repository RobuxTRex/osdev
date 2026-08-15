%ifndef PCI_ASM
%define PCI_ASM

section .data
    pci_supported     db 0                  ; 0 = no, 1 = yes
    pci_version_maj   db 0                  ; MAJOR pci version
    pci_version_min   db 0                  ; MINOR pci version
    pci_last_bus      db 0                  ; highest pci bus number present
    pci_flags         db 0                  ; hardware mechanism support flags

section .text

;
; check_pci_support: tests for PCI support using a BIOS interrupt, and sets the
;                    results in a global.
;
; REQUIRED:
;   
;
; IN:
;   
;
; OUT:
;   CF = set if an error occurred during the detection, or PCI is unsupported
;
; CLOBBERS:
;   EAX, ECX, EDX, EFLAGS excl. IF
;
check_pci_support:
    clc                                     ; clear carry flag
    push        ebx                         ; save EBX value to comply with CC

    xor         edi, edi                    ; some BIOSes do not change EDI
    mov         ax, 0xB101                  ; PCI BIOS function - installation check
    int         1Ah                         ; interrupt
    jc          .failure                    ; carry set = unsupported
    test        ah, ah                      ; AH must be 0 for success
    jnz         .failure                    ; AH non-zero -> failure likely

    cmp         edx, 0x20494350             ; 'PCI ' signature in ASCII LE bytes
    jne         .failure                    ; invalid signature = unsupported

    mov         byte [pci_supported], 1     ; set the global to 1 (-> yes)
    mov         byte [pci_version_maj], bh  ; set major PCI version number to global
    mov         byte [pci_version_min], bh  ; ... likewise with min PCI version number
    mov         byte [pci_last_bus], cl     ; set last PCI bus number to global
    mov         byte [pci_flags], al        ; set PCI hardware characteristics to global

    pop         ebx                         ; restore EBX value to comply with CC
    ret
.failure:
    stc                                     ; set carry flag to signal failure
    xor         ah, ah                      ; we can assume PCI is not supported in this state
    pop         ebx                         ; restore EBX value to comply with CC
    ret

%endif
