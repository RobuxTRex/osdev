use core::fmt::Display;

use crate::io::drive::ata::{
    commands::{AtaCommandIdentifyError, AtaCommandReadError},
    controller::AtaController,
};

pub type AtaCommandResult<T> = Result<T, AtaCommandError>;

/// Allows a struct to be used as a method of executing a specific
/// ATA command.
///
/// This provides a method implementation of one command.
pub const trait AtaCommand {
    /// The port **offset** in which the command resides in.
    ///
    /// # Examples
    /// For a `base` port of `1`:
    /// ```
    /// const PORT: u16 = 0x01;
    /// // alternatively: 0b0000000000000001
    /// ```
    ///
    /// For a `control` port of `5`:
    /// ```
    /// const PORT: u16 = 0x05;
    /// // alternatively: 0b0000000000000101
    /// ```
    const PORT: u16;

    /// The type that the parameter to the [execute](Self::execute) method
    /// should be.
    ///
    /// If multiple parameters are required, this type should refer to a struct
    /// with multiple fields.
    type Params;

    unsafe fn execute(
        controller: &mut AtaController,
        params: Self::Params,
    ) -> AtaCommandResult<Self>
    where
        Self: Sized;
}

#[derive(Debug, PartialEq, Eq)]
pub enum AtaCommandError {
    Identify(AtaCommandIdentifyError),

    Read(AtaCommandReadError),

    /// No drive was found.
    NoDrivePresent,

    Timeout,

    Unknown,
}

impl Display for AtaCommandError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Identify(i) => i.fmt(f),
            Self::Read(r) => r.fmt(f),
            Self::NoDrivePresent => {
                writeln!(f, "[ATA] There is no drive present at this location.")
            }
            Self::Timeout => writeln!(f, "[ATA] A bit polling loop timed out."),
            Self::Unknown => writeln!(f, "[ATA] An unknown ATA command error occurred!"),
        }
    }
}
