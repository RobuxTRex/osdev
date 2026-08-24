/// Identifies the layout of the rest of the header.
pub enum PciHeaderKind {
    General = 0x00,
    PciToPci = 0x01,
    PciToCardBus = 0x02,
}

impl From<u8> for PciHeaderKind {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::General,
            0x01 => Self::PciToPci,
            0x02 => Self::PciToCardBus,
            _ => panic!("expected valid PCI Header Kind, found {value}"),
        }
    }
}
