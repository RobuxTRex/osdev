%ifndef PCI_ASM
%define PCI_ASM

section .data
    pci_supported     db 0        ; 0 = no, 1 = yes

;
; detect_pci: sets AH = 1 if CPUID is supported, 
; else 0 if not.
;
; TODO: actually... store this somewhere?
; TODO: this is not really tested yet FYI
detect_pci:
    mov ax, 0xB101h         ; PCI BIOS function - installation check
    int 0x1A                ; interrupt
    jc  no_pci              ; carry set = unsupported
    
    cmp edx, 0x20494350     ; 'PCI ' signature in ASCII LE bytes
    jne no_pci              ; no signature = unsupported / UB (probably)

    xor ah, 1               ; flip first bit only; interrupt result is reversed
    ret

no_pci:
    mov ah, 1
    ret

%endif
