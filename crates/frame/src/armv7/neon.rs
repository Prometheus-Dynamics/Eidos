//! The aarch64 NEON intrinsics the Eidos kernels use, for 32-bit ARM.
//!
//! The dedicated `neon` kernels are written against `core::arch::aarch64`.
//! On 32-bit ARM the pinned toolchain has no stable intrinsics, so this
//! module gives the same names, types and lane semantics as short inline asm
//! blocks (`.fpu neon`) on `dreg` operands: a 128-bit value is two `f64`
//! holding its 64-bit halves, which the compiler keeps in VFP `d` registers
//! and moves bit-exactly between blocks, so a kernel compiles to the same
//! NEON loop it would with real intrinsics. A 128-bit operation is two
//! 64-bit instructions (how the Cortex-A7 runs the `q` forms); forms that
//! need consecutive registers name fixed registers in `d16`-`d23`. The
//! aarch64-only reductions and permutes (`vaddvq`, `vmaxvq`, `vuzp1q`,
//! `vpaddq`, ...) are built from the ARMv7 pairwise and permute
//! instructions with the aarch64 results.
//!
//! Single-precision vectors are `[f32; 4]` arithmetic on VFP: aarch64 NEON
//! is IEEE, while ARMv7 NEON flushes subnormals to zero, so only VFP gives
//! the aarch64 values.
//!
//! The kernels that use this module run only after
//! [`super::available`] found NEON. Every function is `unsafe`, as an
//! intrinsic called outside a `#[target_feature]` function is; a ported
//! module allows `unsafe_op_in_unsafe_fn` on 32-bit ARM, since its
//! `#[target_feature(enable = "neon")]` leaves (aarch64 only) call the
//! intrinsics without `unsafe` blocks. Loads and stores read and write
//! through raw pointers exactly as the aarch64 intrinsics do.
#![allow(non_camel_case_types, clippy::missing_safety_doc)]

use core::arch::asm;

macro_rules! qtypes {
    ($($t:ident)*) => {$(
        /// A 128-bit NEON value: its two 64-bit halves, low first.
        #[derive(Clone, Copy)]
        pub struct $t(pub(crate) f64, pub(crate) f64);
    )*};
}
macro_rules! dtypes {
    ($($t:ident)*) => {$(
        /// A 64-bit NEON value.
        #[derive(Clone, Copy)]
        pub struct $t(f64);
    )*};
}
qtypes!(uint8x16_t uint16x8_t int16x8_t uint32x4_t int32x4_t uint64x2_t int64x2_t);
dtypes!(uint8x8_t uint16x4_t int16x4_t uint64x1_t);

/// Four single-precision lanes, computed on VFP.
#[derive(Clone, Copy)]
pub struct float32x4_t([f32; 4]);

#[derive(Clone, Copy)]
pub struct uint8x16x2_t(pub uint8x16_t, pub uint8x16_t);
#[derive(Clone, Copy)]
pub struct uint8x16x3_t(pub uint8x16_t, pub uint8x16_t, pub uint8x16_t);
#[derive(Clone, Copy)]
pub struct uint8x16x4_t(
    pub uint8x16_t,
    pub uint8x16_t,
    pub uint8x16_t,
    pub uint8x16_t,
);
#[derive(Clone, Copy)]
pub struct uint32x4x2_t(pub uint32x4_t, pub uint32x4_t);

// ---------------------------------------------------------------------------
// Building blocks: one or two instructions on `dreg` operands.
// ---------------------------------------------------------------------------

/// `ins o, a, b` on one pair of halves.
macro_rules! d3 {
    ($ins:literal, $a:expr, $b:expr) => {{
        let (a, b): (f64, f64) = ($a, $b);
        let o: f64;
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " {o}, {a}, {b}"),
                a = in(dreg) a, b = in(dreg) b, o = lateout(dreg) o,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        o
    }};
}
/// `ins o, a` on one half.
macro_rules! d2 {
    ($ins:literal, $a:expr) => {{
        let a: f64 = $a;
        let o: f64;
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " {o}, {a}"),
                a = in(dreg) a, o = lateout(dreg) o,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        o
    }};
}

/// Lane-wise binary intrinsics on 128-bit (`q`) and 64-bit (`d`) types.
macro_rules! bin_q {
    ($($name:ident: $t:ident => $ins:literal;)*) => {$(
        #[inline(always)]
        pub unsafe fn $name(a: $t, b: $t) -> $t {
            $t(d3!($ins, a.0, b.0), d3!($ins, a.1, b.1))
        }
    )*};
}
macro_rules! cmp_q {
    ($($name:ident: $t:ident -> $r:ident => $ins:literal;)*) => {$(
        #[inline(always)]
        pub unsafe fn $name(a: $t, b: $t) -> $r {
            $r(d3!($ins, a.0, b.0), d3!($ins, a.1, b.1))
        }
    )*};
}
macro_rules! bin_d {
    ($($name:ident: $t:ident => $ins:literal;)*) => {$(
        #[inline(always)]
        pub unsafe fn $name(a: $t, b: $t) -> $t {
            $t(d3!($ins, a.0, b.0))
        }
    )*};
}

bin_q! {
    vabdq_u8: uint8x16_t => "vabd.u8";
    vaddq_u8: uint8x16_t => "vadd.i8";
    vaddq_s16: int16x8_t => "vadd.i16";
    vaddq_u16: uint16x8_t => "vadd.i16";
    vaddq_s32: int32x4_t => "vadd.i32";
    vaddq_u32: uint32x4_t => "vadd.i32";
    vandq_u8: uint8x16_t => "vand";
    vandq_s16: int16x8_t => "vand";
    vandq_u16: uint16x8_t => "vand";
    vbicq_u8: uint8x16_t => "vbic";
    vbicq_u16: uint16x8_t => "vbic";
    veorq_u8: uint8x16_t => "veor";
    vorrq_u8: uint8x16_t => "vorr";
    vmaxq_u8: uint8x16_t => "vmax.u8";
    vminq_u8: uint8x16_t => "vmin.u8";
    vqaddq_u8: uint8x16_t => "vqadd.u8";
    vqsubq_u8: uint8x16_t => "vqsub.u8";
    vrhaddq_u8: uint8x16_t => "vrhadd.u8";
    vsubq_u8: uint8x16_t => "vsub.i8";
    vsubq_s16: int16x8_t => "vsub.i16";
    vsubq_u16: uint16x8_t => "vsub.i16";
    vsubq_u32: uint32x4_t => "vsub.i32";
    vmulq_s16: int16x8_t => "vmul.i16";
    vmulq_u16: uint16x8_t => "vmul.i16";
    vmulq_u32: uint32x4_t => "vmul.i32";
}
cmp_q! {
    vceqq_u8: uint8x16_t -> uint8x16_t => "vceq.i8";
    vcgeq_u8: uint8x16_t -> uint8x16_t => "vcge.u8";
    vcgtq_u8: uint8x16_t -> uint8x16_t => "vcgt.u8";
    vcgeq_u16: uint16x8_t -> uint16x8_t => "vcge.u16";
    vcgtq_u16: uint16x8_t -> uint16x8_t => "vcgt.u16";
    vcgeq_u32: uint32x4_t -> uint32x4_t => "vcge.u32";
    vcgtq_u32: uint32x4_t -> uint32x4_t => "vcgt.u32";
}
bin_d! {
    vmax_u8: uint8x8_t => "vmax.u8";
    vmin_u8: uint8x8_t => "vmin.u8";
}

#[inline(always)]
pub unsafe fn vcleq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    unsafe { vcgeq_u8(b, a) }
}

#[inline(always)]
pub unsafe fn vcltq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    unsafe { vcgtq_u8(b, a) }
}

#[inline(always)]
pub unsafe fn vpminq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    uint8x16_t(d3!("vpmin.u8", a.0, a.1), d3!("vpmin.u8", b.0, b.1))
}

#[inline(always)]
pub unsafe fn vpmaxq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    uint8x16_t(d3!("vpmax.u8", a.0, a.1), d3!("vpmax.u8", b.0, b.1))
}

#[inline(always)]
pub unsafe fn vqtbl1q_u8(t: uint8x16_t, idx: uint8x16_t) -> uint8x16_t {
    let (o0, o1): (f64, f64);
    unsafe {
        asm!(
            ".fpu neon",
            "vtbl.8 d18, {{d16, d17}}, {i0}",
            "vtbl.8 d19, {{d16, d17}}, {i1}",
            in("d16") t.0,
            in("d17") t.1,
            i0 = in(dreg) idx.0,
            i1 = in(dreg) idx.1,
            out("d18") o0,
            out("d19") o1,
            options(pure, nomem, nostack, preserves_flags),
        );
    }
    uint8x16_t(o0, o1)
}

/// 64-byte table lookup: `vtbl.8` over the low 32 bytes (`d16..d19`), then
/// `vtbx.8` over the high 32 bytes (`d20..d23`) with indices shifted by `-32`.
/// Matches AArch64 `vqtbl4q_u8` for all 256 byte indices (lanes `>= 64` zero).
#[inline(always)]
pub unsafe fn vqtbl4q_u8(t: uint8x16x4_t, idx: uint8x16_t) -> uint8x16_t {
    let shift = unsafe { vdupq_n_u8(32) };
    let hi_idx = unsafe { vsubq_u8(idx, shift) };
    let (o0, o1): (f64, f64);
    unsafe {
        asm!(
            ".fpu neon",
            "vtbl.8 d24, {{d16, d17, d18, d19}}, {i0}",
            "vtbl.8 d25, {{d16, d17, d18, d19}}, {i1}",
            "vtbx.8 d24, {{d20, d21, d22, d23}}, {hi0}",
            "vtbx.8 d25, {{d20, d21, d22, d23}}, {hi1}",
            in("d16") t.0.0,
            in("d17") t.0.1,
            in("d18") t.1.0,
            in("d19") t.1.1,
            in("d20") t.2.0,
            in("d21") t.2.1,
            in("d22") t.3.0,
            in("d23") t.3.1,
            i0 = in(dreg) idx.0,
            i1 = in(dreg) idx.1,
            hi0 = in(dreg) hi_idx.0,
            hi1 = in(dreg) hi_idx.1,
            out("d24") o0,
            out("d25") o1,
            options(pure, nomem, nostack, preserves_flags),
        );
    }
    uint8x16_t(o0, o1)
}

#[inline(always)]
pub unsafe fn vabsq_s16(a: int16x8_t) -> int16x8_t {
    int16x8_t(d2!("vabs.s16", a.0), d2!("vabs.s16", a.1))
}

#[inline(always)]
pub unsafe fn vbslq_u8(mask: uint8x16_t, a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    let bsl = |m: f64, x: f64, y: f64| -> f64 {
        let o: f64;
        unsafe {
            asm!(
                ".fpu neon",
                "vbsl {m}, {x}, {y}",
                m = inout(dreg) m => o, x = in(dreg) x, y = in(dreg) y,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        o
    };
    uint8x16_t(bsl(mask.0, a.0, b.0), bsl(mask.1, a.1, b.1))
}

/// `vzip`/`vuzp` of two `d` registers in place.
macro_rules! permute {
    ($ins:literal, $x:expr, $y:expr) => {{
        let (mut x, mut y): (f64, f64) = ($x, $y);
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " {x}, {y}"),
                x = inout(dreg) x, y = inout(dreg) y,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        (x, y)
    }};
}

/// The even bytes of `a`, then those of `b` (aarch64 `uzp1`).
#[inline(always)]
pub unsafe fn vuzp1q_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    let (a_even, _) = permute!("vuzp.8", a.0, a.1);
    let (b_even, _) = permute!("vuzp.8", b.0, b.1);
    uint8x16_t(a_even, b_even)
}

/// Pairwise sums over the concatenation `a:b` (aarch64 `addp`).
#[inline(always)]
pub unsafe fn vpaddq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    uint8x16_t(d3!("vpadd.i8", a.0, a.1), d3!("vpadd.i8", b.0, b.1))
}

#[inline(always)]
pub unsafe fn vpaddlq_u8(a: uint8x16_t) -> uint16x8_t {
    uint16x8_t(d2!("vpaddl.u8", a.0), d2!("vpaddl.u8", a.1))
}
#[inline(always)]
pub unsafe fn vpaddlq_u16(a: uint16x8_t) -> uint32x4_t {
    uint32x4_t(d2!("vpaddl.u16", a.0), d2!("vpaddl.u16", a.1))
}
#[inline(always)]
pub unsafe fn vpaddlq_u32(a: uint32x4_t) -> uint64x2_t {
    uint64x2_t(d2!("vpaddl.u32", a.0), d2!("vpaddl.u32", a.1))
}
#[inline(always)]
pub unsafe fn vmvnq_u8(a: uint8x16_t) -> uint8x16_t {
    uint8x16_t(d2!("vmvn", a.0), d2!("vmvn", a.1))
}

/// `vpadal` into an accumulator half (in place).
macro_rules! padal {
    ($ins:literal, $acc:expr, $a:expr) => {{
        let o: f64;
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " {acc}, {a}"),
                acc = inout(dreg) $acc => o, a = in(dreg) $a,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        o
    }};
}

#[inline(always)]
pub unsafe fn vpadalq_u8(acc: uint16x8_t, a: uint8x16_t) -> uint16x8_t {
    uint16x8_t(
        padal!("vpadal.u8", acc.0, a.0),
        padal!("vpadal.u8", acc.1, a.1),
    )
}

#[inline(always)]
pub unsafe fn vpadal_u8(acc: uint16x4_t, a: uint8x8_t) -> uint16x4_t {
    uint16x4_t(padal!("vpadal.u8", acc.0, a.0))
}

#[inline(always)]
pub unsafe fn vpadalq_s32(acc: int64x2_t, a: int32x4_t) -> int64x2_t {
    int64x2_t(
        padal!("vpadal.s32", acc.0, a.0),
        padal!("vpadal.s32", acc.1, a.1),
    )
}

// ---------------------------------------------------------------------------
// Byte extraction across a register pair.
// ---------------------------------------------------------------------------

/// `vext.8 o, x, y, #m` for `m` in `1..8`; `m == 0` is `x`.
#[inline(always)]
fn ext8(x: f64, y: f64, m: usize) -> f64 {
    macro_rules! arms {
        ($($k:literal)*) => {
            match m {
                $($k => {
                    let o: f64;
                    unsafe {
                        asm!(
                            ".fpu neon",
                            concat!("vext.8 {o}, {x}, {y}, #", stringify!($k)),
                            x = in(dreg) x, y = in(dreg) y, o = lateout(dreg) o,
                            options(pure, nomem, nostack, preserves_flags),
                        );
                    }
                    o
                })*
                _ => x,
            }
        };
    }
    arms!(1 2 3 4 5 6 7)
}

/// Bytes `k..k + 16` of `a` followed by `b`, `k <= 16`.
#[inline(always)]
fn ext_bytes(a: (f64, f64), b: (f64, f64), k: usize) -> (f64, f64) {
    assert!(k <= 16, "vext past the register");
    let regs = [a.0, a.1, b.0, b.1];
    let (q, m) = (k / 8, k % 8);
    if m == 0 {
        (regs[q], regs[(q + 1).min(3)])
    } else {
        (
            ext8(regs[q], regs[q + 1], m),
            ext8(regs[q + 1], regs[q + 2], m),
        )
    }
}

#[inline(always)]
pub unsafe fn vextq_u8<const N: i32>(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    let (o0, o1) = ext_bytes((a.0, a.1), (b.0, b.1), N as usize);
    uint8x16_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vextq_u16<const N: i32>(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
    let (o0, o1) = ext_bytes((a.0, a.1), (b.0, b.1), 2 * N as usize);
    uint16x8_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vextq_s16<const N: i32>(a: int16x8_t, b: int16x8_t) -> int16x8_t {
    let (o0, o1) = ext_bytes((a.0, a.1), (b.0, b.1), 2 * N as usize);
    int16x8_t(o0, o1)
}

// ---------------------------------------------------------------------------
// Reductions (aarch64 across-vector forms).
// ---------------------------------------------------------------------------

/// A reduction of one `d` register to a general register: `$body` works on
/// `d16`, which starts as `a`.
macro_rules! reduce_d {
    ($a:expr, $($body:literal),*) => {{
        let r: u32;
        unsafe {
            asm!(
                ".fpu neon",
                $($body,)*
                in("d16") $a, r = out(reg) r, out("d17") _,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        r
    }};
}

#[inline(always)]
pub unsafe fn vmaxvq_u8(a: uint8x16_t) -> u8 {
    let m = d3!("vmax.u8", a.0, a.1);
    unsafe { vmaxv_u8(uint8x8_t(m)) }
}
#[inline(always)]
pub unsafe fn vminvq_u8(a: uint8x16_t) -> u8 {
    let m = d3!("vmin.u8", a.0, a.1);
    unsafe { vminv_u8(uint8x8_t(m)) }
}
#[inline(always)]
pub unsafe fn vmaxv_u8(a: uint8x8_t) -> u8 {
    reduce_d!(
        a.0,
        "vpmax.u8 d16, d16, d16",
        "vpmax.u8 d16, d16, d16",
        "vpmax.u8 d16, d16, d16",
        "vmov.u8 {r}, d16[0]"
    ) as u8
}
#[inline(always)]
pub unsafe fn vminv_u8(a: uint8x8_t) -> u8 {
    reduce_d!(
        a.0,
        "vpmin.u8 d16, d16, d16",
        "vpmin.u8 d16, d16, d16",
        "vpmin.u8 d16, d16, d16",
        "vmov.u8 {r}, d16[0]"
    ) as u8
}
/// Wrapping sum of the eight `u8` lanes.
#[inline(always)]
pub unsafe fn vaddv_u8(a: uint8x8_t) -> u8 {
    reduce_d!(
        a.0,
        "vpadd.i8 d16, d16, d16",
        "vpadd.i8 d16, d16, d16",
        "vpadd.i8 d16, d16, d16",
        "vmov.u8 {r}, d16[0]"
    ) as u8
}
/// Wrapping sum of the eight `u16` lanes.
#[inline(always)]
pub unsafe fn vaddvq_u16(a: uint16x8_t) -> u16 {
    let s = d3!("vadd.i16", a.0, a.1);
    reduce_d!(
        s,
        "vpadd.i16 d16, d16, d16",
        "vpadd.i16 d16, d16, d16",
        "vmov.u16 {r}, d16[0]"
    ) as u16
}
/// Wrapping sum of the four `u32` lanes.
#[inline(always)]
pub unsafe fn vaddvq_u32(a: uint32x4_t) -> u32 {
    let s = d3!("vadd.i32", a.0, a.1);
    reduce_d!(s, "vpadd.i32 d16, d16, d16", "vmov.32 {r}, d16[0]")
}
/// Wrapping sum of the two `i64` lanes.
#[inline(always)]
pub unsafe fn vaddvq_s64(a: int64x2_t) -> i64 {
    (a.0.to_bits() as i64).wrapping_add(a.1.to_bits() as i64)
}
/// Sum of the sixteen `u8` lanes as `u16`.
#[inline(always)]
pub unsafe fn vaddlvq_u8(a: uint8x16_t) -> u16 {
    let s = d3!("vadd.i16", d2!("vpaddl.u8", a.0), d2!("vpaddl.u8", a.1));
    reduce_d!(
        s,
        "vpaddl.u16 d16, d16",
        "vpaddl.u32 d16, d16",
        "vmov.32 {r}, d16[0]"
    ) as u16
}
/// Sum of the eight `u16` lanes as `u32`.
#[inline(always)]
pub unsafe fn vaddlvq_u16(a: uint16x8_t) -> u32 {
    let s = d3!("vadd.i32", d2!("vpaddl.u16", a.0), d2!("vpaddl.u16", a.1));
    reduce_d!(s, "vpaddl.u32 d16, d16", "vmov.32 {r}, d16[0]")
}
/// Sum of the four `u16` lanes as `u32`.
#[inline(always)]
pub unsafe fn vaddlv_u16(a: uint16x4_t) -> u32 {
    reduce_d!(
        a.0,
        "vpaddl.u16 d16, d16",
        "vpaddl.u32 d16, d16",
        "vmov.32 {r}, d16[0]"
    )
}

// ---------------------------------------------------------------------------
// Halves, lanes, duplicates and reinterpretations.
// ---------------------------------------------------------------------------

macro_rules! halves {
    ($($q:ident: $d:ident, $low:ident, $high:ident, $combine:ident;)*) => {$(
        #[inline(always)]
        pub unsafe fn $low(a: $q) -> $d {
            $d(a.0)
        }
        #[inline(always)]
        pub unsafe fn $high(a: $q) -> $d {
            $d(a.1)
        }
        #[inline(always)]
        pub unsafe fn $combine(low: $d, high: $d) -> $q {
            $q(low.0, high.0)
        }
    )*};
}
halves! {
    uint8x16_t: uint8x8_t, vget_low_u8, vget_high_u8, vcombine_u8;
    uint16x8_t: uint16x4_t, vget_low_u16, vget_high_u16, vcombine_u16;
    int16x8_t: int16x4_t, vget_low_s16, vget_high_s16, vcombine_s16;
}

macro_rules! reinterpret_q {
    ($($name:ident: $from:ident -> $to:ident;)*) => {$(
        #[inline(always)]
        pub unsafe fn $name(a: $from) -> $to {
            $to(a.0, a.1)
        }
    )*};
}
reinterpret_q! {
    vreinterpretq_s16_u8: uint8x16_t -> int16x8_t;
    vreinterpretq_s16_u16: uint16x8_t -> int16x8_t;
    vreinterpretq_u16_s16: int16x8_t -> uint16x8_t;
    vreinterpretq_u16_u8: uint8x16_t -> uint16x8_t;
    vreinterpretq_u64_u8: uint8x16_t -> uint64x2_t;
    vreinterpretq_u32_u8: uint8x16_t -> uint32x4_t;
    vreinterpretq_u8_u16: uint16x8_t -> uint8x16_t;
    vreinterpretq_u8_u32: uint32x4_t -> uint8x16_t;
    vreinterpretq_u8_u64: uint64x2_t -> uint8x16_t;
}
#[inline(always)]
pub unsafe fn vreinterpret_u64_u8(a: uint8x8_t) -> uint64x1_t {
    uint64x1_t(a.0)
}

#[inline(always)]
pub unsafe fn vget_lane_u64<const N: i32>(a: uint64x1_t) -> u64 {
    a.0.to_bits()
}
#[inline(always)]
pub unsafe fn vgetq_lane_u64<const N: i32>(a: uint64x2_t) -> u64 {
    if N == 0 { a.0.to_bits() } else { a.1.to_bits() }
}
#[inline(always)]
pub unsafe fn vgetq_lane_u8<const N: i32>(a: uint8x16_t) -> u8 {
    let half = if N < 8 { a.0 } else { a.1 };
    (half.to_bits() >> (8 * (N % 8))) as u8
}
#[inline(always)]
pub unsafe fn vcreate_u8(bits: u64) -> uint8x8_t {
    uint8x8_t(f64::from_bits(bits))
}
#[inline(always)]
pub unsafe fn vgetq_lane_u16<const N: i32>(a: uint16x8_t) -> u16 {
    let half = if N < 4 { a.0 } else { a.1 };
    (half.to_bits() >> (16 * (N % 4))) as u16
}
#[inline(always)]
pub unsafe fn vgetq_lane_s16<const N: i32>(a: int16x8_t) -> i16 {
    let half = if N < 4 { a.0 } else { a.1 };
    (half.to_bits() >> (16 * (N % 4))) as i16
}
#[inline(always)]
pub unsafe fn vgetq_lane_u32<const N: i32>(a: uint32x4_t) -> u32 {
    let half = if N < 2 { a.0 } else { a.1 };
    (half.to_bits() >> (32 * (N % 2))) as u32
}

/// `vdup` of a general register into one half.
macro_rules! dup {
    ($ins:literal, $value:expr) => {{
        let o: f64;
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " {o}, {r}"),
                r = in(reg) $value, o = out(dreg) o,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        o
    }};
}
#[inline(always)]
pub unsafe fn vdup_n_u8(value: u8) -> uint8x8_t {
    uint8x8_t(dup!("vdup.8", u32::from(value)))
}
#[inline(always)]
pub unsafe fn vdup_n_u16(value: u16) -> uint16x4_t {
    uint16x4_t(dup!("vdup.16", u32::from(value)))
}
#[inline(always)]
pub unsafe fn vdup_n_s16(value: i16) -> int16x4_t {
    int16x4_t(dup!("vdup.16", u32::from(value as u16)))
}
#[inline(always)]
pub unsafe fn vdupq_n_u8(value: u8) -> uint8x16_t {
    let d = dup!("vdup.8", u32::from(value));
    uint8x16_t(d, d)
}
#[inline(always)]
pub unsafe fn vdupq_n_u16(value: u16) -> uint16x8_t {
    let d = dup!("vdup.16", u32::from(value));
    uint16x8_t(d, d)
}
#[inline(always)]
pub unsafe fn vdupq_n_s16(value: i16) -> int16x8_t {
    let d = dup!("vdup.16", u32::from(value as u16));
    int16x8_t(d, d)
}
#[inline(always)]
pub unsafe fn vdupq_n_u32(value: u32) -> uint32x4_t {
    let d = dup!("vdup.32", value);
    uint32x4_t(d, d)
}
#[inline(always)]
pub unsafe fn vdupq_n_s32(value: i32) -> int32x4_t {
    let d = dup!("vdup.32", value as u32);
    int32x4_t(d, d)
}
#[inline(always)]
pub unsafe fn vdupq_n_u64(value: u64) -> uint64x2_t {
    let d = f64::from_bits(value);
    uint64x2_t(d, d)
}
#[inline(always)]
pub unsafe fn vdupq_n_s64(value: i64) -> int64x2_t {
    let d = f64::from_bits(value as u64);
    int64x2_t(d, d)
}
#[inline(always)]
pub unsafe fn vdupq_n_f32(value: f32) -> float32x4_t {
    float32x4_t([value; 4])
}

// ---------------------------------------------------------------------------
// Loads and stores.
// ---------------------------------------------------------------------------

/// Sixteen bytes at `p` into two halves.
#[inline(always)]
unsafe fn ld16(p: *const u8) -> (f64, f64) {
    let (o0, o1): (f64, f64);
    unsafe {
        asm!(
            ".fpu neon",
            "vld1.8 {{{o0}}}, [{p}]!",
            "vld1.8 {{{o1}}}, [{p}]",
            p = inout(reg) p => _, o0 = out(dreg) o0, o1 = out(dreg) o1,
            options(pure, readonly, nostack, preserves_flags),
        );
    }
    (o0, o1)
}
#[inline(always)]
unsafe fn ld8(p: *const u8) -> f64 {
    let o: f64;
    unsafe {
        asm!(
            ".fpu neon",
            "vld1.8 {{{o}}}, [{p}]",
            p = in(reg) p, o = out(dreg) o,
            options(pure, readonly, nostack, preserves_flags),
        );
    }
    o
}
#[inline(always)]
unsafe fn st16(p: *mut u8, v: (f64, f64)) {
    unsafe {
        asm!(
            ".fpu neon",
            "vst1.8 {{{a0}}}, [{p}]!",
            "vst1.8 {{{a1}}}, [{p}]",
            p = inout(reg) p => _, a0 = in(dreg) v.0, a1 = in(dreg) v.1,
            options(nostack, preserves_flags),
        );
    }
}
#[inline(always)]
unsafe fn st8(p: *mut u8, v: f64) {
    unsafe {
        asm!(
            ".fpu neon",
            "vst1.8 {{{a}}}, [{p}]",
            p = in(reg) p, a = in(dreg) v,
            options(nostack, preserves_flags),
        );
    }
}

macro_rules! load_store_q {
    ($($t:ident, $e:ty, $ld:ident, $st:ident;)*) => {$(
        #[inline(always)]
        pub unsafe fn $ld(p: *const $e) -> $t {
            let (o0, o1) = unsafe { ld16(p.cast()) };
            $t(o0, o1)
        }
        #[inline(always)]
        pub unsafe fn $st(p: *mut $e, v: $t) {
            unsafe { st16(p.cast(), (v.0, v.1)) }
        }
    )*};
}
load_store_q! {
    uint8x16_t, u8, vld1q_u8, vst1q_u8;
    uint16x8_t, u16, vld1q_u16, vst1q_u16;
    int16x8_t, i16, vld1q_s16, vst1q_s16;
    uint32x4_t, u32, vld1q_u32, vst1q_u32;
}
#[inline(always)]
pub unsafe fn vld1q_u8_x4(p: *const u8) -> uint8x16x4_t {
    unsafe {
        uint8x16x4_t(
            vld1q_u8(p),
            vld1q_u8(p.add(16)),
            vld1q_u8(p.add(32)),
            vld1q_u8(p.add(48)),
        )
    }
}
#[inline(always)]
pub unsafe fn vld1_u8(p: *const u8) -> uint8x8_t {
    uint8x8_t(unsafe { ld8(p) })
}
#[inline(always)]
pub unsafe fn vld1_u16(p: *const u16) -> uint16x4_t {
    uint16x4_t(unsafe { ld8(p.cast()) })
}
#[inline(always)]
pub unsafe fn vst1_u8(p: *mut u8, v: uint8x8_t) {
    unsafe { st8(p, v.0) }
}
#[inline(always)]
pub unsafe fn vld1q_f32(p: *const f32) -> float32x4_t {
    float32x4_t(unsafe { p.cast::<[f32; 4]>().read_unaligned() })
}
#[inline(always)]
pub unsafe fn vst1q_f32(p: *mut f32, v: float32x4_t) {
    unsafe { p.cast::<[f32; 4]>().write_unaligned(v.0) }
}

/// `vld2` of 32 bytes: channel 0 in `d16`/`d17`, channel 1 in `d18`/`d19`.
macro_rules! ld2 {
    ($ins:literal, $p:expr) => {{
        let (c0, c1, c2, c3): (f64, f64, f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " {{d16, d17, d18, d19}}, [{p}]"),
                p = in(reg) $p,
                out("d16") c0, out("d17") c1, out("d18") c2, out("d19") c3,
                options(pure, readonly, nostack, preserves_flags),
            );
        }
        ((c0, c1), (c2, c3))
    }};
}
#[inline(always)]
pub unsafe fn vld2q_u8(p: *const u8) -> uint8x16x2_t {
    let ((a0, a1), (b0, b1)) = ld2!("vld2.8", p);
    uint8x16x2_t(uint8x16_t(a0, a1), uint8x16_t(b0, b1))
}
#[inline(always)]
pub unsafe fn vld2q_u32(p: *const u32) -> uint32x4x2_t {
    let ((a0, a1), (b0, b1)) = ld2!("vld2.32", p);
    uint32x4x2_t(uint32x4_t(a0, a1), uint32x4_t(b0, b1))
}
#[inline(always)]
pub unsafe fn vld3q_u8(p: *const u8) -> uint8x16x3_t {
    let (a0, a1, a2, b0, b1, b2): (f64, f64, f64, f64, f64, f64);
    unsafe {
        asm!(
            ".fpu neon",
            "vld3.8 {{d16, d17, d18}}, [{p}]!",
            "vld3.8 {{d19, d20, d21}}, [{p}]",
            p = inout(reg) p => _,
            out("d16") a0, out("d17") a1, out("d18") a2,
            out("d19") b0, out("d20") b1, out("d21") b2,
            options(pure, readonly, nostack, preserves_flags),
        );
    }
    uint8x16x3_t(uint8x16_t(a0, b0), uint8x16_t(a1, b1), uint8x16_t(a2, b2))
}
#[inline(always)]
pub unsafe fn vst3q_u8(p: *mut u8, v: uint8x16x3_t) {
    unsafe {
        asm!(
            ".fpu neon",
            "vst3.8 {{d16, d17, d18}}, [{p}]!",
            "vst3.8 {{d19, d20, d21}}, [{p}]",
            p = inout(reg) p => _,
            in("d16") v.0.0, in("d17") v.1.0, in("d18") v.2.0,
            in("d19") v.0.1, in("d20") v.1.1, in("d21") v.2.1,
            options(nostack, preserves_flags),
        );
    }
}
#[inline(always)]
pub unsafe fn vld4q_u8(p: *const u8) -> uint8x16x4_t {
    let (a0, a1, a2, a3, b0, b1, b2, b3): (f64, f64, f64, f64, f64, f64, f64, f64);
    unsafe {
        asm!(
            ".fpu neon",
            "vld4.8 {{d16, d17, d18, d19}}, [{p}]!",
            "vld4.8 {{d20, d21, d22, d23}}, [{p}]",
            p = inout(reg) p => _,
            out("d16") a0, out("d17") a1, out("d18") a2, out("d19") a3,
            out("d20") b0, out("d21") b1, out("d22") b2, out("d23") b3,
            options(pure, readonly, nostack, preserves_flags),
        );
    }
    uint8x16x4_t(
        uint8x16_t(a0, b0),
        uint8x16_t(a1, b1),
        uint8x16_t(a2, b2),
        uint8x16_t(a3, b3),
    )
}
#[inline(always)]
pub unsafe fn vst4q_u8(p: *mut u8, v: uint8x16x4_t) {
    unsafe {
        asm!(
            ".fpu neon",
            "vst4.8 {{d16, d17, d18, d19}}, [{p}]!",
            "vst4.8 {{d20, d21, d22, d23}}, [{p}]",
            p = inout(reg) p => _,
            in("d16") v.0.0, in("d17") v.1.0, in("d18") v.2.0, in("d19") v.3.0,
            in("d20") v.0.1, in("d21") v.1.1, in("d22") v.2.1, in("d23") v.3.1,
            options(nostack, preserves_flags),
        );
    }
}

// ---------------------------------------------------------------------------
// Widening, narrowing and widening multiplies (fixed `q8`/`q9`).
// ---------------------------------------------------------------------------

/// `$ins q8, a[, b]` on `d` inputs, giving a `q` result.
macro_rules! widen {
    ($ins:literal, $a:expr) => {{
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " q8, {a}"),
                a = in(dreg) $a, out("d16") o0, out("d17") o1,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        (o0, o1)
    }};
    ($ins:literal, $a:expr, $b:expr) => {{
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " q8, {a}, {b}"),
                a = in(dreg) $a, b = in(dreg) $b, out("d16") o0, out("d17") o1,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        (o0, o1)
    }};
}
/// `$ins o, q8` on a `q` input, giving a `d` result.
macro_rules! narrow {
    ($ins:literal, $a:expr) => {{
        let a = $a;
        let o: f64;
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " {o}, q8"),
                in("d16") a.0, in("d17") a.1, o = out(dreg) o,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        o
    }};
}

#[inline(always)]
pub unsafe fn vmovl_u8(a: uint8x8_t) -> uint16x8_t {
    let (o0, o1) = widen!("vmovl.u8", a.0);
    uint16x8_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vmovl_u16(a: uint16x4_t) -> uint32x4_t {
    let (o0, o1) = widen!("vmovl.u16", a.0);
    uint32x4_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vaddl_u8(a: uint8x8_t, b: uint8x8_t) -> uint16x8_t {
    let (o0, o1) = widen!("vaddl.u8", a.0, b.0);
    uint16x8_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vmull_u8(a: uint8x8_t, b: uint8x8_t) -> uint16x8_t {
    let (o0, o1) = widen!("vmull.u8", a.0, b.0);
    uint16x8_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vmull_s16(a: int16x4_t, b: int16x4_t) -> int32x4_t {
    let (o0, o1) = widen!("vmull.s16", a.0, b.0);
    int32x4_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vmull_u16(a: uint16x4_t, b: uint16x4_t) -> uint32x4_t {
    let (o0, o1) = widen!("vmull.u16", a.0, b.0);
    uint32x4_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vmull_n_u16(a: uint16x4_t, b: u16) -> uint32x4_t {
    unsafe { vmull_u16(a, vdup_n_u16(b)) }
}
#[inline(always)]
pub unsafe fn vsubl_u8(a: uint8x8_t, b: uint8x8_t) -> uint16x8_t {
    let (o0, o1) = widen!("vsubl.u8", a.0, b.0);
    uint16x8_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vsubl_high_u8(a: uint8x16_t, b: uint8x16_t) -> uint16x8_t {
    let (o0, o1) = widen!("vsubl.u8", a.1, b.1);
    uint16x8_t(o0, o1)
}

/// `vmlal` into a `q` accumulator held in `q8`.
macro_rules! mlal {
    ($ins:literal, $acc:expr, $a:expr, $b:expr) => {{
        let acc = $acc;
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " q8, {a}, {b}"),
                a = in(dreg) $a, b = in(dreg) $b,
                inout("d16") acc.0 => o0, inout("d17") acc.1 => o1,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        (o0, o1)
    }};
}
#[inline(always)]
pub unsafe fn vmlal_u8(acc: uint16x8_t, a: uint8x8_t, b: uint8x8_t) -> uint16x8_t {
    let (o0, o1) = mlal!("vmlal.u8", acc, a.0, b.0);
    uint16x8_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vmlal_s16(acc: int32x4_t, a: int16x4_t, b: int16x4_t) -> int32x4_t {
    let (o0, o1) = mlal!("vmlal.s16", acc, a.0, b.0);
    int32x4_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vmlal_n_u16(acc: uint32x4_t, a: uint16x4_t, b: u16) -> uint32x4_t {
    let b = unsafe { vdup_n_u16(b) };
    let (o0, o1) = mlal!("vmlal.u16", acc, a.0, b.0);
    uint32x4_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vmlaq_n_u16(acc: uint16x8_t, a: uint16x8_t, b: u16) -> uint16x8_t {
    let b = unsafe { vdupq_n_u16(b) };
    unsafe { vaddq_u16(acc, vmulq_u16(a, b)) }
}
#[inline(always)]
pub unsafe fn vmulq_n_s16(a: int16x8_t, b: i16) -> int16x8_t {
    let b = unsafe { vdupq_n_s16(b) };
    int16x8_t(d3!("vmul.i16", a.0, b.0), d3!("vmul.i16", a.1, b.1))
}
#[inline(always)]
pub unsafe fn vmulq_n_u32(a: uint32x4_t, b: u32) -> uint32x4_t {
    unsafe { vmulq_u32(a, vdupq_n_u32(b)) }
}

#[inline(always)]
pub unsafe fn vqmovn_u16(a: uint16x8_t) -> uint8x8_t {
    uint8x8_t(narrow!("vqmovn.u16", a))
}
#[inline(always)]
pub unsafe fn vqmovn_u32(a: uint32x4_t) -> uint16x4_t {
    uint16x4_t(narrow!("vqmovn.u32", a))
}
#[inline(always)]
pub unsafe fn vqmovun_s16(a: int16x8_t) -> uint8x8_t {
    uint8x8_t(narrow!("vqmovun.s16", a))
}

/// A narrowing shift `$ins o, q8, #N`, one arm per legal count.
macro_rules! shrn {
    ($ins:literal, $a:expr, $n:expr, [$($k:literal)*]) => {{
        let a = $a;
        match $n {
            $($k => {
                let o: f64;
                unsafe {
                    asm!(
                        ".fpu neon",
                        concat!($ins, " {o}, q8, #", stringify!($k)),
                        in("d16") a.0, in("d17") a.1, o = out(dreg) o,
                        options(pure, nomem, nostack, preserves_flags),
                    );
                }
                o
            })*
            _ => panic!("narrowing shift count out of range"),
        }
    }};
}
#[inline(always)]
pub unsafe fn vmovn_u16(a: uint16x8_t) -> uint8x8_t {
    let o: f64;
    unsafe {
        asm!(
            ".fpu neon",
            "vmovn.i16 {o}, q8",
            in("d16") a.0,
            in("d17") a.1,
            o = out(dreg) o,
            options(pure, nomem, nostack, preserves_flags),
        );
    }
    uint8x8_t(o)
}
#[inline(always)]
pub unsafe fn vshrn_n_u16<const N: i32>(a: uint16x8_t) -> uint8x8_t {
    uint8x8_t(shrn!("vshrn.i16", a, N, [1 2 3 4 5 6 7 8]))
}
#[inline(always)]
pub unsafe fn vrshrn_n_u16<const N: i32>(a: uint16x8_t) -> uint8x8_t {
    uint8x8_t(shrn!("vrshrn.i16", a, N, [1 2 3 4 5 6 7 8]))
}
#[inline(always)]
pub unsafe fn vshrn_n_u32<const N: i32>(a: uint32x4_t) -> uint16x4_t {
    uint16x4_t(shrn!("vshrn.i32", a, N, [1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16]))
}
#[inline(always)]
pub unsafe fn vrshrn_n_u32<const N: i32>(a: uint32x4_t) -> uint16x4_t {
    uint16x4_t(shrn!("vrshrn.i32", a, N, [1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16]))
}
#[inline(always)]
pub unsafe fn vrshrn_n_s32<const N: i32>(a: int32x4_t) -> int16x4_t {
    int16x4_t(shrn!("vrshrn.i32", a, N, [1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16]))
}

/// An immediate shift of both halves, one arm per legal count.
macro_rules! shift_q {
    ($ins:literal, $a:expr, $n:expr, [$($k:literal)*]) => {{
        let a = $a;
        match $n {
            $($k => {
                let (o0, o1): (f64, f64);
                unsafe {
                    asm!(
                        ".fpu neon",
                        concat!($ins, " {o0}, {a0}, #", stringify!($k)),
                        concat!($ins, " {o1}, {a1}, #", stringify!($k)),
                        a0 = in(dreg) a.0, a1 = in(dreg) a.1,
                        o0 = out(dreg) o0, o1 = lateout(dreg) o1,
                        options(pure, nomem, nostack, preserves_flags),
                    );
                }
                (o0, o1)
            })*
            _ => panic!("shift count out of range"),
        }
    }};
}
#[inline(always)]
pub unsafe fn vshrq_n_u8<const N: i32>(a: uint8x16_t) -> uint8x16_t {
    let (o0, o1) = shift_q!("vshr.u8", a, N, [1 2 3 4 5 6 7 8]);
    uint8x16_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vshlq_n_u16<const N: i32>(a: uint16x8_t) -> uint16x8_t {
    let (o0, o1) = shift_q!("vshl.i16", a, N, [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15]);
    uint16x8_t(o0, o1)
}
#[inline(always)]
pub unsafe fn vshrq_n_u16<const N: i32>(a: uint16x8_t) -> uint16x8_t {
    let (o0, o1) = shift_q!("vshr.u16", a, N, [1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16]);
    uint16x8_t(o0, o1)
}

// ---------------------------------------------------------------------------
// Single precision (VFP, IEEE).
// ---------------------------------------------------------------------------

#[inline(always)]
pub unsafe fn vaddq_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
    float32x4_t(core::array::from_fn(|i| a.0[i] + b.0[i]))
}
#[inline(always)]
pub unsafe fn vmulq_f32(a: float32x4_t, b: float32x4_t) -> float32x4_t {
    float32x4_t(core::array::from_fn(|i| a.0[i] * b.0[i]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(seed: u32, n: usize) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                state as u8
            })
            .collect()
    }

    fn get16(v: uint8x16_t) -> [u8; 16] {
        let mut out = [0u8; 16];
        unsafe { vst1q_u8(out.as_mut_ptr(), v) };
        out
    }
    fn get_u16(v: uint16x8_t) -> [u16; 8] {
        let mut out = [0u16; 8];
        unsafe { vst1q_u16(out.as_mut_ptr(), v) };
        out
    }
    fn get_u32(v: uint32x4_t) -> [u32; 4] {
        let mut out = [0u32; 4];
        unsafe { vst1q_u32(out.as_mut_ptr(), v) };
        out
    }
    fn get8(v: uint8x8_t) -> [u8; 8] {
        let mut out = [0u8; 8];
        unsafe { vst1_u8(out.as_mut_ptr(), v) };
        out
    }

    /// Each emulated aarch64 form against its definition, on random lanes.
    #[test]
    fn aarch64_forms_match_their_definitions() {
        if !super::super::available() {
            return;
        }
        for seed in 1..200u32 {
            let a = bytes(seed, 64);
            let b = bytes(seed.wrapping_mul(7919), 64);
            unsafe {
                let va = vld1q_u8(a.as_ptr());
                let vb = vld1q_u8(b.as_ptr());
                // uzp1, addp, ext.
                let want: Vec<u8> = (0..8)
                    .map(|i| a[2 * i])
                    .chain((0..8).map(|i| b[2 * i]))
                    .collect();
                assert_eq!(get16(vuzp1q_u8(va, vb)).to_vec(), want);
                let want: Vec<u8> = (0..8)
                    .map(|i| a[2 * i].wrapping_add(a[2 * i + 1]))
                    .chain((0..8).map(|i| b[2 * i].wrapping_add(b[2 * i + 1])))
                    .collect();
                assert_eq!(get16(vpaddq_u8(va, vb)).to_vec(), want);
                let cat: Vec<u8> = a[..16].iter().chain(&b[..16]).copied().collect();
                assert_eq!(get16(vextq_u8::<5>(va, vb)).to_vec(), cat[5..21].to_vec());
                assert_eq!(get16(vextq_u8::<8>(va, vb)).to_vec(), cat[8..24].to_vec());
                assert_eq!(get16(vextq_u8::<13>(va, vb)).to_vec(), cat[13..29].to_vec());
                let ua = vreinterpretq_u16_u8(va);
                let ub = vreinterpretq_u16_u8(vb);
                assert_eq!(
                    get16(vreinterpretq_u8_u16(vextq_u16::<3>(ua, ub))).to_vec(),
                    cat[6..22].to_vec()
                );
                // Reductions.
                assert_eq!(vmaxvq_u8(va), *a[..16].iter().max().unwrap());
                assert_eq!(vminvq_u8(va), *a[..16].iter().min().unwrap());
                assert_eq!(vmaxv_u8(vget_high_u8(va)), *a[8..16].iter().max().unwrap());
                assert_eq!(vminv_u8(vget_low_u8(va)), *a[..8].iter().min().unwrap());
                let lanes16 = get_u16(ua);
                assert_eq!(
                    vaddvq_u16(ua),
                    lanes16.iter().fold(0u16, |s, &v| s.wrapping_add(v))
                );
                assert_eq!(
                    vaddlvq_u16(ua),
                    lanes16.iter().map(|&v| u32::from(v)).sum::<u32>()
                );
                assert_eq!(
                    vaddlv_u16(vget_low_u16(ua)),
                    lanes16[..4].iter().map(|&v| u32::from(v)).sum::<u32>()
                );
                assert_eq!(
                    vaddlvq_u8(va),
                    a[..16].iter().map(|&v| u16::from(v)).sum::<u16>()
                );
                // Lanes.
                assert_eq!(vgetq_lane_u16::<5>(ua), lanes16[5]);
                assert_eq!(
                    vgetq_lane_s16::<2>(vreinterpretq_s16_u16(ua)),
                    lanes16[2] as i16
                );
                assert_eq!(
                    vgetq_lane_u64::<1>(vreinterpretq_u64_u8(va)),
                    u64::from_le_bytes(a[8..16].try_into().unwrap())
                );
                // Widening, narrowing, multiplies.
                let wide = get_u16(vmovl_u8(vget_high_u8(va)));
                assert_eq!(
                    wide.to_vec(),
                    a[8..16].iter().map(|&v| u16::from(v)).collect::<Vec<_>>()
                );
                let prod = get_u16(vmull_u8(vget_low_u8(va), vget_low_u8(vb)));
                for i in 0..8 {
                    assert_eq!(prod[i], u16::from(a[i]) * u16::from(b[i]));
                }
                let acc = vmlal_u8(ub, vget_low_u8(va), vget_low_u8(vb));
                let accl = get_u16(acc);
                let ubl = get_u16(ub);
                for i in 0..8 {
                    assert_eq!(
                        accl[i],
                        ubl[i].wrapping_add(u16::from(a[i]) * u16::from(b[i]))
                    );
                }
                let sub_low = get_u16(vsubl_u8(vget_low_u8(va), vget_low_u8(vb)));
                let sub_high = get_u16(vsubl_high_u8(va, vb));
                for i in 0..8 {
                    assert_eq!(sub_low[i], u16::from(a[i]).wrapping_sub(u16::from(b[i])));
                    assert_eq!(
                        sub_high[i],
                        u16::from(a[8 + i]).wrapping_sub(u16::from(b[8 + i]))
                    );
                }
                let n = get8(vqmovn_u16(ua));
                for i in 0..8 {
                    assert_eq!(n[i], lanes16[i].min(255) as u8);
                }
                let n = get8(vqmovun_s16(vreinterpretq_s16_u16(ua)));
                for i in 0..8 {
                    assert_eq!(n[i], (lanes16[i] as i16).clamp(0, 255) as u8);
                }
                let n = get8(vshrn_n_u16::<4>(ua));
                for i in 0..8 {
                    assert_eq!(n[i], (lanes16[i] >> 4) as u8);
                }
                let w32 = vmull_n_u16(vget_high_u16(ua), 1234);
                let w = get_u32(w32);
                for i in 0..4 {
                    assert_eq!(w[i], u32::from(lanes16[4 + i]) * 1234);
                }
                let m = get_u32(vmlal_n_u16(w32, vget_low_u16(ua), 77));
                for i in 0..4 {
                    assert_eq!(m[i], w[i].wrapping_add(u32::from(lanes16[i]) * 77));
                }
                let q32 = get16(vreinterpretq_u8_u32(w32));
                let n = vqmovn_u32(vld1q_u32(q32.as_ptr().cast()));
                let bits = n.0.to_bits();
                for i in 0..4 {
                    assert_eq!((bits >> (16 * i)) as u16, w[i].min(65535) as u16);
                }
                let s = get_u16(vshlq_n_u16::<3>(ua));
                let r = get_u16(vshrq_n_u16::<5>(ua));
                for i in 0..8 {
                    assert_eq!(s[i], lanes16[i] << 3);
                    assert_eq!(r[i], lanes16[i] >> 5);
                }
                let p = get_u16(vpadalq_u8(ub, va));
                for i in 0..8 {
                    assert_eq!(
                        p[i],
                        ubl[i].wrapping_add(u16::from(a[2 * i]) + u16::from(a[2 * i + 1]))
                    );
                }
                // Structured loads and stores round-trip and split channels.
                let l3 = vld3q_u8(a.as_ptr());
                assert_eq!(
                    get16(l3.1).to_vec(),
                    (0..16).map(|i| a[3 * i + 1]).collect::<Vec<_>>()
                );
                let mut back = [0u8; 48];
                vst3q_u8(back.as_mut_ptr(), l3);
                assert_eq!(&back[..], &a[..48]);
                let l4 = vld4q_u8(a.as_ptr());
                assert_eq!(
                    get16(l4.3).to_vec(),
                    (0..16).map(|i| a[4 * i + 3]).collect::<Vec<_>>()
                );
                let mut back = [0u8; 64];
                vst4q_u8(back.as_mut_ptr(), l4);
                assert_eq!(&back[..], &a[..64]);
                let l2 = vld2q_u8(a.as_ptr());
                assert_eq!(
                    get16(l2.0).to_vec(),
                    (0..16).map(|i| a[2 * i]).collect::<Vec<_>>()
                );
                assert_eq!(
                    get16(l2.1).to_vec(),
                    (0..16).map(|i| a[2 * i + 1]).collect::<Vec<_>>()
                );
                // Pairwise widening, not, lanes, create, byte sum.
                let p32 = get_u32(vpaddlq_u16(ua));
                for i in 0..4 {
                    assert_eq!(
                        p32[i],
                        u32::from(lanes16[2 * i]) + u32::from(lanes16[2 * i + 1])
                    );
                }
                let p64 = vpaddlq_u32(vreinterpretq_u32_u8(va));
                let w = get_u32(vreinterpretq_u32_u8(va));
                assert_eq!(vgetq_lane_u64::<1>(p64), u64::from(w[2]) + u64::from(w[3]));
                assert_eq!(
                    get16(vmvnq_u8(va)).to_vec(),
                    a[..16].iter().map(|v| !v).collect::<Vec<_>>()
                );
                assert_eq!(vgetq_lane_u8::<11>(va), a[11]);
                assert_eq!(vgetq_lane_u8::<3>(va), a[3]);
                assert_eq!(
                    get8(vcreate_u8(0x0807_0605_0403_0201)),
                    [1, 2, 3, 4, 5, 6, 7, 8]
                );
                assert_eq!(
                    vaddv_u8(vget_high_u8(va)),
                    a[8..16].iter().fold(0u8, |s, &v| s.wrapping_add(v))
                );
                // Select and the lane-wise forms.
                let mask = vcgtq_u8(va, vb);
                let sel = get16(vbslq_u8(mask, va, vb));
                for i in 0..16 {
                    assert_eq!(sel[i], a[i].max(b[i]));
                }
                let le = get16(vcleq_u8(va, vb));
                for i in 0..16 {
                    assert_eq!(le[i], if a[i] <= b[i] { 255 } else { 0 });
                }
            }
        }
    }
}
