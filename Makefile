all: build link

run: all
	qemu-system-i386 -fda target/os.img -display sdl

build:
	nasm -f bin stage1/boot.asm -o target/first.bin
	nasm -f bin stage2/boot.asm -o target/second.bin

link:
	dd if=/dev/zero of=target/os.img bs=512 count=2880

	dd if=target/first.bin of=target/os.img conv=notrunc
	dd if=target/second.bin of=target/os.img bs=512 seek=1 conv=notrunc

clean: 
	rm target/first.bin
	rm target/second.bin
	rm target/os.img
