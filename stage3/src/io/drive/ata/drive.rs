use core::fmt::{Display, Write};

use crate::{
    io::{drive::ata::drive::AtaDriveDmaMultiwordMode::Undefined, serial::SerialWriter},
    scanner::Scanner,
};

/// Implementation of an ATA Drive DMA feature.
///
/// This provides easy detection of support/selection modes by providing
/// intuitive bitflag conversion from a [u8] primitive.
pub trait AtaDriveDmaFeatureImplementation
where
    Self: Sized + Display + TryFrom<u8>,
{
    /// The size of the bitflag used to detect support/selection for this feature.
    const SIZE: u8;

    /// The label of this feature.
    const LABEL: &str;

    /// Converts a [u8] bitflag to a value on this feature's enum; otherwise,
    /// [None] if no flags could be matched.
    fn from_flags(flags: u8) -> Option<Self> {
        for bit in (0..Self::SIZE).rev() {
            if flags & (1 << bit) != 0 {
                return Self::try_from(bit).ok();
            }
        }

        // No known flags are set.
        None
    }
}

/// Describes an ATA drive present on an ATA controller, with the
/// features it supports and its current state.
#[derive(Clone, Copy)]
pub struct AtaDrive {
    /// Whether the drive supports exclusively legacy CHS addressing, or
    /// modern LBA28+ addressing.
    ///
    /// Whether LBA48 is supported or not is ignored because the bootloader
    /// will not need to access >128GiB (at least for now).
    pub addressing_mode: AtaDriveAddressingMode,

    /// This drives' DMA state.
    ///
    /// This will be set to [None] if DMA is unsupported.
    pub dma: Option<AtaDriveDma>,

    /// This drives' DRQ state.
    ///
    /// This will be set to [None] if DRQ is unsupported.
    pub drq: Option<AtaDriveDrq>,

    /// The drive's geometry (either LBA or CHS).
    pub geometry: AtaDriveGeometry,

    /// This drives' PIO state.
    ///
    /// This will be set to [None] if the PIO data fields
    /// are invalid.
    pub pio: Option<AtaDrivePio>,
}

/// The mode of addressing an ATA drive supports.
#[derive_const(PartialEq, Eq)]
#[derive(Clone, Copy)]
pub enum AtaDriveAddressingMode {
    /// The drive supports up to legacy CHS addressing.
    Chs,

    /// The drive supports up to LBA28/48 addresing.
    Lba,
}

/// Describes DMA support for an ATA drive and the current DMA state
/// of the device.
#[derive(Clone, Copy)]
pub struct AtaDriveDma {
    /// Feature levels of Multiword DMA on this drive.
    pub multiword: AtaDriveDmaFeature<AtaDriveDmaMultiwordMode>,

    /// Feature levels of Ultra DMA on this drive.
    ///
    /// This will be [None] if the UDMA fields on the IDENTIFY
    /// command were deemed inaccurate/invalid.
    pub ultra: Option<AtaDriveDmaFeature<AtaDriveDmaUltraMode>>,
}

/// Describes the support mode level, and currently selected mode, of an
/// ATA drive.
#[derive(Clone, Copy)]
pub struct AtaDriveDmaFeature<T>
where
    T: AtaDriveDmaFeatureImplementation,
{
    /// The current mode level of this feature selected on the drive.
    pub selected: T,

    /// The current mode level of this feature supported on this drive.
    pub supported: T,
}

/// The mode of multiword DMA supported/selected by this ATA drive.
#[derive_const(PartialEq, Eq)]
#[derive(Clone, Copy)]
pub enum AtaDriveDmaMultiwordMode {
    /// Multiword DMA mode 0.
    Dma0 = 0x00,

    /// Multiword DMA mode 1.
    Dma1 = 0x01,

    /// Multiword DMA mode 2.
    Dma2 = 0x02,

    /// No Multiword DMA mode.
    Undefined = 0xFF,
}

/// Describes DMA support for an ATA drive and the current DMA state
/// of the device.
#[derive(Clone, Copy)]
pub struct AtaDriveDrq {
    /// Maximum sectors allowed per DRQ block.
    pub max_spb: u8,

    /// Current sectors allowed per DRQ block.
    pub current_spb: u8,
}

/// The mode of ultra DMA supported/selected by this ATA drive.
#[derive_const(PartialEq, Eq)]
#[derive(Clone, Copy)]
pub enum AtaDriveDmaUltraMode {
    /// Ultra DMA mode 0.
    Dma0 = 0x00,

    /// Ultra DMA mode 1.
    Dma1 = 0x01,

    /// Ultra DMA mode 2.
    Dma2 = 0x02,

    /// Ultra DMA mode 3.
    Dma3 = 0x03,

    /// Ultra DMA mode 4.
    Dma4 = 0x04,

    /// Ultra DMA mode 5.
    Dma5 = 0x05,

    /// Ultra DMA mode 6.
    Dma6 = 0x06,
}

/// The geometry of this drive.
///
/// Note that, despite the name 'geometry' alluding to legacy CHS
/// geometry, this value can provide LBA data too. If only CHS
/// is supported, the [CHS geometry](AtaDriveGeometry::Chs) value will be
/// supplied with all appropriate values. Likewise, if LBA is supported,
/// only the [LBA metadata](AtaDriveGeometry::Lba) value will be supplied.
#[derive(Clone, Copy)]
pub enum AtaDriveGeometry {
    Chs(AtaDriveGeometryChs),
    Lba(AtaDriveMetadataLba),
}

/// Physical CHS geometry for legacy drives.
///
/// This should only ever be used when absolutely no LBA is supported,
/// which is rare but possible for legacy systems post-1990.
#[derive(Clone, Copy)]
pub struct AtaDriveGeometryChs {
    /// Number of cylinders present.
    pub cylinders: u16,

    /// Number of heads present.
    pub heads: u16,

    /// Number of sectors present per track (SPT).
    pub spt: u16,
}

/// Virtual LBA metadata for modern drives.
///
/// This assumes and exclusively utilises LBA28, even when LBA48 is
/// supported by the drive.
#[derive(Clone, Copy)]
pub struct AtaDriveMetadataLba {
    /// Number of addressable logical sectors.
    pub sectors: u32,

    /// Logical sector size in bytes.
    pub sector_size: u32,
}

/// Describes PIO support for an ATA drive and PIO cycle
/// durations.
#[derive(Clone, Copy)]
pub struct AtaDrivePio {
    /// The maximum PIO level/mode supported by this device.
    pub supported: AtaDrivePioMode,

    /// The selected PIO level/mode currently on this device.
    ///
    /// Set to [None] if unknown.
    pub selected: Option<AtaDrivePioMode>,

    /// The minimum duration of time, in nanoseconds, that a PIO
    /// cycle may take **without** IORDY.
    pub min_cycle_time: u16,

    /// The minimum duration of time, in nanoseconds, that a PIO
    /// cycle may take **with** IORDY.
    pub min_cycle_time_iordy: u16,
}

/// The mode of PIO supported/selected by this ATA drive.
#[derive_const(PartialEq, Eq)]
#[derive(Clone, Copy)]
pub enum AtaDrivePioMode {
    /// PIO mode 2 or less.
    Pio2OrLess,

    /// PIO mode 3.
    Pio3,

    /// PIO mode 4.
    Pio4,
}

impl AtaDrive {
    pub fn read(data: [u8; 512]) -> Option<AtaDrive> {
        // construct a new scanner
        // note that all unwraps present are 100% safe because the data array is fixed-sized
        let mut scanner = Scanner::new(&data);

        // get the serial writer in case we need it
        let mut writer = SerialWriter;

        // General configuration [word 0]
        let general_config = scanner.read::<u16>().unwrap();
        let is_incomplete = (general_config & (1 << 2)) != 0; // bit 2 -> incomplete response? 
        let is_non_ata = (general_config & (1 << 15)) != 0; // bit 15 -> non-ATA?

        // if the response is either incomplete, or the device is ATAPI; return None
        if is_incomplete || is_non_ata {
            let _ = write!(
                writer,
                "[ATA] IDENTIFY command failure -> INCOMPLETE/NON-ATA: {is_incomplete}/{is_non_ata}\n",
            );
            return None;
        }

        // CHS geometry [words 1..6]
        // there are only recorded if LBA is unsupported
        let chs_cylinders = scanner.read::<u16>().unwrap(); // cylinders

        scanner.skip_words::<1>();

        let chs_heads = scanner.read::<u16>().unwrap(); // heads

        scanner.skip_words::<2>();

        let chs_spt = scanner.read::<u16>().unwrap(); // sectors per track (SPT)

        // Skip [words 7..46]
        scanner.skip_words::<40>();

        // Max sectors per DRQ block [word 47]
        let word_47 = scanner.read::<u16>().unwrap();
        let drq_supported = (word_47 >> 8) == 0x80;
        let drq_max_sectors_raw = (word_47 & 0xFF) as u8;
        let drq_max_sectors = if drq_max_sectors_raw == 0 {
            None
        } else {
            Some(drq_max_sectors_raw)
        };

        // Skip [word 48]
        scanner.skip_words::<1>();

        // LBA/DMA supported [word 49]
        let word_49 = scanner.read::<u16>().unwrap();
        let dma_supported = (word_49 & (1 << 8)) != 0; // bit 8 -> is DMA?
        let lba_supported = (word_49 & (1 << 9)) != 0; // bit 9 -> is LBA?

        let addressing_mode = if lba_supported {
            AtaDriveAddressingMode::Lba
        } else {
            AtaDriveAddressingMode::Chs
        };

        // Skip [word 50..52]
        scanner.skip_words::<3>();

        // PIO/DMA modes valid [word 53]
        let word_53 = scanner.read::<u16>().unwrap();
        let modes_valid = (word_53 & (1 << 1)) != 0; // bit 1 -> words 64..70 valid?
        let udma_valid = (word_53 & (1 << 2)) != 0; // bit 2 -> word 88 valid?

        // Skip [words 54..58]
        scanner.skip_words::<5>();

        // Current DRQ [word 59]
        let word_59 = scanner.read::<u16>().unwrap();
        let drq_current_sectors_raw = (word_59 & 0xFF) as u8;
        let drq_current_sectors_valid = (word_59 >> 8) != 0;
        let drq_current_sectors = if drq_current_sectors_valid {
            Some(drq_current_sectors_raw)
        } else {
            None
        };

        // LBA total addressable sectors [words 60..61]
        let lba_sectors = scanner.read::<u32>().unwrap(); // LBA28

        // Skip [word 62]
        scanner.skip_words::<1>();

        // Multiword DMA supported/selected [word 63]
        let word_63 = scanner.read::<u16>().unwrap();
        let mask = (1 << 3) - 1;
        let multi_dma_supported =
            AtaDriveDmaMultiwordMode::from_flags((word_63 & mask) as u8).unwrap();
        let multi_dma_selected =
            AtaDriveDmaMultiwordMode::from_flags(((word_63 >> 8) & mask) as u8);

        // PIO modes 3/4 supported [word 64]
        let word_64 = scanner.read::<u16>().unwrap(); // could be invalid
        let pio_mode_supported = AtaDrivePioMode::from_flags(word_64 as u8);

        // Skip [word 65..66]
        scanner.skip_words::<2>();

        // PIO cycle times [words 67..68]
        let min_pio_time = scanner.read::<u16>().unwrap(); // could be invalid
        let min_pio_time_iordy = scanner.read::<u16>().unwrap(); // could be invalid

        // Skip [words 69..87]
        scanner.skip_words::<19>();

        // Ultra DMA Supported/Selected [word 88]
        let word_88 = scanner.read::<u16>().unwrap(); // could be invalid
        // not unwrapped now because the word 88 read could be malformed (determined by udma_valid)
        let ultra_dma_supported = AtaDriveDmaUltraMode::from_flags((word_88 & 0xFF) as u8);
        let ultra_dma_selected = AtaDriveDmaUltraMode::from_flags(((word_88 >> 8) & 0xFF) as u8);

        // Logical sector size [LBA]
        let lba_sector_size = if lba_supported {
            // Skip [words 89..105]
            scanner.skip_words::<17>();

            // Logical Sector >512b [word 106]
            let word_106 = scanner.read::<u16>().unwrap();
            let sector_above_512 = (word_106 >> 12) & 0x01 != 0;

            if sector_above_512 {
                // Skip [words 107..116]
                scanner.skip_words::<10>();

                // Logical Sector Size [words 117..118]
                scanner.read::<u32>().unwrap()
            } else {
                512
            }
        } else {
            0 // discard the value 
        };

        // Construct a new AtaDrive and its components.
        let geometry = if lba_supported {
            AtaDriveGeometry::Lba(AtaDriveMetadataLba {
                sectors: lba_sectors,
                sector_size: lba_sector_size,
            })
        } else {
            AtaDriveGeometry::Chs(AtaDriveGeometryChs {
                cylinders: chs_cylinders,
                heads: chs_heads,
                spt: chs_spt,
            })
        };

        let drq = if drq_supported {
            let max_spb = drq_max_sectors.unwrap();
            let current_spb = drq_current_sectors.unwrap();

            Some(AtaDriveDrq {
                max_spb,
                current_spb,
            })
        } else {
            None
        };

        let dma = if dma_supported {
            let multiword = AtaDriveDmaFeature::<AtaDriveDmaMultiwordMode> {
                selected: multi_dma_selected.unwrap_or(Undefined),
                supported: multi_dma_supported,
            };

            let ultra = if udma_valid {
                Some(AtaDriveDmaFeature::<AtaDriveDmaUltraMode> {
                    selected: ultra_dma_selected.unwrap(),
                    supported: ultra_dma_supported.unwrap(),
                })
            } else {
                None
            };

            Some(AtaDriveDma { multiword, ultra })
        } else {
            None
        };

        let pio = if modes_valid {
            Some(AtaDrivePio {
                supported: pio_mode_supported,
                selected: None, // we dont know yet
                min_cycle_time: min_pio_time,
                min_cycle_time_iordy: min_pio_time_iordy,
            })
        } else {
            None
        };

        Some(AtaDrive {
            addressing_mode,
            dma,
            drq,
            geometry,
            pio,
        })
    }
}

impl Display for AtaDrive {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            r#"
>> ATA Drive <<
Addressing Mode: {}
"#,
            self.addressing_mode
        )?;

        match self.dma {
            Some(dma) => write!(f, "{}", dma),
            None => write!(f, "\n>>> DMA <<<\nUnsupported\n"),
        }?;

        match self.drq {
            Some(drq) => write!(f, "{}", drq),
            None => write!(f, "\n>>> DRQ <<<\nUnsupported\n"),
        }?;

        write!(f, "{}", self.geometry)?;

        match self.pio {
            Some(pio) => write!(f, "{}\n", pio),
            None => write!(f, "Unsupported\n"),
        }
    }
}

impl Display for AtaDriveAddressingMode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Chs => write!(f, "CHS Addressing"),
            Self::Lba => write!(f, "LBA28/48 Addressing"),
        }
    }
}

impl Display for AtaDriveDma {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            r#"
>>> DMA <<<
{}"#,
            self.multiword,
        )?;

        match self.ultra {
            Some(value) => write!(f, "{}", value),
            None => write!(f, ">>>> Ultra <<<<\nUnsupported"),
        }
    }
}

impl<T: AtaDriveDmaFeatureImplementation> Display for AtaDriveDmaFeature<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            r#">>>> {} <<<<
Supported: {}
Selected: {}
"#,
            T::LABEL,
            self.supported,
            self.selected
        )
    }
}

impl Display for AtaDriveDmaMultiwordMode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mode: u8 = (*self).into();
        write!(f, "Multiword DMA mode {}", mode)
    }
}

impl AtaDriveDmaFeatureImplementation for AtaDriveDmaMultiwordMode {
    const SIZE: u8 = 3;

    const LABEL: &str = "Multiword";
}

impl TryFrom<u8> for AtaDriveDmaMultiwordMode {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x00 => Ok(Self::Dma0),
            0x01 => Ok(Self::Dma1),
            0x02 => Ok(Self::Dma2),
            _ => Err(()),
        }
    }
}

const impl From<AtaDriveDmaMultiwordMode> for u8 {
    fn from(value: AtaDriveDmaMultiwordMode) -> Self {
        match value {
            AtaDriveDmaMultiwordMode::Dma0 => 0x00,
            AtaDriveDmaMultiwordMode::Dma1 => 0x01,
            AtaDriveDmaMultiwordMode::Dma2 => 0x02,
            AtaDriveDmaMultiwordMode::Undefined => 0xFF,
        }
    }
}

impl Display for AtaDriveDmaUltraMode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mode: u8 = (*self).into();
        write!(f, "Ultra DMA mode {}", mode)
    }
}

impl AtaDriveDmaFeatureImplementation for AtaDriveDmaUltraMode {
    const SIZE: u8 = 7;

    const LABEL: &str = "Ultra";
}

const impl TryFrom<u8> for AtaDriveDmaUltraMode {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x00 => Ok(Self::Dma0),
            0x01 => Ok(Self::Dma1),
            0x02 => Ok(Self::Dma2),
            0x03 => Ok(Self::Dma3),
            0x04 => Ok(Self::Dma4),
            0x05 => Ok(Self::Dma5),
            0x06 => Ok(Self::Dma6),
            _ => Err(()),
        }
    }
}

const impl From<AtaDriveDmaUltraMode> for u8 {
    fn from(value: AtaDriveDmaUltraMode) -> Self {
        match value {
            AtaDriveDmaUltraMode::Dma0 => 0x00,
            AtaDriveDmaUltraMode::Dma1 => 0x01,
            AtaDriveDmaUltraMode::Dma2 => 0x02,
            AtaDriveDmaUltraMode::Dma3 => 0x03,
            AtaDriveDmaUltraMode::Dma4 => 0x04,
            AtaDriveDmaUltraMode::Dma5 => 0x05,
            AtaDriveDmaUltraMode::Dma6 => 0x06,
        }
    }
}

impl Display for AtaDriveDrq {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            r#"
>>> DRQ <<<
Maximum Sectors per Block: {}
Current Sectors per Block: {}
"#,
            self.max_spb, self.current_spb
        )
    }
}

impl Display for AtaDriveGeometry {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Chs(chs) => write!(
                f,
                r#"
>>> CHS Geometry <<<
Cylinder Count: {}
Head Count: {}
Sectors per Track: {}
"#,
                chs.cylinders, chs.heads, chs.spt
            ),

            Self::Lba(lba) => {
                // Theoretical addressable capacity.
                let capacity_raw = lba.sector_size.saturating_mul(lba.sectors);
                // Simplify into MiB (2^20 bytes p/MiB)
                let capacity = capacity_raw.div_floor(2u32.pow(20));

                write!(
                    f,
                    r#"
>>> LBA Metadata <<<
Addressable Sector Count: {}
Logical Sector Size (bytes): {}
Addressable Capacity: {} MiB
"#,
                    lba.sectors, lba.sector_size, capacity,
                )
            }
        }
    }
}

impl Display for AtaDrivePio {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            r#"
>>> PIO <<<
Minimum Cycle Time: {}ns
Minimum Cycle Time (IORDY): {}ns
Supported: {}
Selected: "#,
            self.min_cycle_time, self.min_cycle_time_iordy, self.supported,
        )?;

        match self.selected {
            Some(selected) => write!(f, "{}\n", selected),
            None => write!(f, "Unknown\n"),
        }
    }
}

const impl AtaDrivePioMode {
    /// Converts a [u8] bitflag to an [AtaDrivePioMode] value.
    ///
    /// If not bits are set, it is assumed the device supports only
    /// [PIO mode 2 or less](Self::Pio2OrLess).
    pub fn from_flags(flags: u8) -> Self {
        let flags = flags & (0x04 - 1);
        match flags {
            0x02 => Self::Pio4,
            0x01 => Self::Pio3,
            _ => Self::Pio2OrLess,
        }
    }
}

impl Display for AtaDrivePioMode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Pio2OrLess => write!(f, "PIO Mode 2 (or lesser)"),
            Self::Pio3 => write!(f, "PIO Mode 3"),
            Self::Pio4 => write!(f, "PIO Mode 4"),
        }
    }
}
