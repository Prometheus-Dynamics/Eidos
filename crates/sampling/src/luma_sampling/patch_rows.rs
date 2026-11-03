//! Patch rows: copied with AArch64 NEON under `neon`, else
//! `copy_from_slice`. Written, untested on board.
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
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    dst.copy_from_slice(src);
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
