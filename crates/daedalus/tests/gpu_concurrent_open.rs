//! Devices opened from many threads at once (`gpu` feature, an adapter).
//! Vulkan loader 1.4.341's `vkEnumeratePhysicalDevices` unloads drivers it
//! scanned earlier, which races another thread's device creation; Daedalus's
//! `select_backend` holds its driver lock around instance creation, adapter
//! enumeration and device requests, and `GpuDevice::open` is the only way
//! Eidos acquires a device. Eight threads open a device behind a barrier and
//! each runs a small kernel, for several rounds; every result must equal the
//! CPU's. Its own test binary, so nothing else in the process holds a device
//! first (no device is opened before the first round's threads). The GPU
//! lane runs it on lavapipe and radeon.

#![cfg(feature = "gpu")]
#![allow(clippy::print_stderr)] // the skip and the rounds are the output

use std::sync::{Arc, Barrier};
use std::thread;

use eidos_daedalus::gpu::{GpuDevice, GpuFast};
use eidos_features::{FastConfig, FastDetector, KeyPoint};
use eidos_frame::BorrowedLuma;

const THREADS: usize = 8;
const ROUNDS: usize = 4;
const SIDE: usize = 48;

fn image(seed: u32) -> Vec<u8> {
    (0..SIDE * SIDE)
        .map(|i| {
            let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ seed.wrapping_mul(0x85EB_CA77);
            h ^= h >> 15;
            h = h.wrapping_mul(0x2C1B_3C6D);
            h ^= h >> 12;
            (h & 0xFF) as u8
        })
        .collect()
}

fn corners(points: &[KeyPoint]) -> Vec<(f32, f32, f32)> {
    points.iter().map(|p| (p.x, p.y, p.response)).collect()
}

#[test]
fn devices_open_concurrently_and_compute() {
    let config = FastConfig::default();
    for round in 0..ROUNDS {
        let barrier = Arc::new(Barrier::new(THREADS));
        let workers: Vec<_> = (0..THREADS)
            .map(|t| {
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || -> Result<(), String> {
                    let grey = image((round * THREADS + t) as u32);
                    let luma = BorrowedLuma::tight_grey(&grey, SIDE, SIDE)
                        .map_err(|e| format!("{e:?}"))?;
                    let mut want = Vec::new();
                    FastDetector::new(config)
                        .detect(luma, &mut want)
                        .map_err(|e| format!("{e:?}"))?;
                    barrier.wait();
                    let device = GpuDevice::open().map_err(|e| format!("open: {e}"))?;
                    let mut fast = GpuFast::new(&device)?;
                    let mut got = Vec::new();
                    fast.detect(&device, luma, config, &mut got)?;
                    if corners(&got) != corners(&want) {
                        return Err(format!(
                            "round {round} thread {t}: {} corners, the CPU {}",
                            got.len(),
                            want.len()
                        ));
                    }
                    Ok(())
                })
            })
            .collect();
        let results: Vec<Result<(), String>> = workers
            .into_iter()
            .map(|w| w.join().expect("worker panicked"))
            .collect();
        // No adapter at all: every open fails alike on the first round.
        if round == 0
            && results
                .iter()
                .all(|r| r.as_ref().is_err_and(|e| e.starts_with("open: no ")))
        {
            eprintln!("gpu concurrent open skipped: no adapter");
            return;
        }
        for result in results {
            result.unwrap_or_else(|e| panic!("{e}"));
        }
    }
    eprintln!("gpu concurrent open: {ROUNDS} rounds of {THREADS} threads ok");
}
