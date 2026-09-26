//! One kernel body for every backend.
//!
//! A kernel is written once, generic over [`U8x`], a register of unsigned
//! 8-bit lanes. [`dispatch`] runs it on the best backend compiled in and
//! available at runtime, and reports the [`CvBackendKind`] it actually used,
//! so operation telemetry can never drift from the code that ran:
//!
//! | Backend | Enabled by | Lane type |
//! | --- | --- | --- |
//! | AVX2, then SSE2 (runtime detected) | `x86` feature | `__m256i` / `__m128i` |
//! | NEON | `neon` feature on aarch64 | `uint8x16_t` |
//! | `wide` | `simd` feature | `wide::u8x16` |
//! | portable arrays | always | `[u8; 16]`, auto-vectorized by the compiler |
//!
//! The default build uses only the portable-array backend: plain Rust with
//! no intrinsics. Row drivers such as [`map2_row`] split a row into full
//! registers plus a scalar tail, so kernels only describe the per-register
//! operation.

use eidos_core::CvBackendKind;

mod array;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "simd", not(all(feature = "neon", target_arch = "aarch64"))))]
mod portable;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

pub use array::Lane1;
pub(crate) use array::U8x16Array;

mod sealed {
    pub trait Sealed {}
}

/// A register of unsigned 8-bit lanes.
///
/// Sealed: every implementation wraps an instruction set that [`dispatch`]
/// has verified before any value of the type exists.
#[allow(clippy::return_self_not_must_use)]
pub trait U8x: Copy + sealed::Sealed {
    const LANES: usize;

    /// Loads the first `LANES` bytes of `src`, which must hold at least that
    /// many.
    fn load(src: &[u8]) -> Self;
    /// Stores to the first `LANES` bytes of `dst`, which must hold at least
    /// that many.
    fn store(self, dst: &mut [u8]);
    fn splat(value: u8) -> Self;

    fn min(self, other: Self) -> Self;
    fn max(self, other: Self) -> Self;
    fn saturating_add(self, other: Self) -> Self;
    fn saturating_sub(self, other: Self) -> Self;
    fn and(self, other: Self) -> Self;
    fn or(self, other: Self) -> Self;
    fn xor(self, other: Self) -> Self;
    /// All-ones lanes where `self == other`, zero elsewhere.
    fn eq_mask(self, other: Self) -> Self;
    /// All-ones lanes where `self > other` as unsigned, zero elsewhere.
    fn gt_mask(self, other: Self) -> Self {
        self.max(other).eq_mask(other).not()
    }
    fn not(self) -> Self {
        self.xor(Self::splat(u8::MAX))
    }
    /// `|self - other|` per lane.
    fn abs_diff(self, other: Self) -> Self {
        self.saturating_sub(other).or(other.saturating_sub(self))
    }
    /// Takes lanes of `if_set` where `mask` is all-ones, else of `if_clear`.
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        mask.and(if_set).or(mask.not().and(if_clear))
    }
}

/// A kernel written once over every lane type.
pub trait U8Kernel {
    type Output;
    fn run<V: U8x>(self) -> Self::Output;
}

/// Runs `kernel` on the best available backend and reports which one ran.
pub fn dispatch<K: U8Kernel>(kernel: K) -> (K::Output, CvBackendKind) {
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let kernel = match x86::dispatch(kernel) {
        Ok(result) => return result,
        Err(kernel) => kernel,
    };
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return (neon::run(kernel), CvBackendKind::Neon);
    #[cfg(all(feature = "simd", not(all(feature = "neon", target_arch = "aarch64"))))]
    return (
        kernel.run::<portable::WideU8>(),
        CvBackendKind::PortableSimd,
    );
    #[allow(unreachable_code)]
    (kernel.run::<U8x16Array>(), CvBackendKind::Scalar)
}

/// A lane-wise operation on one register.
pub trait Map1: Copy {
    fn apply<V: U8x>(self, value: V) -> V;
}

/// A lane-wise operation combining two registers.
pub trait Map2: Copy {
    fn apply<V: U8x>(self, lhs: V, rhs: V) -> V;
}

/// Writes `op(src)` to `dst` over their common length.
pub fn map1_row<M: Map1>(op: M, src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    struct Job<'a, M> {
        op: M,
        src: &'a [u8],
        dst: &'a mut [u8],
    }
    impl<M: Map1> U8Kernel for Job<'_, M> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            map1_lanes::<V, M>(self.op, self.src, self.dst);
        }
    }
    dispatch(Job { op, src, dst }).1
}

/// Writes `op(lhs, rhs)` to `dst` over their common length.
pub fn map2_row<M: Map2>(op: M, lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> CvBackendKind {
    struct Job<'a, M> {
        op: M,
        lhs: &'a [u8],
        rhs: &'a [u8],
        dst: &'a mut [u8],
    }
    impl<M: Map2> U8Kernel for Job<'_, M> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            map2_lanes::<V, M>(self.op, self.lhs, self.rhs, self.dst);
        }
    }
    dispatch(Job { op, lhs, rhs, dst }).1
}

/// `map1_row` on an already selected lane type, for kernels that dispatch
/// once and then loop over many rows.
#[inline(always)]
pub fn map1_lanes<V: U8x, M: Map1>(op: M, src: &[u8], dst: &mut [u8]) {
    let len = src.len().min(dst.len());
    let full = len / V::LANES * V::LANES;
    for (src, dst) in src[..full]
        .chunks_exact(V::LANES)
        .zip(dst[..full].chunks_exact_mut(V::LANES))
    {
        op.apply(V::load(src)).store(dst);
    }
    for (src, dst) in src[full..len].iter().zip(&mut dst[full..len]) {
        *dst = op.apply(Lane1(*src)).0;
    }
}

/// `map2_row` on an already selected lane type.
#[inline(always)]
pub fn map2_lanes<V: U8x, M: Map2>(op: M, lhs: &[u8], rhs: &[u8], dst: &mut [u8]) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let full = len / V::LANES * V::LANES;
    for ((lhs, rhs), dst) in lhs[..full]
        .chunks_exact(V::LANES)
        .zip(rhs[..full].chunks_exact(V::LANES))
        .zip(dst[..full].chunks_exact_mut(V::LANES))
    {
        op.apply(V::load(lhs), V::load(rhs)).store(dst);
    }
    for ((lhs, rhs), dst) in lhs[full..len]
        .iter()
        .zip(&rhs[full..len])
        .zip(&mut dst[full..len])
    {
        *dst = op.apply(Lane1(*lhs), Lane1(*rhs)).0;
    }
}

/// Runs `make()` on every backend available in this build and machine, for
/// tests that prove each backend matches the scalar reference.
#[cfg(test)]
pub(crate) fn for_each_backend<K: U8Kernel>(
    mut make: impl FnMut() -> K,
) -> Vec<(CvBackendKind, K::Output)> {
    // Backends compiled into this build push their own results below.
    #[allow(unused_mut)]
    let mut results = vec![(CvBackendKind::Scalar, make().run::<U8x16Array>())];
    #[cfg(all(feature = "simd", not(all(feature = "neon", target_arch = "aarch64"))))]
    results.push((
        CvBackendKind::PortableSimd,
        make().run::<portable::WideU8>(),
    ));
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    results.push((CvBackendKind::Neon, neon::run(make())));
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    results.extend(x86::run_each(make));
    results
}
