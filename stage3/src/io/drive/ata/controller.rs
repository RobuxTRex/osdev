use core::cell::{Cell, UnsafeCell};

use crate::io::drive::ata::mode::AtaDriveMode;

#[derive(Clone, Copy)]
pub struct AtaController {
    pub ports: AtaDriveMode,

    /// Whether this controller is `null` or not.
    ///
    /// This field is determined by how the controller instance is constructed, with it either
    /// being supplied with values from the [new function](AtaController::new), or bogus values
    /// from the [default function](AtaController::default).
    ///
    /// Functions retrieving controllers from the associated [AtaControllerTable] may utilise this
    /// value to decide whether to return [None] or a [Some] value containing the target controller.
    null: bool,
}

pub struct AtaControllerTable<const N: usize> {
    entries: UnsafeCell<[AtaController; N]>,
    cursor: Cell<usize>,
}

static CONTROLLERS: AtaControllerTable<16> = AtaControllerTable::new();

impl AtaController {
    /// Creates a new [AtaController].
    pub fn new(ports: AtaDriveMode) -> Self {
        Self { ports, null: false }
    }

    /// Set if the controller was constructed using [AtaController::default]; otherwise,
    /// it contains realistic and sane values and is accessible regularly.
    ///
    /// If set, you should not attempt to read from this controller, but instead
    /// overwrite it with a sane value created by [AtaController::new].
    pub fn is_null(&self) -> bool {
        self.null
    }
}

const impl Default for AtaController {
    fn default() -> Self {
        Self {
            null: true,
            ports: Default::default(),
        }
    }
}

impl<const N: usize> AtaControllerTable<N> {
    /// Creates a new [AtaControllerTable] of length `N`, with all entries being null.
    pub const fn new() -> Self {
        Self {
            entries: UnsafeCell::new([AtaController::default(); N]),
            cursor: Cell::new(0),
        }
    }

    /// Appends a new [AtaController] to this list and increments the cursor.
    ///
    /// # Panics
    /// This panics when the cursor overruns the bounds of the list.
    pub fn append(&self, entry: AtaController) {
        let cursor = self.cursor.get();
        assert!(
            cursor < N,
            "ATA controller table cursor has overflown the bounds of its list"
        );

        // SAFETY: no more than 1 thread is accessible, therefore the modifications in this
        // unsafe block are safe in this regard. the assertion above means the maximum cursor
        // value is 16, and the platform is always 32-bit, so this is perfectly safe regardless.
        unsafe {
            let controller = self.entries.get() as *mut AtaController;
            controller.add(cursor).write(entry);
        }

        self.cursor.set(cursor + 1);
    }

    /// Retrieves a pointer to the controller present at `index` of this list.
    ///
    /// If the read controller is null, [None] is provided; otherwise, the
    /// [AtaController] present is.
    pub fn read(&self, index: usize) -> Option<&AtaController> {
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
            controller.is_null().then_some(controller)
        }
    }

    /// The number of supplied [AtaControllers](AtaController), determined by the
    /// current value of `cursor`.
    #[inline]
    pub fn length(&self) -> usize {
        self.cursor.get()
    }
}

// This is a bootloader; it is impossible for another thread to access a global with this type
// because the kernel is in charge of enabling multi-threaded capabilities.
unsafe impl<const N: usize> Sync for AtaControllerTable<N> {}

/// Publicly-facing alias of [append](AtaControllerTable::append) for the ATA controller table.
pub fn add_controller(controller: AtaController) {
    CONTROLLERS.append(controller);
}

/// Provides a static, immutable reference to the ATA controller table.
pub fn get_controllers() -> &'static AtaControllerTable<16> {
    &CONTROLLERS
}
