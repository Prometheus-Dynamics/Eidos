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
//! lanes.

use core::arch::aarch64::*;

use super::{
    CROSSING_CELLS, LOBE_FLOOR, LOBE_NOISE_FLOOR, LOBE_NOISE_RATE, LOBE_SOFT, LOBE_STEP, LobeEdge,
    MAX_PROFILE,
};
use crate::PointF;
use crate::decode::luma_plane::StridedLuma;

/// Per-sample lanes of a group: the profile values, then the gradients.
pub(super) type Lanes = [[f32; 4]; 2 * MAX_PROFILE];

/// [`super::lobe_edge`] for the four profiles centred on `points`; `None`
/// when a profile leaves the plane's interior, where the caller runs the
/// scalar code.
#[allow(clippy::too_many_arguments)]
pub(super) fn lobe_edges(
    plane: StridedLuma<'_>,
    points: &[PointF; 4],
    normal: PointF,
    radius: f32,
    min_side: f32,
    min_step: f32,
    noise: Option<f32>,
    lanes: &mut Lanes,
) -> Option<[Option<LobeEdge>; 4]> {
    let cell = min_side / 8.0;
    let n = ((2.0 * radius / LOBE_STEP) as usize + 1).min(MAX_PROFILE);
    if n < 3 {
        return Some([None; 4]);
    }
    let step = PointF {
        x: normal.x * LOBE_STEP,
        y: normal.y * LOBE_STEP,
    };
    let last = (n - 1) as f32;
    let mut starts = [(0i64, 0i64); 4];
    for (start, p) in starts.iter_mut().zip(points) {
        let s = PointF {
            x: p.x - normal.x * radius,
            y: p.y - normal.y * radius,
        };
        let end = (step.x * last + s.x, step.y * last + s.y);
        if !plane.segment_is_interior((s.x, s.y), end) {
            return None;
        }
        *start = (
            (s.x * 65536.0).round() as i64,
            (s.y * 65536.0).round() as i64,
        );
    }
    let delta = (
        (step.x * 65536.0).round() as i64,
        (step.y * 65536.0).round() as i64,
    );
    let (data, stride, _, _) = plane.parts();
    // SAFETY: NEON is part of the AArch64 base ISA; every tap read is
    // bounds-checked first.
    let mut lobes = unsafe {
        group(
            data,
            stride,
            starts,
            delta,
            n,
            min_step,
            noise,
            CROSSING_CELLS * cell,
            lanes,
        )
    };
    if lobes.cross.iter().any(|&x| x) {
        // SAFETY: as above; the clamped taps stay inside the plane.
        let level = unsafe { plateau_levels(plane, points, normal, radius, 0.5 * cell, lobes.c) };
        // SAFETY: as above; reads `lanes` only.
        let found = unsafe { crossings(lanes, n, level, lobes.c) };
        for l in 0..4 {
            if lobes.cross[l]
                && let Some(x) = found[l]
            {
                lobes.c[l] = x;
            }
        }
    }
    let mut out = [None; 4];
    for (l, edge) in out.iter_mut().enumerate() {
        if lobes.valid[l] {
            *edge = Some(LobeEdge {
                offset: -radius + lobes.c[l] * LOBE_STEP,
                weight: lobes.peak[l],
                width: lobes.width[l],
                noise_sum: lobes.noise_sum[l],
                noise_count: lobes.noise_count[l],
            });
        }
    }
    Some(out)
}

/// One group's lobes before the crossing.
struct LaneLobes {
    /// Centroid, in samples.
    c: [f32; 4],
    peak: [f32; 4],
    width: [f32; 4],
    /// The peak is a number of at least `min_step`.
    valid: [bool; 4],
    /// Valid, cut by the window and wider than the crossing width.
    cross: [bool; 4],
    noise_sum: [f32; 4],
    noise_count: [u32; 4],
}

fn lanes_bool(mask: uint32x4_t) -> [bool; 4] {
    let mut m = [0u32; 4];
    // SAFETY: a plain store of four lanes into a four-lane array.
    unsafe { vst1q_u32(m.as_mut_ptr(), mask) };
    m.map(|v| v != 0)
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

/// Samples, gradients, peak, lobe and centroid of the four profiles.
#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "neon")]
unsafe fn group(
    data: &[u8],
    stride: usize,
    starts: [(i64, i64); 4],
    (dx, dy): (i64, i64),
    n: usize,
    min_step: f32,
    noise: Option<f32>,
    cross_width: f32,
    lanes: &mut Lanes,
) -> LaneLobes {
    unsafe {
        let (values, grads) = lanes.split_at_mut(MAX_PROFILE);
        let base = data.as_ptr();
        let tap_pairs = |x: i64, y: i64| -> (u16, u16) {
            let top = (y >> 16) as usize * stride + (x >> 16) as usize;
            let bottom = top + stride;
            assert!(bottom + 1 < data.len(), "bilinear taps inside the plane");
            let pair =
                |at: usize| u16::from_le_bytes(base.add(at).cast::<[u8; 2]>().read_unaligned());
            (pair(top), pair(bottom))
        };
        let mut xs = starts.map(|s| s.0);
        let mut ys = starts.map(|s| s.1);
        // The fractions are the positions' low 16 bits, which wrapping
        // 32-bit lane arithmetic gives exactly.
        let mut frac_x = vld1q_u32(xs.map(|x| x as u32).as_ptr());
        let mut frac_y = vld1q_u32(ys.map(|y| y as u32).as_ptr());
        let (step_x, step_y) = (vdupq_n_u32(dx as u32), vdupq_n_u32(dy as u32));
        let low16 = vdupq_n_u32(0xffff);
        let low8 = vdupq_n_u32(0xff);
        let inv_one = vdupq_n_f32(1.0 / 65536.0);
        for value in values.iter_mut().take(n) {
            // Each lane's four taps as one word: top pair low, bottom pair high.
            let mut taps = vdupq_n_u32(0);
            macro_rules! lane {
                ($k:literal) => {
                    let (top, bottom) = tap_pairs(xs[$k], ys[$k]);
                    taps = vsetq_lane_u32::<$k>(u32::from(top) | u32::from(bottom) << 16, taps);
                    xs[$k] += dx;
                    ys[$k] += dy;
                };
            }
            lane!(0);
            lane!(1);
            lane!(2);
            lane!(3);
            let p00 = vcvtq_f32_u32(vandq_u32(taps, low8));
            let p10 = vcvtq_f32_u32(vandq_u32(vshrq_n_u32::<8>(taps), low8));
            let p01 = vcvtq_f32_u32(vandq_u32(vshrq_n_u32::<16>(taps), low8));
            let p11 = vcvtq_f32_u32(vshrq_n_u32::<24>(taps));
            let fx = vmulq_f32(vcvtq_f32_u32(vandq_u32(frac_x, low16)), inv_one);
            let fy = vmulq_f32(vcvtq_f32_u32(vandq_u32(frac_y, low16)), inv_one);
            frac_x = vaddq_u32(frac_x, step_x);
            frac_y = vaddq_u32(frac_y, step_y);
            let top = vaddq_f32(vmulq_f32(vsubq_f32(p10, p00), fx), p00);
            let bottom = vaddq_f32(vmulq_f32(vsubq_f32(p11, p01), fx), p01);
            let sample = vaddq_f32(vmulq_f32(vsubq_f32(bottom, top), fy), top);
            vst1q_f32(value.as_mut_ptr(), sample);
        }
        let len = n - 2;
        for g in 0..len {
            let d = vsubq_f32(
                vld1q_f32(values[g + 2].as_ptr()),
                vld1q_f32(values[g].as_ptr()),
            );
            vst1q_f32(grads[g].as_mut_ptr(), d);
        }
        let grad = |g: usize| vld1q_f32(grads[g].as_ptr());
        // The first strictly greater gradient wins, as the scalar scan.
        let mut peak = grad(0);
        let mut best = vdupq_n_u32(0);
        for g in 1..len {
            let value = grad(g);
            let more = vcgtq_f32(value, peak);
            peak = vbslq_f32(more, value, peak);
            best = vbslq_u32(more, vdupq_n_u32(g as u32), best);
        }
        let number = vceqq_f32(peak, peak);
        let small = vcltq_f32(peak, vdupq_n_f32(min_step));
        let valid = vbicq_u32(number, small);
        let floor = match noise {
            Some(noise) => vminq_f32(
                vmaxq_f32(
                    vmulq_f32(vdupq_n_f32(LOBE_NOISE_FLOOR), peak),
                    vdupq_n_f32(LOBE_NOISE_RATE * noise),
                ),
                peak,
            ),
            None => vmulq_f32(vdupq_n_f32(LOBE_FLOOR), peak),
        };
        // Lobe start: the first index of the run of gradients over the
        // floor that ends just below the peak (the peak when there is none).
        let mut lo = vdupq_n_u32(0);
        let mut run = vdupq_n_u32(0);
        for g in 0..len {
            let at = vceqq_u32(best, vdupq_n_u32(g as u32));
            lo = vbslq_u32(at, run, lo);
            let over = vcgtq_f32(grad(g), floor);
            run = vbslq_u32(over, run, vdupq_n_u32(g as u32 + 1));
        }
        // Lobe end, the same from the other side.
        let mut hi = vdupq_n_u32(0);
        let mut run = vdupq_n_u32(len as u32 - 1);
        for g in (0..len).rev() {
            let at = vceqq_u32(best, vdupq_n_u32(g as u32));
            hi = vbslq_u32(at, run, hi);
            let over = vcgtq_f32(grad(g), floor);
            run = vbslq_u32(over, run, vdupq_n_u32((g as u32).wrapping_sub(1)));
        }
        let soft = vmulq_f32(vdupq_n_f32(LOBE_SOFT), floor);
        let mut sum = vdupq_n_f32(0.0);
        let mut moment = vdupq_n_f32(0.0);
        for g in 0..len {
            let index = vdupq_n_u32(g as u32);
            let inside = vandq_u32(vcleq_u32(lo, index), vcleq_u32(index, hi));
            let value = vsubq_f32(grad(g), soft);
            sum = vbslq_f32(inside, vaddq_f32(sum, value), sum);
            let weighted = vmulq_f32(value, vdupq_n_f32((g + 1) as f32));
            moment = vbslq_f32(inside, vaddq_f32(moment, weighted), moment);
        }
        let c = vdivq_f32(moment, sum);
        // Noise: gradient magnitudes a sample or more outside the lobe.
        let mut noise_sum = vdupq_n_f32(0.0);
        let mut noise_count = vdupq_n_u32(0);
        if noise.is_none() {
            for g in 0..len {
                let index = vdupq_n_u32(g as u32);
                let before = vcltq_u32(vdupq_n_u32(g as u32 + 1), lo);
                let after = vcgtq_u32(index, vaddq_u32(hi, vdupq_n_u32(1)));
                let outside = vorrq_u32(before, after);
                noise_sum = vbslq_f32(outside, vaddq_f32(noise_sum, vabsq_f32(grad(g))), noise_sum);
                noise_count = vsubq_u32(noise_count, outside);
            }
        }
        let count = vaddq_u32(vsubq_u32(hi, lo), vdupq_n_u32(1));
        let width = vmulq_f32(vcvtq_f32_u32(count), vdupq_n_f32(LOBE_STEP));
        let truncated = vorrq_u32(
            vceqq_u32(lo, vdupq_n_u32(0)),
            vceqq_u32(vaddq_u32(hi, vdupq_n_u32(1)), vdupq_n_u32(len as u32)),
        );
        let wide = vcgtq_f32(width, vdupq_n_f32(cross_width));
        let cross = vandq_u32(valid, vandq_u32(truncated, wide));
        LaneLobes {
            c: lanes_f32(c),
            peak: lanes_f32(peak),
            width: lanes_f32(width),
            valid: lanes_bool(valid),
            cross: lanes_bool(cross),
            noise_sum: lanes_f32(noise_sum),
            noise_count: lanes_u32(noise_count),
        }
    }
}

/// Each lane's crossing of its `level` (a sample under it, the next at or
/// over it) nearest its centroid `c`, the first of equally near ones.
#[target_feature(enable = "neon")]
unsafe fn crossings(lanes: &Lanes, n: usize, level: float32x4_t, c: [f32; 4]) -> [Option<f32>; 4] {
    unsafe {
        let c = vld1q_f32(c.as_ptr());
        let mut found = vdupq_n_f32(0.0);
        let mut have = vdupq_n_u32(0);
        for j in 0..n - 1 {
            let w0 = vld1q_f32(lanes[j].as_ptr());
            let w1 = vld1q_f32(lanes[j + 1].as_ptr());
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
        let found = lanes_f32(found);
        let have = lanes_bool(have);
        [0, 1, 2, 3].map(|l| have[l].then_some(found[l]))
    }
}

/// Each lane's crossing level: the mean of the clamped bilinear samples
/// `reach` either side of its centroid along the normal, as the scalar
/// [`StridedLuma::bilinear`] reads them.
#[target_feature(enable = "neon")]
unsafe fn plateau_levels(
    plane: StridedLuma<'_>,
    points: &[PointF; 4],
    normal: PointF,
    radius: f32,
    reach: f32,
    c: [f32; 4],
) -> float32x4_t {
    unsafe {
        let at = vaddq_f32(
            vdupq_n_f32(-radius),
            vmulq_f32(vld1q_f32(c.as_ptr()), vdupq_n_f32(LOBE_STEP)),
        );
        let px = vld1q_f32(points.map(|p| p.x).as_ptr());
        let py = vld1q_f32(points.map(|p| p.y).as_ptr());
        let (nx, ny) = (vdupq_n_f32(normal.x), vdupq_n_f32(normal.y));
        let along = |d: float32x4_t| {
            (
                vaddq_f32(px, vmulq_f32(nx, d)),
                vaddq_f32(py, vmulq_f32(ny, d)),
            )
        };
        let light = clamped_bilinear(plane, along(vaddq_f32(at, vdupq_n_f32(reach))));
        let dark = clamped_bilinear(plane, along(vsubq_f32(at, vdupq_n_f32(reach))));
        vmulq_f32(vdupq_n_f32(0.5), vaddq_f32(light, dark))
    }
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
            f32::from(data[i[y][l] as usize * stride + i[x][l] as usize])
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
    use super::super::lobe_edge;
    use super::*;

    /// Groups of four profiles against the scalar edge, bit for bit: blurred
    /// edges at any angle (ramps narrower and wider than the window, so the
    /// crossing runs) and plain noise.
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
            let (mut lanes, mut scalar) =
                ([[0.0f32; 4]; 2 * MAX_PROFILE], [0.0f32; 2 * MAX_PROFILE]);
            let (mut grouped, mut crossed) = (0, 0);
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
                let plane = StridedLuma::new(&data, stride, width, height).expect("plane");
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
                let noise = (case % 2 == 1).then(|| next(1000) as f32 / 100.0);
                let Some(got) = lobe_edges(
                    plane, &points, normal, radius, min_side, min_step, noise, &mut lanes,
                ) else {
                    continue;
                };
                grouped += 1;
                for (l, &p) in points.iter().enumerate() {
                    let want = lobe_edge(
                        plane,
                        p,
                        normal,
                        radius,
                        min_side,
                        min_step,
                        noise,
                        &mut scalar,
                    );
                    let bits = |e: Option<LobeEdge>| {
                        e.map(|e| {
                            (
                                e.offset.to_bits(),
                                e.weight.to_bits(),
                                e.width.to_bits(),
                                e.noise_sum.to_bits(),
                                e.noise_count,
                            )
                        })
                    };
                    assert_eq!(bits(want), bits(got[l]), "case {case} lane {l}");
                    if let Some(e) = want
                        && e.width > CROSSING_CELLS * min_side / 8.0
                    {
                        crossed += 1;
                    }
                }
            }
            assert!(grouped > 3000, "only {grouped} groups ran in lanes");
            assert!(crossed > 1000, "only {crossed} wide lobes");
        });
    }
}
