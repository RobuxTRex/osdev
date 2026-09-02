use core::{
    cell::{Cell, UnsafeCell},
    fmt::Debug,
};

use crate::io::drive::ata::controller::AtaController;

/// Represents an IDE controller discovered through PCI probing.
///
/// Within this controller, dubbed a `Master` controller, there are two
/// [ATA Controllers](AtaController) present, each containing up to two
/// drives, a `Master` and `Slave` respectively.
#[derive(Clone, Copy, Debug)]
pub struct AtaMasterController {
    /// The primary ATA controller present on this master.
    pub primary: AtaController,

    /// The secondary ATA controller present on this master.
    pub secondary: AtaController,

    /// Whether this master is `null` or not.
    ///
    /// This field is determined by how the master instance is constructed, with it either
    /// being supplied with values from the [new function](AtaMasterController::new), or bogus values
    /// from the [default function](AtaMasterController::default).
    ///
    /// Functions retrieving masters from the associated [AtaMasterControllerTable] may utilise this
    /// value to decide whether to return [None] or a [Some] value containing the target controller.
    null: bool,
}

#[derive(Debug)]
pub struct AtaMasterControllerTable<const N: usize> {
    entries: UnsafeCell<[AtaMasterController; N]>,
    cursor: Cell<usize>,
}

static CONTROLLERS: AtaMasterControllerTable<16> = AtaMasterControllerTable::new();

impl AtaMasterController {
    /// Creates a new [AtaMasterController].
    pub fn new(primary: AtaController, secondary: AtaController) -> Self {
        Self {
            primary,
            secondary,
            null: false,
        }
    }

    /// Set if the controller was constructed using [AtaMasterController::default]; otherwise,
    /// it contains realistic and sane values and is accessible regularly.
    ///
    /// If set, you should not attempt to read from this controller, but instead
    /// overwrite it with a sane value created by [AtaMasterController::new].
    pub fn is_null(&self) -> bool {
        self.null
    }
}

const impl Default for AtaMasterController {
    fn default() -> Self {
        Self {
            primary: AtaController::default(true),
            secondary: AtaController::default(false),
            null: true,
        }
    }
}

impl<const N: usize> AtaMasterControllerTable<N> {
    /// Creates a new [AtaMasterControllerTable] of length `N`, with all entries being null.
    pub const fn new() -> Self {
        Self {
            entries: UnsafeCell::new([AtaMasterController::default(); N]),
            cursor: Cell::new(0),
        }
    }

    /// Appends a new [AtaMasterController] to this list and increments the cursor.
    ///
    /// # Panics
    /// This panics when the cursor overruns the bounds of the list.
    pub fn append(&self, entry: AtaMasterController) {
        let cursor = self.cursor.get();
        assert!(
            cursor < N,
            "ATA controller table cursor has overflown the bounds of its list"
        );

        // SAFETY: no more than 1 thread is accessible, therefore the modifications in this
        // unsafe block are safe in this regard. the assertion above means the maximum cursor
        // value is 16, and the platform is always 32-bit, so this is perfectly safe regardless.
        unsafe {
            let controller = self.entries.get() as *mut AtaMasterController;
            controller.add(cursor).write(entry);
        }

        self.cursor.set(cursor + 1);
    }

    /// Retrieves a pointer to the controller present at `index` of this list.
    ///
    /// If the read controller is null, [None] is provided; otherwise, the
    /// [AtaMasterController] present is.
    pub fn read(&self, index: usize) -> Option<&AtaMasterController> {
        assert!(
            index < N,
            "index {} is out of bounds for list of length {}",
            index,
            N
        );

        // SAFETY: this is sound because non-null entries cannot be overwritten,
        // and null entries returrn `None`, meaning no reference is ever made to
        // an entry that can be overwritten.
        unsafe {
            let table = self.entries.get();
            let controller = &(*table)[index];
            // Oh my god
            (!controller.is_null()).then_some(controller)
        }
    }

    /// The number of supplied [AtaMasterControllers](AtaMasterController), determined by the
    /// current value of `cursor`.
    #[inline]
    pub fn length(&self) -> usize {
        self.cursor.get()
    }
}

// This is a bootloader; it is impossible for another thread to access a global with this type
// because the kernel is in charge of enabling multi-threaded capabilities.
unsafe impl<const N: usize> Sync for AtaMasterControllerTable<N> {}

/// Publicly-facing alias of [append](AtaMasterControllerTable::append) for the ATA controller table.
pub fn add_controller(controller: AtaMasterController) {
    CONTROLLERS.append(controller);
}

/// Provides a static, immutable reference to the ATA controller table.
pub fn get_controllers() -> &'static AtaMasterControllerTable<16> {
    &CONTROLLERS
}
