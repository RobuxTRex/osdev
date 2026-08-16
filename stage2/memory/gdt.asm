%ifndef GDT_ASM
%define GDT_ASM

section .text

%include "devices/serial.asm"

struc GdtEntry
    .limit_low      resw 1
    .base_low       resw 1
    .base_middle    resb 1
    .access         resb 1
    .granularity    resb 1
    .base_high      resb 1
endstruc

struc GdtPtr
    .limit  resw 1
    .base   resd 1
endstruc

section .bss
    gdt: resb GdtEntry_size * 3
    gp:  resb GdtPtr_size

section .text

;
; gdt_set_gate: configures a descriptor in the Global Descriptor Table.
;
; REQUIRED:
;   
;
; IN:
;   EAX = the index of this descriptor in the GDT
;   EBX = the memory range base
;   ECX = the memory range limit
;   DX = bits...
;       0->8 = access byte
;       9->16 = granularity byte
;
; OUT:
;   
;
; CLOBBERS:
;   
;
; C:
;   void gdt_set_state(int num, unsigned long base, unsigned long limit, unsigned char access, unsigned char granularity)
;
gdt_set_gate:
    ; setup the descriptor base addresses
    push    eax                                         ; save EAX to avoid clobbering it

    push    edx                                         ; use EDX as a temporary scratch register for memory operations
    push    ecx                                         ; use ECX as a temporary scratch register for memory operations

    ; determine the address of gdt[num]
    mov     al, ah                                      ; move the index of the descriptor into AL for the mul instruction
    mov     cx, GdtEntry_size                           ; move the size of a GDT entry to the CX register
    mul     cx                                          ; multiply the entry size by the index to get the memory offset of this descriptor from the GDT starting address
    ; ADDRESS NOW IN AX

    pop     ecx                                         ; no longer needed

    ; gdt[num].base_low = (base & 0xFFFF);
    mov     edx, ebx                                    ; copy the base address to EDX
    and     edx, 0xFFFF                                 ; bitwise AND on EDX
    mov     word [gdt + eax + GdtEntry.base_low], dx    ; move the result to the corresponding field address (0->16)

    ; gdt[num].base_middle = (base >> 16) & 0xFF;
    mov     edx, ebx                                    ; copy the base address to EDX
    shr     edx, 16                                     ; shift 16 bits to the right
    and     edx, 0xFF                                   ; bitwise AND the result
    mov     byte [gdt + eax + GdtEntry.base_middle], dl ; move the result to the corresponding field address (17->24)

    ; gdt[num].base_high = (base >> 24) & 0xFF;
    mov     edx, ebx                                    ; copy the base address to EDX
    shr     edx, 24                                     ; shift 24 bits to the right
    and     edx, 0xFF                                   ; bitwise AND the result
    mov     byte [gdt + eax + GdtEntry.base_high], dl   ; move the result to the corresponding field address (25->32)

    ; gdt[num].limit_low = (limit & 0xFFFF);
    mov     edx, ecx                                    ; copy the limit address to EDX
    and     edx, 0xFFFF                                 ; bitwise AND on EDX
    mov     word [gdt + eax + GdtEntry.limit_low], dx   ; move the result to the corresponding field address (0->16)

    ; gdt[num].granularity = ((limit >> 16) & 0x0F);
    mov     edx, ecx                                    ; copy the limit address to EDX
    shr     edx, 16                                     ; shift 16 bits to the right
    and     edx, 0x0F                                   ; bitwise AND on EDX
    mov     byte [gdt + eax + GdtEntry.granularity], dl ; move the result to the corresponding field address (0->8)

    pop     edx                                         ; we now need the values in DX!
    push    ebx                                         ; we'll swap the registers around because EBX is no longer required!

    ; gdt[num].granularity |= (granularity & 0xF0);
    mov     bh, dh                                      ; granularity is bits 9->16 of DX; copy it to BH
    and     bh, 0xF0                                    ; bitwise AND on BH for 0xF0
    or      bh, byte [gdt + eax + GdtEntry.granularity] ; bitwise OR on BH for the current granularity value
    mov     byte [gdt + eax + GdtEntry.granularity], bh ; move the result to the corresponding field

    ; gdt[num].access = access;
    mov     byte [gdt + eax + GdtEntry.access], dl      ; the access value is present in DL; just move it there

    pop     ebx                                         ; restore EBX
    pop     eax                                         ; restore EAX to avoid clobbering

    ret

;
; gdt_install: configures the GDT pointer, creates the first 3 entries in the GDT:
;              NULL, kernel32, user32, and then calls the lgdt instruction to inform
;              the processor of the location of our GDT. 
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
;   EAX, ECX, DX
;
; C:
;   void gdt_install()
;
gdt_install:
    push    ebx                             ; save EBX to comply with CC

    ; configure GDT pointer and limit
    ; gp.limit = (sizeof(struc GdtEntry) * 3) - 1;
    xor     eax, eax                        ; clear EAX to avoid it messing up the math below!
    xor     ebx, ebx                        ; likewise with EBX
    mov     al, GdtEntry_size               ; move the size of the GdtEntry struct into AL
    mov     bx, 3                           ; load 3 into BX
    mul     bx                              ; multiply the entry size by 3; this is how many descriptors we will load
    sub     ax, 1                           ; subtract the size by 1; the limit is 0-indexed
    mov     word [gp + GdtPtr.limit], ax    ; move the resulting limit into the corresponding field

    ; gp.base = &gdt;
    mov     dword [gp + GdtPtr.base], gdt   ; move the GDT into the corresponding field

    ; construct the null descriptor
    ; gdt_set_gate(0, 0, 0, 0, 0);
    xor     eax, eax                        ; param 1: 0
    xor     ebx, ebx                        ; param 2: 0
    xor     ecx, ecx                        ; param 3: 0
    xor     dx, dx                          ; param 4, 5: 0
    call    gdt_set_gate                    ; call

    ; construct the code segment descriptor
    ; gdt_set_gate(1, 0, 0xFFFFFFFF, 0x9A, 0xCF);
    inc     eax                             ; param 1: 1
    ; EBX = 0                                 param 2: 0
    mov     ecx, 0xFFFFFFFF                 ; param 3: 0xFFFFFFFF
    mov     dl, 0x9A                        ; param 4: 0x9A
    mov     dh, 0xCF                        ; param 5: 0xCF
    call    gdt_set_gate                    ; call

    ; construct the code segment descriptor
    ; gdt_set_gate(1, 0, 0xFFFFFFFF, 0x9A, 0xCF);
    inc     eax                             ; param 1: 2
    ; EBX = 0                                 param 2: 0
    ; ECX = 0xFFFFFFFF                        param 3: 0xFFFFFFFF
    mov     dl, 0x92                        ; param 4: 0x92
    ; DH = 0xCF                               param 5: 0xCF
    call    gdt_set_gate                    ; call

    oserialstr  .load_str

    lgdt    [gp]                            ; load the GDT to the pointer we have created

    oserialstr  .success_str

    pop     ebx                             ; restore EBX to comply with CC
    ret

.load_str: db "Loading the protected mode GDT...", 0x0D, 0x0A, 0
.success_str: db "Successfully loaded the protected mode GDT!", 0x0D, 0x0A, 0

%endif
