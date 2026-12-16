use crate::vector::{
    Lane1, MAX_LANES, Map2, TileRows, U8Kernel, U8x, dispatch, for_each_backend, map2_lanes,
};
use eidos_core::CvBackendKind;

/// Every lane operation, applied to one pair of registers and folded into
/// one output register per operation.
const OPS: usize = 11;

fn reference(a: u8, b: u8) -> [u8; OPS] {
    let mask = |c: bool| 0u8.wrapping_sub(u8::from(c));
    [
        a.min(b),
        a.max(b),
        a.saturating_add(b),
        a.saturating_sub(b),
        a & b,
        a | b,
        a ^ b,
        mask(a == b),
        mask(a > b),
        a.abs_diff(b),
        if a > b { a } else { b.saturating_add(7) },
    ]
}

#[derive(Clone, Copy)]
struct AllOps(usize);

impl Map2 for AllOps {
    #[inline(always)]
    fn apply<V: U8x>(self, a: V, b: V) -> V {
        match self.0 {
            0 => a.min(b),
            1 => a.max(b),
            2 => a.saturating_add(b),
            3 => a.saturating_sub(b),
            4 => a.and(b),
            5 => a.or(b),
            6 => a.xor(b),
            7 => a.eq_mask(b),
            8 => a.gt_mask(b),
            9 => a.abs_diff(b),
            _ => V::select(a.gt_mask(b), a, b.saturating_add(V::splat(7))),
        }
    }
}

struct Job {
    lhs: Vec<u8>,
    rhs: Vec<u8>,
}

impl U8Kernel for Job {
    type Output = Vec<Vec<u8>>;
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let mut rows = Vec::new();
        for op in 0..OPS {
            let mut dst = vec![0; self.lhs.len()];
            map2_lanes::<V, AllOps>(AllOps(op), &self.lhs, &self.rhs, &mut dst);
            rows.push(dst);
        }
        rows
    }
}

fn operands(len: usize) -> (Vec<u8>, Vec<u8>) {
    // Every byte pair appears once over a 65536-long row; shorter rows mix
    // extremes and equal lanes through the index arithmetic.
    let lhs = (0..len).map(|i| (i % 256) as u8).collect();
    let rhs = (0..len)
        .map(|i| ((i / 256) as u8).wrapping_add((i % 3) as u8))
        .collect();
    (lhs, rhs)
}

#[test]
fn every_backend_matches_the_scalar_reference_for_every_operation() {
    crate::accel::conform_scalar(&["eidos.frame.vector_layer"], || {
        for len in [0, 1, 15, 16, 17, 31, 32, 33, 63, 100, 65_536] {
            let (lhs, rhs) = operands(len);
            let expected: Vec<Vec<u8>> = (0..OPS)
                .map(|op| {
                    lhs.iter()
                        .zip(&rhs)
                        .map(|(&a, &b)| reference(a, b)[op])
                        .collect()
                })
                .collect();
            for (backend, results) in for_each_backend(|| Job {
                lhs: lhs.clone(),
                rhs: rhs.clone(),
            }) {
                for (op, (got, want)) in results.iter().zip(&expected).enumerate() {
                    assert_eq!(got, want, "backend {backend:?}, op {op}, len {len}");
                }
            }
        }
    });
}

#[test]
fn dispatch_reports_the_backend_that_ran() {
    let (lhs, rhs) = operands(40);
    let (_, backend) = dispatch(Job { lhs, rhs });
    let available: Vec<_> = for_each_backend(|| Job {
        lhs: Vec::new(),
        rhs: Vec::new(),
    })
    .into_iter()
    .map(|(backend, _)| backend)
    .collect();
    assert!(
        available.contains(&backend),
        "{backend:?} not among {available:?}"
    );
    if cfg!(all(
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    )) {
        assert!(matches!(
            backend,
            CvBackendKind::X86Avx2 | CvBackendKind::X86Sse2
        ));
    } else if cfg!(all(feature = "neon", target_arch = "aarch64")) {
        assert_eq!(backend, CvBackendKind::Neon);
    } else if armv7_neon() {
        assert_eq!(backend, CvBackendKind::NeonArmv7);
    } else if rvv_lanes() {
        assert_eq!(backend, CvBackendKind::Rvv);
    } else if cfg!(feature = "simd") {
        assert_eq!(backend, CvBackendKind::PortableSimd);
    } else {
        assert_eq!(backend, CvBackendKind::ScalarSpecialized);
    }
    assert_eq!(AllOps(9).apply(Lane1(3), Lane1(10)), Lane1(7));
}

/// Whether this build and core run the armv7 NEON lanes.
fn armv7_neon() -> bool {
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    {
        crate::armv7::available()
    }
    #[cfg(not(all(feature = "neon", target_arch = "arm", target_os = "linux")))]
    {
        false
    }
}

/// Whether this build and core run the RVV lanes.
fn rvv_lanes() -> bool {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    {
        crate::rvv::available()
    }
    #[cfg(not(all(feature = "rvv", target_arch = "riscv64")))]
    {
        false
    }
}

use crate::vector::{I16x, I32x};

const TOWER_OPS: usize = 7;

use crate::vector::I32Of;

fn tower_reference(a: u8, b: u8) -> [u8; TOWER_OPS] {
    let (a, b) = (i32::from(a), i32::from(b));
    let clamp = |v: i32| v.clamp(0, 255) as u8;
    [
        clamp(a + b),
        clamp(a - b),
        clamp((((a - 128) * (b - 128)) >> 7) + 128),
        clamp(a.min(b) << 1),
        clamp((19_595 * a + 38_470 * b + 32_768) >> 16),
        clamp(((((a - 128) * (b - 128)).wrapping_mul(-7)) >> 8) + 128),
        clamp((a - b).clamp(-40, 40) + 128),
    ]
}

#[derive(Clone, Copy)]
struct TowerOp(usize);

// Test kernels follow the kernel rule too: plain inlined functions, never
// closures around vector values, so the frame test binary passes
// `scripts/check-inlined-intrinsics.sh`.
impl Map2 for TowerOp {
    #[inline(always)]
    fn apply<V: U8x>(self, a: V, b: V) -> V {
        let [a0, a1] = a.widen();
        let [b0, b1] = b.widen();
        if self.0 < 4 {
            V::narrow_sat([tower16::<V>(self.0, a0, b0), tower16::<V>(self.0, a1, b1)])
        } else {
            V::narrow_sat([
                tower32_half::<V>(self.0, a0, b0),
                tower32_half::<V>(self.0, a1, b1),
            ])
        }
    }
}

#[inline(always)]
fn tower16<V: U8x>(op: usize, x: V::I16, y: V::I16) -> V::I16 {
    let bias = V::I16::splat(128);
    match op {
        0 => x.wrapping_add(y),
        1 => x.wrapping_sub(y),
        2 => x
            .wrapping_sub(bias)
            .wrapping_mul(y.wrapping_sub(bias))
            .shr::<7>()
            .wrapping_add(bias),
        _ => x.min(y).shl::<1>(),
    }
}

#[inline(always)]
fn tower32_half<V: U8x>(op: usize, x: V::I16, y: V::I16) -> V::I16 {
    let [x0, x1] = x.widen();
    let [y0, y1] = y.widen();
    I16x::narrow_sat([tower32::<V>(op, x0, y0), tower32::<V>(op, x1, y1)])
}

#[inline(always)]
fn tower32<V: U8x>(op: usize, x: I32Of<V>, y: I32Of<V>) -> I32Of<V> {
    let bias = I32Of::<V>::splat(128);
    match op {
        4 => x
            .wrapping_mul(I32Of::<V>::splat(19_595))
            .wrapping_add(y.wrapping_mul(I32Of::<V>::splat(38_470)))
            .wrapping_add(I32Of::<V>::splat(32_768))
            .shr::<16>(),
        5 => x
            .wrapping_sub(bias)
            .wrapping_mul(y.wrapping_sub(bias))
            .wrapping_mul(I32Of::<V>::splat(-7))
            .shr::<8>()
            .wrapping_add(bias),
        _ => x
            .wrapping_sub(y)
            .max(I32Of::<V>::splat(-40))
            .min(I32Of::<V>::splat(40))
            .wrapping_add(bias),
    }
}

struct TowerJob {
    lhs: Vec<u8>,
    rhs: Vec<u8>,
}

impl U8Kernel for TowerJob {
    type Output = Vec<Vec<u8>>;
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let mut rows = Vec::new();
        for op in 0..TOWER_OPS {
            let mut dst = vec![0; self.lhs.len()];
            map2_lanes::<V, TowerOp>(TowerOp(op), &self.lhs, &self.rhs, &mut dst);
            rows.push(dst);
        }
        rows
    }
}

#[test]
fn every_backend_matches_the_scalar_reference_through_the_integer_tower() {
    for len in [0, 1, 7, 16, 31, 33, 65_536] {
        let (lhs, rhs) = operands(len);
        let expected: Vec<Vec<u8>> = (0..TOWER_OPS)
            .map(|op| {
                lhs.iter()
                    .zip(&rhs)
                    .map(|(&a, &b)| tower_reference(a, b)[op])
                    .collect()
            })
            .collect();
        for (backend, results) in for_each_backend(|| TowerJob {
            lhs: lhs.clone(),
            rhs: rhs.clone(),
        }) {
            for (op, (got, want)) in results.iter().zip(&expected).enumerate() {
                assert_eq!(got, want, "backend {backend:?}, tower op {op}, len {len}");
            }
        }
    }
}

struct ChannelJob {
    rgb: Vec<u8>,
    rgba: Vec<u8>,
}

impl U8Kernel for ChannelJob {
    type Output = (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        // Rotate channels (r,g,b) -> (g,b,r) and (r,g,b,a) -> (a,b,g,r), and
        // also collect the first channel plane to check the split itself.
        let mut rgb_out = self.rgb.clone();
        let mut rgba_out = self.rgba.clone();
        let mut red_plane = Vec::new();
        let mut alpha_plane = Vec::new();
        for (src, dst) in self
            .rgb
            .chunks_exact(3 * V::LANES)
            .zip(rgb_out.chunks_exact_mut(3 * V::LANES))
        {
            let [r, g, b] = V::load3(src);
            let mut plane = vec![0; V::LANES];
            r.store(&mut plane);
            red_plane.extend(plane);
            V::store3([g, b, r], dst);
        }
        for (src, dst) in self
            .rgba
            .chunks_exact(4 * V::LANES)
            .zip(rgba_out.chunks_exact_mut(4 * V::LANES))
        {
            let [r, g, b, a] = V::load4(src);
            let mut plane = vec![0; V::LANES];
            a.store(&mut plane);
            alpha_plane.extend(plane);
            V::store4([a, b, g, r], dst);
        }
        (rgb_out, rgba_out, red_plane, alpha_plane)
    }
}

#[test]
fn every_backend_splits_and_merges_packed_channels() {
    // 96 pixels: a whole number of registers for 16- and 32-lane backends.
    let pixels = 96;
    let rgb: Vec<u8> = (0..3 * pixels).map(|i| (i * 7 + 1) as u8).collect();
    let rgba: Vec<u8> = (0..4 * pixels).map(|i| (i * 11 + 3) as u8).collect();
    let rgb_want: Vec<u8> = rgb
        .chunks_exact(3)
        .flat_map(|p| [p[1], p[2], p[0]])
        .collect();
    let rgba_want: Vec<u8> = rgba
        .chunks_exact(4)
        .flat_map(|p| [p[3], p[2], p[1], p[0]])
        .collect();
    let red_want: Vec<u8> = rgb.chunks_exact(3).map(|p| p[0]).collect();
    let alpha_want: Vec<u8> = rgba.chunks_exact(4).map(|p| p[3]).collect();
    for (backend, (rgb_got, rgba_got, red_got, alpha_got)) in for_each_backend(|| ChannelJob {
        rgb: rgb.clone(),
        rgba: rgba.clone(),
    }) {
        assert_eq!(rgb_got, rgb_want, "backend {backend:?} rgb");
        assert_eq!(rgba_got, rgba_want, "backend {backend:?} rgba");
        assert_eq!(red_got, red_want, "backend {backend:?} red plane");
        assert_eq!(alpha_got, alpha_want, "backend {backend:?} alpha plane");
    }
}

#[derive(Clone, Copy)]
struct MaskOp(usize);

impl Map2 for MaskOp {
    #[inline(always)]
    fn apply<V: U8x>(self, a: V, b: V) -> V {
        let [a0, a1] = a.widen();
        let [b0, b1] = b.widen();
        match self.0 {
            // 16-bit compare, narrowed to a byte mask.
            0 => V::narrow_mask([a0.gt_mask(b0), a1.gt_mask(b1)]),
            1 => V::narrow_mask([a0.eq_mask(b0), a1.eq_mask(b1)]),
            // 16-bit select: max via compare.
            2 => V::narrow_sat([
                V::I16::select(a0.gt_mask(b0), a0, b0),
                V::I16::select(a1.gt_mask(b1), a1, b1),
            ]),
            // 32-bit compare and select: the larger of a - 100 and b.
            _ => V::narrow_sat([mask_pick_half::<V>(a0, b0), mask_pick_half::<V>(a1, b1)]),
        }
    }
}

#[inline(always)]
fn mask_pick_half<V: U8x>(x: V::I16, y: V::I16) -> V::I16 {
    let [x0, x1] = x.widen();
    let [y0, y1] = y.widen();
    I16x::narrow_sat([mask_pick::<V>(x0, y0), mask_pick::<V>(x1, y1)])
}

#[inline(always)]
fn mask_pick<V: U8x>(x: I32Of<V>, y: I32Of<V>) -> I32Of<V> {
    let shifted = x.wrapping_sub(I32Of::<V>::splat(100));
    // The trailing and/or/xor are identities that exercise those ops.
    I32Of::<V>::select(shifted.gt_mask(y), shifted, y)
        .and(I32Of::<V>::all_ones())
        .or(I32Of::<V>::splat(0))
        .xor(I32Of::<V>::splat(0))
}

fn mask_reference(a: u8, b: u8) -> [u8; 4] {
    let mask = |c: bool| if c { 0xFF } else { 0 };
    [
        mask(a > b),
        mask(a == b),
        a.max(b),
        (i32::from(a) - 100).max(i32::from(b)).clamp(0, 255) as u8,
    ]
}

struct MaskJob {
    lhs: Vec<u8>,
    rhs: Vec<u8>,
}

impl U8Kernel for MaskJob {
    type Output = Vec<Vec<u8>>;
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let mut rows = Vec::new();
        for op in 0..4 {
            let mut dst = vec![0; self.lhs.len()];
            map2_lanes::<V, MaskOp>(MaskOp(op), &self.lhs, &self.rhs, &mut dst);
            rows.push(dst);
        }
        rows
    }
}

#[test]
fn every_backend_matches_the_scalar_reference_for_masks_and_select() {
    for len in [0, 1, 17, 33, 65_536] {
        let (lhs, rhs) = operands(len);
        for (backend, results) in for_each_backend(|| MaskJob {
            lhs: lhs.clone(),
            rhs: rhs.clone(),
        }) {
            for (op, got) in results.iter().enumerate() {
                let want: Vec<u8> = lhs
                    .iter()
                    .zip(&rhs)
                    .map(|(&a, &b)| mask_reference(a, b)[op])
                    .collect();
                assert_eq!(got, &want, "backend {backend:?}, mask op {op}, len {len}");
            }
        }
    }
}

struct ReverseJob(Vec<u8>);

impl U8Kernel for ReverseJob {
    type Output = (usize, Vec<u8>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let mut out = self.0.clone();
        for (src, dst) in self
            .0
            .chunks_exact(V::LANES)
            .zip(out.chunks_exact_mut(V::LANES))
        {
            V::load(src).reverse().store(dst);
        }
        (V::LANES, out)
    }
}

#[test]
fn every_backend_reverses_lanes() {
    let data: Vec<u8> = (0..96).map(|i| (i * 5 + 1) as u8).collect();
    for (backend, (lanes, got)) in for_each_backend(|| ReverseJob(data.clone())) {
        let want: Vec<u8> = data
            .chunks_exact(lanes)
            .flat_map(|chunk| chunk.iter().rev().copied())
            .collect();
        assert_eq!(got, want, "backend {backend:?}");
    }
}

use crate::vector::{F32Of, F32x};

/// Every widen-order buffer load and store agrees with widening a byte
/// register: loads feed `narrow_sat` the lanes in their natural order, and
/// stores write widened lanes back in order.
struct WideOrderJob(Vec<u8>);

impl U8Kernel for WideOrderJob {
    type Output = (Vec<i16>, Vec<u8>, Vec<i32>, Vec<u8>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let len = self.0.len();
        let (mut i16_out, mut i16_back) = (vec![0i16; len], vec![0u8; len]);
        let (mut i32_out, mut i32_back) = (vec![0i32; len], vec![0u8; len]);
        let wide16: Vec<i16> = self.0.iter().map(|&b| i16::from(b)).collect();
        let wide32: Vec<i32> = self.0.iter().map(|&b| i32::from(b)).collect();
        for start in (0..len).step_by(V::LANES) {
            let range = start..start + V::LANES;
            let halves = V::load(&self.0[range.clone()]).widen();
            V::store_i16_wide(halves, &mut i16_out[range.clone()]);
            V::store_i32_wide(
                [halves[0].widen(), halves[1].widen()],
                &mut i32_out[range.clone()],
            );
            V::narrow_sat(V::load_i16_wide(&wide16[range.clone()]))
                .store(&mut i16_back[range.clone()]);
            let [low, high] = V::load_i32_wide(&wide32[range.clone()]);
            V::narrow_sat([I16x::narrow_sat(low), I16x::narrow_sat(high)])
                .store(&mut i32_back[range]);
        }
        (i16_out, i16_back, i32_out, i32_back)
    }
}

#[test]
fn every_backend_loads_and_stores_widened_lanes_in_order() {
    let data: Vec<u8> = (0..96).map(|i| (i * 37 + 5) as u8).collect();
    for (backend, (i16_out, i16_back, i32_out, i32_back)) in
        for_each_backend(|| WideOrderJob(data.clone()))
    {
        let want16: Vec<i16> = data.iter().map(|&b| i16::from(b)).collect();
        let want32: Vec<i32> = data.iter().map(|&b| i32::from(b)).collect();
        assert_eq!(i16_out, want16, "backend {backend:?}, i16 store");
        assert_eq!(i16_back, data, "backend {backend:?}, i16 load");
        assert_eq!(i32_out, want32, "backend {backend:?}, i32 store");
        assert_eq!(i32_back, data, "backend {backend:?}, i32 load");
    }
}

const F32_OPS: usize = 17;

/// Scalar reference for every `F32x` operation, as bit patterns so that
/// comparisons are exact. Masks and truncation come back as integers.
fn f32_reference(a: f32, b: f32) -> [u32; F32_OPS] {
    let mask = |set: bool| if set { u32::MAX } else { 0 };
    [
        (a + b).to_bits(),
        (a - b).to_bits(),
        (a * b).to_bits(),
        (a / b).to_bits(),
        a.abs().sqrt().to_bits(),
        a.min(b).to_bits(),
        a.max(b).to_bits(),
        a.abs().to_bits(),
        mask(a == b),
        mask(a > b),
        mask(a >= b),
        (if a > b { a } else { b * 0.5 }).to_bits(),
        (a as i32) as u32,
        (((a as i32) as f32) + 0.25).to_bits(),
        a.mul_add(b, 0.1).to_bits(),
        a.to_bits(),
        b.to_bits() ^ a.to_bits(),
    ]
}

struct F32Job {
    lhs: Vec<f32>,
    rhs: Vec<f32>,
}

#[inline(always)]
fn float_bits<F: F32x>(value: F) -> [u32; 8] {
    let mut floats = [0f32; 8];
    value.store(&mut floats);
    let mut bits = [0u32; 8];
    for (bit, float) in bits.iter_mut().zip(floats) {
        *bit = float.to_bits();
    }
    bits
}

#[inline(always)]
fn int_bits<I: I32x>(value: I) -> [u32; 8] {
    let mut ints = [0i32; 8];
    value.store(&mut ints);
    let mut bits = [0u32; 8];
    for (bit, int) in bits.iter_mut().zip(ints) {
        *bit = int as u32;
    }
    bits
}

impl F32Job {
    #[inline(always)]
    fn op<F: F32x>(op: usize, a: F, b: F) -> ([u32; 8], usize) {
        let bits = match op {
            0 => float_bits(a.add(b)),
            1 => float_bits(a.sub(b)),
            2 => float_bits(a.mul(b)),
            3 => float_bits(a.div(b)),
            4 => float_bits(a.abs().sqrt()),
            5 => float_bits(a.min(b)),
            6 => float_bits(a.max(b)),
            7 => float_bits(a.abs()),
            8 => int_bits(a.eq_mask(b)),
            9 => int_bits(a.gt_mask(b)),
            10 => int_bits(a.ge_mask(b)),
            11 => float_bits(F::select(a.gt_mask(b), a, b.mul(F::splat(0.5)))),
            12 => int_bits(a.to_i32_trunc()),
            13 => float_bits(a.to_i32_trunc().to_f32().add(F::splat(0.25))),
            14 => float_bits(a.mul_add(b, F::splat(0.1))),
            15 => int_bits(a.to_bits()),
            _ => float_bits(F::from_bits(b.to_bits().xor(a.to_bits()))),
        };
        (bits, F::LANES)
    }
}

impl U8Kernel for F32Job {
    type Output = Vec<Vec<u32>>;
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = F32Of::<V>::LANES;
        let mut results = Vec::new();
        for op in 0..F32_OPS {
            let mut row = Vec::new();
            for (a, b) in self
                .lhs
                .chunks_exact(lanes)
                .zip(self.rhs.chunks_exact(lanes))
            {
                let (bits, lanes) = F32Job::op(op, F32Of::<V>::load(a), F32Of::<V>::load(b));
                row.extend_from_slice(&bits[..lanes]);
            }
            results.push(row);
        }
        results
    }
}

#[test]
fn every_backend_matches_the_scalar_reference_for_f32_lanes() {
    // Finite, non-NaN operands with no opposite-sign zero pairs (where `min`
    // and `max` are unspecified); the divisor is never zero. Equal pairs
    // exercise the equality masks.
    let len = 96;
    let lhs: Vec<f32> = (0..len)
        .map(|i| match i % 6 {
            0 => (i as f32) * 1.75 - 60.0,
            1 => -(i as f32) / 3.0,
            2 => 12.5,
            3 => (i as f32).sqrt() * 1e3,
            4 => -0.0,
            _ => 1e-3 * i as f32,
        })
        .collect();
    let rhs: Vec<f32> = (0..len)
        .map(|i| match i % 6 {
            0 => (i as f32) * -0.5 + 3.0,
            1 => -(i as f32) / 3.0 - 1.0,
            2 => 12.5,
            3 => 7.0,
            4 => -2.0,
            _ => -1e-3 * i as f32 - 0.5,
        })
        .collect();
    let expected: Vec<Vec<u32>> = (0..F32_OPS)
        .map(|op| {
            lhs.iter()
                .zip(&rhs)
                .map(|(&a, &b)| f32_reference(a, b)[op])
                .collect()
        })
        .collect();
    for (backend, results) in for_each_backend(|| F32Job {
        lhs: lhs.clone(),
        rhs: rhs.clone(),
    }) {
        for (op, (got, want)) in results.iter().zip(&expected).enumerate() {
            assert_eq!(got, want, "backend {backend:?}, f32 op {op}");
        }
    }
}

use crate::vector::{F64Of, F64x};

const F64_OPS: usize = 6;

/// Scalar reference for every `F64x` operation, as bit patterns; the last
/// row narrows to `f32` (stored widened back so every row is `u64`).
fn f64_reference(a: f64, b: f64) -> [u64; F64_OPS] {
    [
        (a + b).to_bits(),
        (a - b).to_bits(),
        (a * b).to_bits(),
        (a / b).to_bits(),
        (a * 3.0 + b).to_bits(),
        u64::from(((a / b) as f32).to_bits()),
    ]
}

struct F64Job {
    lhs: Vec<f64>,
    rhs: Vec<f64>,
}

impl F64Job {
    #[inline(always)]
    fn op<F: F64x>(op: usize, a: F, b: F) -> [u64; 4] {
        let mut out = [0u64; 4];
        if op == 5 {
            let mut narrow = [0f32; 4];
            a.div(b).store_f32(&mut narrow);
            for (out, value) in out.iter_mut().zip(narrow) {
                *out = u64::from(value.to_bits());
            }
            return out;
        }
        let value = match op {
            0 => a.add(b),
            1 => a.sub(b),
            2 => a.mul(b),
            3 => a.div(b),
            _ => a.mul(F::splat(3.0)).add(b),
        };
        let mut wide = [0f64; 4];
        value.store(&mut wide);
        for (out, value) in out.iter_mut().zip(wide) {
            *out = value.to_bits();
        }
        out
    }
}

impl U8Kernel for F64Job {
    type Output = Vec<Vec<u64>>;
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = F64Of::<V>::LANES;
        let mut results = Vec::new();
        for op in 0..F64_OPS {
            let mut row = Vec::new();
            for (a, b) in self
                .lhs
                .chunks_exact(lanes)
                .zip(self.rhs.chunks_exact(lanes))
            {
                let bits = F64Job::op(op, F64Of::<V>::load(a), F64Of::<V>::load(b));
                row.extend_from_slice(&bits[..lanes]);
            }
            results.push(row);
        }
        results
    }
}

/// `f64` lanes are IEEE binary64 and never fused on every backend, and
/// `store_f32` narrows like `as f32`: ties to even, subnormals, overflow to
/// infinity and signed zeros included.
#[test]
fn every_backend_matches_the_scalar_reference_for_f64_lanes() {
    let len = 96;
    let lhs: Vec<f64> = (0..len)
        .map(|i| match i % 8 {
            0 => (i as f64) * 1.75 - 60.0,
            1 => -(i as f64) / 3.0,
            2 => 1.0 + f64::EPSILON * i as f64,
            3 => (i as f64).sqrt() * 1e300,
            4 => -0.0,
            5 => 1e-40 * i as f64,
            6 => 1.0 + 2f64.powi(-24) * (1 + i % 3) as f64,
            _ => core::f64::consts::PI * i as f64,
        })
        .collect();
    let rhs: Vec<f64> = (0..len)
        .map(|i| match i % 8 {
            0 => (i as f64) * -0.5 + 3.0,
            1 => -(i as f64) / 3.0 - 1.0,
            2 => 3.0,
            3 => 1e-10,
            4 => -2.0,
            5 => 1.0,
            6 => 1.0,
            _ => -7.0,
        })
        .collect();
    let expected: Vec<Vec<u64>> = (0..F64_OPS)
        .map(|op| {
            lhs.iter()
                .zip(&rhs)
                .map(|(&a, &b)| f64_reference(a, b)[op])
                .collect()
        })
        .collect();
    for (backend, results) in for_each_backend(|| F64Job {
        lhs: lhs.clone(),
        rhs: rhs.clone(),
    }) {
        for (op, (got, want)) in results.iter().zip(&expected).enumerate() {
            assert_eq!(got, want, "backend {backend:?}, f64 op {op}");
        }
    }
}

const TABLE: [u8; 16] = [
    9, 200, 31, 0, 77, 255, 1, 128, 64, 3, 250, 17, 99, 42, 180, 5,
];

/// Results of the byte primitives, one row of bytes per operation, plus a
/// per-register SAD list.
struct BytePrimitiveJob {
    lhs: Vec<u8>,
    rhs: Vec<u8>,
}

impl U8Kernel for BytePrimitiveJob {
    type Output = (Vec<u8>, Vec<u8>, Vec<u32>, usize);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let len = self.lhs.len();
        let (mut looked_up, mut pairs) = (vec![0; len], vec![0; len]);
        let mut sums = Vec::new();
        for start in (0..len).step_by(V::LANES) {
            let range = start..start + V::LANES;
            let (a, b) = (
                V::load(&self.lhs[range.clone()]),
                V::load(&self.rhs[range.clone()]),
            );
            // Indices up to 31 exercise both the table and the zeroed range.
            a.and(V::splat(31))
                .lookup16(&TABLE)
                .store(&mut looked_up[range]);
            sums.push(a.sum_abs_diff(b));
        }
        for start in (0..len).step_by(2 * V::LANES) {
            let range = start..start + 2 * V::LANES;
            // Swap each pair through a split and merge.
            let [even, odd] = V::load2(&self.lhs[range.clone()]);
            V::store2([odd, even.not()], &mut pairs[range]);
        }
        (looked_up, pairs, sums, V::LANES)
    }
}

#[test]
fn every_backend_matches_the_scalar_reference_for_byte_primitives() {
    let (lhs, rhs) = operands(128);
    for (backend, (looked_up, pairs, sums, lanes)) in for_each_backend(|| BytePrimitiveJob {
        lhs: lhs.clone(),
        rhs: rhs.clone(),
    }) {
        let want_lookup: Vec<u8> = lhs
            .iter()
            .map(|&a| TABLE.get(usize::from(a & 31)).copied().unwrap_or(0))
            .collect();
        let want_pairs: Vec<u8> = lhs.chunks_exact(2).flat_map(|p| [p[1], !p[0]]).collect();
        let want_sums: Vec<u32> = lhs
            .chunks_exact(lanes)
            .zip(rhs.chunks_exact(lanes))
            .map(|(a, b)| {
                a.iter()
                    .zip(b)
                    .map(|(&a, &b)| u32::from(a.abs_diff(b)))
                    .sum()
            })
            .collect();
        assert_eq!(looked_up, want_lookup, "backend {backend:?}, lookup16");
        assert_eq!(pairs, want_pairs, "backend {backend:?}, load2/store2");
        assert_eq!(sums, want_sums, "backend {backend:?}, sum_abs_diff");
    }
}

/// The 16-bit multiply primitives over full-range lanes loaded from memory.
struct MultiplyJob {
    lhs: Vec<i16>,
    rhs: Vec<i16>,
}

impl U8Kernel for MultiplyJob {
    type Output = (Vec<i16>, Vec<i16>, Vec<i32>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = <V::I16 as I16x>::LANES;
        let len = self.lhs.len();
        let (mut high, mut high_unsigned) = (vec![0; len], vec![0; len]);
        let mut pairs = vec![0; len / 2];
        for start in (0..len).step_by(lanes) {
            let range = start..start + lanes;
            let a = V::I16::load(&self.lhs[range.clone()]);
            let b = V::I16::load(&self.rhs[range.clone()]);
            a.mul_high(b).store(&mut high[range.clone()]);
            a.mul_high_unsigned(b).store(&mut high_unsigned[range]);
            a.mul_add_pairs(b).store(&mut pairs[start / 2..]);
        }
        (high, high_unsigned, pairs)
    }
}

#[test]
fn every_backend_matches_the_scalar_reference_for_16_bit_multiplies() {
    let len = 128;
    let spread = |i: usize, k: i32| (i as i32 * k).rem_euclid(65_536) as u16 as i16;
    let mut lhs: Vec<i16> = (0..len).map(|i| spread(i, 12_345)).collect();
    let mut rhs: Vec<i16> = (0..len).map(|i| spread(i + 7, -30_011)).collect();
    // Extremes, including the one pair whose sum wraps.
    lhs[..4].copy_from_slice(&[i16::MIN, i16::MIN, i16::MAX, -1]);
    rhs[..4].copy_from_slice(&[i16::MIN, i16::MIN, i16::MIN, -1]);
    let want_high: Vec<i16> = lhs
        .iter()
        .zip(&rhs)
        .map(|(&a, &b)| ((i32::from(a) * i32::from(b)) >> 16) as i16)
        .collect();
    let want_unsigned: Vec<i16> = lhs
        .iter()
        .zip(&rhs)
        .map(|(&a, &b)| ((u32::from(a as u16) * u32::from(b as u16)) >> 16) as i16)
        .collect();
    let want_pairs: Vec<i32> = lhs
        .chunks_exact(2)
        .zip(rhs.chunks_exact(2))
        .map(|(a, b)| {
            (i32::from(a[0]) * i32::from(b[0])).wrapping_add(i32::from(a[1]) * i32::from(b[1]))
        })
        .collect();
    for (backend, (high, unsigned, pairs)) in for_each_backend(|| MultiplyJob {
        lhs: lhs.clone(),
        rhs: rhs.clone(),
    }) {
        assert_eq!(high, want_high, "backend {backend:?}, mul_high");
        assert_eq!(
            unsigned, want_unsigned,
            "backend {backend:?}, mul_high_unsigned"
        );
        assert_eq!(pairs, want_pairs, "backend {backend:?}, mul_add_pairs");
    }
}

struct ReverseQuadsJob(Vec<u8>);

impl U8Kernel for ReverseQuadsJob {
    type Output = (usize, Vec<u8>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let mut out = self.0.clone();
        for (src, dst) in self
            .0
            .chunks_exact(V::LANES)
            .zip(out.chunks_exact_mut(V::LANES))
        {
            V::load(src).reverse_quads().store(dst);
        }
        (V::LANES, out)
    }
}

#[test]
fn every_backend_reverses_four_byte_groups() {
    let data: Vec<u8> = (0..96).map(|i| (i * 13 + 7) as u8).collect();
    for (backend, (lanes, got)) in for_each_backend(|| ReverseQuadsJob(data.clone())) {
        let want: Vec<u8> = data
            .chunks_exact(lanes)
            .flat_map(|register| register.chunks_exact(4).rev().flatten().copied())
            .collect();
        assert_eq!(got, want, "backend {backend:?}");
    }
    assert_eq!(Lane1(9).reverse_quads(), Lane1(9));
}

struct Lookup256Job([u8; 256]);

impl U8Kernel for Lookup256Job {
    type Output = Vec<u8>;
    #[inline(always)]
    fn run<V: U8x>(self) -> Vec<u8> {
        let values: Vec<u8> = (0..=255).collect();
        let mut out = vec![0; 256];
        for (src, dst) in values
            .chunks_exact(V::LANES)
            .zip(out.chunks_exact_mut(V::LANES))
        {
            V::load(src).lookup256(&self.0).store(dst);
        }
        out
    }
}

#[test]
fn every_backend_looks_every_byte_up_in_a_256_entry_table() {
    let table: [u8; 256] = std::array::from_fn(|v| (v as u8).wrapping_mul(167) ^ 0x5A);
    for (backend, out) in for_each_backend(|| Lookup256Job(table)) {
        assert_eq!(out, table, "backend {backend:?}");
    }
    assert_eq!(Lane1(200).lookup256(&table), Lane1(table[200]));
}

/// Pseudo-random bytes with the extremes mixed in.
fn noise(len: usize, seed: u32) -> Vec<u8> {
    let mut state = seed | 1;
    (0..len)
        .map(|i| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            match i % 11 {
                0 => 0,
                1 => 255,
                _ => state as u8,
            }
        })
        .collect()
}

/// Results of `kernel` on every backend plus the one-lane tail type.
fn each_backend_and_lane1<K: U8Kernel>(
    mut make: impl FnMut() -> K,
) -> Vec<(CvBackendKind, K::Output)> {
    let mut results = for_each_backend(&mut make);
    // The tail type reports as the scalar backend it serves.
    results.push((CvBackendKind::ScalarSpecialized, make().run::<Lane1>()));
    results
}

/// Splits and merges 2, 3 and 4 channels over a whole row of registers,
/// and pairs registers with `unzip`, `zip` and `pair_sums`.
struct PackedJob(Vec<u8>);

/// Every output of [`PackedJob`]: per channel count, the planes and the
/// packed row rebuilt with channels rotated; then unzip, zip, pair sums.
type PackedOut = (
    usize,
    [Vec<u8>; 3],
    [Vec<u8>; 3],
    Vec<u8>,
    Vec<u8>,
    Vec<i16>,
);

#[inline(always)]
fn packed_rows<V: U8x, const N: usize>(src: &[u8], planes: &mut Vec<u8>, rotated: &mut Vec<u8>) {
    let lanes = V::LANES;
    let mut plane = [0u8; 32];
    let mut packed = [0u8; 128];
    for src in src.chunks_exact(N * lanes) {
        let channels: [V; N] = split_n::<V, N>(src);
        for channel in channels {
            channel.store(&mut plane);
            planes.extend_from_slice(&plane[..lanes]);
        }
        merge_rotated::<V, N>(channels, &mut packed);
        rotated.extend_from_slice(&packed[..N * lanes]);
    }
}

#[inline(always)]
fn split_n<V: U8x, const N: usize>(src: &[u8]) -> [V; N] {
    let mut out = [V::splat(0); N];
    match N {
        2 => out[..2].copy_from_slice(&V::load2(src)),
        3 => out[..3].copy_from_slice(&V::load3(src)),
        _ => out[..4].copy_from_slice(&V::load4(src)),
    }
    out
}

/// Stores the channels rotated by one: channel `c` lands in slot `c + 1`.
#[inline(always)]
fn merge_rotated<V: U8x, const N: usize>(channels: [V; N], dst: &mut [u8]) {
    let c: &[V] = &channels;
    match N {
        2 => V::store2([c[1], c[0]], dst),
        3 => V::store3([c[2], c[0], c[1]], dst),
        _ => V::store4([c[3], c[0], c[1], c[2]], dst),
    }
}

impl U8Kernel for PackedJob {
    type Output = PackedOut;
    #[inline(always)]
    fn run<V: U8x>(self) -> PackedOut {
        let src = &self.0;
        let (mut planes, mut rotated) = (
            [Vec::new(), Vec::new(), Vec::new()],
            [Vec::new(), Vec::new(), Vec::new()],
        );
        packed_rows::<V, 2>(src, &mut planes[0], &mut rotated[0]);
        packed_rows::<V, 3>(src, &mut planes[1], &mut rotated[1]);
        packed_rows::<V, 4>(src, &mut planes[2], &mut rotated[2]);
        let (mut unzipped, mut zipped) = (Vec::new(), Vec::new());
        let mut sums = vec![0i16; src.len() / 2];
        let mut bytes = [0u8; 32];
        for (index, pair) in src.chunks_exact(2 * V::LANES).enumerate() {
            let (a, b) = (V::load(pair), V::load(&pair[V::LANES..]));
            let [even, odd] = V::unzip(a, b);
            let [low, high] = V::zip(a, b);
            even.store(&mut bytes);
            unzipped.extend_from_slice(&bytes[..V::LANES]);
            odd.store(&mut bytes);
            unzipped.extend_from_slice(&bytes[..V::LANES]);
            low.store(&mut bytes);
            zipped.extend_from_slice(&bytes[..V::LANES]);
            high.store(&mut bytes);
            zipped.extend_from_slice(&bytes[..V::LANES]);
            V::store_i16_wide(a.pair_sums(b), &mut sums[index * V::LANES..]);
        }
        (V::LANES, planes, rotated, unzipped, zipped, sums)
    }
}

/// The scalar reference for [`PackedJob`] with `lanes`-wide registers.
fn packed_reference(src: &[u8], lanes: usize) -> PackedOut {
    let mut planes = [Vec::new(), Vec::new(), Vec::new()];
    let mut rotated = [Vec::new(), Vec::new(), Vec::new()];
    for (slot, n) in [2usize, 3, 4].into_iter().enumerate() {
        for chunk in src.chunks_exact(n * lanes) {
            for channel in 0..n {
                planes[slot].extend(chunk.iter().skip(channel).step_by(n));
            }
            for pixel in chunk.chunks_exact(n) {
                rotated[slot].push(pixel[n - 1]);
                rotated[slot].extend_from_slice(&pixel[..n - 1]);
            }
        }
    }
    let (mut unzipped, mut zipped) = (Vec::new(), Vec::new());
    let mut sums = Vec::new();
    for pair in src.chunks_exact(2 * lanes) {
        unzipped.extend(pair.iter().step_by(2));
        unzipped.extend(pair.iter().skip(1).step_by(2));
        for lane in 0..lanes {
            zipped.push(pair[lane]);
            zipped.push(pair[lanes + lane]);
        }
        sums.extend(
            pair.chunks_exact(2)
                .map(|p| i16::from(p[0]) + i16::from(p[1])),
        );
    }
    (lanes, planes, rotated, unzipped, zipped, sums)
}

#[test]
fn every_backend_splits_merges_and_pairs_bytes_exactly() {
    // 4 * 32 * 3 bytes: whole registers for every channel count and width.
    let src = noise(384, 0x9E37);
    for (backend, got) in each_backend_and_lane1(|| PackedJob(src.clone())) {
        let want = packed_reference(&src, got.0);
        assert_eq!(got.1, want.1, "backend {backend:?}, planes");
        assert_eq!(got.2, want.2, "backend {backend:?}, rotated");
        assert_eq!(got.3, want.3, "backend {backend:?}, unzip");
        assert_eq!(got.4, want.4, "backend {backend:?}, zip");
        assert_eq!(got.5, want.5, "backend {backend:?}, pair_sums");
    }
}

struct ShiftJob(Vec<i16>);

impl U8Kernel for ShiftJob {
    type Output = (usize, Vec<i16>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = <V::I16 as I16x>::LANES;
        let mut out = vec![0; 3 * self.0.len()];
        for (index, src) in self.0.chunks_exact(lanes).enumerate() {
            let value = V::I16::load(src);
            let at = 3 * index * lanes;
            value.shr_logical::<1>().store(&mut out[at..]);
            value.shr_logical::<7>().store(&mut out[at + lanes..]);
            value.shr_logical::<15>().store(&mut out[at + 2 * lanes..]);
        }
        (lanes, out)
    }
}

#[test]
fn every_backend_shifts_16_bit_lanes_logically() {
    let values: Vec<i16> = (0..64)
        .map(|i| match i % 8 {
            0 => i16::MIN,
            1 => -1,
            2 => i16::MAX,
            _ => (i as i16).wrapping_mul(-1_117),
        })
        .collect();
    for (backend, (lanes, got)) in each_backend_and_lane1(|| ShiftJob(values.clone())) {
        let mut want = Vec::new();
        for chunk in values.chunks_exact(lanes) {
            for shift in [1, 7, 15] {
                want.extend(chunk.iter().map(|&v| ((v as u16) >> shift) as i16));
            }
        }
        assert_eq!(got, want, "backend {backend:?}");
    }
}

struct FirstSetJob;

impl U8Kernel for FirstSetJob {
    type Output = Vec<(bool, Option<usize>, usize)>;
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let mut out = vec![{
            let zero = V::splat(0);
            (zero.any(), zero.first_set_lane(), V::LANES)
        }];
        let mut bytes = [0u8; 32];
        for lane in 0..V::LANES {
            for value in [1u8, 0x80, 0xFF] {
                bytes.fill(0);
                bytes[lane] = value;
                // A later lane set too must not hide the first.
                bytes[V::LANES - 1] |= 0x10 * u8::from(lane + 1 < V::LANES);
                let register = V::load(&bytes);
                out.push((register.any(), register.first_set_lane(), lane));
            }
        }
        out
    }
}

#[test]
fn every_backend_finds_the_first_non_zero_lane() {
    for (backend, got) in each_backend_and_lane1(|| FirstSetJob) {
        assert!(!got[0].0, "backend {backend:?}, any of zero");
        assert_eq!(got[0].1, None, "backend {backend:?}, first of zero");
        for &(any, first, lane) in &got[1..] {
            assert!(any, "backend {backend:?}, lane {lane}");
            assert_eq!(first, Some(lane), "backend {backend:?}");
        }
        assert_eq!(got.len(), 1 + 3 * got[0].2, "backend {backend:?}");
    }
}

/// `to_f32` of doubly widened bytes stored with `store_f32_wide`, and
/// floats loaded with `load_f32_wide` truncated and narrowed back.
struct F32WideJob(Vec<u8>);

impl U8Kernel for F32WideJob {
    type Output = (Vec<f32>, Vec<u8>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let len = self.0.len();
        let (mut floats, mut back) = (vec![0f32; len], vec![0u8; len]);
        let source: Vec<f32> = self.0.iter().map(|&b| f32::from(b) + 0.75).collect();
        for start in (0..len).step_by(V::LANES) {
            let range = start..start + V::LANES;
            let [low, high] = V::load(&self.0[range.clone()]).widen();
            let ([q0, q1], [q2, q3]) = (low.widen(), high.widen());
            V::store_f32_wide(
                [[q0.to_f32(), q1.to_f32()], [q2.to_f32(), q3.to_f32()]],
                &mut floats[range.clone()],
            );
            let [[f0, f1], [f2, f3]] = V::load_f32_wide(&source[range.clone()]);
            V::narrow_sat([
                I16x::narrow_sat([f0.to_i32_trunc(), f1.to_i32_trunc()]),
                I16x::narrow_sat([f2.to_i32_trunc(), f3.to_i32_trunc()]),
            ])
            .store(&mut back[range]);
        }
        (floats, back)
    }
}

#[test]
fn every_backend_loads_and_stores_widened_floats_in_order() {
    let data = noise(96, 0xF00D);
    let want: Vec<f32> = data.iter().map(|&b| f32::from(b)).collect();
    for (backend, (floats, back)) in each_backend_and_lane1(|| F32WideJob(data.clone())) {
        assert_eq!(floats, want, "backend {backend:?}, store_f32_wide");
        assert_eq!(back, data, "backend {backend:?}, load_f32_wide");
    }
}

/// `mul_add` and `round_half_away` over float triples.
struct FloatJob {
    a: Vec<f32>,
    b: Vec<f32>,
    c: Vec<f32>,
}

impl U8Kernel for FloatJob {
    type Output = (Vec<u32>, Vec<i32>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        type F<V> = F32Of<V>;
        let lanes = F::<V>::LANES;
        let (mut fused, mut rounded) = (vec![0f32; self.a.len()], vec![0i32; self.a.len()]);
        for start in (0..self.a.len()).step_by(lanes) {
            let range = start..start + lanes;
            let a = F::<V>::load(&self.a[range.clone()]);
            let b = F::<V>::load(&self.b[range.clone()]);
            let c = F::<V>::load(&self.c[range.clone()]);
            a.mul_add(b, c).store(&mut fused[range.clone()]);
            a.round_half_away().store(&mut rounded[range]);
        }
        (fused.into_iter().map(f32::to_bits).collect(), rounded)
    }
}

#[test]
fn every_backend_fuses_mul_add_and_rounds_half_away_exactly() {
    let mut state = 0x1234_5678_u32;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let mut a = Vec::new();
    // Ties, near-ties, both signs and zeros.
    for k in -2000..2000 {
        a.push(k as f32 / 4.0);
    }
    a.extend([
        0.0,
        -0.0,
        0.499_999_97,
        -0.499_999_97,
        8_388_607.5,
        -8_388_607.5,
        8_388_608.0,
        16_777_217.0,
        1_073_741_824.0,
        2_147_483_520.0,
        -2_147_483_520.0,
        -2_147_483_648.0,
    ]);
    // Random magnitudes up to 2^31.
    while a.len() % 32 != 0 || a.len() < 8192 {
        let magnitude = f32::from_bits(next() % 0x4F00_0000);
        a.push(if next() % 2 == 0 {
            magnitude
        } else {
            -magnitude
        });
    }
    // `(1 + e)(1 - e) - 1` is exactly `-e^2` fused and 0 unfused.
    let e = f32::EPSILON * 16.0;
    let b: Vec<f32> = (0..a.len())
        .map(|i| match i % 3 {
            0 => 1.0 - e,
            1 => f32::from_bits(0x3F80_0000 + next() % 0x0080_0000),
            _ => -((next() % 1000) as f32) / 7.0,
        })
        .collect();
    let c: Vec<f32> = (0..a.len())
        .map(|i| {
            if i % 3 == 0 {
                -1.0
            } else {
                (next() % 5000) as f32 * 0.37
            }
        })
        .collect();
    a[0] = 1.0 + e;
    let want_fused: Vec<u32> = (0..a.len())
        .map(|i| a[i].mul_add(b[i], c[i]).to_bits())
        .collect();
    assert_ne!(want_fused[0], (a[0] * b[0] + c[0]).to_bits());
    let want_rounded: Vec<i32> = a.iter().map(|&x| x.round() as i32).collect();
    for (backend, (fused, rounded)) in each_backend_and_lane1(|| FloatJob {
        a: a.clone(),
        b: b.clone(),
        c: c.clone(),
    }) {
        assert_eq!(fused, want_fused, "backend {backend:?}, mul_add");
        assert_eq!(
            rounded, want_rounded,
            "backend {backend:?}, round_half_away"
        );
    }
}

/// Every gather, with indices spread over tables of many lengths.
struct GatherJob {
    idx: Vec<i32>,
    len: usize,
}

impl U8Kernel for GatherJob {
    type Output = (Vec<i32>, Vec<i32>, Vec<i32>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let (t32, t16, t8) = gather_tables(self.len);
        let lanes = <I32Of<V> as I32x>::LANES;
        let mut out = (
            vec![0; self.idx.len()],
            vec![0; self.idx.len()],
            vec![0; self.idx.len()],
        );
        for start in (0..self.idx.len()).step_by(lanes) {
            let range = start..start + lanes;
            let idx = I32Of::<V>::load(&self.idx[range.clone()]);
            I32Of::<V>::gather_u32(&t32, idx).store(&mut out.0[range.clone()]);
            I32Of::<V>::gather_u16(&t16, idx).store(&mut out.1[range.clone()]);
            I32Of::<V>::gather_u8(&t8, idx).store(&mut out.2[range]);
        }
        out
    }
}

fn gather_tables(len: usize) -> (Vec<u32>, Vec<u16>, Vec<u8>) {
    let t32 = (0..len as u32)
        .map(|v| v.wrapping_mul(2_654_435_761) | 0x8000_0001)
        .collect();
    let t16 = (0..len as u32).map(|v| (v * 40_503 + 7) as u16).collect();
    let t8 = (0..len as u32).map(|v| (v * 167 + 3) as u8).collect();
    (t32, t16, t8)
}

#[test]
fn every_backend_gathers_from_tables_of_every_length() {
    for len in [1, 2, 3, 4, 5, 17, 300, 70_000] {
        let mut idx: Vec<i32> = (0..64).map(|i| ((i * 7919) % len) as i32).collect();
        idx[..3].copy_from_slice(&[0, len as i32 - 1, (len as i32 - 2).max(0)]);
        let (t32, t16, t8) = gather_tables(len);
        let want = (
            idx.iter()
                .map(|&i| t32[i as usize] as i32)
                .collect::<Vec<_>>(),
            idx.iter()
                .map(|&i| i32::from(t16[i as usize]))
                .collect::<Vec<_>>(),
            idx.iter()
                .map(|&i| i32::from(t8[i as usize]))
                .collect::<Vec<_>>(),
        );
        for (backend, got) in each_backend_and_lane1(|| GatherJob {
            idx: idx.clone(),
            len,
        }) {
            assert_eq!(got, want, "backend {backend:?}, table length {len}");
        }
    }
}

/// `gather_pairs` of every step over one data buffer.
struct PairJob {
    data: Vec<u8>,
    offsets: Vec<i32>,
}

impl U8Kernel for PairJob {
    type Output = Vec<[i32; 8]>;
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = <I32Of<V> as I32x>::LANES;
        let mut out = vec![[0; 8]; self.offsets.len()];
        for start in (0..self.offsets.len()).step_by(lanes) {
            let offsets = I32Of::<V>::load(&self.offsets[start..]);
            let pairs = [
                I32Of::<V>::gather_pairs::<1>(&self.data, offsets),
                I32Of::<V>::gather_pairs::<2>(&self.data, offsets),
                I32Of::<V>::gather_pairs::<3>(&self.data, offsets),
                I32Of::<V>::gather_pairs::<4>(&self.data, offsets),
            ];
            for (step, [left, right]) in pairs.into_iter().enumerate() {
                let (mut l, mut r) = ([0i32; 8], [0i32; 8]);
                left.store(&mut l);
                right.store(&mut r);
                for lane in 0..lanes {
                    out[start + lane][2 * step] = l[lane];
                    out[start + lane][2 * step + 1] = r[lane];
                }
            }
        }
        out
    }
}

/// The words `gather_pairs` promises, read byte by byte.
fn expected_pair(data: &[u8], offset: i32, step: u32) -> [i32; 2] {
    let last = data.len() - 8;
    let offset = offset as u32 as usize;
    let start = offset.min(last);
    let back = (offset - start).min(8);
    let byte = |at: usize| {
        // The window's bytes after moving back; zeros past its end.
        let index = at + back;
        if index < 8 { data[start + index] } else { 0 }
    };
    let word = |first: usize| {
        i32::from_le_bytes([
            byte(first),
            byte(first + 1),
            byte(first + 2),
            byte(first + 3),
        ])
    };
    [word(0), word(step as usize)]
}

#[test]
fn every_backend_gathers_tap_pairs_inside_the_data() {
    for len in [8usize, 9, 15, 64, 1000] {
        let data: Vec<u8> = (0..len).map(|i| (i * 97 + 13) as u8).collect();
        // Every in-window offset, every offset of the last windows, ones
        // past the end, and wild ones (negative, huge).
        let mut offsets: Vec<i32> = (0..len as i32 + 12).collect();
        offsets.extend([-1, -8, i32::MIN, i32::MAX, 1 << 30]);
        while !offsets.len().is_multiple_of(8) {
            offsets.push(0);
        }
        let want: Vec<[i32; 8]> = offsets
            .iter()
            .map(|&offset| {
                let mut row = [0; 8];
                for step in 1..=4u32 {
                    let [l, r] = expected_pair(&data, offset, step);
                    row[2 * (step as usize - 1)] = l;
                    row[2 * (step as usize - 1) + 1] = r;
                }
                row
            })
            .collect();
        for (backend, got) in each_backend_and_lane1(|| PairJob {
            data: data.clone(),
            offsets: offsets.clone(),
        }) {
            assert_eq!(got, want, "backend {backend:?}, data length {len}");
        }
    }
}

/// `to_i32_bits` and `from_i32_bits` of one register of bytes.
struct BitsJob(Vec<u8>);

impl U8Kernel for BitsJob {
    type Output = (Vec<i32>, Vec<u8>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let bits = V::load(&self.0).to_i32_bits();
        let mut lanes = [0i32; 8];
        bits.store(&mut lanes);
        let mut bytes = [0u8; 32];
        V::from_i32_bits(bits.wrapping_add(I32Of::<V>::splat(0x0101_0101))).store(&mut bytes);
        (
            lanes[..<I32Of<V> as I32x>::LANES].to_vec(),
            bytes[..V::LANES].to_vec(),
        )
    }
}

#[test]
fn every_backend_casts_bytes_to_32_bit_lanes_and_back() {
    let data: Vec<u8> = (0..32u32).map(|i| (i * 53 + 250) as u8).collect();
    for (backend, (lanes, bytes)) in each_backend_and_lane1(|| BitsJob(data.clone())) {
        if lanes.len() == 1 && bytes.len() == 1 {
            // One lane: the byte zero-extends, and the low byte comes back.
            assert_eq!(lanes, [i32::from(data[0])], "backend {backend:?}");
            assert_eq!(bytes, [data[0].wrapping_add(1)], "backend {backend:?}");
            continue;
        }
        let want: Vec<i32> = data[..4 * lanes.len()]
            .chunks_exact(4)
            .map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        assert_eq!(lanes, want, "backend {backend:?}");
        let back: Vec<u8> = want
            .iter()
            .flat_map(|lane| lane.wrapping_add(0x0101_0101).to_le_bytes())
            .collect();
        assert_eq!(bytes, back, "backend {backend:?}");
    }
}

#[test]
fn gather_pairs_rejects_data_without_a_window() {
    let dispatched = std::panic::catch_unwind(|| {
        dispatch(PairJob {
            data: vec![1; 7],
            offsets: vec![0; 8],
        })
    });
    assert!(dispatched.is_err());
}

struct Le32Job {
    data: Vec<u8>,
    offsets: Vec<i32>,
}

impl U8Kernel for Le32Job {
    type Output = Vec<i32>;
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = <I32Of<V> as I32x>::LANES;
        let mut out = vec![0i32; self.offsets.len()];
        let mut i = 0;
        while i + lanes <= self.offsets.len() {
            let off = I32Of::<V>::load(&self.offsets[i..]);
            I32Of::<V>::gather_le32(&self.data, off).store(&mut out[i..]);
            i += lanes;
        }
        out
    }
}

#[test]
fn every_backend_matches_scalar_for_gather_le32() {
    for len in [4usize, 5, 7, 8, 17, 64] {
        let data: Vec<u8> = (0..len).map(|i| (i * 37 + 13) as u8).collect();
        let last = (len - 4) as u32;
        let offsets = vec![
            0,
            1,
            2,
            last as i32,
            len as i32,
            len as i32 + 100,
            -1,
            i32::MIN,
        ];
        let want: Vec<i32> = offsets
            .iter()
            .map(|&off| {
                let start = (off as u32).min(last) as usize;
                i32::from_le_bytes(data[start..start + 4].try_into().unwrap())
            })
            .collect();
        for (backend, got) in each_backend_and_lane1(|| Le32Job {
            data: data.clone(),
            offsets: offsets.clone(),
        }) {
            assert_eq!(got, want, "gather_le32 backend {backend:?}, len {len}");
        }
    }
    let panicked = std::panic::catch_unwind(|| {
        dispatch(Le32Job {
            data: vec![1; 3],
            offsets: vec![0; 8],
        })
    });
    assert!(panicked.is_err());
}

struct StoreU8ClampedJob(Vec<i32>);

impl U8Kernel for StoreU8ClampedJob {
    type Output = Vec<u8>;
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = <I32Of<V> as I32x>::LANES;
        let mut out = vec![0u8; self.0.len()];
        let mut i = 0;
        while i + lanes <= self.0.len() {
            I32Of::<V>::load(&self.0[i..]).store_u8_clamped(&mut out[i..i + lanes]);
            i += lanes;
        }
        out
    }
}

#[test]
fn every_backend_matches_scalar_for_store_u8_clamped() {
    let inputs = vec![
        i32::MIN,
        -65_536,
        -1,
        0,
        1,
        127,
        128,
        255,
        256,
        65_535,
        65_536,
        i32::MAX,
        42,
        -42,
        254,
        300,
    ];
    let want: Vec<u8> = inputs.iter().map(|&v| v.clamp(0, 255) as u8).collect();
    for (backend, got) in each_backend_and_lane1(|| StoreU8ClampedJob(inputs.clone())) {
        assert_eq!(got, want, "store_u8_clamped backend {backend:?}");
    }
}

#[test]
fn gathers_reject_indices_outside_the_table() {
    for bad in [-1, 300, i32::MIN] {
        let mut idx = vec![5; 32];
        idx[9] = bad;
        let dispatched = std::panic::catch_unwind(|| {
            dispatch(GatherJob {
                idx: idx.clone(),
                len: 300,
            })
        });
        assert!(dispatched.is_err(), "dispatched gather accepted {bad}");
        let tail = std::panic::catch_unwind(|| {
            GatherJob {
                idx: idx.clone(),
                len: 300,
            }
            .run::<Lane1>()
        });
        assert!(tail.is_err(), "one-lane gather accepted {bad}");
    }
}

/// `reverse_triples` over whole blocks of `3 * LANES` bytes.
struct ReverseTriplesJob(Vec<u8>);

impl U8Kernel for ReverseTriplesJob {
    type Output = (usize, Vec<u8>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = V::LANES;
        let mut out = vec![0; self.0.len()];
        for (src, dst) in self
            .0
            .chunks_exact(3 * lanes)
            .zip(out.chunks_exact_mut(3 * lanes))
        {
            let block = [
                V::load(src),
                V::load(&src[lanes..]),
                V::load(&src[2 * lanes..]),
            ];
            let [r0, r1, r2] = V::reverse_triples(block);
            r0.store(dst);
            r1.store(&mut dst[lanes..]);
            r2.store(&mut dst[2 * lanes..]);
        }
        (lanes, out)
    }
}

#[test]
fn every_backend_reverses_three_byte_pixels() {
    let data = noise(96 * 5, 31);
    for (backend, (lanes, got)) in each_backend_and_lane1(|| ReverseTriplesJob(data.clone())) {
        let want: Vec<u8> = data
            .chunks_exact(3 * lanes)
            .flat_map(|block| block.chunks_exact(3).rev().flatten().copied())
            .collect();
        assert_eq!(got, want, "backend {backend:?}, {lanes} lanes");
    }
}

/// `zip_quads` and `unzip_quads` over consecutive register pairs, and the
/// round trip through both.
struct QuadsJob(Vec<u8>);

impl U8Kernel for QuadsJob {
    type Output = (usize, Vec<u8>, Vec<u8>, Vec<u8>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = V::LANES;
        let mut zipped = vec![0; self.0.len()];
        let mut unzipped = vec![0; self.0.len()];
        let mut round_trip = vec![0; self.0.len()];
        for (((src, zip), unzip), back) in self
            .0
            .chunks_exact(2 * lanes)
            .zip(zipped.chunks_exact_mut(2 * lanes))
            .zip(unzipped.chunks_exact_mut(2 * lanes))
            .zip(round_trip.chunks_exact_mut(2 * lanes))
        {
            let (a, b) = (V::load(src), V::load(&src[lanes..]));
            let [low, high] = V::zip_quads(a, b);
            low.store(zip);
            high.store(&mut zip[lanes..]);
            let [even, odd] = V::unzip_quads(a, b);
            even.store(unzip);
            odd.store(&mut unzip[lanes..]);
            let [a, b] = V::unzip_quads(low, high);
            a.store(back);
            b.store(&mut back[lanes..]);
        }
        (lanes, zipped, unzipped, round_trip)
    }
}

#[test]
fn every_backend_zips_and_unzips_four_byte_groups() {
    let data = noise(64 * 6, 17);
    for (backend, (lanes, zipped, unzipped, round_trip)) in
        each_backend_and_lane1(|| QuadsJob(data.clone()))
    {
        let (mut want_zip, mut want_unzip) = (Vec::new(), Vec::new());
        for pair in data.chunks_exact(2 * lanes) {
            if lanes < 4 {
                want_zip.extend_from_slice(pair);
                want_unzip.extend_from_slice(pair);
                continue;
            }
            let (a, b) = pair.split_at(lanes);
            for (a, b) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
                want_zip.extend_from_slice(a);
                want_zip.extend_from_slice(b);
            }
            let groups: Vec<&[u8]> = pair.chunks_exact(4).collect();
            want_unzip.extend(groups.iter().step_by(2).flat_map(|group| group.iter()));
            want_unzip.extend(
                groups
                    .iter()
                    .skip(1)
                    .step_by(2)
                    .flat_map(|group| group.iter()),
            );
        }
        assert_eq!(zipped, want_zip, "backend {backend:?}, zip_quads");
        assert_eq!(unzipped, want_unzip, "backend {backend:?}, unzip_quads");
        assert_eq!(round_trip, data, "backend {backend:?}, round trip");
    }
}

/// `transpose` and `transpose_quads` of whole tiles, and of tiles whose
/// spare rows (past `LANES` or `LANES / 4`) must come back untouched.
struct TransposeJob(Vec<u8>);

impl U8Kernel for TransposeJob {
    type Output = (usize, Vec<u8>, Vec<u8>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = V::LANES;
        let mut bytes = vec![0; self.0.len()];
        let mut quads = vec![0; self.0.len()];
        let tile = MAX_LANES * lanes;
        for ((src, bytes), quads) in self
            .0
            .chunks_exact(tile)
            .zip(bytes.chunks_exact_mut(tile))
            .zip(quads.chunks_exact_mut(tile))
        {
            let mut rows = [V::splat(0); MAX_LANES];
            for (row, src) in rows.iter_mut().zip(src.chunks_exact(lanes)) {
                *row = V::load(src);
            }
            let mut quad_rows = [V::splat(0); MAX_LANES / 4];
            quad_rows.copy_from_slice(&rows[..MAX_LANES / 4]);
            V::transpose(&mut rows);
            V::transpose_quads(&mut quad_rows);
            for (row, dst) in rows.iter().zip(bytes.chunks_exact_mut(lanes)) {
                row.store(dst);
            }
            for (row, dst) in quad_rows.iter().zip(quads.chunks_exact_mut(lanes)) {
                row.store(dst);
            }
        }
        (lanes, bytes, quads)
    }
}

#[test]
fn every_backend_transposes_byte_and_quad_tiles() {
    let data = noise(MAX_LANES * MAX_LANES * 3, 23);
    for (backend, (lanes, bytes, quads)) in each_backend_and_lane1(|| TransposeJob(data.clone())) {
        let tile = MAX_LANES * lanes;
        let side = lanes / 4;
        let (mut want_bytes, mut want_quads) = (Vec::new(), Vec::new());
        for src in data.chunks_exact(tile) {
            let at = |row: usize, lane: usize| src[row * lanes + lane];
            for row in 0..MAX_LANES {
                for lane in 0..lanes {
                    want_bytes.push(if row < lanes {
                        at(lane, row)
                    } else {
                        at(row, lane)
                    });
                }
            }
            for row in 0..MAX_LANES / 4 {
                for lane in 0..lanes {
                    want_quads.push(if row < side {
                        at(lane / 4, 4 * row + lane % 4)
                    } else {
                        at(row, lane)
                    });
                }
            }
            want_quads.resize(want_bytes.len(), 0);
        }
        assert_eq!(
            bytes, want_bytes,
            "backend {backend:?}, {lanes} lanes, transpose"
        );
        assert_eq!(
            quads, want_quads,
            "backend {backend:?}, {lanes} lanes, transpose_quads"
        );
    }
}

/// `transpose_tile` between padded buffers, rows walked down and up.
struct TransposeTileJob(Vec<u8>);

/// Bytes between tile rows in [`TransposeTileJob`] buffers.
const TILE_STRIDE: usize = MAX_LANES + 7;

/// The four pairings of tile rows walked down and up, for `lanes` rows.
fn tile_layouts(lanes: usize) -> [(TileRows, TileRows); 4] {
    let down = TileRows {
        first: 3,
        step: TILE_STRIDE as isize,
    };
    let up = TileRows {
        first: (lanes - 1) * TILE_STRIDE + 5,
        step: -(TILE_STRIDE as isize),
    };
    [(down, down), (up, down), (down, up), (up, up)]
}

impl U8Kernel for TransposeTileJob {
    type Output = (usize, Vec<Vec<u8>>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let mut outputs = Vec::new();
        for (src_rows, dst_rows) in tile_layouts(V::LANES) {
            let mut dst = vec![0xa5; self.0.len()];
            V::transpose_tile(&self.0, src_rows, &mut dst, dst_rows);
            outputs.push(dst);
        }
        (V::LANES, outputs)
    }
}

#[test]
fn every_backend_transposes_tiles_between_buffers() {
    let data = noise(MAX_LANES * TILE_STRIDE + 8, 29);
    let at = |rows: TileRows, row: usize| rows.first.wrapping_add_signed(row as isize * rows.step);
    for (backend, (lanes, outputs)) in each_backend_and_lane1(|| TransposeTileJob(data.clone())) {
        for ((src_rows, dst_rows), got) in tile_layouts(lanes).into_iter().zip(&outputs) {
            let mut want = vec![0xa5; data.len()];
            for row in 0..lanes {
                for lane in 0..lanes {
                    want[at(dst_rows, row) + lane] = data[at(src_rows, lane) + row];
                }
            }
            assert_eq!(got, &want, "backend {backend:?}, {lanes} lanes");
        }
    }
}

#[test]
#[should_panic(expected = "tile rows leave the buffer")]
fn tile_rows_past_the_buffer_panic() {
    struct Past;
    impl U8Kernel for Past {
        type Output = ();
        fn run<V: U8x>(self) {
            let src = vec![0; V::LANES * V::LANES];
            let mut dst = vec![0; V::LANES * V::LANES];
            let rows = TileRows {
                first: 1,
                step: V::LANES as isize,
            };
            let fits = TileRows {
                first: 0,
                step: V::LANES as isize,
            };
            V::transpose_tile(&src, rows, &mut dst, fits);
        }
    }
    dispatch(Past);
}

/// `I32x::load_bytes` and `store_bytes` over a row of packed words.
struct WordBytesJob(Vec<u8>);

impl U8Kernel for WordBytesJob {
    type Output = (usize, Vec<i32>, Vec<u8>);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = I32Of::<V>::LANES;
        let mut words = vec![0; self.0.len() / 4];
        let mut bytes = vec![0xa5; self.0.len()];
        for ((src, words), bytes) in self
            .0
            .chunks_exact(4 * lanes)
            .zip(words.chunks_exact_mut(lanes))
            .zip(bytes.chunks_exact_mut(4 * lanes))
        {
            let loaded = I32Of::<V>::load_bytes(src);
            loaded.store(words);
            loaded.store_bytes(bytes);
        }
        (lanes, words, bytes)
    }
}

#[test]
fn every_backend_casts_words_to_and_from_bytes() {
    let data = noise(4 * 8 * 9, 31);
    let want: Vec<i32> = data
        .chunks_exact(4)
        .map(|bytes| i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        .collect();
    for (backend, (lanes, words, bytes)) in each_backend_and_lane1(|| WordBytesJob(data.clone())) {
        assert_eq!(
            words, want,
            "backend {backend:?}, {lanes} lanes, load_bytes"
        );
        assert_eq!(
            bytes, data,
            "backend {backend:?}, {lanes} lanes, store_bytes"
        );
    }
}

/// `concat_shift::<K>` and `concat_shift_back::<K>` of consecutive
/// registers, for every listed `K` the register holds; the list crosses
/// both 128-bit halves of AVX2.
struct ConcatShiftJob(Vec<u8>);

const SHIFTS: [usize; 18] = [
    0, 1, 2, 3, 4, 5, 7, 8, 9, 12, 15, 16, 17, 20, 24, 29, 31, 32,
];

/// Per `K`: `(K, forward, back)` over each register pair.
type Shifted = Vec<(usize, Vec<u8>, Vec<u8>)>;

#[inline(always)]
fn concat_shifts<V: U8x, const K: usize>(src: &[u8], out: &mut Shifted) {
    let lanes = V::LANES;
    if K > lanes {
        return;
    }
    let registers = src.len() / (2 * lanes);
    let (mut forward, mut back) = (vec![0; registers * lanes], vec![0; registers * lanes]);
    for ((pair, forward), back) in src
        .chunks_exact(2 * lanes)
        .zip(forward.chunks_exact_mut(lanes))
        .zip(back.chunks_exact_mut(lanes))
    {
        let (a, b) = (V::load(pair), V::load(&pair[lanes..]));
        V::concat_shift::<K>(a, b).store(forward);
        V::concat_shift_back::<K>(a, b).store(back);
    }
    out.push((K, forward, back));
}

impl U8Kernel for ConcatShiftJob {
    type Output = (usize, Shifted);
    #[inline(always)]
    fn run<V: U8x>(self) -> Self::Output {
        let mut out = Vec::new();
        macro_rules! each {
            ($($k:literal)*) => { $(concat_shifts::<V, $k>(&self.0, &mut out);)* };
        }
        each!(0 1 2 3 4 5 7 8 9 12 15 16 17 20 24 29 31 32);
        (V::LANES, out)
    }
}

#[test]
fn every_backend_shifts_register_pairs_by_whole_lanes() {
    let data = noise(64 * 4, 5);
    for (backend, (lanes, shifts)) in each_backend_and_lane1(|| ConcatShiftJob(data.clone())) {
        let ks: Vec<usize> = SHIFTS.into_iter().filter(|&k| k <= lanes).collect();
        assert_eq!(
            shifts.iter().map(|shift| shift.0).collect::<Vec<_>>(),
            ks,
            "backend {backend:?}"
        );
        for (k, forward, back) in shifts {
            let pairs = data.chunks_exact(2 * lanes);
            let want: Vec<u8> = pairs
                .clone()
                .flat_map(|pair| pair[k..k + lanes].to_vec())
                .collect();
            let want_back: Vec<u8> = pairs
                .flat_map(|pair| pair[lanes - k..2 * lanes - k].to_vec())
                .collect();
            assert_eq!(forward, want, "backend {backend:?}, concat_shift::<{k}>");
            assert_eq!(
                back, want_back,
                "backend {backend:?}, concat_shift_back::<{k}>"
            );
        }
    }
}

#[test]
#[should_panic(expected = "concat shift past the register")]
fn concat_shift_rejects_shifts_past_the_register() {
    let _ = Lane1::concat_shift::<2>(Lane1(1), Lane1(2));
}

#[test]
fn every_backend_popcounts_packs_masks_and_stores_u16() {
    struct PackPopJob {
        bytes: Vec<u8>,
        masks: [Vec<u8>; 8],
    }
    impl U8Kernel for PackPopJob {
        type Output = (Vec<u8>, Vec<u8>, Vec<u16>);
        #[inline(always)]
        fn run<V: U8x>(self) -> Self::Output {
            let lanes = V::LANES;
            let len = self.bytes.len();
            let mut pop = vec![0u8; len];
            let mut packed = vec![0u8; len];
            let mut wide = vec![0u16; len];
            let mut i = 0;
            while i + lanes <= len {
                let v = V::load(&self.bytes[i..]);
                v.popcount().store(&mut pop[i..]);
                let m = core::array::from_fn(|k| V::load(&self.masks[k][i..]));
                let p = V::pack_mask_bits(m);
                p.store(&mut packed[i..]);
                v.store_u16(&mut wide[i..]);
                i += lanes;
            }
            (pop, packed, wide)
        }
    }
    let bytes: Vec<u8> = (0..256).map(|i| i as u8).collect();
    let masks: [Vec<u8>; 8] = core::array::from_fn(|k| {
        (0..256)
            .map(|i| {
                if ((i >> (7 - k)) & 1) != 0 {
                    0xFF
                } else {
                    0x00
                }
            })
            .collect()
    });
    let expected_pop: Vec<u8> = bytes.iter().map(|&b| b.count_ones() as u8).collect();
    let expected_wide: Vec<u16> = bytes.iter().map(|&b| u16::from(b)).collect();
    for (backend, (pop, packed, wide)) in for_each_backend(|| PackPopJob {
        bytes: bytes.clone(),
        masks: masks.clone(),
    }) {
        assert_eq!(pop, expected_pop, "popcount on {backend:?}");
        assert_eq!(packed, bytes, "pack_mask_bits on {backend:?}");
        assert_eq!(wide, expected_wide, "store_u16 on {backend:?}");
    }
}

/// Every comparison above: the vector layer's check on the backend the
/// test's process runs. Builds without a native backend have no conform test.
#[allow(dead_code, reason = "only the native backends' conform tests call it")]
fn vector_layer_checks() -> [fn(); 27] {
    [
        every_backend_matches_the_scalar_reference_for_every_operation,
        dispatch_reports_the_backend_that_ran,
        every_backend_matches_the_scalar_reference_through_the_integer_tower,
        every_backend_splits_and_merges_packed_channels,
        every_backend_matches_the_scalar_reference_for_masks_and_select,
        every_backend_reverses_lanes,
        every_backend_loads_and_stores_widened_lanes_in_order,
        every_backend_matches_the_scalar_reference_for_f32_lanes,
        every_backend_matches_the_scalar_reference_for_byte_primitives,
        every_backend_matches_the_scalar_reference_for_16_bit_multiplies,
        every_backend_reverses_four_byte_groups,
        every_backend_looks_every_byte_up_in_a_256_entry_table,
        every_backend_splits_merges_and_pairs_bytes_exactly,
        every_backend_shifts_16_bit_lanes_logically,
        every_backend_finds_the_first_non_zero_lane,
        every_backend_loads_and_stores_widened_floats_in_order,
        every_backend_fuses_mul_add_and_rounds_half_away_exactly,
        every_backend_gathers_from_tables_of_every_length,
        every_backend_gathers_tap_pairs_inside_the_data,
        every_backend_casts_bytes_to_32_bit_lanes_and_back,
        every_backend_reverses_three_byte_pixels,
        every_backend_zips_and_unzips_four_byte_groups,
        every_backend_transposes_byte_and_quad_tiles,
        every_backend_transposes_tiles_between_buffers,
        every_backend_casts_words_to_and_from_bytes,
        every_backend_shifts_register_pairs_by_whole_lanes,
        every_backend_popcounts_packs_masks_and_stores_u16,
    ]
}

#[allow(dead_code, reason = "only the native backends' conform tests call it")]
fn run_vector_layer_checks() {
    for check in vector_layer_checks() {
        check();
    }
}

/// Conformance evidence for the x86 lanes (SSE2 and AVX2, each recorded when
/// the CPU runs it), the NEON lanes (aarch64 and armv7) and the vector layer.
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[test]
fn x86_lanes_match_the_scalar_arrays() {
    crate::accel::conform_all(
        &[
            ("eidos.frame.vector_layer", daedalus_accel::Backend::X86Sse2),
            ("eidos.frame.vector_layer", daedalus_accel::Backend::X86Avx2),
        ],
        run_vector_layer_checks,
    );
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_lanes_match_the_scalar_arrays() {
    crate::accel::conform(
        "eidos.frame.vector_layer",
        daedalus_accel::Backend::Neon64,
        run_vector_layer_checks,
    );
}

#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
#[test]
fn armv7_lanes_match_the_scalar_arrays() {
    crate::accel::conform(
        "eidos.frame.vector_layer",
        daedalus_accel::Backend::Neon32,
        run_vector_layer_checks,
    );
}

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[test]
fn rvv_lanes_match_the_scalar_arrays() {
    crate::accel::conform(
        "eidos.frame.vector_layer",
        daedalus_accel::Backend::Rvv,
        run_vector_layer_checks,
    );
}
