%ifndef A20_ASM
%define A20_ASM

; NOTICE: a portion of this file's logic has been sourced from https://wiki.osdev.org/A20_Line under a public domain license.

%include "log.asm"

section .rodata
    a20_unactivated_error: 
        db "Unable to activate the A20 line! Your machine may be unsupported.", 0x0D, 0x0A, 0

    a20_unactivated_length: equ $ - a20_unactivated_error - 3

section .text

;
; get_a20_state: gets the current activation state of the A20 line.
;
; REQUIRED:
;	
;
; IN:
;   
;
; OUT:
;   AH = set if the A20 line is enabled
;
; CLOBBERS:
;   AX, ES
;
get_a20_state:
	; save flags + registers (CC)
	pushf
	push 	si
	push 	di
	push 	ds

	cli									; halt hardware interrupts because the A20 line typically involves the keyboard controller

	mov 	ax, 0x0000					; 0x0000:0x0500(0x00000500) -> ds:si
	mov 	ds, ax
	mov 	si, 0x0500

	not 	ax							; 0xffff:0x0510(0x00100500) -> es:di
	mov 	es, ax
	mov 	di, 0x0510

	mov 	al, [ds:si]					; save old values
	mov 	byte [.BufferBelowMB], al
	mov 	al, [es:di]
	mov 	byte [.BufferOverMB], al

	mov 	ah, 1						; check byte [0x00100500] == byte [0x0500]
	mov 	byte [ds:si], 0
	mov 	byte [es:di], 1
	mov 	al, [ds:si]
	cmp 	al, [es:di]
	jne 	.exit
	dec 	ah
.exit:
	mov 	al, [.BufferBelowMB]
	mov 	[ds:si], al
	mov 	al, [.BufferOverMB]
	mov 	[es:di], al
	;shr 	ax, 8

	; restore flags + registers (CC)
	pop 	ds
	pop 	di
	pop 	si
	popf								; NOTE: this re-enables hardware interrupts

	ret
	
.BufferBelowMB:	db 0
.BufferOverMB	db 0

;
; query_a20_support: detects if and how the A20 line is supported on this machine.
;
; REQUIRED:
;	
;
; IN:
;   
;
; OUT:
;   AH = bit 0 set if supported on keyboard controller,

; CLOBBERS:
;   AX
;
query_a20_support:
	pushf							; preserve EFLAGS to ensure IF is restored
	cli								; disable hardware interrupts because we are dealing with the keyboard controller

	call .wait_io1
	mov al, 0xad
	out 0x64, al
	
	call .wait_io1
	mov al, 0xd0
	out 0x64, al
	
	mov 	ax, 0x2403				
	int 	0x15					; call interrupt
	jc 		.error					; jump to error subroutine if carry flag is set

	test 	ah, ah					; check if AH is 0
	jnz 	.error					; if non-zero 

	mov ah, bl						; move result from BL to AH for return						

	pop bx							; restore BX to comply with CC
	ret
.wait_io1:
	in al, 0x64
	test al, 2
	jnz .wait_io1
	ret
.error:
	stc								; set carry flag to signal an error has occurred
	pop bx							; restore BX to comply with CC
	ret

;
; enable_a20_keyboard_controller: attempts to enable the A20 line using the keyboard controller.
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
;   AX
;
enable_a20_keyboard_controller:
	pushf							; preserve EFLAGS to ensure IF is restored
	cli								; disable hardware interrupts because we are dealing with the keyboard controller

	call .wait_io1
	mov al, 0xad
	out 0x64, al
	
	call .wait_io1
	mov al, 0xd0
	out 0x64, al
	
	call .wait_io2
	in al, 0x60
	push eax
	
	call .wait_io1
	mov al, 0xd1
	out 0x64, al
	
	call .wait_io1
	pop eax
	or al, 2
	out 0x60, al
	
	call .wait_io1
	mov al, 0xae
	out 0x64, al

    call .wait_io1
	popf							; restore EFLAGS
	ret
.wait_io1:
	in al, 0x64
	test al, 2
	jnz .wait_io1
	ret
.wait_io2:
	in al, 0x64
	test al, 1
	jz .wait_io2
	ret

;
;
; enable_a20: attempts to enable the A20 line, halting the CPU if it fails.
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
;   CF
;
; NOTE: the success of this routine is guaranteed through the usage of various methods
;
enable_a20:
	clc										; clear the CF
	pusha									; push ALL 16-bit GPRs to the stack, avoiding any clobbering

	xor		bx, bx							; discard bx

	call 	get_a20_state					; attempt to get the state of the A20 flag

	test 	ah, ah							; check if the A20 state result is 0
	jnz 	.done							; if NOT, the A20 line is already enabled!!!

	call 	query_a20_support				; query whether the A20 line is actually supported
	jc		.bios_int						; if an error occurred, we can assume only the BIOS interrupt is supported.
	mov 	bl, ah							; move the result of the routine to the BL register
	test 	bl, 1							; if the 1st bit is set...
	jnz 	.keyboard_controller			; attempt to toggle using the keyboard controller

	test 	bl, 2							; if the 2nd bit is set...
	jnz 	.fast_gate						; attempt to toggle using the A20 fast gate
.bios_int:
	mov 	ax, 0x2401
	int 	0x15							; call interrupt
	jc 		.fast_gate

	test 	ah, ah							; check if the value of AH is zero
	jnz 	.fast_gate

	call 	get_a20_state					; verify the method worked
	test 	ah, ah							; check if the value of AH is zero
	jnz 	.done							; if non-zero, we did it !!!! :>
.fast_gate:
	in 		al, 0x92
	test 	al, 2
	jnz 	.done

	or 		al, 2
	and 	al, 0xfe
	out 	0x92, al

	call 	get_a20_state					; verify the method worked
	test 	ah, ah							; check if the value of AH is zero
	jnz 	.done							; if non-zero, we did it !!!! :>

	test 	bh, bh							; check if there was already attempt using the keyboard controller
	jnz 	.failed							; if non-zero, we failed again :<<<<
.keyboard_controller:
	call 	enable_a20_keyboard_controller  ; now we try using the keyboard controller!!!

	call 	get_a20_state					; verify the method worked
	test 	ah, ah							; check if the value of AH is zero
	jnz 	.done							; if non-zero, we did it !!!! :>

	mov 	bh, 1							; flag enable attempt with keyboard controller

	test 	bl, 2
	jnz 	.fast_gate

	; bwehhh we failed again :<<<<<<<
.failed:
	; log our error and hang
    oerror	a20_unactivated_error, a20_unactivated_length
	hlt										; unreachable
	ret
.done:
	popa
	ret

%endif
