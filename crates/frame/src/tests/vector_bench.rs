//! Micro-benchmarks for the vector layer's channel moves, pair sums,
//! gathers and shuffles against the portable forms they replace, on every
//! backend:
//!
//! `cargo test --release -p eidos-frame --features <f> --lib vector_bench -- --ignored --nocapture`

use std::hint::black_box;
use std::time::Instant;

use crate::vector::{
    I16x, I32Of, I32x, MAX_LANES, TileRows, U8Kernel, U8x, concat_shift_lanes, for_each_backend,
    merge_channels, split_channels, transpose_quads_zips, transpose_zips, unzip4, zip4,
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

/// Reverses a row of three-byte pixels with `reverse_triples`.
#[inline(always)]
fn reverse3_triples<V: U8x>(src: &[u8], dst: &mut [u8]) {
    let lanes = V::LANES;
    for (src, dst) in src
        .chunks_exact(3 * lanes)
        .zip(dst.rchunks_exact_mut(3 * lanes))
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
}

/// The emulation `reverse_triples` replaces (and its portable default):
/// split the channels, reverse each, merge.
#[inline(always)]
fn reverse3_channels<V: U8x>(src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src
        .chunks_exact(3 * V::LANES)
        .zip(dst.rchunks_exact_mut(3 * V::LANES))
    {
        let [a, b, c] = V::load3(src);
        V::store3([a.reverse(), b.reverse(), c.reverse()], dst);
    }
}

/// Transposes square tiles of `LANES / 4` four-byte pixels through
/// `transpose_quads` (`NATIVE`) or the `zip_quads` rounds it replaced.
#[inline(always)]
fn transpose_quad_tiles<V: U8x, const NATIVE: bool>(src: &[u8], dst: &mut [u8]) {
    let side = V::LANES / 4;
    let tile = side * V::LANES;
    for (src, dst) in src.chunks_exact(tile).zip(dst.chunks_exact_mut(tile)) {
        let mut rows = [V::splat(0); MAX_LANES / 4];
        for (index, row) in rows[..side].iter_mut().enumerate() {
            *row = V::load(&src[index * V::LANES..]);
        }
        if NATIVE {
            V::transpose_quads(&mut rows);
        } else {
            transpose_quads_zips(&mut rows);
        }
        for (index, row) in rows[..side].iter().enumerate() {
            row.store(&mut dst[index * V::LANES..]);
        }
    }
}

/// Transposes square byte tiles of `LANES` rows through `transpose`
/// (`NATIVE`) or the `zip` rounds it replaced.
#[inline(always)]
fn transpose_byte_tiles<V: U8x, const NATIVE: bool>(src: &[u8], dst: &mut [u8]) {
    let lanes = V::LANES;
    let tile = lanes * lanes;
    for (src, dst) in src.chunks_exact(tile).zip(dst.chunks_exact_mut(tile)) {
        let mut rows = [V::splat(0); MAX_LANES];
        for (index, row) in rows[..lanes].iter_mut().enumerate() {
            *row = V::load(&src[index * lanes..]);
        }
        if NATIVE {
            V::transpose(&mut rows);
        } else {
            transpose_zips(&mut rows);
        }
        for (index, row) in rows[..lanes].iter().enumerate() {
            row.store(&mut dst[index * lanes..]);
        }
    }
}

/// Transposes square byte tiles of `LANES` rows from memory to memory
/// through `transpose_tile`.
#[inline(always)]
fn transpose_byte_tiles_memory<V: U8x>(src: &[u8], dst: &mut [u8]) {
    let lanes = V::LANES;
    let tile = lanes * lanes;
    let rows = TileRows {
        first: 0,
        step: lanes as isize,
    };
    for (src, dst) in src.chunks_exact(tile).zip(dst.chunks_exact_mut(tile)) {
        V::transpose_tile(src, rows, dst, rows);
    }
}

/// Packs the channel bytes of a row of four-byte pixels into words and
/// back, through `I32x::load_bytes` / `store_bytes` (`NATIVE`) or the
/// `i32` buffers they replace.
#[inline(always)]
fn word_bytes<V: U8x, const NATIVE: bool>(src: &[u8], dst: &mut [u8]) {
    let lanes = I32Of::<V>::LANES;
    for (src, dst) in src
        .chunks_exact(4 * lanes)
        .zip(dst.chunks_exact_mut(4 * lanes))
    {
        let words = if NATIVE {
            I32Of::<V>::load_bytes(src)
        } else {
            let mut words = [0i32; 8];
            for (word, bytes) in words.iter_mut().zip(src.chunks_exact(4)) {
                *word = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            }
            I32Of::<V>::load(&words)
        };
        let swapped = words
            .shl::<8>()
            .or(words.shr::<24>().and(I32Of::<V>::splat(0xff)));
        if NATIVE {
            swapped.store_bytes(dst);
        } else {
            let mut words = [0i32; 8];
            swapped.store(&mut words);
            for (word, bytes) in words.iter().zip(dst.chunks_exact_mut(4)) {
                bytes.copy_from_slice(&word.to_le_bytes());
            }
        }
    }
}

/// The 5-tap max of a guarded row, from five shifted loads: the form
/// `concat_shift` replaces.
#[inline(always)]
fn max5_loads<V: U8x>(src: &[u8], dst: &mut [u8]) {
    let lanes = V::LANES;
    let mut x = lanes;
    while x + 2 * lanes <= src.len() {
        let taps = [
            V::load(&src[x - 2..]),
            V::load(&src[x - 1..]),
            V::load(&src[x..]),
            V::load(&src[x + 1..]),
            V::load(&src[x + 2..]),
        ];
        taps[0]
            .max(taps[1])
            .max(taps[2].max(taps[3]))
            .max(taps[4])
            .store(&mut dst[x..]);
        x += lanes;
    }
}

/// [`max5_loads`] from aligned registers, their neighbours shifted in
/// through `concat_shift` (`NATIVE`) or its portable default.
#[inline(always)]
fn max5_shifts<V: U8x, const NATIVE: bool>(src: &[u8], dst: &mut [u8]) {
    let lanes = V::LANES;
    let mut x = lanes;
    let (mut prev, mut cur) = (V::load(src), V::load(&src[lanes..]));
    while x + 2 * lanes <= src.len() {
        let next = V::load(&src[x + lanes..]);
        let taps = if NATIVE {
            [
                V::concat_shift_back::<2>(prev, cur),
                V::concat_shift_back::<1>(prev, cur),
                cur,
                V::concat_shift::<1>(cur, next),
                V::concat_shift::<2>(cur, next),
            ]
        } else {
            [
                concat_shift_lanes(prev, cur, lanes - 2),
                concat_shift_lanes(prev, cur, lanes - 1),
                cur,
                concat_shift_lanes(cur, next, 1),
                concat_shift_lanes(cur, next, 2),
            ]
        };
        taps[0]
            .max(taps[1])
            .max(taps[2].max(taps[3]))
            .max(taps[4])
            .store(&mut dst[x..]);
        (prev, cur) = (cur, next);
        x += lanes;
    }
}

/// Timings of the shuffles added for rotations, flips and sliding windows,
/// against the forms they replace.
struct ShuffleBench {
    packed: Vec<u8>,
    out: Vec<u8>,
}

impl U8Kernel for ShuffleBench {
    type Output = Vec<(&'static str, f64)>;
    #[inline(always)]
    fn run<V: U8x>(mut self) -> Self::Output {
        let (packed, out) = (&self.packed, &mut self.out);
        let rgb = &packed[..3 * PIXELS];
        let rgba = &packed[..4 * PIXELS];
        let luma = &packed[..PIXELS];
        vec![
            (
                "reverse RGB row reverse_triples",
                time!(reverse3_triples::<V>(black_box(rgb), black_box(out))),
            ),
            (
                "reverse RGB row load3+reverse+store3",
                time!(reverse3_channels::<V>(black_box(rgb), black_box(out))),
            ),
            (
                "transpose RGBA tiles transpose_quads",
                time!(transpose_quad_tiles::<V, true>(
                    black_box(rgba),
                    black_box(out)
                )),
            ),
            (
                "transpose RGBA tiles zip_quads rounds",
                time!(transpose_quad_tiles::<V, false>(
                    black_box(rgba),
                    black_box(out)
                )),
            ),
            (
                "transpose luma tiles transpose",
                time!(transpose_byte_tiles::<V, true>(
                    black_box(rgba),
                    black_box(out)
                )),
            ),
            (
                "transpose luma tiles transpose_tile",
                time!(transpose_byte_tiles_memory::<V>(
                    black_box(rgba),
                    black_box(out)
                )),
            ),
            (
                "transpose luma tiles zip rounds",
                time!(transpose_byte_tiles::<V, false>(
                    black_box(rgba),
                    black_box(out)
                )),
            ),
            (
                "rotate RGBA channels load_bytes/store_bytes",
                time!(word_bytes::<V, true>(black_box(rgba), black_box(out))),
            ),
            (
                "rotate RGBA channels through i32 buffers",
                time!(word_bytes::<V, false>(black_box(rgba), black_box(out))),
            ),
            (
                "max5 luma row shifted loads",
                time!(max5_loads::<V>(black_box(luma), black_box(out))),
            ),
            (
                "max5 luma row concat_shift",
                time!(max5_shifts::<V, true>(black_box(luma), black_box(out))),
            ),
            (
                "max5 luma row portable concat_shift",
                time!(max5_shifts::<V, false>(black_box(luma), black_box(out))),
            ),
        ]
    }
}

#[test]
#[ignore = "micro-benchmark; run with --ignored --nocapture in release"]
#[allow(clippy::print_stdout)]
fn shuffle_bench() {
    let make = || ShuffleBench {
        packed: (0..4 * PIXELS).map(|i| (i * 7 + 3) as u8).collect(),
        out: vec![0; 4 * PIXELS],
    };
    for (backend, results) in for_each_backend(make) {
        for (name, ns) in results {
            println!("{backend:?}\t{name}\t{ns:.0} ns/row");
        }
    }
}
