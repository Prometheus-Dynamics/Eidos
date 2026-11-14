//! RISC-V Vector (RVV 1.0) lane types, chosen at runtime when
//! [`crate::rvv::available`] finds the V extension.
//!
//! The pinned toolchain has no RVV intrinsics, no `v` target feature and no
//! vector register operands for inline asm, so a vector register cannot live
//! across asm blocks. A register value is therefore 32 bytes in memory (the
//! AVX2 width), and every primitive is one `.option arch, +v` block that sets
//! its own `vsetvli`, loads its operands, operates and stores the result.
//! Every block works at LMUL 2 or wider with an explicit `vl`, which holds 32
//! bytes at the minimum VLEN of the V extension (128) and the same 32 bytes at
//! any wider VLEN, so nothing depends on VLEN. Operands that must sit in one
//! register group are joined with `vslideup`, never by naming adjacent
//! registers, whose split moves with VLEN.
//!
//! Head-to-head under qemu (retired instructions per 64 KiB of a saturating
//! add and of a widened multiply-add, VLEN 128): the portable arrays
//! 383k / 606k; 16-byte registers in two general registers each, moved in and
//! out with `vmv` and slides, 135k / 594k; 16-byte registers in memory 127k /
//! 549k; 32-byte registers in memory 88k / 414k. The per-primitive copies
//! of the by-value operands, not the vector work, dominate the narrower forms.
//! A strip-mined loop per row (one asm block per operation, as the hot rows
//! of eidos-mask and eidos-contour do) retires 5k / 19k, but cannot express
//! a kernel written once over [`U8x`], so the lane types serve those and the
//! row loops stay where a row is hot.
//!
//! The asm blocks never claim `preserves_flags`: they change `vl` and
//! `vtype`, and the float forms `fflags`. [`F32x::round_half_away`] sets the
//! rounding mode to round-to-nearest-max-magnitude around its conversion and
//! restores it.
#![allow(unsafe_code)]

use core::arch::asm;
use core::mem::MaybeUninit;

use super::{
    F32x, F64x, I16x, I32x, MAX_LANES, TileRows, U8Kernel, U8x, sealed::Sealed, window_last,
};

/// `asm!` that declares every vector register clobbered. A compiler that
/// may use them itself (`-C target-feature=+v`, as the acceleration lanes
/// build, which stable `cfg` cannot see) keeps auto-vectorized values there,
/// and a block inlined between their uses would overwrite them. Without V
/// the compiler never allocates them, and the clobbers cost nothing.
macro_rules! vasm {
    ($($args:tt)*) => {
        asm!($($args)* out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _, out("v14") _, out("v15") _, out("v16") _, out("v17") _, out("v18") _, out("v19") _, out("v20") _, out("v21") _, out("v22") _, out("v23") _, out("v24") _, out("v25") _, out("v26") _, out("v27") _, out("v28") _, out("v29") _, out("v30") _, out("v31") _,)
    };
}

pub(super) fn run<K: U8Kernel>(kernel: K) -> K::Output {
    kernel.run::<RvvU8>()
}

/// Thirty-two bytes.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub(super) struct RvvU8([u8; 32]);

/// Sixteen signed 16-bit lanes.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub(super) struct RvvI16([i16; 16]);

/// Eight signed 32-bit lanes.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub(super) struct RvvI32([i32; 8]);

/// Eight single-precision lanes.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub(super) struct RvvF32([f32; 8]);

/// Four double-precision lanes.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub(super) struct RvvF64([f64; 4]);

impl Sealed for RvvU8 {}
impl Sealed for RvvI16 {}
impl Sealed for RvvI32 {}
impl Sealed for RvvF32 {}
impl Sealed for RvvF64 {}

// SAFETY (every asm block below): `dispatch` selects these lane types only
// when `crate::rvv::available()` found V. A block reads its operands through
// pointers to whole lane values (or to slices whose length was checked
// first), writes only its `MaybeUninit` output or a checked destination, and
// initialises every byte of that output.

/// Writes a fresh value of `$ty` through the asm block `$body`, which gets
/// the output pointer as `{o}`.
macro_rules! produce {
    ($ty:ty, |$o:ident| $body:expr) => {{
        let mut out = MaybeUninit::<$ty>::uninit();
        let $o = out.as_mut_ptr();
        unsafe {
            $body;
            out.assume_init()
        }
    }};
}

/// One lane-wise operation of `vtype` `e$sew, m2` with `vl = $ty::N`: the
/// inputs load into `v8`, `v16` and `v24`, the body leaves the result in
/// `$res`, which is stored. Extra scalar operands follow the instructions.
macro_rules! lanewise {
    ($ty:ident, $sew:literal, [$($input:expr),+], $res:literal, [$($ins:literal),* $(,)?] $(, $name:ident = $value:expr)*) => {
        lanewise!(@inputs $ty, $sew, [$($input),+], $res, [$($ins),*] $(, $name = $value)*)
    };
    (@inputs $ty:ident, $sew:literal, [$a:expr], $res:literal, [$($ins:literal),*] $(, $name:ident = $value:expr)*) => {{
        let a: $ty = $a;
        produce!($ty, |o| vasm!(
            ".option push",
            ".option arch, +v",
            concat!("vsetvli zero, {n}, e", $sew, ", m2, ta, ma"),
            concat!("vle", $sew, ".v v8, ({a})"),
            $($ins,)*
            concat!("vse", $sew, ".v ", $res, ", ({o})"),
            ".option pop",
            n = in(reg) $ty::N,
            a = in(reg) &a as *const $ty,
            o = in(reg) o,
            $($name = in(reg) $value,)*
            options(nostack),
        ))
    }};
    (@inputs $ty:ident, $sew:literal, [$a:expr, $b:expr], $res:literal, [$($ins:literal),*] $(, $name:ident = $value:expr)*) => {{
        let (a, b): ($ty, $ty) = ($a, $b);
        produce!($ty, |o| vasm!(
            ".option push",
            ".option arch, +v",
            concat!("vsetvli zero, {n}, e", $sew, ", m2, ta, ma"),
            concat!("vle", $sew, ".v v8, ({a})"),
            concat!("vle", $sew, ".v v16, ({b})"),
            $($ins,)*
            concat!("vse", $sew, ".v ", $res, ", ({o})"),
            ".option pop",
            n = in(reg) $ty::N,
            a = in(reg) &a as *const $ty,
            b = in(reg) &b as *const $ty,
            o = in(reg) o,
            $($name = in(reg) $value,)*
            options(nostack),
        ))
    }};
    (@inputs $ty:ident, $sew:literal, [$a:expr, $b:expr, $c:expr], $res:literal, [$($ins:literal),*] $(, $name:ident = $value:expr)*) => {{
        let (a, b, c): ($ty, $ty, $ty) = ($a, $b, $c);
        produce!($ty, |o| vasm!(
            ".option push",
            ".option arch, +v",
            concat!("vsetvli zero, {n}, e", $sew, ", m2, ta, ma"),
            concat!("vle", $sew, ".v v8, ({a})"),
            concat!("vle", $sew, ".v v16, ({b})"),
            concat!("vle", $sew, ".v v24, ({c})"),
            $($ins,)*
            concat!("vse", $sew, ".v ", $res, ", ({o})"),
            ".option pop",
            n = in(reg) $ty::N,
            a = in(reg) &a as *const $ty,
            b = in(reg) &b as *const $ty,
            c = in(reg) &c as *const $ty,
            o = in(reg) o,
            $($name = in(reg) $value,)*
            options(nostack),
        ))
    }};
}

/// `vmv.v.x` of a scalar into every lane.
macro_rules! splat {
    ($ty:ident, $sew:literal, $value:expr) => {
        produce!($ty, |o| vasm!(
            ".option push",
            ".option arch, +v",
            concat!("vsetvli zero, {n}, e", $sew, ", m2, ta, ma"),
            "vmv.v.x v8, {x}",
            concat!("vse", $sew, ".v v8, ({o})"),
            ".option pop",
            n = in(reg) $ty::N,
            x = in(reg) $value,
            o = in(reg) o,
            options(nostack),
        ))
    };
}

/// Loads `$ty::N` elements of `e$sew` from a pointer the caller checked.
macro_rules! load {
    ($ty:ident, $sew:literal, $src:expr) => {
        produce!($ty, |o| vasm!(
            ".option push",
            ".option arch, +v",
            concat!("vsetvli zero, {n}, e", $sew, ", m2, ta, ma"),
            concat!("vle", $sew, ".v v8, ({p})"),
            concat!("vse", $sew, ".v v8, ({o})"),
            ".option pop",
            n = in(reg) $ty::N,
            p = in(reg) $src,
            o = in(reg) o,
            options(nostack),
        ))
    };
}

/// Stores the `$ty::N` elements of `$value` through a pointer the caller
/// checked.
macro_rules! store {
    ($ty:ident, $sew:literal, $value:expr, $dst:expr) => {{
        let value: $ty = $value;
        unsafe {
            vasm!(
                ".option push",
                ".option arch, +v",
                concat!("vsetvli zero, {n}, e", $sew, ", m2, ta, ma"),
                concat!("vle", $sew, ".v v8, ({s})"),
                concat!("vse", $sew, ".v v8, ({p})"),
                ".option pop",
                n = in(reg) $ty::N,
                s = in(reg) &value as *const $ty,
                p = in(reg) $dst,
                options(nostack),
            );
        }
    }};
}

/// Loads `count` elements of `e$sew` at LMUL `$lmul` from `src` into
/// `count * SEW / 8` bytes of `$ty` (a run of registers).
macro_rules! load_run {
    ($ty:ty, $sew:literal, $lmul:literal, $count:expr, $src:expr) => {
        produce!($ty, |o| vasm!(
            ".option push",
            ".option arch, +v",
            concat!("vsetvli zero, {n}, e", $sew, ", ", $lmul, ", ta, ma"),
            concat!("vle", $sew, ".v v8, ({p})"),
            concat!("vse", $sew, ".v v8, ({o})"),
            ".option pop",
            n = in(reg) $count,
            p = in(reg) $src,
            o = in(reg) o,
            options(nostack),
        ))
    };
}

/// The inverse of [`load_run`].
macro_rules! store_run {
    ($ty:ty, $sew:literal, $lmul:literal, $count:expr, $value:expr, $dst:expr) => {{
        let value: $ty = $value;
        unsafe {
            vasm!(
                ".option push",
                ".option arch, +v",
                concat!("vsetvli zero, {n}, e", $sew, ", ", $lmul, ", ta, ma"),
                concat!("vle", $sew, ".v v8, ({s})"),
                concat!("vse", $sew, ".v v8, ({p})"),
                ".option pop",
                n = in(reg) $count,
                s = in(reg) &value as *const $ty,
                p = in(reg) $dst,
                options(nostack),
            );
        }
    }};
}

/// Copies `len` bytes from `src` to `dst` in strips.
///
/// # Safety
/// Both ranges are valid and do not overlap.
#[inline(always)]
unsafe fn copy_bytes(src: *const u8, dst: *mut u8, len: usize) {
    unsafe {
        vasm!(
            ".option push",
            ".option arch, +v",
            "2:",
            "vsetvli {vl}, {left}, e8, m8, ta, ma",
            "vle8.v v8, ({s})",
            "vse8.v v8, ({d})",
            "add {s}, {s}, {vl}",
            "add {d}, {d}, {vl}",
            "sub {left}, {left}, {vl}",
            "bnez {left}, 2b",
            ".option pop",
            vl = out(reg) _,
            left = inout(reg) len => _,
            s = inout(reg) src => _,
            d = inout(reg) dst => _,
            options(nostack),
        );
    }
}

impl RvvU8 {
    const N: usize = 32;
}
impl RvvI16 {
    const N: usize = 16;
}
impl RvvI32 {
    const N: usize = 8;
}
impl RvvF32 {
    const N: usize = 8;
}
impl RvvF64 {
    const N: usize = 4;
}

/// [`U8x::concat_shift`] by `k` lanes: `a` slid down by `k`, `b` slid up
/// into the top `k` lanes.
#[inline(always)]
fn rvv_concat_shift(a: RvvU8, b: RvvU8, k: usize) -> RvvU8 {
    assert!(k <= RvvU8::N, "concat shift past the register");
    lanewise!(
        RvvU8,
        "8",
        [a, b],
        "v24",
        ["vslidedown.vx v24, v8, {k}", "vslideup.vx v24, v16, {up}"],
        k = k,
        up = RvvU8::N - k
    )
}

impl U8x for RvvU8 {
    const LANES: usize = 32;
    const FAST_CHANNEL_SPLIT: bool = true;
    type I16 = RvvI16;

    #[inline(always)]
    fn widen(self) -> [RvvI16; 2] {
        produce!([RvvI16; 2], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetvli zero, {n}, e8, m2, ta, ma",
            "vle8.v v8, ({a})",
            "vsetvli zero, {n}, e16, m4, ta, ma",
            "vzext.vf2 v16, v8",
            "vse16.v v16, ({o})",
            ".option pop",
            n = in(reg) Self::N,
            a = in(reg) &self as *const Self,
            o = in(reg) o,
            options(nostack),
        ))
    }
    #[inline(always)]
    fn narrow_sat(parts: [RvvI16; 2]) -> Self {
        produce!(Self, |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetvli zero, {n}, e16, m4, ta, ma",
            "vle16.v v16, ({a})",
            "vmax.vx v16, v16, zero",
            "vsetvli zero, {n}, e8, m2, ta, ma",
            "vnclipu.wi v8, v16, 0",
            "vse8.v v8, ({o})",
            ".option pop",
            n = in(reg) Self::N,
            a = in(reg) &parts as *const [RvvI16; 2],
            o = in(reg) o,
            options(nostack),
        ))
    }
    #[inline(always)]
    fn narrow_mask(parts: [RvvI16; 2]) -> Self {
        // Signed saturation keeps -1 as 0xFF and 0 as 0, like `sqxtn`.
        produce!(Self, |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetvli zero, {n}, e16, m4, ta, ma",
            "vle16.v v16, ({a})",
            "vsetvli zero, {n}, e8, m2, ta, ma",
            "vnclip.wi v8, v16, 0",
            "vse8.v v8, ({o})",
            ".option pop",
            n = in(reg) Self::N,
            a = in(reg) &parts as *const [RvvI16; 2],
            o = in(reg) o,
            options(nostack),
        ))
    }
    #[inline(always)]
    fn reverse(self) -> Self {
        lanewise!(
            RvvU8,
            "8",
            [self],
            "v24",
            [
                "vid.v v16",
                "vrsub.vx v16, v16, {last}",
                "vrgather.vv v24, v8, v16"
            ],
            last = Self::N - 1
        )
    }
    #[inline(always)]
    fn reverse_quads(self) -> Self {
        let words = RvvI32(self.to_i32_bits().0);
        let reversed = lanewise!(
            RvvI32,
            "32",
            [words],
            "v24",
            [
                "vid.v v16",
                "vrsub.vx v16, v16, {last}",
                "vrgather.vv v24, v8, v16"
            ],
            last = RvvI32::N - 1
        );
        Self::from_i32_bits(reversed)
    }
    #[inline(always)]
    fn reverse_triples(block: [Self; 3]) -> [Self; 3] {
        produce!([Self; 3], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetvli zero, {n}, e8, m2, ta, ma",
            "vlseg3e8.v v8, ({a})",
            "vid.v v24",
            "vrsub.vx v24, v24, {last}",
            "vrgather.vv v16, v8, v24",
            "vrgather.vv v18, v10, v24",
            "vrgather.vv v20, v12, v24",
            "vsseg3e8.v v16, ({o})",
            ".option pop",
            n = in(reg) Self::N,
            last = in(reg) Self::N - 1,
            a = in(reg) &block as *const [Self; 3],
            o = in(reg) o,
            options(nostack),
        ))
    }
    #[inline(always)]
    fn zip_quads(a: Self, b: Self) -> [Self; 2] {
        // `a + b * (2^32 - 1) + b` per 32-bit pair: `b` lands in the high word.
        produce!([Self; 2], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 8, e32, m2, ta, ma",
            "vle32.v v8, ({a})",
            "vle32.v v12, ({b})",
            "vwaddu.vv v16, v8, v12",
            "vwmaccu.vx v16, {ones}, v12",
            "vsetivli zero, 16, e32, m4, ta, ma",
            "vse32.v v16, ({o})",
            ".option pop",
            ones = in(reg) u32::MAX as usize,
            a = in(reg) &a as *const Self,
            b = in(reg) &b as *const Self,
            o = in(reg) o,
            options(nostack),
        ))
    }
    #[inline(always)]
    fn unzip_quads(a: Self, b: Self) -> [Self; 2] {
        produce!([Self; 2], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 4, e32, m2, ta, ma",
            "vlseg2e32.v v8, ({a})",
            "vlseg2e32.v v16, ({b})",
            "vsetivli zero, 8, e32, m2, ta, ma",
            "vslideup.vi v8, v16, 4",
            "vslideup.vi v10, v18, 4",
            "vse32.v v8, ({o})",
            "vse32.v v10, ({o1})",
            ".option pop",
            a = in(reg) &a as *const Self,
            b = in(reg) &b as *const Self,
            o = in(reg) o,
            o1 = in(reg) o.cast::<Self>().wrapping_add(1),
            options(nostack),
        ))
    }
    #[inline(always)]
    fn transpose(rows: &mut [Self; MAX_LANES]) {
        // Row `j` of the transpose is column `j`: a strided load from a copy.
        let mut copy = MaybeUninit::<[Self; MAX_LANES]>::uninit();
        let base = rows.as_mut_ptr().cast::<u8>();
        let tile = copy.as_mut_ptr().cast::<u8>();
        unsafe {
            copy_bytes(base, tile, Self::N * Self::N);
            vasm!(
                ".option push",
                ".option arch, +v",
                "vsetvli zero, {n}, e8, m2, ta, ma",
                "2:",
                "vlse8.v v8, ({s}), {n}",
                "vse8.v v8, ({d})",
                "addi {s}, {s}, 1",
                "add {d}, {d}, {n}",
                "addi {left}, {left}, -1",
                "bnez {left}, 2b",
                ".option pop",
                n = in(reg) Self::N,
                left = inout(reg) Self::N => _,
                s = inout(reg) tile => _,
                d = inout(reg) base => _,
                options(nostack),
            );
        }
    }
    #[inline(always)]
    fn transpose_quads(rows: &mut [Self; MAX_LANES / 4]) {
        let mut copy = MaybeUninit::<[Self; MAX_LANES / 4]>::uninit();
        let base = rows.as_mut_ptr().cast::<u8>();
        let tile = copy.as_mut_ptr().cast::<u8>();
        unsafe {
            copy_bytes(base, tile, Self::N * Self::N / 4);
            vasm!(
                ".option push",
                ".option arch, +v",
                "vsetivli zero, 8, e32, m2, ta, ma",
                "2:",
                "vlse32.v v8, ({s}), {n}",
                "vse32.v v8, ({d})",
                "addi {s}, {s}, 4",
                "add {d}, {d}, {n}",
                "addi {left}, {left}, -1",
                "bnez {left}, 2b",
                ".option pop",
                n = in(reg) Self::N,
                left = inout(reg) Self::N / 4 => _,
                s = inout(reg) tile => _,
                d = inout(reg) base => _,
                options(nostack),
            );
        }
    }
    #[inline(always)]
    fn transpose_tile(src: &[u8], src_rows: TileRows, dst: &mut [u8], dst_rows: TileRows) {
        let lanes = Self::N;
        src_rows.check(lanes, lanes, src.len());
        dst_rows.check(lanes, lanes, dst.len());
        // Column `j` of the source rows is one strided load; `check` bounded
        // every row, so every byte it reads lies in `src`.
        unsafe {
            vasm!(
                ".option push",
                ".option arch, +v",
                "vsetvli zero, {n}, e8, m2, ta, ma",
                "2:",
                "vlse8.v v8, ({s}), {sstep}",
                "vse8.v v8, ({d})",
                "addi {s}, {s}, 1",
                "add {d}, {d}, {dstep}",
                "addi {left}, {left}, -1",
                "bnez {left}, 2b",
                ".option pop",
                n = in(reg) lanes,
                sstep = in(reg) src_rows.step,
                dstep = in(reg) dst_rows.step,
                left = inout(reg) lanes => _,
                s = inout(reg) src.as_ptr().wrapping_add(src_rows.first) => _,
                d = inout(reg) dst.as_mut_ptr().wrapping_add(dst_rows.first) => _,
                options(nostack),
            );
        }
    }
    #[inline(always)]
    fn concat_shift<const K: usize>(a: Self, b: Self) -> Self {
        rvv_concat_shift(a, b, K)
    }
    #[inline(always)]
    fn concat_shift_back<const K: usize>(a: Self, b: Self) -> Self {
        assert!(K <= Self::N, "concat shift past the register");
        rvv_concat_shift(a, b, Self::N - K)
    }
    #[inline(always)]
    fn load_i16_wide(src: &[i16]) -> [RvvI16; 2] {
        let src = &src[..Self::N];
        load_run!([RvvI16; 2], "16", "m4", Self::N, src.as_ptr())
    }
    #[inline(always)]
    fn store_i16_wide(parts: [RvvI16; 2], dst: &mut [i16]) {
        let dst = &mut dst[..Self::N];
        store_run!([RvvI16; 2], "16", "m4", Self::N, parts, dst.as_mut_ptr());
    }
    #[inline(always)]
    fn load_i32_wide(src: &[i32]) -> [[RvvI32; 2]; 2] {
        let src = &src[..Self::N];
        load_run!([[RvvI32; 2]; 2], "32", "m8", Self::N, src.as_ptr())
    }
    #[inline(always)]
    fn store_i32_wide(quarters: [[RvvI32; 2]; 2], dst: &mut [i32]) {
        let dst = &mut dst[..Self::N];
        store_run!(
            [[RvvI32; 2]; 2],
            "32",
            "m8",
            Self::N,
            quarters,
            dst.as_mut_ptr()
        );
    }
    #[inline(always)]
    fn load_f32_wide(src: &[f32]) -> [[RvvF32; 2]; 2] {
        let src = &src[..Self::N];
        load_run!([[RvvF32; 2]; 2], "32", "m8", Self::N, src.as_ptr())
    }
    #[inline(always)]
    fn store_f32_wide(quarters: [[RvvF32; 2]; 2], dst: &mut [f32]) {
        let dst = &mut dst[..Self::N];
        store_run!(
            [[RvvF32; 2]; 2],
            "32",
            "m8",
            Self::N,
            quarters,
            dst.as_mut_ptr()
        );
    }
    #[inline(always)]
    fn unzip(a: Self, b: Self) -> [Self; 2] {
        // Even and odd bytes of each half, then the halves joined.
        produce!([Self; 2], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 16, e8, m2, ta, ma",
            "vlseg2e8.v v8, ({a})",
            "vlseg2e8.v v16, ({b})",
            "vsetvli zero, {n}, e8, m2, ta, ma",
            "vslideup.vi v8, v16, 16",
            "vslideup.vi v10, v18, 16",
            "vse8.v v8, ({o})",
            "vse8.v v10, ({o1})",
            ".option pop",
            n = in(reg) Self::N,
            a = in(reg) &a as *const Self,
            b = in(reg) &b as *const Self,
            o = in(reg) o,
            o1 = in(reg) o.cast::<Self>().wrapping_add(1),
            options(nostack),
        ))
    }
    #[inline(always)]
    fn zip(a: Self, b: Self) -> [Self; 2] {
        // `a + b * 255 + b` per byte pair: `b` lands in the high byte.
        produce!([Self; 2], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetvli zero, {n}, e8, m2, ta, ma",
            "vle8.v v8, ({a})",
            "vle8.v v12, ({b})",
            "vwaddu.vv v16, v8, v12",
            "vwmaccu.vx v16, {ones}, v12",
            "vsetvli zero, {n}, e16, m4, ta, ma",
            "vse16.v v16, ({o})",
            ".option pop",
            n = in(reg) Self::N,
            ones = in(reg) 255usize,
            a = in(reg) &a as *const Self,
            b = in(reg) &b as *const Self,
            o = in(reg) o,
            options(nostack),
        ))
    }
    #[inline(always)]
    fn pair_sums(self, next: Self) -> [RvvI16; 2] {
        produce!([RvvI16; 2], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 16, e8, m1, ta, ma",
            "vlseg2e8.v v8, ({a})",
            "vlseg2e8.v v10, ({b})",
            "vwaddu.vv v16, v8, v9",
            "vwaddu.vv v18, v10, v11",
            "vsetivli zero, 16, e16, m2, ta, ma",
            "vse16.v v16, ({o})",
            "vse16.v v18, ({o1})",
            ".option pop",
            a = in(reg) &self as *const Self,
            b = in(reg) &next as *const Self,
            o = in(reg) o,
            o1 = in(reg) o.cast::<RvvI16>().wrapping_add(1),
            options(nostack),
        ))
    }
    #[inline(always)]
    fn load2(src: &[u8]) -> [Self; 2] {
        let src = &src[..2 * Self::N];
        produce!([Self; 2], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetvli zero, {n}, e8, m2, ta, ma",
            "vlseg2e8.v v8, ({p})",
            "vse8.v v8, ({o})",
            "vse8.v v10, ({o1})",
            ".option pop",
            n = in(reg) Self::N,
            p = in(reg) src.as_ptr(),
            o = in(reg) o,
            o1 = in(reg) o.cast::<Self>().wrapping_add(1),
            options(nostack),
        ))
    }
    #[inline(always)]
    fn store2(channels: [Self; 2], dst: &mut [u8]) {
        let dst = &mut dst[..2 * Self::N];
        unsafe {
            vasm!(
                ".option push",
                ".option arch, +v",
                "vsetvli zero, {n}, e8, m2, ta, ma",
                "vle8.v v8, ({c0})",
                "vle8.v v10, ({c1})",
                "vsseg2e8.v v8, ({p})",
                ".option pop",
                n = in(reg) Self::N,
                c0 = in(reg) &channels[0] as *const Self,
                c1 = in(reg) &channels[1] as *const Self,
                p = in(reg) dst.as_mut_ptr(),
                options(nostack),
            );
        }
    }
    #[inline(always)]
    fn load3(src: &[u8]) -> [Self; 3] {
        let src = &src[..3 * Self::N];
        produce!([Self; 3], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetvli zero, {n}, e8, m2, ta, ma",
            "vlseg3e8.v v8, ({p})",
            "vse8.v v8, ({o})",
            "vse8.v v10, ({o1})",
            "vse8.v v12, ({o2})",
            ".option pop",
            n = in(reg) Self::N,
            p = in(reg) src.as_ptr(),
            o = in(reg) o,
            o1 = in(reg) o.cast::<Self>().wrapping_add(1),
            o2 = in(reg) o.cast::<Self>().wrapping_add(2),
            options(nostack),
        ))
    }
    #[inline(always)]
    fn store3(channels: [Self; 3], dst: &mut [u8]) {
        let dst = &mut dst[..3 * Self::N];
        unsafe {
            vasm!(
                ".option push",
                ".option arch, +v",
                "vsetvli zero, {n}, e8, m2, ta, ma",
                "vle8.v v8, ({c0})",
                "vle8.v v10, ({c1})",
                "vle8.v v12, ({c2})",
                "vsseg3e8.v v8, ({p})",
                ".option pop",
                n = in(reg) Self::N,
                c0 = in(reg) &channels[0] as *const Self,
                c1 = in(reg) &channels[1] as *const Self,
                c2 = in(reg) &channels[2] as *const Self,
                p = in(reg) dst.as_mut_ptr(),
                options(nostack),
            );
        }
    }
    #[inline(always)]
    fn load4(src: &[u8]) -> [Self; 4] {
        let src = &src[..4 * Self::N];
        produce!([Self; 4], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetvli zero, {n}, e8, m2, ta, ma",
            "vlseg4e8.v v8, ({p})",
            "vse8.v v8, ({o})",
            "vse8.v v10, ({o1})",
            "vse8.v v12, ({o2})",
            "vse8.v v14, ({o3})",
            ".option pop",
            n = in(reg) Self::N,
            p = in(reg) src.as_ptr(),
            o = in(reg) o,
            o1 = in(reg) o.cast::<Self>().wrapping_add(1),
            o2 = in(reg) o.cast::<Self>().wrapping_add(2),
            o3 = in(reg) o.cast::<Self>().wrapping_add(3),
            options(nostack),
        ))
    }
    #[inline(always)]
    fn store4(channels: [Self; 4], dst: &mut [u8]) {
        let dst = &mut dst[..4 * Self::N];
        unsafe {
            vasm!(
                ".option push",
                ".option arch, +v",
                "vsetvli zero, {n}, e8, m2, ta, ma",
                "vle8.v v8, ({c0})",
                "vle8.v v10, ({c1})",
                "vle8.v v12, ({c2})",
                "vle8.v v14, ({c3})",
                "vsseg4e8.v v8, ({p})",
                ".option pop",
                n = in(reg) Self::N,
                c0 = in(reg) &channels[0] as *const Self,
                c1 = in(reg) &channels[1] as *const Self,
                c2 = in(reg) &channels[2] as *const Self,
                c3 = in(reg) &channels[3] as *const Self,
                p = in(reg) dst.as_mut_ptr(),
                options(nostack),
            );
        }
    }
    #[inline(always)]
    fn to_i32_bits(self) -> RvvI32 {
        // Little-endian: lane `k` is bytes `4k..4k + 4`, as `load_bytes` reads.
        RvvI32(unsafe { core::mem::transmute::<[u8; 32], [i32; 8]>(self.0) })
    }
    #[inline(always)]
    fn from_i32_bits(bits: RvvI32) -> Self {
        Self(unsafe { core::mem::transmute::<[i32; 8], [u8; 32]>(bits.0) })
    }
    #[inline(always)]
    fn any(self) -> bool {
        self.first_set_lane().is_some()
    }
    #[inline(always)]
    fn first_set_lane(self) -> Option<usize> {
        let first: isize;
        unsafe {
            vasm!(
                ".option push",
                ".option arch, +v",
                "vsetvli zero, {n}, e8, m2, ta, ma",
                "vle8.v v8, ({a})",
                "vmsne.vi v0, v8, 0",
                "vfirst.m {first}, v0",
                ".option pop",
                n = in(reg) Self::N,
                a = in(reg) &self as *const Self,
                first = lateout(reg) first,
                options(pure, readonly, nostack),
            );
        }
        usize::try_from(first).ok()
    }
    #[inline(always)]
    fn load(src: &[u8]) -> Self {
        let src = &src[..Self::N];
        load!(RvvU8, "8", src.as_ptr())
    }
    #[inline(always)]
    fn store(self, dst: &mut [u8]) {
        let dst = &mut dst[..Self::N];
        store!(RvvU8, "8", self, dst.as_mut_ptr());
    }
    #[inline(always)]
    fn splat(value: u8) -> Self {
        splat!(RvvU8, "8", usize::from(value))
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        lanewise!(RvvU8, "8", [self, other], "v24", ["vminu.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        lanewise!(RvvU8, "8", [self, other], "v24", ["vmaxu.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn saturating_add(self, other: Self) -> Self {
        lanewise!(RvvU8, "8", [self, other], "v24", ["vsaddu.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn saturating_sub(self, other: Self) -> Self {
        lanewise!(RvvU8, "8", [self, other], "v24", ["vssubu.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        lanewise!(RvvU8, "8", [self, other], "v24", ["vand.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        lanewise!(RvvU8, "8", [self, other], "v24", ["vor.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        lanewise!(RvvU8, "8", [self, other], "v24", ["vxor.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        lanewise!(
            RvvU8,
            "8",
            [self, other],
            "v24",
            [
                "vmseq.vv v0, v8, v16",
                "vmv.v.i v24, 0",
                "vmerge.vim v24, v24, -1, v0"
            ]
        )
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        lanewise!(
            RvvU8,
            "8",
            [self, other],
            "v24",
            [
                "vmsltu.vv v0, v16, v8",
                "vmv.v.i v24, 0",
                "vmerge.vim v24, v24, -1, v0"
            ]
        )
    }
    #[inline(always)]
    fn not(self) -> Self {
        lanewise!(RvvU8, "8", [self], "v24", ["vnot.v v24, v8"])
    }
    #[inline(always)]
    fn abs_diff(self, other: Self) -> Self {
        lanewise!(
            RvvU8,
            "8",
            [self, other],
            "v24",
            [
                "vmaxu.vv v24, v8, v16",
                "vminu.vv v8, v8, v16",
                "vsub.vv v24, v24, v8"
            ]
        )
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        // Bitwise: `clear ^ (mask & (set ^ clear))`.
        lanewise!(
            RvvU8,
            "8",
            [mask, if_set, if_clear],
            "v16",
            [
                "vxor.vv v16, v16, v24",
                "vand.vv v16, v16, v8",
                "vxor.vv v16, v16, v24"
            ]
        )
    }
    #[inline(always)]
    fn lookup16(self, table: &[u8; 16]) -> Self {
        // Indices from 16 on read past the table's 16 lanes; they are zeroed.
        produce!(Self, |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 16, e8, m2, ta, ma",
            "vle8.v v16, ({t})",
            "vsetvli zero, {n}, e8, m2, ta, ma",
            "vle8.v v8, ({a})",
            "vrgather.vv v24, v16, v8",
            "vmsgtu.vi v0, v8, 15",
            "vmerge.vim v24, v24, 0, v0",
            "vse8.v v24, ({o})",
            ".option pop",
            n = in(reg) Self::N,
            t = in(reg) table.as_ptr(),
            a = in(reg) &self as *const Self,
            o = in(reg) o,
            options(nostack),
        ))
    }
    #[inline(always)]
    fn lookup256(self, table: &[u8; 256]) -> Self {
        // An indexed load: every byte offset lies inside the 256 entries.
        produce!(Self, |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetvli zero, {n}, e8, m2, ta, ma",
            "vle8.v v8, ({a})",
            "vluxei8.v v24, ({t}), v8",
            "vse8.v v24, ({o})",
            ".option pop",
            n = in(reg) Self::N,
            t = in(reg) table.as_ptr(),
            a = in(reg) &self as *const Self,
            o = in(reg) o,
            options(nostack),
        ))
    }
    #[inline(always)]
    fn sum_abs_diff(self, other: Self) -> u32 {
        // At most 32 * 255, so the 16-bit widening sum is exact.
        let sum: usize;
        unsafe {
            vasm!(
                ".option push",
                ".option arch, +v",
                "vsetivli zero, 1, e16, m1, ta, ma",
                "vmv.s.x v4, zero",
                "vsetvli zero, {n}, e8, m2, ta, ma",
                "vle8.v v8, ({a})",
                "vle8.v v16, ({b})",
                "vmaxu.vv v24, v8, v16",
                "vminu.vv v8, v8, v16",
                "vsub.vv v24, v24, v8",
                "vwredsumu.vs v4, v24, v4",
                "vsetivli zero, 1, e16, m1, ta, ma",
                "vmv.x.s {sum}, v4",
                ".option pop",
                n = in(reg) Self::N,
                a = in(reg) &self as *const Self,
                b = in(reg) &other as *const Self,
                sum = lateout(reg) sum,
                options(pure, readonly, nostack),
            );
        }
        (sum & 0xFFFF) as u32
    }
}

impl I16x for RvvI16 {
    type I32 = RvvI32;
    const LANES: usize = 16;

    #[inline(always)]
    fn load(src: &[i16]) -> Self {
        let src = &src[..Self::N];
        load!(RvvI16, "16", src.as_ptr())
    }
    #[inline(always)]
    fn store(self, dst: &mut [i16]) {
        let dst = &mut dst[..Self::N];
        store!(RvvI16, "16", self, dst.as_mut_ptr());
    }
    #[inline(always)]
    fn splat(value: i16) -> Self {
        splat!(RvvI16, "16", value as isize)
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        lanewise!(RvvI16, "16", [self, other], "v24", ["vadd.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        lanewise!(RvvI16, "16", [self, other], "v24", ["vsub.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        lanewise!(RvvI16, "16", [self, other], "v24", ["vmul.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        lanewise!(RvvI16, "16", [self, other], "v24", ["vmin.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        lanewise!(RvvI16, "16", [self, other], "v24", ["vmax.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        lanewise!(
            RvvI16,
            "16",
            [self],
            "v24",
            ["vsra.vx v24, v8, {s}"],
            s = N as usize
        )
    }
    #[inline(always)]
    fn shr_logical<const N: i32>(self) -> Self {
        lanewise!(
            RvvI16,
            "16",
            [self],
            "v24",
            ["vsrl.vx v24, v8, {s}"],
            s = N as usize
        )
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        lanewise!(
            RvvI16,
            "16",
            [self],
            "v24",
            ["vsll.vx v24, v8, {s}"],
            s = N as usize
        )
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        lanewise!(
            RvvI16,
            "16",
            [self, other],
            "v24",
            [
                "vmseq.vv v0, v8, v16",
                "vmv.v.i v24, 0",
                "vmerge.vim v24, v24, -1, v0"
            ]
        )
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        lanewise!(
            RvvI16,
            "16",
            [self, other],
            "v24",
            [
                "vmslt.vv v0, v16, v8",
                "vmv.v.i v24, 0",
                "vmerge.vim v24, v24, -1, v0"
            ]
        )
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        lanewise!(RvvI16, "16", [self, other], "v24", ["vand.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        lanewise!(RvvI16, "16", [self, other], "v24", ["vor.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        lanewise!(RvvI16, "16", [self, other], "v24", ["vxor.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        lanewise!(
            RvvI16,
            "16",
            [mask, if_set, if_clear],
            "v16",
            [
                "vxor.vv v16, v16, v24",
                "vand.vv v16, v16, v8",
                "vxor.vv v16, v16, v24"
            ]
        )
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self::splat(-1)
    }
    #[inline(always)]
    fn mul_high(self, other: Self) -> Self {
        lanewise!(
            RvvI16,
            "16",
            [self, other],
            "v24",
            ["vmulh.vv v24, v8, v16"]
        )
    }
    #[inline(always)]
    fn mul_high_unsigned(self, other: Self) -> Self {
        lanewise!(
            RvvI16,
            "16",
            [self, other],
            "v24",
            ["vmulhu.vv v24, v8, v16"]
        )
    }
    #[inline(always)]
    fn mul_add_pairs(self, other: Self) -> RvvI32 {
        // The 32-bit products read as 64-bit pairs: low and high words are
        // the even and odd products.
        produce!(RvvI32, |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 16, e16, m2, ta, ma",
            "vle16.v v8, ({a})",
            "vle16.v v12, ({b})",
            "vwmul.vv v16, v8, v12",
            "vsetivli zero, 8, e32, m2, ta, ma",
            "vnsrl.wi v24, v16, 0",
            "vnsrl.wx v28, v16, {high}",
            "vadd.vv v24, v24, v28",
            "vse32.v v24, ({o})",
            ".option pop",
            high = in(reg) 32usize,
            a = in(reg) &self as *const Self,
            b = in(reg) &other as *const Self,
            o = in(reg) o,
            options(nostack),
        ))
    }
    #[inline(always)]
    fn widen(self) -> [RvvI32; 2] {
        produce!([RvvI32; 2], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 16, e16, m2, ta, ma",
            "vle16.v v8, ({a})",
            "vsetivli zero, 16, e32, m4, ta, ma",
            "vsext.vf2 v16, v8",
            "vse32.v v16, ({o})",
            ".option pop",
            a = in(reg) &self as *const Self,
            o = in(reg) o,
            options(nostack),
        ))
    }
    #[inline(always)]
    fn narrow_sat(parts: [RvvI32; 2]) -> Self {
        produce!(Self, |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 16, e32, m4, ta, ma",
            "vle32.v v16, ({a})",
            "vsetivli zero, 16, e16, m2, ta, ma",
            "vnclip.wi v8, v16, 0",
            "vse16.v v8, ({o})",
            ".option pop",
            a = in(reg) &parts as *const [RvvI32; 2],
            o = in(reg) o,
            options(nostack),
        ))
    }
}

/// [`I32x::gather_u32`] and its narrower forms: `table[idx[i]]` through an
/// indexed load of `e$sew` elements, zero-extended to 32 bits and left in
/// `$res`. The indices are checked first (negative ones read as unsigned
/// are out of range too), and nothing is read unless every lane passes.
/// Byte offsets take 32-bit indices while every one fits, else 64-bit ones.
macro_rules! gather {
    ($table:expr, $idx:expr, $sew:literal, $scale:literal, $lmul:literal, $res:literal, [$($widen:literal),*]) => {{
        let (table, idx) = ($table, $idx);
        let len = table.len().min(1 << 31);
        let bad: usize;
        let mut out = MaybeUninit::<RvvI32>::uninit();
        if len <= 1 << (32 - $scale) {
            unsafe { vasm!(
                ".option push",
                ".option arch, +v",
                "vsetivli zero, 8, e32, m2, ta, ma",
                "vle32.v v8, ({i})",
                "vmsgeu.vx v0, v8, {len}",
                "vcpop.m {bad}, v0",
                "bnez {bad}, 2f",
                concat!("vsll.vi v16, v8, ", $scale),
                concat!("vsetivli zero, 8, e", $sew, ", ", $lmul, ", ta, ma"),
                "vluxei32.v v24, ({t}), v16",
                "vsetivli zero, 8, e32, m2, ta, ma",
                $($widen,)*
                concat!("vse32.v ", $res, ", ({o})"),
                "2:",
                ".option pop",
                len = in(reg) len,
                i = in(reg) &idx as *const RvvI32,
                t = in(reg) table.as_ptr(),
                o = in(reg) out.as_mut_ptr(),
                bad = out(reg) bad,
                options(nostack),
            ) };
        } else {
            unsafe { vasm!(
                ".option push",
                ".option arch, +v",
                "vsetivli zero, 8, e32, m2, ta, ma",
                "vle32.v v8, ({i})",
                "vmsgeu.vx v0, v8, {len}",
                "vcpop.m {bad}, v0",
                "bnez {bad}, 2f",
                "vsetivli zero, 8, e64, m4, ta, ma",
                "vzext.vf2 v16, v8",
                concat!("vsll.vi v16, v16, ", $scale),
                concat!("vsetivli zero, 8, e", $sew, ", ", $lmul, ", ta, ma"),
                "vluxei64.v v24, ({t}), v16",
                "vsetivli zero, 8, e32, m2, ta, ma",
                $($widen,)*
                concat!("vse32.v ", $res, ", ({o})"),
                "2:",
                ".option pop",
                len = in(reg) len,
                i = in(reg) &idx as *const RvvI32,
                t = in(reg) table.as_ptr(),
                o = in(reg) out.as_mut_ptr(),
                bad = out(reg) bad,
                options(nostack),
            ) };
        }
        assert!(bad == 0, "gather index outside the table");
        // SAFETY: every lane passed, so the block stored the whole value.
        unsafe { out.assume_init() }
    }};
}

impl I32x for RvvI32 {
    type F32 = RvvF32;
    const LANES: usize = 8;

    #[inline(always)]
    fn gather_pairs<const STEP: u32>(data: &[u8], offsets: Self) -> [Self; 2] {
        let last = window_last(data.len(), STEP);
        // Each lane's 8-byte window is one 8-field byte segment at its
        // clamped start, so no load is misaligned; the bytes are assembled
        // into 64-bit words, shifted down by the bytes the start moved back
        // (zero once that reaches 8), and split into the two words.
        produce!([Self; 2], |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 8, e32, m2, ta, ma",
            "vle32.v v8, ({off})",
            "vminu.vx v24, v8, {last}",
            "vsub.vv v16, v8, v24",
            "vminu.vx v16, v16, {eight}",
            "vsll.vi v16, v16, 3",
            "vsetivli zero, 8, e8, m1, ta, ma",
            "vluxseg8ei32.v v8, ({data}), v24",
            "vsetivli zero, 8, e64, m4, ta, ma",
            "vzext.vf8 v28, v8",
            "vzext.vf8 v20, v9",
            "vsll.vx v20, v20, {eight}",
            "vor.vv v28, v28, v20",
            "li {shift}, 16",
            "vzext.vf8 v20, v10",
            "vsll.vx v20, v20, {shift}",
            "vor.vv v28, v28, v20",
            "li {shift}, 24",
            "vzext.vf8 v20, v11",
            "vsll.vx v20, v20, {shift}",
            "vor.vv v28, v28, v20",
            "li {shift}, 32",
            "vzext.vf8 v20, v12",
            "vsll.vx v20, v20, {shift}",
            "vor.vv v28, v28, v20",
            "li {shift}, 40",
            "vzext.vf8 v20, v13",
            "vsll.vx v20, v20, {shift}",
            "vor.vv v28, v28, v20",
            "li {shift}, 48",
            "vzext.vf8 v20, v14",
            "vsll.vx v20, v20, {shift}",
            "vor.vv v28, v28, v20",
            "li {shift}, 56",
            "vzext.vf8 v20, v15",
            "vsll.vx v20, v20, {shift}",
            "vor.vv v28, v28, v20",
            "vzext.vf2 v20, v16",
            "li {shift}, 64",
            "vmseq.vx v0, v20, {shift}",
            "vsrl.vv v28, v28, v20",
            "vmerge.vim v28, v28, 0, v0",
            "vsetivli zero, 8, e32, m2, ta, ma",
            "vnsrl.wi v8, v28, 0",
            "vnsrl.wx v10, v28, {step}",
            "vse32.v v8, ({o})",
            "vse32.v v10, ({o1})",
            ".option pop",
            off = in(reg) &offsets as *const Self,
            last = in(reg) last as usize,
            eight = in(reg) 8usize,
            step = in(reg) 8 * STEP as usize,
            data = in(reg) data.as_ptr(),
            shift = out(reg) _,
            o = in(reg) o,
            o1 = in(reg) o.cast::<Self>().wrapping_add(1),
            options(nostack),
        ))
    }
    #[inline(always)]
    fn gather_u32(table: &[u32], idx: Self) -> Self {
        gather!(table, idx, "32", 2, "m2", "v24", [])
    }
    #[inline(always)]
    fn gather_u16(table: &[u16], idx: Self) -> Self {
        gather!(table, idx, "16", 1, "m1", "v28", ["vzext.vf2 v28, v24"])
    }
    #[inline(always)]
    fn gather_u8(table: &[u8], idx: Self) -> Self {
        gather!(table, idx, "8", 0, "m1", "v28", ["vzext.vf4 v28, v24"])
    }
    #[inline(always)]
    fn load(src: &[i32]) -> Self {
        let src = &src[..Self::N];
        load!(RvvI32, "32", src.as_ptr())
    }
    #[inline(always)]
    fn store(self, dst: &mut [i32]) {
        let dst = &mut dst[..Self::N];
        store!(RvvI32, "32", self, dst.as_mut_ptr());
    }
    #[inline(always)]
    fn load_bytes(src: &[u8]) -> Self {
        let src = &src[..4 * Self::N];
        RvvU8::load(src).to_i32_bits()
    }
    #[inline(always)]
    fn store_bytes(self, dst: &mut [u8]) {
        RvvU8::from_i32_bits(self).store(dst);
    }
    #[inline(always)]
    fn to_f32(self) -> RvvF32 {
        let value = lanewise!(RvvI32, "32", [self], "v24", ["vfcvt.f.x.v v24, v8"]);
        RvvF32::from_bits(value)
    }
    #[inline(always)]
    fn splat(value: i32) -> Self {
        splat!(RvvI32, "32", value as isize)
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        lanewise!(RvvI32, "32", [self, other], "v24", ["vadd.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        lanewise!(RvvI32, "32", [self, other], "v24", ["vsub.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        lanewise!(RvvI32, "32", [self, other], "v24", ["vmul.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        lanewise!(RvvI32, "32", [self, other], "v24", ["vmin.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        lanewise!(RvvI32, "32", [self, other], "v24", ["vmax.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        lanewise!(
            RvvI32,
            "32",
            [self, other],
            "v24",
            [
                "vmseq.vv v0, v8, v16",
                "vmv.v.i v24, 0",
                "vmerge.vim v24, v24, -1, v0"
            ]
        )
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        lanewise!(
            RvvI32,
            "32",
            [self, other],
            "v24",
            [
                "vmslt.vv v0, v16, v8",
                "vmv.v.i v24, 0",
                "vmerge.vim v24, v24, -1, v0"
            ]
        )
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        lanewise!(RvvI32, "32", [self, other], "v24", ["vand.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        lanewise!(RvvI32, "32", [self, other], "v24", ["vor.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        lanewise!(RvvI32, "32", [self, other], "v24", ["vxor.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        lanewise!(
            RvvI32,
            "32",
            [mask, if_set, if_clear],
            "v16",
            [
                "vxor.vv v16, v16, v24",
                "vand.vv v16, v16, v8",
                "vxor.vv v16, v16, v24"
            ]
        )
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self::splat(-1)
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        lanewise!(
            RvvI32,
            "32",
            [self],
            "v24",
            ["vsra.vx v24, v8, {s}"],
            s = N as usize
        )
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        lanewise!(
            RvvI32,
            "32",
            [self],
            "v24",
            ["vsll.vx v24, v8, {s}"],
            s = N as usize
        )
    }
}

impl RvvF32 {
    /// The bits as 32-bit lanes, for the integer-typed asm forms.
    #[inline(always)]
    fn bits(self) -> RvvI32 {
        RvvI32(unsafe { core::mem::transmute::<[f32; 8], [i32; 8]>(self.0) })
    }
}

/// A float operation through the 32-bit integer lane forms: the inputs are
/// reinterpreted, the result is reinterpreted back.
macro_rules! float_lanes {
    ([$($input:expr),+], $res:literal, [$($ins:literal),* $(,)?]) => {
        RvvF32::from_bits(lanewise!(RvvI32, "32", [$($input.bits()),+], $res, [$($ins),*]))
    };
}

/// A float comparison: all-ones 32-bit lanes where the mask the body leaves
/// in `v0` is set.
macro_rules! float_mask {
    ($a:expr, $b:expr, $cmp:literal) => {
        lanewise!(
            RvvI32,
            "32",
            [$a.bits(), $b.bits()],
            "v24",
            [$cmp, "vmv.v.i v24, 0", "vmerge.vim v24, v24, -1, v0"]
        )
    };
}

impl F32x for RvvF32 {
    type I32 = RvvI32;
    type F64 = RvvF64;
    const LANES: usize = 8;

    #[inline(always)]
    fn splat(value: f32) -> Self {
        Self::from_bits(RvvI32::splat(value.to_bits() as i32))
    }
    #[inline(always)]
    fn load(src: &[f32]) -> Self {
        let src = &src[..Self::N];
        load!(RvvF32, "32", src.as_ptr())
    }
    #[inline(always)]
    fn store(self, dst: &mut [f32]) {
        let dst = &mut dst[..Self::N];
        store!(RvvF32, "32", self, dst.as_mut_ptr());
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        float_lanes!([self, other], "v24", ["vfadd.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        float_lanes!([self, other], "v24", ["vfsub.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        float_lanes!([self, other], "v24", ["vfmul.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn div(self, other: Self) -> Self {
        float_lanes!([self, other], "v24", ["vfdiv.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn sqrt(self) -> Self {
        float_lanes!([self], "v24", ["vfsqrt.v v24, v8"])
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        float_lanes!([self, other], "v24", ["vfmin.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        float_lanes!([self, other], "v24", ["vfmax.vv v24, v8, v16"])
    }
    #[inline(always)]
    fn abs(self) -> Self {
        float_lanes!([self], "v24", ["vfsgnjx.vv v24, v8, v8"])
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> RvvI32 {
        float_mask!(self, other, "vmfeq.vv v0, v8, v16")
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> RvvI32 {
        float_mask!(self, other, "vmflt.vv v0, v16, v8")
    }
    #[inline(always)]
    fn ge_mask(self, other: Self) -> RvvI32 {
        float_mask!(self, other, "vmfle.vv v0, v16, v8")
    }
    #[inline(always)]
    fn select(mask: RvvI32, if_set: Self, if_clear: Self) -> Self {
        Self::from_bits(RvvI32::select(mask, if_set.bits(), if_clear.bits()))
    }
    #[inline(always)]
    fn to_i32_trunc(self) -> RvvI32 {
        // NaN lanes become 0, like `as i32`; out-of-range lanes saturate.
        lanewise!(
            RvvI32,
            "32",
            [self.bits()],
            "v24",
            [
                "vfcvt.rtz.x.f.v v24, v8",
                "vmfne.vv v0, v8, v8",
                "vmerge.vim v24, v24, 0, v0"
            ]
        )
    }
    #[inline(always)]
    fn mul_add(self, mul: Self, add: Self) -> Self {
        float_lanes!([self, mul, add], "v8", ["vfmadd.vv v8, v16, v24"])
    }
    #[inline(always)]
    fn to_bits(self) -> RvvI32 {
        self.bits()
    }
    #[inline(always)]
    fn from_bits(bits: RvvI32) -> Self {
        Self(unsafe { core::mem::transmute::<[i32; 8], [f32; 8]>(bits.0) })
    }
    #[inline(always)]
    fn round_half_away(self) -> RvvI32 {
        // `frm` = RMM (round to nearest, ties to max magnitude) around the
        // conversion, then the caller's mode again.
        let bits = self.bits();
        produce!(RvvI32, |o| vasm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 8, e32, m2, ta, ma",
            "vle32.v v8, ({a})",
            "fsrmi {mode}, 4",
            "vfcvt.x.f.v v24, v8",
            "fsrm {mode}",
            "vse32.v v24, ({o})",
            ".option pop",
            a = in(reg) &bits as *const RvvI32,
            mode = out(reg) _,
            o = in(reg) o,
            options(nostack),
        ))
    }
}

impl F64x for RvvF64 {
    const LANES: usize = 4;

    #[inline(always)]
    fn splat(value: f64) -> Self {
        splat!(RvvF64, "64", value.to_bits())
    }
    #[inline(always)]
    fn load(src: &[f64]) -> Self {
        let src = &src[..Self::N];
        load!(RvvF64, "64", src.as_ptr())
    }
    #[inline(always)]
    fn store(self, dst: &mut [f64]) {
        let dst = &mut dst[..Self::N];
        store!(RvvF64, "64", self, dst.as_mut_ptr());
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        lanewise!(
            RvvF64,
            "64",
            [self, other],
            "v24",
            ["vfadd.vv v24, v8, v16"]
        )
    }
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        lanewise!(
            RvvF64,
            "64",
            [self, other],
            "v24",
            ["vfsub.vv v24, v8, v16"]
        )
    }
    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        lanewise!(
            RvvF64,
            "64",
            [self, other],
            "v24",
            ["vfmul.vv v24, v8, v16"]
        )
    }
    #[inline(always)]
    fn div(self, other: Self) -> Self {
        lanewise!(
            RvvF64,
            "64",
            [self, other],
            "v24",
            ["vfdiv.vv v24, v8, v16"]
        )
    }
    /// `vfncvt.f.f.w` rounds with `frm`, round to nearest even.
    #[inline(always)]
    fn store_f32(self, dst: &mut [f32]) {
        let dst = &mut dst[..Self::N];
        unsafe {
            vasm!(
                ".option push",
                ".option arch, +v",
                "vsetvli zero, {n}, e64, m2, ta, ma",
                "vle64.v v8, ({s})",
                "vsetvli zero, {n}, e32, m1, ta, ma",
                "vfncvt.f.f.w v24, v8",
                "vse32.v v24, ({p})",
                ".option pop",
                n = in(reg) Self::N,
                s = in(reg) &self as *const RvvF64,
                p = in(reg) dst.as_mut_ptr(),
                options(nostack),
            );
        }
    }
}
