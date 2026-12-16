#![allow(unsafe_code)]
//! NEON forms of the plane fill's row kernels (`fill.rs`, module `scalar`):
//! the gradient row and the textureless 5x5 sums in 16-bit integer lanes,
//! and the band gather's region and stamp tests four pixels a step. Every
//! result, and the order of the gathered points, is the scalar one.

use core::arch::aarch64::{
    vabdl_high_u8, vabdl_u8, vaddq_u16, vaddv_u8, vaddvq_u32, vand_u8, vbicq_u32, vbslq_u32,
    vceqq_u32, vcltq_u16, vdup_n_u8, vdupq_n_u16, vdupq_n_u32, vget_low_u8, vld1q_u8, vld1q_u16,
    vld1q_u32, vmovn_u16, vorrq_u32, vst1_u8, vst1q_u16, vst1q_u32,
};

use super::scalar;

/// `|dx| + |dy|` of the middle row of `lines` at `1..width - 1`, sixteen
/// pixels a step; the last step overlaps the one before.
pub(super) fn gradient_row([up, row, down]: [&[u8]; 3], out: &mut [u16]) {
    // SAFETY: NEON is part of the aarch64 baseline.
    unsafe { gradient_row_neon([up, row, down], out) }
}

#[target_feature(enable = "neon")]
fn gradient_row_neon([up, row, down]: [&[u8]; 3], out: &mut [u16]) {
    let width = out.len();
    assert!(up.len() >= width && row.len() >= width && down.len() >= width);
    if width < 18 {
        return scalar::gradient_row([up, row, down], out);
    }
    let mut x = 1;
    loop {
        // SAFETY: `x + 17 <= width`, inside every row and `out`.
        unsafe {
            let (left, right) = (
                vld1q_u8(row.as_ptr().add(x - 1)),
                vld1q_u8(row.as_ptr().add(x + 1)),
            );
            let (above, below) = (vld1q_u8(up.as_ptr().add(x)), vld1q_u8(down.as_ptr().add(x)));
            let low = vaddq_u16(
                vabdl_u8(vget_low_u8(right), vget_low_u8(left)),
                vabdl_u8(vget_low_u8(below), vget_low_u8(above)),
            );
            let high = vaddq_u16(vabdl_high_u8(right, left), vabdl_high_u8(below, above));
            vst1q_u16(out.as_mut_ptr().add(x), low);
            vst1q_u16(out.as_mut_ptr().add(x + 8), high);
        }
        if x == width - 17 {
            break;
        }
        x = (x + 16).min(width - 17);
    }
}

/// The textureless pixels `2..width - 2` of a row: 5-row column sums, then
/// 5-column sums against `limit`, eight pixels a step. The column sums'
/// last step overlaps the one before; the marks' tail is scalar, so each
/// pixel is counted once.
pub(super) fn textureless_row(
    rows: [&[u16]; 5],
    columns: &mut [u16],
    limit: u16,
    out: &mut [bool],
) -> usize {
    // SAFETY: NEON is part of the aarch64 baseline.
    unsafe { textureless_row_neon(rows, columns, limit, out) }
}

#[target_feature(enable = "neon")]
fn textureless_row_neon(
    rows: [&[u16]; 5],
    columns: &mut [u16],
    limit: u16,
    out: &mut [bool],
) -> usize {
    let width = out.len();
    assert!(columns.len() >= width && rows.iter().all(|r| r.len() >= width));
    if width < 12 {
        return scalar::textureless_row(rows, columns, limit, out);
    }
    let mut x = 0;
    loop {
        // SAFETY: `x + 8 <= width`, inside every row and `columns`.
        unsafe {
            let sum = vaddq_u16(
                vaddq_u16(
                    vld1q_u16(rows[0].as_ptr().add(x)),
                    vld1q_u16(rows[1].as_ptr().add(x)),
                ),
                vaddq_u16(
                    vld1q_u16(rows[2].as_ptr().add(x)),
                    vld1q_u16(rows[3].as_ptr().add(x)),
                ),
            );
            vst1q_u16(
                columns.as_mut_ptr().add(x),
                vaddq_u16(sum, vld1q_u16(rows[4].as_ptr().add(x))),
            );
        }
        if x == width - 8 {
            break;
        }
        x = (x + 8).min(width - 8);
    }
    let limits = vdupq_n_u16(limit);
    let ones = vdup_n_u8(1);
    let mut count = 0;
    let mut x = 2;
    while x + 10 <= width {
        // SAFETY: the loads read `columns[x - 2..x + 10]` and the store
        // writes `out[x..x + 8]` (`bool` holds 0 or 1), inside both.
        unsafe {
            let c = columns.as_ptr().add(x - 2);
            let sum = vaddq_u16(
                vaddq_u16(vld1q_u16(c), vld1q_u16(c.add(1))),
                vaddq_u16(vld1q_u16(c.add(2)), vld1q_u16(c.add(3))),
            );
            let marks = vand_u8(
                vmovn_u16(vcltq_u16(vaddq_u16(sum, vld1q_u16(c.add(4))), limits)),
                ones,
            );
            vst1_u8(out.as_mut_ptr().add(x).cast::<u8>(), marks);
            count += usize::from(vaddv_u8(marks));
        }
        x += 8;
    }
    for x in x..width - 2 {
        let sum: u16 = columns[x - 2..x + 3].iter().sum();
        if sum < limit {
            out[x] = true;
            count += 1;
        }
    }
    count
}

/// The band segment's fresh pixels (see `fill::stamp_segment`), four
/// pixels a step and a scalar tail.
pub(super) fn stamp_segment(label: &[u32], stamp: &mut [u32], id: u32) -> u32 {
    // SAFETY: NEON is part of the aarch64 baseline.
    unsafe { stamp_segment_neon(label, stamp, id) }
}

#[target_feature(enable = "neon")]
fn stamp_segment_neon(label: &[u32], stamp: &mut [u32], id: u32) -> u32 {
    let n = label.len().min(stamp.len()).min(32);
    let ids = vdupq_n_u32(id);
    // SAFETY: a four-element array.
    let weights = unsafe { vld1q_u32([1u32, 2, 4, 8].as_ptr()) };
    let mut bits = 0u32;
    let mut i = 0;
    while i + 4 <= n {
        // SAFETY: `i + 4 <= n` and both slices hold `n` pixels.
        let (l, s) = unsafe {
            (
                vld1q_u32(label.as_ptr().add(i)),
                vld1q_u32(stamp.as_ptr().add(i)),
            )
        };
        let seen = vorrq_u32(vceqq_u32(l, ids), vceqq_u32(s, ids));
        let lanes = vaddvq_u32(vbicq_u32(weights, seen));
        if lanes != 0 {
            bits |= lanes << i;
            // SAFETY: as for the loads.
            unsafe { vst1q_u32(stamp.as_mut_ptr().add(i), vbslq_u32(seen, s, ids)) };
        }
        i += 4;
    }
    for j in i..n {
        if label[j] != id && stamp[j] != id {
            stamp[j] = id;
            bits |= 1 << j;
        }
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::scalar;

    fn next(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *state >> 33
    }

    /// The NEON gradient, textureless and band-gather rows against the
    /// scalar rows, over random rows of every width up to 70 (both sides of
    /// each lane count and tail), limits and segment states.
    #[test]
    fn fill_rows_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.depth.fill_planes",
            daedalus_accel::Backend::Neon64,
            || {
                let mut state = 7u64;
                for width in 3..70 {
                    for round in 0..8 {
                        // Grey rows: flat stretches and full-range noise.
                        let flat = round % 2 == 0;
                        let lines: [Vec<u8>; 3] = core::array::from_fn(|_| {
                            (0..width)
                                .map(|_| {
                                    let v = next(&mut state) as u8;
                                    if flat { 100 + v % 3 } else { v }
                                })
                                .collect()
                        });
                        let lines = [&lines[0][..], &lines[1][..], &lines[2][..]];
                        let (mut want, mut got) = (vec![7u16; width], vec![7u16; width]);
                        scalar::gradient_row(lines, &mut want);
                        super::gradient_row(lines, &mut got);
                        assert_eq!(want, got, "gradient width {width}");
                        if width < 5 {
                            continue;
                        }
                        let rows: [Vec<u16>; 5] = core::array::from_fn(|_| {
                            (0..width)
                                .map(|_| (next(&mut state) % 511) as u16)
                                .collect()
                        });
                        let rows = [
                            &rows[0][..],
                            &rows[1][..],
                            &rows[2][..],
                            &rows[3][..],
                            &rows[4][..],
                        ];
                        let limit = (next(&mut state) % 12752) as u16;
                        let (mut cw, mut cg) = (vec![0u16; width], vec![0u16; width]);
                        let (mut ow, mut og) = (vec![false; width], vec![false; width]);
                        let nw = scalar::textureless_row(rows, &mut cw, limit, &mut ow);
                        let ng = super::textureless_row(rows, &mut cg, limit, &mut og);
                        assert_eq!(
                            (nw, &ow),
                            (ng, &og),
                            "textureless width {width} limit {limit}"
                        );
                        if width > 32 {
                            continue;
                        }
                        let id = 1 + (next(&mut state) % 3) as u32;
                        let label: Vec<u32> =
                            (0..width).map(|_| (next(&mut state) % 4) as u32).collect();
                        let stamp: Vec<u32> =
                            (0..width).map(|_| (next(&mut state) % 4) as u32).collect();
                        let (mut sw, mut sg) = (stamp.clone(), stamp);
                        let bw = scalar::stamp_segment(&label, &mut sw, id);
                        let bg = super::stamp_segment(&label, &mut sg, id);
                        assert_eq!((bw, &sw), (bg, &sg), "segment width {width}");
                    }
                }
            },
        );
    }
}
