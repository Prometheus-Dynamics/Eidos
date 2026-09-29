use super::*;

#[test]
fn scenario_names_include_required_dimensions() {
    let scenario = BenchScenario::new(
        "mask",
        "threshold",
        "bgr3",
        BenchFrameSize::HD,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );

    assert_eq!(scenario.name, "mask/threshold/bgr3/1280x720/padded/reused");
    assert_eq!(scenario.family, BenchPrimitiveFamily::Mask);
    assert_eq!(scenario.output_format, "bgr3");
    assert_eq!(scenario.roi_label(), "full-frame");
}

#[test]
fn bench_cache_mode_parses_cli_labels() {
    assert_eq!(
        BenchCacheMode::parse("default"),
        Some(BenchCacheMode::Default)
    );
    assert_eq!(
        BenchCacheMode::parse("warm-cache"),
        Some(BenchCacheMode::Warm)
    );
    assert_eq!(
        BenchCacheMode::parse("cache-cold"),
        Some(BenchCacheMode::Cold)
    );
    assert_eq!(BenchCacheMode::parse("unknown"), None);
}

#[test]
fn scratch_reuse_observation_exposes_growth_difference() {
    let observation = observe_scratch_reuse(4, |scratch| {
        scratch.named_bytes("tmp", BenchFrameSize::VGA.pixels());
    });

    assert_eq!(observation.iterations, 4);
    assert_eq!(observation.reused.growth_events, 1);
    assert_eq!(observation.one_shot_growth_events, 4);
    assert!(observation.reused.peak_capacity_bytes >= BenchFrameSize::VGA.pixels());
}

#[test]
fn histogram_benchmark_rows_report_retained_scratch() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let cases = [
        ("mask", "threshold_otsu", std::mem::size_of::<[u32; 256]>()),
        (
            "mask",
            "threshold_triangle",
            std::mem::size_of::<[u32; 256]>(),
        ),
        (
            "filter",
            "equalize_histogram",
            std::mem::size_of::<[u32; 256]>() + std::mem::size_of::<[u8; 256]>(),
        ),
    ];

    for (crate_name, operation, expected_scratch) in cases {
        let row = rows
            .iter()
            .find(|row| {
                row.crate_name == crate_name
                    && row.operation == operation
                    && row.input_format == FourCc::R8
            })
            .unwrap_or_else(|| panic!("missing {crate_name}::{operation} R8 support row"));
        let report = crate::support::run_support_row(row, size, 1).expect("support row");
        assert_eq!(
            report.measurement.scratch_high_water_bytes, expected_scratch,
            "{crate_name}::{operation} should report retained histogram scratch"
        );
    }

    let clahe = rows
        .iter()
        .find(|row| {
            row.crate_name == "filter" && row.operation == "clahe" && row.input_format == FourCc::R8
        })
        .expect("missing filter::clahe R8 support row");
    let report = crate::support::run_support_row(clahe, size, 1).expect("clahe support row");
    assert!(
        report.measurement.scratch_high_water_bytes
            >= std::mem::size_of::<[u32; 256]>() + std::mem::size_of::<[u8; 256]>(),
        "filter::clahe should report retained histogram/table scratch"
    );

    for operation in ["histogram_color", "measure_color_percentiles"] {
        let row = rows
            .iter()
            .find(|row| {
                row.crate_name == "color"
                    && row.operation == operation
                    && row.input_format == FourCc::BGR3
            })
            .unwrap_or_else(|| panic!("missing color::{operation} BGR3 support row"));
        let report = crate::support::run_support_row(row, size, 1).expect("color support row");
        assert_eq!(
            report.measurement.scratch_high_water_bytes,
            std::mem::size_of::<[[u32; 256]; 4]>(),
            "color::{operation} should report retained histogram scratch"
        );
    }
}

#[test]
fn neighborhood_benchmark_rows_report_row_ring_scratch() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 8,
    };
    let row_scratch_budget = size.width as usize * 4;

    for operation in ["filter_majority", "prune_sparse"] {
        let row = rows
            .iter()
            .find(|row| {
                row.crate_name == "mask"
                    && row.operation == operation
                    && row.input_format == FourCc::R8
            })
            .unwrap_or_else(|| panic!("missing mask::{operation} R8 support row"));
        let report = crate::support::run_support_row(row, size, 1).expect("mask support row");
        assert!(
            report.measurement.scratch_high_water_bytes <= row_scratch_budget,
            "mask::{operation} should stay on the radius-1 row-ring scratch path"
        );
    }
}

#[test]
fn cleanup_benchmark_rows_report_low_scratch_paths() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 8,
    };
    let row_scratch_budget = size.width as usize * 2;

    for (operation, max_scratch) in [
        ("remove_small_noise", size.pixels() * 8),
        ("remove_small_holes", row_scratch_budget),
    ] {
        let row = rows
            .iter()
            .find(|row| {
                row.crate_name == "mask"
                    && row.operation == operation
                    && row.input_format == FourCc::R8
            })
            .unwrap_or_else(|| panic!("missing mask::{operation} R8 support row"));
        let report = crate::support::run_support_row(row, size, 1).expect("mask support row");
        assert!(
            report.measurement.scratch_high_water_bytes <= max_scratch,
            "mask::{operation} should avoid full-frame component/background scratch"
        );
    }
}

#[test]
fn topology_benchmark_rows_report_low_scratch_paths() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 8,
    };
    let row_scratch_budget = size.width as usize * 2;

    for (operation, max_scratch) in [
        ("reconstruct_morphology", 0),
        ("connected_components", size.pixels() * 8),
        ("clear_border", row_scratch_budget),
    ] {
        let row = rows
            .iter()
            .find(|row| {
                row.crate_name == "mask"
                    && row.operation == operation
                    && row.input_format == FourCc::R8
            })
            .unwrap_or_else(|| panic!("missing mask::{operation} R8 support row"));
        let report = crate::support::run_support_row(row, size, 1).expect("mask support row");
        assert!(
            report.measurement.scratch_high_water_bytes <= max_scratch,
            "mask::{operation} should avoid full-frame topology scratch: {} > {max_scratch}",
            report.measurement.scratch_high_water_bytes
        );
    }
}

#[test]
fn gradient_gate_benchmark_row_reports_zero_scratch_path() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 8,
    };
    let row = rows
        .iter()
        .find(|row| {
            row.crate_name == "mask"
                && row.operation == "gate_by_gradient"
                && row.input_format == FourCc::R8
        })
        .expect("missing mask::gate_by_gradient R8 support row");
    let report = crate::support::run_support_row(row, size, 1).expect("mask support row");
    assert_eq!(
        report.measurement.scratch_high_water_bytes, 0,
        "mask::gate_by_gradient should stay on the in-place zero-scratch path"
    );
}

#[test]
fn morphology_benchmark_row_reports_row_ring_scratch() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 8,
    };
    // Eight rows (four guarded vertical rows and a four-row ring), each
    // padded to 64-byte alignment with up to 128 guard bytes.
    let row_scratch_budget = 8 * ((size.width as usize).next_multiple_of(64) + 128);
    let row = rows
        .iter()
        .find(|row| {
            row.crate_name == "mask"
                && row.operation == "morphology"
                && row.input_format == FourCc::R8
        })
        .expect("missing mask::morphology R8 support row");
    let report = crate::support::run_support_row(row, size, 1).expect("mask support row");
    assert!(
        report.measurement.scratch_high_water_bytes <= row_scratch_budget,
        "mask::morphology should stay on the row-ring scratch path"
    );
}

#[test]
fn deterministic_fixture_helper_builds_shared_inputs() {
    let frame = deterministic_frame_fixture(BenchFrameSize::VGA, FixtureFormat::Bgr3, 4)
        .build()
        .expect("fixture");

    assert_eq!(frame.meta().format.code, FixtureFormat::Bgr3.fourcc());
}

#[test]
fn motion_highlight_benchmark_is_named_separately_from_difference() {
    let difference = motion_frame_difference_scenario(
        "bgr3",
        BenchFrameSize::VGA,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );
    let highlight = motion_highlight_scenario(
        "bgr3",
        BenchFrameSize::VGA,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );

    assert_eq!(
        difference.name,
        "motion/frame_difference/bgr3/640x480/padded/reused"
    );
    assert_eq!(
        highlight.name,
        "motion/highlight/bgr3/640x480/padded/reused"
    );
}

#[test]
fn frame_luma_access_benchmark_covers_padded_stride() {
    let scenario = frame_luma_access_scenario(
        "nv12",
        BenchFrameSize::FHD,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );

    assert_eq!(
        scenario.name,
        "frame/luma_access/nv12/1920x1080/padded/reused"
    );
}

#[test]
fn frame_packed_pixel_access_benchmark_covers_packed_helpers() {
    let scenario = frame_packed_pixel_access_scenario(
        "rgba",
        BenchFrameSize::HD,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );

    assert_eq!(
        scenario.name,
        "frame/packed_pixel_access/rgba/1280x720/padded/reused"
    );
}
