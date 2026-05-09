use std::{
    fs::{self, File},
    io::Write,
    path::Path,
    str::FromStr,
};

use eidos_core::{
    BufferPool, ColorSpace, CvDimensions, CvEventKind, CvOperationId, CvOperationMetrics,
    CvOutputStorage, CvPathKind, EidosError, FourCc, FrameLease, FrameMeta, FrameMutability,
    MediaFormat, OperationContext, PlaneLayout, RasterRole, Resolution, plane_layout_with_stride,
};
use eidos_frame::{FrameFormatClass, FrameRoi, LumaPolicy, roi_view, visible_row_bytes};
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;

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
    pub frame: &'a FrameLease,
    pub directory: P,
    pub include_padding: bool,
}

#[derive(Clone, Copy)]
pub struct WriteDebugImage<'a, P: AsRef<Path>> {
    pub frame: &'a FrameLease,
    pub path: P,
}

#[derive(Clone, Copy)]
pub struct WriteDebugImageRoi<'a, P: AsRef<Path>> {
    pub frame: &'a FrameLease,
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
    pub frame: &'a FrameLease,
    pub directory: P,
    pub role: RasterRole,
    pub include_padding: bool,
    pub include_preview: bool,
}

impl<'a, P: AsRef<Path>> WriteDebugBundle<'a, P> {
    pub fn new(frame: &'a FrameLease, directory: P) -> Self {
        Self {
            frame,
            directory,
            role: RasterRole::Frame,
            include_padding: false,
            include_preview: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Clone, Copy)]
pub struct LoadRawFrameWithSidecar<P: AsRef<Path>, Q: AsRef<Path>> {
    pub raw_path: P,
    pub sidecar_path: Q,
}

#[derive(Clone, Copy)]
pub struct WriteFixtureBundle<'a, P: AsRef<Path>> {
    pub frame: &'a FrameLease,
    pub directory: P,
    pub include_padding: bool,
}

impl<'a, P: AsRef<Path>> WriteFixtureBundle<'a, P> {
    pub fn new(frame: &'a FrameLease, directory: P) -> Self {
        Self {
            frame,
            directory,
            include_padding: true,
        }
    }
}

#[derive(Clone, Copy)]
pub struct LoadFixtureBundle<P: AsRef<Path>> {
    pub directory: P,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaneMetadataReport {
    pub index: usize,
    pub stride: usize,
    pub len: usize,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebugImageWriteReport {
    pub schema_version: u32,
    pub source_fourcc: String,
    pub output_format: String,
    pub output_channels: String,
    pub converted_channels: bool,
    pub dropped_alpha: bool,
    pub operations: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebugBundleManifest {
    pub schema_version: u32,
    pub metadata_path: String,
    pub raw_plane_directory: String,
    pub preview_path: Option<String>,
    pub include_padding: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixturePlaneManifest {
    pub index: usize,
    pub path: String,
    pub offset: usize,
    pub len: usize,
    pub stride: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationDiagnosticReport {
    pub schema_version: u32,
    pub context: String,
    pub status: String,
    pub messages: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationDiagnosticsBundle {
    pub schema_version: u32,
    pub frame: FrameMetadataReport,
    pub operation: CvOperationMetrics,
    pub diagnostic: OperationDiagnosticReport,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawPlaneSidecar {
    pub schema_version: u32,
    pub fourcc: String,
    pub width: u32,
    pub height: u32,
    pub include_padding: bool,
    pub planes: Vec<FixturePlaneManifest>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawPlaneStreamReport {
    pub schema_version: u32,
    pub plane_count: usize,
    pub bytes_written: usize,
    pub include_padding: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

pub fn describe_for_debug(frame: &FrameLease) -> EidosResult<String> {
    describe_for_debug_with_role(frame, RasterRole::Frame)
}

pub fn describe_for_debug_with_role(frame: &FrameLease, role: RasterRole) -> EidosResult<String> {
    frame.validate_plane_layouts()?;
    let descriptor = frame.descriptor();
    let mut out = String::new();
    out.push_str("Eidos frame debug report\n");
    out.push_str(&format!("role: {:?}\n", role));
    out.push_str(&format!("fourcc: {}\n", descriptor.fourcc));
    out.push_str(&format!(
        "resolution: {}x{}\n",
        descriptor.width, descriptor.height
    ));
    out.push_str(&format!("timestamp: {}\n", frame.meta().timestamp));
    out.push_str(&format!("residency: {:?}\n", frame.residency()));
    out.push_str(&format!("mutability: {:?}\n", frame.mutability()));
    out.push_str(&format!("planes: {}\n", descriptor.planes.len()));
    for (index, plane) in descriptor.planes.iter().enumerate() {
        let shape = frame.plane_shape(index)?;
        out.push_str(&format!(
            "plane[{index}]: stride={} len={} width={} height={}\n",
            plane.stride, plane.len, shape.width, shape.height
        ));
    }
    Ok(out)
}

pub fn frame_metadata_report(frame: &FrameLease) -> EidosResult<FrameMetadataReport> {
    frame_metadata_report_with_role(frame, RasterRole::Frame)
}

pub fn frame_metadata_report_with_role(
    frame: &FrameLease,
    role: RasterRole,
) -> EidosResult<FrameMetadataReport> {
    frame.validate_plane_layouts()?;
    let descriptor = frame.descriptor();
    let mut planes = Vec::with_capacity(descriptor.planes.len());
    for (index, plane) in descriptor.planes.iter().enumerate() {
        let shape = frame.plane_shape(index)?;
        planes.push(PlaneMetadataReport {
            index,
            stride: plane.stride,
            len: plane.len,
            width: shape.width,
            height: shape.height,
        });
    }
    Ok(FrameMetadataReport {
        schema_version: 1,
        role: format!("{role:?}"),
        fourcc: descriptor.fourcc.to_string().trim_end().to_owned(),
        width: descriptor.width,
        height: descriptor.height,
        timestamp: frame.meta().timestamp,
        residency: frame.residency().to_string(),
        mutability: format!("{:?}", frame.mutability()),
        plane_count: descriptor.planes.len(),
        planes,
    })
}

pub fn write_metadata_report(path: impl AsRef<Path>, report: &str) -> EidosResult<()> {
    fs::write(path, report)?;
    Ok(())
}

pub fn write_text_metadata_report(path: impl AsRef<Path>, frame: &FrameLease) -> EidosResult<()> {
    write_metadata_report(path, &describe_for_debug(frame)?)
}

pub fn frame_metadata_report_markdown(report: &FrameMetadataReport) -> String {
    let mut out = String::new();
    out.push_str("# Eidos Frame Metadata\n\n");
    out.push_str("| Field | Value |\n");
    out.push_str("| --- | --- |\n");
    out.push_str(&format!("| Role | {} |\n", report.role));
    out.push_str(&format!("| FourCC | {} |\n", report.fourcc));
    out.push_str(&format!(
        "| Resolution | {}x{} |\n",
        report.width, report.height
    ));
    out.push_str(&format!("| Timestamp | {} |\n", report.timestamp));
    out.push_str(&format!("| Residency | {} |\n", report.residency));
    out.push_str(&format!("| Mutability | {} |\n", report.mutability));
    out.push_str(&format!("| Plane count | {} |\n", report.plane_count));
    out.push_str("\n| Plane | Width | Height | Stride | Bytes |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: |\n");
    for plane in &report.planes {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            plane.index, plane.width, plane.height, plane.stride, plane.len
        ));
    }
    out
}

pub fn write_markdown_metadata_report(
    path: impl AsRef<Path>,
    report: &FrameMetadataReport,
) -> EidosResult<()> {
    fs::write(path, frame_metadata_report_markdown(report))?;
    Ok(())
}

pub fn write_json_metadata_report(
    path: impl AsRef<Path>,
    report: &FrameMetadataReport,
) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, report).map_err(std::io::Error::other)?;
    Ok(())
}

pub fn write_frame_metadata_json(
    path: impl AsRef<Path>,
    frame: &FrameLease,
    role: RasterRole,
) -> EidosResult<()> {
    let report = frame_metadata_report_with_role(frame, role)?;
    write_json_metadata_report(path, &report)
}

pub fn operation_diagnostic_report(
    context: OperationContext,
    status: impl Into<String>,
    messages: impl IntoIterator<Item = impl Into<String>>,
) -> OperationDiagnosticReport {
    OperationDiagnosticReport {
        schema_version: 1,
        context: context.label(),
        status: status.into(),
        messages: messages.into_iter().map(Into::into).collect(),
    }
}

pub fn write_operation_diagnostic_json(
    path: impl AsRef<Path>,
    report: &OperationDiagnosticReport,
) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, report).map_err(std::io::Error::other)?;
    Ok(())
}

pub fn operation_diagnostic_report_markdown(report: &OperationDiagnosticReport) -> String {
    let mut out = String::new();
    out.push_str("# Eidos Operation Diagnostic\n\n");
    out.push_str(&format!("- context: `{}`\n", report.context));
    out.push_str(&format!("- status: `{}`\n", report.status));
    if !report.messages.is_empty() {
        out.push_str("\n## Messages\n\n");
        for message in &report.messages {
            out.push_str(&format!("- {message}\n"));
        }
    }
    out
}

pub fn operation_metrics_markdown(metrics: &CvOperationMetrics) -> String {
    let mut out = String::new();
    out.push_str("# Eidos Operation Metrics\n\n");
    out.push_str("| Field | Value |\n");
    out.push_str("| --- | --- |\n");
    out.push_str(&format!(
        "| Operation | {} ({}) |\n",
        operation_id_label(metrics.operation_id),
        metrics.operation_id as u16
    ));
    out.push_str(&format!(
        "| Selected path | {} ({}) |\n",
        path_kind_label(metrics.selected_path),
        metrics.selected_path as u8
    ));
    out.push_str(&format!(
        "| Input format | {} |\n",
        optional_fourcc_label(metrics.input_format)
    ));
    out.push_str(&format!(
        "| Output format | {} |\n",
        optional_fourcc_label(metrics.output_format)
    ));
    out.push_str(&format!(
        "| Dimensions | {} |\n",
        optional_dimensions_label(metrics.dimensions)
    ));
    out.push_str(&format!(
        "| ROI | {} |\n",
        optional_dimensions_label(metrics.roi_dimensions)
    ));
    out.push_str(&format!(
        "| Elapsed ns | {} |\n",
        metrics
            .elapsed_ns
            .map(|elapsed| elapsed.to_string())
            .unwrap_or_else(|| "n/a".to_owned())
    ));
    out.push_str(&format!(
        "| Output storage | {} ({}) |\n",
        output_storage_label(metrics.output_storage),
        metrics.output_storage as u8
    ));
    out.push_str("\n## Counters\n\n");
    out.push_str("| Counter | Value |\n");
    out.push_str("| --- | ---: |\n");
    out.push_str(&format!(
        "| Input pixels read | {} |\n",
        metrics.counters.input_pixels_read
    ));
    out.push_str(&format!(
        "| Output pixels written | {} |\n",
        metrics.counters.output_pixels_written
    ));
    out.push_str(&format!(
        "| Temporary bytes allocated | {} |\n",
        metrics.counters.temporary_bytes_allocated
    ));
    out.push_str(&format!(
        "| Output bytes allocated | {} |\n",
        metrics.counters.output_bytes_allocated
    ));
    out.push_str(&format!(
        "| Scratch high-water bytes | {} |\n",
        metrics.counters.scratch_high_water_bytes
    ));
    out.push_str(&format!(
        "| Conversions | {} |\n",
        metrics.counters.conversions
    ));
    out.push_str(&format!(
        "| Materializations | {} |\n",
        metrics.counters.materializations
    ));
    out.push_str(&format!(
        "| Fallback paths | {} |\n",
        metrics.counters.fallback_paths
    ));
    out.push_str(&format!(
        "| Output allocations | {} |\n",
        metrics.counters.output_allocations
    ));
    if !metrics.events.is_empty() {
        out.push_str("\n## Events\n\n");
        out.push_str("| Event | Id | A | B |\n");
        out.push_str("| --- | ---: | ---: | ---: |\n");
        for event in &metrics.events {
            out.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                event_kind_label(event.kind),
                event.kind as u16,
                event.a,
                event.b
            ));
        }
    }
    if !metrics.stage_timings.is_empty() {
        out.push_str("\n## Stage Timings\n\n");
        out.push_str("| Stage id | Elapsed ns |\n");
        out.push_str("| ---: | ---: |\n");
        for timing in &metrics.stage_timings {
            out.push_str(&format!(
                "| {} | {} |\n",
                timing.stage_id, timing.elapsed_ns
            ));
        }
    }
    out
}

pub fn operation_diagnostics_bundle(
    frame: &FrameLease,
    role: RasterRole,
    operation: CvOperationMetrics,
    diagnostic: OperationDiagnosticReport,
) -> EidosResult<OperationDiagnosticsBundle> {
    Ok(OperationDiagnosticsBundle {
        schema_version: 1,
        frame: frame_metadata_report_with_role(frame, role)?,
        operation,
        diagnostic,
    })
}

pub fn write_operation_metrics_json(
    path: impl AsRef<Path>,
    metrics: &CvOperationMetrics,
) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, metrics).map_err(std::io::Error::other)?;
    Ok(())
}

pub fn write_operation_metrics_markdown(
    path: impl AsRef<Path>,
    metrics: &CvOperationMetrics,
) -> EidosResult<()> {
    fs::write(path, operation_metrics_markdown(metrics))?;
    Ok(())
}

pub fn write_operation_diagnostics_bundle_json(
    path: impl AsRef<Path>,
    bundle: &OperationDiagnosticsBundle,
) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, bundle).map_err(std::io::Error::other)?;
    Ok(())
}

pub fn operation_diagnostics_bundle_markdown(bundle: &OperationDiagnosticsBundle) -> String {
    let mut out = String::new();
    out.push_str("# Eidos Operation Diagnostics Bundle\n\n");
    out.push_str("## Frame\n\n");
    out.push_str(&frame_metadata_report_markdown(&bundle.frame));
    out.push_str("\n## Operation\n\n");
    out.push_str(&operation_metrics_markdown(&bundle.operation));
    out.push_str("\n## Diagnostic\n\n");
    out.push_str(&operation_diagnostic_report_markdown(&bundle.diagnostic));
    out
}

pub fn write_operation_diagnostic_markdown(
    path: impl AsRef<Path>,
    report: &OperationDiagnosticReport,
) -> EidosResult<()> {
    fs::write(path, operation_diagnostic_report_markdown(report))?;
    Ok(())
}

fn optional_fourcc_label(fourcc: Option<FourCc>) -> String {
    fourcc
        .map(|fourcc| fourcc.to_string().trim_end().to_owned())
        .unwrap_or_else(|| "n/a".to_owned())
}

fn optional_dimensions_label(dimensions: Option<CvDimensions>) -> String {
    dimensions
        .map(|dimensions| format!("{}x{}", dimensions.width, dimensions.height))
        .unwrap_or_else(|| "full-frame".to_owned())
}

#[cfg(feature = "labels")]
fn operation_id_label(id: CvOperationId) -> &'static str {
    id.label()
}

#[cfg(not(feature = "labels"))]
fn operation_id_label(id: CvOperationId) -> String {
    format!("{id:?}")
}

#[cfg(feature = "labels")]
fn path_kind_label(kind: CvPathKind) -> &'static str {
    kind.label()
}

#[cfg(not(feature = "labels"))]
fn path_kind_label(kind: CvPathKind) -> String {
    format!("{kind:?}")
}

#[cfg(feature = "labels")]
fn event_kind_label(kind: CvEventKind) -> &'static str {
    kind.label()
}

#[cfg(not(feature = "labels"))]
fn event_kind_label(kind: CvEventKind) -> String {
    format!("{kind:?}")
}

#[cfg(feature = "labels")]
fn output_storage_label(storage: CvOutputStorage) -> &'static str {
    storage.label()
}

#[cfg(not(feature = "labels"))]
fn output_storage_label(storage: CvOutputStorage) -> String {
    format!("{storage:?}")
}

pub fn write_debug_bundle<P: AsRef<Path>>(
    args: WriteDebugBundle<'_, P>,
) -> EidosResult<DebugBundleManifest> {
    args.frame.validate_plane_layouts()?;
    let directory = args.directory.as_ref();
    fs::create_dir_all(directory)?;

    let metadata_path = directory.join("metadata.json");
    write_frame_metadata_json(&metadata_path, args.frame, args.role)?;

    let raw_plane_directory = directory.join("planes");
    dump_raw_planes(DumpRawPlanes {
        frame: args.frame,
        directory: &raw_plane_directory,
        include_padding: args.include_padding,
    })?;

    let preview_path = if args.include_preview {
        write_debug_preview(args.frame, directory)?
    } else {
        None
    };

    Ok(DebugBundleManifest {
        schema_version: 1,
        metadata_path: "metadata.json".to_owned(),
        raw_plane_directory: "planes".to_owned(),
        preview_path,
        include_padding: args.include_padding,
    })
}

pub fn load_raw_frame<P: AsRef<Path>>(args: LoadRawFrame<'_, P>) -> EidosResult<FrameLease> {
    let fourcc = parse_fourcc(&args.spec.fourcc)?;
    let resolution = Resolution::new(args.spec.width, args.spec.height).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "raw fixture width and height must be non-zero",
        },
    )?;
    let format_class = FrameFormatClass::from_fourcc(fourcc);
    let visible_stride = visible_row_bytes(args.spec.width, format_class)
        .ok_or(EidosError::UnsupportedFormat { fourcc })?;
    if args.spec.stride < visible_stride {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "raw fixture stride is smaller than visible row bytes",
        });
    }
    let expected_padded_len = args.spec.stride.saturating_mul(args.spec.height as usize);
    let expected_visible_len = visible_stride.saturating_mul(args.spec.height as usize);
    let bytes = fs::read(args.path)?;
    if bytes.len() != expected_padded_len && bytes.len() != expected_visible_len {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "raw fixture byte length does not match spec",
        });
    }

    let format = MediaFormat::new(fourcc, resolution, ColorSpace::Unknown);
    let layout = plane_layout_with_stride(resolution.width, resolution.height, args.spec.stride);
    let pool = BufferPool::with_limits(1, layout.len.max(1), 1);
    let meta =
        FrameMeta::new(format, args.spec.timestamp).with_mutability(FrameMutability::Mutable);
    let mut frame = FrameLease::single_plane(meta, pool.lease(), layout.len, args.spec.stride);
    {
        let mut planes = frame.planes_mut();
        let Some(mut plane) = planes.pop() else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "raw fixture frame has no writable plane",
            });
        };
        if bytes.len() == expected_padded_len {
            plane.data().copy_from_slice(&bytes);
        } else {
            for y in 0..args.spec.height as usize {
                let src_start = y * visible_stride;
                let dst_start = y * args.spec.stride;
                plane.data()[dst_start..dst_start + visible_stride]
                    .copy_from_slice(&bytes[src_start..src_start + visible_stride]);
            }
        }
    }
    frame.validate_plane_layouts()?;
    Ok(frame)
}

pub fn read_raw_frame_spec(path: impl AsRef<Path>) -> EidosResult<RawFrameSpec> {
    let file = File::open(path)?;
    serde_json::from_reader(file)
        .map_err(std::io::Error::other)
        .map_err(Into::into)
}

pub fn write_raw_frame_spec(path: impl AsRef<Path>, spec: &RawFrameSpec) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, spec).map_err(std::io::Error::other)?;
    Ok(())
}

pub fn load_raw_frame_with_sidecar<P: AsRef<Path>, Q: AsRef<Path>>(
    args: LoadRawFrameWithSidecar<P, Q>,
) -> EidosResult<FrameLease> {
    let spec = read_raw_frame_spec(args.sidecar_path)?;
    load_raw_frame(LoadRawFrame {
        path: args.raw_path,
        spec: &spec,
    })
}

pub fn write_fixture_bundle<P: AsRef<Path>>(
    args: WriteFixtureBundle<'_, P>,
) -> EidosResult<FixtureBundleManifest> {
    args.frame.validate_plane_layouts()?;
    let directory = args.directory.as_ref();
    fs::create_dir_all(directory)?;
    let raw_plane_directory = directory.join("planes");
    dump_raw_planes(DumpRawPlanes {
        frame: args.frame,
        directory: &raw_plane_directory,
        include_padding: args.include_padding,
    })?;

    let descriptor = args.frame.descriptor();
    let planes = descriptor
        .planes
        .iter()
        .enumerate()
        .map(|(index, plane)| FixturePlaneManifest {
            index,
            path: format!("planes/plane-{index}.raw"),
            offset: plane.offset,
            len: plane.len,
            stride: plane.stride,
        })
        .collect();
    let manifest = FixtureBundleManifest {
        schema_version: 1,
        fourcc: descriptor.fourcc.to_string().trim_end().to_owned(),
        width: descriptor.width,
        height: descriptor.height,
        timestamp: descriptor.timestamp,
        raw_plane_directory: "planes".to_owned(),
        include_padding: args.include_padding,
        planes,
    };
    write_fixture_bundle_manifest(directory.join("manifest.json"), &manifest)?;
    Ok(manifest)
}

pub fn read_fixture_bundle_manifest(path: impl AsRef<Path>) -> EidosResult<FixtureBundleManifest> {
    let file = File::open(path)?;
    serde_json::from_reader(file)
        .map_err(std::io::Error::other)
        .map_err(Into::into)
}

pub fn write_fixture_bundle_manifest(
    path: impl AsRef<Path>,
    manifest: &FixtureBundleManifest,
) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, manifest).map_err(std::io::Error::other)?;
    Ok(())
}

pub fn load_fixture_bundle<P: AsRef<Path>>(args: LoadFixtureBundle<P>) -> EidosResult<FrameLease> {
    let directory = args.directory.as_ref();
    let manifest = read_fixture_bundle_manifest(directory.join("manifest.json"))?;
    load_fixture_bundle_from_manifest(directory, &manifest)
}

pub fn dump_raw_planes<P: AsRef<Path>>(args: DumpRawPlanes<'_, P>) -> EidosResult<()> {
    args.frame.validate_plane_layouts()?;
    fs::create_dir_all(args.directory.as_ref())?;
    let planes = args.frame.planes();
    for (index, plane) in planes.into_iter().enumerate() {
        let path = args.directory.as_ref().join(format!("plane-{index}.raw"));
        let mut file = File::create(path)?;
        if args.include_padding {
            file.write_all(plane.data())?;
            continue;
        }
        let shape = args.frame.plane_shape(index)?;
        for row in args.frame.visible_rows(index)?.iter().take(shape.height) {
            file.write_all(row.data())?;
        }
    }
    Ok(())
}

pub fn stream_raw_planes<W: Write>(
    frame: &FrameLease,
    writer: &mut W,
    include_padding: bool,
) -> EidosResult<RawPlaneStreamReport> {
    frame.validate_plane_layouts()?;
    let mut bytes_written = 0usize;
    let planes = frame.planes();
    let plane_count = planes.len();
    for (index, plane) in planes.into_iter().enumerate() {
        if include_padding {
            writer.write_all(plane.data())?;
            bytes_written = bytes_written.saturating_add(plane.data().len());
            continue;
        }
        let shape = frame.plane_shape(index)?;
        for row in frame.visible_rows(index)?.iter().take(shape.height) {
            writer.write_all(row.data())?;
            bytes_written = bytes_written.saturating_add(row.data().len());
        }
    }
    Ok(RawPlaneStreamReport {
        schema_version: 1,
        plane_count,
        bytes_written,
        include_padding,
    })
}

pub fn raw_plane_sidecar(
    frame: &FrameLease,
    include_padding: bool,
) -> EidosResult<RawPlaneSidecar> {
    frame.validate_plane_layouts()?;
    let descriptor = frame.descriptor();
    let planes = descriptor
        .planes
        .iter()
        .enumerate()
        .map(|(index, plane)| FixturePlaneManifest {
            index,
            path: format!("plane-{index}.raw"),
            offset: plane.offset,
            len: plane.len,
            stride: plane.stride,
        })
        .collect();
    Ok(RawPlaneSidecar {
        schema_version: 1,
        fourcc: trim_fourcc(descriptor.fourcc),
        width: descriptor.width,
        height: descriptor.height,
        include_padding,
        planes,
    })
}

pub fn write_raw_plane_sidecar(
    path: impl AsRef<Path>,
    sidecar: &RawPlaneSidecar,
) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, sidecar).map_err(std::io::Error::other)?;
    Ok(())
}

fn load_fixture_bundle_from_manifest(
    directory: &Path,
    manifest: &FixtureBundleManifest,
) -> EidosResult<FrameLease> {
    if manifest.schema_version != 1 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "fixture bundle schema version is unsupported",
        });
    }
    if manifest.planes.is_empty() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "fixture bundle must contain at least one plane",
        });
    }
    for (expected, plane) in manifest.planes.iter().enumerate() {
        if plane.index != expected {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fixture bundle plane indices must be contiguous",
            });
        }
    }

    let fourcc = parse_fourcc(&manifest.fourcc)?;
    let resolution = Resolution::new(manifest.width, manifest.height).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "fixture bundle width and height must be non-zero",
        },
    )?;
    let format = MediaFormat::new(fourcc, resolution, ColorSpace::Unknown);
    let meta = FrameMeta::new(format, manifest.timestamp).with_mutability(FrameMutability::Mutable);
    let layouts: SmallVec<[PlaneLayout; 3]> = manifest
        .planes
        .iter()
        .map(|plane| PlaneLayout {
            offset: plane.offset,
            len: plane.len,
            stride: plane.stride,
        })
        .collect();
    let max_len = layouts
        .iter()
        .map(|layout| layout.offset.saturating_add(layout.len))
        .max()
        .unwrap_or(1)
        .max(1);
    let pool = BufferPool::with_limits(layouts.len().max(1), max_len, layouts.len());
    let buffers = layouts
        .iter()
        .map(|layout| {
            let mut lease = pool.lease();
            lease.resize(layout.offset.saturating_add(layout.len));
            lease
        })
        .collect();
    let mut frame = FrameLease::multi_plane(meta, buffers, layouts);
    let shapes = (0..manifest.planes.len())
        .map(|index| frame.plane_shape(index))
        .collect::<Result<Vec<_>, _>>()?;
    {
        let mut planes = frame.planes_mut();
        for (manifest_plane, shape) in manifest.planes.iter().zip(shapes.iter()) {
            let bytes = fs::read(directory.join(&manifest_plane.path))?;
            let Some(plane) = planes.get_mut(manifest_plane.index) else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "fixture bundle references a missing plane",
                });
            };
            if bytes.len() == manifest_plane.len {
                plane.data().copy_from_slice(&bytes);
                continue;
            }

            let visible_len = shape.row_bytes.saturating_mul(shape.height);
            if bytes.len() != visible_len {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "fixture bundle plane byte length does not match manifest",
                });
            }
            for y in 0..shape.height {
                let src_start = y * shape.row_bytes;
                let dst_start = y * shape.stride;
                plane.data()[dst_start..dst_start + shape.row_bytes]
                    .copy_from_slice(&bytes[src_start..src_start + shape.row_bytes]);
            }
        }
    }
    frame.validate_plane_layouts()?;
    Ok(frame)
}

fn parse_fourcc(value: &str) -> EidosResult<FourCc> {
    let normalized = match value {
        "R8" => "R8  ",
        other => other,
    };
    FourCc::from_str(normalized).map_err(|_| EidosError::InvalidFrameDescriptor {
        reason: "raw fixture fourcc must be a known FourCC string",
    })
}

fn write_debug_preview(frame: &FrameLease, directory: &Path) -> EidosResult<Option<String>> {
    match frame.descriptor().fourcc {
        FourCc::R8 | FourCc::GREY => {
            let filename = "preview.pgm";
            write_pgm(WriteDebugImage {
                frame,
                path: directory.join(filename),
            })?;
            Ok(Some(filename.to_owned()))
        }
        FourCc::RG24 | FourCc::RGB3 | FourCc::BGR3 | FourCc::BG24 | FourCc::RGBA | FourCc::BGRA => {
            let filename = "preview.ppm";
            write_ppm(WriteDebugImage {
                frame,
                path: directory.join(filename),
            })?;
            Ok(Some(filename.to_owned()))
        }
        _ => Ok(None),
    }
}

pub fn write_pgm<P: AsRef<Path>>(args: WriteDebugImage<'_, P>) -> EidosResult<()> {
    write_pgm_with_report(args).map(|_| ())
}

pub fn write_pgm_with_report<P: AsRef<Path>>(
    args: WriteDebugImage<'_, P>,
) -> EidosResult<DebugImageWriteReport> {
    let fourcc = args.frame.descriptor().fourcc;
    if !matches!(fourcc, eidos_core::FourCc::R8 | eidos_core::FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat { fourcc });
    }
    args.frame.validate_plane_layouts()?;
    let descriptor = args.frame.descriptor();
    let mut file = File::create(args.path)?;
    write!(
        file,
        "P5\n{} {}\n255\n",
        descriptor.width, descriptor.height
    )?;
    let shape = args.frame.plane_shape(0)?;
    for row in args.frame.visible_rows(0)?.iter().take(shape.height) {
        file.write_all(row.data())?;
    }
    Ok(DebugImageWriteReport {
        schema_version: 1,
        source_fourcc: trim_fourcc(fourcc),
        output_format: "PGM".to_owned(),
        output_channels: "Y".to_owned(),
        converted_channels: false,
        dropped_alpha: false,
        operations: Vec::new(),
    })
}

pub fn write_pgm_roi<P: AsRef<Path>>(args: WriteDebugImageRoi<'_, P>) -> EidosResult<()> {
    write_pgm_roi_with_report(args).map(|_| ())
}

pub fn write_pgm_roi_with_report<P: AsRef<Path>>(
    args: WriteDebugImageRoi<'_, P>,
) -> EidosResult<DebugImageWriteReport> {
    let fourcc = args.frame.descriptor().fourcc;
    if !matches!(fourcc, eidos_core::FourCc::R8 | eidos_core::FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat { fourcc });
    }
    args.frame.validate_plane_layouts()?;
    let roi = roi_view(args.frame, args.roi)?;
    let rows = roi.luma_rows(LumaPolicy::PreferNative)?;
    let mut file = File::create(args.path)?;
    write!(file, "P5\n{} {}\n255\n", args.roi.width, args.roi.height)?;
    for y in 0..rows.len() {
        let row = rows.row(y)?;
        for x in 0..row.width() {
            file.write_all(&[row.value(x)?])?;
        }
    }
    Ok(DebugImageWriteReport {
        schema_version: 1,
        source_fourcc: trim_fourcc(fourcc),
        output_format: "PGM".to_owned(),
        output_channels: "Y".to_owned(),
        converted_channels: false,
        dropped_alpha: false,
        operations: vec!["crop ROI".to_owned()],
    })
}

pub fn write_ppm<P: AsRef<Path>>(args: WriteDebugImage<'_, P>) -> EidosResult<()> {
    write_ppm_with_report(args).map(|_| ())
}

pub fn write_ppm_with_report<P: AsRef<Path>>(
    args: WriteDebugImage<'_, P>,
) -> EidosResult<DebugImageWriteReport> {
    let fourcc = args.frame.descriptor().fourcc;
    args.frame.validate_plane_layouts()?;
    let descriptor = args.frame.descriptor();
    let channels = match fourcc {
        eidos_core::FourCc::RG24 | eidos_core::FourCc::RGB3 => PackedDebugChannels::Rgb,
        eidos_core::FourCc::BGR3 | eidos_core::FourCc::BG24 => PackedDebugChannels::Bgr,
        eidos_core::FourCc::RGBA => PackedDebugChannels::Rgba,
        eidos_core::FourCc::BGRA => PackedDebugChannels::Bgra,
        _ => return Err(EidosError::UnsupportedFormat { fourcc }),
    };
    let mut file = File::create(args.path)?;
    write!(
        file,
        "P6\n{} {}\n255\n",
        descriptor.width, descriptor.height
    )?;
    let width = descriptor.width as usize;
    let bpp = channels.bytes_per_pixel();
    for row in args
        .frame
        .visible_rows(0)?
        .iter()
        .take(descriptor.height as usize)
    {
        for pixel in row.data().chunks_exact(bpp).take(width) {
            match channels {
                PackedDebugChannels::Rgb | PackedDebugChannels::Rgba => {
                    file.write_all(&pixel[0..3])?;
                }
                PackedDebugChannels::Bgr | PackedDebugChannels::Bgra => {
                    file.write_all(&[pixel[2], pixel[1], pixel[0]])?;
                }
            }
        }
    }
    Ok(ppm_debug_write_report(fourcc, channels))
}

pub fn write_ppm_roi<P: AsRef<Path>>(args: WriteDebugImageRoi<'_, P>) -> EidosResult<()> {
    write_ppm_roi_with_report(args).map(|_| ())
}

pub fn write_ppm_roi_with_report<P: AsRef<Path>>(
    args: WriteDebugImageRoi<'_, P>,
) -> EidosResult<DebugImageWriteReport> {
    let fourcc = args.frame.descriptor().fourcc;
    args.frame.validate_plane_layouts()?;
    let expected_channels = match fourcc {
        eidos_core::FourCc::RG24 | eidos_core::FourCc::RGB3 => PackedDebugChannels::Rgb,
        eidos_core::FourCc::BGR3 | eidos_core::FourCc::BG24 => PackedDebugChannels::Bgr,
        eidos_core::FourCc::RGBA => PackedDebugChannels::Rgba,
        eidos_core::FourCc::BGRA => PackedDebugChannels::Bgra,
        _ => return Err(EidosError::UnsupportedFormat { fourcc }),
    };
    let roi = roi_view(args.frame, args.roi)?;
    let rows = roi.packed_color_rows()?;
    debug_assert_eq!(
        rows.channels().bytes_per_pixel(),
        expected_channels.bytes_per_pixel()
    );
    let mut file = File::create(args.path)?;
    write!(file, "P6\n{} {}\n255\n", args.roi.width, args.roi.height)?;
    for y in 0..rows.len() {
        let row = rows.row(y)?;
        for x in 0..row.width() {
            let pixel = row.pixel(x)?;
            match expected_channels {
                PackedDebugChannels::Rgb | PackedDebugChannels::Rgba => {
                    file.write_all(&pixel[0..3])?;
                }
                PackedDebugChannels::Bgr | PackedDebugChannels::Bgra => {
                    file.write_all(&[pixel[2], pixel[1], pixel[0]])?;
                }
            }
        }
    }
    let mut report = ppm_debug_write_report(fourcc, expected_channels);
    report.operations.push("crop ROI".to_owned());
    Ok(report)
}

pub fn write_debug_image_report(
    path: impl AsRef<Path>,
    report: &DebugImageWriteReport,
) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, report).map_err(std::io::Error::other)?;
    Ok(())
}

pub fn load_pgm<P: AsRef<Path>>(args: LoadDebugImage<P>) -> EidosResult<FrameLease> {
    let bytes = fs::read(args.path)?;
    let (header, pixels) = parse_pnm(&bytes, b"P5", 1)?;
    let resolution =
        Resolution::new(header.width, header.height).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "PGM width and height must be non-zero",
        })?;
    build_single_plane_frame(
        FourCc::R8,
        resolution,
        ColorSpace::Unknown,
        args.timestamp,
        header.width as usize,
        pixels,
    )
}

pub fn load_ppm<P: AsRef<Path>>(args: LoadDebugImage<P>) -> EidosResult<FrameLease> {
    let bytes = fs::read(args.path)?;
    let (header, pixels) = parse_pnm(&bytes, b"P6", 3)?;
    let resolution =
        Resolution::new(header.width, header.height).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "PPM width and height must be non-zero",
        })?;
    build_single_plane_frame(
        FourCc::RGB3,
        resolution,
        ColorSpace::Srgb,
        args.timestamp,
        header.width as usize * 3,
        pixels,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PackedDebugChannels {
    Rgb,
    Bgr,
    Rgba,
    Bgra,
}

impl PackedDebugChannels {
    fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Rgb | Self::Bgr => 3,
            Self::Rgba | Self::Bgra => 4,
        }
    }
}

fn ppm_debug_write_report(fourcc: FourCc, channels: PackedDebugChannels) -> DebugImageWriteReport {
    let mut operations = Vec::new();
    if matches!(
        channels,
        PackedDebugChannels::Bgr | PackedDebugChannels::Bgra
    ) {
        operations.push("reorder BGR to RGB".to_owned());
    }
    if matches!(
        channels,
        PackedDebugChannels::Rgba | PackedDebugChannels::Bgra
    ) {
        operations.push("drop alpha channel".to_owned());
    }
    DebugImageWriteReport {
        schema_version: 1,
        source_fourcc: trim_fourcc(fourcc),
        output_format: "PPM".to_owned(),
        output_channels: "RGB".to_owned(),
        converted_channels: !operations.is_empty(),
        dropped_alpha: matches!(
            channels,
            PackedDebugChannels::Rgba | PackedDebugChannels::Bgra
        ),
        operations,
    }
}

fn trim_fourcc(fourcc: FourCc) -> String {
    fourcc.to_string().trim_end().to_owned()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PnmHeader {
    width: u32,
    height: u32,
}

fn parse_pnm<'a>(
    bytes: &'a [u8],
    expected_magic: &[u8],
    channels: usize,
) -> EidosResult<(PnmHeader, &'a [u8])> {
    let mut cursor = 0usize;
    let magic = next_pnm_token(bytes, &mut cursor).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "PNM header is missing magic",
    })?;
    if magic != expected_magic {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "PNM magic does not match requested loader",
        });
    }
    let width = parse_pnm_u32(bytes, &mut cursor, "PNM header is missing width")?;
    let height = parse_pnm_u32(bytes, &mut cursor, "PNM header is missing height")?;
    let max_value = parse_pnm_u32(bytes, &mut cursor, "PNM header is missing max value")?;
    if max_value != 255 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "PNM loader only supports 8-bit max value 255",
        });
    }
    consume_pnm_raster_delimiter(bytes, &mut cursor)?;
    let expected_len = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(channels);
    let pixels = bytes
        .get(cursor..)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "PNM raster offset is invalid",
        })?;
    if pixels.len() != expected_len {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "PNM raster byte length does not match header",
        });
    }
    Ok((PnmHeader { width, height }, pixels))
}

fn parse_pnm_u32(bytes: &[u8], cursor: &mut usize, missing: &'static str) -> EidosResult<u32> {
    let token = next_pnm_token(bytes, cursor)
        .ok_or(EidosError::InvalidFrameDescriptor { reason: missing })?;
    let value = std::str::from_utf8(token)
        .ok()
        .and_then(|text| text.parse::<u32>().ok())
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "PNM numeric header value is invalid",
        })?;
    Ok(value)
}

fn next_pnm_token<'a>(bytes: &'a [u8], cursor: &mut usize) -> Option<&'a [u8]> {
    loop {
        while bytes
            .get(*cursor)
            .is_some_and(|value| value.is_ascii_whitespace())
        {
            *cursor += 1;
        }
        if bytes.get(*cursor) != Some(&b'#') {
            break;
        }
        while bytes.get(*cursor).is_some_and(|value| *value != b'\n') {
            *cursor += 1;
        }
    }
    let start = *cursor;
    while bytes
        .get(*cursor)
        .is_some_and(|value| !value.is_ascii_whitespace() && *value != b'#')
    {
        *cursor += 1;
    }
    (start != *cursor).then_some(&bytes[start..*cursor])
}

fn consume_pnm_raster_delimiter(bytes: &[u8], cursor: &mut usize) -> EidosResult<()> {
    match bytes.get(*cursor) {
        Some(value) if value.is_ascii_whitespace() => {
            *cursor += 1;
            Ok(())
        }
        _ => Err(EidosError::InvalidFrameDescriptor {
            reason: "PNM header is missing raster delimiter",
        }),
    }
}

fn build_single_plane_frame(
    fourcc: FourCc,
    resolution: Resolution,
    color: ColorSpace,
    timestamp: u64,
    stride: usize,
    pixels: &[u8],
) -> EidosResult<FrameLease> {
    let format = MediaFormat::new(fourcc, resolution, color);
    let pool = BufferPool::with_limits(1, pixels.len().max(1), 1);
    let meta = FrameMeta::new(format, timestamp).with_mutability(FrameMutability::Mutable);
    let mut frame = FrameLease::single_plane(meta, pool.lease(), pixels.len(), stride);
    {
        let mut planes = frame.planes_mut();
        let Some(mut plane) = planes.pop() else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "loaded debug image frame has no writable plane",
            });
        };
        plane.data().copy_from_slice(pixels);
    }
    frame.validate_plane_layouts()?;
    Ok(frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_test_fixtures::{FixtureSize, FrameFixture};

    #[test]
    fn metadata_report_includes_descriptor_fields() {
        let frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 3,
        })
        .stride_padding(1)
        .build()
        .expect("frame");

        let report = describe_for_debug(&frame).expect("report");

        assert!(report.contains("fourcc: R8"));
        assert!(report.contains("resolution: 2x3"));
        assert!(report.contains("role: Frame"));
        assert!(report.contains("stride=3"));
    }

    #[test]
    fn frame_metadata_report_keeps_json_ready_shape() {
        let frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 3,
        })
        .stride_padding(1)
        .build()
        .expect("frame");

        let report = frame_metadata_report_with_role(&frame, RasterRole::Mask).expect("report");

        assert_eq!(report.schema_version, 1);
        assert_eq!(report.role, "Mask");
        assert_eq!(report.fourcc, "R8");
        assert_eq!(report.width, 2);
        assert_eq!(report.height, 3);
        assert_eq!(report.plane_count, 1);
        assert_eq!(
            report.planes,
            vec![PlaneMetadataReport {
                index: 0,
                stride: 3,
                len: 9,
                width: 2,
                height: 3,
            }]
        );
    }

    #[test]
    fn writes_pretty_json_metadata_report() {
        let frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .stride_padding(2)
        .build()
        .expect("frame");
        let path = std::env::temp_dir().join(format!("eidos-metadata-{}.json", std::process::id()));

        write_frame_metadata_json(&path, &frame, RasterRole::Frame).expect("json report");

        let data = fs::read_to_string(&path).expect("json data");
        assert!(data.contains("\"schema_version\": 1"));
        assert!(data.contains("\"fourcc\": \"R8\""));
        let decoded: FrameMetadataReport = serde_json::from_str(&data).expect("decode report");
        assert_eq!(decoded.planes[0].stride, 4);
        assert_eq!(decoded.planes[0].len, 4);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn markdown_and_text_reports_are_explicit_debug_outputs() {
        let frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .build()
        .expect("frame");
        let base = std::env::temp_dir().join(format!("eidos-report-{}", std::process::id()));
        let text_path = base.with_extension("txt");
        let markdown_path = base.with_extension("md");

        write_text_metadata_report(&text_path, &frame).expect("text");
        let report = frame_metadata_report(&frame).expect("metadata");
        write_markdown_metadata_report(&markdown_path, &report).expect("markdown");

        assert!(
            fs::read_to_string(&text_path)
                .expect("text")
                .contains("Eidos frame debug report")
        );
        let markdown = fs::read_to_string(&markdown_path).expect("markdown");
        assert!(markdown.contains("# Eidos Frame Metadata"));
        assert!(markdown.contains("| FourCC | R8 |"));
        let _ = fs::remove_file(text_path);
        let _ = fs::remove_file(markdown_path);
    }

    #[test]
    fn operation_diagnostic_reports_use_core_operation_context() {
        let context = OperationContext::new("eidos-filter", "kernel").with_stage("validate");
        let report = operation_diagnostic_report(context, "ok", ["checked R8 support"]);
        let path = std::env::temp_dir().join(format!(
            "eidos-operation-report-{}.json",
            std::process::id()
        ));

        write_operation_diagnostic_json(&path, &report).expect("json");
        let markdown = operation_diagnostic_report_markdown(&report);

        assert_eq!(report.context, "eidos-filter::kernel::validate");
        assert!(markdown.contains("checked R8 support"));
        let decoded: OperationDiagnosticReport =
            serde_json::from_str(&fs::read_to_string(&path).expect("json")).expect("decode");
        assert_eq!(decoded, report);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn operation_metrics_reports_render_markdown_and_compact_json() {
        let metrics = CvOperationMetrics {
            operation_id: CvOperationId::MaskThresholdLuma,
            selected_path: CvPathKind::Native,
            input_format: Some(FourCc::R8),
            output_format: Some(FourCc::R8),
            dimensions: Some(CvDimensions {
                width: 2,
                height: 1,
            }),
            roi_dimensions: None,
            elapsed_ns: Some(42),
            output_storage: CvOutputStorage::Allocated,
            counters: eidos_core::CvOperationCounters {
                input_pixels_read: 2,
                output_pixels_written: 2,
                output_bytes_allocated: 2,
                output_allocations: 1,
                ..eidos_core::CvOperationCounters::default()
            },
            stage_timings: vec![eidos_core::CvStageTiming {
                stage_id: 3,
                elapsed_ns: 12,
            }],
            events: vec![eidos_core::CvEvent {
                kind: CvEventKind::SelectedNativePath,
                a: 0,
                b: 0,
            }],
        };
        let path = std::env::temp_dir().join(format!(
            "eidos-operation-metrics-{}.json",
            std::process::id()
        ));

        write_operation_metrics_json(&path, &metrics).expect("json");
        let markdown = operation_metrics_markdown(&metrics);
        let json = fs::read_to_string(&path).expect("json");
        let decoded: CvOperationMetrics = serde_json::from_str(&json).expect("decode");

        assert!(markdown.contains("# Eidos Operation Metrics"));
        assert!(markdown.contains("(1000)"));
        assert!(markdown.contains("(1) |"));
        assert!(markdown.contains("## Stage Timings"));
        assert!(markdown.contains("| 3 | 12 |"));
        assert!(json.contains("\"operation_id\": 1000"));
        assert!(json.contains("\"selected_path\": 1"));
        assert!(!json.contains("MaskThresholdLuma"));
        assert_eq!(decoded, metrics);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn operation_diagnostics_bundle_combines_frame_and_metrics() {
        let frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .build()
        .expect("frame");
        let metrics = CvOperationMetrics {
            operation_id: CvOperationId::MaskThresholdLuma,
            selected_path: CvPathKind::Native,
            input_format: Some(FourCc::R8),
            output_format: Some(FourCc::R8),
            dimensions: Some(CvDimensions {
                width: 2,
                height: 1,
            }),
            ..CvOperationMetrics::default()
        };
        let diagnostic = operation_diagnostic_report(
            OperationContext::new("eidos-mask", "threshold"),
            "ok",
            ["threshold ran"],
        );

        let bundle =
            operation_diagnostics_bundle(&frame, RasterRole::Mask, metrics, diagnostic.clone())
                .expect("bundle");
        let markdown = operation_diagnostics_bundle_markdown(&bundle);

        assert_eq!(bundle.schema_version, 1);
        assert_eq!(bundle.frame.fourcc, "R8");
        assert_eq!(
            bundle.operation.operation_id,
            CvOperationId::MaskThresholdLuma
        );
        assert_eq!(bundle.diagnostic, diagnostic);
        assert!(markdown.contains("# Eidos Operation Diagnostics Bundle"));
        assert!(markdown.contains("threshold ran"));
    }

    #[test]
    fn raw_plane_dump_can_preserve_or_strip_padding() {
        let frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .stride_padding(1)
        .build()
        .expect("frame");
        let base = std::env::temp_dir().join(format!("eidos-io-test-{}", std::process::id()));
        let padded = base.join("padded");
        let visible = base.join("visible");

        dump_raw_planes(DumpRawPlanes {
            frame: &frame,
            directory: &padded,
            include_padding: true,
        })
        .expect("padded dump");
        dump_raw_planes(DumpRawPlanes {
            frame: &frame,
            directory: &visible,
            include_padding: false,
        })
        .expect("visible dump");

        assert_eq!(
            fs::read(padded.join("plane-0.raw")).expect("padded").len(),
            6
        );
        assert_eq!(
            fs::read(visible.join("plane-0.raw"))
                .expect("visible")
                .len(),
            4
        );
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn raw_planes_can_stream_and_emit_sidecar_metadata() {
        let frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .stride_padding(1)
        .build()
        .expect("frame");
        let mut bytes = Vec::new();
        let path = std::env::temp_dir().join(format!(
            "eidos-raw-sidecar-write-{}.json",
            std::process::id()
        ));

        let report = stream_raw_planes(&frame, &mut bytes, false).expect("stream");
        let sidecar = raw_plane_sidecar(&frame, false).expect("sidecar");
        write_raw_plane_sidecar(&path, &sidecar).expect("write sidecar");

        assert_eq!(
            report,
            RawPlaneStreamReport {
                schema_version: 1,
                plane_count: 1,
                bytes_written: 4,
                include_padding: false,
            }
        );
        assert_eq!(bytes.len(), 4);
        assert_eq!(sidecar.fourcc, "R8");
        assert_eq!(sidecar.planes[0].stride, 3);
        let decoded: RawPlaneSidecar =
            serde_json::from_str(&fs::read_to_string(&path).expect("json")).expect("decode");
        assert_eq!(decoded, sidecar);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn debug_bundle_writes_metadata_planes_and_luma_preview() {
        let frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .stride_padding(2)
        .pattern(eidos_test_fixtures::FixturePattern::HorizontalGradient)
        .build()
        .expect("frame");
        let base = std::env::temp_dir().join(format!("eidos-bundle-{}", std::process::id()));

        let manifest = write_debug_bundle(WriteDebugBundle::new(&frame, &base)).expect("bundle");

        assert_eq!(
            manifest,
            DebugBundleManifest {
                schema_version: 1,
                metadata_path: "metadata.json".to_owned(),
                raw_plane_directory: "planes".to_owned(),
                preview_path: Some("preview.pgm".to_owned()),
                include_padding: false,
            }
        );
        assert!(base.join("metadata.json").is_file());
        assert_eq!(
            fs::read(base.join("planes").join("plane-0.raw"))
                .expect("raw")
                .len(),
            2
        );
        assert_eq!(
            fs::read(base.join("preview.pgm")).expect("preview"),
            b"P5\n2 1\n255\n\x00\x01"
        );
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn debug_bundle_can_include_padding_and_rgb_preview() {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .format(eidos_test_fixtures::FixtureFormat::Bgr3)
        .stride_padding(2)
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|_, mut row| row.data()[0..3].copy_from_slice(&[3, 2, 1]));
        let base = std::env::temp_dir().join(format!("eidos-bundle-rgb-{}", std::process::id()));

        let manifest = write_debug_bundle(WriteDebugBundle {
            frame: &frame,
            directory: &base,
            role: RasterRole::Overlay,
            include_padding: true,
            include_preview: true,
        })
        .expect("bundle");

        assert_eq!(manifest.preview_path, Some("preview.ppm".to_owned()));
        assert_eq!(
            fs::read(base.join("planes").join("plane-0.raw"))
                .expect("raw")
                .len(),
            5
        );
        assert_eq!(
            fs::read(base.join("preview.ppm")).expect("preview"),
            b"P6\n1 1\n255\n\x01\x02\x03"
        );
        let metadata = fs::read_to_string(base.join("metadata.json")).expect("metadata");
        let decoded: FrameMetadataReport = serde_json::from_str(&metadata).expect("decoded");
        assert_eq!(decoded.role, "Overlay");
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn raw_frame_load_reconstructs_visible_rows_with_padding() {
        let path =
            std::env::temp_dir().join(format!("eidos-raw-visible-{}.raw", std::process::id()));
        fs::write(&path, [1, 2, 3, 4]).expect("raw");
        let spec = RawFrameSpec {
            fourcc: "R8".to_owned(),
            width: 2,
            height: 2,
            stride: 3,
            timestamp: 99,
        };

        let frame = load_raw_frame(LoadRawFrame {
            path: &path,
            spec: &spec,
        })
        .expect("load");

        assert_eq!(frame.descriptor().fourcc, FourCc::R8);
        assert_eq!(frame.descriptor().width, 2);
        assert_eq!(frame.descriptor().height, 2);
        assert_eq!(frame.meta().timestamp, 99);
        let plane = frame.planes().pop().expect("plane");
        assert_eq!(plane.stride(), 3);
        assert_eq!(plane.data(), &[1, 2, 0, 3, 4, 0]);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn raw_frame_load_accepts_full_stride_bytes() {
        let path =
            std::env::temp_dir().join(format!("eidos-raw-padded-{}.raw", std::process::id()));
        fs::write(&path, [1, 2, 9, 3, 4, 8]).expect("raw");
        let spec = RawFrameSpec {
            fourcc: "R8".to_owned(),
            width: 2,
            height: 2,
            stride: 3,
            timestamp: 0,
        };

        let frame = load_raw_frame(LoadRawFrame {
            path: &path,
            spec: &spec,
        })
        .expect("load");

        let plane = frame.planes().pop().expect("plane");
        assert_eq!(plane.data(), &[1, 2, 9, 3, 4, 8]);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn raw_frame_load_rejects_mismatched_length() {
        let path = std::env::temp_dir().join(format!("eidos-raw-short-{}.raw", std::process::id()));
        fs::write(&path, [1, 2, 3]).expect("raw");
        let spec = RawFrameSpec {
            fourcc: "R8".to_owned(),
            width: 2,
            height: 2,
            stride: 3,
            timestamp: 0,
        };

        let err = match load_raw_frame(LoadRawFrame {
            path: &path,
            spec: &spec,
        }) {
            Ok(_) => panic!("short raw should fail"),
            Err(err) => err,
        };

        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn raw_frame_spec_sidecar_round_trips_json() {
        let path = std::env::temp_dir().join(format!("eidos-raw-spec-{}.json", std::process::id()));
        let spec = RawFrameSpec {
            fourcc: "R8".to_owned(),
            width: 2,
            height: 3,
            stride: 4,
            timestamp: 17,
        };

        write_raw_frame_spec(&path, &spec).expect("write sidecar");
        let decoded = read_raw_frame_spec(&path).expect("read sidecar");

        assert_eq!(decoded, spec);
        let data = fs::read_to_string(&path).expect("sidecar data");
        assert!(data.contains("\"fourcc\": \"R8\""));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn raw_frame_load_uses_metadata_sidecar() {
        let base = std::env::temp_dir().join(format!("eidos-raw-sidecar-{}", std::process::id()));
        fs::create_dir_all(&base).expect("dir");
        let raw_path = base.join("plane-0.raw");
        let sidecar_path = base.join("frame.json");
        fs::write(&raw_path, [1, 2, 3, 4]).expect("raw");
        write_raw_frame_spec(
            &sidecar_path,
            &RawFrameSpec {
                fourcc: "R8".to_owned(),
                width: 2,
                height: 2,
                stride: 3,
                timestamp: 123,
            },
        )
        .expect("sidecar");

        let frame = load_raw_frame_with_sidecar(LoadRawFrameWithSidecar {
            raw_path: &raw_path,
            sidecar_path: &sidecar_path,
        })
        .expect("load");

        assert_eq!(frame.meta().timestamp, 123);
        let plane = frame.planes().pop().expect("plane");
        assert_eq!(plane.data(), &[1, 2, 0, 3, 4, 0]);
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn raw_frame_sidecar_load_rejects_invalid_json() {
        let base =
            std::env::temp_dir().join(format!("eidos-raw-bad-sidecar-{}", std::process::id()));
        fs::create_dir_all(&base).expect("dir");
        let raw_path = base.join("plane-0.raw");
        let sidecar_path = base.join("frame.json");
        fs::write(&raw_path, [1, 2, 3, 4]).expect("raw");
        fs::write(&sidecar_path, "{not json").expect("sidecar");

        let err = match load_raw_frame_with_sidecar(LoadRawFrameWithSidecar {
            raw_path: &raw_path,
            sidecar_path: &sidecar_path,
        }) {
            Ok(_) => panic!("bad sidecar should fail"),
            Err(err) => err,
        };

        assert!(matches!(err, EidosError::Io(_)));
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn fixture_bundle_saves_manifest_and_round_trips_padding() {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .stride_padding(1)
        .build()
        .expect("frame");
        frame
            .planes_mut()
            .pop()
            .expect("plane")
            .data()
            .copy_from_slice(&[1, 2, 9, 3, 4, 8]);
        let base = std::env::temp_dir().join(format!("eidos-fixture-{}", std::process::id()));

        let manifest =
            write_fixture_bundle(WriteFixtureBundle::new(&frame, &base)).expect("fixture bundle");
        let loaded = load_fixture_bundle(LoadFixtureBundle { directory: &base }).expect("load");

        assert_eq!(
            manifest,
            FixtureBundleManifest {
                schema_version: 1,
                fourcc: "R8".to_owned(),
                width: 2,
                height: 2,
                timestamp: 0,
                raw_plane_directory: "planes".to_owned(),
                include_padding: true,
                planes: vec![FixturePlaneManifest {
                    index: 0,
                    path: "planes/plane-0.raw".to_owned(),
                    offset: 0,
                    len: 6,
                    stride: 3,
                }],
            }
        );
        assert_eq!(
            fs::read(base.join("planes").join("plane-0.raw")).expect("raw"),
            [1, 2, 9, 3, 4, 8]
        );
        let plane = loaded.planes().pop().expect("loaded plane");
        assert_eq!(plane.data(), &[1, 2, 9, 3, 4, 8]);
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn fixture_bundle_can_load_visible_bytes_and_reconstruct_padding() {
        let base =
            std::env::temp_dir().join(format!("eidos-fixture-visible-{}", std::process::id()));
        fs::create_dir_all(base.join("planes")).expect("dir");
        fs::write(base.join("planes").join("plane-0.raw"), [1, 2, 3, 4]).expect("raw");
        write_fixture_bundle_manifest(
            base.join("manifest.json"),
            &FixtureBundleManifest {
                schema_version: 1,
                fourcc: "R8".to_owned(),
                width: 2,
                height: 2,
                timestamp: 77,
                raw_plane_directory: "planes".to_owned(),
                include_padding: false,
                planes: vec![FixturePlaneManifest {
                    index: 0,
                    path: "planes/plane-0.raw".to_owned(),
                    offset: 0,
                    len: 6,
                    stride: 3,
                }],
            },
        )
        .expect("manifest");

        let loaded = load_fixture_bundle(LoadFixtureBundle { directory: &base }).expect("load");

        assert_eq!(loaded.meta().timestamp, 77);
        let plane = loaded.planes().pop().expect("loaded plane");
        assert_eq!(plane.data(), &[1, 2, 0, 3, 4, 0]);
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn fixture_bundle_rejects_unsupported_schema() {
        let base = std::env::temp_dir().join(format!("eidos-fixture-bad-{}", std::process::id()));
        fs::create_dir_all(&base).expect("dir");
        write_fixture_bundle_manifest(
            base.join("manifest.json"),
            &FixtureBundleManifest {
                schema_version: 999,
                fourcc: "R8".to_owned(),
                width: 1,
                height: 1,
                timestamp: 0,
                raw_plane_directory: "planes".to_owned(),
                include_padding: true,
                planes: vec![FixturePlaneManifest {
                    index: 0,
                    path: "planes/plane-0.raw".to_owned(),
                    offset: 0,
                    len: 1,
                    stride: 1,
                }],
            },
        )
        .expect("manifest");

        let err = match load_fixture_bundle(LoadFixtureBundle { directory: &base }) {
            Ok(_) => panic!("unsupported schema should fail"),
            Err(err) => err,
        };

        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn pgm_writer_outputs_visible_luma_without_padding() {
        let frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .stride_padding(2)
        .pattern(eidos_test_fixtures::FixturePattern::HorizontalGradient)
        .build()
        .expect("frame");
        let path = std::env::temp_dir().join(format!("eidos-pgm-{}.pgm", std::process::id()));

        write_pgm(WriteDebugImage {
            frame: &frame,
            path: &path,
        })
        .expect("pgm");

        let data = fs::read(&path).expect("pgm bytes");
        assert_eq!(&data, b"P5\n2 1\n255\n\x00\x01");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn pgm_roi_writer_crops_luma_debug_output() {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 3,
            height: 2,
        })
        .build()
        .expect("frame");
        frame
            .planes_mut()
            .pop()
            .expect("plane")
            .data()
            .copy_from_slice(&[1, 2, 3, 4, 5, 6]);
        let path = std::env::temp_dir().join(format!("eidos-pgm-roi-{}.pgm", std::process::id()));

        let report = write_pgm_roi_with_report(WriteDebugImageRoi {
            frame: &frame,
            path: &path,
            roi: FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 2,
            },
        })
        .expect("pgm roi");

        assert_eq!(
            fs::read(&path).expect("pgm"),
            b"P5\n2 2\n255\n\x02\x03\x05\x06"
        );
        assert_eq!(report.operations, vec!["crop ROI".to_owned()]);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn ppm_writer_outputs_rgb_from_bgr_source() {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .format(eidos_test_fixtures::FixtureFormat::Bgr3)
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|_, mut row| row.data()[0..3].copy_from_slice(&[3, 2, 1]));
        let path = std::env::temp_dir().join(format!("eidos-ppm-{}.ppm", std::process::id()));

        write_ppm(WriteDebugImage {
            frame: &frame,
            path: &path,
        })
        .expect("ppm");

        let data = fs::read(&path).expect("ppm bytes");
        assert_eq!(&data, b"P6\n1 1\n255\n\x01\x02\x03");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn ppm_roi_writer_crops_and_reorders_debug_output() {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(eidos_test_fixtures::FixtureFormat::Bgr3)
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|_, mut row| row.data()[0..6].copy_from_slice(&[3, 2, 1, 6, 5, 4]));
        let path = std::env::temp_dir().join(format!("eidos-ppm-roi-{}.ppm", std::process::id()));

        let report = write_ppm_roi_with_report(WriteDebugImageRoi {
            frame: &frame,
            path: &path,
            roi: FrameRoi {
                x: 1,
                y: 0,
                width: 1,
                height: 1,
            },
        })
        .expect("ppm roi");

        assert_eq!(fs::read(&path).expect("ppm"), b"P6\n1 1\n255\n\x04\x05\x06");
        assert_eq!(
            report.operations,
            vec!["reorder BGR to RGB".to_owned(), "crop ROI".to_owned()]
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn ppm_writer_reports_no_conversion_for_rgb_source() {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .format(eidos_test_fixtures::FixtureFormat::Rgb3)
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|_, mut row| row.data()[0..3].copy_from_slice(&[1, 2, 3]));
        let path =
            std::env::temp_dir().join(format!("eidos-ppm-report-rgb-{}.ppm", std::process::id()));

        let report = write_ppm_with_report(WriteDebugImage {
            frame: &frame,
            path: &path,
        })
        .expect("ppm");

        assert_eq!(
            report,
            DebugImageWriteReport {
                schema_version: 1,
                source_fourcc: "RG24".to_owned(),
                output_format: "PPM".to_owned(),
                output_channels: "RGB".to_owned(),
                converted_channels: false,
                dropped_alpha: false,
                operations: Vec::new(),
            }
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn ppm_writer_reports_bgra_reorder_and_alpha_drop() {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .format(eidos_test_fixtures::FixtureFormat::Bgra)
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|_, mut row| row.data()[0..4].copy_from_slice(&[3, 2, 1, 99]));
        let base =
            std::env::temp_dir().join(format!("eidos-ppm-report-bgra-{}", std::process::id()));
        let ppm_path = base.with_extension("ppm");
        let report_path = base.with_extension("json");

        let report = write_ppm_with_report(WriteDebugImage {
            frame: &frame,
            path: &ppm_path,
        })
        .expect("ppm");
        write_debug_image_report(&report_path, &report).expect("report");

        assert_eq!(
            fs::read(&ppm_path).expect("ppm"),
            b"P6\n1 1\n255\n\x01\x02\x03"
        );
        assert_eq!(report.source_fourcc, "BGRA");
        assert_eq!(report.output_format, "PPM");
        assert!(report.converted_channels);
        assert!(report.dropped_alpha);
        assert_eq!(
            report.operations,
            vec![
                "reorder BGR to RGB".to_owned(),
                "drop alpha channel".to_owned()
            ]
        );
        let decoded: DebugImageWriteReport =
            serde_json::from_str(&fs::read_to_string(&report_path).expect("json"))
                .expect("decoded report");
        assert_eq!(decoded, report);
        let _ = fs::remove_file(ppm_path);
        let _ = fs::remove_file(report_path);
    }

    #[test]
    fn ppm_writer_rejects_unsupported_format() {
        let frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .build()
        .expect("frame");

        let err = write_ppm(WriteDebugImage {
            frame: &frame,
            path: std::env::temp_dir().join("unused.ppm"),
        })
        .expect_err("R8 should not be PPM");

        assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
    }

    #[test]
    fn pgm_loader_reads_binary_luma_fixture() {
        let path = std::env::temp_dir().join(format!("eidos-load-pgm-{}.pgm", std::process::id()));
        fs::write(&path, b"P5\n# fixture comment\n2 2\n255\n\x01\x02\x03\x04").expect("pgm");

        let frame = load_pgm(LoadDebugImage {
            path: &path,
            timestamp: 44,
        })
        .expect("load pgm");

        assert_eq!(frame.descriptor().fourcc, FourCc::R8);
        assert_eq!(frame.descriptor().width, 2);
        assert_eq!(frame.descriptor().height, 2);
        assert_eq!(frame.meta().timestamp, 44);
        let plane = frame.planes().pop().expect("plane");
        assert_eq!(plane.stride(), 2);
        assert_eq!(plane.data(), &[1, 2, 3, 4]);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn ppm_loader_reads_binary_rgb_fixture() {
        let path = std::env::temp_dir().join(format!("eidos-load-ppm-{}.ppm", std::process::id()));
        fs::write(&path, b"P6\n2 1\n255\n\x01\x02\x03\x04\x05\x06").expect("ppm");

        let frame = load_ppm(LoadDebugImage::new(&path)).expect("load ppm");

        assert_eq!(frame.descriptor().fourcc, FourCc::RGB3);
        assert_eq!(frame.descriptor().width, 2);
        assert_eq!(frame.descriptor().height, 1);
        assert_eq!(frame.meta().format.color, ColorSpace::Srgb);
        let plane = frame.planes().pop().expect("plane");
        assert_eq!(plane.stride(), 6);
        assert_eq!(plane.data(), &[1, 2, 3, 4, 5, 6]);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn pnm_loader_rejects_non_8bit_fixture() {
        let path =
            std::env::temp_dir().join(format!("eidos-load-pgm-16bit-{}.pgm", std::process::id()));
        fs::write(&path, b"P5\n1 1\n1023\n\x00\x00").expect("pgm");

        let err = match load_pgm(LoadDebugImage::new(&path)) {
            Ok(_) => panic!("non-8bit PGM should fail"),
            Err(err) => err,
        };

        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn pnm_loader_rejects_mismatched_raster_length() {
        let path =
            std::env::temp_dir().join(format!("eidos-load-ppm-short-{}.ppm", std::process::id()));
        fs::write(&path, b"P6\n2 1\n255\n\x01\x02\x03").expect("ppm");

        let err = match load_ppm(LoadDebugImage::new(&path)) {
            Ok(_) => panic!("short PPM should fail"),
            Err(err) => err,
        };

        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
        let _ = fs::remove_file(path);
    }
}
