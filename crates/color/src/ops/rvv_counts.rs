#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! Histogram counting on riscv64 in RVV 1.0 (inline assembly in `.option
//! arch, +v`, the V bit read from `AT_HWCAP` by `eidos_frame::rvv`; without
//! V the scalar loops run). Written, untested on board.
//!
//! A scatter of per-pixel increments loses counts when two lanes hit one
//! bin, so `count_channels` keeps one 256-bin table per lane (16 lanes): a
//! lane's gather, add and scatter touch only its own table. Each channel's
//! tables then add into the caller's bins with `vsaddu`, the scalar
//! `saturating_add` of the same totals. `count_joint`'s bin arrays are too
//! large for that: its lanes compute the bin indices, and the increments
//! stay scalar.

use core::arch::asm;
use core::mem::MaybeUninit;

/// Lanes of the per-lane tables, whatever VLEN gives.
const LANES: usize = 16;
const BINS: usize = 256;
/// Shorter rows stay scalar: the tables' reduction costs more than they save.
const MIN_PIXELS: usize = 32;

/// Adds the row's `width` pixels of `bpp` bytes to `histograms[i]` for the
/// channel at byte `offsets[i]`. `false`, with nothing counted, without V or
/// for a short row.
pub(crate) fn count_channels(
    row: &[u8],
    bpp: usize,
    width: usize,
    offsets: &[usize],
    histograms: &mut [[u32; BINS]; 4],
) -> bool {
    assert!(offsets.len() <= 4 && offsets.iter().all(|&offset| offset < bpp));
    let n = width.min(row.len() / bpp);
    if n < MIN_PIXELS || !eidos_frame::rvv::available() {
        return false;
    }
    let mut tables = MaybeUninit::<[u32; LANES * BINS]>::uninit();
    let tables = tables.as_mut_ptr().cast::<u32>();
    // SAFETY: V is present; `tables` holds `LANES * BINS` u32s.
    unsafe { clear_tables(tables) };
    for (&offset, histogram) in offsets.iter().zip(histograms.iter_mut()) {
        // SAFETY: V is present; `n` pixels of `bpp` bytes, `offset < bpp`, lie
        // inside `row`; each lane's index stays inside its 256-bin table.
        unsafe {
            count_loop(row.as_ptr().add(offset), bpp, n, tables);
            reduce_loop(tables, histogram.as_mut_ptr());
        }
    }
    true
}

/// `calculate_joint_histogram`'s per-row accumulation; `false`, with nothing
/// counted, without V.
pub(crate) fn count_joint(
    row: &[u8],
    bpp: usize,
    width: usize,
    first: usize,
    second: usize,
    bins_per_channel: usize,
    bins: &mut [u32],
) -> bool {
    assert!(first < bpp && second < bpp && (1..=BINS).contains(&bins_per_channel));
    if !eidos_frame::rvv::available() {
        return false;
    }
    assert!(bins.len() >= bins_per_channel * bins_per_channel);
    let mut left = width.min(row.len() / bpp);
    let mut p = row.as_ptr();
    let mut indices = [0u32; LANES];
    while left != 0 {
        let count = left.min(LANES);
        // SAFETY: V is present; `count` pixels lie inside `row`, `first` and
        // `second` inside a pixel, and `indices` holds `LANES >= count` values.
        unsafe {
            joint_indices(
                p.add(first),
                p.add(second),
                bpp,
                count,
                bins_per_channel,
                indices.as_mut_ptr(),
            );
            p = p.add(count * bpp);
        }
        for &index in &indices[..count] {
            let bin = &mut bins[index as usize];
            *bin = bin.saturating_add(1);
        }
        left -= count;
    }
    true
}

#[inline(never)]
unsafe fn clear_tables(tables: *mut u32) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e32, m8, ta, ma",
        "vmv.v.i v8, 0",
        "vse32.v v8, ({p})",
        "slli {t}, {vl}, 2",
        "add {p}, {p}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) LANES * BINS => _,
        p = inout(reg) tables => _,
        options(nostack),
    );
}

// Each strip of at most LANES pixels counts into the lanes' own tables.
#[inline(never)]
unsafe fn count_loop(src: *const u8, stride: usize, n: usize, tables: *mut u32) {
    asm!(
        ".option push",
        ".option arch, +v",
        "vsetvli zero, {lanes}, e32, m4, ta, ma",
        "vid.v v16",
        "vsll.vi v16, v16, 10",
        "2:",
        "mv {avl}, {n}",
        "bltu {n}, {lanes}, 3f",
        "mv {avl}, {lanes}",
        "3:",
        "vsetvli zero, {avl}, e8, m1, ta, ma",
        "vlse8.v v8, ({src}), {stride}",
        "vsetvli zero, {avl}, e32, m4, ta, ma",
        "vzext.vf4 v12, v8",
        "vsll.vi v12, v12, 2",
        "vadd.vv v12, v12, v16",
        "vluxei32.v v20, ({tables}), v12",
        "vadd.vi v20, v20, 1",
        "vsuxei32.v v20, ({tables}), v12",
        "mul {t}, {avl}, {stride}",
        "add {src}, {src}, {t}",
        "sub {n}, {n}, {avl}",
        "bnez {n}, 2b",
        ".option pop",
        avl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        stride = in(reg) stride,
        tables = in(reg) tables,
        lanes = in(reg) LANES,
        options(nostack),
    );
}

// Adds every lane's table to the bins with saturation and clears the tables.
#[inline(never)]
unsafe fn reduce_loop(tables: *mut u32, bins: *mut u32) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {left}, e32, m4, ta, ma",
        "vle32.v v8, ({bins})",
        "vmv.v.i v16, 0",
        "mv {lane}, {lanes}",
        "mv {t}, {tables}",
        "3:",
        "vle32.v v12, ({t})",
        "vsaddu.vv v8, v8, v12",
        "vse32.v v16, ({t})",
        "add {t}, {t}, {table_bytes}",
        "addi {lane}, {lane}, -1",
        "bnez {lane}, 3b",
        "vse32.v v8, ({bins})",
        "slli {t}, {vl}, 2",
        "add {bins}, {bins}, {t}",
        "add {tables}, {tables}, {t}",
        "sub {left}, {left}, {vl}",
        "bnez {left}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        lane = out(reg) _,
        left = inout(reg) BINS => _,
        tables = inout(reg) tables => _,
        bins = inout(reg) bins => _,
        lanes = in(reg) LANES,
        table_bytes = in(reg) BINS * 4,
        options(nostack),
    );
}

// `first * bins / 256 * bins + second * bins / 256`; with 256 bins the shift
// and the product are the scalar `first * 256 + second`.
#[inline(never)]
unsafe fn joint_indices(
    first: *const u8,
    second: *const u8,
    stride: usize,
    n: usize,
    bins: usize,
    out: *mut u32,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "vlse8.v v8, ({first}), {stride}",
        "vlse8.v v9, ({second}), {stride}",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vzext.vf4 v12, v8",
        "vzext.vf4 v16, v9",
        "vmul.vx v12, v12, {bins}",
        "vmul.vx v16, v16, {bins}",
        "vsrl.vi v12, v12, 8",
        "vsrl.vi v16, v16, 8",
        "vmul.vx v12, v12, {bins}",
        "vadd.vv v12, v12, v16",
        "vse32.v v12, ({out})",
        "mul {t}, {vl}, {stride}",
        "add {first}, {first}, {t}",
        "add {second}, {second}, {t}",
        "slli {t}, {vl}, 2",
        "add {out}, {out}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        first = inout(reg) first => _,
        second = inout(reg) second => _,
        out = inout(reg) out => _,
        stride = in(reg) stride,
        bins = in(reg) bins,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    fn row(n: usize, bpp: usize) -> Vec<u8> {
        (0..n * bpp).map(|i| (i * i * 37 + i / 5) as u8).collect()
    }

    #[test]
    fn rvv_channel_counts_match_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.color.histogram_color", daedalus_accel::Backend::Rvv),
                (
                    "eidos.color.measure_color_percentiles",
                    daedalus_accel::Backend::Rvv,
                ),
            ],
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                for (bpp, offsets) in [
                    (3usize, &[0usize, 1, 2][..]),
                    (3, &[2, 1, 0][..]),
                    (4, &[0, 1, 2, 3][..]),
                    (4, &[2, 1, 0, 3][..]),
                ] {
                    for n in (0..=70).chain([95, 127, 128, 129, 257, 1283]) {
                        let data = row(n + 2, bpp);
                        let mut want = [[7u32; BINS]; 4];
                        want[1][9] = u32::MAX - 1; // saturates like the scalar add
                        let mut got = want;
                        let counted = count_channels(&data, bpp, n, offsets, &mut got);
                        assert_eq!(counted, n >= MIN_PIXELS, "n {n}");
                        if counted {
                            for pixel in data.chunks_exact(bpp).take(n) {
                                for (channel, &offset) in offsets.iter().enumerate() {
                                    let bin = &mut want[channel][pixel[offset] as usize];
                                    *bin = bin.saturating_add(1);
                                }
                            }
                        }
                        assert_eq!(got, want, "bpp {bpp} n {n}");
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_joint_counts_match_scalar() {
        crate::accel::conform(
            "eidos.color.joint_histogram",
            daedalus_accel::Backend::Rvv,
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                for bins_per_channel in [1usize, 2, 3, 16, 17, 255, 256] {
                    for (bpp, first, second) in [(3usize, 0usize, 1usize), (4, 2, 1)] {
                        for n in (0..=70).chain([95, 127, 128, 129, 257, 1283]) {
                            let data = row(n + 2, bpp);
                            let total = bins_per_channel * bins_per_channel;
                            let mut want = std::vec![3u32; total];
                            want[total / 2] = u32::MAX;
                            let mut got = want.clone();
                            assert!(count_joint(
                                &data,
                                bpp,
                                n,
                                first,
                                second,
                                bins_per_channel,
                                &mut got
                            ));
                            for pixel in data.chunks_exact(bpp).take(n) {
                                let a = usize::from(pixel[first]) * bins_per_channel / 256;
                                let b = usize::from(pixel[second]) * bins_per_channel / 256;
                                let bin = &mut want[a * bins_per_channel + b];
                                *bin = bin.saturating_add(1);
                            }
                            assert_eq!(got, want, "bins {bins_per_channel} bpp {bpp} n {n}");
                        }
                    }
                }
            },
        );
    }
}
