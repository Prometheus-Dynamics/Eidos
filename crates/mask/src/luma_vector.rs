//! Mask output rows on the shared vector lanes.
//!
//! Kernels are written once over [`U8x`] and dispatched once per row; row
//! tails run the same code on [`Lane1`]. Every helper notes the backend that
//! wrote its output with [`note`], and the per-lane rules are the scalar
//! rules, so every backend is byte-identical to the scalar rows.

use eidos_core::CvBackendKind;
use eidos_frame::backend_tally::note;
use eidos_frame::vector::{Lane1, Map1, Map2, U8Kernel, U8x, dispatch, map2_row};

/// Whether [`dispatch`] selects the portable `wide` backend on this machine.
/// Operations whose x86/NEON rows are hand-written check this once per frame
/// and use the vector kernels only where those rows do not exist.
pub(crate) fn portable_simd_selected() -> bool {
    selected_backend() == CvBackendKind::PortableSimd
}

/// The backend [`dispatch`] selects on this machine, for routes that pick
/// the vector kernels per backend once per frame.
pub(crate) fn selected_backend() -> CvBackendKind {
    struct Probe;
    impl U8Kernel for Probe {
        type Output = ();
        fn run<V: U8x>(self) {}
    }
    dispatch(Probe).1
}

/// The register width, in lanes, of the backend [`dispatch`] selects on
/// this machine.
pub(crate) fn lanes() -> usize {
    struct Probe;
    impl U8Kernel for Probe {
        type Output = usize;
        fn run<V: U8x>(self) -> usize {
            V::LANES
        }
    }
    dispatch(Probe).0
}

/// Whether [`dispatch`] selects a hardware vector backend (x86, NEON or
/// `wide`) rather than the portable arrays. Routes that only pay off with
/// real vector registers check this once per frame.
pub(crate) fn vector_hardware_selected() -> bool {
    selected_backend() != CvBackendKind::ScalarSpecialized
}

/// Whether [`dispatch`] runs native intrinsics (x86 or NEON) rather than
/// `wide` or the portable arrays. Neighborhood kernels made of unaligned
/// loads lose to the compiler-vectorized scalar rows on those, so their
/// routes check this once per frame.
pub(crate) fn native_lanes() -> bool {
    !matches!(
        selected_backend(),
        CvBackendKind::ScalarSpecialized | CvBackendKind::PortableSimd
    )
}

/// Whether a route takes its vector rows this frame: always with native
/// x86/NEON lanes, and on `wide` only where the caller's rule (`wide`) says
/// it measured faster than the scalar rows.
pub(crate) fn native_or_wide(wide: bool) -> bool {
    native_lanes() || (wide && portable_simd_selected())
}

/// The backend a route that takes the vector rows only with
/// [`native_lanes`] reports: the selected lanes, else the scalar rows.
#[cfg(test)]
pub(crate) fn native_or_scalar_backend() -> CvBackendKind {
    if native_lanes() {
        selected_backend()
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

/// `0xFF` lanes where `value >= level`, else `0`.
#[inline(always)]
pub(crate) fn at_least<V: U8x>(value: V, level: u8) -> V {
    value.max(V::splat(level)).eq_mask(value)
}

/// `0xFF` lanes where `value != 0`, else `0`: the canonical mask byte.
#[inline(always)]
pub(crate) fn nonzero<V: U8x>(value: V) -> V {
    value.eq_mask(V::splat(0)).not()
}

/// Bitwise NOT of every byte.
#[derive(Clone, Copy)]
pub(crate) struct Not;

impl Map1 for Not {
    #[inline(always)]
    fn apply<V: U8x>(self, value: V) -> V {
        value.not()
    }
}

/// `255` where the byte is `>= level`, else `0`.
#[derive(Clone, Copy)]
pub(crate) struct AtLeast(pub(crate) u8);

impl Map1 for AtLeast {
    #[inline(always)]
    fn apply<V: U8x>(self, value: V) -> V {
        at_least(value, self.0)
    }
}

/// `255` where the byte equals the value, else `0`.
#[derive(Clone, Copy)]
pub(crate) struct EqualTo(pub(crate) u8);

impl Map1 for EqualTo {
    #[inline(always)]
    fn apply<V: U8x>(self, value: V) -> V {
        value.eq_mask(V::splat(self.0))
    }
}

/// Runs `$body` for register starts `$x` covering `0..$len`, the last one
/// ending at `$len` (overlapping its predecessor), or `$tail` per column
/// when the span is shorter than a register. The loop bound keeps every
/// `x..x + LANES` slice of a `$len`-long span provably in bounds, so the
/// loads and stores carry no checks. With `offset`, the starts after the
/// first fall where `x + offset` is a multiple of `lanes`: a span that
/// begins `offset` bytes into an aligned row then stores aligned registers.
/// Overlapping blocks recompute outputs, so `$body` must be a function of
/// unchanged inputs.
macro_rules! blocks {
    ($len:expr, $lanes:expr, |$x:ident| $body:expr, |$t:ident| $tail:expr) => {
        $crate::luma_vector::blocks!($len, $lanes, 0, |$x| $body, |$t| $tail)
    };
    ($len:expr, $lanes:expr, $offset:expr, |$x:ident| $body:expr, |$t:ident| $tail:expr) => {{
        let (len, lanes, offset): (usize, usize, usize) = ($len, $lanes, $offset);
        if len >= lanes {
            let last = len - lanes;
            if last > 0 {
                let $x = 0;
                $body;
            }
            // The first start after 0 where `x + offset` is aligned.
            let mut $x = lanes - offset % lanes;
            while $x < last {
                $body;
                $x += lanes;
            }
            let $x = last;
            $body;
        } else {
            for $t in 0..len {
                $tail;
            }
        }
    }};
}
pub(crate) use blocks;

/// Register starts covering `0..len` with `lanes`-wide blocks, plus the
/// columns left for one-lane code. When a row holds at least one register
/// its tail is one more block ending at `len`, overlapping the previous
/// one, so only kernels whose output is a function of unchanged inputs (or
/// idempotent in place) may use it; shorter rows run lane by lane.
#[inline(always)]
pub(crate) fn block_starts(
    len: usize,
    lanes: usize,
) -> (impl Iterator<Item = usize>, core::ops::Range<usize>) {
    if len < lanes {
        return ((0..0).step_by(lanes).chain(None), 0..len);
    }
    let last = len - lanes;
    ((0..last).step_by(lanes).chain(Some(last)), len..len)
}

/// Rewrites `row` in place as `op(row)` and notes the backend.
pub(crate) fn map_in_place<M: Map1>(op: M, row: &mut [u8]) -> CvBackendKind {
    struct Row<'a, M> {
        op: M,
        row: &'a mut [u8],
    }
    impl<M: Map1> U8Kernel for Row<'_, M> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let full = self.row.len() / V::LANES * V::LANES;
            let (body, tail) = self.row.split_at_mut(full);
            for chunk in body.chunks_exact_mut(V::LANES) {
                self.op.apply(V::load(chunk)).store(chunk);
            }
            for value in tail {
                *value = self.op.apply(Lane1(*value)).0;
            }
        }
    }
    let pixels = row.len();
    let ((), backend) = dispatch(Row { op, row });
    note(backend, pixels);
    backend
}

/// Writes `op(lhs, rhs)` over the common length and notes the backend.
pub(crate) fn map_pair<M: Map2>(op: M, lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> CvBackendKind {
    let backend = map2_row(op, lhs, rhs, dst);
    note(backend, lhs.len().min(rhs.len()).min(dst.len()));
    backend
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_place_rows_match_the_scalar_rule_for_every_tail_and_edge_value() {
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
                for width in (0..70).chain([257, 1000]) {
                    let src: Vec<u8> = (0..width).map(|i| (i * 97 + 13 + width) as u8).collect();
                    for level in [0u8, 1, 2, 128, 254, 255] {
                        let mut at_least = src.clone();
                        map_in_place(AtLeast(level), &mut at_least);
                        let expected: Vec<u8> = src
                            .iter()
                            .map(|&v| if v >= level { 255 } else { 0 })
                            .collect();
                        assert_eq!(at_least, expected, "at least width={width} level={level}");
                        let mut equal = src.clone();
                        map_in_place(EqualTo(level), &mut equal);
                        let expected: Vec<u8> = src
                            .iter()
                            .map(|&v| if v == level { 255 } else { 0 })
                            .collect();
                        assert_eq!(equal, expected, "equal width={width} level={level}");
                    }
                }
            },
        );
    }
}
