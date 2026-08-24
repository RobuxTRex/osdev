/// Specifies whether an ATA controller indicates it uses the legacy
/// I/O addressing ports, or native ports that it defines.
#[derive(Clone, Copy)]
pub enum AtaDriveMode {
    /// The controller uses legacy I/O ports, meaning the fixed legacy
    /// ports defined by the ATA PIO specification should be used.
    Legacy,

    /// The drive uses native I/O ports, meaning it specifies ports
    /// that should be used to address it.
    Native(AtaNativeDriveMode),
}

/// Defines which 16-bit I/O ports to query against whilst accessing
/// this controller.
///
/// Values are separated into both the primary and secondary drive of
/// the controller.
#[derive(Clone, Copy)]
pub struct AtaNativeDriveMode {
    /// The base port used to address the primary drive present on this
    /// controller.
    pub primary_base: u16,

    /// The control port used to address the primary drive present on this
    /// controller.
    pub primary_control: u16,

    /// The base port used to address the secondary drive present on this
    /// controller.
    pub secondary_base: u16,

    /// The control port used to address the secondary drive present on this
    /// controller.
    pub secondary_control: u16,
}

const impl Default for AtaDriveMode {
    fn default() -> Self {
        Self::Legacy
    }
}

const impl Default for AtaNativeDriveMode {
    fn default() -> Self {
        Self {
            primary_base: 0,
            primary_control: 0,
            secondary_base: 0,
            secondary_control: 0,
        }
    }
}
