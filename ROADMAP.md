Below I have formulated a list of actions to perform in order to load the kernel properly using the bootloader:

- [x] Write a 4-byte disk signature at `0x1B8`->`0x1BB` that acts as an MBR signature at *build time* (randomly generated). 
- [x] Call `INT 13h` in *stage 2* **once** to determine the MBR signature of the boot drive.
- [x] Read the MBR signature off *every* detected storage drive on the system 
- [ ] ... using ATA: HDDs, SSDs, even ATAPI devices (e.g. USB drives).
- [x] Determine which storage drive is the boot drive based on the prior read signature and the scanning performed now.
- [ ] Scan for a FAT filesystem on the boot drive.
- [ ] If not present, skip and move to the next drive.
- [ ] If present, scan for a `kernel.sys` entry file.
- [ ] If not present, skip and move to the next drive.
- [ ] If present, read the ELF metadata by walking each `PT_LOAD` header (each specifying `p_paddr`, `p_vaddr`, `p_filesz`, `p_memsz`, file offset), copying the file size byres from the file to the physical address, zero remaining memory bytes, and then jump to `e_entry` from the header.
- [ ] Potentially a decompressor in the future if kernel size becomes a concern.
