use crate::{
    BenchFrameSize, BenchMeasurement, BenchReport, BenchReusePolicy, FixtureFormat,
    detect_hardware_info, deterministic_frame_fixture, mask_operation_scenario, selected_harness,
};
use eidos_core::{CvInstrumentedOp, CvMetricsLevel, EidosError, FrameLeaseCompat as _};
use eidos_mask::{ThresholdConfig, ThresholdLuma};
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetricsOverheadReport {
    pub metrics_off: BenchReport,
    pub metrics_on: BenchReport,
    pub overhead_elapsed_ns: u128,
    pub overhead_ns_per_iter: u128,
}

pub fn run_mask_threshold_luma_smoke(
    size: BenchFrameSize,
    iterations: u64,
    metrics_level: CvMetricsLevel,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let frame = deterministic_frame_fixture(size, FixtureFormat::R8, 0).build()?;
    let iterations = iterations.max(1);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let mut op =
        ThresholdLuma::new(ThresholdConfig { level: 128 }).with_metrics_level(metrics_level);
    let start = Instant::now();
    let mut checksum = 0u64;
    crate::case::counted(|| -> Result<(), EidosError> {
        for i in 0..iterations {
            let mask = op.apply_to_new(&frame, i)?;
            checksum = checksum.saturating_add(mask.as_frame().descriptor().width as u64);
        }
        Ok(())
    })?;
    black_box(checksum);
    let operation_elapsed_ns = start.elapsed().as_nanos();
    let metrics = (*op.metrics()).clone();
    let scratch_high_water_bytes = metrics.counters.scratch_high_water_bytes;

    Ok(BenchReport {
        harness: selected_harness(),
        scenario: mask_operation_scenario(
            "threshold_fixed",
            "r8",
            size,
            "tight",
            BenchReusePolicy::ReuseOperation,
        )
        .with_output_format("mask"),
        hardware: detect_hardware_info(),
        measurement: BenchMeasurement {
            iterations,
            setup_elapsed_ns,
            operation_elapsed_ns,
            elapsed_ns: setup_elapsed_ns.saturating_add(operation_elapsed_ns),
            scratch_high_water_bytes,
            retained_buffer_bytes: 0,
        },
        metrics_enabled: metrics_level != CvMetricsLevel::Off,
        operation_metrics: (metrics_level != CvMetricsLevel::Off).then_some(metrics),
    })
}

pub fn run_mask_threshold_luma_metrics_overhead_smoke(
    size: BenchFrameSize,
    iterations: u64,
) -> Result<MetricsOverheadReport, EidosError> {
    let metrics_off = run_mask_threshold_luma_smoke(size, iterations, CvMetricsLevel::Off)?;
    let metrics_on = run_mask_threshold_luma_smoke(size, iterations, CvMetricsLevel::Summary)?;
    let overhead_elapsed_ns = metrics_on
        .measurement
        .operation_elapsed_ns
        .saturating_sub(metrics_off.measurement.operation_elapsed_ns);
    let overhead_ns_per_iter = if metrics_on.measurement.iterations == 0 {
        0
    } else {
        overhead_elapsed_ns / metrics_on.measurement.iterations as u128
    };

    Ok(MetricsOverheadReport {
        metrics_off,
        metrics_on,
        overhead_elapsed_ns,
        overhead_ns_per_iter,
    })
}
