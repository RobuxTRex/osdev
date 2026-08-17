use core::fmt::Display;

use crate::{
    acpi::{SdtHeader, SdtStructure},
    construct_std_structure,
    scanner::Scanner,
};

/// The RSDT struct, given to the OS by the RSDP.
pub struct SdtRsdt {
    /// The header of the struct
    header: SdtHeader,

    /// A pointer to an array of 32-bit physical pointers to other
    /// system descriptor tables.
    ///
    /// The number of entries in this array is defined in [tables_len](SdtRsdt::tables_len)
    tables: *const u32,
    tables_len: usize,
}

impl SdtStructure for SdtRsdt {
    const RAW_SIZE: usize = 56;
    const SIGNATURE: &str = "RSDT";

    construct_std_structure!();

    fn build_with_scanner(scanner: &mut Scanner) -> SdtRsdt {
        let ptr = scanner.get_ref().unwrap();
        if !Self::validate_address(ptr) {
            panic!("invalid ptr to SdtHeader")
        }

        let header = SdtHeader::build_with_scanner(scanner);
        SdtRsdt {
            tables: scanner.read::<u32>().unwrap() as *const u32,
            tables_len: (header.length as usize - SdtHeader::RAW_SIZE) / 4,

            header,
        }
    }
}

impl Display for SdtRsdt {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            r#"
>> RSDT Data <<
{}
>>> Tables <<<
Tables Pointer: {:#?}
Tables Length: {}
"#,
            self.header, self.tables, self.tables_len
        )
    }
}
