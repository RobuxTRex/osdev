use core::fmt::{Display, Write};

use crate::{io::serial::SerialWriter, primitives::FixedString, scanner::Scanner};

/// The starting address of the EBDA to scan for the RSDP.
const RSDP_START_ADDRESS: usize = 0xE0000;
/// The ending address of the EBDA to scan for the RSDP.
const RSDP_END_ADDRESS: usize = 0xFFFFF;

/// Trait presenting a data structure representing a version of the RSDP, as outlined
/// by ACPI v6.4.
///
/// Currently the only implementors are [AcpiRsdp], for v1.0, and [AcpiXsdp], for v2.0+.
pub trait AcpiRsdpDataStructure: Sized {
    /// The raw size, in bytes, of this data structure in its raw/C form.
    const RAW_SIZE: usize;

    fn build(ptr: *const u8) -> Self;
}

/// Data structure, as defined in the ACPI specification (version 1.0)
/// of the RSDP.
///
/// This points to the RSDT, which needs to be parsed in order to interface
/// with the ACPI.
pub struct AcpiRsdp {
    /// A byte used to verify the first 20 bytes of the RSDP.
    pub checksum: u8,

    /// An OEM-supplied string that identifies the OEM.
    pub oem_id: FixedString<6>,

    /// The RSDP revision.
    /// This can be inferred by the struct type, but is present anyway for convenience.
    pub revision: u8,

    // A 32-bit physical address pointing to the RSDT.
    pub rsdt_address: u32,
}

/// Data structure, as defined in the ACPI specification (version 2.0)
/// of the XSDP.
///
/// This points to the XSDT, which needs to be parsed in order to interface
/// with the ACPI.
pub struct AcpiXsdp {
    /// A byte used to verify the first 20 bytes of the RSDP.
    pub checksum: u8,

    /// An OEM-supplied string that identifies the OEM.
    pub oem_id: FixedString<6>,

    /// The RSDP revision.
    /// This can be inferred by the struct type, but is present anyway for convenience.
    pub revision: u8,

    // A 32-bit physical address pointing to the RSDT.
    #[deprecated(
        since = "0.0.1",
        note = "the RSDT address should be ignored in favor of the XSDT address in XSDP"
    )]
    pub rsdt_address: u32,

    /// The size of the XSDP (RSDP size if fixed, XSDP size may change in future revisions).
    pub length: u32,

    /// A 64-bit physical address pointing to the XSDT.
    /// The XSDT should be used regardless of architecture, as the RSDT is deprecated.
    pub xsdt_address: u64,

    /// A checksum used for the entire table.
    pub extended_checksum: u8,
}

/// Enum containing the two possible types of RSDP, as according to ACPI v6.4.
pub enum Rsdp {
    V1(AcpiRsdp),
    V2(AcpiXsdp),
}

impl AcpiRsdpDataStructure for AcpiRsdp {
    // char Signature[8]; -> 8 [8]
    // uint8_t Checksum; -> 1 [9]
    // char OEMID[6]; -> 6 [15]
    // uint8_t Revision; -> 1 [16]
    // uint32_t RsdtAddress; -> 4 [20]
    const RAW_SIZE: usize = 20;

    fn build(ptr: *const u8) -> AcpiRsdp {
        // Retrieve the boot info bytes from the provided ptr
        let bytes = unsafe { core::slice::from_raw_parts(ptr, Self::RAW_SIZE) };

        // Construct a scanner instance with our retrieved bytes
        let mut scanner = Scanner::new(bytes);

        let signature = scanner.read_var::<FixedString<8>, 8>().unwrap();
        if signature.as_str() != "RSD PTR " {
            panic!("expected a valid ACPI RSDP signature");
        }

        AcpiRsdp {
            checksum: scanner.read::<u8>().unwrap(),
            oem_id: scanner.read_var::<FixedString<6>, 6>().unwrap(),
            revision: scanner.read::<u8>().unwrap(),
            rsdt_address: scanner.read::<u32>().unwrap(),
        }
    }
}

impl AcpiRsdpDataStructure for AcpiXsdp {
    // char Signature[8]; -> 8 [8]
    // uint8_t Checksum; -> 1 [9]
    // char OEMID[6]; -> 6 [15]
    // uint8_t Revision; -> 1 [16]
    // uint32_t RsdtAddress; -> 4 [20]
    //
    // uint32_t Length; -> 4 [24]
    // uint64_t XsdtAddress; -> 8 [32]
    // uint8_t ExtendedChecksum; -> 1 [33]
    // uint8_t reserved[3]; -> 3 [36]
    const RAW_SIZE: usize = 36;

    fn build(ptr: *const u8) -> AcpiXsdp {
        // Retrieve the boot info bytes from the provided ptr
        let bytes = unsafe { core::slice::from_raw_parts(ptr, Self::RAW_SIZE) };

        // Construct a scanner instance with our retrieved bytes
        let mut scanner = Scanner::new(bytes);

        let signature = scanner.read_var::<FixedString<8>, 8>().unwrap();
        if signature.as_str() != "RSD PTR " {
            panic!("expected a valid ACPI RSDP signature");
        }

        AcpiXsdp {
            checksum: scanner.read::<u8>().unwrap(),
            oem_id: scanner.read_var::<FixedString<6>, 6>().unwrap(),
            revision: scanner.read::<u8>().unwrap(),
            rsdt_address: scanner.read::<u32>().unwrap(),
            length: scanner.read::<u32>().unwrap(),
            xsdt_address: scanner.read::<u64>().unwrap(),
            extended_checksum: scanner.read::<u8>().unwrap(),
        }
    }
}

impl Display for AcpiRsdp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            r#"
>> ACPI RSDP (rev. {}) <<

Checksum: {}
OEM ID: {}
RSDT Address: {}

"#,
            self.revision, self.checksum, self.oem_id, self.rsdt_address
        )
    }
}

impl Display for AcpiXsdp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            r#"
>> ACPI XSDP (rev. {}) <<

Checksum: {}
OEM ID: {}
RSDT Address: {}

Length: {}
XSDT Address: {}
Extended Checksum: {}

"#,
            self.revision,
            self.checksum,
            self.oem_id,
            self.rsdt_address,
            self.length,
            self.xsdt_address,
            self.extended_checksum
        )
    }
}

impl Rsdp {
    pub fn scan() -> Option<Rsdp> {
        scan().map(|p| Self::build(p))
    }

    pub fn build(ptr: *const u8) -> Self {
        // the revision number is always byte 15
        let revision = unsafe { *ptr.add(15) };

        match revision {
            0x00 => Rsdp::V1(AcpiRsdp::build(ptr)),
            0x02 => Rsdp::V2(AcpiXsdp::build(ptr)),
            _ => panic!("expected ACPI RSDP revision number, found: {}", revision),
        }
    }
}

impl Display for Rsdp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::V1(v) => write!(f, "{}", v),
            Self::V2(v) => write!(f, "{}", v),
        }
    }
}

/// Scans the EDBA and BIOS memory regions for the RSDP, and provides a pointer
/// to it, if found.
///
/// This involves initially reading 0x40E for a 16-bit address to the EDBA. If non-zero,
/// the first 1KiB of the region is scanned for the 'RSD PTR ' signature (which identifies
/// the RSDP).
///
/// If that mechanism fails, the BIOS region, from `0xE0000` to `0xFFFFF` is scanned for the
/// same signature.
///
/// Once found, the checksum of the RSDP is verified to ensure the signature match was not
/// a lucky stray of bytes. If the revision number is greater than or equal to 2, the
/// XSDP signature is also verified. Upon verification, the pointer to the scanned RSDP/XSDP
/// is returned.
///
/// If all these mechanisms fail, [None](Option::None) is returned.
pub fn scan() -> Option<*const u8> {
    let mut best = None;
    let mut writer = SerialWriter;

    // Find the start of the EDBA.
    let ebda_segment = unsafe { core::ptr::read_unaligned(0x40E as *const u16) };
    // Check whether the EDBA has what we're looking for...
    if ebda_segment != 0 {
        let ebda_address = (ebda_segment as usize) << 4;
        for address in (ebda_address..ebda_address + 1024).step_by(0x10) {
            let address = address as *const u8;
            if validate_address(address) {
                let revision = unsafe { *address.add(15) };
                let _ = write!(writer, "candidate @ {:#x}, revision {}", address as usize, revision);
                if best.is_none() || revision > 0 {
                    best = Some(address);
                }
            }
        }
    }

    // If not, check the BIOS region
    for address in (RSDP_START_ADDRESS..RSDP_END_ADDRESS).step_by(0x10) {
        let address = address as *const u8;
        if validate_address(address) {
            let revision = unsafe { *address.add(15) };
            let _ = write!(writer, "candidate @ {:#x}, revision {}", address as usize, revision);
            if best.is_none() || revision > 0 {
                best = Some(address);
            }
        }
    }

    // Couldn't find it :<
    best
}

#[inline(always)]
fn validate_address(ptr: *const u8) -> bool {
    // Get the first 8 bytes of the oword; this is what we'll be verifying:
    let bytes = unsafe { core::slice::from_raw_parts(ptr, 8) };

    // Ensure the signature is valid and matches "RSD PTR"
    let signature = &bytes[..8];
    if signature != "RSD PTR ".as_bytes() {
        return false;
    }

    // Ensure the checksum "adds up" >:3
    let revision = unsafe { *ptr.add(15) };

    // Both revisions initially check the checksum over the first 20 bytes
    let bytes = unsafe { core::slice::from_raw_parts(ptr, 20) };
    if !verify_checksum(bytes) {
        return false;
    }

    if revision > 0 {
        let length = unsafe { core::ptr::read_unaligned(ptr.add(20) as *const u32) };
        let full = unsafe { core::slice::from_raw_parts(ptr, length as usize) };
        return verify_checksum(full);
    }

    // Done!
    true
}

#[inline(always)]
fn verify_checksum(bytes: &[u8]) -> bool {
    bytes.iter().fold(0u8, |sum, &byte| sum.wrapping_add(byte)) == 0
}
