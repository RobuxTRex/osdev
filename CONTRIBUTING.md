> [!NOTE]
> i don't have a project name yet, so i'll just call it [PROJECTNAME] and sub in the name when i get one

# [PROJECTNAME]: Contributing

## Compiling
[PROJECTNAME] utilises [GNU Make](https://www.gnu.org/software/make/) to streamline building and emulating the bootloader accross platforms.

For general development, testing, and iteration, simply execute Make without any arguments. This executes the `clean`, `image`, `build` and `run` subcommands in one 
batch:
```sh
make
```

### Subcommands
Each subcommand supported is described with the name in the header, then a brief description, an example displaying the default flag values (if applicable), and finally any important notes.

If a command is an alias for other subcommands (exclusively `all` and `build`), then all flags that are supported by those respective subcommands may be used to tweak functionality.

#### run
Opens the [QEMU](https://www.qemu.org/) emulator with the built bootloader image at `target/os.img` with optional `ARCH` and `DEBUG` flags:
```sh
make run ARCH=x86 DEBUG=0
```

Valid `ARCH` values exclusively includes `i386` for IA-32 processors and `x86` for modern AMD64 processors. The `DEBUG` flag determines whether the emulator should halt until `gdb` is connected, allowing for intuitive debugging.

> [!IMPORTANT]
> The `os.img` file is required for this subcommand, which can be linked using the `build` subcommand.

#### image
Creates two new raw `.img` files in the `images` directory for HDD and SSD emulation respectively, with optional size flags:
```sh
make image HDD_SIZE=1 SSD_SIZE=4
```

The `HDD_SIZE` and `SSD_SIZE` flags measure the capacity of the respective image file in gibibytes.

#### clean
Purges any potentially unwanted build artifacts from the `build` subcommand, optionally including a `cargo` clean and `image` clean:
```sh
make clean INCLUDE_CARGO=0 INCLUDE_IMAGES=0
```

The `INCLUDE_CARGO` flag determines whether `cargo clean` is executed, and the `INCLUDE_IMAGES` flag will destroy the `images` directory if set.

> [!WARNING]
> This is a destructive action, purging the `target` directory and cargo artifacts/drive images *if* explicitly selected.

#### build
Builds each stage of the bootloader by assembling, compiling, and then linking the resulting binaries into an `os.img` file, all present in the `target` directory:
```sh
make build
```

> [!WARNING]
> All contents of the `target` directory will be destroyed by this subcommand.

#### assemble
Uses the [NASM](https://www.nasm.us/) assembler to assemble the `boot.asm` files in the
`stage1` and `stage2` directory, optionally including feature-based flags:
```sh
make assemble NO_CPUID=0 NO_DRIVE_EXTS=0 NO_LBA=0
```

The `NO_CPUID`, `NO_DRIVE_EXTS`, and `NO_LBA` flags will force their respective features
to fail detection; these are CPUID, drive extensions, and LBA support (as opposed to CHS-only).

#### compile
Executes `cargo build` in the `stage3` directory, explicitly forcing a nightly toolchain and the usage of the [custom build target](./stage3/x86-stage3.json):
```sh
make compile
```

The result of this command is copied as `stage3.bin` to the `target` directory.

#### link
Creates a new raw `os.img` file with a size of 1.44MiB, and continues to write all 3 compiled/assembled `.bin` files in the `target` directory to the image:
```sh
make link
```

####
Writes 4 random bytes to `0x1B8`->`0x1BB` in the built `os.img` file, acting as a MBR signature to the bootloader:
```sh
make mbr_signature
```
