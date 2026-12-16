use crate::{
    BenchFrameSize, BenchMeasurement, BenchReport, BenchReusePolicy, FixtureFormat,
    detect_hardware_info, deterministic_frame_fixture, sampling_aruco_quad_scenario,
    sampling_luma_scenario, selected_harness,
};
use eidos_core::EidosError;
use eidos_frame::{LumaPolicy, luma_source};
use eidos_sampling::{
    BorderMode, SamplePoint, SampleQuad, SampleSize, extract_quad_luma_patch, sample_luma_bilinear,
};
use std::hint::black_box;
use std::time::Instant;

pub fn run_sampling_luma_bilinear_smoke(
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let frame = deterministic_frame_fixture(size, FixtureFormat::R8, 0).build()?;
    let source = luma_source(&frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let source_size = SampleSize {
        width: rows.width(),
        height: rows.len(),
    };
    let iterations = iterations.max(1);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    crate::case::counted(|| -> Result<(), EidosError> {
        for i in 0..iterations {
            let x = (i as usize % source_size.width.saturating_sub(1).max(1)) as f32 + 0.25;
            let y = (i as usize % source_size.height.saturating_sub(1).max(1)) as f32 + 0.75;
            checksum = checksum.saturating_add(sample_luma_bilinear(
                BorderMode::Clamp,
                &rows,
                source_size.width,
                source_size.height,
                x,
                y,
            )? as u64);
        }
        Ok(())
    })?;
    black_box(checksum);
    let operation_elapsed_ns = start.elapsed().as_nanos();
    Ok(BenchReport {
        harness: selected_harness(),
        scenario: sampling_luma_scenario(
            "luma_bilinear",
            "r8",
            size,
            "tight",
            BenchReusePolicy::ReuseOperation,
        ),
        hardware: detect_hardware_info(),
        measurement: BenchMeasurement {
            iterations,
            setup_elapsed_ns,
            operation_elapsed_ns,
            elapsed_ns: setup_elapsed_ns.saturating_add(operation_elapsed_ns),
            scratch_high_water_bytes: 0,
            retained_buffer_bytes: 0,
        },
        metrics_enabled: false,
        operation_metrics: None,
    })
}

pub fn run_sampling_aruco_quad_patch_smoke(
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let frame = deterministic_frame_fixture(size, FixtureFormat::R8, 4).build()?;
    let source = luma_source(&frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let source_size = SampleSize {
        width: rows.width(),
        height: rows.len(),
    };
    let patch_size = SampleSize {
        width: 4,
        height: 4,
    };
    let quad = SampleQuad {
        corners: [
            SamplePoint { x: 0.0, y: 0.0 },
            SamplePoint {
                x: (source_size.width.saturating_sub(1)) as f32,
                y: 0.0,
            },
            SamplePoint {
                x: (source_size.width.saturating_sub(1)) as f32,
                y: (source_size.height.saturating_sub(1)) as f32,
            },
            SamplePoint {
                x: 0.0,
                y: (source_size.height.saturating_sub(1)) as f32,
            },
        ],
    };
    let iterations = iterations.max(1);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    crate::case::counted(|| -> Result<(), EidosError> {
        for _ in 0..iterations {
            let patch =
                extract_quad_luma_patch(BorderMode::Clamp, &rows, source_size, quad, patch_size)?;
            checksum =
                checksum.saturating_add(patch.pixels.iter().map(|value| *value as u64).sum());
        }
        Ok(())
    })?;
    black_box(checksum);
    let operation_elapsed_ns = start.elapsed().as_nanos();
    Ok(BenchReport {
        harness: selected_harness(),
        scenario: sampling_aruco_quad_scenario(size, "padded", BenchReusePolicy::ReuseOperation),
        hardware: detect_hardware_info(),
        measurement: BenchMeasurement {
            iterations,
            setup_elapsed_ns,
            operation_elapsed_ns,
            elapsed_ns: setup_elapsed_ns.saturating_add(operation_elapsed_ns),
            scratch_high_water_bytes: 0,
            retained_buffer_bytes: 0,
        },
        metrics_enabled: false,
        operation_metrics: None,
    })
}
