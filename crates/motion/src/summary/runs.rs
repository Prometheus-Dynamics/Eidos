//! The runs of nonzero bytes in a motion mask row, for the region labeller.
//! With `neon` on aarch64 sixteen bytes a step become a 64-bit mask (a nibble
//! a byte: `cmtst`, then `shrn #4`), the run edges are its changes from the
//! previous pixel, and a trailing-zero count walks them, so a row of
//! background costs a few instructions per sixteen pixels instead of a
//! compare and branch per pixel. Written, untested on board.

/// Calls `run(start_x, end_x)` (inclusive) for every run of nonzero bytes in
/// `data`, left to right.
#[inline]
pub(super) fn for_each_run(data: &[u8], run: impl FnMut(usize, usize)) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return neon::for_each_run(data, run);
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    scalar(data, run)
}

/// The byte scan: skip zeros, then take nonzeros.
#[cfg_attr(
    all(feature = "neon", target_arch = "aarch64", not(test)),
    allow(dead_code)
)]
fn scalar(data: &[u8], mut run: impl FnMut(usize, usize)) {
    let width = data.len();
    let mut x = 0usize;
    while x < width {
        while x < width && data[x] == 0 {
            x += 1;
        }
        if x == width {
            break;
        }
        let start_x = x;
        while x < width && data[x] != 0 {
            x += 1;
        }
        run(start_x, x - 1);
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code)]
mod neon {
    use core::arch::aarch64::*;

    /// [`super::for_each_run`] sixteen bytes a step.
    pub(super) fn for_each_run(data: &[u8], mut run: impl FnMut(usize, usize)) {
        let width = data.len();
        eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
        // The open run's start, or `usize::MAX` outside a run.
        let mut start = usize::MAX;
        for chunk in 0..width / 16 {
            // SAFETY: NEON is part of the AArch64 base ISA; the sixteen
            // bytes at `chunk * 16` are inside `data`.
            let set = unsafe { nonzero_nibbles(data.as_ptr().add(chunk * 16)) };
            // A nibble where the pixel differs from the one before it.
            let before = if start == usize::MAX { 0 } else { 0xf };
            let mut edges = set ^ ((set << 4) | before);
            while edges != 0 {
                let pixel = (edges.trailing_zeros() / 4) as usize;
                let x = chunk * 16 + pixel;
                if start == usize::MAX {
                    start = x;
                } else {
                    run(start, x - 1);
                    start = usize::MAX;
                }
                edges &= !(0xfu64 << (4 * pixel));
            }
        }
        for (x, &value) in data.iter().enumerate().skip(width / 16 * 16) {
            if (value != 0) != (start != usize::MAX) {
                if start == usize::MAX {
                    start = x;
                } else {
                    run(start, x - 1);
                    start = usize::MAX;
                }
            }
        }
        if start != usize::MAX {
            run(start, width - 1);
        }
    }

    /// Nibble `k` of the result is `0xf` where byte `k` is nonzero.
    ///
    /// # Safety
    /// `at` points at sixteen readable bytes.
    #[inline]
    #[target_feature(enable = "neon")]
    unsafe fn nonzero_nibbles(at: *const u8) -> u64 {
        unsafe {
            let bytes = vld1q_u8(at);
            let set = vtstq_u8(bytes, bytes);
            vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(
                set,
            ))))
        }
    }

    #[cfg(test)]
    mod tests {
        /// Every row length up to 80 with sparse, dense and alternating
        /// pixels (runs crossing and ending on every chunk edge) against the
        /// byte scan.
        #[test]
        fn neon_row_runs_match_the_byte_scan() {
            crate::accel::conform(
                "eidos.motion.extract_regions",
                daedalus_accel::Backend::Neon64,
                || {
                    let mut state = 0x9e37_79b9_7f4a_7c15u64;
                    let mut next = |bound: u64| {
                        state ^= state << 13;
                        state ^= state >> 7;
                        state ^= state << 17;
                        state % bound
                    };
                    for width in 0..80usize {
                        for density in [0u64, 3, 50, 97, 100] {
                            for _ in 0..20 {
                                let row: std::vec::Vec<u8> = (0..width)
                                    .map(|_| {
                                        if next(100) < density {
                                            1 + next(255) as u8
                                        } else {
                                            0
                                        }
                                    })
                                    .collect();
                                let (mut want, mut got) =
                                    (std::vec::Vec::new(), std::vec::Vec::new());
                                super::super::scalar(&row, |a, b| want.push((a, b)));
                                super::for_each_run(&row, |a, b| got.push((a, b)));
                                assert_eq!(got, want, "width {width} density {density}");
                            }
                        }
                    }
                },
            );
        }
    }
}
