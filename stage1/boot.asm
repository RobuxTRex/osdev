bits 16
org 0x7c00

main:
    ; setup registers

    cli                     ; disable hardware interrupts to avoid breaking state
    xor ax, ax              ; efficiently zero out ax register
    mov ds, ax              ; DS = 0
    mov es, ax              ; ES = 0

    mov [boot_drive], dl    ; capture BIOS drive indicator immediately

    ; setup stack

    mov ss, ax              ; SS = 0
    mov sp, 0x7c00          ; stack pointer immediately below code - avoids interference, stack grows downwards

    ; read loader part 2 from disk
    mov ah, 0x02            ; disk read function
    mov al, 0x04            ; number of sectors to read [4]
    xor ch, ch              ; cylinder to read [0]
    mov cl, 0x02            ; sector to read [2]
    xor dh, dh              ; head to read [0]
    mov dl, [boot_drive]    ; BIOS drive indicator (floppy -> 0x00, HDD -> 0x80)
    mov bx, 0x8000          ; offset to load [0x8000]
    int 0x13                ; BIOS disk read interrupt
    jc read_error           ; called if carry flag is set -> error
    
    ;sti                    ; re-enable hardware interrupts

    ; jump to loader at physical address 0x0000:0x8000
    mov dx, [boot_drive]      ; preserve boot drive      
    jmp 0x0000:0x8000

read_error:
    cli                     ; on error, disable interrupts
.hang:
    hlt                     ; halt CPU
    jmp .hang               ; infinite loop


; maintains the drive indicator the BIOS loaded us from
boot_drive: db 0

; bios signature

times 510-($-$$) db 0       ; pad with zeros
dw 0xAA55                   ; boot signature in LE bytes
