use super::*;
use eidos_core::FrameRef;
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
    out.push_str(&format!("timestamp: {}\n", frame.timestamp_ns()));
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

pub fn frame_metadata_report_with_role<'a>(
    frame: impl Into<FrameRef<'a>>,
    role: RasterRole,
) -> EidosResult<FrameMetadataReport> {
    let frame = frame.into();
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
        timestamp: frame.timestamp_ns(),
        residency: format!("{:?}", frame.residency()),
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

#[cfg(feature = "json")]
pub fn write_json_metadata_report(
    path: impl AsRef<Path>,
    report: &FrameMetadataReport,
) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, report).map_err(std::io::Error::other)?;
    Ok(())
}

#[cfg(feature = "json")]
pub fn write_frame_metadata_json<'a>(
    path: impl AsRef<Path>,
    frame: impl Into<FrameRef<'a>>,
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

#[cfg(feature = "json")]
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
        "| Selected backend | {} ({}) |\n",
        backend_kind_label(metrics.selected_backend),
        metrics.selected_backend as u8
    ));
    out.push_str(&format!(
        "| Parallelism | {} ({}) |\n",
        parallelism_kind_label(metrics.selected_parallelism),
        metrics.selected_parallelism as u8
    ));
    out.push_str(&format!(
        "| Worker threads | {} |\n",
        metrics.worker_threads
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
        "| Input bytes read | {} |\n",
        metrics.counters.input_bytes_read
    ));
    out.push_str(&format!(
        "| Previous input bytes read | {} |\n",
        metrics.counters.previous_input_bytes_read
    ));
    out.push_str(&format!(
        "| Model bytes read | {} |\n",
        metrics.counters.model_bytes_read
    ));
    out.push_str(&format!(
        "| Model footprint bytes | {} |\n",
        metrics.counters.model_footprint_bytes
    ));
    out.push_str(&format!(
        "| Output bytes written | {} |\n",
        metrics.counters.output_bytes_written
    ));
    out.push_str(&format!(
        "| Output items | {} |\n",
        metrics.counters.output_items
    ));
    out.push_str(&format!(
        "| Hierarchy nodes | {} |\n",
        metrics.counters.hierarchy_nodes
    ));
    out.push_str(&format!(
        "| Points emitted | {} |\n",
        metrics.counters.points_emitted
    ));
    out.push_str(&format!(
        "| Queue pushes | {} |\n",
        metrics.counters.queue_pushes
    ));
    out.push_str(&format!(
        "| Queue pops | {} |\n",
        metrics.counters.queue_pops
    ));
    out.push_str(&format!(
        "| Iterations | {} |\n",
        metrics.counters.iterations
    ));
    out.push_str(&format!(
        "| Active pixels | {} |\n",
        metrics.counters.active_pixels
    ));
    out.push_str(&format!(
        "| Skipped rows | {} |\n",
        metrics.counters.skipped_rows
    ));
    out.push_str(&format!(
        "| Changed pixels | {} |\n",
        metrics.counters.changed_pixels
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

pub fn operation_diagnostics_bundle<'a>(
    frame: impl Into<FrameRef<'a>>,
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

#[cfg(feature = "json")]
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

#[cfg(feature = "json")]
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

pub(super) fn optional_fourcc_label(fourcc: Option<FourCc>) -> String {
    fourcc
        .map(|fourcc| fourcc.to_string().trim_end().to_owned())
        .unwrap_or_else(|| "n/a".to_owned())
}

pub(super) fn optional_dimensions_label(dimensions: Option<CvDimensions>) -> String {
    dimensions
        .map(|dimensions| format!("{}x{}", dimensions.width, dimensions.height))
        .unwrap_or_else(|| "full-frame".to_owned())
}

#[cfg(feature = "labels")]
pub(super) fn operation_id_label(id: CvOperationId) -> &'static str {
    id.label()
}

#[cfg(not(feature = "labels"))]
pub(super) fn operation_id_label(id: CvOperationId) -> String {
    format!("{id:?}")
}

#[cfg(feature = "labels")]
pub(super) fn path_kind_label(kind: CvPathKind) -> &'static str {
    kind.label()
}

#[cfg(not(feature = "labels"))]
pub(super) fn path_kind_label(kind: CvPathKind) -> String {
    format!("{kind:?}")
}

#[cfg(feature = "labels")]
pub(super) fn backend_kind_label(kind: CvBackendKind) -> &'static str {
    kind.label()
}

#[cfg(feature = "labels")]
pub(super) fn parallelism_kind_label(kind: CvParallelismKind) -> &'static str {
    kind.label()
}

#[cfg(not(feature = "labels"))]
pub(super) fn parallelism_kind_label(kind: CvParallelismKind) -> String {
    format!("{kind:?}")
}

#[cfg(not(feature = "labels"))]
pub(super) fn backend_kind_label(kind: CvBackendKind) -> String {
    format!("{kind:?}")
}

#[cfg(feature = "labels")]
pub(super) fn event_kind_label(kind: CvEventKind) -> &'static str {
    kind.label()
}

#[cfg(not(feature = "labels"))]
pub(super) fn event_kind_label(kind: CvEventKind) -> String {
    format!("{kind:?}")
}

#[cfg(feature = "labels")]
pub(super) fn output_storage_label(storage: CvOutputStorage) -> &'static str {
    storage.label()
}

#[cfg(not(feature = "labels"))]
pub(super) fn output_storage_label(storage: CvOutputStorage) -> String {
    format!("{storage:?}")
}
