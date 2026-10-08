%ifndef MMAP_ASM
%define MMAP_ASM

section .text

%include "log.asm"

%define MMAP_BUFFER 0x3000
%define MMAP_MAX_ENTRIES 96
%define MMAP_ENTRY_SIZE 24      ; ACPI 3.0 extended entry size

section .rodata
    e801_fallback_warn:
        db "Falling back to memory mapping through a legacy method, which may be unreliable and can cause instability.", 0x0D, 0x0A, 0
    e801_fallback_length: equ $ - e801_fallback_warn - 3

    ah88_fallback_warn:
        db "Falling back to memory mapping through an EXTREMELY legacy method, which is unreliable and will cap memory to 16MB.", 0x0D, 0x0A, 0
    ah88_fallback_length: equ $ - ah88_fallback_warn - 3

section .data
    mmap_entry_count: dd 0
    mmap_buffer_address: dd MMAP_BUFFER         ; physical address that stage 3 will read from
    mmap_source: dd 0                           ; 0 -> E820h, 1 -> E801h, 2 -> 88h

section .text

;
; detect_memory_map: uses BIOS interupt 15h EAX=E820h to compose a physical
;                    memory map, falling back to legacy E801h/88h interupts if
;                    unsupported (albeit with limited memory support).
;
; REQUIRED:
;   
;
; IN:
;   
;
; OUT:
;   CF = set if all methods fail entirely
;
; CLOBBERS:
;   EAX, ECX, EDX, CF
;
detect_memory_map:
    push    ebx
    push    es
    push    edi

    xor     ebx, ebx                ; discard register to ensure CF cmp is valid
    mov     es, bx                  ; also set ES=0
    mov     edi, MMAP_BUFFER        ; ES:EDI = dest. buffer
    mov     dword [mmap_entry_count], 0
.e820_loop:
    mov     eax, 0xE820             ; E820 memory map BIOS function
    mov     edx, 0x534D4150         ; 'SMAP' signature required
    mov     ecx, MMAP_ENTRY_SIZE    ; copy expected entry size
    int     0x15                    ; call 15h BIOS interrupt
    
    ; if CF is set on the first call, it is unsupported
    ; otherwise, this is the final entry.
    cmp     ebx, 0                  ; BX = 0 means this is the first call
    jne     .e820_continue          ; if BX != 0, regardless of whether CF is set or not, it's okay
    jc      .e820_failed            ; if BX == 0 AND CF set, E820h is unsupported entirely (legacy system)
.e820_continue:
    cmp     eax, 0x534D4150         ; BIOS must echo 'SMAP' back in EAX
    jne     .e820_failed            ; grrr stupid BIOS

    cmp     ecx, 20                 ; some annoying BIOses return only 20-byte entries
    jb      .bad_entry              ; BAD entry, not even 20 bytes, skip it :<

    ; if BIOS only returned 20 bytes, zero out the extended atrributes field
    cmp     ecx, 24                 ; check if the entry is 24 bytes
    jae     .entry_ok               ; it is!!
    mov     dword [edi + 20], 1     ; treat as valid entry..
.entry_ok:
    ; increment pointer and entry count
    inc     dword [mmap_entry_count]
    add     edi, MMAP_ENTRY_SIZE
.bad_entry:
    ; confirm there are more entries to follow
    cmp     ebx, 0                  ; EBX = 0 means the BIOS signals this was the last remaining entry
    je      .done                   ; andd we're done :3

    cmp     dword [mmap_entry_count], MMAP_MAX_ENTRIES
    jae     .done                   ; buffer is full, so we should stop

    jmp     .e820_loop              ; continue ^^

.done:
    cmp     dword [mmap_entry_count], 0
    je      .e820_failed            ; 0 entries means something went wrong

    clc
    pop     edi
    pop     es
    pop     ebx
    mov     [mmap_source], 0
    ret

.e820_failed:
    mov     dword [mmap_entry_count], 0     ; reset just in case E820h wrote something already
    call    detect_memory_e801
    jnc     .done_fallback
    call    detect_memory_88

.done_fallback:
    pop     di
    pop     es
    pop     ebx
    ret

;
; write_mmap_entry: appends a single entry to the memory map buffer.
;
; REQUIRED:
;   ES = 0
;
; IN:
;   EAX = base address (low 32 bits - high 32 assumed 0)
;   ECX = length in bytes (same as above)
;   DL = type (set = usable)
;
; OUT:
;   
;
; CLOBBERS:
;   
;
write_mmap_entry:
    push    ebx                         ; save EBX to comply with CC
    push    edi                         ; save EDI to comply with CC

    mov     ebx, [mmap_entry_count]     ; move mmap entry count into EBX
    imul    ebx, ebx, MMAP_ENTRY_SIZE
    add     ebx, MMAP_BUFFER
    mov     edi, ebx

    mov     [edi], eax                  ; base low
    mov     dword [edi+4], 0            ; base high
    
    mov     [edi+8], ecx                ; length low
    mov     dword [edi+12], 0           ; length high

    movzx   ebx, dl                     ; fill the remaining EBX because it's a lower register
    mov     [edi+16], ebx               ; type
    
    mov     dword [edi+20], 1           ; ACPI 3.0 extended attributes; bit 0 = 1 -> valid entry

    inc     dword [mmap_entry_count]    ; increment entry count

    pop     edi                         ; restore EDI to comply with CC
    pop     ebx                         ; restore EBX to comply with CC

    ret

;
; detect_memory_e801: fallback memory detection using BIOS interrupt 15h, AX=E801h.
;
;                     Reports at most two regions (1->16MB, 16MB+) as fully usable. Unlike E820h,
;                     this provides no information about reserved/MMIO/ACPI regions, so it can be
;                     innacurate on hardware with memory holes above 1MB.
;
;                     Only used if E820h is entirely unsupported.
;
; REQUIRED:
;   
;
; IN:
;   
;
; OUT:
;   CF = set if E801h is unsupported
;
; CLOBBERS:
;   EAX, ECX, EDX, CF
;
detect_memory_e801:
    push    ebx
    push    ecx
    push    edx
    push    edi

    owarn   e801_fallback_warn, e801_fallback_length

    mov     ax, 0xE801          ; BIOS function E801h
    int     0x15                ; call interrupt
    jc      .failed             ; if CF is set we know it's unsupported immediately

    cmp     ah, 0x86            ; some BIOSes think they're funny and set an error code (function unsupported) without setting CF...
    je      .failed             ; (i hate you)
    cmp     ah, 0x80            ; ...
    je      .failed             ; sigh

    test    ax, ax              ; some BIOSes only populate CX/DX instead of AX/BX (and some bootloaders don't deal with this... lookin at you GRUB)
    jnz     .have_values        ; this one is normal... or there's no available memory above 1MB but at that point who cares
    ; swap registers so the behavior is ignored
    mov     ax, cx
    mov     bx, dx
.have_values:
    ; ax = KB of memory between 1->16MB (max 0x3C00 / 15MB)
    ; bx = number of 64KB blocks above 16MB

    test    ax, ax
    jz      .skip_entry1
    movzx   ecx, ax
    shl     ecx, 10             ; KB -> bytes
    mov     eax, 0x100000       ; base -> 1MB
    mov     dl, 1               ; type -> usable
    call    write_mmap_entry    ; write :3
.skip_entry1:
    test    bx, bx
    jz      .skip_entry2
    movzx   ecx, bx
    shl     ecx, 16             ; 64KB blocks -> bytes
    mov     eax, 0x1000000      ; base -> 16MB
    mov     dl, 1               ; type -> usable
    call    write_mmap_entry    ; write :33
.skip_entry2:
    cmp     dword [mmap_entry_count], 0
    je      .failed
    clc
    jmp     .done
.failed:
    stc
.done:
    mov     dword [mmap_source], 1

    pop     edi
    pop     edx
    pop     ecx
    pop     ebx

    ret

;
; detect_memory_88: last resort fallback using BIOS interrupt 15H, AH=88h.
;
;                   Returns only a singular KB count for contiguous memory above the 1MB mark.
;                   This cannot represent holes, is capped extremely low on some BIOSes (of course),
;                   and is only reliable up to ~16MB consistently, but sometimes up to 64MB on good
;                   implementations.
;
;                   This should only be used when both E820h and E801h are unsupported.
;
; REQUIRED:
;   
;
; IN:
;   
;
; OUT:
;   CF = set if E801h is unsupported
;
; CLOBBERS:
;   EAX, ECX, EDX, CF
;
detect_memory_88:
    push    edi
    push    ecx

    owarn   ah88_fallback_warn, ah88_fallback_length

    xor     ax, ax
    mov     ah, 0x88
    int     0x15
    jc      .failed

    test    ax, ax
    jz      .failed             ; AX = 0 usually just means 'none reported', aka just unsupported (somehow)

    movzx   ecx, ax
    shl     ecx, 10             ; KB -> bytes
    mov     eax, 0x100000       ; base -> 1MB
    mov     dl, 1               ; type -> usable
    call    write_mmap_entry    ; write :3

    clc
    jmp     .continue
.failed:
    stc
.continue:
    pop     ecx
    pop     edi
    mov     dword [mmap_source], 2
    ret

%endif
