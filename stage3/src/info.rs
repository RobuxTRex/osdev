use core::fmt::Display;

use crate::{mem::source::MMapSource, scanner::Scanner};

const MAX_BOOTINFO_SIZE: usize = 128;

/// Boot info provided by stage 2 of the bootloader to inform stage 3 of supported features,
/// and other info regarding the state of the machine.
///
/// Some of this data will be useful here, other data will be passed directly through to the kernel.
#[repr(C)]
pub struct BootInfo {
    pub cpuid_max_leaf: u32,
    pub cpuid_extensions_max_leaf: u32,
    pub cpuid_features_edx: u32,
    pub cpuid_features_ecx: u32,
    pub cpuid_extensions_features_edx: u32,
    pub cpuid_extensions_features_ecx: u32,
    pub mmap_buffer_address: u32,
    pub mbr_signature: u32,
    pub mmap_count: u8,
    pub mmap_source: MMapSource,
    pub cpuid_supported: bool,
    pub cpuid_extensions_supported: bool,
    pub boot_drive: u8,
    pub msrs_available: bool,
    pub long_mode_available: bool,
    pub drive_extensions_version_major: u8,
    pub drive_extensions_support_mask: u8,
    pub lba_support: bool,
    pub chs_sectors_per_track: u8,
    pub chs_heads: u8,
    pub pci_supported: bool,
    pub pci_version_major: u8,
    pub pci_version_minor: u8,
    pub pci_last_bus: u8,
    pub pci_support_flags: u8,
}

impl BootInfo {
    /// Constructs a new BootInfo.
    ///
    /// This reads exactly `len` bytes from `ptr`, before sequentially reading
    /// the result, confirming it matches the boot info signature, and supplying
    /// the results into the struct.
    ///
    /// ## Panic
    /// This function panics when:
    /// - A malformed length (one that is not the actual size of the BootInfo struct) is provided;
    /// - The first two bytes of the read bytes, if any, do not match the expected signature of
    ///   `0xB123B123` (meaning it is not a valid BootInfo struct)
    ///
    /// ## Safety
    /// Behavior is undefined when any conditions set by [from_raw_parts](core::slice::from_raw_parts)
    /// are violated.
    pub fn build(ptr: *const u8, len: usize) -> Self {
        // Sanity check len
        if len == 0 || len > MAX_BOOTINFO_SIZE {
            panic!("expected sane length value")
        }

        // Retrieve the boot info bytes from the provided ptr
        let bytes = unsafe { core::slice::from_raw_parts(ptr, len) };

        // Construct a scanner instance with our retrieved bytes
        let mut scanner = Scanner::new(bytes);

        // Verify the signature matches what we expect;
        // if not, we're reading somewhere BAD! and stage 2 LIED to us!
        let signature = scanner.read::<u32>().unwrap(); // Only will panic if the memory region is unreadable
        if signature != 0xB123B123 {
            panic!(
                "expected a valid boot info signature from stage 2, found {}",
                signature
            );
        }

        // Read sequentially and supply values
        Self {
            cpuid_max_leaf: scanner.read::<u32>().unwrap(),
            cpuid_extensions_max_leaf: scanner.read::<u32>().unwrap(),
            cpuid_features_edx: scanner.read::<u32>().unwrap(),
            cpuid_features_ecx: scanner.read::<u32>().unwrap(),
            cpuid_extensions_features_edx: scanner.read::<u32>().unwrap(),
            cpuid_extensions_features_ecx: scanner.read::<u32>().unwrap(),
            mmap_buffer_address: scanner.read::<u32>().unwrap(),
            mbr_signature: scanner.read::<u32>().unwrap(),
            mmap_count: scanner.read::<u8>().unwrap(),
            mmap_source: scanner.read::<u8>().unwrap().into(),
            cpuid_supported: scanner.read::<bool>().unwrap(),
            cpuid_extensions_supported: scanner.read::<bool>().unwrap(),
            boot_drive: scanner.read::<u8>().unwrap(),
            msrs_available: scanner.read::<bool>().unwrap(),
            long_mode_available: scanner.read::<bool>().unwrap(),
            drive_extensions_version_major: scanner.read::<u8>().unwrap(),
            drive_extensions_support_mask: scanner.read::<u8>().unwrap(),
            lba_support: scanner.read::<bool>().unwrap(),
            chs_sectors_per_track: scanner.read::<u8>().unwrap(),
            chs_heads: scanner.read::<u8>().unwrap(),
            pci_supported: scanner.read::<bool>().unwrap(),
            pci_version_major: scanner.read::<u8>().unwrap(),
            pci_version_minor: scanner.read::<u8>().unwrap(),
            pci_last_bus: scanner.read::<u8>().unwrap(),
            pci_support_flags: scanner.read::<u8>().unwrap(),
        }
    }
}

impl Display for BootInfo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            r#"
>> Boot Info <<

> CPUID <
CPUID Supported: {}
CPUID Max Leaf: {}
CPUID Features (ECX): {}
CPUID Features (EDX): {}
Extended CPUID Supported: {}
Extended CPUID Max Leaf: {}
Extended CPUID Features (ECX): {}
Extended CPUID Features (EDX): {}

> Memory Map <
Memory Map Buffer Address: {}
Memory Map Entry Count: {}
Memory Map Source: {}

> Drive <
Boot Drive Type: {}
Drive Extensions Version: v{}
Drive Extensions Support Mask: {}
LBA Supported: {}
CHS Sectors per Track (if applicable): {}
CHS Head Count (if applicable): {}

> PCI <
PCI Supported: {}
PCI Version: v{}.{}
PCI Most Significant Bus: {}
PCI Support Flags: {}

> Miscellaneous <
MSRs Available: {}
Long Mode Supported: {}

"#,
            self.cpuid_supported,
            self.cpuid_max_leaf,
            self.cpuid_features_ecx,
            self.cpuid_features_edx,
            self.cpuid_extensions_supported,
            self.cpuid_extensions_max_leaf,
            self.cpuid_extensions_features_ecx,
            self.cpuid_extensions_features_edx,
            self.mmap_buffer_address,
            self.mmap_count,
            self.mmap_source,
            self.boot_drive,
            self.drive_extensions_version_major,
            self.drive_extensions_support_mask,
            self.lba_support,
            self.chs_sectors_per_track,
            self.chs_heads,
            self.pci_supported,
            self.pci_version_major,
            self.pci_version_minor,
            self.pci_last_bus,
            self.pci_support_flags,
            self.msrs_available,
            self.long_mode_available
        )
    }
}
