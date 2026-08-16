bits 16
org 0x7c00

main:
    cli                         ; disable hardware interrupts to avoid breaking state

    ; setup registers
    xor     ax, ax              ; AX = 0
    mov     ds, ax              ; DS = 0
    mov     es, ax              ; ES = 0

    ; setup stack
    mov     ss, ax              ; SS = 0
    mov     sp, 0x7c00          ; stack pointer immediately below code - avoids interference, stack grows downwards

    ; read loader part 2 from disk
    mov     ah, 0x02            ; disk read function
    mov     al, 0x10            ; number of sectors to read [16; 8192 bytes]
    xor     ch, ch              ; cylinder to read [0]
    mov     cl, 0x02            ; sector to read [2]
    xor     dh, dh              ; head to read [0]
    mov     bx, 0x8000          ; offset to load [0x8000]
    int     13h                 ; BIOS disk read interrupt
    jc      .error              ; called if carry flag is set -> error
    
    sti                         ; re-enable hardware interrupts

    ; jump to stage 2 at 0x8000
    jmp     0x0000:0x8000       ; long jump to stage 2
.error:
    cli                         ; on error, disable interrupts
.hang:
    hlt                         ; halt CPU
    jmp .hang                   ; infinite loop

times 510-($-$$) db 0           ; pad with zeros to reach 510 bytes size (512 incl. signature)
dw 0xAA55                       ; insert boot signature at the end of segment
