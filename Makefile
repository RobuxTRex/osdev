all: build link
debug: builddebug link


run: all
	qemu-system-i386 \
		-drive file=target/os.img,format=raw \
		-serial stdio \
		-display sdl \
		-s

# replace line 2 with -fda target/os.img to boot from floppy
# append -S to not start guest until gdb says so
rundebug: all
	qemu-system-i386 \
		-drive file=target/os.img,format=raw \
		-serial stdio \
		-display sdl \
		-s -S

run64: all
	qemu-system-x86_64 \
		-drive file=target/os.img,format=raw \
		-serial stdio \
		-display sdl \
		-M q35 \
		-s

build:
	nasm -f bin stage1/boot.asm -o target/first.bin
	nasm -f bin stage2/boot.asm -o target/second.bin -i stage2
	
	cd stage3 && cargo +nightly build --release --target x86-stage3.json -Zjson-target-spec -Z build-std=core,compiler_builtins -Z build-std-features=compiler-builtins-mem
	objcopy -O binary --strip-all stage3/target/x86-stage3/release/stage3 target/third.bin

# this is purely to be used when I need to test something
builddebug:
	nasm -f bin stage1/boot.asm -o target/first.bin
	nasm -f bin -DFORCE_NO_DRIVE_LBA stage2/boot.asm -o target/second.bin -i stage2

	cd stage3 && cargo +nightly build --release --target x86-stage3.json -Zjson-target-spec -Z build-std=core,compiler_builtins -Z build-std-features=compiler-builtins-mem
	objcopy -O binary --strip-all stage3/target/x86-stage3/release/stage3 target/third.bin

link:
	dd if=/dev/zero of=target/os.img bs=512 count=2880

	dd if=target/first.bin of=target/os.img conv=notrunc
	dd if=target/second.bin of=target/os.img bs=512 seek=1 conv=notrunc
	dd if=target/third.bin of=target/os.img bs=512 seek=17 conv=notrunc

clean: 
	rm target/first.bin
	rm target/second.bin
	rm target/third.bin
	rm target/os.img

	cd stage3 && cargo clean
