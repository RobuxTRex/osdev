%ifndef CPUID_ASM
%define CPUID_ASM

section .data
    cpuid_supported     db 0        ; 0 = no, 1 = yes
    cpuid_max_leaf      dd 0
    cpuid_features_edx  dd 0
    cpuid_features_ecx  dd 0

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
; configure_cpuid: detects CPUID support and sets the result in a global.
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

%endif
