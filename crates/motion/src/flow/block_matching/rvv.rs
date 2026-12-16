#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The dense block-matching search on riscv64: each candidate block's SAD
//! as RVV 1.0 byte lanes in `.option arch, +v` (opt-in `rvv` feature, the V
//! bit read from `AT_HWCAP` by `eidos_frame::rvv`). Written, untested on
//! board.
//!
//! Per block row the strip forms `|a - b|` as `maxu - minu` and reduces it
//! with `vwredsumu` (16-bit sums of at most 256 bytes, so no wrap), and the
//! row loop stops once the running sum passes the best so far, as the scalar
//! loop does. Grid points whose search window leaves the frame (the clamped
//! reads) stay scalar, as do blocks whose largest SAD would not fit in 32
//! bits. Integer sums, so every vector and cost is the scalar one.

use super::Image;
use crate::DenseBlockMatchingConfig;
use core::arch::asm;

/// `super::best_match` for a grid point whose whole search window is inside
/// the frame; `None` without V or for a border point.
pub(super) fn best_match(
    image: &Image<'_>,
    config: DenseBlockMatchingConfig,
    x: usize,
    y: usize,
) -> Option<(isize, isize, u32)> {
    if !eidos_frame::rvv::available() {
        return None;
    }
    let block = config.block_radius as isize;
    let search = config.search_radius as isize;
    let (x, y) = (x as isize, y as isize);
    let (width, height) = (image.width as isize, image.height as isize);
    let inside = x - block - search >= 0
        && y - block - search >= 0
        && x + block + search < width
        && y + block + search < height;
    let span = (2 * block + 1) as usize;
    if !inside || (span as u64) * (span as u64) * 255 > u64::from(u32::MAX) {
        return None;
    }
    let need = image.width * image.height;
    if image.prev.len() < need || image.current.len() < need {
        return None;
    }
    let prev = ((y - block) * width + x - block) as usize;
    let mut best = (0isize, 0isize, u32::MAX);
    for dy in -search..=search {
        for dx in -search..=search {
            let current = ((y - block + dy) * width + x + dx - block) as usize;
            // SAFETY: V is present; the window is inside the frame, so every
            // row `prev + r * width .. + span` (and `current`'s) for
            // `r < span` lies inside the packed planes.
            let sad = unsafe {
                block_sad(
                    image.prev.as_ptr().add(prev),
                    image.current.as_ptr().add(current),
                    image.width,
                    span,
                    best.2,
                )
            };
            let shorter = dx.abs() + dy.abs() < best.0.abs() + best.1.abs();
            if sad < best.2 || (sad == best.2 && shorter) {
                best = (dx, dy, sad);
            }
        }
    }
    Some(best)
}

/// The SAD of two `span` x `span` blocks with row stride `stride`, stopping
/// after the first row whose running sum exceeds `limit`.
#[inline(never)]
unsafe fn block_sad(a: *const u8, b: *const u8, stride: usize, span: usize, limit: u32) -> u32 {
    let sad: usize;
    asm!(
        ".option push",
        ".option arch, +v",
        "mv {sad}, zero",
        "mv {rows}, {span}",
        "1:",
        "mv {n}, {span}",
        "mv {pa}, {a}",
        "mv {pb}, {b}",
        "2:",
        "vsetvli {vl}, {n}, e8, m4, ta, ma",
        "vle8.v v8, ({pa})",
        "vle8.v v12, ({pb})",
        "vmaxu.vv v16, v8, v12",
        "vminu.vv v8, v8, v12",
        "vsub.vv v16, v16, v8",
        "vsetvli zero, {vl}, e16, m1, ta, ma",
        "vmv.s.x v24, zero",
        "vsetvli zero, {vl}, e8, m4, ta, ma",
        "vwredsumu.vs v24, v16, v24",
        "vsetvli zero, {vl}, e16, m1, ta, ma",
        "vmv.x.s {t}, v24",
        "slli {t}, {t}, 48",
        "srli {t}, {t}, 48",
        "add {sad}, {sad}, {t}",
        "add {pa}, {pa}, {vl}",
        "add {pb}, {pb}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        "bltu {limit}, {sad}, 3f",
        "add {a}, {a}, {stride}",
        "add {b}, {b}, {stride}",
        "addi {rows}, {rows}, -1",
        "bnez {rows}, 1b",
        "3:",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = out(reg) _,
        pa = out(reg) _,
        pb = out(reg) _,
        rows = out(reg) _,
        sad = out(reg) sad,
        a = inout(reg) a => _,
        b = inout(reg) b => _,
        stride = in(reg) stride,
        span = in(reg) span,
        limit = in(reg) limit as usize,
        options(nostack, readonly),
    );
    sad as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    /// The lane says whether V is present (`RVV_EXPECT_V`).
    #[test]
    fn lane_v_state_is_the_expected_one() {
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(eidos_frame::rvv::available(), expect == "1");
    }

    /// The scalar search (`super::super::best_match` dispatches here in an
    /// rvv build), copied as the reference.
    fn scalar(
        image: &Image<'_>,
        block: isize,
        search: isize,
        x: isize,
        y: isize,
    ) -> (isize, isize, u32) {
        let width = image.width as isize;
        let mut best = (0isize, 0isize, u32::MAX);
        for dy in -search..=search {
            for dx in -search..=search {
                let mut sad = 0u32;
                for by in -block..=block {
                    for bx in -block..=block {
                        let a = image.prev[((y + by) * width + x + bx) as usize];
                        let b = image.current[((y + by + dy) * width + x + bx + dx) as usize];
                        sad += a.abs_diff(b) as u32;
                    }
                    if sad > best.2 {
                        break;
                    }
                }
                let shorter = dx.abs() + dy.abs() < best.0.abs() + best.1.abs();
                if sad < best.2 || (sad == best.2 && shorter) {
                    best = (dx, dy, sad);
                }
            }
        }
        best
    }

    #[test]
    fn rvv_block_search_matches_scalar() {
        crate::accel::conform(
            "eidos.motion.dense_block_matching",
            daedalus_accel::Backend::Rvv,
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                let mut state = 0x2545_f491_4f6c_dd1du64;
                let mut byte = || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state as u8
                };
                // Spans 3..=71 and 129 (strips past one vector register group at
                // every VLEN), on noise, on a shifted copy and on flat planes.
                for block in (1..=35usize).chain([64]) {
                    let search = 1 + block % 3;
                    let (w, h) = (2 * (block + search) + 5, 2 * (block + search) + 3);
                    let noise: Vec<u8> = (0..w * h).map(|_| byte()).collect();
                    let shifted: Vec<u8> =
                        (0..w * h).map(|i| noise[(i + w + 1) % (w * h)]).collect();
                    let flat = std::vec![9u8; w * h];
                    for (prev, current) in [
                        (&noise, &shifted),
                        (&noise, &noise),
                        (&flat, &flat),
                        (&noise, &flat),
                    ] {
                        let image = Image {
                            prev,
                            current,
                            width: w,
                            height: h,
                        };
                        let config = DenseBlockMatchingConfig {
                            block_radius: block as _,
                            search_radius: search as _,
                            ..DenseBlockMatchingConfig::default()
                        };
                        for y in 0..h {
                            for x in 0..w {
                                let got = best_match(&image, config, x, y);
                                let edge = block + search;
                                if x < edge || y < edge || x + edge >= w || y + edge >= h {
                                    assert_eq!(got, None, "border {x},{y}");
                                    continue;
                                }
                                let want = scalar(
                                    &image,
                                    block as isize,
                                    search as isize,
                                    x as isize,
                                    y as isize,
                                );
                                assert_eq!(got, Some(want), "block {block} at {x},{y}");
                            }
                        }
                    }
                }
            },
        );
    }
}
