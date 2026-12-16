//! `--summary-json`: one JSON object per run for a CI controller. The
//! numbers are the ones the text report prints (same samples, same
//! percentile rule); this module only reads them. Fields are documented in
//! `docs/benchmark-bundle-schema.md`.

use std::{fs, io::Write, path::Path};

use serde_json::{Value, json};

use super::{Accuracy, Args, BoxResult, STAGES, Timings, percentile};

const SCHEMA_VERSION: u32 = 1;

/// `{n, p50, p90, p99, max, mean}` of ascending samples, `null` when empty.
pub(crate) fn timing_json(sorted: &[f64]) -> Value {
    if sorted.is_empty() {
        return Value::Null;
    }
    json!({
        "n": sorted.len(),
        "p50": percentile(sorted, 0.5),
        "p90": percentile(sorted, 0.9),
        "p99": percentile(sorted, 0.99),
        "max": sorted[sorted.len() - 1],
        "mean": sorted.iter().sum::<f64>() / sorted.len() as f64,
    })
}

/// Current frequency of cpu0 in kHz, when cpufreq is readable.
pub(crate) fn cpu_freq_khz() -> Option<u64> {
    fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq")
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// A name for the CPU from `/proc/cpuinfo`: the model name where the kernel
/// gives one (x86, some RISC-V and Arm kernels), else the board `Model` /
/// `Hardware` line, else the Arm implementer and part ids.
fn cpu_model() -> Option<String> {
    let text = fs::read_to_string("/proc/cpuinfo").ok()?;
    let field = |key: &str| {
        text.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            (name.trim() == key)
                .then(|| value.trim().to_owned())
                .filter(|value| !value.is_empty())
        })
    };
    for key in ["model name", "uarch", "Model", "Hardware", "cpu model"] {
        if let Some(value) = field(key) {
            return Some(value);
        }
    }
    let (implementer, part) = (field("CPU implementer")?, field("CPU part")?);
    Some(format!("arm implementer {implementer} part {part}"))
}

fn backends() -> Value {
    let features = [
        ("neon", cfg!(feature = "neon")),
        ("simd", cfg!(feature = "simd")),
        ("rvv", cfg!(feature = "rvv")),
        ("x86", cfg!(feature = "x86")),
        ("rayon", cfg!(feature = "rayon")),
    ];
    let mut object: serde_json::Map<String, Value> = features
        .iter()
        .map(|(name, on)| ((*name).to_owned(), Value::Bool(*on)))
        .collect();
    // No Eidos kernel feature: the portable build.
    object.insert(
        "scalar".to_owned(),
        Value::Bool(!features[..4].iter().any(|(_, on)| *on)),
    );
    Value::Object(object)
}

pub(crate) fn write(
    path: &Path,
    args: &Args,
    accuracy: &Accuracy,
    timings: &Timings,
    track: Vec<Value>,
    wall_s: f64,
    freq_start: Option<u64>,
) -> BoxResult<()> {
    let mut stages = serde_json::Map::new();
    for stage in STAGES {
        if let Some(values) = timings.stages.get(stage) {
            // `print_report` sorted them.
            stages.insert(stage.to_owned(), timing_json(values));
        }
    }
    let freq = |khz: Option<u64>| khz.map_or(Value::Null, Value::from);
    let freq_json = if freq_start.is_some() {
        json!({ "start_khz": freq(freq_start), "end_khz": freq(cpu_freq_khz()) })
    } else {
        Value::Null
    };
    let summary = json!({
        "schema": "eidos-aruco-video-staged-summary",
        "schema_version": SCHEMA_VERSION,
        "eidos_rev": option_env!("EIDOS_GIT_REV").unwrap_or("unknown"),
        "version": env!("CARGO_PKG_VERSION"),
        "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
        "target": { "arch": std::env::consts::ARCH, "os": std::env::consts::OS },
        "backends": backends(),
        "cpu_model": cpu_model(),
        "cpufreq": freq_json,
        "input": {
            "name": args.video.file_name().map(|n| n.to_string_lossy().into_owned()),
            "width": args.width,
            "height": args.height,
            "stride": args.stride,
            "frames": accuracy.frames,
            "runs": args.runs,
            "start": args.start,
        },
        "dictionary": format!("{:?}", args.dict),
        "mode": {
            "level": args.level,
            "cache": format!("{:?}", args.cache),
            "route": format!("{:?}", args.route),
            "corners": format!("{:?}", args.corners),
            "predecode": format!("{:?}", args.predecode),
            "weak_refine": args.weak_refine.is_some(),
            "stage_repeat": args.stage_repeat,
            "track": args.track.enabled,
            "full_every": args.track.full_every,
            "reference": args.reference.is_some(),
        },
        "wall_s": wall_s,
        "detections": accuracy.detections,
        "timing_ms": stages,
        "track": track,
    });
    let text = serde_json::to_string(&summary)?;
    if path == Path::new("-") {
        let mut out = std::io::stdout().lock();
        writeln!(out, "{text}")?;
        out.flush()?;
    } else {
        fs::write(path, text + "\n")?;
    }
    Ok(())
}
