//! 32-bit ARM NEON lane types, chosen at runtime when
//! [`crate::armv7::available`] finds NEON.
//!
//! The pinned toolchain has no stable NEON intrinsics or `neon` target
//! feature on 32-bit ARM, so every primitive is a short inline asm block
//! (`.fpu neon`) on `dreg` operands. A register value is a pair of `f64`
//! holding the two 64-bit halves of a 128-bit NEON register: the compiler
//! keeps `f64` in VFP `d` registers and never does arithmetic on them, so it
//! allocates and moves the halves (bit-exact) between the asm blocks, and a
//! kernel body compiles to a loop of NEON instructions on `d` registers. A
//! 128-bit operation is two 64-bit instructions, which is how the Cortex-A7
//! executes the `q` forms anyway. Forms that need consecutive registers
//! (`vmovl`, `vqmovn`, `vmull`, `vld2`..`vld4`, `vtbl`) name fixed
//! registers in `d16`-`d23`, and the compiler moves the halves there.
//!
//! The single-precision lanes are plain `[f32; 4]` arithmetic on VFP: NEON
//! single precision flushes subnormals to zero and returns the default NaN,
//! so it is not exact against the scalar reference; VFP is IEEE.
#![allow(unsafe_code)]

use core::arch::asm;

use super::{F32x, I16x, I32x, U8Kernel, U8x, sealed::Sealed};

pub(super) fn run<K: U8Kernel>(kernel: K) -> K::Output {
    kernel.run::<ArmU8>()
}

/// The two 64-bit halves of a 128-bit register, low half first.
#[derive(Clone, Copy)]
pub(super) struct D2(f64, f64);

impl D2 {
    #[inline(always)]
    fn from_words(low: u64, high: u64) -> Self {
        Self(f64::from_bits(low), f64::from_bits(high))
    }
    #[inline(always)]
    fn words(self) -> (u64, u64) {
        (self.0.to_bits(), self.1.to_bits())
    }
}

// SAFETY (every asm block below): `dispatch` selects these lane types only
// when `crate::armv7::available()` found NEON. The blocks touch only their
// operands and the fixed registers they declare; loads and stores are
// preceded by a slice length check.

/// One instruction per half: `ins o, a, b`.
macro_rules! bin {
    ($ins:literal, $a:expr, $b:expr) => {{
        let (a, b): (D2, D2) = ($a, $b);
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " {o0}, {a0}, {b0}"),
                concat!($ins, " {o1}, {a1}, {b1}"),
                a0 = in(dreg) a.0, a1 = in(dreg) a.1, b0 = in(dreg) b.0, b1 = in(dreg) b.1,
                o0 = out(dreg) o0, o1 = lateout(dreg) o1,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        D2(o0, o1)
    }};
}

/// One instruction per half: `ins o, a`.
macro_rules! un {
    ($ins:literal, $a:expr) => {{
        let a: D2 = $a;
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " {o0}, {a0}"),
                concat!($ins, " {o1}, {a1}"),
                a0 = in(dreg) a.0, a1 = in(dreg) a.1,
                o0 = out(dreg) o0, o1 = lateout(dreg) o1,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        D2(o0, o1)
    }};
}

/// An immediate shift by the constant `$n`, one arm per legal count (asm
/// `const` operands cannot name generic parameters); the match folds to one
/// arm after monomorphisation. Counts outside `$k` take `$fallback`.
macro_rules! shift {
    ($ins:literal, $a:expr, $n:expr, $fallback:expr, [$($k:literal)*]) => {{
        let a: D2 = $a;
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
                D2(o0, o1)
            })*
            _ => $fallback,
        }
    }};
}

/// `vdup` of a general register into both halves.
macro_rules! dup {
    ($ins:literal, $value:expr) => {{
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                concat!($ins, " {o0}, {r}"),
                concat!($ins, " {o1}, {r}"),
                r = in(reg) $value,
                o0 = out(dreg) o0, o1 = out(dreg) o1,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        D2(o0, o1)
    }};
}

/// `vbsl`: bits of `if_set` where `mask` is set, else of `if_clear`.
#[inline(always)]
fn bsl(mask: D2, if_set: D2, if_clear: D2) -> D2 {
    let (m0, m1): (f64, f64);
    unsafe {
        asm!(
            ".fpu neon",
            "vbsl {m0}, {s0}, {c0}",
            "vbsl {m1}, {s1}, {c1}",
            m0 = inout(dreg) mask.0 => m0, m1 = inout(dreg) mask.1 => m1,
            s0 = in(dreg) if_set.0, s1 = in(dreg) if_set.1,
            c0 = in(dreg) if_clear.0, c1 = in(dreg) if_clear.1,
            options(pure, nomem, nostack, preserves_flags),
        );
    }
    D2(m0, m1)
}

/// Sixteen bytes from `src`.
///
/// # Safety
/// `src` is valid for 16 byte reads.
#[inline(always)]
unsafe fn load16(src: *const u8) -> D2 {
    let (o0, o1): (f64, f64);
    unsafe {
        asm!(
            ".fpu neon",
            "vld1.8 {{{o0}}}, [{p}]!",
            "vld1.8 {{{o1}}}, [{p}]",
            p = inout(reg) src => _,
            o0 = out(dreg) o0, o1 = out(dreg) o1,
            options(pure, readonly, nostack, preserves_flags),
        );
    }
    D2(o0, o1)
}

/// Sixteen bytes to `dst`.
///
/// # Safety
/// `dst` is valid for 16 byte writes.
#[inline(always)]
unsafe fn store16(dst: *mut u8, value: D2) {
    unsafe {
        asm!(
            ".fpu neon",
            "vst1.8 {{{a0}}}, [{p}]!",
            "vst1.8 {{{a1}}}, [{p}]",
            p = inout(reg) dst => _,
            a0 = in(dreg) value.0, a1 = in(dreg) value.1,
            options(nostack, preserves_flags),
        );
    }
}

/// `vzip`/`vuzp` of the two `d` registers `x` and `y`, in place.
macro_rules! pair_op {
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

/// `vext.8 o, x, y, #m` for `m` in `1..8`.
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

/// Bytes `k..k + 16` of `a` followed by `b`.
#[inline(always)]
fn concat_shift_bytes(a: D2, b: D2, k: usize) -> D2 {
    assert!(k <= 16, "concat shift past the register");
    let regs = [a.0, a.1, b.0, b.1];
    let (q, m) = (k / 8, k % 8);
    if m == 0 {
        D2(regs[q], regs[(q + 1).min(3)])
    } else {
        D2(
            ext8(regs[q], regs[q + 1], m),
            ext8(regs[q + 1], regs[q + 2], m),
        )
    }
}

#[derive(Clone, Copy)]
pub(super) struct ArmU8(D2);
#[derive(Clone, Copy)]
pub(super) struct ArmI16(D2);
#[derive(Clone, Copy)]
pub(super) struct ArmI32(D2);
#[derive(Clone, Copy)]
pub(super) struct ArmF32([f32; 4]);

impl Sealed for ArmU8 {}
impl Sealed for ArmI16 {}
impl Sealed for ArmI32 {}
impl Sealed for ArmF32 {}

impl U8x for ArmU8 {
    const LANES: usize = 16;
    const FAST_CHANNEL_SPLIT: bool = true;
    type I16 = ArmI16;

    #[inline(always)]
    fn widen(self) -> [ArmI16; 2] {
        let (w0, w1, w2, w3): (f64, f64, f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                "vmovl.u8 q8, {a0}",
                "vmovl.u8 q9, {a1}",
                a0 = in(dreg) self.0.0, a1 = in(dreg) self.0.1,
                out("d16") w0, out("d17") w1, out("d18") w2, out("d19") w3,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        [ArmI16(D2(w0, w1)), ArmI16(D2(w2, w3))]
    }
    #[inline(always)]
    fn narrow_sat(parts: [ArmI16; 2]) -> Self {
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                "vqmovun.s16 {o0}, q8",
                "vqmovun.s16 {o1}, q9",
                in("d16") parts[0].0.0, in("d17") parts[0].0.1,
                in("d18") parts[1].0.0, in("d19") parts[1].0.1,
                o0 = out(dreg) o0, o1 = lateout(dreg) o1,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        Self(D2(o0, o1))
    }
    /// Mask lanes are 0 or -1; the signed saturating narrow keeps -1 as
    /// 0xFF.
    #[inline(always)]
    fn narrow_mask(parts: [ArmI16; 2]) -> Self {
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                "vqmovn.s16 {o0}, q8",
                "vqmovn.s16 {o1}, q9",
                in("d16") parts[0].0.0, in("d17") parts[0].0.1,
                in("d18") parts[1].0.0, in("d19") parts[1].0.1,
                o0 = out(dreg) o0, o1 = lateout(dreg) o1,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        Self(D2(o0, o1))
    }
    #[inline(always)]
    fn reverse(self) -> Self {
        let swapped = un!("vrev64.8", self.0);
        Self(D2(swapped.1, swapped.0))
    }
    #[inline(always)]
    fn reverse_quads(self) -> Self {
        let swapped = un!("vrev64.32", self.0);
        Self(D2(swapped.1, swapped.0))
    }
    #[inline(always)]
    fn zip_quads(a: Self, b: Self) -> [Self; 2] {
        let (x0, y0) = pair_op!("vzip.32", a.0.0, b.0.0);
        let (x1, y1) = pair_op!("vzip.32", a.0.1, b.0.1);
        [Self(D2(x0, y0)), Self(D2(x1, y1))]
    }
    #[inline(always)]
    fn unzip_quads(a: Self, b: Self) -> [Self; 2] {
        let (ae, ao) = pair_op!("vuzp.32", a.0.0, a.0.1);
        let (be, bo) = pair_op!("vuzp.32", b.0.0, b.0.1);
        [Self(D2(ae, be)), Self(D2(ao, bo))]
    }
    #[inline(always)]
    fn concat_shift<const K: usize>(a: Self, b: Self) -> Self {
        Self(concat_shift_bytes(a.0, b.0, K))
    }
    #[inline(always)]
    fn concat_shift_back<const K: usize>(a: Self, b: Self) -> Self {
        assert!(K <= 16, "concat shift past the register");
        Self(concat_shift_bytes(a.0, b.0, 16 - K))
    }
    /// `vtbl` on the 16-byte table; indices of 16 or more give 0.
    #[inline(always)]
    fn lookup16(self, table: &[u8; 16]) -> Self {
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                "vld1.8 {{d16, d17}}, [{t}]",
                "vtbl.8 {o0}, {{d16, d17}}, {a0}",
                "vtbl.8 {o1}, {{d16, d17}}, {a1}",
                t = in(reg) table.as_ptr(),
                a0 = in(dreg) self.0.0, a1 = in(dreg) self.0.1,
                o0 = out(dreg) o0, o1 = out(dreg) o1,
                out("d16") _, out("d17") _,
                options(pure, readonly, nostack, preserves_flags),
            );
        }
        Self(D2(o0, o1))
    }
    /// Eight 32-byte `vtbl`/`vtbx` lookups; stepping the index down by 32
    /// wraps the lanes of earlier quarters out of range, so `vtbx` keeps
    /// them.
    #[inline(always)]
    fn lookup256(self, table: &[u8; 256]) -> Self {
        macro_rules! step {
            () => {
                concat!(
                    "vsub.i8 {i0}, {i0}, d20\n",
                    "vsub.i8 {i1}, {i1}, d20\n",
                    "vld1.8 {{d16, d17, d18, d19}}, [{t}]!\n",
                    "vtbx.8 {o0}, {{d16, d17, d18, d19}}, {i0}\n",
                    "vtbx.8 {o1}, {{d16, d17, d18, d19}}, {i1}\n",
                )
            };
        }
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                "vmov.i8 d20, #32",
                "vld1.8 {{d16, d17, d18, d19}}, [{t}]!",
                "vtbl.8 {o0}, {{d16, d17, d18, d19}}, {i0}",
                "vtbl.8 {o1}, {{d16, d17, d18, d19}}, {i1}",
                step!(), step!(), step!(), step!(), step!(), step!(), step!(),
                t = inout(reg) table.as_ptr() => _,
                i0 = inout(dreg) self.0.0 => _, i1 = inout(dreg) self.0.1 => _,
                o0 = out(dreg) o0, o1 = out(dreg) o1,
                out("d16") _, out("d17") _, out("d18") _, out("d19") _, out("d20") _,
                options(pure, readonly, nostack, preserves_flags),
            );
        }
        Self(D2(o0, o1))
    }
    #[inline(always)]
    fn sum_abs_diff(self, other: Self) -> u32 {
        let sum: u32;
        unsafe {
            asm!(
                ".fpu neon",
                "vabdl.u8 q8, {a0}, {b0}",
                "vabal.u8 q8, {a1}, {b1}",
                "vpaddl.u16 q8, q8",
                "vpaddl.u32 q8, q8",
                "vadd.i64 d16, d16, d17",
                "vmov.32 {s}, d16[0]",
                a0 = in(dreg) self.0.0, a1 = in(dreg) self.0.1,
                b0 = in(dreg) other.0.0, b1 = in(dreg) other.0.1,
                s = out(reg) sum,
                out("d16") _, out("d17") _,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        sum
    }
    #[inline(always)]
    fn unzip(a: Self, b: Self) -> [Self; 2] {
        let (ae, ao) = pair_op!("vuzp.8", a.0.0, a.0.1);
        let (be, bo) = pair_op!("vuzp.8", b.0.0, b.0.1);
        [Self(D2(ae, be)), Self(D2(ao, bo))]
    }
    #[inline(always)]
    fn zip(a: Self, b: Self) -> [Self; 2] {
        let (x0, y0) = pair_op!("vzip.8", a.0.0, b.0.0);
        let (x1, y1) = pair_op!("vzip.8", a.0.1, b.0.1);
        [Self(D2(x0, y0)), Self(D2(x1, y1))]
    }
    #[inline(always)]
    fn pair_sums(self, next: Self) -> [ArmI16; 2] {
        [
            ArmI16(un!("vpaddl.u8", self.0)),
            ArmI16(un!("vpaddl.u8", next.0)),
        ]
    }
    #[inline(always)]
    fn any(self) -> bool {
        let (low, high) = self.0.words();
        low | high != 0
    }
    #[inline(always)]
    fn first_set_lane(self) -> Option<usize> {
        let (low, high) = self.0.words();
        if low != 0 {
            Some(low.trailing_zeros() as usize / 8)
        } else if high != 0 {
            Some(8 + high.trailing_zeros() as usize / 8)
        } else {
            None
        }
    }
    #[inline(always)]
    fn load2(src: &[u8]) -> [Self; 2] {
        assert!(src.len() >= 32);
        let (c0, c1, c2, c3): (f64, f64, f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                "vld2.8 {{d16, d17, d18, d19}}, [{p}]",
                p = in(reg) src.as_ptr(),
                out("d16") c0, out("d17") c1, out("d18") c2, out("d19") c3,
                options(pure, readonly, nostack, preserves_flags),
            );
        }
        [Self(D2(c0, c1)), Self(D2(c2, c3))]
    }
    #[inline(always)]
    fn store2(channels: [Self; 2], dst: &mut [u8]) {
        assert!(dst.len() >= 32);
        unsafe {
            asm!(
                ".fpu neon",
                "vst2.8 {{d16, d17, d18, d19}}, [{p}]",
                p = in(reg) dst.as_mut_ptr(),
                in("d16") channels[0].0.0, in("d17") channels[0].0.1,
                in("d18") channels[1].0.0, in("d19") channels[1].0.1,
                options(nostack, preserves_flags),
            );
        }
    }
    #[inline(always)]
    fn load3(src: &[u8]) -> [Self; 3] {
        assert!(src.len() >= 48);
        let (a0, a1, a2, b0, b1, b2): (f64, f64, f64, f64, f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                "vld3.8 {{d16, d17, d18}}, [{p}]!",
                "vld3.8 {{d19, d20, d21}}, [{p}]",
                p = inout(reg) src.as_ptr() => _,
                out("d16") a0, out("d17") a1, out("d18") a2,
                out("d19") b0, out("d20") b1, out("d21") b2,
                options(pure, readonly, nostack, preserves_flags),
            );
        }
        [Self(D2(a0, b0)), Self(D2(a1, b1)), Self(D2(a2, b2))]
    }
    #[inline(always)]
    fn store3(channels: [Self; 3], dst: &mut [u8]) {
        assert!(dst.len() >= 48);
        unsafe {
            asm!(
                ".fpu neon",
                "vst3.8 {{d16, d17, d18}}, [{p}]!",
                "vst3.8 {{d19, d20, d21}}, [{p}]",
                p = inout(reg) dst.as_mut_ptr() => _,
                in("d16") channels[0].0.0, in("d17") channels[1].0.0, in("d18") channels[2].0.0,
                in("d19") channels[0].0.1, in("d20") channels[1].0.1, in("d21") channels[2].0.1,
                options(nostack, preserves_flags),
            );
        }
    }
    #[inline(always)]
    fn load4(src: &[u8]) -> [Self; 4] {
        assert!(src.len() >= 64);
        let (a0, a1, a2, a3, b0, b1, b2, b3): (f64, f64, f64, f64, f64, f64, f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                "vld4.8 {{d16, d17, d18, d19}}, [{p}]!",
                "vld4.8 {{d20, d21, d22, d23}}, [{p}]",
                p = inout(reg) src.as_ptr() => _,
                out("d16") a0, out("d17") a1, out("d18") a2, out("d19") a3,
                out("d20") b0, out("d21") b1, out("d22") b2, out("d23") b3,
                options(pure, readonly, nostack, preserves_flags),
            );
        }
        [
            Self(D2(a0, b0)),
            Self(D2(a1, b1)),
            Self(D2(a2, b2)),
            Self(D2(a3, b3)),
        ]
    }
    #[inline(always)]
    fn store4(channels: [Self; 4], dst: &mut [u8]) {
        assert!(dst.len() >= 64);
        unsafe {
            asm!(
                ".fpu neon",
                "vst4.8 {{d16, d17, d18, d19}}, [{p}]!",
                "vst4.8 {{d20, d21, d22, d23}}, [{p}]",
                p = inout(reg) dst.as_mut_ptr() => _,
                in("d16") channels[0].0.0, in("d17") channels[1].0.0,
                in("d18") channels[2].0.0, in("d19") channels[3].0.0,
                in("d20") channels[0].0.1, in("d21") channels[1].0.1,
                in("d22") channels[2].0.1, in("d23") channels[3].0.1,
                options(nostack, preserves_flags),
            );
        }
    }
    #[inline(always)]
    fn to_i32_bits(self) -> ArmI32 {
        ArmI32(self.0)
    }
    #[inline(always)]
    fn from_i32_bits(bits: ArmI32) -> Self {
        Self(bits.0)
    }
    #[inline(always)]
    fn load(src: &[u8]) -> Self {
        assert!(src.len() >= 16);
        Self(unsafe { load16(src.as_ptr()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [u8]) {
        assert!(dst.len() >= 16);
        unsafe { store16(dst.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    fn splat(value: u8) -> Self {
        Self(dup!("vdup.8", u32::from(value)))
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(bin!("vmin.u8", self.0, other.0))
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(bin!("vmax.u8", self.0, other.0))
    }
    #[inline(always)]
    fn saturating_add(self, other: Self) -> Self {
        Self(bin!("vqadd.u8", self.0, other.0))
    }
    #[inline(always)]
    fn saturating_sub(self, other: Self) -> Self {
        Self(bin!("vqsub.u8", self.0, other.0))
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        Self(bin!("vand", self.0, other.0))
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        Self(bin!("vorr", self.0, other.0))
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        Self(bin!("veor", self.0, other.0))
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(bin!("vceq.i8", self.0, other.0))
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(bin!("vcgt.u8", self.0, other.0))
    }
    #[inline(always)]
    fn not(self) -> Self {
        Self(un!("vmvn", self.0))
    }
    #[inline(always)]
    fn abs_diff(self, other: Self) -> Self {
        Self(bin!("vabd.u8", self.0, other.0))
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(bsl(mask.0, if_set.0, if_clear.0))
    }
}

/// `vmull` of each half into `q8`/`q9`, then `$tail` on them.
macro_rules! widening_mul {
    ($mul:literal, $a:expr, $b:expr, $tail0:literal, $tail1:literal) => {{
        let (a, b): (D2, D2) = ($a, $b);
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                concat!($mul, " q8, {a0}, {b0}"),
                concat!($mul, " q9, {a1}, {b1}"),
                $tail0,
                $tail1,
                a0 = in(dreg) a.0, a1 = in(dreg) a.1, b0 = in(dreg) b.0, b1 = in(dreg) b.1,
                o0 = out(dreg) o0, o1 = out(dreg) o1,
                out("d16") _, out("d17") _, out("d18") _, out("d19") _,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        D2(o0, o1)
    }};
}

impl ArmI16 {
    #[inline(always)]
    fn lanes(self) -> [i16; 8] {
        let mut lanes = [0i16; 8];
        I16x::store(self, &mut lanes);
        lanes
    }
}

impl I16x for ArmI16 {
    type I32 = ArmI32;
    const LANES: usize = 8;

    #[inline(always)]
    fn mul_high(self, other: Self) -> Self {
        Self(widening_mul!(
            "vmull.s16",
            self.0,
            other.0,
            "vshrn.i32 {o0}, q8, #16",
            "vshrn.i32 {o1}, q9, #16"
        ))
    }
    #[inline(always)]
    fn mul_high_unsigned(self, other: Self) -> Self {
        Self(widening_mul!(
            "vmull.u16",
            self.0,
            other.0,
            "vshrn.i32 {o0}, q8, #16",
            "vshrn.i32 {o1}, q9, #16"
        ))
    }
    #[inline(always)]
    fn mul_add_pairs(self, other: Self) -> ArmI32 {
        ArmI32(widening_mul!(
            "vmull.s16",
            self.0,
            other.0,
            "vpadd.i32 {o0}, d16, d17",
            "vpadd.i32 {o1}, d18, d19"
        ))
    }
    #[inline(always)]
    fn load(src: &[i16]) -> Self {
        assert!(src.len() >= 8);
        Self(unsafe { load16(src.as_ptr().cast()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [i16]) {
        assert!(dst.len() >= 8);
        unsafe { store16(dst.as_mut_ptr().cast(), self.0) }
    }
    #[inline(always)]
    fn splat(value: i16) -> Self {
        Self(dup!("vdup.16", u32::from(value as u16)))
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        Self(bin!("vadd.i16", self.0, other.0))
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        Self(bin!("vsub.i16", self.0, other.0))
    }
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        Self(bin!("vmul.i16", self.0, other.0))
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(bin!("vmin.s16", self.0, other.0))
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(bin!("vmax.s16", self.0, other.0))
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        if N == 0 {
            return self;
        }
        Self(shift!(
            "vshr.s16",
            self.0,
            N,
            Self::load(&self.lanes().map(|a| a >> N)).0,
            [1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16]
        ))
    }
    #[inline(always)]
    fn shr_logical<const N: i32>(self) -> Self {
        if N == 0 {
            return self;
        }
        Self(shift!(
            "vshr.u16",
            self.0,
            N,
            Self::load(&self.lanes().map(|a| ((a as u16) >> N) as i16)).0,
            [1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16]
        ))
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        Self(shift!(
            "vshl.i16",
            self.0,
            N,
            Self::load(&self.lanes().map(|a| a.wrapping_shl(N as u32))).0,
            [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15]
        ))
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(bin!("vceq.i16", self.0, other.0))
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(bin!("vcgt.s16", self.0, other.0))
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        Self(bin!("vand", self.0, other.0))
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        Self(bin!("vorr", self.0, other.0))
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        Self(bin!("veor", self.0, other.0))
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(bsl(mask.0, if_set.0, if_clear.0))
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self(D2::from_words(u64::MAX, u64::MAX))
    }
    #[inline(always)]
    fn widen(self) -> [ArmI32; 2] {
        let (w0, w1, w2, w3): (f64, f64, f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                "vmovl.s16 q8, {a0}",
                "vmovl.s16 q9, {a1}",
                a0 = in(dreg) self.0.0, a1 = in(dreg) self.0.1,
                out("d16") w0, out("d17") w1, out("d18") w2, out("d19") w3,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        [ArmI32(D2(w0, w1)), ArmI32(D2(w2, w3))]
    }
    #[inline(always)]
    fn narrow_sat(parts: [ArmI32; 2]) -> Self {
        let (o0, o1): (f64, f64);
        unsafe {
            asm!(
                ".fpu neon",
                "vqmovn.s32 {o0}, q8",
                "vqmovn.s32 {o1}, q9",
                in("d16") parts[0].0.0, in("d17") parts[0].0.1,
                in("d18") parts[1].0.0, in("d19") parts[1].0.1,
                o0 = out(dreg) o0, o1 = lateout(dreg) o1,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        Self(D2(o0, o1))
    }
}

impl ArmI32 {
    #[inline(always)]
    fn lanes(self) -> [i32; 4] {
        let (low, high) = self.0.words();
        [
            low as i32,
            (low >> 32) as i32,
            high as i32,
            (high >> 32) as i32,
        ]
    }
    #[inline(always)]
    fn from_lanes(lanes: [i32; 4]) -> Self {
        let word = |a: i32, b: i32| u64::from(a as u32) | (u64::from(b as u32) << 32);
        Self(D2::from_words(
            word(lanes[0], lanes[1]),
            word(lanes[2], lanes[3]),
        ))
    }
}

impl I32x for ArmI32 {
    type F32 = ArmF32;
    const LANES: usize = 4;

    #[inline(always)]
    fn load(src: &[i32]) -> Self {
        assert!(src.len() >= 4);
        Self(unsafe { load16(src.as_ptr().cast()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [i32]) {
        assert!(dst.len() >= 4);
        unsafe { store16(dst.as_mut_ptr().cast(), self.0) }
    }
    #[inline(always)]
    fn load_bytes(src: &[u8]) -> Self {
        assert!(src.len() >= 16);
        Self(unsafe { load16(src.as_ptr()) })
    }
    #[inline(always)]
    fn store_bytes(self, dst: &mut [u8]) {
        assert!(dst.len() >= 16);
        unsafe { store16(dst.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    fn to_f32(self) -> ArmF32 {
        ArmF32(self.lanes().map(|value| value as f32))
    }
    #[inline(always)]
    fn splat(value: i32) -> Self {
        Self(dup!("vdup.32", value as u32))
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        Self(bin!("vadd.i32", self.0, other.0))
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        Self(bin!("vsub.i32", self.0, other.0))
    }
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        Self(bin!("vmul.i32", self.0, other.0))
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(bin!("vmin.s32", self.0, other.0))
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(bin!("vmax.s32", self.0, other.0))
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(bin!("vceq.i32", self.0, other.0))
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(bin!("vcgt.s32", self.0, other.0))
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        Self(bin!("vand", self.0, other.0))
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        Self(bin!("vorr", self.0, other.0))
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        Self(bin!("veor", self.0, other.0))
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(bsl(mask.0, if_set.0, if_clear.0))
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self(D2::from_words(u64::MAX, u64::MAX))
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        if N == 0 {
            return self;
        }
        Self(shift!(
            "vshr.s32",
            self.0,
            N,
            Self::from_lanes(self.lanes().map(|a| a >> N)).0,
            [1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32]
        ))
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        Self(shift!(
            "vshl.i32",
            self.0,
            N,
            Self::from_lanes(self.lanes().map(|a| a.wrapping_shl(N as u32))).0,
            [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31]
        ))
    }
}

/// Lane-wise `op` over two `[f32; 4]`.
#[inline(always)]
fn f32_lanes(a: [f32; 4], b: [f32; 4], op: impl Fn(f32, f32) -> f32) -> [f32; 4] {
    core::array::from_fn(|i| op(a[i], b[i]))
}

/// A mask register from a lane-wise predicate: -1 where it holds.
#[inline(always)]
fn f32_mask(a: [f32; 4], b: [f32; 4], op: impl Fn(f32, f32) -> bool) -> ArmI32 {
    ArmI32::from_lanes(core::array::from_fn(
        |i| if op(a[i], b[i]) { -1 } else { 0 },
    ))
}

impl F32x for ArmF32 {
    type I32 = ArmI32;
    const LANES: usize = 4;

    #[inline(always)]
    fn splat(value: f32) -> Self {
        Self([value; 4])
    }
    #[inline(always)]
    fn load(src: &[f32]) -> Self {
        Self(src[..4].try_into().expect("4 values"))
    }
    #[inline(always)]
    fn store(self, dst: &mut [f32]) {
        dst[..4].copy_from_slice(&self.0);
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self(f32_lanes(self.0, other.0, |a, b| a + b))
    }
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self(f32_lanes(self.0, other.0, |a, b| a - b))
    }
    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        Self(f32_lanes(self.0, other.0, |a, b| a * b))
    }
    #[inline(always)]
    fn div(self, other: Self) -> Self {
        Self(f32_lanes(self.0, other.0, |a, b| a / b))
    }
    #[inline(always)]
    fn sqrt(self) -> Self {
        Self(self.0.map(f32::sqrt))
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(f32_lanes(self.0, other.0, f32::min))
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(f32_lanes(self.0, other.0, f32::max))
    }
    #[inline(always)]
    fn abs(self) -> Self {
        Self(self.0.map(f32::abs))
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> ArmI32 {
        f32_mask(self.0, other.0, |a, b| a == b)
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> ArmI32 {
        f32_mask(self.0, other.0, |a, b| a > b)
    }
    #[inline(always)]
    fn ge_mask(self, other: Self) -> ArmI32 {
        f32_mask(self.0, other.0, |a, b| a >= b)
    }
    #[inline(always)]
    fn select(mask: ArmI32, if_set: Self, if_clear: Self) -> Self {
        let mask = mask.lanes();
        Self(core::array::from_fn(|i| {
            if mask[i] != 0 {
                if_set.0[i]
            } else {
                if_clear.0[i]
            }
        }))
    }
    #[inline(always)]
    fn to_i32_trunc(self) -> ArmI32 {
        ArmI32::from_lanes(self.0.map(|value| value as i32))
    }
    #[inline(always)]
    fn mul_add(self, mul: Self, add: Self) -> Self {
        Self(core::array::from_fn(|i| {
            self.0[i].mul_add(mul.0[i], add.0[i])
        }))
    }
    #[inline(always)]
    fn to_bits(self) -> ArmI32 {
        ArmI32::from_lanes(self.0.map(|value| value.to_bits() as i32))
    }
    #[inline(always)]
    fn from_bits(bits: ArmI32) -> Self {
        Self(bits.lanes().map(|bits| f32::from_bits(bits as u32)))
    }
}
