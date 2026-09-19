.PHONY: run build assemble compile link image clean mbr_signature

# === Constants ===
HDD_IMAGE := images/hdd.img
SSD_IMAGE := images/sdd.img

STAGE1_DIR := stage1
STAGE2_DIR := stage2
STAGE3_DIR := stage3
TARGET_DIR := target
IMAGE_DIR := images

CARGO_BUILD := cd $(STAGE3_DIR) && cargo +nightly build --release --target x86-stage3.json -Zjson-target-spec -Z build-std=core,compiler_builtins -Z build-std-features=compiler-builtins-mem
CARGO_BUILD_CP := objcopy -O binary --strip-all $(STAGE3_DIR)/target/x86-stage3/release/stage3 $(TARGET_DIR)/stage3.bin

# === Defaults ===
PLATFORM := $(shell uname -s)

BITS := 64
ARCH := x86
DEBUG := 0
KVM := 0

NO_CPUID := 0
NO_DRIVE_EXTS := 0
NO_LBA := 0

HDD_SIZE := 1
SSD_SIZE := 4

INCLUDE_CARGO := 0
INCLUDE_IMAGES := 0

# === Dynamic Variables ===
# stage2 debug flags
ASSEMBLE_FLAGS :=

ifeq ($(NO_CPUID),1)
	ASSEMBLE_FLAGS += -DFORCE_NO_CPUID
endif

ifeq ($(NO_DRIVE_EXTS),1)
	ASSEMBLE_FLAGS += -DFORCE_NO_DRIVE_EXTS
endif

ifeq ($(NO_LBA),1)
	ASSEMBLE_FLAGS += -DFORCE_NO_DRIVE_LBA
endif

# command used to run the emulator
RUN_COMMAND := qemu-system-$(ARCH)

# append bits if x86 target
ifeq ($(strip $(ARCH)),x86)
	RUN_COMMAND := qemu-system-$(ARCH)_$(BITS)
endif

# extra run flags for QEMU
RUN_FLAG :=

# whether QEMU should be verbose
# whether the host should wait for GDB (debug)
ifeq ($(DEBUG),1)
	RUN_FLAG += -S
	RUN_FLAG += -d guest_errors
endif

# whether near-native execution is enabled

ifeq ($(KVM),1)
	RUN_FLAG += -enable-kvm
endif

# adds any extra drives IF present
RUN_DRIVES :=

ifneq ($(wildcard $(IMAGE_DIR)/hdd.img),)
	RUN_DRIVES += -drive id=hdd,file=$(IMAGE_DIR)/hdd.img,format=raw,if=none
	RUN_DRIVES += -device ide-hd,drive=hdd
endif

ifneq ($(wildcard $(IMAGE_DIR)/ssd.img),)
	RUN_DRIVES += -drive id=ssd,file=$(IMAGE_DIR)/ssd.img,format=raw,if=none
	RUN_DRIVES += -device ich9-ahci,id=ahci
    RUN_DRIVES += -device ide-hd,drive=ssd,bus=ahci.0 
endif

# === Targets ===
all: clean image build run
build: assemble compile link mbr_signature

run:
	$(RUN_COMMAND) \
		-drive id=boot,file=$(TARGET_DIR)/os.img,format=raw $(RUN_DRIVES) \
		-serial stdio \
		-display sdl \
		-s $(RUN_FLAG)

assemble:
	@mkdir -p $(TARGET_DIR)
	nasm -f bin $(STAGE1_DIR)/boot.asm -o $(TARGET_DIR)/stage1.bin -i $(STAGE1_DIR)
	nasm -f bin $(ASSEMBLE_FLAGS) $(STAGE2_DIR)/boot.asm -o $(TARGET_DIR)/stage2.bin -i $(STAGE2_DIR)

compile:
	@mkdir -p $(TARGET_DIR)
	$(CARGO_BUILD)
	$(CARGO_BUILD_CP)

link:
	dd if=/dev/zero of=$(TARGET_DIR)/os.img bs=512 count=2280

	dd if=$(TARGET_DIR)/stage1.bin of=$(TARGET_DIR)/os.img conv=notrunc
	dd if=$(TARGET_DIR)/stage2.bin of=$(TARGET_DIR)/os.img seek=1 conv=notrunc
	dd if=$(TARGET_DIR)/stage3.bin of=$(TARGET_DIR)/os.img seek=17 conv=notrunc

image: $(HDD_IMAGE) $(SSD_IMAGE)
	@echo "IMAGE CREATION - HDD_SIZE=$(HDD_SIZE)G SSD_SIZE=$(SSD_SIZE)G"

clean: 
	rm -rf $(TARGET_DIR)
	@if [ $(INCLUDE_CARGO) -eq 1 ]; then cd $(STAGE3_DIR) && cargo clean; fi
	@if [ $(INCLUDE_IMAGES) -eq 1 ]; then rm -rf $(IMAGE_DIR); fi

# NOTE: 0x1B8 -> 440
mbr_signature:
	dd if=/dev/urandom of=target/os.img bs=1 seek=440 count=4 conv=notrunc

$(HDD_IMAGE):
	@mkdir -p $(IMAGE_DIR)
	@echo "Creating a new HDD image..."
	qemu-img create -f raw $@ $(HDD_SIZE)G

$(SSD_IMAGE):
	@mkdir -p $(IMAGE_DIR)
	@echo "Creating a new SSD image..."
	qemu-img create -f raw $@ $(SSD_SIZE)G
