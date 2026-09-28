use crate::vector::{Lane1, Map2, U8Kernel, U8x, dispatch, for_each_backend, map2_lanes};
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
    fn run<V: U8x>(self) -> Self::Output {
        (0..OPS)
            .map(|op| {
                let mut dst = vec![0; self.lhs.len()];
                map2_lanes::<V, AllOps>(AllOps(op), &self.lhs, &self.rhs, &mut dst);
                dst
            })
            .collect()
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
    } else if cfg!(feature = "simd") {
        assert_eq!(backend, CvBackendKind::PortableSimd);
    } else {
        assert_eq!(backend, CvBackendKind::ScalarSpecialized);
    }
    assert_eq!(AllOps(9).apply(Lane1(3), Lane1(10)), Lane1(7));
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

impl Map2 for TowerOp {
    fn apply<V: U8x>(self, a: V, b: V) -> V {
        let [a0, a1] = a.widen();
        let [b0, b1] = b.widen();
        let each16 = |f: &dyn Fn(V::I16, V::I16) -> V::I16| V::narrow_sat([f(a0, b0), f(a1, b1)]);
        let each32 = |f: &dyn Fn(I32Of<V>, I32Of<V>) -> I32Of<V>| {
            let halves = [(a0, b0), (a1, b1)].map(|(x, y)| {
                let [x0, x1] = x.widen();
                let [y0, y1] = y.widen();
                <V::I16 as I16x>::narrow_sat([f(x0, y0), f(x1, y1)])
            });
            V::narrow_sat(halves)
        };
        let bias16 = V::I16::splat(128);
        match self.0 {
            0 => each16(&|x, y| x.wrapping_add(y)),
            1 => each16(&|x, y| x.wrapping_sub(y)),
            2 => each16(&|x, y| {
                x.wrapping_sub(bias16)
                    .wrapping_mul(y.wrapping_sub(bias16))
                    .shr::<7>()
                    .wrapping_add(bias16)
            }),
            3 => each16(&|x, y| x.min(y).shl::<1>()),
            4 => each32(&|x, y| {
                x.wrapping_mul(I32Of::<V>::splat(19_595))
                    .wrapping_add(y.wrapping_mul(I32Of::<V>::splat(38_470)))
                    .wrapping_add(I32Of::<V>::splat(32_768))
                    .shr::<16>()
            }),
            5 => each32(&|x, y| {
                let bias = I32Of::<V>::splat(128);
                x.wrapping_sub(bias)
                    .wrapping_mul(y.wrapping_sub(bias))
                    .wrapping_mul(I32Of::<V>::splat(-7))
                    .shr::<8>()
                    .wrapping_add(bias)
            }),
            _ => each32(&|x, y| {
                x.wrapping_sub(y)
                    .max(I32Of::<V>::splat(-40))
                    .min(I32Of::<V>::splat(40))
                    .wrapping_add(I32Of::<V>::splat(128))
            }),
        }
    }
}

struct TowerJob {
    lhs: Vec<u8>,
    rhs: Vec<u8>,
}

impl U8Kernel for TowerJob {
    type Output = Vec<Vec<u8>>;
    fn run<V: U8x>(self) -> Self::Output {
        (0..TOWER_OPS)
            .map(|op| {
                let mut dst = vec![0; self.lhs.len()];
                map2_lanes::<V, TowerOp>(TowerOp(op), &self.lhs, &self.rhs, &mut dst);
                dst
            })
            .collect()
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
            _ => {
                let halves = [(a0, b0), (a1, b1)].map(|(x, y)| {
                    let [x0, x1] = x.widen();
                    let [y0, y1] = y.widen();
                    let pick = |x: I32Of<V>, y: I32Of<V>| {
                        let shifted = x.wrapping_sub(I32Of::<V>::splat(100));
                        // The trailing and/or/xor are identities that exercise those ops.
                        I32Of::<V>::select(shifted.gt_mask(y), shifted, y)
                            .and(I32Of::<V>::all_ones())
                            .or(I32Of::<V>::splat(0))
                            .xor(I32Of::<V>::splat(0))
                    };
                    <V::I16 as I16x>::narrow_sat([pick(x0, y0), pick(x1, y1)])
                });
                V::narrow_sat(halves)
            }
        }
    }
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
    fn run<V: U8x>(self) -> Self::Output {
        (0..4)
            .map(|op| {
                let mut dst = vec![0; self.lhs.len()];
                map2_lanes::<V, MaskOp>(MaskOp(op), &self.lhs, &self.rhs, &mut dst);
                dst
            })
            .collect()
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
                halves.map(<V::I16 as I16x>::widen),
                &mut i32_out[range.clone()],
            );
            V::narrow_sat(V::load_i16_wide(&wide16[range.clone()]))
                .store(&mut i16_back[range.clone()]);
            let quarters = V::load_i32_wide(&wide32[range.clone()]);
            V::narrow_sat(quarters.map(<V::I16 as I16x>::narrow_sat)).store(&mut i32_back[range]);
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

const F32_OPS: usize = 14;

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
    ]
}

struct F32Job {
    lhs: Vec<f32>,
    rhs: Vec<f32>,
}

impl F32Job {
    fn op<F: F32x>(op: usize, a: F, b: F) -> ([u32; 8], usize) {
        let mut bits = [0u32; 8];
        let lanes = F::LANES;
        let mut floats = [0f32; 8];
        let mut ints = [0i32; 8];
        let float = |value: F, floats: &mut [f32; 8], bits: &mut [u32; 8]| {
            value.store(floats);
            for (bit, float) in bits.iter_mut().zip(floats.iter()) {
                *bit = float.to_bits();
            }
        };
        let int = |value: F::I32, ints: &mut [i32; 8], bits: &mut [u32; 8]| {
            value.store(ints);
            for (bit, int) in bits.iter_mut().zip(ints.iter()) {
                *bit = *int as u32;
            }
        };
        match op {
            0 => float(a.add(b), &mut floats, &mut bits),
            1 => float(a.sub(b), &mut floats, &mut bits),
            2 => float(a.mul(b), &mut floats, &mut bits),
            3 => float(a.div(b), &mut floats, &mut bits),
            4 => float(a.abs().sqrt(), &mut floats, &mut bits),
            5 => float(a.min(b), &mut floats, &mut bits),
            6 => float(a.max(b), &mut floats, &mut bits),
            7 => float(a.abs(), &mut floats, &mut bits),
            8 => int(a.eq_mask(b), &mut ints, &mut bits),
            9 => int(a.gt_mask(b), &mut ints, &mut bits),
            10 => int(a.ge_mask(b), &mut ints, &mut bits),
            11 => float(
                F::select(a.gt_mask(b), a, b.mul(F::splat(0.5))),
                &mut floats,
                &mut bits,
            ),
            12 => int(a.to_i32_trunc(), &mut ints, &mut bits),
            _ => float(
                a.to_i32_trunc().to_f32().add(F::splat(0.25)),
                &mut floats,
                &mut bits,
            ),
        }
        (bits, lanes)
    }
}

impl U8Kernel for F32Job {
    type Output = Vec<Vec<u32>>;
    fn run<V: U8x>(self) -> Self::Output {
        let lanes = F32Of::<V>::LANES;
        (0..F32_OPS)
            .map(|op| {
                self.lhs
                    .chunks_exact(lanes)
                    .zip(self.rhs.chunks_exact(lanes))
                    .flat_map(|(a, b)| {
                        let (bits, lanes) =
                            F32Job::op(op, F32Of::<V>::load(a), F32Of::<V>::load(b));
                        bits.into_iter().take(lanes)
                    })
                    .collect()
            })
            .collect()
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
