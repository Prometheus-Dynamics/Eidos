//! Per-op work metrics (docs/op-metrics.md).
//!
//! ```text
//! op_metrics list
//! op_metrics perf   --ops ID,ID|all --sizes WxH,... [--min-ms 30] [--out FILE.csv]
//! op_metrics marked --op ID --size WxH
//! ```
//!
//! `perf` runs each case on this machine with its hardware counters (two
//! groups: memory, then branches) and the counting allocator, and writes one
//! CSV row per case and size, per iteration. `marked` runs one case once to
//! warm it, then region A (the setup alone: zero iterations) and region B
//! (the setup and one iteration) for the deterministic counters outside the
//! process (callgrind, `qemu_icount`), and prints the allocation difference
//! and the analytic floor.

use std::io::Write;
use std::time::Instant;

use eidos_benches::BenchFrameSize;
use eidos_benches::op_metrics::{OpCase, STANDARD_SIZES, op_cases, parse_size, region_a, region_b};
use eidos_benches::stage_metrics::perf_counters::{EventSet, HwCounters, HwSample, Metric};
use eidos_benches::stage_metrics::{CountingAlloc, alloc_totals};

#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn main() -> Res<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    eidos_benches::enable_fixture_cache();
    let value = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    match args.first().map(String::as_str) {
        Some("list") => {
            println!("id,input,output,floor_bytes_per_px,reads_per_px,writes_per_px");
            for case in op_cases() {
                println!(
                    "{},{},{},{},{},{}",
                    case.id,
                    case.input,
                    case.output,
                    u32::from(case.reads_per_px) + u32::from(case.writes_per_px),
                    case.reads_per_px,
                    case.writes_per_px
                );
            }
            Ok(())
        }
        Some("marked") => {
            let case = find(&value("--op").ok_or("--op ID")?)?;
            let size = parse_size(&value("--size").ok_or("--size WxH")?).ok_or("bad --size")?;
            marked(&case, size)
        }
        Some("perf") => {
            let ops = value("--ops").unwrap_or_else(|| "all".into());
            let cases: Vec<OpCase> = if ops == "all" {
                op_cases()
            } else {
                ops.split(',').map(find).collect::<Res<_>>()?
            };
            let sizes: Vec<BenchFrameSize> = match value("--sizes") {
                Some(text) => text
                    .split(',')
                    .map(|s| parse_size(s).ok_or("bad --sizes"))
                    .collect::<Result<_, _>>()?,
                None => STANDARD_SIZES.to_vec(),
            };
            let min_ms: f64 = value("--min-ms").map_or(Ok(30.0), |v| v.parse())?;
            let mut out: Box<dyn Write> = match value("--out") {
                Some(path) => Box::new(std::io::BufWriter::new(std::fs::File::create(path)?)),
                None => Box::new(std::io::stdout()),
            };
            writeln!(
                out,
                "build,id,input,output,width,height,iters,ns,instructions,cycles,l1d_fill_lines,dram_read_lines,branches,branch_misses,allocs,alloc_bytes,floor_bytes,status"
            )?;
            for case in &cases {
                for &size in &sizes {
                    let line = match perf(case, size, min_ms) {
                        Ok(row) => row,
                        Err(error) => format!(
                            "{},{},{},{},{},{},0,0,0,0,0,0,0,0,0,0,{},error: {}",
                            build_label(),
                            case.id,
                            case.input,
                            case.output,
                            size.width,
                            size.height,
                            case.floor_bytes(size),
                            error.to_string().replace([',', '\n'], ";")
                        ),
                    };
                    writeln!(out, "{line}")?;
                    out.flush()?;
                    eprintln!("{}", line.split(",status").next().unwrap_or(&line));
                }
            }
            Ok(())
        }
        _ => Err(
            "usage: op_metrics list | perf [--ops ...] [--sizes ...] | marked --op ID --size WxH"
                .into(),
        ),
    }
}

fn find(id: &str) -> Res<OpCase> {
    let id = id.trim().trim_start_matches("eidos.");
    op_cases()
        .into_iter()
        .find(|case| case.id == id)
        .ok_or_else(|| format!("no op case `{id}` (see `op_metrics list`)").into())
}

/// The build's backend features, as the CSV's `build` column.
fn build_label() -> String {
    let mut parts = vec![std::env::consts::ARCH];
    for (on, name) in [
        (cfg!(feature = "x86"), "x86"),
        (cfg!(feature = "neon"), "neon"),
        (cfg!(feature = "rvv"), "rvv"),
        (cfg!(feature = "simd"), "simd"),
    ] {
        if on {
            parts.push(name);
        }
    }
    if parts.len() == 1 {
        parts.push("scalar");
    }
    parts.join("+")
}

fn marked(case: &OpCase, size: BenchFrameSize) -> Res<()> {
    case.run(size, 1)?;
    let (mut ra, mut rb) = (Ok(0), Ok(0));
    let a0 = alloc_totals();
    region_a(&mut || ra = case.run(size, 1));
    let a1 = alloc_totals();
    region_b(&mut || rb = case.run(size, 2));
    let a2 = alloc_totals();
    ra?;
    rb?;
    // Region B minus region A: one steady-state iteration.
    let allocs = (a2.0 - a1.0) as i64 - (a1.0 - a0.0) as i64;
    let bytes = (a2.1 - a1.1) as i64 - (a1.1 - a0.1) as i64;
    println!(
        "OPM id={} build={} size={}x{} input={} output={} floor_bytes={} allocs={} alloc_bytes={}",
        case.id,
        build_label(),
        size.width,
        size.height,
        case.input,
        case.output,
        case.floor_bytes(size),
        allocs,
        bytes
    );
    Ok(())
}

/// Counts of a region pair: the region of `n + 1` iterations minus the
/// region of one, divided by `n`.
#[derive(Default)]
struct PerIter {
    ns: f64,
    hw: [f64; 9],
    allocs: f64,
    alloc_bytes: f64,
}

fn region_counts(
    case: &OpCase,
    size: BenchFrameSize,
    iters: u64,
    counters: &HwCounters,
) -> Res<(u128, HwSample, (u64, u64))> {
    let mut result = Ok(0);
    let a = alloc_totals();
    let s0 = counters.read();
    let t0 = Instant::now();
    region_b(&mut || result = case.run(size, iters));
    let ns = t0.elapsed().as_nanos();
    let s1 = counters.read();
    let b = alloc_totals();
    result?;
    let mut diff = HwSample::default();
    for (d, (x, y)) in diff.values.iter_mut().zip(s1.values.iter().zip(&s0.values)) {
        *d = x.saturating_sub(*y);
    }
    Ok((ns, diff, (b.0 - a.0, b.1 - a.1)))
}

fn per_iter(
    case: &OpCase,
    size: BenchFrameSize,
    n: u64,
    set: EventSet,
    into: &mut PerIter,
) -> Res<()> {
    let counters = HwCounters::open_set(set)?;
    // Best of three pairs by wall time: the host is shared.
    let mut best: Option<(f64, [f64; 9], f64, f64)> = None;
    for _ in 0..3 {
        let (ns1, s1, a1) = region_counts(case, size, 1, &counters)?;
        let (ns2, s2, a2) = region_counts(case, size, n + 1, &counters)?;
        let ns = (ns2 as f64 - ns1 as f64) / n as f64;
        let mut hw = [0f64; 9];
        for (i, h) in hw.iter_mut().enumerate() {
            *h = (s2.values[i] as f64 - s1.values[i] as f64) / n as f64;
        }
        let allocs = (a2.0 as f64 - a1.0 as f64) / n as f64;
        let bytes = (a2.1 as f64 - a1.1 as f64) / n as f64;
        if best.as_ref().is_none_or(|b| ns < b.0) {
            best = Some((ns, hw, allocs, bytes));
        }
    }
    let (ns, hw, allocs, bytes) = best.ok_or("no sample")?;
    if set == EventSet::Memory {
        into.ns = ns;
        into.allocs = allocs;
        into.alloc_bytes = bytes;
        for m in counters.metrics() {
            into.hw[*m as usize] = hw[*m as usize];
        }
    } else {
        for m in [Metric::Branches, Metric::BranchMisses] {
            into.hw[m as usize] = hw[m as usize];
        }
    }
    Ok(())
}

fn perf(case: &OpCase, size: BenchFrameSize, min_ms: f64) -> Res<String> {
    // Warm the case, then size the region so it runs at least `min_ms`.
    case.run(size, 1)?;
    let t = Instant::now();
    case.run(size, 2)?;
    let two = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    case.run(size, 1)?;
    let one = t.elapsed().as_secs_f64() * 1e3;
    let iter_ms = (two - one).max(0.01);
    let n = ((min_ms / iter_ms).ceil() as u64).clamp(2, 400);
    let mut p = PerIter::default();
    per_iter(case, size, n, EventSet::Memory, &mut p)?;
    per_iter(case, size, n, EventSet::Branches, &mut p)?;
    let h = |m: Metric| p.hw[m as usize];
    Ok(format!(
        "{},{},{},{},{},{},{},{:.0},{:.0},{:.0},{:.1},{:.1},{:.0},{:.0},{:.2},{:.0},{},ok",
        build_label(),
        case.id,
        case.input,
        case.output,
        size.width,
        size.height,
        n,
        p.ns,
        h(Metric::Instructions),
        h(Metric::Cycles),
        h(Metric::L1dFillLines),
        h(Metric::DramReadLines),
        h(Metric::Branches),
        h(Metric::BranchMisses),
        p.allocs,
        p.alloc_bytes,
        case.floor_bytes(size)
    ))
}
