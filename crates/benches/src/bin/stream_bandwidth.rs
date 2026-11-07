//! One core's DRAM bandwidth, the reference the per-stage GB/s of the
//! stage metrics are read against (`docs/stage-metrics.md`).
//!
//! ```text
//! stream_bandwidth [--mib 128] [--reps 10]
//! ```
//!
//! On buffers far larger than the last-level cache (`--mib` each, 128 MiB
//! by default), single-threaded, plain stores (no non-temporal hints, as
//! the pipelines write):
//!
//! - `copy`: `dst.copy_from_slice(src)`, counted as STREAM counts it, 2
//!   bytes per byte copied (read + write; the write-allocate read of `dst`
//!   is not counted);
//! - `read`: a sum of `src` as `u64` words (1 byte per byte);
//! - `write`: `dst.fill(byte)` (1 byte per byte).
//!
//! Prints the best and the median of `--reps` passes, GB/s (1e9 bytes).
#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::hint::black_box;
use std::time::Instant;

fn main() {
    let (mut mib, mut reps) = (128usize, 10usize);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next().and_then(|v| v.parse().ok());
        match (arg.as_str(), value) {
            ("--mib", Some(v)) => mib = v,
            ("--reps", Some(v)) => reps = v,
            _ => {
                eprintln!("usage: stream_bandwidth [--mib 128] [--reps 10]");
                std::process::exit(2);
            }
        }
    }
    let len = mib << 20;
    let words = len / 8;
    let mut src = vec![0u64; words];
    for (i, w) in src.iter_mut().enumerate() {
        *w = i as u64;
    }
    let mut dst = vec![1u64; words];
    let mut runs: [(&str, f64, Vec<f64>); 3] = [
        ("copy", 2.0, Vec::new()),
        ("read", 1.0, Vec::new()),
        ("write", 1.0, Vec::new()),
    ];
    for rep in 0..reps {
        for (name, factor, times) in &mut runs {
            let t = Instant::now();
            match *name {
                "copy" => dst.copy_from_slice(black_box(&src)),
                "read" => {
                    let sum = src.iter().fold(0u64, |a, &w| a.wrapping_add(w));
                    black_box(sum);
                }
                _ => dst.fill(black_box(rep as u64)),
            }
            black_box(&mut dst);
            let s = t.elapsed().as_secs_f64();
            times.push(*factor * len as f64 / s / 1e9);
        }
    }
    println!(
        "stream_bandwidth {} MiB x {reps}, one thread, {}",
        mib,
        std::env::consts::ARCH
    );
    for (name, _, gbs) in &mut runs {
        gbs.sort_by(|a, b| b.total_cmp(a));
        println!(
            "{name:<6} best {:.2} GB/s  median {:.2} GB/s",
            gbs[0],
            gbs[gbs.len() / 2]
        );
    }
}
