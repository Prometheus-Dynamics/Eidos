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
//!
//! `--mode audit` measures instead what the GPU dense path's resources and
//! copies cost on this device (the allocation and copy audit,
//! `docs/gpu-dense-log.md`), each over sizes of 1 to 32 MiB:
//! - `alloc`: a buffer made (`GpuStorage::new`, `new_uninit`,
//!   `new_host_mapped`, `new_host_cached`) or a texture (`GpuTexture::new`),
//!   with the allocator blocks it added, then its first use (a whole-buffer
//!   copy, which runs wgpu's zero-fill of a fresh `new` buffer first, or a
//!   one-texel write, which clears a fresh texture), each waited for;
//! - `readback`: a GPU buffer's bytes read on the CPU through a staging copy
//!   and a map (`start_read`), and straight from a host-mapped or
//!   host-cached buffer (`read_mapped`);
//! - `upload`: `queue.write_buffer` (staging, then a GPU copy) against
//!   `write_mapped`;
//! - `bandwidth`: a fragment pass reading one texel of an rgba8 or rgba32uint
//!   texture and writing one (GPU time, bytes read and written per second);
//! - `alu`: a fragment pass of `--alu-iters` integer multiply-adds and xors
//!   per texel (GPU time, operations per second).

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
    // Once per device, outside any real-time path: the dense node's fastest
    // bit-identical variant, stored in `--cache DIR` for the node to read.
    if flag("--mode").as_deref() == Some("dense-variants") {
        // The engine's pipeline cache directory: the kernels compiled here
        // stay for the node, and the choice lands beside them.
        let cache = flag("--cache").map(|dir| {
            let cache = daedalus::gpu::GpuPipelineCache::open(&gpu.context, dir).expect("cache");
            cache.install();
            cache
        });
        let cal = eidos_calibration::CameraCalibration {
            intrinsics: eidos_calibration::CameraIntrinsics {
                fx: width as f64,
                fy: width as f64,
                cx: width as f64 / 2.0,
                cy: height as f64 / 2.0,
                skew: 0.0,
            },
            distortion: eidos_calibration::DistortionCoefficients::default(),
            undistort_iters: 8,
            lens_model: eidos_calibration::LensModel::Pinhole,
        };
        let mapper = eidos_daedalus::dense::DenseMapper::new(
            eidos_daedalus::dense::DenseConfig::default(),
            &cal,
            width,
            height,
        )
        .expect("mapper");
        let t = Instant::now();
        let (variant, agreed) = eidos_daedalus::gpu::probe::choose_variant(
            &gpu,
            cache.as_ref().map(|c| c.path()),
            &mapper.sweep_config(),
            (width >> 2, height >> 2),
        )
        .expect("variants");
        if let Some(cache) = &cache {
            cache.save().expect("save the pipeline cache");
        }
        println!(
            "dense variant {variant:?}: repeats {} in {:.1} s",
            if agreed {
                "agree, stored if --cache"
            } else {
                "disagree, not stored"
            },
            t.elapsed().as_secs_f64()
        );
        return;
    }
    if flag("--mode").as_deref() == Some("audit") {
        let iters: u32 = flag("--alu-iters").map_or(256, |v| v.parse().expect("--alu-iters"));
        audit(&gpu, runs.min(20), iters);
        return;
    }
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

use daedalus::gpu::{FragmentPass, GpuStorage, GpuTexture, GpuTimer, wgpu};

const MIB: u64 = 1 << 20;

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}

fn blocks(gpu: &GpuDevice) -> (usize, u64) {
    gpu.device
        .generate_allocator_report()
        .map_or((0, 0), |r| (r.blocks.len(), r.total_reserved_bytes))
}

fn median_of(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// One whole-buffer copy of `src` into `dst`, waited for.
fn copy_wait(gpu: &GpuDevice, src: &wgpu::Buffer, dst: &wgpu::Buffer, size: u64) {
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(src, 0, dst, 0, size);
    gpu.queue.submit([encoder.finish()]);
    gpu.wait_idle();
}

fn audit(gpu: &GpuDevice, runs: usize, iters: u32) {
    let ctx = &gpu.context;
    let sizes = [MIB, 4 * MIB, 16 * MIB, 32 * MIB];
    let sink = GpuStorage::new(ctx, 32 * MIB, Some("audit.sink")).expect("sink");
    copy_wait(gpu, sink.buffer(), sink.buffer(), 4);
    gpu.wait_idle();
    // Allocation: create, then first use.
    type Make =
        fn(&daedalus::gpu::GpuContextHandle, u64) -> Result<GpuStorage, daedalus::gpu::GpuError>;
    let kinds: [(&str, Make); 4] = [
        ("new", |c, n| GpuStorage::new(c, n, Some("audit.new"))),
        ("new_uninit", |c, n| {
            GpuStorage::new_uninit(c, n, Some("audit.uninit"))
        }),
        ("new_host_mapped", |c, n| {
            GpuStorage::new_host_mapped(c, n, Some("audit.mapped"))
        }),
        ("new_host_cached", |c, n| {
            GpuStorage::new_host_cached(c, n, Some("audit.cached"))
        }),
    ];
    for (name, make) in kinds {
        for &size in &sizes {
            let (mut create, mut first, mut added) = (Vec::new(), Vec::new(), 0u64);
            let mut kept = Vec::new();
            for _ in 0..runs {
                let (_, r0) = blocks(gpu);
                let t = Instant::now();
                let b = match make(ctx, size) {
                    Ok(b) => b,
                    Err(e) => {
                        println!("alloc {name} {} MiB: {e}", size / MIB);
                        break;
                    }
                };
                create.push(ms(t));
                added += blocks(gpu).1.saturating_sub(r0);
                let t = Instant::now();
                copy_wait(gpu, b.buffer(), sink.buffer(), size);
                first.push(ms(t));
                // Kept alive so the next one cannot reuse its memory.
                kept.push(b);
            }
            if create.is_empty() {
                continue;
            }
            let t = Instant::now();
            copy_wait(gpu, kept[0].buffer(), sink.buffer(), size);
            let again = ms(t);
            println!(
                "alloc {name:<16} {:>2} MiB: create {:.3} ms, first use {:.3} ms, later use {:.3} ms, allocator +{:.1} MiB per buffer",
                size / MIB,
                median_of(create),
                median_of(first),
                again,
                added as f64 / runs as f64 / MIB as f64
            );
        }
    }
    for &size in &sizes {
        let side = ((size / 4) as f64).sqrt() as u32;
        let (mut create, mut first) = (Vec::new(), Vec::new());
        let mut kept = Vec::new();
        for _ in 0..runs {
            let t = Instant::now();
            let tex = GpuTexture::new(
                ctx,
                (side, side),
                wgpu::TextureFormat::Rgba8Unorm,
                Some("audit.tex"),
            )
            .expect("texture");
            create.push(ms(t));
            let t = Instant::now();
            gpu.queue.write_texture(
                tex.texture().as_image_copy(),
                &[0u8; 4],
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: None,
                    rows_per_image: None,
                },
                wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
            );
            gpu.queue.submit([]);
            gpu.wait_idle();
            first.push(ms(t));
            kept.push(tex);
        }
        println!(
            "alloc texture rgba8    {:>2} MiB: create {:.3} ms, first use (one texel; clears the texture) {:.3} ms",
            size / MIB,
            median_of(create),
            median_of(first)
        );
    }
    // Readback.
    for &size in &sizes {
        let device_buf = GpuStorage::new(ctx, size, Some("audit.src")).expect("src");
        let mut readback = Readback::new();
        let mut staged = Vec::new();
        for _ in 0..runs {
            let t = Instant::now();
            readback.start(&device_buf, size as usize).expect("start");
            readback.wait();
            staged.push(ms(t));
        }
        let mut line = format!(
            "readback {:>2} MiB: staging copy + map + copy out {:.3} ms",
            size / MIB,
            median_of(staged)
        );
        let mut out = vec![0u8; size as usize];
        for (name, make) in [("host_mapped", kinds[2].1), ("host_cached", kinds[3].1)] {
            if let Ok(b) = make(ctx, size) {
                copy_wait(gpu, device_buf.buffer(), b.buffer(), size);
                let mut t_read = Vec::new();
                for _ in 0..runs {
                    let t = Instant::now();
                    b.read_mapped(0, &mut out).expect("read_mapped");
                    std::hint::black_box(&out);
                    t_read.push(ms(t));
                }
                line += &format!(", read_mapped {name} {:.3} ms", median_of(t_read));
            }
        }
        println!("{line}");
    }
    // Upload.
    for &size in &sizes {
        let bytes = vec![7u8; size as usize];
        let device_buf = GpuStorage::new(ctx, size, Some("audit.dst")).expect("dst");
        copy_wait(gpu, device_buf.buffer(), sink.buffer(), size);
        let mut staged = Vec::new();
        for _ in 0..runs {
            let t = Instant::now();
            device_buf.write(0, &bytes).expect("write");
            gpu.queue.submit([]);
            gpu.wait_idle();
            staged.push(ms(t));
        }
        let mut line = format!(
            "upload {:>2} MiB: write_buffer (+GPU copy, waited) {:.3} ms",
            size / MIB,
            median_of(staged)
        );
        if let Ok(b) = GpuStorage::new_host_mapped(ctx, size, Some("audit.up")) {
            let mut t_w = Vec::new();
            for _ in 0..runs {
                let t = Instant::now();
                b.write_mapped(0, &bytes).expect("write_mapped");
                t_w.push(ms(t));
            }
            line += &format!(", write_mapped {:.3} ms", median_of(t_w));
        }
        println!("{line}");
    }
    // Fragment bandwidth and ALU, GPU time.
    let Ok(timer) = GpuTimer::new(ctx) else {
        println!("no GPU timer");
        return;
    };
    let side = 2048u32;
    let px = f64::from(side) * f64::from(side);
    for (format, ty, texel, read, out) in [
        (
            wgpu::TextureFormat::Rgba8Unorm,
            "f32",
            4.0,
            "textureLoad(src, p, 0)",
            "vec4<f32>",
        ),
        (
            wgpu::TextureFormat::Rgba32Uint,
            "u32",
            16.0,
            "textureLoad(src, p, 0)",
            "vec4<u32>",
        ),
    ] {
        let wgsl = format!(
            "@group(0) @binding(0) var src: texture_2d<{ty}>;\n@fragment\nfn fs(@builtin(position) pos: vec4<f32>) -> @location(0) {out} {{\n    let p = vec2<i32>(pos.xy);\n    return {read};\n}}\n"
        );
        let pass = FragmentPass::new(ctx, &wgsl, &[format]).expect("bandwidth pass");
        let src = GpuTexture::new(ctx, (side, side), format, Some("audit.bw.src")).expect("src");
        let dst = GpuTexture::new(ctx, (side, side), format, Some("audit.bw.dst")).expect("dst");
        let mut gpu_ms = Vec::new();
        for _ in 0..runs.max(3) {
            let mut timed = pass.run_timed(&timer, &[&src], &[], &[&dst]).expect("run");
            if let Ok(d) = timed.wait() {
                gpu_ms.push(d.as_secs_f64() * 1e3);
            }
        }
        if gpu_ms.is_empty() {
            continue;
        }
        let m = median_of(gpu_ms);
        println!(
            "bandwidth fragment {format:?} {side}x{side}: {m:.3} ms GPU, {:.2} GB/s read + write",
            2.0 * px * texel / (m / 1e3) / 1e9
        );
    }
    let wgsl = format!(
        "@fragment\nfn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<u32> {{\n    var a = u32(pos.x) * 2654435761u + u32(pos.y);\n    var b = a ^ 0x9e3779b9u;\n    for (var i = 0u; i < {iters}u; i++) {{\n        a = a * 1664525u + b;\n        b = b ^ (a >> 7u);\n    }}\n    return vec4<u32>(a, b, 0u, 0u);\n}}\n"
    );
    let pass = FragmentPass::new(ctx, &wgsl, &[wgpu::TextureFormat::Rgba32Uint]).expect("alu pass");
    let dst = GpuTexture::new(
        ctx,
        (side, side),
        wgpu::TextureFormat::Rgba32Uint,
        Some("audit.alu"),
    )
    .expect("dst");
    let mut gpu_ms = Vec::new();
    for _ in 0..runs.max(3) {
        let mut timed = pass.run_timed(&timer, &[], &[], &[&dst]).expect("run");
        if let Ok(d) = timed.wait() {
            gpu_ms.push(d.as_secs_f64() * 1e3);
        }
    }
    if !gpu_ms.is_empty() {
        let m = median_of(gpu_ms);
        // Per iteration: a multiply, an add, a shift and an xor.
        println!(
            "alu fragment {iters} iterations {side}x{side}: {m:.3} ms GPU, {:.2} G int ops/s",
            px * f64::from(iters) * 4.0 / (m / 1e3) / 1e9
        );
    }
}
