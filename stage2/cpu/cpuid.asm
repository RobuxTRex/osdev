%ifndef CPUID_ASM
%define CPUID_ASM

section .data
    cpuid_supported         db 0        ; 0 = no CPUID, 1 = yes
    cpuid_max_leaf          dd 0        ; highest regular leaf supported
    cpuid_features_edx      dd 0        ; EDX from leaf
    cpuid_features_ecx      dd 0        ; EDX from leaf
    cpuid_ext_supported     db 0        ; 0 = no extended leaves at all, 1 = yes
    cpuid_ext_max_leaf      dd 0        ; highest extended leaf supported
    cpuid_ext_features_edx  dd 0        ; EDX from ext leaf
    cpuid_ext_features_ecx  dd 0        ; ECX from ext leaf

section .text

;
; detect_cpuid: detects CPUID support and sets the result in a global.
;
; REQUIRED:
;	
;
; IN:
;   
;
; OUT:
;   AH = set if CPUID is supported
;
; CLOBBERS:
;   EAX, ECX
;
detect_cpuid:
    pushfd                          ; save EFLAGS
    pushfd                          ; store EFLAGS

    pop     eax                     ; eax = orignal flags
    mov     ecx, eax                ; maintain a copy to compare later
    xor     eax, 0x200000           ; flip bit 21 (CPUID flag)
    push    eax
    popfd                           ; try to load back modified flags
    pushfd
    pop     eax                     ; read back whatever the CPU actually maintained
    popfd                           ; restore the original CPU flags from the very first push

    xor     eax, ecx                ; if bit 21 has changed, this bit will be set
    and     eax, 0x200000
    shr     eax, 21                 ; eax = 1 if CPUID is supported

    mov     ah, al                  ; copy the result to AH
    mov     [cpuid_supported], ah   ; preserve result in a global
    
    ret

;
; configure_cpuid: configures and caches regular CPUID feature leaves.
;
; REQUIRED:
;	[cpuid_supported] = 1, else CF will be set
;
; IN:
;   
;
; OUT:
;   EAX = CPUID max leaf, 0 if unsupported
;   ECX = CPUID ECX feature bitflags, 0 if unsupported
;   EDX = CPUID EDX feature bitflags, 0 if unsupported
;   CF = set if CPUID is unsupported
;
; CLOBBERS:
;   EAX, ECX, EDX, CF
;
configure_cpuid:
    clc                                     ; clear carry flag
    test    byte [cpuid_supported], 1       ; verify that the CPUID global is set to 1
    jz      .unsupported                    ; if it is NOT (0x0 && 0x1 -> 0x0), then jump to unsupported subroutine

    push    ebx                             ; preserve E/BX value (CC)
    
    xor     eax, eax                        ; set EAX to 0
    cpuid                                   ; call CPUID

    mov     [cpuid_max_leaf], eax           ; move result (max leaf) into global
    push    eax                             ; push result to stack to avoid it being overrided

    mov     eax, 1                          ; set EAX to call CPUID again
    cpuid                                   ; call CPUID again
    
    pop     eax                             ; restore the max leaf value into EAX
    mov     [cpuid_features_ecx], ecx       ; move result (ECX flags) into global
    mov     [cpuid_features_edx], edx       ; move result (EDX flags) into global
    
    pop     ebx                             ; restore E/BX value (CC)

    ret
.unsupported:
    stc                                     ; set carry flag to signal an error has occurred
    
    ; set all returning registers to 0
    xor     eax, eax
    xor     ecx, ecx
    xor     edx, edx

    ret

;
; configure_cpuid_extended: configures and caches extended CPUID feature leaves.
;
; REQUIRED:
;	[cpuid_supported] = 1
;
; IN:
;   
;
; OUT:
;   EAX = extended CPUID max leaf, 0 if unsupported
;   ECX = extended CPUID ECX feature bitflags, 0 if unsupported
;   EDX = extended CPUID EDX feature bitflags, 0 if unsupported
;   CF = set if CPUID, regular or extended, is unsupported
;
; CLOBBERS:
;   EAX, ECX, EDX, CF
;
configure_cpuid_extended:
    clc                                     ; clear carry flag
    test    byte [cpuid_supported], 1       ; verify that the CPUID global is set to 1
    jz      .unsupported                    ; if it is NOT (0x0 && 0x1 -> 0x0), then jump to unsupported subroutine

    push    ebx                             ; preserve E/BX value (CC)
    
    mov     eax, 0x80000000                 ; query the highest extended leaf
    cpuid                                   ; call CPUID

    cmp     eax, 0x80000000                 ; check if result is echo'd back (some old CPUs do this)
    jbe     .no_extended                    ; >=0x80000000 means no proper extended support

    mov     [cpuid_ext_max_leaf], eax       ; move result (max leaf) into global
    mov     byte [cpuid_ext_supported], 1   ; set extended leaf supported to yes (1) in global

    cmp     eax, 0x80000001                 ; are leaf features actually available?
    jb      .no_features                    ; max leaf EXISTS but doesn't reach features leaf

    push    eax                             ; push result to stack to avoid it being overrided
    mov     eax, 0x80000001                 ; set EAX to call CPUID again
    cpuid                                   ; call CPUID again
    pop     eax                             ; restore the max leaf value into EAX

    mov     [cpuid_ext_features_ecx], ecx   ; move result (ECX flags) into global
    mov     [cpuid_ext_features_edx], edx   ; move result (EDX flags) into global

    pop     ebx                             ; restore E/BX value (CC)

    ret

.no_features:
    ; extended leaves exist but do not reach far enough to include 0x80000001

    ; discard registers
    xor     ecx, ecx
    xor     edx, edx
    
    mov     [cpuid_ext_features_ecx], ecx   ; move result (ECX flags) into global
    mov     [cpuid_ext_features_edx], edx   ; move result (EDX flags) into global   

    pop     ebx                             ; restore E/BX value (CC)
    ret

.no_extended:
    xor     eax, eax                        ; discard register
    pop     ebx                             ; restore E/BX value (CC)
.unsupported:
    stc                                     ; set carry flag to signal an error has occurred
    
    mov     byte [cpuid_ext_supported], 0   ; unsupported :<

    ; set all returning registers to 0
    xor     ecx, ecx
    xor     edx, edx

    ret

%endif
