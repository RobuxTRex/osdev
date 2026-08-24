use core::fmt::Write;

use crate::io::{
    pci::{
        address::PciAddress,
        config::header::{GenericPciHeader, PciBridgeHeader, PciHeaderKind},
    },
    serial::SerialWriter,
};

/// Begins PCI enumeration by starting a recursive scan on Bus 0.
pub fn start_enumeration() {
    scan_bus(0)
}

#[inline]
fn scan_bus(bus: u8) {
    for slot in 0..32 {
        for function in 0..8 {
            let address = PciAddress {
                bus,
                slot,
                function,
            };

            let header = GenericPciHeader(address);

            // There is no vendor assigned 0xFFFF, so we can assume there is no device
            if header.vendor_id() == 0xFFFF {
                continue; // no device
            }

            // Check if the device is multifunctional
            if header.is_multifunction() {
                continue; // we are not interested
            }

            match header.header_kind() {
                PciHeaderKind::General => {
                    process_device(header);
                    continue;
                }
                PciHeaderKind::PciToCardBus => continue, // unknown
                _ => {}                                  // continue on
            };

            let header = PciBridgeHeader(header);
            scan_bus(header.bus_num_sec()); // RECURSION
        }
    }
}

#[inline]
fn process_device(header: GenericPciHeader) {
    // check if it is a ATA Controller / IDE interface
    let class = header.class_code();
    let subclass = header.subclass();

    let address = header.address();

    let mut writer = SerialWriter;
    let _ = write!(
        writer,
        "[PCI] Enumerated PCI device of class {} and subclass {}, located at B:S:F={}:{}:{}\n",
        class, subclass, address.bus, address.slot, address.function
    );

    if class != 0x01 || subclass != 0x01 {
        return; // it is NOT a mass storage device
    }

    // read PCI config space to get BARs
    let bar0 = header.read::<0, 4>(0x10); // Primary channel base
    let bar2 = header.read::<0, 4>(0x18); // Secondary channel base

    let primary = (bar0 & 0xFFFC) as u16;
    let secondary = (bar2 & 0xFFFC) as u16;

    let _ = write!(
        writer,
        "[PCI] The ATA storage device is located at P:S={}:{}\n",
        primary, secondary
    );
}
