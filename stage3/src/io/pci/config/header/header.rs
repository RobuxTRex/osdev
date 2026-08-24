use crate::io::pci::{
    address::PciAddress,
    config::{
        header::{PciCommandRegister, PciHeaderKind},
        read::PciConfigRead,
    },
};

/// Configuration space of a PCI device located at a provided bus and slot.
///
/// This is defined once using a unique B:S:F pair, and then lazily read when
/// specific header registers are accessed.
pub struct GenericPciHeader(pub PciAddress);

impl GenericPciHeader {
    /// Reads the Built-In Self Test [BIST] register from bits 24->31, offset 12.
    pub fn bist(&self) -> u8 {
        self.read::<3, 1>(0x0C) as u8
    }

    /// Reads the Class Code register from bits 24->31, offset 8.
    pub fn class_code(&self) -> u8 {
        self.read::<3, 1>(0x08) as u8
    }

    /// Reads the Cache Line Size (CLS) register from bits 0->7, offset 12.
    pub fn cls(&self) -> u8 {
        self.read::<0, 1>(0x0C) as u8
    }

    /// Reads the Command register from bits 0->15, offset 4.
    pub fn command(&self) -> PciCommandRegister {
        (self.read::<0, 2>(0x04) as u16).into()
    }

    /// Reads the Device ID register from bits 16->31, offset 0.
    pub fn device_id(&self) -> u16 {
        self.read::<2, 2>(0x00) as u16
    }

    /// Reads the Header Type register from bits 16->23, offset 12.
    pub fn header_kind(&self) -> PciHeaderKind {
        let raw = self.read::<2, 1>(0x0C) as u8;
        (raw & 0x7F).into() // mask the multifunction bit
    }

    pub fn is_multifunction(&self) -> bool {
        let raw = self.read::<2, 1>(0x0C) as u8;
        raw & 0x80 != 0 // check the multifunction bit and map it to a bool
    }

    /// Reads the Latency Timer register from bits 8->15, offset 12.
    pub fn latency_timer(&self) -> u8 {
        self.read::<1, 1>(0x0C) as u8
    }

    /// Reads the Programming Interface [Byte] (PROG IF) register from bits 8->15, offset 8.
    pub fn prog_if(&self) -> u8 {
        self.read::<1, 1>(0x08) as u8
    }

    /// Reads the Revision ID register from bits 0->7, offset 8.
    pub fn revision_id(&self) -> u8 {
        self.read::<0, 1>(0x08) as u8
    }

    /// Reads the Status register from bits 16->31, offset 4.
    pub fn status(&self) -> u16 {
        self.read::<2, 2>(0x04) as u16
    }

    /// Reads the Subclass register from bits 16->23, offset 8.
    pub fn subclass(&self) -> u8 {
        self.read::<2, 1>(0x08) as u8
    }

    /// Reads the Vendor ID register from bits 0->15, offset 0.
    pub fn vendor_id(&self) -> u16 {
        self.read::<0, 2>(0x00) as u16
    }

    /// Alias for the [configuration read method](PciConfigRead::read), except the bus, slot, and function
    /// parameters are already supplied.
    #[inline(always)]
    pub fn read<const O: u8, const N: u8>(&self, offset: u8) -> u32 {
        let address = &self.0;
        PciConfigRead::read(address.bus, address.slot, address.function, offset)
            .read_bytes::<O, N>()
    }

    /// Retrieves the address of this [GenericPciHeader].
    ///
    /// Note this is functionally equivalent to `&self.0`.
    #[inline(always)]
    pub fn address(&self) -> &PciAddress {
        &self.0
    }
}

/// Configuration space of a PCI device located at a provided bus and slot,
/// extended with fields only present on PCI-to-PCI bridges.
///
/// This is defined once using a unique B:S:F pair, and then lazily read when
/// specific header registers are accessed.
pub struct PciBridgeHeader(pub GenericPciHeader);

impl PciBridgeHeader {
    /// Reads the Secondary Bus Number register from bits 8->15, offset 24.
    pub fn bus_num_sec(&self) -> u8 {
        self.read::<1, 1>(0x18) as u8
    }

    /// Alias for the [configuration read method](PciConfigRead::read) and [byte read method](PciConfigRead::read_bytes) sequentially,
    /// except the bus, slot, and function parameters are already supplied.
    #[inline(always)]
    pub fn read<const O: u8, const N: u8>(&self, offset: u8) -> u32 {
        let address = self.address();
        PciConfigRead::read(address.bus, address.slot, address.function, offset)
            .read_bytes::<O, N>()
    }

    /// Retrieves the generic header of this [PciBridgeHeader].
    ///
    /// Note this is functionally equivalent to `&self.0`.
    #[inline(always)]
    pub fn header(&self) -> &GenericPciHeader {
        &self.0
    }

    /// Retrieves the address of this [PciBridgeHeader].
    ///
    /// Note this is functionally equivalent to `&self.header().address()`.
    #[inline(always)]
    pub fn address(&self) -> &PciAddress {
        &self.header().address()
    }
}
