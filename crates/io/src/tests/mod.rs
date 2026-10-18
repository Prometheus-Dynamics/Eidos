use super::*;
use eidos_frame::FrameRoi;
use eidos_test_fixtures::{FixtureSize, FrameFixture};
use std::sync::Arc;
mod debug_images;
#[cfg(any(feature = "png", feature = "jpeg"))]
mod png_jpeg;
mod pnm_codec;

#[test]
pub(super) fn metadata_report_includes_descriptor_fields() {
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
pub(super) fn frame_metadata_report_keeps_json_ready_shape() {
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
#[cfg(feature = "json")]
pub(super) fn writes_pretty_json_metadata_report() {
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
pub(super) fn markdown_and_text_reports_are_explicit_debug_outputs() {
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
#[cfg(feature = "json")]
pub(super) fn operation_diagnostic_reports_use_core_operation_context() {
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
#[cfg(feature = "json")]
pub(super) fn operation_metrics_reports_render_markdown_and_compact_json() {
    let metrics = CvOperationMetrics {
        operation_id: CvOperationId::MaskThresholdLuma,
        selected_path: CvPathKind::Native,
        selected_backend: CvBackendKind::ScalarSpecialized,
        selected_parallelism: eidos_core::CvParallelismKind::Rayon,
        worker_threads: 2,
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
            input_bytes_read: 2,
            model_footprint_bytes: 8,
            output_bytes_written: 2,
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
    assert!(markdown.contains("(2) |"));
    assert!(markdown.contains("| Parallelism |"));
    assert!(markdown.contains("| Worker threads | 2 |"));
    assert!(markdown.contains("| Input bytes read | 2 |"));
    assert!(markdown.contains("| Model footprint bytes | 8 |"));
    assert!(markdown.contains("| Output bytes written | 2 |"));
    assert!(markdown.contains("## Stage Timings"));
    assert!(markdown.contains("| 3 | 12 |"));
    assert!(json.contains("\"operation_id\": 1000"));
    assert!(json.contains("\"selected_path\": 1"));
    assert!(json.contains("\"selected_backend\": 2"));
    assert!(json.contains("\"selected_parallelism\": 2"));
    assert!(!json.contains("MaskThresholdLuma"));
    assert_eq!(decoded, metrics);
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn operation_diagnostics_bundle_combines_frame_and_metrics() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("frame");
    let metrics = CvOperationMetrics {
        operation_id: CvOperationId::MaskThresholdLuma,
        selected_path: CvPathKind::Native,
        selected_backend: CvBackendKind::Scalar,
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
pub(super) fn raw_plane_dump_can_preserve_or_strip_padding() {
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
#[cfg(feature = "json")]
pub(super) fn raw_planes_can_stream_and_emit_sidecar_metadata() {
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
#[cfg(feature = "json")]
pub(super) fn debug_bundle_writes_metadata_planes_and_luma_preview() {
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
#[cfg(feature = "json")]
pub(super) fn debug_bundle_can_include_padding_and_rgb_preview() {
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
pub(super) fn raw_frame_load_reconstructs_visible_rows_with_padding() {
    let path = std::env::temp_dir().join(format!("eidos-raw-visible-{}.raw", std::process::id()));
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
pub(super) fn raw_frame_load_report_preserves_stride_and_padding_metrics() {
    let path = std::env::temp_dir().join(format!(
        "eidos-raw-visible-report-{}.raw",
        std::process::id()
    ));
    fs::write(&path, [1, 2, 3, 4]).expect("raw");
    let spec = RawFrameSpec {
        fourcc: "R8".to_owned(),
        width: 2,
        height: 2,
        stride: 3,
        timestamp: 99,
    };

    let (frame, report) = load_raw_frame_with_report(LoadRawFrame {
        path: &path,
        spec: &spec,
    })
    .expect("load");

    assert_eq!(frame.planes().pop().expect("plane").stride(), 3);
    assert_eq!(report.schema_version, 1);
    assert_eq!(report.output_fourcc, "R8");
    assert_eq!(report.output_stride, 3);
    assert_eq!(report.visible_row_bytes, 2);
    assert_eq!(report.padding_bytes_per_row, 1);
    assert!(!report.input_includes_padding);
    assert_eq!(report.bytes_read, 4);
    assert_eq!(report.output_bytes_allocated, 6);
    assert_eq!(report.metrics.operation_id, CvOperationId::IoRawFrameDecode);
    assert_eq!(report.metrics.input_format, Some(FourCc::R8));
    assert_eq!(report.metrics.output_format, Some(FourCc::R8));
    assert_eq!(report.metrics.counters.input_bytes_read, 4);
    assert_eq!(report.metrics.counters.output_bytes_written, 4);
    assert_eq!(report.metrics.counters.output_bytes_allocated, 6);
    assert_eq!(report.metrics.counters.output_allocations, 1);
    assert_eq!(report.metrics.counters.conversions, 0);
    assert_eq!(report.metrics.counters.materializations, 0);
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn raw_frame_load_accepts_full_stride_bytes() {
    let path = std::env::temp_dir().join(format!("eidos-raw-padded-{}.raw", std::process::id()));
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
pub(super) fn raw_frame_load_report_detects_padded_input() {
    let path = std::env::temp_dir().join(format!(
        "eidos-raw-padded-report-{}.raw",
        std::process::id()
    ));
    fs::write(&path, [1, 2, 9, 3, 4, 8]).expect("raw");
    let spec = RawFrameSpec {
        fourcc: "R8".to_owned(),
        width: 2,
        height: 2,
        stride: 3,
        timestamp: 0,
    };

    let (_frame, report) = load_raw_frame_with_report(LoadRawFrame {
        path: &path,
        spec: &spec,
    })
    .expect("load");

    assert!(report.input_includes_padding);
    assert_eq!(report.bytes_read, 6);
    assert_eq!(report.output_bytes_allocated, 6);
    assert_eq!(report.metrics.counters.input_bytes_read, 6);
    assert_eq!(report.metrics.counters.output_bytes_written, 6);
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn io_decode_paths_emit_native_formats_without_conversion() {
    let base = std::env::temp_dir().join(format!("eidos-native-decode-{}", std::process::id()));
    fs::create_dir_all(&base).expect("dir");
    let pgm_path = base.join("fixture.pgm");
    let ppm_path = base.join("fixture.ppm");
    let raw_path = base.join("fixture.raw");
    fs::write(&pgm_path, b"P5\n1 1\n255\n\x07").expect("pgm");
    fs::write(&ppm_path, b"P6\n1 1\n255\n\x01\x02\x03").expect("ppm");
    fs::write(&raw_path, [9u8]).expect("raw");
    let raw_spec = RawFrameSpec {
        fourcc: "R8".to_owned(),
        width: 1,
        height: 1,
        stride: 1,
        timestamp: 0,
    };

    let (pgm, pgm_report) = load_pgm_with_report(LoadDebugImage::new(&pgm_path)).expect("pgm");
    let (ppm, ppm_report) = load_ppm_with_report(LoadDebugImage::new(&ppm_path)).expect("ppm");
    let (raw, raw_report) = load_raw_frame_with_report(LoadRawFrame {
        path: &raw_path,
        spec: &raw_spec,
    })
    .expect("raw");

    assert_eq!(pgm.descriptor().fourcc, FourCc::R8);
    assert_eq!(pgm_report.metrics.output_format, Some(FourCc::R8));
    assert_eq!(ppm.descriptor().fourcc, FourCc::RGB3);
    assert_eq!(ppm_report.metrics.output_format, Some(FourCc::RGB3));
    assert_eq!(raw.descriptor().fourcc, FourCc::R8);
    assert_eq!(raw_report.metrics.output_format, Some(FourCc::R8));
    for metrics in [
        &pgm_report.metrics,
        &ppm_report.metrics,
        &raw_report.metrics,
    ] {
        assert_eq!(metrics.selected_path, CvPathKind::Native);
        assert_eq!(metrics.counters.conversions, 0);
        assert_eq!(metrics.counters.materializations, 0);
    }
    let _ = fs::remove_dir_all(base);
}

#[test]
pub(super) fn raw_frame_zero_copy_wraps_external_stride_buffer() {
    let data: Arc<[u8]> = Arc::from([1, 2, 9, 3, 4, 8]);
    let spec = RawFrameSpec {
        fourcc: "R8".to_owned(),
        width: 2,
        height: 2,
        stride: 3,
        timestamp: 123,
    };

    let (frame, report) = wrap_raw_frame_buffer(WrapRawFrameBuffer {
        data: Arc::clone(&data),
        spec: &spec,
    })
    .expect("wrap");

    assert_eq!(Arc::strong_count(&data), 2);
    assert_eq!(frame.meta().timestamp, 123);
    assert_eq!(frame.descriptor().fourcc, FourCc::R8);
    assert_eq!(frame.planes().pop().expect("plane").data(), data.as_ref());
    assert_eq!(report.source_format, "external raw frame");
    assert_eq!(report.output_stride, 3);
    assert_eq!(report.visible_row_bytes, 2);
    assert_eq!(report.padding_bytes_per_row, 1);
    assert_eq!(report.bytes_read, 0);
    assert_eq!(report.output_bytes_allocated, 0);
    assert_eq!(report.metrics.output_storage, CvOutputStorage::Borrowed);
    assert_eq!(report.metrics.counters.input_bytes_read, 6);
    assert_eq!(report.metrics.counters.output_bytes_written, 0);
    assert_eq!(report.metrics.counters.output_bytes_allocated, 0);
    assert_eq!(report.metrics.counters.output_allocations, 0);
    assert_eq!(report.metrics.counters.conversions, 0);
    assert_eq!(report.metrics.counters.materializations, 0);
}

#[test]
pub(super) fn raw_frame_zero_copy_rejects_visible_only_padded_buffer() {
    let data: Arc<[u8]> = Arc::from([1, 2, 3, 4]);
    let spec = RawFrameSpec {
        fourcc: "R8".to_owned(),
        width: 2,
        height: 2,
        stride: 3,
        timestamp: 0,
    };

    let err = match wrap_raw_frame_buffer(WrapRawFrameBuffer { data, spec: &spec }) {
        Ok(_) => panic!("visible-only padded input needs materialization"),
        Err(err) => err,
    };

    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}

#[test]
pub(super) fn raw_frame_load_rejects_mismatched_length() {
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
pub(super) fn raw_frame_load_rejects_zero_dimensions_and_too_small_stride() {
    let path = std::env::temp_dir().join(format!("eidos-raw-invalid-{}.raw", std::process::id()));
    fs::write(&path, [1, 2, 3, 4]).expect("raw");

    let zero_width = RawFrameSpec {
        fourcc: "R8".to_owned(),
        width: 0,
        height: 2,
        stride: 2,
        timestamp: 0,
    };
    let err = match load_raw_frame(LoadRawFrame {
        path: &path,
        spec: &zero_width,
    }) {
        Ok(_) => panic!("zero-width raw should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let too_small_stride = RawFrameSpec {
        fourcc: "RGB3".to_owned(),
        width: 2,
        height: 1,
        stride: 5,
        timestamp: 0,
    };
    let err = match load_raw_frame(LoadRawFrame {
        path: &path,
        spec: &too_small_stride,
    }) {
        Ok(_) => panic!("stride smaller than visible row should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let data: Arc<[u8]> = Arc::from([1, 2, 3, 4]);
    let err = match wrap_raw_frame_buffer(WrapRawFrameBuffer {
        data,
        spec: &too_small_stride,
    }) {
        Ok(_) => panic!("zero-copy stride smaller than visible row should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let _ = fs::remove_file(path);
}

#[test]
#[cfg(feature = "json")]
pub(super) fn raw_frame_spec_sidecar_round_trips_json() {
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
#[cfg(feature = "json")]
pub(super) fn raw_frame_load_uses_metadata_sidecar() {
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
#[cfg(feature = "json")]
pub(super) fn raw_frame_sidecar_load_rejects_invalid_json() {
    let base = std::env::temp_dir().join(format!("eidos-raw-bad-sidecar-{}", std::process::id()));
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
