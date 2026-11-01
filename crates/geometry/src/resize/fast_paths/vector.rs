//! Half-size rows on the shared vector lanes.
//!
//! Output pixel `x` reads source pixels `2x` and `2x + 1`. Three-byte rows
//! split channels with `load3`; one-byte rows need no split. Area means add
//! adjacent pixels with `U8x::pair_sums`, and nearest rows keep the even
//! pixels with `U8x::unzip`. [`half_lanes`] says where each row runs on the
//! lanes rather than the word, SSE2 and NEON rows in `fast_paths`.

use eidos_core::CvBackendKind;
use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x, dispatch};

/// A half-size row the lanes can write.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HalfRow {
    AreaLuma,
    AreaPacked3,
    AreaPacked4,
    NearestPacked3,
    /// One-byte nearest rows of a quarter-size downscale.
    NearestQuarterLuma,
}

/// Whether `row` runs on the lanes, checked once per frame. Packed rows
/// take them where channels split natively (AVX2, NEON) and on `wide` per
/// the verdicts below; SSE2 and the portable arrays keep the word and SSE2
/// rows. Four-byte nearest rows keep their SSE2 and NEON rows.
pub(crate) fn half_lanes(row: HalfRow) -> bool {
    use crate::helpers::Lanes;
    let lanes = Lanes::selected();
    match row {
        HalfRow::AreaLuma => match lanes {
            Lanes::Native => LUMA_AREA_NATIVE,
            Lanes::Wide => LUMA_AREA_WIDE,
            Lanes::Other => false,
        },
        HalfRow::AreaPacked3 => lanes.take(PACKED3_AREA_WIDE),
        HalfRow::AreaPacked4 => lanes.take(PACKED4_AREA_WIDE),
        HalfRow::NearestPacked3 => lanes.take(PACKED3_NEAREST_WIDE),
        HalfRow::NearestQuarterLuma => lanes.take(LUMA_NEAREST_QUARTER_WIDE),
    }
}

/// One-byte area rows on the lanes, against the SSE2 and NEON pair-sum rows
/// and the `wide` row kernel. AVX2 lanes measured 1.3x faster than the SSE2
/// row; on NEON they tie its own row (0.98-1.02x), which stays.
const LUMA_AREA_NATIVE: bool = !cfg!(target_arch = "aarch64");
/// On `wide` the pair-sum area rows measured 1.2-1.3x (one-byte) and
/// 1.17-1.2x (three-byte) faster than the row kernel and word rows on the
/// CM5, and no different on x86-64 (0.93-1.08x), where they run too.
const LUMA_AREA_WIDE: bool = true;
const PACKED3_AREA_WIDE: bool = true;
/// Four-byte area rows split pixels with `unzip_quads`: 1.66-1.73x faster
/// than the word rows on AVX2 (Myra 1080p area and linear halves), 0.78x
/// on `wide`, whose split is a buffer shuffle.
const PACKED4_AREA_WIDE: bool = false;
/// One-byte quarter-size nearest rows keep every fourth byte with two
/// rounds of `U8x::unzip`: 3.85x faster than the byte loop on AVX2 and
/// 2.5x on `wide` (Myra 1080p quarter cells).
const LUMA_NEAREST_QUARTER_WIDE: bool = true;
/// Three-byte nearest rows lose on `wide`: 0.62x on x86-64, 0.87x on the
/// CM5.
const PACKED3_NEAREST_WIDE: bool = false;

/// The channels of source pixels `2x..2x + 2 * LANES` as two registers per
/// channel: pixels from `2x` and from `2x + LANES`.
#[inline(always)]
fn channel_halves<V: U8x>(row: &[u8], x: usize) -> [[V; 3]; 2] {
    let src = &row[6 * x..];
    [V::load3(src), V::load3(&src[3 * V::LANES..])]
}

/// `(top + bottom + 2) >> 2` of two pair sums, narrowed.
#[inline(always)]
fn mean_of_pairs<V: U8x>(top: [V::I16; 2], bottom: [V::I16; 2]) -> V {
    let two = <V::I16 as I16x>::splat(2);
    V::narrow_sat([
        top[0].wrapping_add(bottom[0]).wrapping_add(two).shr::<2>(),
        top[1].wrapping_add(bottom[1]).wrapping_add(two).shr::<2>(),
    ])
}

/// A row kernel: `run` writes `W::LANES` output pixels from pixel `x`.
trait Block {
    fn run<W: U8x>(&mut self, x: usize);
}

/// Runs `block` over `pixels` output pixels in full registers. A ragged end
/// reruns the last register-width span, overlapping the one before it;
/// outputs are pure functions of their inputs, so the rewrite is
/// idempotent. Rows narrower than a register run one lane at a time.
#[inline(always)]
fn for_each_block<V: U8x>(pixels: usize, mut block: impl Block) {
    if pixels < V::LANES {
        for x in 0..pixels {
            block.run::<Lane1>(x);
        }
        return;
    }
    let mut x = 0;
    while x + V::LANES < pixels {
        block.run::<V>(x);
        x += V::LANES;
    }
    block.run::<V>(pixels - V::LANES);
}

/// One-byte area-half row: each output byte is the rounded mean of a 2x2
/// block.
struct AreaLuma<'a> {
    rows: [&'a [u8]; 2],
    dst: &'a mut [u8],
}

impl Block for AreaLuma<'_> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        let (top, bottom) = (&self.rows[0][2 * x..], &self.rows[1][2 * x..]);
        let top = W::load(top).pair_sums(W::load(&top[W::LANES..]));
        let bottom = W::load(bottom).pair_sums(W::load(&bottom[W::LANES..]));
        mean_of_pairs::<W>(top, bottom).store(&mut self.dst[x..]);
    }
}

/// Three-byte area-half row.
struct AreaPacked3<'a> {
    rows: [&'a [u8]; 2],
    dst: &'a mut [u8],
}

impl Block for AreaPacked3<'_> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        let [top_low, top_high] = channel_halves::<W>(self.rows[0], x);
        let [bottom_low, bottom_high] = channel_halves::<W>(self.rows[1], x);
        let mut out = [W::splat(0); 3];
        for channel in 0..3 {
            out[channel] = mean_of_pairs::<W>(
                top_low[channel].pair_sums(top_high[channel]),
                bottom_low[channel].pair_sums(bottom_high[channel]),
            );
        }
        W::store3(out, &mut self.dst[3 * x..]);
    }
}

/// Four-byte area-half row: `unzip_quads` splits each source register
/// pair into its even and odd pixels, whose widened sums pair up like
/// [`AreaLuma`]'s.
struct AreaPacked4<'a> {
    rows: [&'a [u8]; 2],
    dst: &'a mut [u8],
}

impl AreaPacked4<'_> {
    /// The widened sums of the source pixel pairs of output register `k`.
    #[inline(always)]
    fn pair_sums<W: U8x>(row: &[u8], x: usize, k: usize) -> [W::I16; 2] {
        let src = &row[8 * x + 2 * k * W::LANES..];
        let [even, odd] = W::unzip_quads(W::load(src), W::load(&src[W::LANES..]));
        let ([even0, even1], [odd0, odd1]) = (even.widen(), odd.widen());
        [even0.wrapping_add(odd0), even1.wrapping_add(odd1)]
    }
}

impl Block for AreaPacked4<'_> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        if W::LANES < 4 {
            // A single lane holds no whole pixel: one channel at a time.
            for channel in 0..4 {
                let at = 8 * x + channel;
                let sum = [self.rows[0], self.rows[1]]
                    .iter()
                    .map(|row| u16::from(row[at]) + u16::from(row[at + 4]))
                    .sum::<u16>();
                self.dst[4 * x + channel] = ((sum + 2) >> 2) as u8;
            }
            return;
        }
        for k in 0..4 {
            mean_of_pairs::<W>(
                Self::pair_sums::<W>(self.rows[0], x, k),
                Self::pair_sums::<W>(self.rows[1], x, k),
            )
            .store(&mut self.dst[4 * x + k * W::LANES..]);
        }
    }
}

/// Three-byte nearest-half row: output pixel `x` is source pixel `2x`.
struct NearestPacked3<'a> {
    src: &'a [u8],
    dst: &'a mut [u8],
}

impl Block for NearestPacked3<'_> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        let [low, high] = channel_halves::<W>(self.src, x);
        let mut even = [W::splat(0); 3];
        for channel in 0..3 {
            even[channel] = W::unzip(low[channel], high[channel])[0];
        }
        W::store3(even, &mut self.dst[3 * x..]);
    }
}

/// One-byte quarter-size nearest row: output byte `x` is source byte `4x`.
struct NearestQuarterLuma<'a> {
    src: &'a [u8],
    dst: &'a mut [u8],
}

impl Block for NearestQuarterLuma<'_> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        let src = &self.src[4 * x..];
        let lanes = W::LANES;
        let low = W::unzip(W::load(src), W::load(&src[lanes..]))[0];
        let high = W::unzip(W::load(&src[2 * lanes..]), W::load(&src[3 * lanes..]))[0];
        W::unzip(low, high)[0].store(&mut self.dst[x..]);
    }
}

/// Runs `block` over `pixels` output pixels and returns the backend.
fn run_row<B: Block>(block: B, pixels: usize) -> CvBackendKind {
    struct Job<B> {
        block: B,
        pixels: usize,
    }
    impl<B: Block> U8Kernel for Job<B> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            for_each_block::<V>(self.pixels, self.block);
        }
    }
    dispatch(Job { block, pixels }).1
}

/// Writes every fourth byte of `src` into `dst`.
pub(super) fn nearest_quarter_row_luma(src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    let pixels = dst.len();
    run_row(NearestQuarterLuma { src, dst }, pixels)
}

/// Writes the 2x2 area means of the one-byte `rows` into `dst`.
pub(super) fn area_half_row_luma(rows: [&[u8]; 2], dst: &mut [u8]) -> CvBackendKind {
    let pixels = dst.len();
    run_row(AreaLuma { rows, dst }, pixels)
}

/// Writes the 2x2 area means of `rows` into `dst`, whose four-byte pixels
/// each read two pixels of both rows.
pub(super) fn area_half_row_packed4(rows: [&[u8]; 2], dst: &mut [u8]) -> CvBackendKind {
    let pixels = dst.len() / 4;
    run_row(AreaPacked4 { rows, dst }, pixels)
}

/// Writes the 2x2 area means of `rows` into `dst`, whose three-byte pixels
/// each read two pixels of both rows.
pub(super) fn area_half_row_packed3(rows: [&[u8]; 2], dst: &mut [u8]) -> CvBackendKind {
    let pixels = dst.len() / 3;
    run_row(AreaPacked3 { rows, dst }, pixels)
}

/// Writes every second three-byte pixel of `src` into `dst`.
pub(super) fn nearest_half_row_packed3(src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    let pixels = dst.len() / 3;
    run_row(NearestPacked3 { src, dst }, pixels)
}

/// The channels of `LANES` pixels from pixel `x` of a `BPP`-byte row;
/// channels past `BPP` are zero.
#[inline(always)]
fn channels<V: U8x, const BPP: usize>(row: &[u8], x: usize) -> [V; 4] {
    let src = &row[BPP * x..];
    let zero = V::splat(0);
    match BPP {
        1 => [V::load(src), zero, zero, zero],
        3 => {
            let [first, second, third] = V::load3(src);
            [first, second, third, zero]
        }
        _ => V::load4(src),
    }
}

/// Stores the first `BPP` channels as packed pixels.
#[inline(always)]
fn store_channels<V: U8x, const BPP: usize>(channels: [V; 4], dst: &mut [u8]) {
    match BPP {
        1 => channels[0].store(dst),
        3 => V::store3([channels[0], channels[1], channels[2]], dst),
        _ => V::store4(channels, dst),
    }
}

/// `[3 * left + right, left + 3 * right]` of widened lanes.
#[inline(always)]
fn quarter_sums<T: I16x>(left: T, right: T) -> [T; 2] {
    let (left3, right3) = (
        left.shl::<1>().wrapping_add(left),
        right.shl::<1>().wrapping_add(right),
    );
    [left3.wrapping_add(right), left.wrapping_add(right3)]
}

/// The OpenCV 2x vertical step: `(((near * 3) >> 2) + (far >> 2) + 2) >> 2`
/// of horizontal quarter sums, the near row weighted three.
#[inline(always)]
fn vertical<T: I16x>(near: T, far: T) -> T {
    near.shl::<1>()
        .wrapping_add(near)
        .shr::<2>()
        .wrapping_add(far.shr::<2>())
        .wrapping_add(T::splat(2))
        .shr::<2>()
}

/// One channel of a linear-double row pair: `[upper, lower]` output pairs
/// of every interval, interleaved in pixel order as `[low, high]` halves.
#[inline(always)]
fn double_channel<W: U8x>(top: [W; 2], bottom: [W; 2]) -> [[W; 2]; 2] {
    let ([tl0, tl1], [tr0, tr1]) = (top[0].widen(), top[1].widen());
    let ([bl0, bl1], [br0, br1]) = (bottom[0].widen(), bottom[1].widen());
    let ([tf0, ts0], [tf1, ts1]) = (quarter_sums(tl0, tr0), quarter_sums(tl1, tr1));
    let ([bf0, bs0], [bf1, bs1]) = (quarter_sums(bl0, br0), quarter_sums(bl1, br1));
    let upper_first = W::narrow_sat([vertical(tf0, bf0), vertical(tf1, bf1)]);
    let upper_second = W::narrow_sat([vertical(ts0, bs0), vertical(ts1, bs1)]);
    let lower_first = W::narrow_sat([vertical(bf0, tf0), vertical(bf1, tf1)]);
    let lower_second = W::narrow_sat([vertical(bs0, ts0), vertical(bs1, ts1)]);
    [
        W::zip(upper_first, upper_second),
        W::zip(lower_first, lower_second),
    ]
}

/// The interior of a linear-double row pair: source interval `x` (pixels
/// `x` and `x + 1`) writes output pixels `2x + 1` and `2x + 2` of the upper
/// and lower rows.
struct LinearDoublePair<'a, const BPP: usize> {
    rows: [&'a [u8]; 2],
    upper: &'a mut [u8],
    lower: &'a mut [u8],
}

impl<const BPP: usize> Block for LinearDoublePair<'_, BPP> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        let (top_left, top_right) = (
            channels::<W, BPP>(self.rows[0], x),
            channels::<W, BPP>(self.rows[0], x + 1),
        );
        let (bottom_left, bottom_right) = (
            channels::<W, BPP>(self.rows[1], x),
            channels::<W, BPP>(self.rows[1], x + 1),
        );
        let zero = W::splat(0);
        let (mut upper, mut lower) = ([[zero; 4]; 2], [[zero; 4]; 2]);
        for channel in 0..BPP {
            let [[upper_low, upper_high], [lower_low, lower_high]] = double_channel::<W>(
                [top_left[channel], top_right[channel]],
                [bottom_left[channel], bottom_right[channel]],
            );
            upper[0][channel] = upper_low;
            upper[1][channel] = upper_high;
            lower[0][channel] = lower_low;
            lower[1][channel] = lower_high;
        }
        let (low, high) = (BPP * (2 * x + 1), BPP * (2 * x + 1 + W::LANES));
        store_channels::<W, BPP>(upper[0], &mut self.upper[low..]);
        store_channels::<W, BPP>(upper[1], &mut self.upper[high..]);
        store_channels::<W, BPP>(lower[0], &mut self.lower[low..]);
        store_channels::<W, BPP>(lower[1], &mut self.lower[high..]);
    }
}

/// One channel of a single linear-double row: the upper row of an interval
/// (`TOP_NEAR`, the top row weighted three) or the lower one, as `[low,
/// high]` halves in pixel order.
#[inline(always)]
fn double_channel_row<W: U8x, const TOP_NEAR: bool>(top: [W; 2], bottom: [W; 2]) -> [W; 2] {
    let ([tl0, tl1], [tr0, tr1]) = (top[0].widen(), top[1].widen());
    let ([bl0, bl1], [br0, br1]) = (bottom[0].widen(), bottom[1].widen());
    let ([tf0, ts0], [tf1, ts1]) = (quarter_sums(tl0, tr0), quarter_sums(tl1, tr1));
    let ([bf0, bs0], [bf1, bs1]) = (quarter_sums(bl0, br0), quarter_sums(bl1, br1));
    let (first, second) = if TOP_NEAR {
        (
            W::narrow_sat([vertical(tf0, bf0), vertical(tf1, bf1)]),
            W::narrow_sat([vertical(ts0, bs0), vertical(ts1, bs1)]),
        )
    } else {
        (
            W::narrow_sat([vertical(bf0, tf0), vertical(bf1, tf1)]),
            W::narrow_sat([vertical(bs0, ts0), vertical(bs1, ts1)]),
        )
    };
    W::zip(first, second)
}

/// The interior of one linear-double row, as [`LinearDoublePair`] writes
/// its upper (`TOP_NEAR`) or lower row.
struct LinearDoubleRow<'a, const BPP: usize, const TOP_NEAR: bool> {
    rows: [&'a [u8]; 2],
    dst: &'a mut [u8],
}

impl<const BPP: usize, const TOP_NEAR: bool> Block for LinearDoubleRow<'_, BPP, TOP_NEAR> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        let (top_left, top_right) = (
            channels::<W, BPP>(self.rows[0], x),
            channels::<W, BPP>(self.rows[0], x + 1),
        );
        let (bottom_left, bottom_right) = (
            channels::<W, BPP>(self.rows[1], x),
            channels::<W, BPP>(self.rows[1], x + 1),
        );
        let zero = W::splat(0);
        let mut out = [[zero; 4]; 2];
        for channel in 0..BPP {
            let [low, high] = double_channel_row::<W, TOP_NEAR>(
                [top_left[channel], top_right[channel]],
                [bottom_left[channel], bottom_right[channel]],
            );
            out[0][channel] = low;
            out[1][channel] = high;
        }
        let (low, high) = (BPP * (2 * x + 1), BPP * (2 * x + 1 + W::LANES));
        store_channels::<W, BPP>(out[0], &mut self.dst[low..]);
        store_channels::<W, BPP>(out[1], &mut self.dst[high..]);
    }
}

/// Writes output pixels `1..2 * width - 1` of one linear-double row between
/// the `BPP`-byte source `rows`, the upper row of their interval where
/// `TOP_NEAR`, and returns the backend.
pub(super) fn linear_double_row<const BPP: usize, const TOP_NEAR: bool>(
    rows: [&[u8]; 2],
    dst: &mut [u8],
) -> CvBackendKind {
    let intervals = (rows[0].len() / BPP).saturating_sub(1);
    run_row(LinearDoubleRow::<BPP, TOP_NEAR> { rows, dst }, intervals)
}

/// Writes output pixels `1..2 * width - 1` of the linear-double rows between
/// the `BPP`-byte source `rows`, `width` pixels each, and returns the
/// backend.
pub(super) fn linear_double_pair<const BPP: usize>(
    rows: [&[u8]; 2],
    upper: &mut [u8],
    lower: &mut [u8],
) -> CvBackendKind {
    let intervals = (rows[0].len() / BPP).saturating_sub(1);
    run_row(LinearDoublePair::<BPP> { rows, upper, lower }, intervals)
}

/// Whether serial linear-double row pairs of `bytes_per_pixel`-byte pixels
/// run on the lanes, checked once per frame: on AVX2, where they measured
/// 1.7x (luma), 4.1x (three-byte) and 2.2x (four-byte) faster than the
/// word rows; on NEON, where a Cortex-A76 measured 2.0x (luma), 2.0x
/// (three-byte) and 1.45x (four-byte) at 1280x800, byte-identical; and for
/// packed pixels on `wide` on x86-64 (2x and 1.45x; luma ties). SSE2 and
/// `wide` on aarch64 keep the word rows until measured; the portable arrays
/// keep them.
pub(crate) fn linear_double_lanes(bytes_per_pixel: usize) -> bool {
    match crate::helpers::dispatched_backend() {
        CvBackendKind::X86Avx2 | CvBackendKind::Neon => true,
        CvBackendKind::PortableSimd => {
            bytes_per_pixel != 1 && cfg!(any(target_arch = "x86", target_arch = "x86_64"))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern(len: usize, seed: usize) -> Vec<u8> {
        (0..len)
            .map(|index| match (index + seed) % 11 {
                0 => 0,
                1 => 255,
                2 => 254,
                3 => 1,
                _ => (index.wrapping_mul(193) ^ seed.wrapping_mul(71)) as u8,
            })
            .collect()
    }

    fn widths() -> impl Iterator<Item = usize> {
        (0..70).chain([127, 128, 129, 255, 257, 640, 1001])
    }

    fn assert_area_means(bpp: usize, run: fn([&[u8]; 2], &mut [u8]) -> CvBackendKind) {
        for width in widths() {
            let (row0, row1) = (pattern(2 * bpp * width, 3), pattern(2 * bpp * width, 8));
            let mut dst = vec![0xa5; bpp * width];
            run([&row0, &row1], &mut dst);
            for (index, &value) in dst.iter().enumerate() {
                let (x, channel) = (index / bpp, index % bpp);
                let at = |row: &[u8], pixel: usize| u16::from(row[bpp * pixel + channel]);
                let sum = at(&row0, 2 * x)
                    + at(&row0, 2 * x + 1)
                    + at(&row1, 2 * x)
                    + at(&row1, 2 * x + 1);
                assert_eq!(value, ((sum + 2) >> 2) as u8, "width {width} byte {index}");
            }
        }
    }

    #[test]
    fn area_half_rows_match_rounded_block_means() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.geometry.resize_area",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.geometry.resize_area", daedalus_accel::Backend::Rvv),
                (
                    "eidos.geometry.resize_area",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.geometry.resize_area",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.geometry.resize_area",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                assert_area_means(1, area_half_row_luma);
                assert_area_means(3, area_half_row_packed3);
                assert_area_means(4, area_half_row_packed4);
                let (row0, row1) = ([255u8; 192], [255u8; 192]);
                let mut dst = [0u8; 96];
                area_half_row_luma([&row0, &row1], &mut dst);
                area_half_row_packed3([&row0, &row1], &mut dst);
                area_half_row_packed4([&row0, &row1], &mut dst);
                assert!(dst.iter().all(|&value| value == 255));
            },
        );
    }

    /// The OpenCV 2x vertical step on horizontal quarter sums.
    fn vertical(near: u32, far: u32) -> u8 {
        ((((near * 3) >> 2) + (far >> 2) + 2) >> 2) as u8
    }

    fn assert_linear_double_pairs<const BPP: usize>() {
        for width in widths() {
            let (row0, row1) = (pattern(BPP * width, 4), pattern(BPP * width, 9));
            let (mut upper, mut lower) = (vec![0xa5; 2 * BPP * width], vec![0x5a; 2 * BPP * width]);
            linear_double_pair::<BPP>([&row0, &row1], &mut upper, &mut lower);
            for x in 0..width.saturating_sub(1) {
                for channel in 0..BPP {
                    let at = |row: &[u8], pixel: usize| u32::from(row[BPP * pixel + channel]);
                    let (top_left, top_right) = (at(&row0, x), at(&row0, x + 1));
                    let (bottom_left, bottom_right) = (at(&row1, x), at(&row1, x + 1));
                    let top = [3 * top_left + top_right, top_left + 3 * top_right];
                    let bottom = [
                        3 * bottom_left + bottom_right,
                        bottom_left + 3 * bottom_right,
                    ];
                    for half in 0..2 {
                        let index = BPP * (2 * x + 1 + half) + channel;
                        let context = format!("BPP {BPP} width {width} byte {index}");
                        assert_eq!(upper[index], vertical(top[half], bottom[half]), "{context}");
                        assert_eq!(lower[index], vertical(bottom[half], top[half]), "{context}");
                    }
                }
            }
            // The first and last output pixels are the caller's.
            let interior = BPP..(2 * width).saturating_sub(1).max(1) * BPP;
            for (index, (&upper, &lower)) in upper.iter().zip(&lower).enumerate() {
                if !interior.contains(&index) {
                    assert_eq!((upper, lower), (0xa5, 0x5a), "BPP {BPP} width {width}");
                }
            }
        }
    }

    #[test]
    fn linear_double_pairs_match_the_opencv_quarter_weights() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.geometry.resize_linear",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.geometry.resize_linear", daedalus_accel::Backend::Rvv),
                (
                    "eidos.geometry.resize_linear",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.geometry.resize_linear",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.geometry.resize_linear",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                assert_linear_double_pairs::<1>();
                assert_linear_double_pairs::<3>();
                assert_linear_double_pairs::<4>();
            },
        );
    }

    #[test]
    fn nearest_half_rows_match_even_pixels() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for width in widths() {
                    let src = pattern(6 * width, 5);
                    let mut dst = vec![0xa5; 3 * width];
                    nearest_half_row_packed3(&src, &mut dst);
                    for x in 0..width {
                        assert_eq!(
                            &dst[3 * x..3 * x + 3],
                            &src[6 * x..6 * x + 3],
                            "width {width} pixel {x}"
                        );
                    }
                }
            },
        );
    }

    #[test]
    fn nearest_quarter_rows_match_every_fourth_byte() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for width in widths() {
                    let src = pattern(4 * width, 2);
                    let mut dst = vec![0xa5; width];
                    nearest_quarter_row_luma(&src, &mut dst);
                    let expected: Vec<u8> = src.iter().step_by(4).copied().collect();
                    assert_eq!(dst, expected, "width {width}");
                }
            },
        );
    }
}
