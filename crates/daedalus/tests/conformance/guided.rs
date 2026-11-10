//! The `mapping.guided` cases: `eidos_mapping::guided_template` and
//! `guided_align` against `eidos_daedalus::gpu::GpuGuided`, bit for bit,
//! over a batch of jobs per input.
//!
//! Each input is a frame pair (a textured scene, then the scene moved,
//! scaled or rotated, as levels 0 and 1; one with strided rows, one too
//! small for most windows) with references sampled from the first frame.
//! The jobs cover every route: warps near identity, scaled (a new reference
//! asked for past 1.25), rotated and sheared, folded or degenerate (the
//! determinant test), seeds off by a few pixels (several steps, the clamp)
//! and at the image edge (a window leaves the level, or touches its last
//! column or row), references in flat regions (the texture test) and warps
//! that carry the template off the reference grid. The template case takes
//! each job's reference with its inverse warp, and references moved so the
//! template ends on the grid's last pixel or just past it.

use eidos_frame::BorrowedLuma;
use eidos_mapping::{GuidedReference, guided_align, guided_template};

use super::{Input, Output};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

fn texture(x: f32, y: f32) -> f32 {
    128.0
        + 60.0 * (0.21 * x).sin() * (0.17 * y).cos()
        + 35.0 * (0.05 * x + 0.09 * y).sin()
        + 20.0 * (0.33 * x - 0.11 * y).cos()
}

/// A level-0 image of `f` (flat right of `flat_from`) and its 2x2 box
/// level.
fn levels(w: usize, h: usize, flat_from: f32, f: impl Fn(f32, f32) -> f32) -> (Vec<u8>, Vec<u8>) {
    let l0: Vec<u8> = (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as f32, (i / w) as f32);
            let v = if x >= flat_from { 100.0 } else { f(x, y) };
            v.round().clamp(0.0, 255.0) as u8
        })
        .collect();
    let (w1, h1) = (w / 2, h / 2);
    let l1 = (0..w1 * h1)
        .map(|i| {
            let (x, y) = (2 * (i % w1), 2 * (i / w1));
            let s = u32::from(l0[y * w + x])
                + u32::from(l0[y * w + x + 1])
                + u32::from(l0[(y + 1) * w + x])
                + u32::from(l0[(y + 1) * w + x + 1]);
            ((s + 2) / 4) as u8
        })
        .collect();
    (l0, l1)
}

/// The reference level of a `w`-wide image at (`x`, `y`), as the tracker
/// samples it (`None` off the image).
fn reference(img: &[u8], w: usize, h: usize, x: f32, y: f32) -> Option<GuidedReference> {
    let (ox, oy) = (x.round() as i32 - 9, y.round() as i32 - 9);
    if ox < 0 || oy < 0 || ox as usize + 20 > w || oy as usize + 20 > h {
        return None;
    }
    let mut px = [0u8; 400];
    for j in 0..20 {
        let row = (oy as usize + j) * w + ox as usize;
        px[j * 20..j * 20 + 20].copy_from_slice(&img[row..row + 20]);
    }
    Some(GuidedReference {
        px,
        x: x - ox as f32,
        y: y - oy as f32,
    })
}

struct Lcg(u64);

impl Lcg {
    fn unit(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

/// A frame pair: the reference frame's levels, the current frame's levels
/// (rows `stride0` and `stride1` bytes apart), and the jobs.
struct Pair {
    w: usize,
    h: usize,
    stride0: usize,
    stride1: usize,
    current0: Vec<u8>,
    current1: Vec<u8>,
    jobs: Vec<([GuidedReference; 2], f32, f32, [f32; 4])>,
}

/// Input `case`'s frame pair: the scene grown by `scale` and turned by
/// `angle` about the centre, then shifted.
fn pair(case: u64) -> Pair {
    let (w, h, scale, angle, shift, strided) = [
        (160usize, 120usize, 1.0f32, 0.0f32, (1.3f32, -0.8f32), false),
        (160, 120, 1.15, 0.05, (0.4, 0.9), true),
        (128, 96, 1.3, -0.12, (-1.1, 0.3), false),
        (30, 26, 1.0, 0.0, (0.5, 0.5), false),
    ][case as usize];
    let flat = w as f32 * 0.8;
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    let (a0, a1) = levels(w, h, flat, texture);
    let (s, c) = angle.sin_cos();
    let moved = |x: f32, y: f32| {
        // The current pixel (x, y) shows the scene at the inverse motion.
        let (dx, dy) = ((x - shift.0 - cx) / scale, (y - shift.1 - cy) / scale);
        texture(cx + c * dx + s * dy, cy - s * dx + c * dy)
    };
    let (b0, b1) = levels(w, h, flat, moved);
    let mut rng = Lcg(0x6a1d_ed00 + case);
    let mut jobs = Vec::new();
    for k in 0..240 {
        let (x, y) = if k < 4 {
            // Near the frame's edges.
            [
                (10.5, 10.2),
                (w as f32 - 11.0, 12.0),
                (12.0, h as f32 - 11.5),
                (cx, 10.0),
            ][k]
        } else {
            (
                rng.range(10.0, w as f32 - 10.0),
                rng.range(10.0, h as f32 - 10.0),
            )
        };
        let (Some(r0), Some(r1)) = (
            reference(&a0, w, h, x, y),
            reference(&a1, w / 2, h / 2, (x - 0.5) * 0.5, (y - 0.5) * 0.5),
        ) else {
            continue;
        };
        // Where the point is now, give or take, and the warp.
        let (dx, dy) = (x - cx, y - cy);
        let tx = cx + scale * (c * dx - s * dy) + shift.0;
        let ty = cy + scale * (s * dx + c * dy) + shift.1;
        let off = if k.is_multiple_of(3) { 3.5 } else { 1.2 };
        let mut seed = (tx + rng.range(-off, off), ty + rng.range(-off, off));
        // From job 40, every fourth seed in the band along the right or
        // bottom edge where the windows touch the last column or row.
        if k >= 40 && k % 4 == 1 {
            seed.0 = rng.range(w as f32 - 10.5, w as f32 - 8.0);
        } else if k >= 40 && k % 4 == 3 {
            seed.1 = rng.range(h as f32 - 10.5, h as f32 - 8.0);
        }
        let mut warp = [scale * c, -scale * s, scale * s, scale * c];
        match k % 10 {
            // A folded warp, and one too small: the determinant test.
            7 => warp = [0.5, 1.0, 1.0, 0.5],
            8 => warp = [0.02, 0.0, 0.0, 0.03],
            // Large, and sheared: the template leaves the reference grid
            // or a new reference is asked for.
            9 => warp = [warp[0] * 0.3, warp[1] + 0.4, warp[2], warp[3] * 0.35],
            5 => warp = [warp[0] + 0.3, warp[1] - 0.2, warp[2], warp[3]],
            // Sheared past 0.25 at about the same scale: stale.
            6 => warp = [warp[0], warp[1] + 0.6 * scale, warp[2], warp[3]],
            _ => {}
        }
        jobs.push(([r0, r1], seed.0, seed.1, warp));
    }
    let pad = |img: &[u8], w: usize, h: usize, stride: usize| {
        let mut out = vec![0x5au8; stride * h];
        for y in 0..h {
            out[y * stride..y * stride + w].copy_from_slice(&img[y * w..y * w + w]);
        }
        out
    };
    let (stride0, stride1) = if strided {
        (w + 13, w / 2 + 7)
    } else {
        (w, w / 2)
    };
    Pair {
        w,
        h,
        stride0,
        stride1,
        current0: pad(&b0, w, h, stride0),
        current1: pad(&b1, w / 2, h / 2, stride1),
        jobs,
    }
}

pub(super) fn guided_inputs() -> Vec<Input> {
    (0..4u64)
        .map(|case| {
            let mut input = Input::grey(format!("frame pair {case}"), 1, 1, vec![0]);
            input.others = vec![case.to_le_bytes().to_vec()];
            input
        })
        .collect()
}

fn pair_of(input: &Input) -> Pair {
    let mut seed = [0u8; 8];
    seed.copy_from_slice(&input.others[0]);
    pair(u64::from_le_bytes(seed))
}

/// Each job's reference levels with the inverse of its warp (the template
/// jobs; a job with a degenerate warp contributes its identity inverse),
/// and every eighth job's level 0 with its position moved so the
/// template's last column or row lands on the grid's last pixel or just
/// before it (the grid bound).
fn template_jobs(p: &Pair) -> Vec<(GuidedReference, [f32; 4])> {
    let mut out = Vec::new();
    for (n, (levels, _, _, [a, b, c, d])) in p.jobs.iter().enumerate() {
        if n.is_multiple_of(8) {
            let s = [1.2f32, 1.25, 1.3, 1.22][n / 8 % 4];
            let edge = [18.7f32, 19.3][n / 16 % 2];
            let mut moved = levels[0];
            if n.is_multiple_of(16) {
                moved.x = edge - 4.5 * s;
            } else {
                moved.y = edge - 4.5 * s;
            }
            out.push((moved, [s, 0.0, 0.0, s]));
        }
        let det = a * d - b * c;
        let inverse = if det > 1e-3 {
            [d / det, -b / det, -c / det, a / det]
        } else {
            [1.0, 0.0, 0.0, 1.0]
        };
        out.push((levels[0], inverse));
        out.push((levels[1], inverse));
    }
    out
}

fn push_f32s(out: &mut Vec<u8>, values: &[f32]) {
    for v in values {
        out.extend(v.to_bits().to_le_bytes());
    }
}

fn push_template(out: &mut Vec<u8>, t: Option<eidos_mapping::GuidedTemplate>) {
    match t {
        None => out.push(0),
        Some(t) => {
            out.push(1);
            push_f32s(out, &t.value);
            push_f32s(out, &t.gx);
            push_f32s(out, &t.gy);
            push_f32s(out, &t.hinv);
            push_f32s(out, &[t.norm]);
        }
    }
}

fn push_aligned(out: &mut Vec<u8>, (found, stale): (Option<(f32, f32, f32)>, bool)) {
    out.push(u8::from(stale));
    match found {
        None => out.push(0),
        Some((x, y, zncc)) => {
            out.push(1);
            push_f32s(out, &[x, y, zncc]);
        }
    }
}

fn views(p: &Pair) -> (BorrowedLuma<'_>, BorrowedLuma<'_>) {
    (
        BorrowedLuma::grey(&p.current0, p.w, p.h, p.stride0).expect("level 0"),
        BorrowedLuma::grey(&p.current1, p.w / 2, p.h / 2, p.stride1).expect("level 1"),
    )
}

pub(super) fn template_cpu(input: &Input) -> Output {
    let p = pair_of(input);
    let mut out = Vec::new();
    for (reference, inverse) in template_jobs(&p) {
        push_template(&mut out, guided_template(&reference, inverse));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn template_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuGuided::new(device).expect("kernel");
    let p = pair_of(input);
    let mut out = Vec::new();
    for t in kernel
        .templates(device, &template_jobs(&p))
        .expect("templates")
    {
        push_template(&mut out, t);
    }
    Output::Bytes(out)
}

pub(super) fn align_cpu(input: &Input) -> Output {
    let p = pair_of(input);
    let (l0, l1) = views(&p);
    let mut out = Vec::new();
    for (levels, x, y, warp) in &p.jobs {
        push_aligned(&mut out, guided_align(levels, *x, *y, *warp, l0, l1));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn align_gpu(device: &Device, input: &Input) -> Output {
    use eidos_daedalus::gpu::GuidedAlignJob;
    let mut kernel = eidos_daedalus::gpu::GpuGuided::new(device).expect("kernel");
    let p = pair_of(input);
    let (l0, l1) = views(&p);
    let jobs: Vec<GuidedAlignJob> = p
        .jobs
        .iter()
        .map(|&(levels, x, y, warp)| GuidedAlignJob { levels, x, y, warp })
        .collect();
    let mut out = Vec::new();
    for r in kernel.align(device, &jobs, l0, l1).expect("align") {
        push_aligned(&mut out, r);
    }
    Output::Bytes(out)
}
