use core::fmt::Write;

use crate::io::{
    drive::ata::{
        controller::AtaController,
        master::{self, AtaMasterController},
        port::AtaDrivePorts,
    },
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
        "[PCI] Enumerated PCI device of class {} and subclass {}, located at B:S:F={}:{}:{}.\n",
        class, subclass, address.bus, address.slot, address.function
    );

    // check whether the device is an ATA storage controller
    if class != 0x01 || subclass != 0x01 {
        return; // it is NOT a mass storage device
    }

    // read the PROG IF byte to determine which BARs are supported
    let prog_if = header.prog_if();

    // read all four BARs IF they are supported
    let ports = if prog_if & 0b00001111 == 0b00001111 {
        // get BARs
        let bar0 = header.read::<0, 4>(0x10); // Primary channel base
        let bar1 = header.read::<0, 4>(0x14); // Primary channel control
        let bar2 = header.read::<0, 4>(0x18); // Secondary channel base
        let bar3 = header.read::<0, 4>(0x1C); // Secondary channel control

        // apply masks
        let primary_base = (bar0 & 0xFFFC) as u16;
        let primary_control = (bar1 & 0xFFFC) as u16;
        let secondary_base = (bar2 & 0xFFFC) as u16;
        let secondary_control = (bar3 & 0xFFFC) as u16;

        // write result to serial
        let _ = write!(
            writer,
            "[PCI] The ATA controllers's IO ports are P:S={}:{}!\n",
            primary_base, secondary_base
        );

        // construct the native controller ports with our masked BARs
        (
            AtaDrivePorts {
                base: primary_base,
                control: primary_control,
            },
            AtaDrivePorts {
                base: secondary_base,
                control: secondary_control,
            },
        )
    } else {
        // write result to serial
        let _ = writer.write_str("[PCI] The ATA controller's IO ports are the legacy PIO ports.\n");

        // set the legacy drive ports
        (AtaDrivePorts::default(true), AtaDrivePorts::default(false))
    };

    let primary = unsafe { AtaController::new(ports.0) };
    let secondary = unsafe { AtaController::new(ports.1) };

    // construct a master controller instance with the two controllers
    let master = AtaMasterController::new(primary, secondary);

    // add it to the master controller list!
    master::add_controller(master);
}
