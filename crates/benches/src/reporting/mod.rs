use crate::{BenchReport, BenchmarkHarness, HardwareInfo, Regression};

pub fn selected_harness() -> BenchmarkHarness {
    BenchmarkHarness::CustomSmoke
}

pub fn detect_hardware_info() -> HardwareInfo {
    HardwareInfo {
        cpu_model: std::env::var("EIDOS_BENCH_CPU_MODEL").unwrap_or_else(|_| "unknown".to_string()),
        compiler_profile: std::env::var("PROFILE").unwrap_or_else(|_| "unknown".to_string()),
    }
}

pub fn detect_regression(
    baseline: &BenchReport,
    candidate: &BenchReport,
    threshold_percent: i64,
) -> Option<Regression> {
    if baseline.scenario.name != candidate.scenario.name {
        return None;
    }
    let base = baseline.measurement.ns_per_iter();
    if base == 0 {
        return None;
    }
    let cand = candidate.measurement.ns_per_iter();
    let percent = (((cand as i128 - base as i128) * 100) / base as i128) as i64;
    (percent > threshold_percent).then(|| Regression {
        scenario_name: baseline.scenario.name.clone(),
        baseline_ns_per_iter: base,
        candidate_ns_per_iter: cand,
        percent,
    })
}
