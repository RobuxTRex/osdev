use crate::io::drive::ata::drive::AtaController;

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

    fn execute(controller: &AtaController, params: Self::Params) -> Self;
}
