%ifndef DRIVE_ASM
%define DRIVE_ASM

section .text

%include "devices/serial.asm"

; low-memory temporary buffer to load stage 3, because real mode cannot directly address our target: 0x100000
; this addresses the segment; the physical address is 0x20000
%define STAGE3_TEMP_SEGMENT 0x2000
; the amount of sectors to read to load stage 3
%define STAGE3_SECTORS 0x7F ; 65024 bytes (63.5KiB)
; stage 1 + stage 2 sectors (1 + 8) -> 9 
%define STAGE3_START_LBA 0x11

; the physical address is 0x40000 ^^
%define MBR_SEGMENT 0x4000
; the amount of sectors to read
%define MBR_SECTORS 0x01
; occurs within the first sector (440)
%define MBR_START_LBA 0x00

section .rodata
    ;
    ; stage3_dap: LBA DAP for reading the stage 3 bootloader off the disk.
    ;
    stage3_dap:
        db      0x10                ; DAP size
        db      0                   ; reserved
        dw      STAGE3_SECTORS      ; number of sectors to read
        dw      0x0000              ; buffer offset
        dw      STAGE3_TEMP_SEGMENT ; buffer segment
        dq      STAGE3_START_LBA    ; starting LBA to read from

    ;
    ; mbr_dap: LBA DAP for reading the MBR signature (supplied to stage 3)
    ;
    mbr_dap:
        db      0x10                ; DAP size
        db      0                   ; reserved
        dw      MBR_SECTORS         ; number of sectors to read
        dw      0x0000              ; buffer offset
        dw      MBR_SEGMENT         ; buffer segment
        dq      MBR_START_LBA       ; starting LBA to read from

    mbr_read_error: 
        db "Unable to read the MBR signature from the boot drive; ", 0x0D, 0x0A, 0
    mbr_read_length: equ $ - mbr_read_error - 3

section .data
    drive_extensions_bitmask:       db 0        ; bitmask containing drive extension support values (INT 13h, 41)
    drive_extensions_major_version: db 0        ; major version of drive extension support
    lba_support:                    db 0        ; whether LBA is supported
    chs_sectors_per_track:          db 0        ; number of sectors per track (CHS ONLY)
    chs_heads:                      db 0        ; number of heads (CHS ONLY)
    mbr_signature:                  dd 0        ; 4-byte MBR signature for this boot drive

section .text

;
; get_drive_extensions: gets drive extensions for the boot drive using a BIOS interrupt.
;
; REQUIRED:
;   [boot_drive] = DL value at bootloader entry
;
; IN:
;   
;
; OUT:
;   AH = error code if failure
;   CF = set if unsupported or on failure
;
; CLOBBERS:
;   AX, DX, CL, DL, CF
;
get_drive_extensions:
    clc                                                 ; clear CF

    ; call interrupt
    push        bx                                      ; save BX value to comply with CC
    mov         ah, 0x41                                ; check extensions present
    mov         dl, [boot_drive]                        ; boot drive index
    mov         bx, 0x55AA                              ; to be flipped.. i guess?
    int         13h                                     ; call BIOS interrupt
    xor         dl, dl                                  ; discard boot drive value
    jc          .cf_set                                 ; extensions not present

    cmp         bx, 0xAA55                              ; verify BIOS flipped BX input
    jne         .error                                  ; jump if it didn't
    pop         bx                                      ; restore BX value to comply with CC

    mov         [drive_extensions_major_version], al    ; store the drive extension major version
    mov         [drive_extensions_bitmask], cl          ; store the drive extension bitmask

    ret
.error:
    stc
.cf_set:
    pop         bx                                      ; restore BX value to comply with CC
    ret

;
; check_lba_support: checks whether the boot drive supports LBA or must fallback 
;                       to legacy CHS addressing.
;
; REQUIRED:
;   [drive_extensions_bitmask] = bitmask containing drive extension features for the boot drive
;
; IN:
;   
;
; OUT:
;   AH = whether LBA is supported
;
; CLOBBERS:
;   AH
;
check_lba_support:
    mov         ah, [drive_extensions_bitmask]  ; copy bitmask to the AH register
    and         ah, 0001b                       ; retrieve bit 1 only
    mov         [lba_support], ah               ; store LBA support result in global
    
    ret

;
; get_chs_geometry: supplies the [chs_sectors_per_track] and [chs_heads] globals with the geometry
;                   of the boot drive. (CHS)
;
; REQUIRED:
;   [drive_extensions_bitmask] = bitmask containing drive extension features for the boot drive
;
; IN:
;   
;
; OUT:
;   CF = set on geometry probing failure
;
; CLOBBERS:
;   AH, CX, DX, CF
;
get_chs_geometry:
    clc                                     ; clear carry flag
    push        bx                          ; save BX; overriden if running on a floppy (CC)
    push        di                          ; save DI; overriden if running on a floppy (CC)

    xor         ax, ax                      ; discard AX to discard ES
    mov         es, ax                      ; some BIOSes have a known issue with clobbered ES:DIs, requiring it to be 0000:0000
    xor         di, di                      ; discard DI

    mov         ah, 0x08                    ; AH 8h -> geometry check function
    mov         dl, [boot_drive]            ; copy boot drive type to DL
    int         0x13                        ; call interurpt and probe geometry
    jc          .failure                    ; on failure, jump to .failure subroutine

    and         cl, 0x3F                    ; CL bits 0->5 are sectors per track
    mov         [chs_sectors_per_track], cl ; record sector count per track in global

    movzx       dx, dh                      ; move to larger register in case of overflow (discards dx)
    inc         dx                          ; DH = max head index, so head count is DH + 1
    mov         [chs_heads], dx             ; record head count in global

    pop         bx                          ; restore BX (CC)
    pop         di                          ; restore DI (CC)

    ret
.failure:
    stc                                     ; set carry flag if not set already
    pop         bx                          ; restore BX (CC)
    pop         di                          ; restore DI (CC)
    ret

;
; load_mbr: loads the MBR signature from disk and copies it into [mbr_signature].
;
; IN:
;   
;
; OUT:
;   EAX = the MBR signature
;
; CLOBBERS:
;   EAX, CX, DX, ES, CF, DF
;
load_mbr:
    push        ds                                  ; preserve DS to comply with CC

    ; read sector 0
    call        load_disk_mbr
    jc          .failure

    ; store signature
    mov         ax, MBR_SEGMENT
    mov         ds, ax
    mov         eax, dword [0x1B8]                  ; DS:0x1B8 = 0x4000:0x1B8

    ; store signature
    pop         ds                                  ; restore DS to original value
    mov         [mbr_signature], eax                ; load into global

    ret

.failure:
    oerror      mbr_read_error, mbr_read_length
    pop         ds                                  ; restore DS to comply with CC
    ret

;
; load_disk_stage3_lba: loads stage 3 of the bootloader from the disk into memory using LBA.
;
; IN:
;   
;
; OUT:
;   AH = error code on failure
;   CF = set on read failure
;
; CLOBBERS:
;   AX, DX, ES, CF, DF
;
load_disk_stage3_lba:
    push        si                      ; preserve SI to comply with CC
    push        ds                      ; preserve DS to comply with CC
    
    xor         ax, ax
    mov         ds, ax
    mov         si, stage3_dap          ; load the DAP into SI
    call        read_lba
    
    pop         ds                      ; restore DS to comply with CC
    pop         si                      ; restore SI to comply with CC
    
    ret

;
; load_disk_stage3_chs: loads stage 3 of the bootloader from the disk into memory using CHS.
;
; IN:
;   
;
; OUT:
;   AH = error code on failure
;   CF = set on read failure
;
; CLOBBERS:
;   AX, CX, DX, ES, CF, DF
;
load_disk_stage3_chs:
    mov         ax, STAGE3_START_LBA
    mov         cx, STAGE3_SECTORS
    mov         dx, STAGE3_TEMP_SEGMENT
    call        read_chs
    ret

;
; load_disk_mbr: loads the 1st sector of the boot drive, with the MBR signature located at 0x1B8.
;
; IN:
;   
;
; OUT:
;   AH = error code on failure
;   CF = set on read failure
;   DF = set on CHS, clear on LBA
;
; CLOBBERS:
;   AX, CX, DX, ES, CF, DF
;
load_disk_mbr:
    push        si                      ; preserve SI to comply with CC
    push        ds                      ; preserve DS to comply with CC

    ; incase of LBA...
    xor         ax, ax
    mov         ds, ax
    mov         si, mbr_dap             ; load the DAP into SI

    ; incase of CHS...
    mov         ax, MBR_START_LBA
    mov         cx, MBR_SECTORS
    mov         dx, MBR_SEGMENT

    ; read the disk
    call        read_disk

    pop         ds                      ; restore DS to comply with CC
    pop         si                      ; restore SI to comply with CC

    ret

;
; read_disk: reads from the disk into memory using the best supported method.
;
; IN:
;   SI = location of the LBA DAP to read
;   AX = starting LBA of the read
;   CX = number of sectors to read
;   DX = memory sector to read the result into
;
; OUT:
;   AH = error code on failure
;   CF = set on read failure
;   DF = set on CHS, clear on LBA
;
; CLOBBERS:
;   AX, CX, DX, ES, CF, DF
;
read_disk:
    cmp     [lba_support], 0    ; check if LBA is supported or not
    je      read_chs            ; read stage 3 using CHS
    jne     read_lba            ; read stage 3 using LBA

    ret

;
; read_lba: uses LBA to read from the disk into memory.
;
; REQUIRED:
;   [lba_support] = 1
;
; IN:
;   SI = location of the LBA DAP to read
;
; OUT:
;   AH = error code on failure
;   CF = set on read failure
;   DF = 0
;
; CLOBBERS:
;   AX, DX, ES, CF, DF
;
; NOTE: valid error codes for AH on failure are as follows ->
;   * 0x00 -> LBA is not supported
;
read_lba:
    clc                                 ; clear carry flag
    cld                                 ; clear direction flag

    oserialstr  .entry_str

    cmp         byte [lba_support], 1   ; confirm LBA is supported
    jne         .no_lba                 ; for some reason, it isn't!!!

    mov         ah, 0x42                ; AH 42h -> extended read
    mov         dl, [boot_drive]        ; copy boot drive type to DL
    int         0x13                    ; call interrupt and read
    jc          .read_error             ; read error :<

    ret
.no_lba:
    xor         ah, ah                  ; AH = 0h -> LBA is not supported
    jmp         .failure
.read_error:
    mov         ah, 1                   ; AH = 1h -> LBA read error
.failure:
    stc
    ret

.entry_str: db "Attempting to read the disk using LBA...", 0x0D, 0x0A, 0

;
; read_chs: uses CHS to read from the disk into memory, one sector at a time,
;           retrying a maximum of 3 times.
;
; REQUIRED:
;   [chs_sectors_per_track] = number of sectors per track
;   [chs_heads] = number of heads
;
; IN:
;   AX = starting LBA of the read
;   CX = number of sectors to read
;   DX = memory sector to read the result into
;
; OUT:
;   AH = error code on failure
;   CF = set if a failure occurred
;   DF = 1
;
; CLOBBERS:
;   AX, DX, CX, ES, CF, DF
;
; NOTE: valid error codes for AH on failure are as follows ->
;   * 0x00 -> unknown error
;   * 0x01 -> invalid CHS geometry ([chs_sectors_per_track] or [chs_heads] not set)
;   * 0x02 -> exhausted the max CHS cylinder limit
;   * 0x03 -> exhausted the max read tries for a sector
;
read_chs:
    clc                                             ; clear the carry flag
    std                                             ; set the direction flag
    
    push        bx                                  ; preserve BX to comply with CC
    push        si                                  ; preserve SI to comply with CC

    oserialstr  .entry_str

    cmp         byte [chs_sectors_per_track], 0     ; verify the CHS sectors per track is set
    jne         .invalid_geometry                   ; it isn't!!

    ; configure values from input
    mov         word [.current_lba], ax
    mov         word [.remaining], cx
    mov         word [.current_segment], dx
.sector_loop:
    cmp         word [.remaining], 0                ; check if we have any remaining sectors to read
    je          .done                               ; if not, we are done!

    ; convert LBA to CHS
    ;
    ; SPT = sectors p/ track
    ;
    ; sector = (LBA % SPT) + 1
    ; head = (LBA / SPT) % heads
    ; cylinder = LBA / (spt * heads)
    mov         ax, [.current_lba]                  ; move current LBA into AX
    xor         dx, dx                              ; discard DX
    movzx       cx, byte [chs_sectors_per_track]    ; move the number of SPT into CX, padding with zeros for the remaining space
    div         cx                                  ; AX = LBA / SPT, DX = LBA % SPT
    inc         dx
    mov         bl, dl                              ; BL = sector

    xor         dx, dx                              ; discard DX
    div         word [chs_heads]                    ; AX = cylinder, DX = head

    cmp         ax, 1023                            ; verify the CHS cylinder addressing limit has not been reached...
    ja          .address_limit                      ; failure !!

    ; supply registers for INT 13h, AH=02h
    mov         ch, al                              ; cylinder bits 0->7
    mov         cl, bl                              ; sector bits 0->5
    shr         ax, 8                               ; AL now holds cylinder bits 8->9 (relative bits 0->1)
    and         al, 0x03
    shl         al, 6
    or          cl, al                              ; CL bits 6->7 = cylinder bits 8->9

    mov         dh, dl                              ; head
    mov         dl, [boot_drive]                    ; copy boot drive into DL

    mov         es, [.current_segment]              ; copy current segment to ES
    xor         bx, bx                              ; discard BX

    mov         al, 1                               ; read EXACTLY 1 sector this call
    mov         ah, 0x02                            ; read BIOS function (CHS)
    mov         si, 3                               ; supply SI with the max retry count (3)
.try_read:
    clc                                             ; clear carry flag to avoid previous attempt bleeding
    int         0x13                                ; call disk read interrupt
    jnc         .read_success                       ; jump to the read success routine if the carry flag is not set

    dec         si                                  ; decrement the try count to signal a failed try
    jz          .max_tries_exhausted                ; if we have ran out of disk tries... we've failed !!!

    xor         ax, ax                              ; AH 0h -> reset disk system function
    mov         dl, [boot_drive]                    ; copy boot drive into DL
    int         0x13                                ; call disk reset interrupt
    jc          .unknown                            ; unknown error!

    mov         al, 1                               ; resupply sector read count to AL
    mov         ah, 0x02                            ; resupply BIOS read function to AH (CHS)
    jmp         .try_read                           ; retry this subroutine
.read_success:
    inc         word [.current_lba]                 ; increment the current LBA we are attempting to read
    dec         word [.remaining]                   ; decrement the amount of sectors to be read
    add         word [.current_segment], 0x20       ; advance by 512 bytes / 0x20 paragraphs
    jmp         .sector_loop                        ; continue to read the next sector....
.done:
    pop         bx                                  ; restore BX to comply with CC
    pop         si                                  ; restore SI to comply with CC
    ret

.invalid_geometry:
    mov         ah, 1                               ; AH = 1 -> invalid CHS geometry
    jmp         .failure
.address_limit:
    mov         ah, 2                               ; AH = 2 -> addressing limit reached
    jmp         .failure
.max_tries_exhausted:
    mov         ah, 3                               ; AH = 3 -> max tries exhausted
    jmp         .failure
.unknown:
    xor         ah, ah                              ; AH = 0 -> unknown error
.failure:
    stc                                             ; set the carry flag if it has not been set already
    pop         bx                                  ; restore BX to comply with CC
    pop         si                                  ; restore SI to comply with CC
    ret

.current_lba:       dw 0
.remaining:         dw 0
.current_segment:   dw 0

.entry_str:         db "Attempting to read the disk using CHS...", 0x0D, 0x0A, 0

%endif
