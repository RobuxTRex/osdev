use core::fmt::Display;

use crate::{primitives::FixedString, scanner::Scanner};

#[macro_export]
macro_rules! construct_sdt_structure_no_validation {
    () => {
        fn build(ptr: *const u8) -> Self {
            // Retrieve the SDT Header bytes from the provided ptr
            let bytes = unsafe { core::slice::from_raw_parts(ptr, Self::RAW_SIZE) };

            // Construct a scanner instance with our retrieved bytes
            let mut scanner = Scanner::new_with_ref(ptr, bytes);
            Self::build_with_scanner(&mut scanner)
        }
    };
}

#[macro_export]
macro_rules! construct_std_structure {
    () => {
        crate::construct_sdt_structure_no_validation!();

        #[inline(always)]
        fn validate_address(ptr: *const u8) -> bool {
            // Get the first 4 bytes of the header; this is our signature.
            let signature = unsafe { core::slice::from_raw_parts(ptr, 4) };
            if signature != Self::SIGNATURE.as_bytes() {
                return false;
            }

            // Ensure the checksum "adds up" >:3
            let length = unsafe { core::ptr::read_unaligned(ptr.add(4) as *const u32) };
            let bytes = unsafe { core::slice::from_raw_parts(ptr, length.try_into().unwrap()) };

            if !crate::acpi::verify_checksum(bytes) {
                return false;
            }

            // Done!
            true
        }
    };
}

/// Trait presenting a data structure provided by ACPI v6.4.
pub trait SdtStructure: Sized {
    /// The raw size, in bytes, of this data structure in its raw/C form.
    const RAW_SIZE: usize;
    /// The expected signature that should be present in the header.
    const SIGNATURE: &str;

    fn build(ptr: *const u8) -> Self;

    fn build_with_scanner(scanner: &mut Scanner) -> Self;

    fn validate_address(ptr: *const u8) -> bool;
}

/// Header prepended to every SDT from ACPI.
pub struct SdtHeader {
    #[allow(unused)]
    pub signature: FixedString<4>,
    pub length: u32,
    pub revision: u8,
    pub checksum: u8,
    pub oem_id: FixedString<6>,
    pub oem_table_id: FixedString<8>,
    pub oem_revision: u32,
    pub creator_id: u32,
    pub creator_revision: u32,
}

impl SdtStructure for SdtHeader {
    // char Signature[4]; -> 4 [4]
    // uint32_t Length; -> 4 [8]
    // uint8_t Revision; -> 1 [9]
    // uint8_t Checksum; -> 1 [10]
    // char OEMID[6]; -> 6 [16]
    // char OEMTableID[8]; -> 8 [24]
    // uint32_t OEMRevision; -> 4 [28]
    // uint32_t CreatorID; -> 4 [32]
    // uint32_t CreatorRevision; -> 4 [36]
    const RAW_SIZE: usize = 36;
    const SIGNATURE: &str = "";

    construct_sdt_structure_no_validation!();

    fn build_with_scanner(scanner: &mut Scanner) -> SdtHeader {
        SdtHeader {
            signature: scanner.read_var::<FixedString<4>, 4>().unwrap(),
            length: scanner.read::<u32>().unwrap(),
            revision: scanner.read::<u8>().unwrap(),
            checksum: scanner.read::<u8>().unwrap(),
            oem_id: scanner.read_var::<FixedString<6>, 6>().unwrap(),
            oem_table_id: scanner.read_var::<FixedString<8>, 8>().unwrap(),
            oem_revision: scanner.read::<u32>().unwrap(),
            creator_id: scanner.read::<u32>().unwrap(),
            creator_revision: scanner.read::<u32>().unwrap(),
        }
    }

    fn validate_address(_ptr: *const u8) -> bool {
        true // there is no validation needed
    }
}

impl Display for SdtHeader {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            r#"
>>> SDT Header <<<

Length: {}
Revision: {}
Checksum: {}
OEM ID: {}
OEM Table ID: {}
OEM Revision: {}
Creator ID: {}
Creator Revision: {}
"#,
            self.length,
            self.revision,
            self.checksum,
            self.oem_id,
            self.oem_table_id,
            self.oem_revision,
            self.creator_id,
            self.creator_revision,
        )
    }
}

#[inline(always)]
pub fn verify_checksum(bytes: &[u8]) -> bool {
    bytes.iter().fold(0u8, |sum, &byte| sum.wrapping_add(byte)) == 0
}
