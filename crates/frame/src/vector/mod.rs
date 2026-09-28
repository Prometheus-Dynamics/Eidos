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
    /// Reverses the order of 4-byte groups, keeping the bytes inside each
    /// group: whole 32-bit pixels move, their channels stay in order.
    /// Single-lane registers have no whole group and are returned unchanged.
    fn reverse_quads(self) -> Self {
        if Self::LANES < 4 {
            return self;
        }
        let mut lanes = [0u8; 32];
        self.store(&mut lanes);
        let mut out = [0u8; 32];
        for (group, chunk) in lanes[..Self::LANES].chunks_exact(4).rev().enumerate() {
            out[4 * group..4 * group + 4].copy_from_slice(chunk);
        }
        Self::load(&out)
    }

    /// Loads `LANES` 16-bit values in the lane order [`U8x::widen`]
    /// produces, so they line up lane by lane with a widened register.
    fn load_i16_wide(src: &[i16]) -> [Self::I16; 2] {
        if Self::LANES == 1 {
            return [Self::I16::load(src), Self::I16::splat(0)];
        }
        let half = Self::LANES / 2;
        [Self::I16::load(&src[..half]), Self::I16::load(&src[half..])]
    }
    /// Stores two 16-bit registers in widened lane order; inverse of
    /// [`U8x::load_i16_wide`].
    fn store_i16_wide(parts: [Self::I16; 2], dst: &mut [i16]) {
        if Self::LANES == 1 {
            parts[0].store(dst);
            return;
        }
        let half = Self::LANES / 2;
        parts[0].store(&mut dst[..half]);
        parts[1].store(&mut dst[half..]);
    }
    /// Loads `LANES` 32-bit values in the lane order of `widen` applied
    /// twice (`quarters[i][j]` is `self.widen()[i].widen()[j]`).
    fn load_i32_wide(src: &[i32]) -> [[I32Of<Self>; 2]; 2] {
        if Self::LANES == 1 {
            let zero = <I32Of<Self> as I32x>::splat(0);
            return [[<I32Of<Self> as I32x>::load(src), zero], [zero, zero]];
        }
        let quarter = Self::LANES / 4;
        let load = |index: usize| <I32Of<Self> as I32x>::load(&src[index * quarter..]);
        [[load(0), load(1)], [load(2), load(3)]]
    }
    /// Stores four 32-bit registers in doubly widened lane order; inverse
    /// of [`U8x::load_i32_wide`].
    fn store_i32_wide(quarters: [[I32Of<Self>; 2]; 2], dst: &mut [i32]) {
        if Self::LANES == 1 {
            quarters[0][0].store(dst);
            return;
        }
        let quarter = Self::LANES / 4;
        for (index, register) in quarters.into_iter().flatten().enumerate() {
            register.store(&mut dst[index * quarter..]);
        }
    }

    /// Splits `2 * LANES` bytes of interleaved pairs into even and odd
    /// lanes (`YUYV` luma and chroma, or interleaved `UV`).
    fn load2(src: &[u8]) -> [Self; 2] {
        split_channels(src)
    }
    /// Interleaves two registers into `2 * LANES` bytes; inverse of
    /// [`U8x::load2`].
    fn store2(channels: [Self; 2], dst: &mut [u8]) {
        merge_channels(channels, dst);
    }
    /// Splits `3 * LANES` packed bytes into three channel registers.
    fn load3(src: &[u8]) -> [Self; 3] {
        split_channels(src)
    }
    /// Interleaves three channel registers into `3 * LANES` packed bytes.
    fn store3(channels: [Self; 3], dst: &mut [u8]) {
        merge_channels(channels, dst);
    }
    /// Splits `4 * LANES` packed bytes into four channel registers.
    fn load4(src: &[u8]) -> [Self; 4] {
        split_channels(src)
    }
    /// Interleaves four channel registers into `4 * LANES` packed bytes.
    fn store4(channels: [Self; 4], dst: &mut [u8]) {
        merge_channels(channels, dst);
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
    /// Replaces each lane `i` with `table[i]`; lanes of 16 or more become 0.
    fn lookup16(self, table: &[u8; 16]) -> Self {
        let mut lanes = [0u8; 32];
        self.store(&mut lanes);
        for lane in &mut lanes[..Self::LANES] {
            *lane = table.get(usize::from(*lane)).copied().unwrap_or(0);
        }
        Self::load(&lanes)
    }
    /// Replaces each lane `i` with `table[i]`.
    fn lookup256(self, table: &[u8; 256]) -> Self {
        let mut lanes = [0u8; 32];
        self.store(&mut lanes);
        for lane in &mut lanes[..Self::LANES] {
            *lane = table[usize::from(*lane)];
        }
        Self::load(&lanes)
    }
    /// Sum of `|self - other|` over all lanes.
    fn sum_abs_diff(self, other: Self) -> u32 {
        let mut lanes = [0u8; 32];
        self.abs_diff(other).store(&mut lanes);
        lanes[..Self::LANES]
            .iter()
            .map(|&lane| u32::from(lane))
            .sum()
    }
}

/// Portable channel split behind [`U8x::load2`], [`U8x::load3`] and
/// [`U8x::load4`]: gathers each channel into a plane, then loads it.
fn split_channels<V: U8x, const N: usize>(src: &[u8]) -> [V; N] {
    let mut planes = [[0u8; 32]; N];
    for (pixel, chunk) in src[..N * V::LANES].chunks_exact(N).enumerate() {
        for (plane, &value) in planes.iter_mut().zip(chunk) {
            plane[pixel] = value;
        }
    }
    planes.map(|plane| V::load(&plane))
}

/// Inverse of [`split_channels`].
fn merge_channels<V: U8x, const N: usize>(channels: [V; N], dst: &mut [u8]) {
    let mut planes = [[0u8; 32]; N];
    for (plane, channel) in planes.iter_mut().zip(channels) {
        channel.store(plane);
    }
    for (pixel, chunk) in dst[..N * V::LANES].chunks_exact_mut(N).enumerate() {
        for (value, plane) in chunk.iter_mut().zip(&planes) {
            *value = plane[pixel];
        }
    }
}

/// Applies `op` to every lane pair of two 16-bit registers, through arrays.
fn i16_lanewise<T: I16x>(a: T, b: T, op: impl Fn(i16, i16) -> i16) -> T {
    let (mut lhs, mut rhs) = ([0i16; 16], [0i16; 16]);
    a.store(&mut lhs);
    b.store(&mut rhs);
    for (lhs, rhs) in lhs.iter_mut().zip(rhs) {
        *lhs = op(*lhs, rhs);
    }
    T::load(&lhs)
}

/// Signed 16-bit lanes, reached by [`U8x::widen`].
#[allow(clippy::return_self_not_must_use)]
pub trait I16x: Copy + sealed::Sealed {
    /// Signed 32-bit lanes holding half of this register each.
    type I32: I32x;
    const LANES: usize;

    /// Loads the first `LANES` values of `src`, in register order.
    fn load(src: &[i16]) -> Self;
    /// Stores to the first `LANES` values of `dst`, in register order.
    fn store(self, dst: &mut [i16]);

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
    /// High 16 bits of each signed lane product.
    fn mul_high(self, other: Self) -> Self {
        i16_lanewise(self, other, |a, b| {
            ((i32::from(a) * i32::from(b)) >> 16) as i16
        })
    }
    /// High 16 bits of each lane product, reading the lanes as `u16`.
    fn mul_high_unsigned(self, other: Self) -> Self {
        i16_lanewise(self, other, |a, b| {
            ((u32::from(a as u16) * u32::from(b as u16)) >> 16) as i16
        })
    }
    /// Multiplies lanes to 32 bits and adds neighbours: output lane `i` is
    /// `self[2i] * other[2i] + self[2i + 1] * other[2i + 1]`, wrapping.
    fn mul_add_pairs(self, other: Self) -> Self::I32 {
        let (mut lhs, mut rhs) = ([0i16; 16], [0i16; 16]);
        self.store(&mut lhs);
        other.store(&mut rhs);
        let product = |lane: usize| i32::from(lhs[lane]) * i32::from(rhs[lane]);
        let sums: [i32; 8] =
            std::array::from_fn(|pair| product(2 * pair).wrapping_add(product(2 * pair + 1)));
        Self::I32::load(&sums)
    }
    /// Sign-extends into two 32-bit registers; [`I16x::narrow_sat`] inverts it.
    fn widen(self) -> [Self::I32; 2];
    /// Packs two 32-bit registers back, clamping to the `i16` range.
    fn narrow_sat(parts: [Self::I32; 2]) -> Self;
}

/// Signed 32-bit lanes, reached by [`I16x::widen`].
#[allow(clippy::return_self_not_must_use)]
pub trait I32x: Copy + sealed::Sealed {
    /// Single-precision lanes in the same positions.
    type F32: F32x<I32 = Self>;
    const LANES: usize;

    /// Loads the first `LANES` values of `src`, in register order.
    fn load(src: &[i32]) -> Self;
    /// Stores to the first `LANES` values of `dst`, in register order.
    fn store(self, dst: &mut [i32]);
    /// Converts each lane to the nearest `f32`, exactly like `as f32`.
    fn to_f32(self) -> Self::F32;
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

/// Single-precision lanes, reached by [`I32x::to_f32`].
///
/// Arithmetic is IEEE-754 binary32 on every backend and never fused, so a
/// kernel matches scalar `f32` code operation for operation. `min`/`max`
/// are specified only for inputs that are not NaN and not zeros of opposite
/// sign; backends differ on those.
#[allow(clippy::return_self_not_must_use)]
pub trait F32x: Copy + sealed::Sealed {
    /// The 32-bit integer lanes in the same positions (and mask type).
    type I32: I32x<F32 = Self>;
    const LANES: usize;

    fn splat(value: f32) -> Self;
    /// Loads the first `LANES` values of `src`, in register order.
    fn load(src: &[f32]) -> Self;
    /// Stores to the first `LANES` values of `dst`, in register order.
    fn store(self, dst: &mut [f32]);
    fn add(self, other: Self) -> Self;
    fn sub(self, other: Self) -> Self;
    fn mul(self, other: Self) -> Self;
    fn div(self, other: Self) -> Self;
    /// Correctly rounded square root, like `f32::sqrt`.
    fn sqrt(self) -> Self;
    fn min(self, other: Self) -> Self;
    fn max(self, other: Self) -> Self;
    fn abs(self) -> Self;
    /// All-ones 32-bit lanes where `self == other`, zero elsewhere.
    fn eq_mask(self, other: Self) -> Self::I32;
    /// All-ones 32-bit lanes where `self > other`, zero elsewhere.
    fn gt_mask(self, other: Self) -> Self::I32;
    /// All-ones 32-bit lanes where `self >= other`, zero elsewhere.
    fn ge_mask(self, other: Self) -> Self::I32;
    /// Takes lanes of `if_set` where `mask` is all-ones, else of `if_clear`.
    fn select(mask: Self::I32, if_set: Self, if_clear: Self) -> Self;
    /// Truncates toward zero, like `as i32` for values inside the `i32`
    /// range (out-of-range lanes are unspecified).
    fn to_i32_trunc(self) -> Self::I32;
}

/// The single-precision lane type reached from `V` by widening twice.
pub type F32Of<V> = <I32Of<V> as I32x>::F32;

/// The signed 32-bit lane type reached from `V` by widening twice.
pub type I32Of<V> = <<V as U8x>::I16 as I16x>::I32;

/// A per-pixel transform of three channels at 32-bit precision, written
/// once for every lane type; [`map3_i32`] applies it to whole registers.
pub trait Map3I32: Copy {
    fn map<V: U8x>(self, channels: [I32Of<V>; 3]) -> [I32Of<V>; 3];
}

/// Applies `map` to matching 32-bit quarters of three registers, then
/// narrows the results back with saturation to `0..=255`.
///
/// The transform is a trait impl, not a closure: closures and array adaptors
/// are separate functions that LLVM does not always inline into the
/// `target_feature` entry, and intrinsics outside it compile to calls.
#[inline(always)]
pub fn map3_i32<V: U8x, M: Map3I32>(map: M, [a, b, c]: [V; 3]) -> [V; 3] {
    let ([a0, a1], [b0, b1], [c0, c1]) = (a.widen(), b.widen(), c.widen());
    let low = map3_half::<V, M>(map, a0, b0, c0);
    let high = map3_half::<V, M>(map, a1, b1, c1);
    [
        V::narrow_sat([low[0], high[0]]),
        V::narrow_sat([low[1], high[1]]),
        V::narrow_sat([low[2], high[2]]),
    ]
}

#[inline(always)]
fn map3_half<V: U8x, M: Map3I32>(map: M, a: V::I16, b: V::I16, c: V::I16) -> [V::I16; 3] {
    let ([a0, a1], [b0, b1], [c0, c1]) = (a.widen(), b.widen(), c.widen());
    let low = map.map::<V>([a0, b0, c0]);
    let high = map.map::<V>([a1, b1, c1]);
    [
        I16x::narrow_sat([low[0], high[0]]),
        I16x::narrow_sat([low[1], high[1]]),
        I16x::narrow_sat([low[2], high[2]]),
    ]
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
