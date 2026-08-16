/// Boot info provided by stage 2 of the bootloader to inform stage 3 of supported features,
/// and other info regarding the state of the machine.
/// 
/// Some of this data will be useful here, others will be passed directly through to the kernel.
/// 
/// Note that the ordering of this struct is intentional and matches the order of the values in
/// memory.
#[repr(C)]
pub struct BootInfo {
    pub identifier: u32,
    pub cpuid_max_leaf: u32,
    pub cpuid_extensions_max_leaf: u32,
    pub cpuid_features_edx: u32,
    pub cpuid_features_ecx: u32,
    pub cpuid_extensions_features_edx: u32,
    pub cpuid_extensions_features_ecx: u32,
    pub mmap_buffer_address: u32,
    pub mmap_count: u8,
    pub mmap_source: u8,
    pub cpuid_supported: u8,
    pub cpuid_extensions_supported: u8,
    pub boot_drive: u8,
    pub msrs_available: u8,
    pub long_mode_available: u8,
    pub drive_extensions_version_major: u8,
    pub drive_extensions_support_mask: u8,
    pub lba_support: u8,
    pub chs_sectors_per_track: u8,
    pub chs_heads: u8,
    pub pci_supported: u8,
    pub pci_version_major: u8,
    pub pci_version_minor: u8,
    pub pci_last_bus: u8,
    pub pci_support_flags: u8,
}
