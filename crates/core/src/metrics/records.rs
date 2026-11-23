use super::{CvBackendKind, CvEventKind, CvOperationId, CvParallelismKind, CvPathKind};
use crate::FourCc;
#[allow(unused_imports)]
use crate::prelude::*;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvEvent {
    pub kind: CvEventKind,
    pub a: u32,
    pub b: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvDimensions {
    pub width: u32,
    pub height: u32,
}

impl From<&crate::FrameLeaseDescriptor> for CvDimensions {
    fn from(descriptor: &crate::FrameLeaseDescriptor) -> Self {
        Self {
            width: descriptor.width,
            height: descriptor.height,
        }
    }
}

impl From<&crate::FrameEntry> for CvDimensions {
    fn from(entry: &crate::FrameEntry) -> Self {
        Self {
            width: entry.format.resolution.width.get(),
            height: entry.format.resolution.height.get(),
        }
    }
}

impl From<&crate::MediaFormat> for CvDimensions {
    fn from(format: &crate::MediaFormat) -> Self {
        Self {
            width: format.resolution.width.get(),
            height: format.resolution.height.get(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum CvOutputStorage {
    #[default]
    Unknown = 0,
    Borrowed = 1,
    Allocated = 2,
}

#[cfg(feature = "labels")]
impl CvOutputStorage {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Borrowed => "borrowed",
            Self::Allocated => "allocated",
        }
    }
}

#[cfg(feature = "serde")]
impl Serialize for CvOutputStorage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(*self as u8)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for CvOutputStorage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u8::deserialize(deserializer)? {
            0 => Ok(Self::Unknown),
            1 => Ok(Self::Borrowed),
            2 => Ok(Self::Allocated),
            value => Err(serde::de::Error::custom(format!(
                "unknown CvOutputStorage id {value}"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvPixelIoShape {
    pub input_reads_per_pixel: u8,
    pub output_writes_per_pixel: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvPathDeclaration {
    pub operation_id: CvOperationId,
    pub path_kind: CvPathKind,
    #[cfg_attr(feature = "serde", serde(with = "serde_fourcc"))]
    pub input_format: FourCc,
    #[cfg_attr(feature = "serde", serde(with = "serde_fourcc"))]
    pub output_format: FourCc,
    pub io_shape: CvPixelIoShape,
    pub materializes_intermediate: bool,
    pub expects_scratch: bool,
}

impl CvPathDeclaration {
    pub const fn new(
        operation_id: CvOperationId,
        path_kind: CvPathKind,
        input_format: FourCc,
        output_format: FourCc,
        input_reads_per_pixel: u8,
        output_writes_per_pixel: u8,
    ) -> Self {
        Self {
            operation_id,
            path_kind,
            input_format,
            output_format,
            io_shape: CvPixelIoShape {
                input_reads_per_pixel,
                output_writes_per_pixel,
            },
            materializes_intermediate: false,
            expects_scratch: false,
        }
    }

    /// Declares the same native path (output format = input format) for each
    /// of `formats`, for operations whose path set is one row per format.
    pub const fn native_for<const N: usize>(
        operation_id: CvOperationId,
        formats: [FourCc; N],
        input_reads_per_pixel: u8,
        output_writes_per_pixel: u8,
    ) -> [Self; N] {
        let mut paths = [Self::new(
            operation_id,
            CvPathKind::Native,
            FourCc::R8,
            FourCc::R8,
            input_reads_per_pixel,
            output_writes_per_pixel,
        ); N];
        let mut index = 0;
        while index < N {
            paths[index].input_format = formats[index];
            paths[index].output_format = formats[index];
            index += 1;
        }
        paths
    }

    pub const fn with_materialized_intermediate(mut self, enabled: bool) -> Self {
        self.materializes_intermediate = enabled;
        self
    }

    pub const fn with_scratch(mut self, enabled: bool) -> Self {
        self.expects_scratch = enabled;
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvOperationCounters {
    pub input_pixels_read: u64,
    pub output_pixels_written: u64,
    pub input_bytes_read: u64,
    pub previous_input_bytes_read: u64,
    pub model_bytes_read: u64,
    pub model_footprint_bytes: u64,
    pub output_bytes_written: u64,
    pub output_items: u64,
    pub hierarchy_nodes: u64,
    pub points_emitted: u64,
    pub borders_followed: u64,
    pub border_pixels_visited: u64,
    pub queue_pushes: u64,
    pub queue_pops: u64,
    pub iterations: u64,
    pub active_pixels: u64,
    pub skipped_rows: u64,
    pub changed_pixels: u64,
    pub temporary_bytes_allocated: usize,
    pub output_bytes_allocated: usize,
    pub scratch_high_water_bytes: usize,
    pub retained_buffer_high_water_bytes: usize,
    pub conversions: u32,
    pub materializations: u32,
    pub fallback_paths: u32,
    pub output_allocations: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvStageTiming {
    pub stage_id: u16,
    pub elapsed_ns: u128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvOperationMetrics {
    pub operation_id: CvOperationId,
    pub selected_path: CvPathKind,
    pub selected_backend: CvBackendKind,
    #[cfg_attr(feature = "serde", serde(default))]
    pub selected_parallelism: CvParallelismKind,
    #[cfg_attr(feature = "serde", serde(default))]
    pub worker_threads: u16,
    #[cfg_attr(feature = "serde", serde(with = "serde_optional_fourcc"))]
    pub input_format: Option<FourCc>,
    #[cfg_attr(feature = "serde", serde(with = "serde_optional_fourcc"))]
    pub output_format: Option<FourCc>,
    pub dimensions: Option<CvDimensions>,
    pub roi_dimensions: Option<CvDimensions>,
    pub elapsed_ns: Option<u128>,
    pub output_storage: CvOutputStorage,
    pub counters: CvOperationCounters,
    pub stage_timings: Vec<CvStageTiming>,
    pub events: Vec<CvEvent>,
}

impl Default for CvOperationMetrics {
    fn default() -> Self {
        Self {
            operation_id: CvOperationId::Unknown,
            selected_path: CvPathKind::Unsupported,
            selected_backend: CvBackendKind::Unknown,
            selected_parallelism: CvParallelismKind::Unknown,
            worker_threads: 0,
            input_format: None,
            output_format: None,
            dimensions: None,
            roi_dimensions: None,
            elapsed_ns: None,
            output_storage: CvOutputStorage::Unknown,
            counters: CvOperationCounters::default(),
            stage_timings: Vec::new(),
            events: Vec::new(),
        }
    }
}

#[cfg(feature = "serde")]
mod serde_fourcc {
    use crate::FourCc;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S>(value: &FourCc, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.to_u32().serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<FourCc, D::Error>
    where
        D: Deserializer<'de>,
    {
        u32::deserialize(deserializer).map(FourCc::from)
    }
}

#[cfg(feature = "serde")]
mod serde_optional_fourcc {
    use crate::FourCc;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S>(value: &Option<FourCc>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.map(FourCc::to_u32).serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<FourCc>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<u32>::deserialize(deserializer).map(|value| value.map(FourCc::from))
    }
}
