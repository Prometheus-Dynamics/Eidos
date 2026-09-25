use super::*;

fn test_frame(fourcc: FourCc) -> FrameLease {
    let resolution = Resolution::new(2, 1).expect("resolution");
    let format = MediaFormat::new(
        fourcc,
        resolution,
        fourcc
            .info()
            .default_color_space
            .unwrap_or(ColorSpace::Unknown),
    );
    let layout = plane_layout_with_stride(resolution.width, resolution.height, 2);
    let pool = BufferPool::with_limits(1, layout.len.max(1), 1);
    FrameLease::single_plane(FrameMeta::new(format, 0), pool.lease(), layout.len, 2)
}

#[test]
fn wrapper_conversion_moves_frame_without_copying_storage() {
    let frame = test_frame(FourCc::R8);
    let ptr = frame.planes().pop().expect("plane").data().as_ptr();

    let mask = MaskFrame::try_from_frame(frame).expect("mask");
    let frame = mask.into_frame();

    assert_eq!(frame.planes().pop().expect("plane").data().as_ptr(), ptr);
}

#[test]
fn normalized_values_clamp_and_reject_non_finite_inputs() {
    assert_eq!(NormalizedValue::new(-0.25), Some(NormalizedValue::MIN));
    assert_eq!(NormalizedValue::new(1.25), Some(NormalizedValue::MAX));
    assert!(NormalizedValue::new(f32::NAN).is_none());
}

#[test]
fn high_bit_depth_values_and_allocation_requests_are_contract_types() {
    assert_eq!(HighBitDepthValue::Luma16(1024).channels(), 1);
    assert_eq!(HighBitDepthValue::DepthF32(0.5).channels(), 1);
    assert_eq!(HighBitDepthValue::Rgb16 { r: 1, g: 2, b: 3 }.channels(), 3);
    assert_eq!(HighBitDepthValue::Bgr16 { b: 1, g: 2, r: 3 }.channels(), 3);

    let err = EidosError::from(AllocationRequest {
        owner: "eidos-mask".to_string(),
        name: "labels".to_string(),
        element_type: "u32".to_string(),
        elements: 32,
        bytes: 128,
    });
    assert!(matches!(
        err,
        EidosError::AllocationFailed {
            owner,
            name,
            element_type,
            elements: 32,
            bytes: 128,
        } if owner == "eidos-mask" && name == "labels" && element_type == "u32"
    ));
}

#[test]
fn operation_context_builds_stable_labels() {
    let context = OperationContext::new("eidos-mask", "threshold").with_stage("prepare");
    assert_eq!(context.label(), "eidos-mask::threshold::prepare");
}

#[test]
fn x86_feature_set_reports_backend_labels() {
    let none = X86FeatureSet::default();
    assert_eq!(none.backend_label(X86Feature::Sse2), "scalar");
    assert_eq!(none.strongest_label(), "scalar");

    let ssse3 = X86FeatureSet {
        sse2: true,
        ssse3: true,
        sse41: false,
        avx2: false,
    };
    assert!(ssse3.supports(X86Feature::Sse2));
    assert!(ssse3.supports(X86Feature::Ssse3));
    assert_eq!(ssse3.backend_label(X86Feature::Ssse3), "x86-ssse3");
    assert_eq!(
        ssse3.backend_label_with_fallback(X86Feature::Avx2, X86Feature::Sse2),
        "x86-sse2"
    );

    let sse41_without_ssse3 = X86FeatureSet {
        sse2: true,
        ssse3: false,
        sse41: true,
        avx2: false,
    };
    assert!(!sse41_without_ssse3.supports(X86Feature::Sse41));

    let detected = detected_x86_features();
    assert!(matches!(
        detected.strongest_label(),
        "scalar" | "x86-sse2" | "x86-ssse3" | "x86-sse4.1" | "x86-avx2"
    ));
}

#[test]
fn neon_feature_set_reports_backend_labels() {
    let none = NeonFeatureSet::default();
    assert_eq!(none.backend_label(NeonFeature::Neon), "scalar");
    assert_eq!(none.strongest_label(), "scalar");

    let neon = NeonFeatureSet { neon: true };
    assert!(neon.supports(NeonFeature::Neon));
    assert_eq!(neon.backend_label(NeonFeature::Neon), "neon");
    assert_eq!(neon.strongest_label(), "neon");

    let detected = detected_neon_features();
    assert!(matches!(detected.strongest_label(), "scalar" | "neon"));
}

#[test]
fn cv_metrics_global_defaults_and_state_are_compact() {
    set_global_metrics_level(CvMetricsLevel::Summary);
    set_global_path_policy(CvPathPolicy::RequireNative);

    let mut state = CvMetricsState::new(CvOperationId::MaskThresholdLuma);
    assert_eq!(state.level(), CvMetricsLevel::Summary);
    assert_eq!(state.path_policy(), CvPathPolicy::RequireNative);

    let timer = state.begin(
        FourCc::R8,
        FourCc::R8,
        CvDimensions {
            width: 4,
            height: 2,
        },
        None,
    );
    state.select_path(CvPathKind::Native);
    state.select_backend(CvBackendKind::ScalarSpecialized);
    state.record_pixels(8, 8);
    state.record_io_bytes(16, 8);
    state.record_pair_input_bytes(4, 8);
    state.record_model_bytes(2);
    state.record_model_footprint_bytes(32);
    state.record_output_items(3);
    state.record_hierarchy_nodes(2);
    state.record_points_emitted(9);
    state.record_border_tracing(4, 11);
    state.record_queue_activity(5, 4);
    state.record_iteration_activity(7, 12, 6, 5);
    state.record_stage_timing(1, 10);
    state.finish(timer);

    let metrics = state.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::MaskThresholdLuma);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.selected_backend, CvBackendKind::ScalarSpecialized);
    assert_eq!(metrics.counters.input_pixels_read, 8);
    assert_eq!(metrics.counters.input_bytes_read, 24);
    assert_eq!(metrics.counters.previous_input_bytes_read, 4);
    assert_eq!(metrics.counters.model_bytes_read, 2);
    assert_eq!(metrics.counters.model_footprint_bytes, 32);
    assert_eq!(metrics.counters.output_bytes_written, 8);
    assert_eq!(metrics.counters.output_items, 3);
    assert_eq!(metrics.counters.hierarchy_nodes, 2);
    assert_eq!(metrics.counters.points_emitted, 9);
    assert_eq!(metrics.counters.borders_followed, 4);
    assert_eq!(metrics.counters.border_pixels_visited, 11);
    assert_eq!(metrics.counters.queue_pushes, 5);
    assert_eq!(metrics.counters.queue_pops, 4);
    assert_eq!(metrics.counters.iterations, 7);
    assert_eq!(metrics.counters.active_pixels, 12);
    assert_eq!(metrics.counters.skipped_rows, 6);
    assert_eq!(metrics.counters.changed_pixels, 5);
    assert!(metrics.stage_timings.is_empty());
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(metrics.events[1].kind, CvEventKind::SelectedBackend);

    state.set_level(CvMetricsLevel::Detailed);
    let timer = state.begin(
        FourCc::R8,
        FourCc::R8,
        CvDimensions {
            width: 4,
            height: 2,
        },
        None,
    );
    state.record_stage_timing(7, 100);
    state.finish(timer);
    assert_eq!(
        state.metrics().stage_timings,
        vec![CvStageTiming {
            stage_id: 7,
            elapsed_ns: 100
        }]
    );

    state.record_borrowed_output();
    assert_eq!(state.metrics().output_storage, CvOutputStorage::Borrowed);
    state.record_allocated_output(64);
    assert_eq!(state.metrics().output_storage, CvOutputStorage::Allocated);
    assert_eq!(state.metrics().counters.output_allocations, 1);
    assert_eq!(state.metrics().counters.output_bytes_allocated, 64);

    set_global_metrics_level(CvMetricsLevel::Off);
    set_global_path_policy(CvPathPolicy::Auto);
}

#[test]
fn cv_path_declaration_finds_format_pair_without_running_operation() {
    const PATHS: &[CvPathDeclaration] = &[
        CvPathDeclaration::new(
            CvOperationId::MaskThresholdLuma,
            CvPathKind::Native,
            FourCc::R8,
            FourCc::R8,
            1,
            1,
        ),
        CvPathDeclaration::new(
            CvOperationId::MaskThresholdLuma,
            CvPathKind::DerivedLuma,
            FourCc::BGR3,
            FourCc::R8,
            3,
            1,
        ),
    ];

    let path = cv_path_declaration(PATHS, FourCc::BGR3, FourCc::R8).expect("path");
    assert_eq!(path.path_kind, CvPathKind::DerivedLuma);
    assert_eq!(path.io_shape.input_reads_per_pixel, 3);
    assert!(cv_path_declaration(PATHS, FourCc::NV12, FourCc::R8).is_none());
}

#[test]
#[cfg(feature = "labels")]
fn cv_observability_labels_are_feature_gated() {
    assert_eq!(CvOperationId::FilterBoxBlur.label(), "filter.box_blur");
    assert_eq!(CvPathKind::DerivedLuma.label(), "derived_luma");
    assert_eq!(CvBackendKind::X86Avx2.label(), "x86-avx2");
    assert_eq!(CvBackendKind::Neon.label(), "neon");
    assert_eq!(CvBackendKind::PortableSimd.label(), "portable-simd");
    assert_eq!(CvParallelismKind::Rayon.label(), "rayon");
    assert_eq!(CvEventKind::ReusedScratch.label(), "reused_scratch");
    assert_eq!(CvOutputStorage::Allocated.label(), "allocated");
}

#[test]
#[cfg(feature = "serde")]
fn cv_observability_serde_uses_compact_numeric_ids() {
    let metrics = CvOperationMetrics {
        operation_id: CvOperationId::MaskThresholdLuma,
        selected_path: CvPathKind::Native,
        selected_backend: CvBackendKind::X86Sse2,
        selected_parallelism: CvParallelismKind::Rayon,
        worker_threads: 4,
        input_format: Some(FourCc::R8),
        output_format: Some(FourCc::R8),
        dimensions: Some(CvDimensions {
            width: 4,
            height: 2,
        }),
        roi_dimensions: None,
        elapsed_ns: Some(100),
        output_storage: CvOutputStorage::Allocated,
        counters: CvOperationCounters {
            input_pixels_read: 8,
            output_pixels_written: 8,
            input_bytes_read: 8,
            output_bytes_written: 8,
            output_bytes_allocated: 8,
            output_allocations: 1,
            ..CvOperationCounters::default()
        },
        stage_timings: vec![CvStageTiming {
            stage_id: 1,
            elapsed_ns: 10,
        }],
        events: vec![CvEvent {
            kind: CvEventKind::SelectedNativePath,
            a: 0,
            b: 0,
        }],
    };

    let encoded = serde_json::to_string(&metrics).expect("encode metrics");
    assert!(encoded.contains("\"operation_id\":1000"));
    assert!(encoded.contains("\"selected_path\":1"));
    assert!(encoded.contains("\"selected_backend\":3"));
    assert!(encoded.contains("\"selected_parallelism\":2"));
    assert!(encoded.contains("\"worker_threads\":4"));
    assert!(encoded.contains("\"output_storage\":2"));
    assert!(encoded.contains("\"kind\":1"));
    assert!(!encoded.contains("MaskThresholdLuma"));

    let decoded: CvOperationMetrics = serde_json::from_str(&encoded).expect("decode metrics");
    assert_eq!(decoded, metrics);

    let mut legacy = serde_json::to_value(&metrics).expect("legacy value");
    let object = legacy.as_object_mut().expect("metrics object");
    object.remove("selected_parallelism");
    object.remove("worker_threads");
    let decoded: CvOperationMetrics = serde_json::from_value(legacy).expect("legacy metrics");
    assert_eq!(decoded.selected_parallelism, CvParallelismKind::Unknown);
    assert_eq!(decoded.worker_threads, 0);
}

#[test]
fn allocation_request_reports_checked_byte_count() {
    let request = AllocationRequest::new("eidos-scratch", "labels", "u32", 32, 4).expect("request");
    assert_eq!(request.bytes, 128);
    assert!(matches!(
        EidosError::from(request),
        EidosError::AllocationFailed { bytes: 128, .. }
    ));
}

#[test]
fn wrapper_constructor_rejects_wrong_role_format() {
    let frame = test_frame(FourCc::RGBA);

    let err = match MaskFrame::try_from_frame(frame) {
        Ok(_) => panic!("RGBA is not a mask"),
        Err(err) => err,
    };

    assert!(matches!(
        err,
        EidosError::InvalidRasterRole {
            role: RasterRole::Mask,
            fourcc: FourCc::RGBA
        }
    ));
}

#[test]
fn error_formatting_is_specific() {
    let err = EidosError::UnsupportedFormat {
        fourcc: FourCc::RGBA,
    };

    assert_eq!(err.to_string(), "unsupported frame format: RGBA");
}
