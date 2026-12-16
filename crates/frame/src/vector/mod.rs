//! One kernel body for every backend.
//!
//! A kernel is written once, generic over [`U8x`], a register of unsigned
//! 8-bit lanes. [`dispatch`] runs it on the best backend compiled in and
//! available at runtime, and reports the [`CvBackendKind`] it actually used,
//! so operation telemetry can never drift from the code that ran:
//!
//! | Backend | Enabled by | Lane type |
//! | --- | --- | --- |
//! | AVX2 with FMA, then SSE2 (runtime detected) | `x86` feature | `__m256i` / `__m128i` |
//! | NEON | `neon` feature on aarch64 | `uint8x16_t` |
//! | NEON (runtime detected) | `neon` feature on 32-bit ARM Linux | two `d` registers (`f64` pairs), asm per primitive |
//! | RVV 1.0 (runtime detected) | `rvv` feature on riscv64 | 32 bytes in memory, asm per primitive |
//! | `wide` | `simd` feature | `wide::u8x16` |
//! | portable arrays | always | `[u8; 16]`, auto-vectorized by the compiler |
//!
//! The default build uses only the portable-array backend: plain Rust with
//! no intrinsics. Row drivers such as [`map2_row`] split a row into full
//! registers plus a scalar tail, so kernels only describe the per-register
//! operation.
//!
//! Every primitive is exact on every backend; they differ only in speed.
//! Where a backend has no native form it runs the trait's portable default,
//! and each native form below was kept only where it measured faster:
//!
//! | Primitive | AVX2 | SSE2 | NEON | `wide` | RVV |
//! | --- | --- | --- | --- | --- | --- |
//! | `unzip` / `zip`, `load2` / `store2` | pack + permute / unpack + permute | pack / unpack | `uzp` / `zip`, `ld2` / `st2` | pack / unpack | `vlseg2` + `vslideup` / widening add, `vlseg2` / `vsseg2` |
//! | `load3` / `store3` | `pshufb` | unpack cascade | `ld3` / `st3` | unpack cascade (store: x86 only) | `vlseg3` / `vsseg3` |
//! | `load4` | `pshufb` + transpose | two `unzip` rounds | two `uzp` rounds | two `unzip` rounds | `vlseg4` |
//! | `store4` | portable | portable | `st4` | two `zip` rounds | `vsseg4` |
//! | `pair_sums` | `pmaddubsw` + permute | mask, shift, add | `uaddlp` | mask, shift, add | `vlseg2` + `vwaddu` |
//! | `any` / `first_set_lane` | `vptest` / movemask | movemask | `umaxv` / `shrn` mask | movemask | `vmsne` + `vfirst` |
//! | `lookup16` / `lookup256` | `pshufb` | portable | `tbl` | `swizzle` / portable | `vrgather` / `vluxei8` |
//! | `I16x::shr_logical` | `vpsrlw` | `psrlw` | `ushr` | `u16x8` shift | `vsrl` |
//! | `F32x::mul_add` | `vfmadd` (needs FMA) | exact scalar per lane | `fmla` | exact scalar per lane | `vfmadd` |
//! | `F32x::round_half_away` | portable | portable | `fcvtas` | portable | `vfcvt` with `frm` = RMM |
//! | `I32x::gather_u32` / `gather_u16` | `vpgatherdd` | portable | portable | portable | `vluxei32` |
//! | `I32x::gather_u8` | portable | portable | portable | portable | `vluxei32` |
//! | `reverse_triples` | `pshufb` + half permutes | portable | `tbl` (three registers) | portable | `vlseg3` + `vrgather` + `vsseg3` |
//! | `zip_quads` / `unzip_quads` | `punpck*dq` / `shufps`, + permute | `punpck*dq` / `shufps` | `zip` / `uzp` `.4s` | portable | widening add / `vlseg2e32` + `vslideup` |
//! | `concat_shift` | `palignr` + half permute | byte shifts + `por` | `ext` | portable | `vslidedown` + `vslideup` |
//! | `transpose` | half permutes + in-half unpacks | `zip` rounds | `zip` rounds | `zip` rounds | strided loads (`vlse8`) |
//! | `transpose_tile` | half-row loads + in-half unpacks | `transpose` | `transpose` | `transpose` | strided loads (`vlse8`) |
//! | `transpose_quads` | `punpck*dq` / `punpck*qdq` + half permutes | `zip_quads` rounds | `zip_quads` rounds | `zip_quads` rounds | strided loads (`vlse32`) |
//! | `I32x::load_bytes` / `store_bytes` | unaligned load / store | unaligned load / store | `ld1` / `st1` | portable | `vle8` / `vse8` |
//!
//! [`F64x`] (double-precision lanes, reached by [`F32x::F64`]) is native
//! with four lanes on AVX2 and RVV and two on SSE2 and NEON (`vcvtpd2ps`,
//! `cvtpd2ps`, `fcvtn` and `vfncvt` narrow in `store_f32`); 32-bit ARM NEON
//! has no `f64` lanes and runs the two-lane portable arrays, like `wide`.
//!
//! The portable `store4` merge compiles to unpacks that matched or beat
//! both two rounds of `zip` and AVX2 `pshufb`, except under `wide` on
//! aarch64; there the `store3` uncascade also loses to the portable merge.
//! AVX2 byte gathers lost to the scalar-index loop on remap-like reads, and
//! the 32-bit gather only ties it on Zen 3. An eight-byte `vpgatherdq`
//! tap read beat the per-lane loop 1.6-1.9x in isolation but made the AVX2
//! bilinear warps 1.1x slower, so the layer has no such gather. `wide`
//! keeps the portable shuffles: a
//! 32-bit cast `zip_quads` measured no faster, and the buffered
//! `concat_shift` already matches shifted loads there. The portable
//! `reverse_triples` is `load3` / `reverse` / `store3`, 2.4-3.3x faster than
//! reordering bytes through a buffer on `wide` and the arrays.
//!
//! The rounds of `zip` behind the portable transposes are already native
//! unpacks on SSE2, NEON and `wide`. On AVX2 each `zip` pays two half
//! permutes; the native `transpose` keeps one permute round (1.6x faster
//! than `zip` rounds on Zen 3), `transpose_quads` needs 24 shuffles per
//! 8x8 tile instead of 48 (2.3x), and `transpose_tile` loads 16-byte row
//! halves straight into the paired registers, so it needs no permutes and
//! never holds more than 16 registers (1.8x faster than `transpose`, whose
//! 32 registers spill).

use eidos_core::CvBackendKind;

#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
mod armv7;
mod array;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "simd", not(all(feature = "neon", target_arch = "aarch64"))))]
mod portable;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

pub use array::Lane1;
pub(crate) use array::U8x16Array;

mod sealed {
    pub trait Sealed {}
}

/// The widest register on any backend, in lanes.
pub const MAX_LANES: usize = 32;

/// Where the rows of a tile lie in a buffer: row `i` starts at byte
/// `first + i * step`. A negative `step` walks the rows bottom-up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileRows {
    pub first: usize,
    pub step: isize,
}

impl TileRows {
    /// Proves that `count` rows of `width` bytes lie inside a buffer of
    /// `len` bytes: the rows are an arithmetic progression, so checking
    /// the first and the last bounds them all.
    ///
    /// # Panics
    /// If a row leaves the buffer or an offset overflows.
    #[inline(always)]
    pub(crate) fn check(self, count: usize, width: usize, len: usize) {
        let inside = |offset: usize| offset.checked_add(width).is_some_and(|end| end <= len);
        let last = isize::try_from(count.saturating_sub(1))
            .ok()
            .and_then(|rows| rows.checked_mul(self.step))
            .and_then(|span| self.first.checked_add_signed(span));
        assert!(
            count == 0 || (inside(self.first) && last.is_some_and(inside)),
            "tile rows leave the buffer"
        );
    }
    /// The start of row `index`, for an index [`TileRows::check`] covered.
    #[inline(always)]
    pub(crate) fn offset(self, index: usize) -> usize {
        self.first
            .wrapping_add_signed((index as isize).wrapping_mul(self.step))
    }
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
    #[inline(always)]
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
    /// Reverses the order of the `LANES` three-byte pixels packed in the
    /// `3 * LANES` bytes of `block`, keeping the bytes inside each pixel:
    /// output pixel `i` is input pixel `LANES - 1 - i`.
    #[inline(always)]
    fn reverse_triples(block: [Self; 3]) -> [Self; 3] {
        reverse_triples_portable(block)
    }
    /// Interleaves the 4-byte groups of `a` and `b` (`a0 b0 a1 b1 ...`, each
    /// a whole 32-bit group) and returns the `2 * LANES` bytes as `[first
    /// LANES, last LANES]`: [`U8x::zip`] on 32-bit elements. Registers of
    /// fewer than four lanes have no whole group and return `[a, b]`.
    #[inline(always)]
    fn zip_quads(a: Self, b: Self) -> [Self; 2] {
        zip_quads_portable(a, b)
    }
    /// Splits the 4-byte groups of `a` followed by `b` into those at even
    /// and at odd group positions: `[even, odd]`, [`U8x::unzip`] on 32-bit
    /// elements and the inverse of [`U8x::zip_quads`]. Registers of fewer
    /// than four lanes return `[a, b]`.
    #[inline(always)]
    fn unzip_quads(a: Self, b: Self) -> [Self; 2] {
        unzip_quads_portable(a, b)
    }
    /// Transposes the `LANES` x `LANES` byte matrix held in
    /// `rows[..LANES]`: afterwards lane `j` of `rows[i]` is what lane `i`
    /// of `rows[j]` was. Rows from `LANES` on are left as they are, so one
    /// [`MAX_LANES`]-row tile serves every backend; a one-lane register is
    /// its own transpose.
    #[inline(always)]
    fn transpose(rows: &mut [Self; MAX_LANES]) {
        transpose_zips(rows);
    }
    /// Transposes the `LANES / 4` x `LANES / 4` matrix of 4-byte groups
    /// held in `rows[..LANES / 4]`: afterwards group `j` of `rows[i]` is
    /// what group `i` of `rows[j]` was, its bytes in order. Rows from
    /// `LANES / 4` on are left as they are; registers of fewer than four
    /// lanes have no whole group and are unchanged.
    #[inline(always)]
    fn transpose_quads(rows: &mut [Self; MAX_LANES / 4]) {
        transpose_quads_zips(rows);
    }
    /// [`U8x::transpose`] from memory to memory: loads the `LANES` rows of
    /// `LANES` bytes that `src_rows` places in `src`, and stores row `j` of
    /// the transpose (byte `i` of it is byte `j` of source row `i`) where
    /// `dst_rows` places row `j` in `dst`. Native forms may load and store
    /// in any order and width; the tile never needs to sit in registers
    /// whole, which a register array of [`MAX_LANES`] rows does not allow
    /// on AVX2.
    ///
    /// # Panics
    /// If a row leaves its buffer.
    #[inline(always)]
    fn transpose_tile(src: &[u8], src_rows: TileRows, dst: &mut [u8], dst_rows: TileRows) {
        let lanes = Self::LANES;
        src_rows.check(lanes, lanes, src.len());
        dst_rows.check(lanes, lanes, dst.len());
        let mut rows = [Self::splat(0); MAX_LANES];
        for (index, row) in rows[..lanes].iter_mut().enumerate() {
            *row = Self::load(&src[src_rows.offset(index)..]);
        }
        Self::transpose(&mut rows);
        for (index, row) in rows[..lanes].iter().enumerate() {
            row.store(&mut dst[dst_rows.offset(index)..]);
        }
    }
    /// Lanes `K..K + LANES` of the `2 * LANES` lanes of `a` followed by
    /// `b`: `a` shifted down by `K` lanes with the low lanes of `b` shifted
    /// in. `K` ranges over `0..=LANES` (`0` is `a`, `LANES` is `b`). The
    /// shift spans the whole register on every backend, including across
    /// the 128-bit halves of AVX2. For the neighbours of a register `b`
    /// at `x`, `concat_shift::<K>(b, next)` holds the lanes at `x + K` and
    /// [`U8x::concat_shift_back`] those at `x - K`.
    ///
    /// # Panics
    /// If `K > LANES`.
    #[inline(always)]
    fn concat_shift<const K: usize>(a: Self, b: Self) -> Self {
        concat_shift_lanes(a, b, K)
    }
    /// Lanes `LANES - K..2 * LANES - K` of `a` followed by `b`:
    /// `concat_shift::<{LANES - K}>`, spelled from the other end because a
    /// const generic cannot depend on `LANES`. For `prev` at `x - LANES`
    /// and `b` at `x`, it holds the lanes at `x - K`.
    ///
    /// # Panics
    /// If `K > LANES`.
    #[inline(always)]
    fn concat_shift_back<const K: usize>(a: Self, b: Self) -> Self {
        concat_shift_lanes(a, b, Self::LANES.wrapping_sub(K))
    }

    /// Loads `LANES` 16-bit values in the lane order [`U8x::widen`]
    /// produces, so they line up lane by lane with a widened register.
    #[inline(always)]
    fn load_i16_wide(src: &[i16]) -> [Self::I16; 2] {
        if Self::LANES == 1 {
            return [Self::I16::load(src), Self::I16::splat(0)];
        }
        let half = Self::LANES / 2;
        [Self::I16::load(&src[..half]), Self::I16::load(&src[half..])]
    }
    /// Stores two 16-bit registers in widened lane order; inverse of
    /// [`U8x::load_i16_wide`].
    #[inline(always)]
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
    #[inline(always)]
    fn load_i32_wide(src: &[i32]) -> [[I32Of<Self>; 2]; 2] {
        type I<V> = I32Of<V>;
        if Self::LANES == 1 {
            let zero = I::<Self>::splat(0);
            return [[I::<Self>::load(src), zero], [zero, zero]];
        }
        let quarter = Self::LANES / 4;
        [
            [I::<Self>::load(src), I::<Self>::load(&src[quarter..])],
            [
                I::<Self>::load(&src[2 * quarter..]),
                I::<Self>::load(&src[3 * quarter..]),
            ],
        ]
    }
    /// Stores four 32-bit registers in doubly widened lane order; inverse
    /// of [`U8x::load_i32_wide`].
    #[inline(always)]
    fn store_i32_wide(quarters: [[I32Of<Self>; 2]; 2], dst: &mut [i32]) {
        if Self::LANES == 1 {
            quarters[0][0].store(dst);
            return;
        }
        let quarter = Self::LANES / 4;
        let [[q0, q1], [q2, q3]] = quarters;
        q0.store(dst);
        q1.store(&mut dst[quarter..]);
        q2.store(&mut dst[2 * quarter..]);
        q3.store(&mut dst[3 * quarter..]);
    }
    /// Loads `LANES` floats in the lane order of [`U8x::load_i32_wide`], so
    /// they line up with `to_f32` of doubly widened lanes.
    #[inline(always)]
    fn load_f32_wide(src: &[f32]) -> [[F32Of<Self>; 2]; 2] {
        type F<V> = F32Of<V>;
        if Self::LANES == 1 {
            let zero = F::<Self>::splat(0.0);
            return [[F::<Self>::load(src), zero], [zero, zero]];
        }
        let quarter = Self::LANES / 4;
        [
            [F::<Self>::load(src), F::<Self>::load(&src[quarter..])],
            [
                F::<Self>::load(&src[2 * quarter..]),
                F::<Self>::load(&src[3 * quarter..]),
            ],
        ]
    }
    /// Stores four float registers in doubly widened lane order; inverse of
    /// [`U8x::load_f32_wide`].
    #[inline(always)]
    fn store_f32_wide(quarters: [[F32Of<Self>; 2]; 2], dst: &mut [f32]) {
        if Self::LANES == 1 {
            quarters[0][0].store(dst);
            return;
        }
        let quarter = Self::LANES / 4;
        let [[q0, q1], [q2, q3]] = quarters;
        q0.store(dst);
        q1.store(&mut dst[quarter..]);
        q2.store(&mut dst[2 * quarter..]);
        q3.store(&mut dst[3 * quarter..]);
    }

    /// Splits the `2 * LANES` bytes of `a` followed by `b` into the bytes
    /// at even and at odd positions: `[even, odd]`. [`U8x::zip`] inverts it.
    #[inline(always)]
    fn unzip(a: Self, b: Self) -> [Self; 2] {
        let mut bytes = [0u8; 64];
        a.store(&mut bytes);
        b.store(&mut bytes[Self::LANES..]);
        let (mut even, mut odd) = ([0u8; 32], [0u8; 32]);
        for lane in 0..Self::LANES {
            even[lane] = bytes[2 * lane];
            odd[lane] = bytes[2 * lane + 1];
        }
        [Self::load(&even), Self::load(&odd)]
    }
    /// Interleaves `a` and `b` lane by lane (`a0 b0 a1 b1 ...`) and returns
    /// the `2 * LANES` bytes as `[first LANES, last LANES]`.
    #[inline(always)]
    fn zip(a: Self, b: Self) -> [Self; 2] {
        let (mut lhs, mut rhs) = ([0u8; 32], [0u8; 32]);
        a.store(&mut lhs);
        b.store(&mut rhs);
        let mut bytes = [0u8; 64];
        for lane in 0..Self::LANES {
            bytes[2 * lane] = lhs[lane];
            bytes[2 * lane + 1] = rhs[lane];
        }
        [Self::load(&bytes), Self::load(&bytes[Self::LANES..])]
    }
    /// Sums adjacent byte pairs of `self` followed by `next`: lane `i` of the
    /// result is `x[2i] + x[2i + 1]` over those `2 * LANES` bytes, in the
    /// lane order [`U8x::widen`] produces. `narrow_sat` of the result holds
    /// sum `i` in lane `i`, and it lines up with any widened register.
    #[inline(always)]
    fn pair_sums(self, next: Self) -> [Self::I16; 2] {
        let [even, odd] = Self::unzip(self, next);
        let ([even0, even1], [odd0, odd1]) = (even.widen(), odd.widen());
        [even0.wrapping_add(odd0), even1.wrapping_add(odd1)]
    }

    /// Splits `2 * LANES` bytes of interleaved pairs into even and odd
    /// lanes (`YUYV` luma and chroma, or interleaved `UV`).
    #[inline(always)]
    fn load2(src: &[u8]) -> [Self; 2] {
        Self::unzip(Self::load(src), Self::load(&src[Self::LANES..]))
    }
    /// Interleaves two registers into `2 * LANES` bytes; inverse of
    /// [`U8x::load2`].
    #[inline(always)]
    fn store2(channels: [Self; 2], dst: &mut [u8]) {
        let [low, high] = Self::zip(channels[0], channels[1]);
        low.store(dst);
        high.store(&mut dst[Self::LANES..]);
    }
    /// Splits `3 * LANES` packed bytes into three channel registers.
    #[inline(always)]
    fn load3(src: &[u8]) -> [Self; 3] {
        split_channels(src)
    }
    /// Interleaves three channel registers into `3 * LANES` packed bytes.
    #[inline(always)]
    fn store3(channels: [Self; 3], dst: &mut [u8]) {
        merge_channels(channels, dst);
    }
    /// Splits `4 * LANES` packed bytes into four channel registers.
    #[inline(always)]
    fn load4(src: &[u8]) -> [Self; 4] {
        split_channels(src)
    }
    /// Interleaves four channel registers into `4 * LANES` packed bytes.
    #[inline(always)]
    fn store4(channels: [Self; 4], dst: &mut [u8]) {
        merge_channels(channels, dst);
    }

    /// The register's bits as 32-bit lanes: lane `k` holds the
    /// little-endian bytes `4k..4k + 4`, as [`I32x::load_bytes`] reads
    /// them. A one-lane register zero-extends its byte. Native backends
    /// reinterpret the register in place.
    #[inline(always)]
    fn to_i32_bits(self) -> I32Of<Self> {
        let mut bytes = [0u8; 32];
        self.store(&mut bytes);
        if Self::LANES < 4 {
            return I32Of::<Self>::load(&[i32::from(bytes[0]); 8]);
        }
        I32Of::<Self>::load_bytes(&bytes)
    }
    /// The inverse of [`U8x::to_i32_bits`]: the lanes' little-endian bytes in
    /// order. A one-lane register keeps the low byte of its lane.
    #[inline(always)]
    fn from_i32_bits(bits: I32Of<Self>) -> Self {
        let mut bytes = [0u8; 32];
        if Self::LANES < 4 {
            let mut lanes = [0i32; 8];
            bits.store(&mut lanes);
            bytes[0] = lanes[0] as u8;
        } else {
            bits.store_bytes(&mut bytes);
        }
        Self::load(&bytes)
    }

    /// Whether any lane is non-zero.
    #[inline(always)]
    fn any(self) -> bool {
        self.first_set_lane().is_some()
    }
    /// The index of the first non-zero lane, in load order.
    #[inline(always)]
    fn first_set_lane(self) -> Option<usize> {
        let mut lanes = [0u8; 32];
        self.store(&mut lanes);
        lanes[..Self::LANES].iter().position(|&lane| lane != 0)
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
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        self.max(other).eq_mask(other).not()
    }
    #[inline(always)]
    fn not(self) -> Self {
        self.xor(Self::splat(u8::MAX))
    }
    /// `|self - other|` per lane.
    #[inline(always)]
    fn abs_diff(self, other: Self) -> Self {
        self.saturating_sub(other).or(other.saturating_sub(self))
    }
    /// Takes lanes of `if_set` where `mask` is all-ones, else of `if_clear`.
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        mask.and(if_set).or(mask.not().and(if_clear))
    }
    /// Replaces each lane `i` with `table[i]`; lanes of 16 or more become 0.
    #[inline(always)]
    fn lookup16(self, table: &[u8; 16]) -> Self {
        let mut lanes = [0u8; 32];
        self.store(&mut lanes);
        for lane in &mut lanes[..Self::LANES] {
            *lane = table.get(usize::from(*lane)).copied().unwrap_or(0);
        }
        Self::load(&lanes)
    }
    /// Replaces each lane `i` with `table[i]`.
    #[inline(always)]
    fn lookup256(self, table: &[u8; 256]) -> Self {
        let mut lanes = [0u8; 32];
        self.store(&mut lanes);
        for lane in &mut lanes[..Self::LANES] {
            *lane = table[usize::from(*lane)];
        }
        Self::load(&lanes)
    }
    /// Sum of `|self - other|` over all lanes.
    #[inline(always)]
    fn sum_abs_diff(self, other: Self) -> u32 {
        let mut lanes = [0u8; 32];
        self.abs_diff(other).store(&mut lanes);
        lanes[..Self::LANES]
            .iter()
            .map(|&lane| u32::from(lane))
            .sum()
    }
    /// Number of set bits (`0..=8`) in each byte lane.
    #[inline(always)]
    fn popcount(self) -> Self {
        let mut lanes = [0u8; MAX_LANES];
        self.store(&mut lanes);
        for lane in &mut lanes[..Self::LANES] {
            *lane = lane.count_ones() as u8;
        }
        Self::load(&lanes)
    }
    /// Packs eight lane masks (`0x00` or `0xFF`, as returned by `eq_mask` /
    /// `gt_mask`) into one byte per lane: `masks[0]` becomes bit 7 down to
    /// `masks[7]` in bit 0.
    #[inline(always)]
    fn pack_mask_bits(masks: [Self; 8]) -> Self {
        let b0 = masks[0].and(Self::splat(0x80));
        let b1 = masks[1].and(Self::splat(0x40));
        let b2 = masks[2].and(Self::splat(0x20));
        let b3 = masks[3].and(Self::splat(0x10));
        let b4 = masks[4].and(Self::splat(0x08));
        let b5 = masks[5].and(Self::splat(0x04));
        let b6 = masks[6].and(Self::splat(0x02));
        let b7 = masks[7].and(Self::splat(0x01));
        b0.or(b1).or(b2.or(b3)).or(b4.or(b5).or(b6.or(b7)))
    }
    /// Zero-extends the lanes and stores them as `LANES` unsigned 16-bit
    /// values in load order.
    #[inline(always)]
    fn store_u16(self, dst: &mut [u16]) {
        assert!(dst.len() >= Self::LANES);
        let mut lanes = [0u8; MAX_LANES];
        self.store(&mut lanes);
        for (d, &v) in dst[..Self::LANES].iter_mut().zip(&lanes[..Self::LANES]) {
            *d = u16::from(v);
        }
    }
}

/// Portable [`U8x::reverse_triples`]: splits the channels, reverses each
/// and merges them back, which beat reordering the bytes through buffers
/// 2.4-3.3x on the portable arrays and `wide`.
#[inline(always)]
pub(crate) fn reverse_triples_portable<V: U8x>(block: [V; 3]) -> [V; 3] {
    let lanes = V::LANES;
    let mut bytes = [0u8; 96];
    for (register, chunk) in block.iter().zip(bytes.chunks_exact_mut(lanes)) {
        register.store(chunk);
    }
    let [a, b, c] = V::load3(&bytes);
    V::store3([a.reverse(), b.reverse(), c.reverse()], &mut bytes);
    [
        V::load(&bytes),
        V::load(&bytes[lanes..]),
        V::load(&bytes[2 * lanes..]),
    ]
}

/// Portable [`U8x::zip_quads`], through byte buffers.
#[inline(always)]
pub(crate) fn zip_quads_portable<V: U8x>(a: V, b: V) -> [V; 2] {
    if V::LANES < 4 {
        return [a, b];
    }
    let (mut lhs, mut rhs) = ([0u8; 32], [0u8; 32]);
    a.store(&mut lhs);
    b.store(&mut rhs);
    let mut bytes = [0u8; 64];
    for group in 0..V::LANES / 4 {
        bytes[8 * group..8 * group + 4].copy_from_slice(&lhs[4 * group..4 * group + 4]);
        bytes[8 * group + 4..8 * group + 8].copy_from_slice(&rhs[4 * group..4 * group + 4]);
    }
    [V::load(&bytes), V::load(&bytes[V::LANES..])]
}

/// Portable [`U8x::unzip_quads`], through byte buffers.
#[inline(always)]
pub(crate) fn unzip_quads_portable<V: U8x>(a: V, b: V) -> [V; 2] {
    if V::LANES < 4 {
        return [a, b];
    }
    let mut bytes = [0u8; 64];
    a.store(&mut bytes);
    b.store(&mut bytes[V::LANES..]);
    let (mut even, mut odd) = ([0u8; 32], [0u8; 32]);
    for group in 0..V::LANES / 4 {
        even[4 * group..4 * group + 4].copy_from_slice(&bytes[8 * group..8 * group + 4]);
        odd[4 * group..4 * group + 4].copy_from_slice(&bytes[8 * group + 4..8 * group + 8]);
    }
    [V::load(&even), V::load(&odd)]
}

/// Portable [`U8x::transpose`]: `log2(LANES)` perfect shuffles. Zipping
/// rows `i` and `i + LANES / 2` into rows `2i` and `2i + 1` moves one bit
/// of the row index into the column index per round.
#[inline(always)]
pub(crate) fn transpose_zips<V: U8x>(rows: &mut [V; MAX_LANES]) {
    let lanes = V::LANES;
    for _ in 0..lanes.trailing_zeros() {
        let mut zipped = *rows;
        for index in 0..lanes / 2 {
            [zipped[2 * index], zipped[2 * index + 1]] =
                V::zip(rows[index], rows[index + lanes / 2]);
        }
        *rows = zipped;
    }
}

/// Portable [`U8x::transpose_quads`]: [`transpose_zips`] on 4-byte groups
/// through [`U8x::zip_quads`].
#[inline(always)]
pub(crate) fn transpose_quads_zips<V: U8x>(rows: &mut [V; MAX_LANES / 4]) {
    let side = V::LANES / 4;
    for _ in 0..side.trailing_zeros() {
        let mut zipped = *rows;
        for index in 0..side / 2 {
            [zipped[2 * index], zipped[2 * index + 1]] =
                V::zip_quads(rows[index], rows[index + side / 2]);
        }
        *rows = zipped;
    }
}

/// Portable [`U8x::concat_shift`] by `k` lanes, through a byte buffer.
#[inline(always)]
pub(crate) fn concat_shift_lanes<V: U8x>(a: V, b: V, k: usize) -> V {
    assert!(k <= V::LANES, "concat shift past the register");
    let mut bytes = [0u8; 64];
    a.store(&mut bytes);
    b.store(&mut bytes[V::LANES..]);
    V::load(&bytes[k..])
}

/// Portable channel split behind [`U8x::load3`] and [`U8x::load4`]:
/// gathers each channel into a plane, then loads it.
#[inline(always)]
pub(crate) fn split_channels<V: U8x, const N: usize>(src: &[u8]) -> [V; N] {
    let mut planes = [[0u8; 32]; N];
    for (pixel, chunk) in src[..N * V::LANES].chunks_exact(N).enumerate() {
        for (plane, &value) in planes.iter_mut().zip(chunk) {
            plane[pixel] = value;
        }
    }
    let mut channels = [V::splat(0); N];
    for (channel, plane) in channels.iter_mut().zip(&planes) {
        *channel = V::load(plane);
    }
    channels
}

/// Inverse of [`split_channels`].
#[inline(always)]
pub(crate) fn merge_channels<V: U8x, const N: usize>(channels: [V; N], dst: &mut [u8]) {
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

/// Four-channel split as two rounds of [`U8x::unzip`]: the first separates
/// channels 0/2 from 1/3, the second separates those pairs. SSE2, NEON
/// (where `uzp` beats `ld4` on the Cortex-A76) and `wide` use it for
/// [`U8x::load4`].
#[cfg_attr(
    not(any(
        feature = "simd",
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )),
    allow(
        dead_code,
        reason = "only the SSE2, NEON and wide backends split this way"
    )
)]
#[inline(always)]
pub(crate) fn unzip4<V: U8x>(src: &[u8]) -> [V; 4] {
    let lanes = V::LANES;
    let [even01, odd01] = V::unzip(V::load(src), V::load(&src[lanes..]));
    let [even23, odd23] = V::unzip(V::load(&src[2 * lanes..]), V::load(&src[3 * lanes..]));
    let [c0, c2] = V::unzip(even01, even23);
    let [c1, c3] = V::unzip(odd01, odd23);
    [c0, c1, c2, c3]
}

/// Inverse of [`unzip4`], as two rounds of [`U8x::zip`]. Only `wide` merges
/// this way: elsewhere LLVM vectorizes [`merge_channels`] into unpacks that
/// match or beat it (and AVX2 `pshufb`), but the `wide` merge on aarch64
/// does not vectorize.
#[cfg_attr(
    not(all(feature = "simd", not(all(feature = "neon", target_arch = "aarch64")))),
    allow(dead_code, reason = "only the wide backend merges this way")
)]
#[inline(always)]
pub(crate) fn zip4<V: U8x>([c0, c1, c2, c3]: [V; 4], dst: &mut [u8]) {
    let lanes = V::LANES;
    let [c02_low, c02_high] = V::zip(c0, c2);
    let [c13_low, c13_high] = V::zip(c1, c3);
    let [p0, p1] = V::zip(c02_low, c13_low);
    let [p2, p3] = V::zip(c02_high, c13_high);
    p0.store(dst);
    p1.store(&mut dst[lanes..]);
    p2.store(&mut dst[2 * lanes..]);
    p3.store(&mut dst[3 * lanes..]);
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
    /// Loads the first `LANES` `u16` values of `src`, reinterpreted as `i16` bit patterns.
    #[inline(always)]
    fn load_u16(src: &[u16]) -> Self {
        assert!(src.len() >= Self::LANES);
        let mut lanes = [0i16; 32];
        for (dst, &v) in lanes[..Self::LANES].iter_mut().zip(&src[..Self::LANES]) {
            *dst = v as i16;
        }
        Self::load(&lanes)
    }
    /// Stores to the first `LANES` values of `dst`, in register order.
    fn store(self, dst: &mut [i16]);

    fn splat(value: i16) -> Self;
    fn wrapping_add(self, other: Self) -> Self;
    /// Saturating signed 16-bit addition per lane.
    #[inline(always)]
    fn saturating_add(self, other: Self) -> Self {
        i16_lanewise(self, other, i16::saturating_add)
    }
    fn wrapping_sub(self, other: Self) -> Self;
    /// Low 16 bits of each lane product.
    fn wrapping_mul(self, other: Self) -> Self;
    fn min(self, other: Self) -> Self;
    fn max(self, other: Self) -> Self;
    /// Smallest lane of `self`.
    #[inline(always)]
    fn min_lane(self) -> i16 {
        let mut lanes = [i16::MAX; 32];
        self.store(&mut lanes);
        lanes[..Self::LANES].iter().fold(i16::MAX, |m, &x| m.min(x))
    }
    /// Zero-extends the first `LANES` bytes of `src` into signed 16-bit lanes.
    #[inline(always)]
    fn load_u8(src: &[u8]) -> Self {
        assert!(src.len() >= Self::LANES);
        let mut lanes = [0i16; 32];
        for (dst, &b) in lanes[..Self::LANES].iter_mut().zip(&src[..Self::LANES]) {
            *dst = i16::from(b);
        }
        Self::load(&lanes)
    }
    /// Arithmetic right shift by `N` (`1..=15`).
    fn shr<const N: i32>(self) -> Self;
    /// Logical right shift by `N` (`1..=15`): the lanes read as `u16`, and
    /// zeros shift in.
    fn shr_logical<const N: i32>(self) -> Self;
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
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        mask.and(if_set)
            .or(mask.xor(Self::all_ones()).and(if_clear))
    }
    fn all_ones() -> Self;
    /// High 16 bits of each signed lane product.
    #[inline(always)]
    fn mul_high(self, other: Self) -> Self {
        i16_lanewise(self, other, |a, b| {
            ((i32::from(a) * i32::from(b)) >> 16) as i16
        })
    }
    /// High 16 bits of each lane product, reading the lanes as `u16`.
    #[inline(always)]
    fn mul_high_unsigned(self, other: Self) -> Self {
        i16_lanewise(self, other, |a, b| {
            ((u32::from(a as u16) * u32::from(b as u16)) >> 16) as i16
        })
    }
    /// Multiplies lanes to 32 bits and adds neighbours: output lane `i` is
    /// `self[2i] * other[2i] + self[2i + 1] * other[2i + 1]`, wrapping.
    #[inline(always)]
    fn mul_add_pairs(self, other: Self) -> Self::I32 {
        let (mut lhs, mut rhs) = ([0i16; 16], [0i16; 16]);
        self.store(&mut lhs);
        other.store(&mut rhs);
        let product = |lane: usize| i32::from(lhs[lane]) * i32::from(rhs[lane]);
        let sums: [i32; 8] =
            core::array::from_fn(|pair| product(2 * pair).wrapping_add(product(2 * pair + 1)));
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
    /// Loads lane `k` from the little-endian bytes `src[4k..4k + 4]`: the
    /// bit cast of `4 * LANES` packed bytes, such as four-byte pixels.
    #[inline(always)]
    fn load_bytes(src: &[u8]) -> Self {
        let mut lanes = [0i32; 8];
        for (lane, bytes) in lanes[..Self::LANES]
            .iter_mut()
            .zip(src[..4 * Self::LANES].chunks_exact(4))
        {
            *lane = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        Self::load(&lanes)
    }
    /// Stores lane `k` as the little-endian bytes `dst[4k..4k + 4]`; the
    /// inverse of [`I32x::load_bytes`].
    #[inline(always)]
    fn store_bytes(self, dst: &mut [u8]) {
        let mut lanes = [0i32; 8];
        self.store(&mut lanes);
        for (lane, bytes) in lanes[..Self::LANES]
            .iter()
            .zip(dst[..4 * Self::LANES].chunks_exact_mut(4))
        {
            bytes.copy_from_slice(&lane.to_le_bytes());
        }
    }
    /// Clamps each lane to `0..=255` and stores `LANES` bytes to `dst`.
    ///
    /// # Panics
    /// If `dst.len() < LANES`.
    #[inline(always)]
    fn store_u8_clamped(self, dst: &mut [u8]) {
        assert!(dst.len() >= Self::LANES);
        let mut lanes = [0i32; 8];
        self.store(&mut lanes);
        for (out, &lane) in dst[..Self::LANES].iter_mut().zip(&lanes[..Self::LANES]) {
            *out = lane.clamp(0, 255) as u8;
        }
    }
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
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        mask.and(if_set)
            .or(mask.xor(Self::all_ones()).and(if_clear))
    }
    fn all_ones() -> Self;
    /// Arithmetic right shift by `N` (`1..=31`).
    fn shr<const N: i32>(self) -> Self;
    /// Left shift by `N` (`0..=31`), discarding high bits.
    fn shl<const N: i32>(self) -> Self;

    /// Two little-endian words per lane through one 8-byte window of
    /// `data`: lane `i` reads the window `w` at `start = min(offsets[i],
    /// data.len() - 8)` (offsets read as `u32`), shifted down by the
    /// `offsets[i] - start` bytes it moved back, and returns `[w as u32,
    /// (w >> (8 * STEP)) as u32]` as bit patterns. A window that fits gives
    /// the words at `offsets[i]` and `offsets[i] + STEP`; one that would pass
    /// the end reads zeros for the bytes past it. Every read stays inside
    /// `data`, whatever the offsets, so callers that clamp taps need no
    /// bounds proof. This is the tap pair of a two-tap horizontal gather
    /// (`STEP` the pixel size) assembled straight into registers.
    ///
    /// # Panics
    /// If `data` holds fewer than 8 or more than `2^32 + 7` bytes, or
    /// `STEP > 4`.
    #[inline(always)]
    fn gather_pairs<const STEP: u32>(data: &[u8], offsets: Self) -> [Self; 2] {
        let last = window_last(data.len(), STEP);
        let (mut left, mut right) = ([0i32; 8], [0i32; 8]);
        offsets.store(&mut left);
        for lane in 0..Self::LANES {
            let (word, _) = read_window(data, left[lane] as u32, last);
            left[lane] = word as i32;
            right[lane] = (word >> (8 * STEP)) as i32;
        }
        [Self::load(&left), Self::load(&right)]
    }

    /// One little-endian 4-byte word per lane from `data`: lane `i` reads
    /// the 4 bytes at `start = min(offsets[i] as u32, data.len() - 4)` and
    /// returns them as an `i32` bit pattern. Every read stays inside `data`,
    /// whatever the offsets, so callers whose taps lie inside the buffer
    /// need no per-lane bounds proof.
    ///
    /// # Panics
    /// If `data` holds fewer than 4 or more than `2^32 + 3` bytes.
    #[inline(always)]
    fn gather_le32(data: &[u8], offsets: Self) -> Self {
        let last = word_last(data.len());
        let mut lanes = [0i32; 8];
        offsets.store(&mut lanes);
        for lane in &mut lanes[..Self::LANES] {
            let start = (*lane as u32).min(last) as usize;
            let bytes: [u8; 4] = data[start..start + 4].try_into().expect("four-byte window");
            *lane = i32::from_le_bytes(bytes);
        }
        Self::load(&lanes)
    }

    /// `table[idx[i]]` in every lane `i`, as its bit pattern.
    ///
    /// # Panics
    /// Unless every lane of `idx` is in `0..table.len()`.
    #[inline(always)]
    fn gather_u32(table: &[u32], idx: Self) -> Self {
        let mut lanes = [0i32; 8];
        idx.store(&mut lanes);
        for lane in &mut lanes[..Self::LANES] {
            *lane = table[table_index(*lane)] as i32;
        }
        Self::load(&lanes)
    }
    /// `table[idx[i]]` in every lane `i`, zero-extended.
    ///
    /// # Panics
    /// Unless every lane of `idx` is in `0..table.len()`.
    #[inline(always)]
    fn gather_u16(table: &[u16], idx: Self) -> Self {
        let mut lanes = [0i32; 8];
        idx.store(&mut lanes);
        for lane in &mut lanes[..Self::LANES] {
            *lane = i32::from(table[table_index(*lane)]);
        }
        Self::load(&lanes)
    }
    /// `table[idx[i]]` in every lane `i`, zero-extended.
    ///
    /// # Panics
    /// Unless every lane of `idx` is in `0..table.len()`.
    #[inline(always)]
    fn gather_u8(table: &[u8], idx: Self) -> Self {
        let mut lanes = [0i32; 8];
        idx.store(&mut lanes);
        for lane in &mut lanes[..Self::LANES] {
            *lane = i32::from(table[table_index(*lane)]);
        }
        Self::load(&lanes)
    }
}

/// The last start of a 4-byte word in `len` bytes, as [`I32x::gather_le32`]
/// checks it.
#[inline(always)]
pub(crate) fn word_last(len: usize) -> u32 {
    assert!(len >= 4, "gather_le32 needs at least four bytes");
    u32::try_from(len - 4).expect("gather_le32 data past 2^32 + 3 bytes")
}

/// The last start of an 8-byte window in `len` bytes, as [`I32x::gather_pairs`]
/// checks it.
#[inline(always)]
pub(crate) fn window_last(len: usize, step: u32) -> u32 {
    assert!(step <= 4, "gather_pairs step past four bytes");
    assert!(len >= 8, "gather_pairs needs at least eight bytes");
    u32::try_from(len - 8).expect("gather_pairs data past 2^32 + 7 bytes")
}

/// The [`I32x::gather_pairs`] window of one lane: the 8 bytes at
/// `min(offset, last)` shifted down by the bytes it moved back, and that
/// start.
#[inline(always)]
pub(crate) fn read_window(data: &[u8], offset: u32, last: u32) -> (u64, u32) {
    let start = offset.min(last);
    let bytes: [u8; 8] = data[start as usize..start as usize + 8]
        .try_into()
        .expect("eight-byte window");
    let back = (offset - start).min(8) * 8;
    (
        u64::from_le_bytes(bytes).checked_shr(back).unwrap_or(0),
        start,
    )
}

/// A gather index as `usize`; negative indices are out of range.
#[inline(always)]
fn table_index(index: i32) -> usize {
    usize::try_from(index).unwrap_or(usize::MAX)
}

/// Single-precision lanes, reached by [`I32x::to_f32`].
///
/// Arithmetic is IEEE-754 binary32 on every backend and never fused except
/// in [`F32x::mul_add`], so a kernel matches scalar `f32` code operation for
/// operation. `min`/`max` are specified only for inputs that are not NaN
/// and not zeros of opposite sign; backends differ on those.
#[allow(clippy::return_self_not_must_use)]
pub trait F32x: Copy + sealed::Sealed {
    /// The 32-bit integer lanes in the same positions (and mask type).
    type I32: I32x<F32 = Self>;
    /// Double-precision lanes of the same backend, at most `LANES` of them.
    type F64: F64x;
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
    /// `self * mul + add` with a single rounding, exactly like
    /// `f32::mul_add`.
    fn mul_add(self, mul: Self, add: Self) -> Self;
    /// The IEEE bit pattern of each lane, like `f32::to_bits`.
    fn to_bits(self) -> Self::I32;
    /// Lanes with the given bit patterns, like `f32::from_bits`.
    fn from_bits(bits: Self::I32) -> Self;
    /// Rounds to the nearest integer, ties away from zero: `x.round() as
    /// i32` for every `x` with `|x| < 2^31`. NaN and larger lanes are
    /// unspecified.
    ///
    /// Below `2^23` truncation and the fraction `x - trunc(x)` are exact, so
    /// comparing the fraction with `±0.5` decides the step; from `2^23` on
    /// every float is an integer and the fraction is zero.
    #[inline(always)]
    fn round_half_away(self) -> Self::I32 {
        let whole = self.to_i32_trunc();
        let fraction = self.sub(whole.to_f32());
        // Masks are -1 where set.
        whole
            .wrapping_sub(fraction.ge_mask(Self::splat(0.5)))
            .wrapping_add(Self::splat(-0.5).ge_mask(fraction))
    }
}

/// Double-precision lanes, reached by [`F32x::F64`].
///
/// Arithmetic is IEEE-754 binary64 on every backend and never fused, so a
/// kernel matches scalar `f64` code operation for operation as long as it
/// keeps the scalar order. 32-bit ARM NEON has no `f64` lanes; it runs the
/// portable arrays.
#[allow(clippy::return_self_not_must_use)]
pub trait F64x: Copy + sealed::Sealed {
    const LANES: usize;

    fn splat(value: f64) -> Self;
    /// Loads the first `LANES` values of `src`, in register order.
    fn load(src: &[f64]) -> Self;
    /// Stores to the first `LANES` values of `dst`, in register order.
    fn store(self, dst: &mut [f64]);
    fn add(self, other: Self) -> Self;
    fn sub(self, other: Self) -> Self;
    fn mul(self, other: Self) -> Self;
    fn div(self, other: Self) -> Self;
    /// Stores each lane rounded to the nearest `f32` (ties to even), exactly
    /// like `as f32`, to the first `LANES` values of `dst`.
    #[inline(always)]
    fn store_f32(self, dst: &mut [f32]) {
        let mut lanes = [0f64; 4];
        self.store(&mut lanes);
        for (out, lane) in dst[..Self::LANES].iter_mut().zip(lanes) {
            *out = lane as f32;
        }
    }
}

/// The single-precision lane type reached from `V` by widening twice.
pub type F32Of<V> = <I32Of<V> as I32x>::F32;

/// The double-precision lane type of `V`'s backend.
pub type F64Of<V> = <F32Of<V> as F32x>::F64;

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
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    if crate::armv7::available() {
        return (armv7::run(kernel), CvBackendKind::NeonArmv7);
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::rvv::available() {
        return (rvv::run(kernel), CvBackendKind::Rvv);
    }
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
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    if crate::armv7::available() {
        results.push((CvBackendKind::NeonArmv7, armv7::run(make())));
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::rvv::available() {
        results.push((CvBackendKind::Rvv, rvv::run(make())));
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    results.extend(x86::run_each(make));
    results
}
