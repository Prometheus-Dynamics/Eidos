use std::{path::Path, sync::Arc};

use eidos_core::{CvOperationMetrics, EidosError, FrameLease, FrameRef, RasterRole};
use eidos_frame::FrameRoi;
#[cfg(feature = "json")]
use serde::{Deserialize, Serialize};

pub const DEBUG_IO_FEATURE_NOTE: &str = "encoded image IO should remain behind explicit features";
pub const ENCODED_IO_FEATURE_POLICY: &str =
    "future encoded image writer features must document allocation and conversion costs";
pub const NO_DEFAULT_CODEC_DEPENDENCY_POLICY: &str =
    "fixture loaders use raw/PNM data and must not enable a default image codec dependency";
pub const IO_OWNERSHIP_POLICY: &str = "eidos-io owns generic reports, raw planes, fixtures, and debug previews, not CV algorithms or detector-specific dumps";

pub type EidosResult<T> = Result<T, EidosError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebugFrameRole {
    pub role: RasterRole,
}

impl Default for DebugFrameRole {
    fn default() -> Self {
        Self {
            role: RasterRole::Frame,
        }
    }
}

#[derive(Clone, Copy)]
pub struct DumpRawPlanes<'a, P: AsRef<Path>> {
    pub frame: FrameRef<'a>,
    pub directory: P,
    pub include_padding: bool,
}

#[derive(Clone, Copy)]
pub struct WriteDebugImage<'a, P: AsRef<Path>> {
    pub frame: FrameRef<'a>,
    pub path: P,
}

#[derive(Clone, Copy)]
pub struct WriteDebugImageRoi<'a, P: AsRef<Path>> {
    pub frame: FrameRef<'a>,
    pub path: P,
    pub roi: FrameRoi,
}

#[derive(Clone, Copy)]
pub struct LoadDebugImage<P: AsRef<Path>> {
    pub path: P,
    pub timestamp: u64,
}

impl<P: AsRef<Path>> LoadDebugImage<P> {
    pub fn new(path: P) -> Self {
        Self { path, timestamp: 0 }
    }
}

#[derive(Clone, Copy)]
pub struct WriteDebugBundle<'a, P: AsRef<Path>> {
    pub frame: FrameRef<'a>,
    pub directory: P,
    pub role: RasterRole,
    pub include_padding: bool,
    pub include_preview: bool,
}

impl<'a, P: AsRef<Path>> WriteDebugBundle<'a, P> {
    pub fn new(frame: &'a FrameLease, directory: P) -> Self {
        Self {
            frame: frame.into(),
            directory,
            role: RasterRole::Frame,
            include_padding: false,
            include_preview: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct RawFrameSpec {
    pub fourcc: String,
    pub width: u32,
    pub height: u32,
    pub stride: usize,
    pub timestamp: u64,
}

#[derive(Clone, Copy)]
pub struct LoadRawFrame<'a, P: AsRef<Path>> {
    pub path: P,
    pub spec: &'a RawFrameSpec,
}

#[derive(Clone)]
pub struct WrapRawFrameBuffer<'a> {
    pub data: Arc<[u8]>,
    pub spec: &'a RawFrameSpec,
}

#[derive(Clone, Copy)]
pub struct LoadRawFrameWithSidecar<P: AsRef<Path>, Q: AsRef<Path>> {
    pub raw_path: P,
    pub sidecar_path: Q,
}

#[derive(Clone, Copy)]
pub struct WriteFixtureBundle<'a, P: AsRef<Path>> {
    pub frame: FrameRef<'a>,
    pub directory: P,
    pub include_padding: bool,
}

impl<'a, P: AsRef<Path>> WriteFixtureBundle<'a, P> {
    pub fn new(frame: &'a FrameLease, directory: P) -> Self {
        Self {
            frame: frame.into(),
            directory,
            include_padding: true,
        }
    }
}

#[derive(Clone, Copy)]
pub struct LoadFixtureBundle<P: AsRef<Path>> {
    pub directory: P,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct FrameMetadataReport {
    pub schema_version: u32,
    pub role: String,
    pub fourcc: String,
    pub width: u32,
    pub height: u32,
    pub timestamp: u64,
    pub residency: String,
    pub mutability: String,
    pub plane_count: usize,
    pub planes: Vec<PlaneMetadataReport>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct PlaneMetadataReport {
    pub index: usize,
    pub stride: usize,
    pub len: usize,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct DebugImageWriteReport {
    pub schema_version: u32,
    pub source_fourcc: String,
    pub output_format: String,
    pub output_channels: String,
    pub converted_channels: bool,
    pub dropped_alpha: bool,
    pub operations: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct DebugImageLoadReport {
    pub schema_version: u32,
    pub source_format: String,
    pub output_fourcc: String,
    pub output_channels: String,
    pub width: u32,
    pub height: u32,
    pub encoded_bytes_read: usize,
    pub decoded_bytes_written: usize,
    pub converted_channels: bool,
    pub materialized_intermediate: bool,
    pub metrics: CvOperationMetrics,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct RawFrameLoadReport {
    pub schema_version: u32,
    pub source_format: String,
    pub output_fourcc: String,
    pub width: u32,
    pub height: u32,
    pub output_stride: usize,
    pub visible_row_bytes: usize,
    pub padding_bytes_per_row: usize,
    pub input_includes_padding: bool,
    pub bytes_read: usize,
    pub output_bytes_allocated: usize,
    pub metrics: CvOperationMetrics,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct DebugBundleManifest {
    pub schema_version: u32,
    pub metadata_path: String,
    pub raw_plane_directory: String,
    pub preview_path: Option<String>,
    pub include_padding: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct FixtureBundleManifest {
    pub schema_version: u32,
    pub fourcc: String,
    pub width: u32,
    pub height: u32,
    pub timestamp: u64,
    pub raw_plane_directory: String,
    pub include_padding: bool,
    pub planes: Vec<FixturePlaneManifest>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct FixturePlaneManifest {
    pub index: usize,
    pub path: String,
    pub offset: usize,
    pub len: usize,
    pub stride: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct OperationDiagnosticReport {
    pub schema_version: u32,
    pub context: String,
    pub status: String,
    pub messages: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct OperationDiagnosticsBundle {
    pub schema_version: u32,
    pub frame: FrameMetadataReport,
    pub operation: CvOperationMetrics,
    pub diagnostic: OperationDiagnosticReport,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct RawPlaneSidecar {
    pub schema_version: u32,
    pub fourcc: String,
    pub width: u32,
    pub height: u32,
    pub include_padding: bool,
    pub planes: Vec<FixturePlaneManifest>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct RawPlaneStreamReport {
    pub schema_version: u32,
    pub plane_count: usize,
    pub bytes_written: usize,
    pub include_padding: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(Serialize, Deserialize))]
pub struct IoFormatSupport {
    pub format: &'static str,
    pub direction: &'static str,
    pub stable: bool,
    pub notes: &'static str,
}

pub const STABLE_IO_FORMATS: &[IoFormatSupport] = &[
    IoFormatSupport {
        format: "raw planes + JSON sidecar",
        direction: "read/write",
        stable: true,
        notes: "Preserves frame layout, plane metadata, stride, and optional padding.",
    },
    IoFormatSupport {
        format: "fixture bundle",
        direction: "read/write",
        stable: true,
        notes: "Deterministic test fixture format backed by raw planes and manifest JSON.",
    },
    IoFormatSupport {
        format: "PGM P5",
        direction: "read/write",
        stable: true,
        notes: "8-bit luma debug and fixture inspection only.",
    },
    IoFormatSupport {
        format: "PPM P6",
        direction: "read/write",
        stable: true,
        notes: "8-bit RGB debug and fixture inspection only.",
    },
];
