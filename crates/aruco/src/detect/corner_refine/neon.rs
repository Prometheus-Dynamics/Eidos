#![allow(unsafe_code)]

//! Four lobe profiles at a time on AArch64 NEON, one profile a lane.
//! Timed on the CM5 (one A76 core); bit for bit the scalar edges.
//!
//! The four profiles of a group share the window, the normal and so the
//! profile length. Each lane runs the scalar [`super::lobe_edge`] in its
//! order of `f32` operations (separate multiplies and adds, the same
//! comparisons, IEEE divides), so every result is the scalar one bit for
//! bit. Samples walk 16.16 positions as the scalar walk does, a lane's four
//! taps read as one word. The peak, the lobe's ends, the centroid and the
//! crossing search run over the whole profile under lane masks; the
//! crossing's plateau levels are the scalar clamped bilinear samples in
//! lanes. On a plane read through a linear-light table the lanes read each
//! tap's light (`light_pairs`, `interpolate_light`), the scalar light walk's
//! values, and run the same.

use core::arch::aarch64::*;

use super::{
    CROSSING_CELLS, LOBE_FLOOR, LOBE_NOISE_FLOOR, LOBE_NOISE_RATE, LOBE_SOFT, LOBE_STEP,
    LobeBuffers, LobePoints, LobeSide, LobeWindow, MAX_PROFILE, PROFILE_STEP, lobe_edge,
};
use crate::PointF;
use crate::decode::luma_plane::StridedLuma;
use crate::decode::luma_plane::neon::{interpolate, interpolate_light, light_pairs, tap_pairs};

/// Per-sample lanes of a group: the profile values, then the gradients.
pub(super) type Lanes = [[f32; 4]; 2 * MAX_PROFILE];

/// [`super::lobe_side`] with a group's profiles a lane each, the last group
/// repeating profiles past the side's end and dropping them.
#[inline(never)]
pub(super) fn lobe_side(
    plane: StridedLuma<'_>,
    side: &LobeSide,
    window: &LobeWindow,
    buffers: &mut LobeBuffers,
    found: &mut LobePoints,
) {
    let n = window.samples();
    let walk = if n < 3 {
        None
    } else {
        Walk::new(plane, side.normal, window.radius, LOBE_STEP, n)
    };
    for k in (0..side.samples).step_by(4) {
        let group = (side.samples - k).min(4);
        // SAFETY: NEON is part of the AArch64 base ISA.
        let done = walk.as_ref().is_some_and(|walk| unsafe {
            lobe_group(walk, side, window, (k, group), &mut buffers.lanes, found)
        });
        if !done {
            for k in k..k + group {
                let p = side.centre(k);
                if let Some(edge) = lobe_edge(plane, p, side.normal, window, &mut buffers.scalar) {
                    found.push(p, side.normal, edge);
                }
            }
        }
    }
}

/// [`super::edge_offset`] with its ramp (not the centroid) for the four
/// profiles centred on `points`; `None` when a profile leaves the plane's
/// interior, where the caller runs the scalar code.
#[inline(never)]
pub(super) fn ramp_edges(
    plane: StridedLuma<'_>,
    points: &[PointF; 4],
    normal: PointF,
    radius: f32,
    min_step: f32,
) -> Option<[Option<(f32, f32, f32)>; 4]> {
    let n = ((2.0 * radius / PROFILE_STEP) as usize + 1).min(MAX_PROFILE);
    if n < 3 {
        return Some([None; 4]);
    }
    let walk = Walk::new(plane, normal, radius, PROFILE_STEP, n)?;
    let mut values = [[0.0f32; 4]; MAX_PROFILE];
    // SAFETY: NEON is part of the AArch64 base ISA; the loads are of four
    // lanes of an array, and the taps of every profile's samples are inside
    // the plane (`Walk::starts`).
    let steps = unsafe {
        let x = vld1q_f32(points.map(|p| p.x).as_ptr());
        let y = vld1q_f32(points.map(|p| p.y).as_ptr());
        let starts = walk.starts(x, y)?;
        strongest_steps(&walk, starts, &mut values[..n])
    };
    let gradient = |g: usize, l: usize| values[g + 2][l] - values[g][l];
    Some(core::array::from_fn(|l| {
        let peak = steps.peak[l];
        if peak.is_nan() || peak < min_step {
            return None;
        }
        let best = steps.best[l] as usize;
        let mut shift = 0.0f32;
        if best > 0 && best + 1 < n - 2 {
            let (left, right) = (gradient(best - 1, l), gradient(best + 1, l));
            let denom = left - 2.0 * peak + right;
            if denom.abs() > f32::EPSILON {
                shift = (0.5 * (left - right) / denom).clamp(-0.5, 0.5);
            }
        }
        Some((
            -radius + (best + 1) as f32 * PROFILE_STEP + shift * PROFILE_STEP,
            peak,
            (steps.high[l] - steps.low[l]) / peak,
        ))
    }))
}

/// The walk along the profiles of a side: `n` samples `step` pixels apart
/// along `normal`, from `radius` before each profile's centre.
struct Walk<'a> {
    plane: StridedLuma<'a>,
    /// From a profile's first sample to its centre, and to its last sample.
    reach: PointF,
    span: PointF,
    /// The least and the greatest coordinates of samples inside the plane.
    least: f32,
    most: PointF,
    /// The 16.16 step, and from the first sample to the last.
    step: (i32, i32),
    walk: (i32, i32),
}

impl<'a> Walk<'a> {
    /// `None` for a plane whose positions do not fit the lanes.
    #[inline(always)]
    fn new(
        plane: StridedLuma<'a>,
        normal: PointF,
        radius: f32,
        step: f32,
        n: usize,
    ) -> Option<Self> {
        let (data, stride, width, height) = plane.parts();
        let most = i16::MAX as usize;
        if width > most || height > most || stride > 0xffff || data.len() > i32::MAX as usize {
            return None;
        }
        let along = PointF {
            x: normal.x * step,
            y: normal.y * step,
        };
        let last = (n - 1) as f32;
        let fixed = |v: f32| (v * 65536.0).round() as i32;
        let delta = (fixed(along.x), fixed(along.y));
        Some(Self {
            plane,
            reach: PointF {
                x: normal.x * radius,
                y: normal.y * radius,
            },
            span: PointF {
                x: along.x * last,
                y: along.y * last,
            },
            least: 0.01,
            most: PointF {
                x: (width - 1) as f32 - 0.01,
                y: (height - 1) as f32 - 0.01,
            },
            step: delta,
            walk: (
                delta.0.wrapping_mul(n as i32 - 1),
                delta.1.wrapping_mul(n as i32 - 1),
            ),
        })
    }

    /// The 16.16 positions of the first samples of four profiles centred on
    /// `(x, y)`; `None` when a sample of one would leave the plane's
    /// interior ([`StridedLuma::segment_is_interior`]). Every sample's taps
    /// are inside the plane's bytes otherwise: a coordinate moves one way
    /// along the walk, so no sample's 2x2 taps end past those at the
    /// greatest column and row of its ends.
    #[inline]
    #[target_feature(enable = "neon")]
    fn starts(&self, x: float32x4_t, y: float32x4_t) -> Option<(uint32x4_t, uint32x4_t)> {
        let (data, stride, _, _) = self.plane.parts();
        let sx = vsubq_f32(x, vdupq_n_f32(self.reach.x));
        let sy = vsubq_f32(y, vdupq_n_f32(self.reach.y));
        let ex = vaddq_f32(vdupq_n_f32(self.span.x), sx);
        let ey = vaddq_f32(vdupq_n_f32(self.span.y), sy);
        let fixed = |v: float32x4_t| vcvtaq_s32_f32(vmulq_n_f32(v, 65536.0));
        let (x, y) = (fixed(sx), fixed(sy));
        let end_x = vaddq_s32(x, vdupq_n_s32(self.walk.0));
        let end_y = vaddq_s32(y, vdupq_n_s32(self.walk.1));
        let least = vdupq_n_f32(self.least);
        let inside = vandq_u32(
            vandq_u32(
                vcgeq_f32(vminq_f32(vminq_f32(sx, ex), vminq_f32(sy, ey)), least),
                vandq_u32(
                    vcleq_f32(vmaxq_f32(sx, ex), vdupq_n_f32(self.most.x)),
                    vcleq_f32(vmaxq_f32(sy, ey), vdupq_n_f32(self.most.y)),
                ),
            ),
            vcgeq_s32(
                vorrq_s32(vorrq_s32(x, y), vorrq_s32(end_x, end_y)),
                vdupq_n_s32(0),
            ),
        );
        if vminvq_u32(inside) == 0 {
            return None;
        }
        let whole = |v: int32x4_t| vreinterpretq_u32_s32(vshrq_n_s32::<16>(v));
        let last = vmlaq_n_u32(
            whole(vmaxq_s32(x, end_x)),
            whole(vmaxq_s32(y, end_y)),
            stride as u32,
        );
        if vmaxvq_u32(last) as usize + stride + 1 >= data.len() {
            return None;
        }
        Some((vreinterpretq_u32_s32(x), vreinterpretq_u32_s32(y)))
    }

    /// Calls `sample` with every index and its four samples, in order.
    ///
    /// # Safety
    /// `starts` are from [`Self::starts`], and `n` is no more than the
    /// walk's samples.
    #[inline(always)]
    unsafe fn each(
        &self,
        (mut x, mut y): (uint32x4_t, uint32x4_t),
        n: usize,
        mut sample: impl FnMut(usize, float32x4_t),
    ) {
        let (data, stride, _, _) = self.plane.parts();
        // SAFETY: the taps are inside the plane (`Self::starts`), and NEON
        // is part of the AArch64 base ISA.
        unsafe {
            let step_x = vreinterpretq_u32_s32(vdupq_n_s32(self.step.0));
            let step_y = vreinterpretq_u32_s32(vdupq_n_s32(self.step.1));
            match self.plane.linear_table() {
                None => {
                    for j in 0..n {
                        let taps = tap_pairs(data.as_ptr(), stride, x, y);
                        sample(j, interpolate(taps, x, y));
                        x = vaddq_u32(x, step_x);
                        y = vaddq_u32(y, step_y);
                    }
                }
                Some(table) => {
                    let light = table.lights();
                    for j in 0..n {
                        let (left, right) = light_pairs(data.as_ptr(), stride, x, y, light);
                        sample(j, interpolate_light(left, right, x, y));
                        x = vaddq_u32(x, step_x);
                        y = vaddq_u32(y, step_y);
                    }
                }
            }
        }
    }
}

/// Four profiles' strongest steps (two samples apart), their indices (the
/// last of equals), and the profiles' least and greatest samples.
struct StrongestSteps {
    peak: [f32; 4],
    best: [u32; 4],
    low: [f32; 4],
    high: [f32; 4],
}

/// Samples four profiles into `values` and finds their [`StrongestSteps`].
///
/// # Safety
/// As [`Walk::each`], for `values.len()` samples.
#[inline]
#[target_feature(enable = "neon")]
unsafe fn strongest_steps(
    walk: &Walk<'_>,
    starts: (uint32x4_t, uint32x4_t),
    values: &mut [[f32; 4]],
) -> StrongestSteps {
    let mut low = vdupq_n_f32(f32::MAX);
    let mut high = vdupq_n_f32(f32::MIN);
    // The samples one and two before this one.
    let mut before = [vdupq_n_f32(0.0); 2];
    // Samples are within 0 to 255, so their first step beats this.
    let mut peak = vdupq_n_f32(f32::MIN);
    let mut best = vdupq_n_u32(0);
    // SAFETY: the caller's contract; the stores are of four lanes.
    unsafe {
        walk.each(starts, values.len(), |j, sample| {
            vst1q_f32(values[j].as_mut_ptr(), sample);
            low = vminq_f32(low, sample);
            high = vmaxq_f32(high, sample);
            if j >= 2 {
                let step = vsubq_f32(sample, before[1]);
                let more = vcgeq_f32(step, peak);
                peak = vbslq_f32(more, step, peak);
                best = vbslq_u32(more, vdupq_n_u32(j as u32 - 2), best);
            }
            before = [sample, before[0]];
        });
    }
    StrongestSteps {
        peak: lanes_f32(peak),
        best: lanes_u32(best),
        low: lanes_f32(low),
        high: lanes_f32(high),
    }
}

fn lanes_bool(mask: uint32x4_t) -> [bool; 4] {
    lanes_u32(mask).map(|v| v != 0)
}

fn lanes_u32(v: uint32x4_t) -> [u32; 4] {
    let mut m = [0u32; 4];
    // SAFETY: a plain store of four lanes into a four-lane array.
    unsafe { vst1q_u32(m.as_mut_ptr(), v) };
    m
}

fn lanes_f32(v: float32x4_t) -> [f32; 4] {
    let mut m = [0.0f32; 4];
    // SAFETY: a plain store of four lanes into a four-lane array.
    unsafe { vst1q_f32(m.as_mut_ptr(), v) };
    m
}

/// Adds the edges of profiles `k..k + group` (at most four) of `side` to
/// `found`: samples, gradients, peak, lobe and centroid. False, with
/// nothing added, when a profile leaves the plane's interior.
#[inline]
#[target_feature(enable = "neon")]
fn lobe_group(
    walk: &Walk<'_>,
    side: &LobeSide,
    window: &LobeWindow,
    (k, group): (usize, usize),
    lanes: &mut Lanes,
    found: &mut LobePoints,
) -> bool {
    const LANE: [f32; 4] = [0.0, 1.0, 2.0, 3.0];
    // SAFETY: four lanes of `LANE`.
    let lane = unsafe { vld1q_f32(LANE.as_ptr()) };
    // The centres, as `LobeSide::centre` (the indices are exact).
    let at = vaddq_f32(vdupq_n_f32(k as f32 + 0.5), lane);
    let t = vaddq_f32(vdupq_n_f32(side.margin), vmulq_n_f32(at, side.step));
    let px = vaddq_f32(vmulq_n_f32(t, side.along.x), vdupq_n_f32(side.from.x));
    let py = vaddq_f32(vmulq_n_f32(t, side.along.y), vdupq_n_f32(side.from.y));
    let Some(starts) = walk.starts(px, py) else {
        return false;
    };
    let n = window.samples();
    let (values, grads) = lanes.split_at_mut(MAX_PROFILE);
    let (values, grads) = (&mut values[..n], &mut grads[..n - 2]);
    // The samples one and two before this one.
    let mut before = [vdupq_n_f32(0.0); 2];
    // Samples are within 0 to 255, so the first gradient beats this; the
    // first strictly greater one wins, as in the scalar scan.
    let mut peak = vdupq_n_f32(f32::MIN);
    let mut best = vdupq_n_u32(0);
    // SAFETY: `starts` are the walk's, of `n` samples; the stores are of
    // four lanes.
    unsafe {
        walk.each(starts, n, |j, sample| {
            vst1q_f32(values[j].as_mut_ptr(), sample);
            if j >= 2 {
                let grad = vsubq_f32(sample, before[1]);
                vst1q_f32(grads[j - 2].as_mut_ptr(), grad);
                let more = vcgtq_f32(grad, peak);
                peak = vbslq_f32(more, grad, peak);
                best = vbslq_u32(more, vdupq_n_u32(j as u32 - 2), best);
            }
            before = [sample, before[0]];
        });
    }
    let mut valid = vmvnq_u32(vcltq_f32(peak, vdupq_n_f32(window.min_step)));
    if group < 4 {
        valid = vandq_u32(valid, vcltq_f32(lane, vdupq_n_f32(group as f32)));
    }
    let len = grads.len();
    // SAFETY: a load of four lanes.
    let grad = |g: usize| unsafe { vld1q_f32(grads[g].as_ptr()) };
    // No lane's scans need to reach past the lanes' outermost peaks.
    let (first_best, last_best) = (vminvq_u32(best) as usize, vmaxvq_u32(best) as usize);
    let floor = match window.noise {
        Some(noise) => vminq_f32(
            vmaxq_f32(
                vmulq_n_f32(peak, LOBE_NOISE_FLOOR),
                vdupq_n_f32(LOBE_NOISE_RATE * noise),
            ),
            peak,
        ),
        None => vmulq_n_f32(peak, LOBE_FLOOR),
    };
    // Lobe start: the first index of the run of gradients over the
    // floor that ends just below the peak (the peak when there is none).
    let mut lo = vdupq_n_u32(0);
    let mut run = vdupq_n_u32(0);
    for g in 0..=last_best.min(len - 1) {
        let at = vceqq_u32(best, vdupq_n_u32(g as u32));
        lo = vbslq_u32(at, run, lo);
        let over = vcgtq_f32(grad(g), floor);
        run = vbslq_u32(over, run, vdupq_n_u32(g as u32 + 1));
    }
    // Lobe end, the same from the other side.
    let mut hi = vdupq_n_u32(0);
    let mut run = vdupq_n_u32(len as u32 - 1);
    for g in (first_best..len).rev() {
        let at = vceqq_u32(best, vdupq_n_u32(g as u32));
        hi = vbslq_u32(at, run, hi);
        let over = vcgtq_f32(grad(g), floor);
        run = vbslq_u32(over, run, vdupq_n_u32((g as u32).wrapping_sub(1)));
    }
    let soft = vmulq_n_f32(floor, LOBE_SOFT);
    let mut sum = vdupq_n_f32(0.0);
    let mut moment = vdupq_n_f32(0.0);
    for g in vminvq_u32(lo) as usize..=(vmaxvq_u32(hi) as usize).min(len - 1) {
        let index = vdupq_n_u32(g as u32);
        let inside = vandq_u32(vcleq_u32(lo, index), vcleq_u32(index, hi));
        let value = vsubq_f32(grad(g), soft);
        sum = vbslq_f32(inside, vaddq_f32(sum, value), sum);
        let weighted = vmulq_n_f32(value, (g + 1) as f32);
        moment = vbslq_f32(inside, vaddq_f32(moment, weighted), moment);
    }
    let mut c = vdivq_f32(moment, sum);
    if window.noise.is_none() {
        // Noise: gradient magnitudes a sample or more outside the lobe.
        let mut noise_sum = vdupq_n_f32(0.0);
        let mut noise_count = vdupq_n_u32(0);
        for g in 0..len {
            let before = vcltq_u32(vdupq_n_u32(g as u32 + 1), lo);
            let after = vcgtq_u32(vdupq_n_u32(g as u32), vaddq_u32(hi, vdupq_n_u32(1)));
            let outside = vorrq_u32(before, after);
            noise_sum = vbslq_f32(outside, vaddq_f32(noise_sum, vabsq_f32(grad(g))), noise_sum);
            noise_count = vsubq_u32(noise_count, outside);
        }
        for (valid, sum) in lanes_bool(valid).into_iter().zip(lanes_f32(noise_sum)) {
            if valid {
                found.noise_sum += sum;
            }
        }
        found.noise_n += vaddvq_u32(vandq_u32(noise_count, valid));
    }
    let count = vaddq_u32(vsubq_u32(hi, lo), vdupq_n_u32(1));
    let width = vmulq_n_f32(vcvtq_f32_u32(count), LOBE_STEP);
    let truncated = vorrq_u32(
        vceqq_u32(lo, vdupq_n_u32(0)),
        vceqq_u32(vaddq_u32(hi, vdupq_n_u32(1)), vdupq_n_u32(len as u32)),
    );
    let wide = vcgtq_f32(width, vdupq_n_f32(CROSSING_CELLS * window.cell()));
    let cross = vandq_u32(valid, vandq_u32(truncated, wide));
    if vmaxvq_u32(cross) != 0 {
        c = crossed(
            walk.plane,
            (px, py),
            side.normal,
            window,
            values,
            (c, cross),
        );
    }
    let offset = vaddq_f32(vdupq_n_f32(-window.radius), vmulq_n_f32(c, LOBE_STEP));
    let x = vaddq_f32(vmulq_n_f32(offset, side.normal.x), px);
    let y = vaddq_f32(vmulq_n_f32(offset, side.normal.y), py);
    // Widths are whole samples, so their sums are exact in any order.
    let width = vandq_u32(vreinterpretq_u32_f32(width), valid);
    found.width_sum += vaddvq_f32(vreinterpretq_f32_u32(width));
    let (mut points, weights) = ([PointF::default(); 4], lanes_f32(peak));
    // SAFETY: a store of four lanes of `x, y` into four points, which are
    // `repr(C)` pairs of floats.
    unsafe { vst2q_f32(points.as_mut_ptr().cast(), float32x4x2_t(x, y)) };
    if vminvq_u32(valid) != 0 {
        found.add(points, weights);
    } else {
        let edges = points.into_iter().zip(weights);
        for ((point, weight), valid) in edges.zip(lanes_bool(valid)) {
            if valid {
                found.add([point], [weight]);
            }
        }
    }
    true
}

/// The centroids `c`, those of the `cross` lanes moved to the crossing of
/// their plateaus' mid level nearest them, where `values` has one.
#[cold]
#[inline(never)]
#[target_feature(enable = "neon")]
fn crossed(
    plane: StridedLuma<'_>,
    centres: (float32x4_t, float32x4_t),
    normal: PointF,
    window: &LobeWindow,
    values: &[[f32; 4]],
    (c, cross): (float32x4_t, uint32x4_t),
) -> float32x4_t {
    let level = plateau_levels(plane, centres, normal, window, c);
    let (found, have) = crossings(values, level, c);
    vbslq_f32(vandq_u32(cross, have), found, c)
}

/// Each lane's crossing of its `level` (a sample under it, the next at or
/// over it) nearest its centroid `c`, the first of equally near ones, and
/// whether it has one.
#[inline]
#[target_feature(enable = "neon")]
fn crossings(values: &[[f32; 4]], level: float32x4_t, c: float32x4_t) -> (float32x4_t, uint32x4_t) {
    let mut found = vdupq_n_f32(0.0);
    let mut have = vdupq_n_u32(0);
    for (j, w) in values.windows(2).enumerate() {
        // SAFETY: loads of four lanes.
        let (w0, w1) = unsafe { (vld1q_f32(w[0].as_ptr()), vld1q_f32(w[1].as_ptr())) };
        let rises = vandq_u32(vcltq_f32(w0, level), vcgeq_f32(w1, level));
        let x = vaddq_f32(
            vdupq_n_f32(j as f32),
            vdivq_f32(vsubq_f32(level, w0), vsubq_f32(w1, w0)),
        );
        let nearer = vcgtq_f32(vabdq_f32(found, c), vabdq_f32(x, c));
        let take = vandq_u32(rises, vornq_u32(nearer, have));
        found = vbslq_f32(take, x, found);
        have = vorrq_u32(have, take);
    }
    (found, have)
}

/// Each lane's crossing level: the mean of the clamped bilinear samples
/// half a cell either side of its centroid along the normal, as the scalar
/// [`StridedLuma::bilinear`] reads them.
#[inline]
#[target_feature(enable = "neon")]
fn plateau_levels(
    plane: StridedLuma<'_>,
    (px, py): (float32x4_t, float32x4_t),
    normal: PointF,
    window: &LobeWindow,
    c: float32x4_t,
) -> float32x4_t {
    let at = vaddq_f32(vdupq_n_f32(-window.radius), vmulq_n_f32(c, LOBE_STEP));
    let reach = vdupq_n_f32(0.5 * window.cell());
    let along = |d: float32x4_t| {
        (
            vaddq_f32(px, vmulq_n_f32(d, normal.x)),
            vaddq_f32(py, vmulq_n_f32(d, normal.y)),
        )
    };
    // SAFETY: NEON is part of the AArch64 base ISA.
    let (light, dark) = unsafe {
        (
            clamped_bilinear(plane, along(vaddq_f32(at, reach))),
            clamped_bilinear(plane, along(vsubq_f32(at, reach))),
        )
    };
    vmulq_n_f32(vaddq_f32(light, dark), 0.5)
}

/// [`StridedLuma::bilinear`] in four lanes: positions clamp to the plane
/// (NaN stays NaN and reads the first pixel), taps clamp at the last row
/// and column.
#[target_feature(enable = "neon")]
unsafe fn clamped_bilinear(
    plane: StridedLuma<'_>,
    (x, y): (float32x4_t, float32x4_t),
) -> float32x4_t {
    unsafe {
        let (data, stride, width, height) = plane.parts();
        let x = vminq_f32(
            vmaxq_f32(x, vdupq_n_f32(0.0)),
            vdupq_n_f32((width - 1) as f32),
        );
        let y = vminq_f32(
            vmaxq_f32(y, vdupq_n_f32(0.0)),
            vdupq_n_f32((height - 1) as f32),
        );
        let x0 = vcvtq_u32_f32(x);
        let y0 = vcvtq_u32_f32(y);
        let fx = vsubq_f32(x, vcvtq_f32_u32(x0));
        let fy = vsubq_f32(y, vcvtq_f32_u32(y0));
        let x1 = vminq_u32(vaddq_u32(x0, vdupq_n_u32(1)), vdupq_n_u32(width as u32 - 1));
        let y1 = vminq_u32(
            vaddq_u32(y0, vdupq_n_u32(1)),
            vdupq_n_u32(height as u32 - 1),
        );
        let mut i = [[0u32; 4]; 4];
        vst1q_u32(i[0].as_mut_ptr(), x0);
        vst1q_u32(i[1].as_mut_ptr(), x1);
        vst1q_u32(i[2].as_mut_ptr(), y0);
        vst1q_u32(i[3].as_mut_ptr(), y1);
        let tap = |l: usize, x: usize, y: usize| {
            plane.code_level(data[i[y][l] as usize * stride + i[x][l] as usize])
        };
        let p00 = vld1q_f32([0, 1, 2, 3].map(|l| tap(l, 0, 2)).as_ptr());
        let p10 = vld1q_f32([0, 1, 2, 3].map(|l| tap(l, 1, 2)).as_ptr());
        let p01 = vld1q_f32([0, 1, 2, 3].map(|l| tap(l, 0, 3)).as_ptr());
        let p11 = vld1q_f32([0, 1, 2, 3].map(|l| tap(l, 1, 3)).as_ptr());
        let top = vaddq_f32(vmulq_f32(vsubq_f32(p10, p00), fx), p00);
        let bottom = vaddq_f32(vmulq_f32(vsubq_f32(p11, p01), fx), p01);
        vaddq_f32(vmulq_f32(vsubq_f32(bottom, top), fy), top)
    }
}

#[cfg(test)]
mod tests {
    use super::super::edge_offset;
    use super::*;

    /// Groups of four profiles against the scalar edge, bit for bit: blurred
    /// edges at any angle (ramps narrower and wider than the window, so the
    /// crossing runs) and plain noise; codes, and light through the sRGB
    /// table.
    #[test]
    fn neon_lobe_groups_match_scalar_exactly() {
        crate::accel::conform_neon(&["eidos.aruco.aruco_corner_refine"], || {
            let mut state = 0x2545_f491_4f6c_dd1du64;
            let mut next = |bound: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % bound.max(1)
            };
            let mut buffers = LobeBuffers::new();
            let (mut grouped, mut crossed, mut ramped) = (0, 0, 0);
            for case in 0..4000 {
                let width = 24 + next(80) as usize;
                let height = 24 + next(60) as usize;
                let stride = width + next(5) as usize;
                let angle = next(6283) as f32 / 1000.0;
                let normal = PointF {
                    x: angle.cos(),
                    y: angle.sin(),
                };
                let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
                let ramp = 0.3 + next(800) as f32 / 100.0;
                let (dark, light) = (next(80) as f32, 120.0 + next(135) as f32);
                let noise = next(12) as f32;
                let data: Vec<u8> = (0..stride * height)
                    .map(|i| {
                        let (x, y) = ((i % stride) as f32, (i / stride) as f32);
                        let d = (x - cx) * normal.x + (y - cy) * normal.y;
                        let t = (d / ramp).clamp(-0.5, 0.5) + 0.5;
                        let jitter = next(2 * noise as u64 + 1) as f32 - noise;
                        if case % 5 == 4 {
                            next(256) as f32 as u8
                        } else {
                            (dark + (light - dark) * t + jitter).clamp(0.0, 255.0) as u8
                        }
                    })
                    .collect();
                // Odd cases read the plane through the sRGB table.
                let table = (case % 2 == 1).then(super::super::transfer::srgb_table);
                let plane = StridedLuma::new(&data, stride, width, height)
                    .expect("plane")
                    .with_linear(table);
                let radius = (1.5 + next(40) as f32 * 0.25).min(width.min(height) as f32 * 0.3);
                let min_side = 8.0 + next(120) as f32;
                let min_step = if case % 3 == 0 { 0.0 } else { 4.0 };
                let along = PointF {
                    x: -normal.y,
                    y: normal.x,
                };
                let points: [PointF; 4] = core::array::from_fn(|_| {
                    let a = next(2000) as f32 / 100.0 - 10.0;
                    let off = next(400) as f32 / 100.0 - 2.0;
                    PointF {
                        x: cx + along.x * a + normal.x * off,
                        y: cy + along.y * a + normal.y * off,
                    }
                });
                if let Some(edges) = ramp_edges(plane, &points, normal, radius, min_step) {
                    for (&p, got) in points.iter().zip(edges) {
                        let want = edge_offset(plane, p, normal, radius, min_step, false, true);
                        let bits = |e: Option<(f32, f32, f32)>| {
                            e.map(|(a, b, c)| (a.to_bits(), b.to_bits(), c.to_bits()))
                        };
                        assert_eq!(bits(want), bits(got), "case {case} ramp edge");
                    }
                    ramped += 1;
                }
                // A side through the plane's middle, some of its profiles
                // past the plane's edge.
                let length = next(120) as f32 + 8.0;
                let off = next(400) as f32 / 100.0 - 2.0;
                let side = LobeSide {
                    from: PointF {
                        x: cx - along.x * 0.5 * length + normal.x * off,
                        y: cy - along.y * 0.5 * length + normal.y * off,
                    },
                    along: PointF {
                        x: along.x * length,
                        y: along.y * length,
                    },
                    normal,
                    margin: 0.05,
                    step: 0.9 / (8 + case % 57) as f32,
                    samples: 8 + case % 57,
                };
                let window = LobeWindow {
                    radius,
                    min_side,
                    min_step,
                    noise: (case % 2 == 1).then(|| next(1000) as f32 / 100.0),
                };
                let (mut got, mut want) = (LobePoints::new(), LobePoints::new());
                lobe_side(plane, &side, &window, &mut buffers, &mut got);
                for k in 0..side.samples {
                    let p = side.centre(k);
                    if let Some(e) = lobe_edge(plane, p, normal, &window, &mut buffers.scalar) {
                        crossed += usize::from(e.width > CROSSING_CELLS * window.cell());
                        want.push(p, normal, e);
                    }
                }
                let bits = |found: &LobePoints| {
                    let points = found.points[..found.count].iter().zip(&found.weights);
                    (
                        points
                            .map(|(p, w)| [p.x, p.y, *w].map(f32::to_bits))
                            .collect::<Vec<_>>(),
                        [found.width_sum, found.noise_sum].map(f32::to_bits),
                        (found.count, found.width_n, found.noise_n),
                    )
                };
                assert_eq!(bits(&want), bits(&got), "case {case} lobe side");
                grouped += want.count / 4;
            }
            assert!(grouped > 3000, "only {grouped} groups ran in lanes");
            assert!(ramped > 3000, "only {ramped} ramp groups ran in lanes");
            assert!(crossed > 1000, "only {crossed} wide lobes");
        });
    }
}
