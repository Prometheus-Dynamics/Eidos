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
    /// Whether [`U8x::load3`]/[`U8x::store3`] and the four-channel forms use
    /// native shuffles. Without them the portable split goes through
    /// per-pixel copies, and pure byte permutations are faster as scalar
    /// word code; kernels that only move bytes should check this.
    const FAST_CHANNEL_SPLIT: bool = false;
    /// Signed 16-bit lanes holding half of this register each.
    type I16: I16x;

    /// Zero-extends the lanes into two 16-bit registers. The split is an
    /// implementation detail; [`U8x::narrow_sat`] is its exact inverse, and
    /// lane-wise arithmetic between registers widened the same way lines up.
    fn widen(self) -> [Self::I16; 2];
    /// Packs two 16-bit registers back, clamping each lane to `0..=255`.
    fn narrow_sat(parts: [Self::I16; 2]) -> Self;
    /// Packs two 16-bit masks (lanes `0` or `-1`) into a byte mask
    /// (`0x00` or `0xFF`), with the same lane order as [`U8x::narrow_sat`].
    fn narrow_mask(parts: [Self::I16; 2]) -> Self;
    /// Reverses the lane order: lane `i` moves to lane `LANES - 1 - i`.
    fn reverse(self) -> Self;

    /// Splits `3 * LANES` packed bytes into three channel registers.
    fn load3(src: &[u8]) -> [Self; 3] {
        let mut planes = [[0u8; 32]; 3];
        for (pixel, chunk) in src[..3 * Self::LANES].chunks_exact(3).enumerate() {
            for (plane, &value) in planes.iter_mut().zip(chunk) {
                plane[pixel] = value;
            }
        }
        planes.map(|plane| Self::load(&plane))
    }
    /// Interleaves three channel registers into `3 * LANES` packed bytes.
    fn store3(channels: [Self; 3], dst: &mut [u8]) {
        let mut planes = [[0u8; 32]; 3];
        for (plane, channel) in planes.iter_mut().zip(channels) {
            channel.store(plane);
        }
        for (pixel, chunk) in dst[..3 * Self::LANES].chunks_exact_mut(3).enumerate() {
            for (value, plane) in chunk.iter_mut().zip(&planes) {
                *value = plane[pixel];
            }
        }
    }
    /// Splits `4 * LANES` packed bytes into four channel registers.
    fn load4(src: &[u8]) -> [Self; 4] {
        let mut planes = [[0u8; 32]; 4];
        for (pixel, chunk) in src[..4 * Self::LANES].chunks_exact(4).enumerate() {
            for (plane, &value) in planes.iter_mut().zip(chunk) {
                plane[pixel] = value;
            }
        }
        planes.map(|plane| Self::load(&plane))
    }
    /// Interleaves four channel registers into `4 * LANES` packed bytes.
    fn store4(channels: [Self; 4], dst: &mut [u8]) {
        let mut planes = [[0u8; 32]; 4];
        for (plane, channel) in planes.iter_mut().zip(channels) {
            channel.store(plane);
        }
        for (pixel, chunk) in dst[..4 * Self::LANES].chunks_exact_mut(4).enumerate() {
            for (value, plane) in chunk.iter_mut().zip(&planes) {
                *value = plane[pixel];
            }
        }
    }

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

/// Signed 16-bit lanes, reached by [`U8x::widen`].
#[allow(clippy::return_self_not_must_use)]
pub trait I16x: Copy + sealed::Sealed {
    /// Signed 32-bit lanes holding half of this register each.
    type I32: I32x;

    fn splat(value: i16) -> Self;
    fn wrapping_add(self, other: Self) -> Self;
    fn wrapping_sub(self, other: Self) -> Self;
    /// Low 16 bits of each lane product.
    fn wrapping_mul(self, other: Self) -> Self;
    fn min(self, other: Self) -> Self;
    fn max(self, other: Self) -> Self;
    /// Arithmetic right shift by `N` (`1..=15`).
    fn shr<const N: i32>(self) -> Self;
    /// Left shift by `N` (`0..=15`), discarding high bits.
    fn shl<const N: i32>(self) -> Self;
    /// All-ones lanes where `self == other`, zero elsewhere.
    fn eq_mask(self, other: Self) -> Self;
    /// All-ones lanes where `self > other` (signed), zero elsewhere.
    fn gt_mask(self, other: Self) -> Self;
    fn and(self, other: Self) -> Self;
    fn or(self, other: Self) -> Self;
    fn xor(self, other: Self) -> Self;
    /// Takes lanes of `if_set` where `mask` is all-ones, else of `if_clear`.
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        mask.and(if_set)
            .or(mask.xor(Self::all_ones()).and(if_clear))
    }
    fn all_ones() -> Self;
    /// Sign-extends into two 32-bit registers; [`I16x::narrow_sat`] inverts it.
    fn widen(self) -> [Self::I32; 2];
    /// Packs two 32-bit registers back, clamping to the `i16` range.
    fn narrow_sat(parts: [Self::I32; 2]) -> Self;
}

/// Signed 32-bit lanes, reached by [`I16x::widen`].
#[allow(clippy::return_self_not_must_use)]
pub trait I32x: Copy + sealed::Sealed {
    fn splat(value: i32) -> Self;
    fn wrapping_add(self, other: Self) -> Self;
    fn wrapping_sub(self, other: Self) -> Self;
    /// Low 32 bits of each lane product.
    fn wrapping_mul(self, other: Self) -> Self;
    fn min(self, other: Self) -> Self;
    fn max(self, other: Self) -> Self;
    /// All-ones lanes where `self == other`, zero elsewhere.
    fn eq_mask(self, other: Self) -> Self;
    /// All-ones lanes where `self > other` (signed), zero elsewhere.
    fn gt_mask(self, other: Self) -> Self;
    fn and(self, other: Self) -> Self;
    fn or(self, other: Self) -> Self;
    fn xor(self, other: Self) -> Self;
    /// Takes lanes of `if_set` where `mask` is all-ones, else of `if_clear`.
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        mask.and(if_set)
            .or(mask.xor(Self::all_ones()).and(if_clear))
    }
    fn all_ones() -> Self;
    /// Arithmetic right shift by `N` (`1..=31`).
    fn shr<const N: i32>(self) -> Self;
    /// Left shift by `N` (`0..=31`), discarding high bits.
    fn shl<const N: i32>(self) -> Self;
}

/// The signed 32-bit lane type reached from `V` by widening twice.
pub type I32Of<V> = <<V as U8x>::I16 as I16x>::I32;

/// Applies `f` lane by lane to three registers at 32-bit precision, then
/// narrows the results back with saturation to `0..=255`.
///
/// Each register widens into four 32-bit quarters; `f` sees matching
/// quarters of the three inputs together, so it is written as plain
/// per-pixel arithmetic on `I32x` values.
#[inline(always)]
pub fn map3_i32<V: U8x>(channels: [V; 3], f: impl Fn([I32Of<V>; 3]) -> [I32Of<V>; 3]) -> [V; 3] {
    let wide16 = channels.map(U8x::widen);
    let halves: [[[I32Of<V>; 2]; 3]; 2] = std::array::from_fn(|half| {
        let wide32 = [0, 1, 2].map(|channel| wide16[channel][half].widen());
        let quarters =
            [0, 1].map(|quarter| f([wide32[0][quarter], wide32[1][quarter], wide32[2][quarter]]));
        std::array::from_fn(|channel| [quarters[0][channel], quarters[1][channel]])
    });
    std::array::from_fn(|channel| {
        V::narrow_sat([
            I16x::narrow_sat(halves[0][channel]),
            I16x::narrow_sat(halves[1][channel]),
        ])
    })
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
    (kernel.run::<U8x16Array>(), CvBackendKind::ScalarSpecialized)
}

/// Whether the backend [`dispatch`] would select splits packed channels with
/// native shuffles ([`U8x::FAST_CHANNEL_SPLIT`]). Packed-pixel kernels check
/// this once per frame to choose between the vector and scalar routes.
pub fn fast_channel_split() -> bool {
    struct Probe;
    impl U8Kernel for Probe {
        type Output = bool;
        fn run<V: U8x>(self) -> bool {
            V::FAST_CHANNEL_SPLIT
        }
    }
    dispatch(Probe).0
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
    let mut results = vec![(CvBackendKind::ScalarSpecialized, make().run::<U8x16Array>())];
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
