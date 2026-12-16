//! The runs of nonzero bytes in a motion mask row, for the region labeller.
//! With `neon` on aarch64 sixteen bytes a step become a 64-bit mask (a nibble
//! a byte: `cmtst`, then `shrn #4`), the run edges are its changes from the
//! previous pixel, and a trailing-zero count walks them, so a row of
//! background costs a few instructions per sixteen pixels instead of a
//! compare and branch per pixel. Written, untested on board. With `x86` on
//! x86-64 the same walk runs on byte masks: four SSE2 16-byte compares, or
//! two AVX2 32-byte ones when detected, give 64 pixels a step. With `neon`
//! on 32-bit ARM the NEON nibble mask comes from one asm block (`vtst.8`,
//! `vshrn.u16 #4`) when `eidos_frame::armv7` finds NEON; with `rvv` on
//! riscv64 `vmsne` gives a bit a byte for 64 bytes a step when
//! `eidos_frame::rvv` finds V (which implies VLEN 128 and up). Without the unit
//! both run the byte scan.

/// Calls `run(start_x, end_x)` (inclusive) for every run of nonzero bytes in
/// `data`, left to right.
#[inline]
pub(super) fn for_each_run(data: &[u8], run: impl FnMut(usize, usize)) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return neon::for_each_run(data, run);
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    return x86::for_each_run(data, run);
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    return armv7::for_each_run(data, run);
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    return rvv::for_each_run(data, run);
    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "neon", target_arch = "arm", target_os = "linux"),
        all(feature = "rvv", target_arch = "riscv64"),
        all(feature = "x86", target_arch = "x86_64")
    )))]
    scalar(data, run)
}

/// Walks the edges of one block's set-pixel mask (bit `k` set where pixel
/// `base + k` is nonzero), opening and closing runs. `start` is the open
/// run's start or `usize::MAX`; `STEP` is the bits per pixel (4 for NEON's
/// nibbles, 1 for x86 byte masks) and `BITS` the mask's width.
#[cfg(any(
    all(feature = "neon", target_arch = "aarch64"),
    all(feature = "neon", target_arch = "arm", target_os = "linux"),
    all(feature = "rvv", target_arch = "riscv64"),
    all(feature = "x86", target_arch = "x86_64")
))]
#[inline(always)]
fn walk_edges<const STEP: u32, const BITS: u32>(
    set: u64,
    base: usize,
    start: &mut usize,
    run: &mut impl FnMut(usize, usize),
) {
    let full = (1u64 << STEP) - 1;
    let before = if *start == usize::MAX { 0 } else { full };
    let mut edges = set ^ ((set << STEP) | before);
    if BITS < 64 {
        edges &= (1u64 << BITS) - 1;
    }
    while edges != 0 {
        let x = base + (edges.trailing_zeros() / STEP) as usize;
        if *start == usize::MAX {
            *start = x;
        } else {
            run(*start, x - 1);
            *start = usize::MAX;
        }
        edges &= edges - 1;
        if STEP > 1 {
            // A pixel's other bits flip together.
            edges &= !(full << ((x - base) as u32 * STEP));
        }
    }
}

/// The byte scan from `from` to the end, continuing an open run, then the
/// last run's close.
#[cfg(any(
    all(feature = "neon", target_arch = "aarch64"),
    all(feature = "neon", target_arch = "arm", target_os = "linux"),
    all(feature = "rvv", target_arch = "riscv64"),
    all(feature = "x86", target_arch = "x86_64")
))]
fn finish_bytes(data: &[u8], from: usize, mut start: usize, run: &mut impl FnMut(usize, usize)) {
    for (x, &value) in data.iter().enumerate().skip(from) {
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
        run(start, data.len() - 1);
    }
}

/// The byte scan: skip zeros, then take nonzeros.
#[cfg_attr(
    all(
        any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", target_arch = "x86_64")
        ),
        not(test)
    ),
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

/// Checks `runs` (a row in, its runs out) against [`scalar`] on every row
/// length below `max_width` at densities 0, 3, 50, 97 and 100 percent.
#[cfg(all(
    test,
    any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "neon", target_arch = "arm", target_os = "linux"),
        all(feature = "rvv", target_arch = "riscv64"),
        all(feature = "x86", target_arch = "x86_64")
    )
))]
fn check_against_bytes(max_width: usize, runs: impl Fn(&[u8], &mut std::vec::Vec<(usize, usize)>)) {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |bound: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % bound
    };
    for width in 0..max_width {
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
                let (mut want, mut got) = (std::vec::Vec::new(), std::vec::Vec::new());
                scalar(&row, |a, b| want.push((a, b)));
                runs(&row, &mut got);
                assert_eq!(got, want, "width {width} density {density}");
            }
        }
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
        let mut x = 0;
        while x + 16 <= width {
            // Background four registers at a time.
            // SAFETY: NEON is part of the AArch64 base ISA; the 64 bytes at
            // `x` are inside `data`.
            if start == usize::MAX
                && x + 64 <= width
                && unsafe { all_zero_64(data.as_ptr().add(x)) }
            {
                x += 64;
                continue;
            }
            // SAFETY: as above, for the sixteen bytes at `x`.
            let set = unsafe { nonzero_nibbles(data.as_ptr().add(x)) };
            super::walk_edges::<4, 64>(set, x, &mut start, &mut run);
            x += 16;
        }
        super::finish_bytes(data, width / 16 * 16, start, &mut run);
    }

    /// Whether 64 bytes are all zero.
    ///
    /// # Safety
    /// `at` points at 64 readable bytes.
    #[inline]
    #[target_feature(enable = "neon")]
    unsafe fn all_zero_64(at: *const u8) -> bool {
        // SAFETY: the caller's.
        let [a, b, c, d] = [0, 16, 32, 48].map(|k| unsafe { vld1q_u8(at.add(k)) });
        vmaxvq_u8(vorrq_u8(vorrq_u8(a, b), vorrq_u8(c, d))) == 0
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
        /// Every row length up to 80 at five densities (runs crossing and
        /// ending on every chunk edge) against the byte scan.
        #[test]
        fn neon_row_runs_match_the_byte_scan() {
            crate::accel::conform(
                "eidos.motion.extract_regions",
                daedalus_accel::Backend::Neon64,
                || {
                    super::super::check_against_bytes(80, |row, out| {
                        super::for_each_run(row, |a, b| out.push((a, b)))
                    })
                },
            );
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
#[allow(unsafe_code)]
mod armv7 {
    use core::arch::asm;

    /// [`super::for_each_run`] sixteen bytes a step with NEON, else the
    /// byte scan.
    pub(super) fn for_each_run(data: &[u8], mut run: impl FnMut(usize, usize)) {
        if !eidos_frame::armv7::available() {
            return super::scalar(data, run);
        }
        let width = data.len();
        eidos_frame::backend_tally::note(eidos_core::CvBackendKind::NeonArmv7, width);
        let mut start = usize::MAX;
        for chunk in 0..width / 16 {
            // SAFETY: NEON is present; the sixteen bytes at `chunk * 16` are
            // inside `data`.
            let set = unsafe { nonzero_nibbles(data.as_ptr().add(chunk * 16)) };
            super::walk_edges::<4, 64>(set, chunk * 16, &mut start, &mut run);
        }
        super::finish_bytes(data, width / 16 * 16, start, &mut run);
    }

    /// Nibble `k` of the result is `0xf` where byte `k` is nonzero.
    ///
    /// # Safety
    /// NEON is present and `at` points at sixteen readable bytes.
    #[inline]
    unsafe fn nonzero_nibbles(at: *const u8) -> u64 {
        let (lo, hi): (u32, u32);
        unsafe {
            asm!(
                ".fpu neon",
                "vld1.8 {{d0, d1}}, [{at}]",
                "vtst.8 q0, q0, q0",
                "vshrn.u16 d0, q0, #4",
                "vmov {lo}, {hi}, d0",
                at = in(reg) at,
                lo = out(reg) lo,
                hi = out(reg) hi,
                // `d` clobbers: a `q` clobber does not mark the aliased
                // `d`/`s` registers on this target.
                out("d0") _, out("d1") _,
                options(nostack, readonly, preserves_flags),
            );
        }
        u64::from(lo) | (u64::from(hi) << 32)
    }

    #[cfg(test)]
    mod tests {
        /// Every row length up to 80 at five densities against the byte scan
        /// (the byte scan itself without NEON).
        #[test]
        fn armv7_row_runs_match_the_byte_scan() {
            crate::accel::conform(
                "eidos.motion.extract_regions",
                daedalus_accel::Backend::Neon32,
                || {
                    super::super::check_against_bytes(80, |row, out| {
                        super::for_each_run(row, |a, b| out.push((a, b)))
                    })
                },
            );
        }
    }
}

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[allow(unsafe_code)]
mod rvv {
    use core::arch::asm;

    /// [`super::for_each_run`] 64 bytes a step with V, else the byte scan.
    pub(super) fn for_each_run(data: &[u8], mut run: impl FnMut(usize, usize)) {
        if !eidos_frame::rvv::available() {
            return super::scalar(data, run);
        }
        let width = data.len();
        eidos_frame::backend_tally::note(eidos_core::CvBackendKind::Rvv, width);
        let mut start = usize::MAX;
        for chunk in 0..width / 64 {
            // SAFETY: V is present; the 64 bytes at `chunk * 64` are inside
            // `data`.
            let set = unsafe { nonzero_bits(data.as_ptr().add(chunk * 64)) };
            super::walk_edges::<1, 64>(set, chunk * 64, &mut start, &mut run);
        }
        super::finish_bytes(data, width / 64 * 64, start, &mut run);
    }

    /// Bit `k` of the result is set where byte `k` is nonzero: 64 bytes at
    /// LMUL 4 (VLMAX is at least 64: the V extension implies VLEN 128 and up,
    /// Zvl128b), the compare mask's first 64 bits read as one element.
    ///
    /// # Safety
    /// V is present and `at` points at 64 readable bytes.
    #[inline]
    unsafe fn nonzero_bits(at: *const u8) -> u64 {
        let set: u64;
        unsafe {
            asm!(
                ".option push",
                ".option arch, +v",
                "li {n}, 64",
                "vsetvli zero, {n}, e8, m4, ta, ma",
                "vle8.v v8, ({at})",
                "vmsne.vi v0, v8, 0",
                "vsetivli zero, 1, e64, m1, ta, ma",
                "vmv.x.s {set}, v0",
                ".option pop",
                at = in(reg) at,
                n = out(reg) _,
                set = out(reg) set,
                options(nostack, readonly),
            );
        }
        set
    }

    #[cfg(test)]
    mod tests {
        /// Every row length up to 200 (runs on and across the 64-byte step
        /// edges) at five densities against the byte scan (the byte scan
        /// itself without V).
        #[test]
        fn rvv_row_runs_match_the_byte_scan() {
            crate::accel::conform(
                "eidos.motion.extract_regions",
                daedalus_accel::Backend::Rvv,
                || {
                    super::super::check_against_bytes(200, |row, out| {
                        super::for_each_run(row, |a, b| out.push((a, b)))
                    })
                },
            );
        }
    }
}

#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code)]
mod x86 {
    use core::arch::x86_64::*;

    /// [`super::for_each_run`] sixty-four bytes a step: four SSE2 byte
    /// compares and `pmovmskb`s make one 64-bit mask (AVX2: two).
    pub(super) fn for_each_run(data: &[u8], mut run: impl FnMut(usize, usize)) {
        let width = data.len();
        let avx2 = eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2);
        eidos_frame::backend_tally::note(
            if avx2 {
                eidos_core::CvBackendKind::X86Avx2
            } else {
                eidos_core::CvBackendKind::X86Sse2
            },
            width,
        );
        let mut start = usize::MAX;
        for block in 0..width / 64 {
            let at = block * 64;
            // SAFETY: the 64 bytes at `at` are inside `data`; SSE2 is part
            // of x86-64 and AVX2 was detected.
            let set = unsafe {
                if avx2 {
                    set_bits_avx2(data.as_ptr().add(at))
                } else {
                    set_bits_sse2(data.as_ptr().add(at))
                }
            };
            super::walk_edges::<1, 64>(set, at, &mut start, &mut run);
        }
        let mut at = width / 64 * 64;
        while at + 16 <= width {
            // SAFETY: the 16 bytes at `at` are inside `data`.
            let set = unsafe { set_bits16(data.as_ptr().add(at)) };
            super::walk_edges::<1, 16>(set, at, &mut start, &mut run);
            at += 16;
        }
        super::finish_bytes(data, at, start, &mut run);
    }

    /// Bit `k` set where byte `k` of the sixteen at `at` is nonzero.
    #[inline(always)]
    unsafe fn set_bits16(at: *const u8) -> u64 {
        unsafe {
            let zero = _mm_cmpeq_epi8(_mm_loadu_si128(at.cast()), _mm_setzero_si128());
            u64::from(!(_mm_movemask_epi8(zero) as u32) & 0xffff)
        }
    }

    /// Bit `k` set where byte `k` of the sixty-four at `at` is nonzero.
    #[inline(always)]
    unsafe fn set_bits_sse2(at: *const u8) -> u64 {
        unsafe {
            set_bits16(at)
                | set_bits16(at.add(16)) << 16
                | set_bits16(at.add(32)) << 32
                | set_bits16(at.add(48)) << 48
        }
    }

    #[target_feature(enable = "avx2")]
    unsafe fn set_bits_avx2(at: *const u8) -> u64 {
        unsafe {
            let zero = _mm256_setzero_si256();
            let low = _mm256_movemask_epi8(_mm256_cmpeq_epi8(_mm256_loadu_si256(at.cast()), zero));
            let high = _mm256_movemask_epi8(_mm256_cmpeq_epi8(
                _mm256_loadu_si256(at.add(32).cast()),
                zero,
            ));
            !(u64::from(low as u32) | u64::from(high as u32) << 32)
        }
    }

    #[cfg(test)]
    mod tests {
        /// Every row length up to 200 (each 64- and 16-byte tail) at five
        /// densities against the byte scan, on the detected path.
        #[test]
        fn x86_row_runs_match_the_byte_scan() {
            let avx2 = eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2);
            crate::accel::conform(
                "eidos.motion.extract_regions",
                if avx2 {
                    daedalus_accel::Backend::X86Avx2
                } else {
                    daedalus_accel::Backend::X86Sse2
                },
                || {
                    super::super::check_against_bytes(200, |row, out| {
                        super::for_each_run(row, |a, b| out.push((a, b)))
                    })
                },
            );
        }
    }
}
