//! Micro-benchmarks for the vector layer's channel moves, pair sums and
//! gathers against the portable forms they replace, on every backend:
//!
//! `cargo test --release -p eidos-frame --features <f> --lib vector_bench -- --ignored --nocapture`

use std::hint::black_box;
use std::time::Instant;

use crate::vector::{
    I16x, I32Of, I32x, U8Kernel, U8x, for_each_backend, merge_channels, split_channels, unzip4,
    zip4,
};

/// One 1080p row.
const PIXELS: usize = 1920;
const REPS: usize = 4000;
const ROUNDS: usize = 9;

/// Best time per repetition of `$body`, in nanoseconds. A macro rather than
/// a closure so the body stays inside the backend's dispatch entry.
macro_rules! time {
    ($body:expr) => {{
        let mut best = f64::MAX;
        for _ in 0..ROUNDS {
            let start = Instant::now();
            for _ in 0..REPS {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as f64 / REPS as f64);
        }
        best
    }};
}

#[inline(always)]
fn split2_native<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(2 * V::LANES)
        .zip(dst.chunks_exact_mut(V::LANES))
    {
        let [a, b] = V::load2(src);
        a.max(b).store(dst);
    }
}

#[inline(always)]
fn split2_pixels<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(2 * V::LANES)
        .zip(dst.chunks_exact_mut(V::LANES))
    {
        let [a, b] = split_channels::<V, 2>(src);
        a.max(b).store(dst);
    }
}

#[inline(always)]
fn split3_native<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(3 * V::LANES)
        .zip(dst.chunks_exact_mut(V::LANES))
    {
        let [a, b, c] = V::load3(src);
        a.max(b).max(c).store(dst);
    }
}

#[inline(always)]
fn split3_pixels<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(3 * V::LANES)
        .zip(dst.chunks_exact_mut(V::LANES))
    {
        let [a, b, c] = split_channels::<V, 3>(src);
        a.max(b).max(c).store(dst);
    }
}

#[inline(always)]
fn split4_native<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(4 * V::LANES)
        .zip(dst.chunks_exact_mut(V::LANES))
    {
        let [a, b, c, d] = V::load4(src);
        a.max(b).max(c.max(d)).store(dst);
    }
}

#[inline(always)]
fn split4_pixels<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(4 * V::LANES)
        .zip(dst.chunks_exact_mut(V::LANES))
    {
        let [a, b, c, d] = split_channels::<V, 4>(src);
        a.max(b).max(c.max(d)).store(dst);
    }
}

#[inline(always)]
fn merge2_native<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(V::LANES)
        .zip(dst.chunks_exact_mut(2 * V::LANES))
    {
        let a = V::load(src);
        V::store2([a, a.not()], dst);
    }
}

#[inline(always)]
fn merge2_pixels<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(V::LANES)
        .zip(dst.chunks_exact_mut(2 * V::LANES))
    {
        let a = V::load(src);
        merge_channels([a, a.not()], dst);
    }
}

#[inline(always)]
fn merge3_native<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(V::LANES)
        .zip(dst.chunks_exact_mut(3 * V::LANES))
    {
        let a = V::load(src);
        V::store3([a, a.not(), a.xor(V::splat(0x5A))], dst);
    }
}

#[inline(always)]
fn merge3_pixels<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(V::LANES)
        .zip(dst.chunks_exact_mut(3 * V::LANES))
    {
        let a = V::load(src);
        merge_channels([a, a.not(), a.xor(V::splat(0x5A))], dst);
    }
}

#[inline(always)]
fn merge4_native<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(V::LANES)
        .zip(dst.chunks_exact_mut(4 * V::LANES))
    {
        let a = V::load(src);
        V::store4([a, a.not(), a.xor(V::splat(0x5A)), a.max(V::splat(7))], dst);
    }
}

#[inline(always)]
fn split4_unzip<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(4 * V::LANES)
        .zip(dst.chunks_exact_mut(V::LANES))
    {
        let [a, b, c, d] = unzip4::<V>(src);
        a.max(b).max(c.max(d)).store(dst);
    }
}

#[inline(always)]
fn merge4_zip<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(V::LANES)
        .zip(dst.chunks_exact_mut(4 * V::LANES))
    {
        let a = V::load(src);
        zip4([a, a.not(), a.xor(V::splat(0x5A)), a.max(V::splat(7))], dst);
    }
}

#[inline(always)]
fn merge4_pixels<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(V::LANES)
        .zip(dst.chunks_exact_mut(4 * V::LANES))
    {
        let a = V::load(src);
        merge_channels([a, a.not(), a.xor(V::splat(0x5A)), a.max(V::splat(7))], dst);
    }
}

/// Halves a row by averaging pairs, through `pair_sums`.
#[inline(always)]
fn halve_pair_sums<V: U8x>(src: &[u8], dst: &mut [u8]) {
    let one = V::I16::splat(1);
    for (src, dst) in src
        .chunks_exact(2 * V::LANES)
        .zip(dst.chunks_exact_mut(V::LANES))
    {
        let [low, high] = V::load(src).pair_sums(V::load(&src[V::LANES..]));
        V::narrow_sat([
            low.wrapping_add(one).shr::<1>(),
            high.wrapping_add(one).shr::<1>(),
        ])
        .store(dst);
    }
}

/// The same through `load2` and two widenings.
#[inline(always)]
fn halve_load2<V: U8x>(src: &[u8], dst: &mut [u8]) {
    let one = V::I16::splat(1);
    for (src, dst) in src
        .chunks_exact(2 * V::LANES)
        .zip(dst.chunks_exact_mut(V::LANES))
    {
        let [even, odd] = V::load2(src);
        let ([e0, e1], [o0, o1]) = (even.widen(), odd.widen());
        V::narrow_sat([
            e0.wrapping_add(o0).wrapping_add(one).shr::<1>(),
            e1.wrapping_add(o1).wrapping_add(one).shr::<1>(),
        ])
        .store(dst);
    }
}

/// A scalar-index loop over the lanes: the portable gather.
#[inline(always)]
fn scalar_gather<V: U8x>(table: &[u32], idx: I32Of<V>) -> I32Of<V> {
    let mut lanes = [0i32; 8];
    idx.store(&mut lanes);
    for lane in &mut lanes[..<I32Of<V> as I32x>::LANES] {
        *lane = table[usize::try_from(*lane).unwrap_or(usize::MAX)] as i32;
    }
    <I32Of<V> as I32x>::load(&lanes)
}

#[inline(always)]
fn scalar_gather_u8<V: U8x>(table: &[u8], idx: I32Of<V>) -> I32Of<V> {
    let mut lanes = [0i32; 8];
    idx.store(&mut lanes);
    for lane in &mut lanes[..<I32Of<V> as I32x>::LANES] {
        *lane = i32::from(table[usize::try_from(*lane).unwrap_or(usize::MAX)]);
    }
    <I32Of<V> as I32x>::load(&lanes)
}

#[inline(always)]
fn scalar_gather_u16<V: U8x>(table: &[u16], idx: I32Of<V>) -> I32Of<V> {
    let mut lanes = [0i32; 8];
    idx.store(&mut lanes);
    for lane in &mut lanes[..<I32Of<V> as I32x>::LANES] {
        *lane = i32::from(table[usize::try_from(*lane).unwrap_or(usize::MAX)]);
    }
    <I32Of<V> as I32x>::load(&lanes)
}

/// Gathers one `u32` per index into `dst`.
#[inline(always)]
fn gather32<V: U8x, const NATIVE: bool>(table: &[u32], idx: &[i32], dst: &mut [i32]) {
    let lanes = <I32Of<V> as I32x>::LANES;
    for (idx, dst) in idx.chunks_exact(lanes).zip(dst.chunks_exact_mut(lanes)) {
        let idx = <I32Of<V> as I32x>::load(idx);
        let got = if NATIVE {
            <I32Of<V> as I32x>::gather_u32(table, idx)
        } else {
            scalar_gather::<V>(table, idx)
        };
        got.store(dst);
    }
}

#[inline(always)]
fn gather16<V: U8x, const NATIVE: bool>(table: &[u16], idx: &[i32], dst: &mut [i32]) {
    let lanes = <I32Of<V> as I32x>::LANES;
    for (idx, dst) in idx.chunks_exact(lanes).zip(dst.chunks_exact_mut(lanes)) {
        let idx = <I32Of<V> as I32x>::load(idx);
        let got = if NATIVE {
            <I32Of<V> as I32x>::gather_u16(table, idx)
        } else {
            scalar_gather_u16::<V>(table, idx)
        };
        got.store(dst);
    }
}

#[inline(always)]
fn gather8<V: U8x, const NATIVE: bool>(table: &[u8], idx: &[i32], dst: &mut [i32]) {
    let lanes = <I32Of<V> as I32x>::LANES;
    for (idx, dst) in idx.chunks_exact(lanes).zip(dst.chunks_exact_mut(lanes)) {
        let idx = <I32Of<V> as I32x>::load(idx);
        let got = if NATIVE {
            <I32Of<V> as I32x>::gather_u8(table, idx)
        } else {
            scalar_gather_u8::<V>(table, idx)
        };
        got.store(dst);
    }
}

struct Bench {
    packed: Vec<u8>,
    plane: Vec<u8>,
    indices: Vec<Vec<i32>>,
    table32: Vec<u32>,
    table16: Vec<u16>,
    table8: Vec<u8>,
    image: Vec<u8>,
}

impl Bench {
    fn new() -> Self {
        let mut state = 0x2545_F491_u32;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        let image_len = 1920 * 1080;
        let random = |next: &mut dyn FnMut() -> u32, bound: u32| -> Vec<i32> {
            (0..PIXELS).map(|_| (next() % bound) as i32).collect()
        };
        let indices = vec![
            random(&mut next, 4096),
            random(&mut next, 1 << 16),
            random(&mut next, 256),
            // Remap-like: nearly sequential reads from a whole image.
            (0..PIXELS)
                .map(|x| (x * 2 + 1920 * 500 + (x % 7)) as i32)
                .collect(),
            random(&mut next, image_len as u32),
        ];
        Self {
            packed: (0..4 * PIXELS).map(|i| (i * 7 + 3) as u8).collect(),
            plane: (0..PIXELS).map(|i| (i * 5 + 1) as u8).collect(),
            indices,
            table32: (0..1u32 << 16)
                .map(|v| v.wrapping_mul(2_654_435_761))
                .collect(),
            table16: (0..1u32 << 16)
                .map(|v| v.wrapping_mul(40_503) as u16)
                .collect(),
            table8: (0..image_len).map(|v| (v * 31 + v / 1920) as u8).collect(),
            image: vec![0; 4 * PIXELS],
        }
    }
}

impl U8Kernel for Bench {
    type Output = Vec<(&'static str, f64)>;
    #[inline(always)]
    fn run<V: U8x>(mut self) -> Self::Output {
        let (packed, plane, out) = (&self.packed, &self.plane, &mut self.image);
        let mut wide = vec![0i32; PIXELS];
        let mut results = Vec::new();
        results.push((
            "load2 native",
            time!(split2_native::<V>(black_box(packed), black_box(out))),
        ));
        results.push((
            "load2 per-pixel",
            time!(split2_pixels::<V>(black_box(packed), black_box(out))),
        ));
        results.push((
            "store2 native",
            time!(merge2_native::<V>(black_box(plane), black_box(out))),
        ));
        results.push((
            "store2 per-pixel",
            time!(merge2_pixels::<V>(black_box(plane), black_box(out))),
        ));
        results.push((
            "load3 native",
            time!(split3_native::<V>(black_box(packed), black_box(out))),
        ));
        results.push((
            "load3 per-pixel",
            time!(split3_pixels::<V>(black_box(packed), black_box(out))),
        ));
        results.push((
            "store3 native",
            time!(merge3_native::<V>(black_box(plane), black_box(out))),
        ));
        results.push((
            "store3 per-pixel",
            time!(merge3_pixels::<V>(black_box(plane), black_box(out))),
        ));
        results.push((
            "load4 native",
            time!(split4_native::<V>(black_box(packed), black_box(out))),
        ));
        results.push((
            "load4 per-pixel",
            time!(split4_pixels::<V>(black_box(packed), black_box(out))),
        ));
        results.push((
            "store4 native",
            time!(merge4_native::<V>(black_box(plane), black_box(out))),
        ));
        results.push((
            "store4 per-pixel",
            time!(merge4_pixels::<V>(black_box(plane), black_box(out))),
        ));
        results.push((
            "load4 unzip4",
            time!(split4_unzip::<V>(black_box(packed), black_box(out))),
        ));
        results.push((
            "store4 zip4",
            time!(merge4_zip::<V>(black_box(plane), black_box(out))),
        ));
        results.push((
            "halve pair_sums",
            time!(halve_pair_sums::<V>(black_box(packed), black_box(out))),
        ));
        results.push((
            "halve load2+widen",
            time!(halve_load2::<V>(black_box(packed), black_box(out))),
        ));
        let [lab, table64k, table256, remap_seq, remap_random] = &self.indices[..] else {
            unreachable!()
        };
        let (t32, t16, t8) = (&self.table32, &self.table16, &self.table8);
        results.push((
            "gather_u32 4K native",
            time!(gather32::<V, true>(
                black_box(t32),
                black_box(lab),
                black_box(&mut wide)
            )),
        ));
        results.push((
            "gather_u32 4K scalar",
            time!(gather32::<V, false>(
                black_box(t32),
                black_box(lab),
                black_box(&mut wide)
            )),
        ));
        results.push((
            "gather_u32 64K native",
            time!(gather32::<V, true>(
                black_box(t32),
                black_box(table64k),
                black_box(&mut wide)
            )),
        ));
        results.push((
            "gather_u32 64K scalar",
            time!(gather32::<V, false>(
                black_box(t32),
                black_box(table64k),
                black_box(&mut wide)
            )),
        ));
        results.push((
            "gather_u16 4K native",
            time!(gather16::<V, true>(
                black_box(t16),
                black_box(lab),
                black_box(&mut wide)
            )),
        ));
        results.push((
            "gather_u16 4K scalar",
            time!(gather16::<V, false>(
                black_box(t16),
                black_box(lab),
                black_box(&mut wide)
            )),
        ));
        results.push((
            "gather_u8 256 native",
            time!(gather8::<V, true>(
                black_box(t8),
                black_box(table256),
                black_box(&mut wide)
            )),
        ));
        results.push((
            "gather_u8 256 scalar",
            time!(gather8::<V, false>(
                black_box(t8),
                black_box(table256),
                black_box(&mut wide)
            )),
        ));
        results.push((
            "gather_u8 remap-seq native",
            time!(gather8::<V, true>(
                black_box(t8),
                black_box(remap_seq),
                black_box(&mut wide)
            )),
        ));
        results.push((
            "gather_u8 remap-seq scalar",
            time!(gather8::<V, false>(
                black_box(t8),
                black_box(remap_seq),
                black_box(&mut wide)
            )),
        ));
        results.push((
            "gather_u8 remap-random native",
            time!(gather8::<V, true>(
                black_box(t8),
                black_box(remap_random),
                black_box(&mut wide)
            )),
        ));
        results.push((
            "gather_u8 remap-random scalar",
            time!(gather8::<V, false>(
                black_box(t8),
                black_box(remap_random),
                black_box(&mut wide)
            )),
        ));
        results
    }
}

#[test]
#[ignore = "micro-benchmark; run with --ignored --nocapture in release"]
#[allow(clippy::print_stdout)]
fn vector_bench() {
    for (backend, results) in for_each_backend(Bench::new) {
        for (name, ns) in results {
            println!("{backend:?}\t{name}\t{ns:.0} ns/row");
        }
    }
}
