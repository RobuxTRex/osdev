# Testing
It is assumed a POSIX-like terminal is used. The recommended platform is Linux/BSD, however WSL may be used.

This will be automated in a Make build system in the future.

## EFI
To build the EFI target, use:
```bash
cargo efi
```

Then, create a virtual ESP partition via. your filesystem in the workspace root.
Verify the directory `esp/EFI/BOOT/` exists, and move the compiled `.efi` file in `target` to the `BOOT` directory as `BOOTX64.EFI`.

Before testing, ensure valid `OVMF.fd` file(s) exist somewhere on your filesystem, ideally in this workspace for convenience.
You can acquire the `CODE` and `VARS` OVMFs from QEMU here; it is assumed these will be used: https://qemu.weilnetz.de/test/ovmf/usr/share/OVMF/

The following QEMU command can now be executed to emulate the EFI application; substitute paths where necessary:
```bash
qemu-system-x86_64 -machine q35 -m 512 -drive if=pflash,format=raw,unit=0,readonly=on,file=OVMF_CODE_FILE -drive if=pflash,format=raw,unit=1,file=OVMF_VARS_FILE -drive format=raw,file=fat:rw:ESP_DIRECTORY -net none
```

## i686
To build the i686 target, use:
```bash
cargo i686
```

Then, convert the built ELF executable into a binary:
```bash
objcopy -O binary i686 i686.bin
```

Finally, link the binary into an image file that can be emulated in QEMU:
```bash
dd if=i686.bin of=i686.img bs=512 count=2280 conv=notrunc
```

This can now be emulated in QEMU as so:
```bash
qemu-system-i386 -m 512 -drive id=boot,file=i686.img,format=raw -serial stdio
```
