//! GPU probe (M0): what one GPU costs the vision core, per adapter.
//!
//! Measures, on the adapter Daedalus's wgpu backend picks (the engine's
//! device: the best hardware adapter; `VK_DRIVER_FILES` restricts the Vulkan
//! loader to one driver, e.g. `/usr/share/vulkan/icd.d/lvp_icd.x86_64.json`):
//! - dispatch latency: a one-workgroup kernel submitted and waited for;
//! - upload: a 1280x800 grey frame written and its submission waited for;
//! - readback: the frame's bytes copied to a mapped buffer, the latency and
//!   the CPU time of the non-blocking path (map request, polls, copy out);
//! - the whole round trip of `gpu.invert` (upload, invert, readback).
//!
//! Prints one line per measurement: median, p90 and max in microseconds over
//! `--runs` (200 by default), after 20 warm-up runs.
//!
//! Run: gpu_probe [--runs N] [--width W --height H]

use std::time::{Duration, Instant};

use eidos_daedalus::gpu::{GpuDevice, GpuInvert, ReadState, Readback};

fn stats(name: &str, samples: Vec<f64>) {
    stats_in(name, samples, "us");
}

fn stats_in(name: &str, mut samples: Vec<f64>, unit: &str) {
    samples.sort_by(f64::total_cmp);
    let at = |q: f64| samples[((samples.len() - 1) as f64 * q).round() as usize];
    println!(
        "{name:<34} median {:>9.1} {unit}  p90 {:>9.1} {unit}  max {:>9.1} {unit}",
        at(0.5),
        at(0.9),
        samples[samples.len() - 1]
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1).cloned())
    };
    let runs: usize = flag("--runs").map_or(200, |v| v.parse().expect("--runs"));
    let width: usize = flag("--width").map_or(1280, |v| v.parse().expect("--width"));
    let height: usize = flag("--height").map_or(800, |v| v.parse().expect("--height"));
    let gpu = match GpuDevice::open() {
        Ok(gpu) => gpu,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    println!(
        "adapter: {} ({:?}, {:?}, driver {} {})",
        gpu.info.name,
        gpu.info.backend,
        gpu.info.device_type,
        gpu.info.driver,
        gpu.info.driver_info
    );
    let len = width * height;
    let frame: Vec<u8> = (0..len).map(|i| (i * 7 + i / width) as u8).collect();
    let mut kernel = GpuInvert::new(&gpu, len).expect("kernel");
    let warm = 20;

    // Dispatch latency: one workgroup, submitted and waited for.
    let mut samples = Vec::new();
    for i in 0..warm + runs {
        let t = Instant::now();
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        kernel.record_noop(&mut encoder);
        gpu.queue.submit([encoder.finish()]);
        gpu.wait_idle();
        if i >= warm {
            samples.push(t.elapsed().as_secs_f64() * 1e6);
        }
    }
    stats("dispatch (noop, submit+wait)", samples);

    // Upload: write_buffer of the frame, submitted and waited for.
    let mut samples = Vec::new();
    for i in 0..warm + runs {
        let t = Instant::now();
        kernel.upload(&gpu, &frame);
        gpu.queue.submit([]);
        gpu.wait_idle();
        if i >= warm {
            samples.push(t.elapsed().as_secs_f64() * 1e6);
        }
    }
    stats(&format!("upload {width}x{height} u8 (+wait)"), samples);

    // Readback: the frame's bytes read back (`GpuStorage::start_read`, one
    // reused staging buffer). Latency with a blocking wait; then the
    // non-blocking path's CPU time (start, polls every 50 us, copy out), and
    // its latency at that poll rate.
    let mut readback = Readback::new();
    let mut latency = Vec::new();
    for i in 0..warm + runs {
        let t = Instant::now();
        readback.start(kernel.source(), len).expect("start_read");
        readback.wait();
        readback.take();
        if i >= warm {
            latency.push(t.elapsed().as_secs_f64() * 1e6);
        }
    }
    stats("readback (blocking, +copy out)", latency);
    let (mut cpu, mut lat, mut polls) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..warm + runs {
        let start = Instant::now();
        let mut spent = Duration::ZERO;
        let t = Instant::now();
        readback.start(kernel.source(), len).expect("start_read");
        spent += t.elapsed();
        let mut n = 0;
        loop {
            let t = Instant::now();
            let state = readback.poll();
            n += 1;
            spent += t.elapsed();
            if state == ReadState::Ready {
                readback.take();
                break;
            }
            std::thread::sleep(Duration::from_micros(50));
        }
        if i >= warm {
            cpu.push(spent.as_secs_f64() * 1e6);
            lat.push(start.elapsed().as_secs_f64() * 1e6);
            polls.push(f64::from(n));
        }
    }
    stats("readback non-blocking: CPU time", cpu);
    stats("readback non-blocking: latency", lat);
    stats_in("readback non-blocking: polls", polls, "  ");
    assert_eq!(
        readback.bytes(),
        &frame[..],
        "readback bytes differ from the upload"
    );

    // gpu.invert's round trip: upload, invert, readback (blocking wait).
    let mut samples = Vec::new();
    let mut inverted = Vec::new();
    for i in 0..warm + runs {
        let t = Instant::now();
        kernel.submit(&gpu, &frame).expect("submit");
        kernel.readback_mut().wait();
        assert!(kernel.try_finish(&mut inverted));
        if i >= warm {
            samples.push(t.elapsed().as_secs_f64() * 1e6);
        }
    }
    stats("invert round trip (up+run+down)", samples);
    assert!(inverted.iter().zip(&frame).all(|(&a, &b)| a == 255 - b));
    // The same on the CPU, for scale.
    let mut samples = Vec::new();
    for i in 0..warm + runs {
        let t = Instant::now();
        let cpu_out: Vec<u8> = frame.iter().map(|&p| 255 - p).collect();
        std::hint::black_box(&cpu_out);
        if i >= warm {
            samples.push(t.elapsed().as_secs_f64() * 1e6);
        }
    }
    stats("invert on the CPU (scalar)", samples);
}
