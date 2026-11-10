//! The `motion.flow` dense block matching case: `eidos_motion`'s
//! `dense_block_matching` (on frames of each luma layout, tight and
//! strided) against `eidos_daedalus::gpu::GpuBlockMatching`, vector for
//! vector with the costs.
//!
//! The jobs walk the CPU's routes: grid points whose blocks and searches
//! stay inside the frame (the CPU's row spans) and those that reach past an
//! edge (clamped reads), frames smaller than a block, strides that leave a
//! short last grid cell, flat frames (every displacement ties, so the
//! shortest wins), noise, and a textured frame moved by a whole-pixel shift;
//! the packed, YUYV, UYVY and NV12 layouts and mixed pairs. No job is one
//! a block radius past 2047 (its sum could pass the `u32` cost), which both
//! refuse; every other radius and stride is at least one.

use eidos_frame::LumaPolicy;
use eidos_motion::{DenseBlockMatchingConfig, FlowVector, dense_block_matching};

use super::motion::{Layout, frame_of, layout_bytes, xorshift};
use super::{Input, Output, texture};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

/// Frame pairs (`others[0]` the current frame): noise of awkward sizes, a
/// flat pair, and a texture moved by (2, -1).
pub(super) fn block_inputs() -> Vec<Input> {
    let mut seed = 0x243f_6a88_85a3_08d3u64;
    let mut out = Vec::new();
    for &(w, h) in &[(1, 1), (3, 1), (1, 5), (17, 9), (40, 23)] {
        let prev: Vec<u8> = (0..w * h)
            .map(|_| (xorshift(&mut seed) >> 16) as u8)
            .collect();
        let cur = (0..w * h)
            .map(|_| (xorshift(&mut seed) >> 16) as u8)
            .collect();
        let mut input = Input::grey(format!("noise {w}x{h}"), w, h, prev);
        input.others.push(cur);
        out.push(input);
    }
    let mut flat = Input::grey("flat 12x10".into(), 12, 10, vec![90; 120]);
    flat.others.push(vec![90; 120]);
    out.push(flat);
    let (w, h) = (64, 48);
    let render = |dx: f64, dy: f64| -> Vec<u8> {
        (0..w * h)
            .map(|i| (texture((i % w) as f64 + dx, (i / w) as f64 + dy) * 1.5).round() as u8)
            .collect()
    };
    let mut moved = Input::grey(format!("texture {w}x{h}"), w, h, render(0.0, 0.0));
    moved.others.push(render(-2.0, 1.0));
    out.push(moved);
    out
}

fn config(block_radius: u32, search_radius: u32, stride: u32) -> DenseBlockMatchingConfig {
    DenseBlockMatchingConfig {
        block_radius,
        search_radius,
        stride,
        luma_policy: LumaPolicy::PreferNative,
    }
}

/// One job: a layout pair, its size, its tight plane-0 bytes and a config.
struct Job {
    layouts: (Layout, Layout),
    w: usize,
    h: usize,
    prev: Vec<u8>,
    cur: Vec<u8>,
    config: DenseBlockMatchingConfig,
}

fn jobs(input: &Input) -> Vec<Job> {
    let (w, h) = (input.width, input.height);
    let grey = |config| Job {
        layouts: (Layout::Grey, Layout::Grey),
        w,
        h,
        prev: input.grey.clone(),
        cur: input.others[0].clone(),
        config,
    };
    let mut out = vec![grey(config(4, 8, 4)), grey(config(2, 3, 3))];
    if w * h > 1000 {
        return out;
    }
    out.extend(
        [
            config(1, 1, 1),
            config(1, 2, 2),
            config(3, 1, 5),
            config(2048, 1, 4),
        ]
        .map(grey),
    );
    let mut seed = (w as u64) << 32 | h as u64 | 0x77;
    for (pl, cl) in [
        (Layout::Rgb, Layout::Rgb),
        (Layout::Bgra, Layout::Rgba),
        (Layout::Yuyv, Layout::Uyvy),
        (Layout::Nv12, Layout::Nv12),
        (Layout::Grey, Layout::Bgr),
    ] {
        let (w0, h0) = pl.size(w, h);
        let (pw, ph) = cl.size(w0, h0);
        out.push(Job {
            layouts: (pl, cl),
            w: pw,
            h: ph,
            prev: layout_bytes(pl, pw, ph, &mut seed),
            cur: layout_bytes(cl, pw, ph, &mut seed),
            config: config(1, 2, 2),
        });
    }
    out
}

/// A refused job's output.
const REFUSED: f32 = -1.0;

/// The grid (width, height, stride, grid width and height), then each
/// vector with its cost.
fn flow_values(grid: [usize; 5], vectors: &[FlowVector], costs: &[u32]) -> Vec<f32> {
    let mut out: Vec<f32> = grid.iter().map(|&v| v as f32).collect();
    out.push(vectors.len() as f32);
    for (v, &cost) in vectors.iter().zip(costs) {
        out.extend([
            v.start.x,
            v.start.y,
            v.end.x,
            v.end.y,
            v.dx,
            v.dy,
            cost as f32,
        ]);
    }
    out
}

pub(super) fn block_matching_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for job in jobs(input) {
        let run = |pad| {
            let prev = frame_of(job.layouts.0, job.w, job.h, &job.prev, pad);
            let cur = frame_of(job.layouts.1, job.w, job.h, &job.cur, pad);
            dense_block_matching(&prev, &cur, job.config)
        };
        let Ok(flow) = run(0) else {
            assert!(run(3).is_err(), "the tight and strided CPU routes differ");
            out.push(REFUSED);
            continue;
        };
        assert_eq!(
            Some(&flow),
            run(3).ok().as_ref(),
            "the tight and strided CPU routes differ"
        );
        let grid = [
            flow.width,
            flow.height,
            flow.stride,
            flow.grid_width,
            flow.grid_height,
        ];
        out.extend(flow_values(grid, &flow.vectors, &flow.costs));
    }
    Output::Floats(out)
}

#[cfg(feature = "gpu")]
pub(super) fn block_matching_gpu(device: &Device, input: &Input) -> Output {
    use eidos_daedalus::gpu::{GpuBlockMatching, LumaImage};
    let mut kernel = GpuBlockMatching::new(device).expect("kernel");
    let mut out = Vec::new();
    for job in jobs(input) {
        let (mut vectors, mut costs) = (Vec::new(), Vec::new());
        let Ok((grid_width, grid_height)) = kernel.apply(
            device,
            job.config,
            LumaImage {
                kind: job.layouts.0.kind(),
                data: &job.prev,
            },
            LumaImage {
                kind: job.layouts.1.kind(),
                data: &job.cur,
            },
            (job.w, job.h),
            &mut vectors,
            &mut costs,
        ) else {
            out.push(REFUSED);
            continue;
        };
        let grid = [
            job.w,
            job.h,
            job.config.stride as usize,
            grid_width,
            grid_height,
        ];
        out.extend(flow_values(grid, &vectors, &costs));
    }
    Output::Floats(out)
}
