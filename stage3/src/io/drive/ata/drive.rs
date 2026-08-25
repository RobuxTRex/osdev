use core::fmt::Display;

use crate::io::drive::ata::{
    commands::{AtaCommand, AtaCommandDriveSelect},
    port::AtaDrivePorts,
};

/// Represents an ATA controller.
///
/// This is discovered through PCI, where an IDE controller contains both a
/// primary and secondary ATA controller. Each ATA controller can then contain
/// two drives, meaning every IDE controller can provide an interface to up to
/// four drives.
///
/// Only one drive may be active at a time on an ATA controller.
#[derive(Clone, Copy)]
pub struct AtaController {
    /// Determines which I/O ports to target against in order
    /// to interface with this [AtaController].
    pub ports: AtaDrivePorts,

    /// Whether the `Master` or `Slave` drive is currently active on this
    /// controller.
    ///
    /// This is primarily used to cache the result of a `DRIVE SELECT` command,
    /// reducing wasted CPU cycles by preventing a redundant call if the required
    /// drive is already selected.
    pub active: AtaDriveKind,
}

/// The currently selected drive kind on an [AtaController].
///
/// ATA controllers may only have one of two drives active at one time,
/// with their names being conventially [Master](AtaDriveKind::Master) and
/// [Slave](AtaDriveKind::Slave) respectively.
#[derive_const(Default, PartialEq, Eq)]
#[derive(Clone, Copy)]
pub enum AtaDriveKind {
    #[default]
    Master = 0x00,

    Slave = 0x01,
}

const impl AtaController {
    /// Default values for the [AtaController], dependent on whether it is
    /// a primary or secondary ATA controller within the IDE controller.
    pub fn default(primary: bool) -> Self {
        Self {
            ports: AtaDrivePorts::default(primary),
            active: AtaDriveKind::Master,
        }
    }
}

impl AtaController {
    /// Constructs a new [AtaController].
    ///
    /// This function guarantees the provided ATA controller is at a standardised
    /// state:
    /// - The active drive is set to the [Master](AtaDriveKind::Master).
    pub fn new(ports: AtaDrivePorts) -> Self {
        let controller = Self {
            ports,
            active: AtaDriveKind::Master,
        };

        // ensure the master drive is actually active
        let _ = AtaCommandDriveSelect::execute(&controller, AtaDriveKind::Master);

        controller
    }

    /// Executes the `DRIVE SELECT` command for this controller.
    ///
    /// This will not execute the command *if* the target drive is
    /// equivalent to the drive already selected.
    pub fn drive_select(&mut self, drive: AtaDriveKind) {
        // if the drive is equivalent to the currently selected drive, then
        // return and do nothing
        if drive == self.active {
            return;
        }

        // update the active drive
        let _ = AtaCommandDriveSelect::execute(&self, drive); // send command to the ATA controller
        self.active = drive; // update the active drive locally
    }
}

impl Display for AtaDriveKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Master => write!(f, "Master"),
            Self::Slave => write!(f, "Slave"),
        }
    }
}
