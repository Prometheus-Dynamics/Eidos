//! Patch rows: copied with AArch64 NEON under `neon` (and 32-bit ARM NEON
//! when `eidos_frame::armv7` finds it), with RVV under `rvv` when
//! `eidos_frame::rvv` finds V, with SSE2/AVX2 steps under `x86`, else
//! `copy_from_slice`. Written, untested on
//! board.
//!
//! A patch row is a few dozen bytes, where the platform `memcpy` spends
//! more on its call and size dispatch than on the copy: rows of 16 to 64
//! bytes move as two or four overlapping 16-byte steps, shorter rows as two
//! overlapping 8- or 4-byte words, the shortest byte by byte; longer rows
//! go to `memcpy`.

/// `dst.copy_from_slice(src)`.
///
/// # Panics
/// When the lengths differ.
#[inline]
pub(super) fn copy_row(dst: &mut [u8], src: &[u8]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return neon::copy_row(dst, src);
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    if armv7::copy_row(dst, src) {
        return;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if rvv::copy_row(dst, src) {
        return;
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if x86::copy_row(dst, src) {
        return;
    }
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    dst.copy_from_slice(src);
}

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[allow(unsafe_code)]
mod rvv {
    use core::arch::asm;

    /// Copies a row of 1 to 64 bytes with strip-mined `vle8`/`vse8` at
    /// LMUL 4 (one step from VLEN 128 up); returns false, copying nothing,
    /// for longer rows or without V, where `memcpy` does as well.
    ///
    /// # Panics
    /// When the lengths differ.
    #[inline]
    pub(super) fn copy_row(dst: &mut [u8], src: &[u8]) -> bool {
        assert_eq!(dst.len(), src.len(), "patch row lengths");
        let len = src.len();
        if !(1..=64).contains(&len) || !eidos_frame::rvv::available() {
            return false;
        }
        // SAFETY: V is present; each step reads `src[at..at + vl]` and writes
        // `dst[at..at + vl]` with `at + vl <= len`, and the rows do not
        // overlap (`&mut`).
        unsafe {
            asm!(
                ".option push",
                ".option arch, +v",
                "2:",
                "vsetvli {vl}, {n}, e8, m4, ta, ma",
                "vle8.v v8, ({s})",
                "vse8.v v8, ({d})",
                "add {s}, {s}, {vl}",
                "add {d}, {d}, {vl}",
                "sub {n}, {n}, {vl}",
                "bnez {n}, 2b",
                ".option pop",
                vl = out(reg) _,
                n = inout(reg) len => _,
                s = inout(reg) src.as_ptr() => _,
                d = inout(reg) dst.as_mut_ptr() => _,
                options(nostack),
            );
        }
        true
    }

    #[cfg(test)]
    mod tests {
        use super::copy_row;

        /// Every length up to 80 at every source and destination offset:
        /// the RVV rows copy exactly and touch nothing around them, and
        /// only rows of 1 to 64 bytes take them, only with V.
        #[test]
        fn rvv_patch_rows_copy_exactly() {
            crate::accel::conform(
                "eidos.sampling.extract_patch",
                daedalus_accel::Backend::Rvv,
                || {
                    let src: std::vec::Vec<u8> = (0..128u32).map(|i| (i * 37 + 11) as u8).collect();
                    for len in 0..80 {
                        for offset in 0..16 {
                            let mut dst = [0xa5u8; 112];
                            let taken = copy_row(
                                &mut dst[offset..offset + len],
                                &src[offset + 3..offset + 3 + len],
                            );
                            let expected = (1..=64).contains(&len) && eidos_frame::rvv::available();
                            assert_eq!(taken, expected, "len {len}");
                            if taken {
                                assert_eq!(
                                    &dst[offset..offset + len],
                                    &src[offset + 3..offset + 3 + len]
                                );
                            }
                            assert!(dst[..offset].iter().all(|&b| b == 0xa5), "len {len}");
                            assert!(dst[offset + len..].iter().all(|&b| b == 0xa5), "len {len}");
                        }
                    }
                },
            );
        }
    }
}

#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code)]
mod x86 {
    use core::arch::x86_64::*;

    /// Copies a row of 1 to 64 bytes: two or four overlapping 16-byte SSE2
    /// steps from 16 bytes (two overlapping 32-byte AVX2 steps from 33 bytes
    /// where the CPU has AVX2), two overlapping 8- or 4-byte words below,
    /// byte by byte under 4; returns false, copying nothing, for longer rows
    /// (and empty ones), where `memcpy` does as well.
    ///
    /// # Panics
    /// When the lengths differ.
    #[inline]
    pub(super) fn copy_row(dst: &mut [u8], src: &[u8]) -> bool {
        assert_eq!(dst.len(), src.len(), "patch row lengths");
        let len = src.len();
        if !(1..=64).contains(&len) {
            return false;
        }
        let (from, to) = (src.as_ptr(), dst.as_mut_ptr());
        if len > 32 && eidos_core::x86_feature_detected!("avx2") {
            // SAFETY: AVX2 is present (checked above); both steps stay
            // inside the rows (`len - 32 >= 1`), which do not overlap.
            unsafe { copy_32_to_64(to, from, len) };
            return true;
        }
        // SAFETY: SSE2 is part of the x86_64 baseline; every load reads
        // `src[at..at + k]` and every store writes `dst[at..at + k]` with
        // `at + k <= len` (the overlapping steps start at `len - k`).
        unsafe {
            if len >= 16 {
                let step = |at: usize| {
                    _mm_storeu_si128(to.add(at).cast(), _mm_loadu_si128(from.add(at).cast()))
                };
                step(0);
                if len > 32 {
                    step(16);
                    step(len - 32);
                }
                step(len - 16);
            } else if len >= 8 {
                let head = from.cast::<u64>().read_unaligned();
                let tail = from.add(len - 8).cast::<u64>().read_unaligned();
                to.cast::<u64>().write_unaligned(head);
                to.add(len - 8).cast::<u64>().write_unaligned(tail);
            } else if len >= 4 {
                let head = from.cast::<u32>().read_unaligned();
                let tail = from.add(len - 4).cast::<u32>().read_unaligned();
                to.cast::<u32>().write_unaligned(head);
                to.add(len - 4).cast::<u32>().write_unaligned(tail);
            } else {
                for k in 0..len {
                    *to.add(k) = *from.add(k);
                }
            }
        }
        true
    }

    /// Two overlapping 32-byte steps, at 0 and `len - 32`.
    ///
    /// # Safety
    /// AVX2 is present; `33 <= len <= 64` bytes are readable at `from` and
    /// writable at `to`, not overlapping.
    #[target_feature(enable = "avx2")]
    unsafe fn copy_32_to_64(to: *mut u8, from: *const u8, len: usize) {
        unsafe {
            let head = _mm256_loadu_si256(from.cast());
            let tail = _mm256_loadu_si256(from.add(len - 32).cast());
            _mm256_storeu_si256(to.cast(), head);
            _mm256_storeu_si256(to.add(len - 32).cast(), tail);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::copy_row;

        /// Every length up to 80 at every source and destination offset:
        /// the x86 rows copy exactly and touch nothing around them, and
        /// only rows of 1 to 64 bytes take them.
        #[test]
        fn x86_patch_rows_copy_exactly() {
            crate::accel::conform(
                "eidos.sampling.extract_patch",
                daedalus_accel::Backend::X86Avx2,
                || {
                    let src: std::vec::Vec<u8> = (0..128u32).map(|i| (i * 37 + 11) as u8).collect();
                    for len in 0..80 {
                        for offset in 0..16 {
                            let mut dst = [0xa5u8; 112];
                            let taken = copy_row(
                                &mut dst[offset..offset + len],
                                &src[offset + 3..offset + 3 + len],
                            );
                            assert_eq!(taken, (1..=64).contains(&len), "len {len}");
                            if taken {
                                assert_eq!(
                                    &dst[offset..offset + len],
                                    &src[offset + 3..offset + 3 + len]
                                );
                            }
                            assert!(dst[..offset].iter().all(|&b| b == 0xa5), "len {len}");
                            assert!(dst[offset + len..].iter().all(|&b| b == 0xa5), "len {len}");
                        }
                    }
                },
            );
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
#[allow(unsafe_code)]
mod armv7 {
    use core::arch::asm;

    /// Copies a row of 16 to 64 bytes as two or four overlapping 16-byte
    /// NEON steps (one asm block, `.fpu neon`); returns false, copying
    /// nothing, for other lengths or without NEON, where `memcpy` does as
    /// well.
    ///
    /// # Panics
    /// When the lengths differ.
    #[inline]
    pub(super) fn copy_row(dst: &mut [u8], src: &[u8]) -> bool {
        assert_eq!(dst.len(), src.len(), "patch row lengths");
        let len = src.len();
        if !(16..=64).contains(&len) || !eidos_frame::armv7::available() {
            return false;
        }
        // The second pair of steps (16 and `len - 32`) only past 32 bytes;
        // up to 32 they repeat the first pair's bytes.
        let (mid, back) = if len > 32 { (16, len - 32) } else { (0, 0) };
        // SAFETY: NEON is present; each step reads `src[at..at + 16]` and
        // writes `dst[at..at + 16]` with `at + 16 <= len` (`at` is 0, `mid`,
        // `back` or `len - 16`), and the rows do not overlap (`&mut`).
        unsafe {
            asm!(
                ".fpu neon",
                "vld1.8 {{d0, d1}}, [{s}]",
                "add {t}, {s}, {mid}",
                "vld1.8 {{d2, d3}}, [{t}]",
                "add {t}, {s}, {back}",
                "vld1.8 {{d4, d5}}, [{t}]",
                "add {t}, {s}, {tail}",
                "vld1.8 {{d6, d7}}, [{t}]",
                "vst1.8 {{d0, d1}}, [{d}]",
                "add {t}, {d}, {mid}",
                "vst1.8 {{d2, d3}}, [{t}]",
                "add {t}, {d}, {back}",
                "vst1.8 {{d4, d5}}, [{t}]",
                "add {t}, {d}, {tail}",
                "vst1.8 {{d6, d7}}, [{t}]",
                s = in(reg) src.as_ptr(),
                d = in(reg) dst.as_mut_ptr(),
                mid = in(reg) mid,
                back = in(reg) back,
                tail = in(reg) len - 16,
                t = out(reg) _,
                // `d` clobbers: a `q` clobber does not mark the aliased
                // `d`/`s` registers on this target.
                out("d0") _, out("d1") _, out("d2") _, out("d3") _,
                out("d4") _, out("d5") _, out("d6") _, out("d7") _,
                options(nostack, preserves_flags),
            );
        }
        true
    }

    #[cfg(test)]
    mod tests {
        use super::copy_row;

        /// Every length up to 80 at every source and destination offset:
        /// the NEON rows copy exactly and touch nothing around them, and
        /// only rows of 16 to 64 bytes take them, only with NEON.
        #[test]
        fn armv7_patch_rows_copy_exactly() {
            crate::accel::conform(
                "eidos.sampling.extract_patch",
                daedalus_accel::Backend::Neon32,
                || {
                    let src: std::vec::Vec<u8> = (0..128u32).map(|i| (i * 37 + 11) as u8).collect();
                    for len in 0..80 {
                        for offset in 0..16 {
                            let mut dst = [0xa5u8; 112];
                            let taken = copy_row(
                                &mut dst[offset..offset + len],
                                &src[offset + 3..offset + 3 + len],
                            );
                            let expected =
                                (16..=64).contains(&len) && eidos_frame::armv7::available();
                            assert_eq!(taken, expected, "len {len}");
                            if taken {
                                assert_eq!(
                                    &dst[offset..offset + len],
                                    &src[offset + 3..offset + 3 + len]
                                );
                            }
                            assert!(dst[..offset].iter().all(|&b| b == 0xa5), "len {len}");
                            assert!(dst[offset + len..].iter().all(|&b| b == 0xa5), "len {len}");
                        }
                    }
                },
            );
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code)]
mod neon {
    use core::arch::aarch64::*;

    /// `dst.copy_from_slice(src)`.
    ///
    /// # Panics
    /// When the lengths differ.
    #[inline]
    pub(super) fn copy_row(dst: &mut [u8], src: &[u8]) {
        assert_eq!(dst.len(), src.len(), "patch row lengths");
        let len = src.len();
        let (from, to) = (src.as_ptr(), dst.as_mut_ptr());
        // SAFETY: NEON is part of the AArch64 base ISA; every load reads
        // `src[at..at + k]` and every store writes `dst[at..at + k]` with
        // `at + k <= len` (the overlapping steps start at `len - k`).
        unsafe {
            if len > 64 {
                // Long rows: the platform memcpy's bulk loop is as good.
                dst.copy_from_slice(src);
            } else if len >= 16 {
                // No loop (LLVM turns a load/store loop back into a memcpy
                // call): two overlapping 16-byte steps up to 32 bytes, four up
                // to 64.
                let step = |at: usize| vst1q_u8(to.add(at), vld1q_u8(from.add(at)));
                step(0);
                if len > 32 {
                    step(16);
                    step(len - 32);
                }
                step(len - 16);
            } else if len >= 8 {
                let head = from.cast::<u64>().read_unaligned();
                let tail = from.add(len - 8).cast::<u64>().read_unaligned();
                to.cast::<u64>().write_unaligned(head);
                to.add(len - 8).cast::<u64>().write_unaligned(tail);
            } else if len >= 4 {
                let head = from.cast::<u32>().read_unaligned();
                let tail = from.add(len - 4).cast::<u32>().read_unaligned();
                to.cast::<u32>().write_unaligned(head);
                to.add(len - 4).cast::<u32>().write_unaligned(tail);
            } else {
                for k in 0..len {
                    *to.add(k) = *from.add(k);
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::copy_row;

        /// Every length up to 80 at every source and destination offset.
        #[test]
        fn neon_patch_rows_copy_exactly() {
            crate::accel::conform(
                "eidos.sampling.extract_patch",
                daedalus_accel::Backend::Neon64,
                || {
                    let src: std::vec::Vec<u8> = (0..128u32).map(|i| (i * 37 + 11) as u8).collect();
                    for len in 0..80 {
                        for offset in 0..16 {
                            let mut dst = [0xa5u8; 112];
                            copy_row(
                                &mut dst[offset..offset + len],
                                &src[offset + 3..offset + 3 + len],
                            );
                            assert_eq!(
                                &dst[offset..offset + len],
                                &src[offset + 3..offset + 3 + len]
                            );
                            assert!(dst[..offset].iter().all(|&b| b == 0xa5), "len {len}");
                            assert!(dst[offset + len..].iter().all(|&b| b == 0xa5), "len {len}");
                        }
                    }
                },
            );
        }
    }
}
