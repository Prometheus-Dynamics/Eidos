//! Derived luma (YUYV and packed color) on the shared vector lanes.
//!
//! [`DerivedLuma::luma`] yields one register of luma straight from the
//! source bytes: YUYV splits its even bytes off with `load2`, packed color
//! splits its channels with `load3`/`load4` and applies the eidos-frame
//! Rec.601 rule `(77 r + 150 g + 29 b) >> 8` in 16-bit lanes (the sum fits
//! `u16`, so wrapping products and a logical shift are exact). Row kernels
//! over it threshold or combine luma without materializing a luma row.

use crate::luma_vector::at_least;
use eidos_core::CvBackendKind;
use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x, dispatch};
use eidos_frame::{LumaSourceKind, PackedChannels};

/// A derived luma layout.
pub(crate) trait DerivedLuma {
    /// Source bytes per pixel.
    const BYTES: usize;
    /// Luma of pixels `x..x + V::LANES` of `src`.
    fn luma<V: U8x>(src: &[u8], x: usize) -> V;
}

/// YUYV: luma is every even byte.
pub(crate) struct Yuyv;

impl DerivedLuma for Yuyv {
    const BYTES: usize = 2;

    #[inline(always)]
    fn luma<V: U8x>(src: &[u8], x: usize) -> V {
        V::load2(&src[2 * x..2 * (x + V::LANES)])[0]
    }
}

/// UYVY: luma is every odd byte.
pub(crate) struct Uyvy;

impl DerivedLuma for Uyvy {
    const BYTES: usize = 2;

    #[inline(always)]
    fn luma<V: U8x>(src: &[u8], x: usize) -> V {
        V::load2(&src[2 * x..2 * (x + V::LANES)])[1]
    }
}

/// Packed color with `N` bytes per pixel, red at byte `R`, green at byte 1
/// and blue at byte `B`.
pub(crate) struct Packed<const N: usize, const R: usize, const B: usize>;

impl<const N: usize, const R: usize, const B: usize> DerivedLuma for Packed<N, R, B> {
    const BYTES: usize = N;

    #[inline(always)]
    fn luma<V: U8x>(src: &[u8], x: usize) -> V {
        let bytes = &src[N * x..N * (x + V::LANES)];
        if N == 3 {
            let channels = V::load3(bytes);
            rec601(channels[R], channels[1], channels[B])
        } else {
            let channels = V::load4(bytes);
            rec601(channels[R], channels[1], channels[B])
        }
    }
}

/// `(77 r + 150 g + 29 b) >> 8` per lane.
#[inline(always)]
fn rec601<V: U8x>(r: V, g: V, b: V) -> V {
    let (r, g, b) = (r.widen(), g.widen(), b.widen());
    V::narrow_sat([rec601_half(r[0], g[0], b[0]), rec601_half(r[1], g[1], b[1])])
}

#[inline(always)]
fn rec601_half<I: I16x>(r: I, g: I, b: I) -> I {
    r.wrapping_mul(I::splat(77))
        .wrapping_add(g.wrapping_mul(I::splat(150)))
        .wrapping_add(b.wrapping_mul(I::splat(29)))
        .shr_logical::<8>()
}

/// A job generic over the derived layout of its rows.
pub(crate) trait LayoutJob {
    type Output;
    fn run<L: DerivedLuma>(self) -> Self::Output;
}

/// Runs `job` for the layout of `kind`, or returns `None` for native luma.
pub(crate) fn for_layout<J: LayoutJob>(kind: LumaSourceKind, job: J) -> Option<J::Output> {
    Some(match kind {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => return None,
        LumaSourceKind::Yuyv => job.run::<Yuyv>(),
        LumaSourceKind::Uyvy => job.run::<Uyvy>(),
        LumaSourceKind::PackedColor(PackedChannels::Rgb) => job.run::<Packed<3, 0, 2>>(),
        LumaSourceKind::PackedColor(PackedChannels::Bgr) => job.run::<Packed<3, 2, 0>>(),
        LumaSourceKind::PackedColor(PackedChannels::Rgba) => job.run::<Packed<4, 0, 2>>(),
        LumaSourceKind::PackedColor(PackedChannels::Bgra) => job.run::<Packed<4, 2, 0>>(),
    })
}

/// Whether fixed thresholds of `kind` rows run on these kernels this frame.
/// Only `wide` does: x86 and NEON keep their hand-written eidos-frame rows.
/// Against those scalar rows at 2160x2880, packed color measured 0.63-0.71x
/// on an x86-64 host but 1.2-3.3x on the CM5 (the aarch64 `wide` channel
/// merge is slow); YUYV measured 0.88-0.90x on the CM5.
pub(crate) fn threshold_route(kind: LumaSourceKind) -> bool {
    crate::luma_vector::portable_simd_selected()
        && match kind {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => false,
            LumaSourceKind::Yuyv => cfg!(target_arch = "aarch64"),
            // No eidos-frame UYVY rows to keep: the vector kernel is it.
            LumaSourceKind::Uyvy => true,
            LumaSourceKind::PackedColor(_) => !cfg!(target_arch = "aarch64"),
        }
}

/// Whether grayscale arithmetic of two `kind` rows runs on these kernels
/// this frame: on AVX2 and on `wide`. At 1920x1080 on an x86-64 host the
/// AVX2 rows took 0.13-0.23x the time of the eidos-frame rows for packed
/// color (0.6-0.9x against the SSSE3/AVX2 absolute-difference rows) and
/// 0.5-0.75x for YUYV; the portable arrays took 1.2-1.9x, so they keep the
/// eidos-frame rows. On the CM5, `wide` YUYV measured 0.85-0.91x and
/// packed color 1.01-3.3x; NEON keeps its hand-written rows.
pub(crate) fn arithmetic_route(kind: LumaSourceKind) -> bool {
    let backend = crate::luma_vector::selected_backend();
    match kind {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => false,
        LumaSourceKind::Yuyv => {
            matches!(
                backend,
                CvBackendKind::X86Avx2 | CvBackendKind::PortableSimd
            )
        }
        LumaSourceKind::Uyvy => true,
        LumaSourceKind::PackedColor(_) => {
            backend == CvBackendKind::X86Avx2
                || (backend == CvBackendKind::PortableSimd && !cfg!(target_arch = "aarch64"))
        }
    }
}

/// Bytes per pixel of a derived layout.
pub(crate) fn derived_bytes(kind: LumaSourceKind) -> usize {
    match kind {
        LumaSourceKind::PackedColor(channels) => channels.bytes_per_pixel(),
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy => 2,
        LumaSourceKind::Native | LumaSourceKind::Nv12 => 1,
    }
}

/// Writes `255` where the luma of `src` is at least `level`, else `0`, over
/// `dst.len()` pixels. Returns the backend, or `None` for native luma.
pub(crate) fn threshold_row(
    kind: LumaSourceKind,
    level: u8,
    src: &[u8],
    dst: &mut [u8],
) -> Option<CvBackendKind> {
    struct Job<'a> {
        level: u8,
        src: &'a [u8],
        dst: &'a mut [u8],
    }
    struct Rows<'a, L> {
        job: Job<'a>,
        layout: core::marker::PhantomData<L>,
    }
    impl<L: DerivedLuma> U8Kernel for Rows<'_, L> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let Job { level, src, dst } = self.job;
            let width = dst.len();
            let full = width / V::LANES * V::LANES;
            for x in (0..full).step_by(V::LANES) {
                at_least(L::luma::<V>(src, x), level).store(&mut dst[x..x + V::LANES]);
            }
            for x in full..width {
                dst[x] = at_least(L::luma::<Lane1>(src, x), level).0;
            }
        }
    }
    impl<'a> LayoutJob for Job<'a> {
        type Output = CvBackendKind;
        fn run<L: DerivedLuma>(self) -> CvBackendKind {
            assert!(self.src.len() >= self.dst.len() * L::BYTES);
            dispatch(Rows::<L> {
                job: self,
                layout: core::marker::PhantomData,
            })
            .1
        }
    }
    for_layout(kind, Job { level, src, dst })
}

/// A lane-wise rule combining two luma registers.
pub(crate) trait LumaPairRule: Copy {
    fn apply<V: U8x>(self, lhs: V, rhs: V) -> V;
}

/// Writes `rule(luma(lhs), luma(rhs))` over `dst.len()` pixels, where both
/// sources have the layout of `kind`. Returns the backend, or `None` for
/// native luma.
pub(crate) fn pair_row<R: LumaPairRule>(
    kind: LumaSourceKind,
    rule: R,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> Option<CvBackendKind> {
    struct Job<'a, R> {
        rule: R,
        lhs: &'a [u8],
        rhs: &'a [u8],
        dst: &'a mut [u8],
    }
    struct Rows<'a, R, L> {
        job: Job<'a, R>,
        layout: core::marker::PhantomData<L>,
    }
    impl<R: LumaPairRule, L: DerivedLuma> U8Kernel for Rows<'_, R, L> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let Job {
                rule,
                lhs,
                rhs,
                dst,
            } = self.job;
            let width = dst.len();
            let full = width / V::LANES * V::LANES;
            for x in (0..full).step_by(V::LANES) {
                rule.apply(L::luma::<V>(lhs, x), L::luma::<V>(rhs, x))
                    .store(&mut dst[x..x + V::LANES]);
            }
            for x in full..width {
                dst[x] = rule
                    .apply(L::luma::<Lane1>(lhs, x), L::luma::<Lane1>(rhs, x))
                    .0;
            }
        }
    }
    impl<R: LumaPairRule> LayoutJob for Job<'_, R> {
        type Output = CvBackendKind;
        fn run<L: DerivedLuma>(self) -> CvBackendKind {
            let len = self.dst.len() * L::BYTES;
            assert!(self.lhs.len() >= len && self.rhs.len() >= len);
            dispatch(Rows::<R, L> {
                job: self,
                layout: core::marker::PhantomData,
            })
            .1
        }
    }
    for_layout(
        kind,
        Job {
            rule,
            lhs,
            rhs,
            dst,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [LumaSourceKind; 5] = [
        LumaSourceKind::Yuyv,
        LumaSourceKind::PackedColor(PackedChannels::Rgb),
        LumaSourceKind::PackedColor(PackedChannels::Bgr),
        LumaSourceKind::PackedColor(PackedChannels::Rgba),
        LumaSourceKind::PackedColor(PackedChannels::Bgra),
    ];

    /// The eidos-frame threshold row this route replaces.
    fn frame_threshold(kind: LumaSourceKind, level: u8, src: &[u8], width: usize) -> Vec<u8> {
        let mut dst = vec![0u8; width];
        match kind {
            LumaSourceKind::PackedColor(channels) => {
                eidos_frame::threshold_packed_luma_row_with_backend(
                    channels, level, width, src, &mut dst,
                );
            }
            _ => {
                eidos_frame::threshold_luma_strided_row_with_backend(
                    level, 2, width, src, &mut dst,
                );
            }
        }
        dst
    }

    /// The eidos-frame absolute-difference row this route replaces.
    fn frame_absdiff(kind: LumaSourceKind, lhs: &[u8], rhs: &[u8], width: usize) -> Vec<u8> {
        let mut dst = vec![0u8; width];
        let mode = eidos_frame::GrayscaleArithmeticMode::AbsDiff;
        match kind {
            LumaSourceKind::PackedColor(channels) => {
                eidos_frame::grayscale_arithmetic_packed_luma_pair_row(
                    mode, None, channels, channels, width, lhs, rhs, &mut dst,
                );
            }
            _ => {
                eidos_frame::grayscale_arithmetic_strided_row(
                    mode, None, 2, width, lhs, rhs, &mut dst,
                );
            }
        }
        dst
    }

    #[derive(Clone, Copy)]
    struct AbsDiff;
    impl LumaPairRule for AbsDiff {
        #[inline(always)]
        fn apply<V: U8x>(self, lhs: V, rhs: V) -> V {
            lhs.abs_diff(rhs)
        }
    }

    #[test]
    fn derived_rows_match_the_scalar_luma_for_every_layout_tail_and_level() {
        crate::accel::conform_all(
            &[
                ("eidos.mask.threshold", daedalus_accel::Backend::Neon32),
                ("eidos.mask.threshold", daedalus_accel::Backend::Rvv),
                ("eidos.mask.threshold", daedalus_accel::Backend::Neon64),
                ("eidos.mask.threshold", daedalus_accel::Backend::X86Avx2),
                ("eidos.mask.threshold", daedalus_accel::Backend::X86Sse2),
                ("eidos.mask.threshold_otsu", daedalus_accel::Backend::Neon32),
                ("eidos.mask.threshold_otsu", daedalus_accel::Backend::Rvv),
                ("eidos.mask.threshold_otsu", daedalus_accel::Backend::Neon64),
                (
                    "eidos.mask.threshold_otsu",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.threshold_otsu",
                    daedalus_accel::Backend::X86Sse2,
                ),
                (
                    "eidos.mask.threshold_triangle",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.mask.threshold_triangle",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.threshold_triangle",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.threshold_triangle",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.threshold_triangle",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for kind in KINDS {
                    for width in (0..70).chain([257, 1000]) {
                        let len = width * derived_bytes(kind);
                        let src: Vec<u8> = (0..len)
                            .map(|i| match i % 11 {
                                0 => 0,
                                1 => 255,
                                _ => (i * 97 + width) as u8,
                            })
                            .collect();
                        let other: Vec<u8> = (0..len).map(|i| (i * 31 + 7) as u8).collect();
                        for level in [1u8, 2, 77, 128, 254, 255] {
                            let mut dst = vec![7u8; width];
                            assert!(threshold_row(kind, level, &src, &mut dst).is_some());
                            let expected = frame_threshold(kind, level, &src, width);
                            assert_eq!(dst, expected, "{kind:?} width={width} level={level}");
                        }
                        let mut dst = vec![7u8; width];
                        assert!(pair_row(kind, AbsDiff, &src, &other, &mut dst).is_some());
                        let expected = frame_absdiff(kind, &src, &other, width);
                        assert_eq!(dst, expected, "{kind:?} width={width} absdiff");
                    }
                }
                // Every channel value of every position reaches the luma rule.
                for kind in KINDS {
                    let width = 256 * 3;
                    let src: Vec<u8> = (0..width * derived_bytes(kind))
                        .map(|i| (i / derived_bytes(kind) + i % derived_bytes(kind) * 85) as u8)
                        .collect();
                    let zero = vec![0u8; src.len()];
                    let mut dst = vec![0u8; width];
                    assert!(pair_row(kind, AbsDiff, &src, &zero, &mut dst).is_some());
                    assert_eq!(dst, frame_absdiff(kind, &src, &zero, width), "{kind:?}");
                }
            },
        );
    }
}
