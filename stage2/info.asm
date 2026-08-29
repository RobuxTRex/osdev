%ifndef INFO_ASM
%define INFO_ASM

section .text

%include "cpu/cpuid.asm"
%include "cpu/long.asm"
%include "cpu/msr.asm"
%include "devices/drive.asm"
%include "devices/pci.asm"
%include "devices/serial.asm"
%include "memory/mmap.asm"

; Struct containing all boot info required by stage 3; some of this information may be unnecessary, but it is
; best to avoid repeating ourselves and provide everything we know already.
struc BootInfo
    .ident              resd 1  ; sanity value 0xB123B123
    .cpuid_max_leaf     resd 1  ; highest regular CPUID leaf supported
    .cpuid_ext_max_leaf resd 1  ; highest extended CPUID leaf supported; 0 if unsupported
    .cpuid_feat_edx     resd 1  ; CPUID regular leaf, EDX register
    .cpuid_feat_ecx     resd 1  ; CPUID regular leaf, ECX register
    .cpuid_ext_feat_edx resd 1  ; CPUID extended leaf, EDX register; 0 if unsupported
    .cpuid_ext_feat_ecx resd 1  ; CPUID extended leaf, ECX register; 0 if unsupported
    .mmap_buffer_addr   resd 1  ; the physical address of the memory map
    .mbr_signature      resd 1  ; the boot drive MBR signature at 0x1B8 (DWORD), [mbr_signature]
    .mmap_count         resb 1  ; the amount of entries present in the memory map
    .mmap_source        resb 1  ; the source of the memory map; 00b means INT 15h, E820h (the most reliable), 01b means INT 15h, E801h (unreliable), 10b means INT 15h, 88h (unreliable; 16MB limit)
    .cpuid              resb 1  ; whether CPUID is supported or not; 0 if unsupported
    .cpuid_ext          resb 1  ; whether CPUID extended leaves are supported; 0 if unsupported
    .boot_drive         resb 1  ; the boot drive indicator from the bios, [boot_drive]
    .msrs               resb 1  ; whether MSRs are supported / exist; 0 if unsupported / inexistent
    .long_mode          resb 1  ; whether long mode is supported; 0 if unsupported
    .drive_ext_maj      resb 1  ; major version of drive extension support
    .drive_ext_mask     resb 1  ; bitmask containing drive extension support values (INT 13h, 41h)
    .lba_support        resb 1  ; whether LBA is supported; set if true, not set if CHS must be used
    .chs_sect_track     resb 1  ; how many sectors there are per track; 0 if LBA is supported
    .chs_heads          resb 1  ; how many heads there are; 0 if LBA is supported
    .pci_supported      resb 1  ; whether PCI is supported; set if true
    .pci_vers_maj       resb 1  ; the major PCI version supported; 0 if unsupported
    .pci_vers_min       resb 1  ; the minor PCI version supported; 0 if unsupported
    .pci_last_bus       resb 1  ; the highest PCI bus number present (total = last + 1); 0 if unsupported
    .pci_flags          resb 1  ; PCI hardware mechanism support flags; 0 if unsupported
endstruc

section .bss
boot_info: resb BootInfo_size

section .text

;
; MACRO cdword: copies a dword of address %1 into address %2
;
; PARAMETERS:
;   %1 = location of dword to copy
;   %2 = destination of copy 
;
; OUT:
;   
;
; CLOBBERS:
;   EAX
;
%macro cdword 2
    mov     eax, [%1]       ; copy address %1 into EAX
    mov     dword [%2], eax ; copy EAX into address %2 as a DWORD
%endmacro

;
; MACRO cbyte: copies a byte of address %1 into address %2
;
; PARAMETERS:
;   %1 = location of dword to copy
;   %2 = destination of copy 
;
; OUT:
;   
;
; CLOBBERS:
;   AL
;
%macro cbyte 2
    mov     al, [%1]        ; copy address %1 into AL
    mov     byte [%2], al   ; copy AL into address %2 as a BYTE
%endmacro

;
; populate_bootinfo: populates a new BootInfo struct, and returns the address.
;
; REQUIRED:
;   all feature globals be set
;
; IN:
;   
;
; OUT:
;   EAX = address of the constructed BootInfo struct
;
; CLOBBERS:
;   EAX
;
populate_bootinfo:
    push    dx
    oserialstr  .entry_str
    pop     dx

    ; set identifier
    mov     dword [boot_info + BootInfo.ident], 0xB123B123

    ; set CPUID features
    cbyte   cpuid_supported, boot_info + BootInfo.cpuid
    cbyte   cpuid_ext_supported, boot_info + BootInfo.cpuid_ext
    cdword  cpuid_max_leaf, boot_info + BootInfo.cpuid_max_leaf
    cdword  cpuid_features_edx, boot_info + BootInfo.cpuid_feat_edx
    cdword  cpuid_features_ecx, boot_info + BootInfo.cpuid_feat_ecx
    cdword  cpuid_ext_max_leaf, boot_info + BootInfo.cpuid_ext_max_leaf
    cdword  cpuid_ext_features_edx, boot_info + BootInfo.cpuid_ext_feat_edx
    cdword  cpuid_ext_features_ecx, boot_info + BootInfo.cpuid_ext_feat_ecx

    ; set MMAP flags
    cdword  mmap_buffer_address, boot_info + BootInfo.mmap_buffer_addr
    cbyte   mmap_entry_count, boot_info + BootInfo.mmap_count
    cbyte   mmap_source, boot_info + BootInfo.mmap_source

    ; set boot drive
    cbyte   boot_drive, boot_info + BootInfo.boot_drive

    ; set MBR signature
    cdword  mbr_signature, boot_info + BootInfo.mbr_signature

    ; set MSRs
    cbyte   msr_supported, boot_info + BootInfo.msrs

    ; set long mode
    cbyte   long_mode_supported, boot_info + BootInfo.long_mode

    ; set drive extensions + disk support features
    cbyte   drive_extensions_bitmask, boot_info + BootInfo.drive_ext_mask
    cbyte   drive_extensions_major_version, boot_info + BootInfo.drive_ext_maj
    cbyte   lba_support, boot_info + BootInfo.lba_support
    cbyte   chs_sectors_per_track, boot_info + BootInfo.chs_sect_track
    cbyte   chs_heads, boot_info + BootInfo.chs_heads

    ; set PCI features
    cbyte   pci_supported, boot_info + BootInfo.pci_supported
    cbyte   pci_version_maj, boot_info + BootInfo.pci_vers_maj
    cbyte   pci_version_min, boot_info + BootInfo.pci_vers_min
    cbyte   pci_last_bus, boot_info + BootInfo.pci_last_bus
    cbyte   pci_flags, boot_info + BootInfo.pci_flags

    push    dx
    oserialstr  .success_str
    pop     dx

    ; move address into return register
    mov     eax, boot_info

    ret

.entry_str: db "Constructing and populating the stage 3 boot info struct...", 0x0D, 0x0A, 0
.success_str: db "Successfully constructed the stage 3 boot info struct!", 0x0D, 0x0A, 0

%endif
