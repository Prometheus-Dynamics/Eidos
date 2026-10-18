//! Teh-Chin dominant-point approximation of a traced border
//! (`CHAIN_APPROX_TC89_L1` / `CHAIN_APPROX_TC89_KCOS`).
//!
//! The passes and their tie-breaks follow OpenCV 4.x's
//! `approximateChainTC89`, so a border traced the way OpenCV traces it keeps
//! the same points in the same order.

use crate::PointI;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Curvature measure of the Teh-Chin approximation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TehChinCurvature {
    /// 1-curvature, then a cleanup of adjacent surviving pairs
    /// (`CHAIN_APPROX_TC89_L1`).
    L1,
    /// k-cosine curvature over each point's support region
    /// (`CHAIN_APPROX_TC89_KCOS`).
    KCosine,
}

#[derive(Clone, Copy, Debug)]
struct ApproxItem {
    pt: PointI,
    /// Support region length.
    k: usize,
    /// Curvature: 1-curvature, or the bits of the k-cosine.
    s: i32,
    removed: bool,
}

/// Reusable storage for [`approximate_contour_teh_chin_into`].
#[derive(Clone, Debug, Default)]
pub struct TehChinScratch {
    items: Vec<ApproxItem>,
}

/// |difference| of two chain codes, indexed by `cur - prev + 7`.
const ABS_DIFF: [i32; 15] = [1, 2, 3, 4, 3, 2, 1, 0, 1, 2, 3, 4, 3, 2, 1];

/// Chain code of a step to an 8-neighbour (OpenCV's numbering: 0 is +x,
/// counting counter-clockwise on screen with y down).
#[inline]
fn chain_code(from: PointI, to: PointI) -> Option<i32> {
    Some(match (to.x - from.x, to.y - from.y) {
        (1, 0) => 0,
        (1, -1) => 1,
        (0, -1) => 2,
        (-1, -1) => 3,
        (-1, 0) => 4,
        (-1, 1) => 5,
        (0, 1) => 6,
        (1, 1) => 7,
        _ => return None,
    })
}

/// Replaces `output` with the Teh-Chin approximation of `border`, a closed
/// chain of 8-neighbour steps (every point once per visit, as
/// [`ContourApproximationMode::None`](crate::ContourApproximationMode::None)
/// traces it with a Suzuki-Abe tracer).
///
/// Returns `false`, with `border` copied unchanged, when two consecutive
/// points are not 8-neighbours, since then there is no chain to approximate.
/// A one-point border is kept as it is.
pub fn approximate_contour_teh_chin_into(
    border: &[PointI],
    curvature: TehChinCurvature,
    output: &mut Vec<PointI>,
    scratch: &mut TehChinScratch,
) -> bool {
    output.clear();
    let len = border.len();
    if len <= 1 {
        output.extend_from_slice(border);
        return true;
    }
    let ares = &mut scratch.items;
    ares.clear();
    ares.reserve(len + 1);

    // Pass 0: the curve points with their 1-curvature; points on a straight
    // run (zero curvature) are dropped.
    let Some(mut prev) = chain_code(border[len - 1], border[0]) else {
        output.extend_from_slice(border);
        return false;
    };
    for i in 0..len {
        let Some(cur) = chain_code(border[i], border[(i + 1) % len]) else {
            output.extend_from_slice(border);
            return false;
        };
        let s = ABS_DIFF[(cur - prev + 7) as usize];
        ares.push(ApproxItem {
            pt: border[i],
            k: 0,
            s,
            removed: s == 0,
        });
        prev = cur;
    }

    // Pass 1: the support region of every remaining point, and its k-cosine.
    for i in 0..ares.len() {
        if ares[i].removed {
            continue;
        }
        ares[i].k = support_region(ares, i);
        if curvature == TehChinCurvature::KCosine {
            ares[i].s = k_cosine(ares, i);
        }
    }

    // Pass 2: non-maximum suppression over half the support region.
    for i in 0..ares.len() {
        if suppressed(ares, i) {
            ares[i].s = 0;
            ares[i].removed = true;
        }
    }

    // Pass 3: points with a support region of one that do not dominate both
    // neighbours.
    for i in 0..ares.len() {
        if ares[i].removed {
            continue;
        }
        if ares[i].k == 1 && dominated(ares, i) {
            ares[i].s = 0;
            ares[i].removed = true;
        }
    }

    // Pass 4 (L1 only): of each run of adjacent survivors keep one.
    if curvature == TehChinCurvature::L1 {
        let len = ares.len();
        let mut start = 0;
        let mut skip = false;
        if ares[0].s != 0 && ares[len - 1].s != 0 {
            match new_start(ares) {
                Some(index) => start = index,
                None => skip = true,
            }
        }
        if !skip {
            cleanup_runs(ares, start);
        }
    }

    output.extend(ares.iter().filter(|item| !item.removed).map(|item| item.pt));
    true
}

#[inline]
fn back(i: usize, k: usize, len: usize) -> usize {
    if i >= k { i - k } else { len - k + i }
}

#[inline]
fn ahead(i: usize, k: usize, len: usize) -> usize {
    if i + k < len { i + k } else { i + k - len }
}

/// Bits of an `f32`, compared as OpenCV compares them (as an `int`).
#[inline]
fn f32_bits(value: f32) -> i32 {
    value.to_bits() as i32
}

fn support_region(ares: &[ApproxItem], i: usize) -> usize {
    let len = ares.len();
    let mut d_num = 0i64;
    let mut l = 0i64;
    let mut k = 1usize;
    loop {
        if k > len {
            // Every chord kept improving (OpenCV asserts this away): the
            // whole curve supports the point.
            return len;
        }
        let i1 = back(i, k, len);
        let i2 = ahead(i, k, len);
        let dx = i64::from(ares[i2].pt.x - ares[i1].pt.x);
        let dy = i64::from(ares[i2].pt.y - ares[i1].pt.y);
        // Squared length of the chord p(i-k) p(i+k).
        let lk = dx * dx + dy * dy;
        // Signed distance numerator of p(i) from that chord.
        let dk_num = i64::from(ares[i].pt.x - ares[i1].pt.x) * dy
            - i64::from(ares[i].pt.y - ares[i1].pt.y) * dx;
        let d = f32_bits((d_num as f64 * lk as f64 - dk_num as f64 * l as f64) as f32);
        if k > 1 && (l >= lk || (d_num > 0 && d <= 0) || (d_num < 0 && d >= 0)) {
            break;
        }
        d_num = dk_num;
        l = lk;
        k += 1;
    }
    k - 1
}

fn k_cosine(ares: &[ApproxItem], i: usize) -> i32 {
    let len = ares.len();
    let k = ares[i].k;
    let pt = ares[i].pt;
    let mut s = 0i32;
    let mut j = k;
    while j > 0 {
        let i1 = back(i, j, len);
        let i2 = ahead(i, j, len);
        let dx1 = ares[i1].pt.x - pt.x;
        let dy1 = ares[i1].pt.y - pt.y;
        let dx2 = ares[i2].pt.x - pt.x;
        let dy2 = ares[i2].pt.y - pt.y;
        if (dx1 | dy1) == 0 || (dx2 | dy2) == 0 {
            break;
        }
        let dot = f64::from(dx1 * dx2 + dy1 * dy2);
        let norms = ((f64::from(dx1) * f64::from(dx1) + f64::from(dy1) * f64::from(dy1))
            * (f64::from(dx2) * f64::from(dx2) + f64::from(dy2) * f64::from(dy2)))
        .sqrt();
        let cosine = f64::from((dot / norms) as f32);
        let sk = f32_bits((cosine + 1.1) as f32);
        if j < k && sk <= s {
            break;
        }
        s = sk;
        j -= 1;
    }
    s
}

fn suppressed(ares: &[ApproxItem], i: usize) -> bool {
    let len = ares.len();
    let half = ares[i].k >> 1;
    let s = ares[i].s;
    (1..=half).any(|j| ares[back(i, j, len)].s > s || ares[ahead(i, j, len)].s > s)
}

fn dominated(ares: &[ApproxItem], i: usize) -> bool {
    let len = ares.len();
    let s = ares[i].s;
    s <= ares[back(i, 1, len)].s || s <= ares[ahead(i, 1, len)].s
}

fn next_survivor(ares: &[ApproxItem], start: usize) -> usize {
    let mut index = start + 1;
    while index < ares.len() && ares[index].removed {
        index += 1;
    }
    index
}

fn clear_between(ares: &mut [ApproxItem], start: usize, finish: usize) {
    let end = finish.min(ares.len());
    for item in ares.iter_mut().take(end).skip(start + 1) {
        item.removed = true;
    }
}

/// When survivors wrap around the curve's start, moves the run cleanup's
/// start past them; `None` when every point survived.
fn new_start(ares: &mut Vec<ApproxItem>) -> Option<usize> {
    let len = ares.len();
    let mut i1 = 1;
    while i1 < len && ares[i1].s != 0 {
        ares[i1 - 1].s = 0;
        i1 += 1;
    }
    if i1 == len {
        return None;
    }
    i1 -= 1;

    let mut i2 = len - 2;
    while i2 > 0 && ares[i2].s != 0 {
        clear_between(ares, i2, len);
        ares[i2 + 1].s = 0;
        i2 -= 1;
    }
    i2 += 1;

    if i1 == 0 && i2 == len - 1 {
        // Only two points left: close the curve with the first one.
        i1 = next_survivor(ares, 0);
        let mut first = ares[0];
        first.removed = false;
        ares.push(first);
    }
    Some(i1)
}

fn cleanup_runs(ares: &mut [ApproxItem], start: usize) {
    let len = ares.len();
    let mut count = 1;
    let mut first = start;
    let mut prev = start;
    for i in start..len {
        if ares[i].removed {
            continue;
        }
        let next = next_survivor(ares, i);
        if next == len || next - i != 1 {
            if count >= 2 {
                if count == 2 {
                    let s1 = ares[prev].s;
                    let s2 = ares[i].s;
                    if s1 > s2 || (s1 == s2 && ares[prev].k <= ares[i].k) {
                        ares[i].removed = true;
                    } else {
                        ares[prev].removed = true;
                    }
                } else {
                    first = next_survivor(ares, first);
                    clear_between(ares, first, i);
                }
            }
            first = i;
            count = 1;
        } else {
            count += 1;
        }
        prev = i;
    }
}
