#![allow(unsafe_code)]

//! Four lobe profiles at a time on x86_64 SSE4.1, one profile a lane: the
//! NEON group kernel's lanes, in SSE registers.
//!
//! The four profiles of a group share the window, the normal and so the
//! profile length. Each lane runs the scalar [`super::lobe_edge`] in its
//! order of `f32` operations (separate multiplies and adds, the same
//! comparisons, IEEE divides), so every result is the scalar one bit for
//! bit; the noise floor's `max` keeps the scalar `f32::max` choice when the
//! noise is NaN. Samples walk 16.16 positions as the scalar walk does, a
//! lane's four taps read as one word. The peak, the lobe's ends, the
//! centroid and the crossing search run over the whole profile under lane
//! masks; the crossing's plateau levels are the scalar clamped bilinear
//! samples in lanes. On a plane read through a linear-light table each
//! tap's light is read from the table (the scalar light walk's values) in
//! place of converting its code. `None` on a CPU without SSE4.1, where the
//! caller runs the scalar code.

use core::arch::x86_64::*;

use super::{
    CROSSING_CELLS, LOBE_FLOOR, LOBE_NOISE_FLOOR, LOBE_NOISE_RATE, LOBE_SOFT, LOBE_STEP, LobeEdge,
    MAX_PROFILE,
};
use crate::PointF;
use crate::decode::luma_plane::StridedLuma;

/// Per-sample lanes of a group: the profile values, then the gradients.
pub(super) type Lanes = [[f32; 4]; 2 * MAX_PROFILE];

/// [`super::lobe_edge`] for the four profiles centred on `points`; `None`
/// when a profile leaves the plane's interior or the CPU has no SSE4.1,
/// where the caller runs the scalar code.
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
    if !eidos_core::x86_feature_detected!("sse4.1") {
        return None;
    }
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
    let levels = plane.linear_table().map(|table| table.levels());
    // SAFETY: SSE4.1 is present (checked above); every tap read is
    // bounds-checked first.
    let mut lobes = unsafe {
        group(
            data,
            stride,
            levels,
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

fn lanes_bool(mask: __m128) -> [bool; 4] {
    // SAFETY: SSE is part of the x86_64 baseline.
    let bits = unsafe { _mm_movemask_ps(mask) };
    [0, 1, 2, 3].map(|l| bits & (1 << l) != 0)
}

fn lanes_u32(v: __m128i) -> [u32; 4] {
    let mut m = [0u32; 4];
    // SAFETY: a plain store of four lanes into a four-lane array.
    unsafe { _mm_storeu_si128(m.as_mut_ptr().cast(), v) };
    m
}

fn lanes_f32(v: __m128) -> [f32; 4] {
    let mut m = [0.0f32; 4];
    // SAFETY: a plain store of four lanes into a four-lane array.
    unsafe { _mm_storeu_ps(m.as_mut_ptr(), v) };
    m
}

/// `a <= b` for unsigned 32-bit lanes, as a float mask.
#[inline]
#[target_feature(enable = "sse4.1")]
fn at_most(a: __m128i, b: __m128i) -> __m128 {
    _mm_castsi128_ps(_mm_cmpeq_epi32(_mm_max_epu32(a, b), b))
}

/// `a < b` for unsigned 32-bit lanes, as a float mask.
#[inline]
#[target_feature(enable = "sse4.1")]
fn below(a: __m128i, b: __m128i) -> __m128 {
    _mm_andnot_ps(at_most(b, a), _mm_castsi128_ps(_mm_set1_epi32(-1)))
}

/// `mask ? a : b` for float lanes.
#[inline]
#[target_feature(enable = "sse4.1")]
fn select(mask: __m128, a: __m128, b: __m128) -> __m128 {
    _mm_blendv_ps(b, a, mask)
}

/// `mask ? a : b` for integer lanes.
#[inline]
#[target_feature(enable = "sse4.1")]
fn select_u32(mask: __m128, a: __m128i, b: __m128i) -> __m128i {
    _mm_castps_si128(_mm_blendv_ps(
        _mm_castsi128_ps(b),
        _mm_castsi128_ps(a),
        mask,
    ))
}

/// `|v|` per lane.
#[inline]
#[target_feature(enable = "sse4.1")]
fn abs(v: __m128) -> __m128 {
    _mm_andnot_ps(_mm_set1_ps(-0.0), v)
}

/// Gradient `g` of the four lanes.
#[inline]
#[target_feature(enable = "sse4.1")]
fn grad(grads: &[[f32; 4]], g: usize) -> __m128 {
    // SAFETY: `grads[g]` holds four floats.
    unsafe { _mm_loadu_ps(grads[g].as_ptr()) }
}

/// Samples, gradients, peak, lobe and centroid of the four profiles.
#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "sse4.1")]
unsafe fn group(
    data: &[u8],
    stride: usize,
    levels: Option<&[f32; 256]>,
    starts: [(i64, i64); 4],
    (dx, dy): (i64, i64),
    n: usize,
    min_step: f32,
    noise: Option<f32>,
    cross_width: f32,
    lanes: &mut Lanes,
) -> LaneLobes {
    let (values, grads) = lanes.split_at_mut(MAX_PROFILE);
    let tap_word = |x: i64, y: i64| -> u32 {
        let top = (y >> 16) as usize * stride + (x >> 16) as usize;
        let bottom = top + stride;
        assert!(bottom + 1 < data.len(), "bilinear taps inside the plane");
        let pair = |at: usize| u32::from(u16::from_le_bytes([data[at], data[at + 1]]));
        pair(top) | pair(bottom) << 16
    };
    let mut xs = starts.map(|s| s.0);
    let mut ys = starts.map(|s| s.1);
    // The fractions are the positions' low 16 bits, which wrapping 32-bit
    // lane arithmetic gives exactly.
    let mut frac_x = _mm_setr_epi32(xs[0] as i32, xs[1] as i32, xs[2] as i32, xs[3] as i32);
    let mut frac_y = _mm_setr_epi32(ys[0] as i32, ys[1] as i32, ys[2] as i32, ys[3] as i32);
    let (step_x, step_y) = (_mm_set1_epi32(dx as i32), _mm_set1_epi32(dy as i32));
    let low16 = _mm_set1_epi32(0xffff);
    let low8 = _mm_set1_epi32(0xff);
    let inv_one = _mm_set1_ps(1.0 / 65536.0);
    let mut words = [0u32; 4];
    for value in values.iter_mut().take(n) {
        // Each lane's four taps as one word: top pair low, bottom pair high.
        for l in 0..4 {
            words[l] = tap_word(xs[l], ys[l]);
            xs[l] += dx;
            ys[l] += dy;
        }
        let (p00, p10, p01, p11) = match levels {
            None => {
                // SAFETY: a four-lane load of a four-lane array.
                let taps = unsafe { _mm_loadu_si128(words.as_ptr().cast()) };
                (
                    _mm_cvtepi32_ps(_mm_and_si128(taps, low8)),
                    _mm_cvtepi32_ps(_mm_and_si128(_mm_srli_epi32::<8>(taps), low8)),
                    _mm_cvtepi32_ps(_mm_and_si128(_mm_srli_epi32::<16>(taps), low8)),
                    _mm_cvtepi32_ps(_mm_srli_epi32::<24>(taps)),
                )
            }
            Some(levels) => {
                // Each tap's light, as the scalar light walk reads it.
                let tap = |l: usize, t: u32| levels[((words[l] >> (8 * t)) & 0xff) as usize];
                let lanes = |t: u32| _mm_setr_ps(tap(0, t), tap(1, t), tap(2, t), tap(3, t));
                (lanes(0), lanes(1), lanes(2), lanes(3))
            }
        };
        let fx = _mm_mul_ps(_mm_cvtepi32_ps(_mm_and_si128(frac_x, low16)), inv_one);
        let fy = _mm_mul_ps(_mm_cvtepi32_ps(_mm_and_si128(frac_y, low16)), inv_one);
        frac_x = _mm_add_epi32(frac_x, step_x);
        frac_y = _mm_add_epi32(frac_y, step_y);
        let top = _mm_add_ps(_mm_mul_ps(_mm_sub_ps(p10, p00), fx), p00);
        let bottom = _mm_add_ps(_mm_mul_ps(_mm_sub_ps(p11, p01), fx), p01);
        let sample = _mm_add_ps(_mm_mul_ps(_mm_sub_ps(bottom, top), fy), top);
        // SAFETY: `value` holds four floats.
        unsafe { _mm_storeu_ps(value.as_mut_ptr(), sample) };
    }
    let len = n - 2;
    for g in 0..len {
        // SAFETY: rows `g` and `g + 2 < n` hold four floats each.
        let d = unsafe {
            _mm_sub_ps(
                _mm_loadu_ps(values[g + 2].as_ptr()),
                _mm_loadu_ps(values[g].as_ptr()),
            )
        };
        // SAFETY: `grads[g]` holds four floats.
        unsafe { _mm_storeu_ps(grads[g].as_mut_ptr(), d) };
    }
    let grads = &*grads;
    // The first strictly greater gradient wins, as the scalar scan.
    let mut peak = grad(grads, 0);
    let mut best = _mm_setzero_si128();
    for g in 1..len {
        let value = grad(grads, g);
        let more = _mm_cmpgt_ps(value, peak);
        peak = select(more, value, peak);
        best = select_u32(more, _mm_set1_epi32(g as i32), best);
    }
    let number = _mm_cmpeq_ps(peak, peak);
    let small = _mm_cmplt_ps(peak, _mm_set1_ps(min_step));
    let valid = _mm_andnot_ps(small, number);
    let floor = match noise {
        // `(LOBE_NOISE_FLOOR peak).max(LOBE_NOISE_RATE noise).min(peak)`:
        // `maxps` returns its second operand when either is NaN, the
        // number `f32::max` keeps.
        Some(noise) => _mm_min_ps(
            peak,
            _mm_max_ps(
                _mm_set1_ps(LOBE_NOISE_RATE * noise),
                _mm_mul_ps(_mm_set1_ps(LOBE_NOISE_FLOOR), peak),
            ),
        ),
        None => _mm_mul_ps(_mm_set1_ps(LOBE_FLOOR), peak),
    };
    // Lobe start: the first index of the run of gradients over the floor
    // that ends just below the peak (the peak when there is none).
    let mut lo = _mm_setzero_si128();
    let mut run = _mm_setzero_si128();
    for g in 0..len {
        let at = _mm_castsi128_ps(_mm_cmpeq_epi32(best, _mm_set1_epi32(g as i32)));
        lo = select_u32(at, run, lo);
        let over = _mm_cmpgt_ps(grad(grads, g), floor);
        run = select_u32(over, run, _mm_set1_epi32(g as i32 + 1));
    }
    // Lobe end, the same from the other side.
    let mut hi = _mm_setzero_si128();
    let mut run = _mm_set1_epi32(len as i32 - 1);
    for g in (0..len).rev() {
        let at = _mm_castsi128_ps(_mm_cmpeq_epi32(best, _mm_set1_epi32(g as i32)));
        hi = select_u32(at, run, hi);
        let over = _mm_cmpgt_ps(grad(grads, g), floor);
        run = select_u32(over, run, _mm_set1_epi32(g as i32 - 1));
    }
    let soft = _mm_mul_ps(_mm_set1_ps(LOBE_SOFT), floor);
    let mut sum = _mm_setzero_ps();
    let mut moment = _mm_setzero_ps();
    for g in 0..len {
        let index = _mm_set1_epi32(g as i32);
        let inside = _mm_and_ps(at_most(lo, index), at_most(index, hi));
        let value = _mm_sub_ps(grad(grads, g), soft);
        sum = select(inside, _mm_add_ps(sum, value), sum);
        let weighted = _mm_mul_ps(value, _mm_set1_ps((g + 1) as f32));
        moment = select(inside, _mm_add_ps(moment, weighted), moment);
    }
    let c = _mm_div_ps(moment, sum);
    // Noise: gradient magnitudes a sample or more outside the lobe.
    let mut noise_sum = _mm_setzero_ps();
    let mut noise_count = _mm_setzero_si128();
    if noise.is_none() {
        let one = _mm_set1_epi32(1);
        for g in 0..len {
            let index = _mm_set1_epi32(g as i32);
            let before = below(_mm_set1_epi32(g as i32 + 1), lo);
            let after = below(_mm_add_epi32(hi, one), index);
            let outside = _mm_or_ps(before, after);
            noise_sum = select(
                outside,
                _mm_add_ps(noise_sum, abs(grad(grads, g))),
                noise_sum,
            );
            noise_count = _mm_sub_epi32(noise_count, _mm_castps_si128(outside));
        }
    }
    let one = _mm_set1_epi32(1);
    let count = _mm_add_epi32(_mm_sub_epi32(hi, lo), one);
    let width = _mm_mul_ps(_mm_cvtepi32_ps(count), _mm_set1_ps(LOBE_STEP));
    let truncated = _mm_castsi128_ps(_mm_or_si128(
        _mm_cmpeq_epi32(lo, _mm_setzero_si128()),
        _mm_cmpeq_epi32(_mm_add_epi32(hi, one), _mm_set1_epi32(len as i32)),
    ));
    let wide = _mm_cmpgt_ps(width, _mm_set1_ps(cross_width));
    let cross = _mm_and_ps(valid, _mm_and_ps(truncated, wide));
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

/// Each lane's crossing of its `level` (a sample under it, the next at or
/// over it) nearest its centroid `c`, the first of equally near ones.
#[target_feature(enable = "sse4.1")]
unsafe fn crossings(lanes: &Lanes, n: usize, level: __m128, c: [f32; 4]) -> [Option<f32>; 4] {
    // SAFETY: four-lane loads of four-lane arrays.
    let c = unsafe { _mm_loadu_ps(c.as_ptr()) };
    let all = _mm_castsi128_ps(_mm_set1_epi32(-1));
    let mut found = _mm_setzero_ps();
    let mut have = _mm_setzero_ps();
    for j in 0..n - 1 {
        // SAFETY: rows `j` and `j + 1 < n` hold four floats each.
        let (w0, w1) = unsafe {
            (
                _mm_loadu_ps(lanes[j].as_ptr()),
                _mm_loadu_ps(lanes[j + 1].as_ptr()),
            )
        };
        let rises = _mm_and_ps(_mm_cmplt_ps(w0, level), _mm_cmpge_ps(w1, level));
        let x = _mm_add_ps(
            _mm_set1_ps(j as f32),
            _mm_div_ps(_mm_sub_ps(level, w0), _mm_sub_ps(w1, w0)),
        );
        let nearer = _mm_cmpgt_ps(abs(_mm_sub_ps(found, c)), abs(_mm_sub_ps(x, c)));
        let take = _mm_and_ps(rises, _mm_or_ps(nearer, _mm_andnot_ps(have, all)));
        found = select(take, x, found);
        have = _mm_or_ps(have, take);
    }
    let found = lanes_f32(found);
    let have = lanes_bool(have);
    [0, 1, 2, 3].map(|l| have[l].then_some(found[l]))
}

/// Each lane's crossing level: the mean of the clamped bilinear samples
/// `reach` either side of its centroid along the normal, as the scalar
/// [`StridedLuma::bilinear`] reads them.
#[target_feature(enable = "sse4.1")]
unsafe fn plateau_levels(
    plane: StridedLuma<'_>,
    points: &[PointF; 4],
    normal: PointF,
    radius: f32,
    reach: f32,
    c: [f32; 4],
) -> __m128 {
    // SAFETY: four-lane loads of four-lane arrays.
    let (c, px, py) = unsafe {
        (
            _mm_loadu_ps(c.as_ptr()),
            _mm_loadu_ps(points.map(|p| p.x).as_ptr()),
            _mm_loadu_ps(points.map(|p| p.y).as_ptr()),
        )
    };
    let at = _mm_add_ps(_mm_set1_ps(-radius), _mm_mul_ps(c, _mm_set1_ps(LOBE_STEP)));
    let (nx, ny) = (_mm_set1_ps(normal.x), _mm_set1_ps(normal.y));
    let ahead = _mm_add_ps(at, _mm_set1_ps(reach));
    let behind = _mm_sub_ps(at, _mm_set1_ps(reach));
    // SAFETY: as the caller's.
    let (light, dark) = unsafe {
        (
            clamped_bilinear(
                plane,
                _mm_add_ps(px, _mm_mul_ps(nx, ahead)),
                _mm_add_ps(py, _mm_mul_ps(ny, ahead)),
            ),
            clamped_bilinear(
                plane,
                _mm_add_ps(px, _mm_mul_ps(nx, behind)),
                _mm_add_ps(py, _mm_mul_ps(ny, behind)),
            ),
        )
    };
    _mm_mul_ps(_mm_set1_ps(0.5), _mm_add_ps(light, dark))
}

/// [`StridedLuma::bilinear`] in four lanes: positions clamp to the plane
/// (NaN stays NaN and reads the first pixel), taps clamp at the last row
/// and column.
#[target_feature(enable = "sse4.1")]
unsafe fn clamped_bilinear(plane: StridedLuma<'_>, x: __m128, y: __m128) -> __m128 {
    let (data, stride, width, height) = plane.parts();
    // `maxps` / `minps` return their second operand when either is NaN, so
    // a NaN position stays NaN, as `f32::clamp` keeps it.
    let x = _mm_min_ps(
        _mm_set1_ps((width - 1) as f32),
        _mm_max_ps(_mm_setzero_ps(), x),
    );
    let y = _mm_min_ps(
        _mm_set1_ps((height - 1) as f32),
        _mm_max_ps(_mm_setzero_ps(), y),
    );
    // `as usize` of NaN is 0.
    let x0 = _mm_and_si128(_mm_cvttps_epi32(x), _mm_castps_si128(_mm_cmpord_ps(x, x)));
    let y0 = _mm_and_si128(_mm_cvttps_epi32(y), _mm_castps_si128(_mm_cmpord_ps(y, y)));
    let fx = _mm_sub_ps(x, _mm_cvtepi32_ps(x0));
    let fy = _mm_sub_ps(y, _mm_cvtepi32_ps(y0));
    let one = _mm_set1_epi32(1);
    let x1 = _mm_min_epu32(_mm_add_epi32(x0, one), _mm_set1_epi32(width as i32 - 1));
    let y1 = _mm_min_epu32(_mm_add_epi32(y0, one), _mm_set1_epi32(height as i32 - 1));
    let (x0, x1, y0, y1) = (lanes_u32(x0), lanes_u32(x1), lanes_u32(y0), lanes_u32(y1));
    let tap = |l: usize, x: &[u32; 4], y: &[u32; 4]| {
        plane.code_level(data[y[l] as usize * stride + x[l] as usize])
    };
    // SAFETY: four-lane loads of four-lane arrays.
    let (p00, p10, p01, p11) = unsafe {
        (
            _mm_loadu_ps([0, 1, 2, 3].map(|l| tap(l, &x0, &y0)).as_ptr()),
            _mm_loadu_ps([0, 1, 2, 3].map(|l| tap(l, &x1, &y0)).as_ptr()),
            _mm_loadu_ps([0, 1, 2, 3].map(|l| tap(l, &x0, &y1)).as_ptr()),
            _mm_loadu_ps([0, 1, 2, 3].map(|l| tap(l, &x1, &y1)).as_ptr()),
        )
    };
    let top = _mm_add_ps(_mm_mul_ps(_mm_sub_ps(p10, p00), fx), p00);
    let bottom = _mm_add_ps(_mm_mul_ps(_mm_sub_ps(p11, p01), fx), p01);
    _mm_add_ps(_mm_mul_ps(_mm_sub_ps(bottom, top), fy), top)
}

#[cfg(test)]
mod tests {
    use super::super::{LobeWindow, lobe_edge};
    use super::*;

    /// Groups of four profiles against the scalar edge, bit for bit: blurred
    /// edges at any angle (ramps narrower and wider than the window, so the
    /// crossing runs), plain noise, every radius from the shortest profile
    /// to the longest, and NaN noise levels; codes, and light through the
    /// sRGB table.
    #[test]
    fn x86_lobe_groups_match_scalar_exactly() {
        assert!(
            eidos_core::x86_feature_detected!("sse4.1"),
            "the x86 lane runs on SSE4.1 hosts"
        );
        crate::accel::conform_x86(&["eidos.aruco.aruco_corner_refine"], || {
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
                let width = 24 + next(120) as usize;
                let height = 24 + next(100) as usize;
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
                // Every profile length from 3 to the longest the plane holds.
                let longest = (width.min(height) as f32 * 0.3).min(16.0);
                let radius = (1.0 + (case % 64) as f32 * 0.25).min(longest);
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
                let noise = match case % 7 {
                    0 => Some(f32::NAN),
                    k if k % 2 == 1 => Some(next(1000) as f32 / 100.0),
                    _ => None,
                };
                let Some(got) = lobe_edges(
                    plane, &points, normal, radius, min_side, min_step, noise, &mut lanes,
                ) else {
                    continue;
                };
                grouped += 1;
                let window = LobeWindow {
                    radius,
                    min_side,
                    min_step,
                    noise,
                };
                for (l, &p) in points.iter().enumerate() {
                    let want = lobe_edge(plane, p, normal, &window, &mut scalar);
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
