use crate::io::pci::config::read::PciConfigRead;

macro_rules! read_bool {
    ($method:ident, $pretty:expr, $bit:expr, $extended:expr) => {
        #[doc = concat!("Reads the '", $pretty, "' boolean value from bit `", $bit, "`.\n\nSet if ", $extended, ".")]
        pub fn $method(&self) -> bool {
            self.0.read_bits::<$bit, 1>() != 0
        }
    };
}

/// Helper for parsing and reading the values of the PCI Header Command Register
/// from a [u16] value.
pub struct PciCommandRegister(PciConfigRead);

impl PciCommandRegister {
    /// Constructs a new [PciCommandRegister] with a provided command register
    /// register value.
    pub fn new(register: u16) -> Self {
        Self(PciConfigRead(register as u32))
    }

    read_bool!(
        bus_master,
        "Bus Master",
        0x02,
        "the device is able to behave like a bus master; otherwise, the device cannot generate PCI addresses"
    );

    read_bool!(
        fast_b2b,
        "Fast Back-to-Back Enable",
        0x09,
        "it indicates a device is allowed to generate back-to-back transactions; otherwise, fast back-to-back transactions are only allowed to the same agent"
    );

    read_bool!(
        int_disable,
        "Interrupt Disable",
        0x0A,
        "the assertion of the devices INTx# signal is disabled; otherwise, assertion of the signal is enabled"
    );

    read_bool!(
        io_space,
        "I/O Space",
        0x00,
        "the device is able to respond to I/O Space accesses; otherwise, the device's response is disabled"
    );

    read_bool!(
        memory_space,
        "Memory Space",
        0x01,
        "the device is able to respond to Memory Space accesses; otherwise, the device's response is disabled"
    );

    read_bool!(
        memory_wrin,
        "Memory Write and Invalidate Enable",
        0x04,
        "the device is able to generate the Memory Write and Invalidate command; otherwise, the Memory Write command must be used"
    );

    read_bool!(
        parity_error,
        "Parity Error Response",
        0x06,
        "the device will take its regular action when a parity error is detected; otherwise, when an error is detected, the device will set bit 15 of the Status register (Detected Parity Error Status Bit), but it will not assert the PERR# (Parity Error) pin and will continue operation as usual"
    );

    read_bool!(
        serr,
        "SERR# Enable",
        0x08,
        "the SERR# driver is enabled; otherwise, the driver is disabled"
    );

    read_bool!(
        special_cycles,
        "Special Cycles",
        0x03,
        "the device is able to monitor Special Cycle operations; otherwise, the device will ignore them"
    );

    read_bool!(
        vga_snoop,
        "VGA Palette Snoop",
        0x05,
        "the device does not respond to palette register writes and will snoop the data; otherwise, the device will trate palette write accesses like all other accesses"
    );
}

impl From<u16> for PciCommandRegister {
    fn from(value: u16) -> Self {
        Self::new(value)
    }
}
