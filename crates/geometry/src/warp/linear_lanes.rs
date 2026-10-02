//! Bilinear Clamp rows on the vector lanes.
//!
//! Two arithmetic contracts share the taps: the float contract of
//! [`Interpolation::Linear`](crate::Interpolation::Linear), lane for lane
//! the scalar sampler's operations, and the OpenCV-style fixed-point one of
//! [`Interpolation::LinearFixedPoint`](crate::Interpolation::LinearFixedPoint)
//! (see [`super::linear_fixed`]). Only the taps are gathered one lane at a
//! time, each lane reading its left and right taps of a source row as one
//! word. (Gathering a chunk's taps into arrays first, to load them back as
//! whole registers, measured 0.7-0.9x on AVX2.)

use super::lane_points::{LANE_COORDINATE_LIMIT, LanePoints};
use super::linear_fixed::{FIXED_BITS, FIXED_LANE_SIZE_LIMIT, FIXED_ONE};
use eidos_core::CvBackendKind;
use eidos_frame::vector::{F32Of, F32x, I16x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};

/// Which bilinear contract a row evaluates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LinearMath {
    /// The float contract: `mul_add` stages, `round`, clamp.
    Float,
    /// Taps weighted in 1/32 steps with OpenCV's rounding.
    FixedPoint,
}

/// The bilinear contract of `interpolation`, if it is a bilinear one.
pub(crate) fn linear_math(interpolation: crate::Interpolation) -> Option<LinearMath> {
    match interpolation {
        crate::Interpolation::Linear => Some(LinearMath::Float),
        crate::Interpolation::LinearFixedPoint => Some(LinearMath::FixedPoint),
        _ => None,
    }
}

/// The first plane a lane row samples.
#[derive(Clone, Copy)]
pub(super) struct LaneSource<'a> {
    pub(super) data: &'a [u8],
    pub(super) stride: usize,
    pub(super) width: usize,
    pub(super) height: usize,
}

/// Writes the bilinear samples at `points` into `dst` on the vector lanes
/// and returns the backend, or `None` without writing when the plane is too
/// large for 32-bit offsets (and, for the fixed-point contract, for exact
/// 1/32-pixel coordinates). Every point must be finite and below
/// [`LANE_COORDINATE_LIMIT`] in magnitude.
///
/// Float rows write, byte for byte, what the scalar sampler writes for each
/// point (its quantized-weight shortcut returns the same bytes);
/// fixed-point rows what [`super::linear_fixed`]'s scalar sampler writes.
/// Four-byte pixels finish each quarter of a register of points on its
/// own, one 32-bit lane per pixel and channel, and store the quarter's
/// pixels as words: 1.05-1.15x faster on AVX2 than narrowing all four
/// quarters for `store4`, whose channel registers spill.
pub(super) fn write<const BPP: usize, P: LanePoints>(
    source: LaneSource<'_>,
    math: LinearMath,
    points: P,
    dst: &mut [u8],
) -> Option<CvBackendKind> {
    let fixed = math == LinearMath::FixedPoint;
    if source.data.len() > i32::MAX as usize
        || source.data.len() < 8
        || source.width > LANE_COORDINATE_LIMIT as usize
        || source.height > LANE_COORDINATE_LIMIT as usize
        || (fixed
            && (source.width > FIXED_LANE_SIZE_LIMIT || source.height > FIXED_LANE_SIZE_LIMIT))
    {
        return None;
    }
    let lanes = Lanes {
        data: source.data,
        stride: source.stride as i32,
        last: [source.width as i32 - 1, source.height as i32 - 1],
        // Coordinates past these clamp to the edge whatever their fraction,
        // which bounds the fixed-point coordinates.
        x_range: [-2.0, source.width as f32 + 1.0],
        y_range: [-2.0, source.height as f32 + 1.0],
        points,
    };
    let backend = if fixed {
        dispatch(Job::<P, BPP, true> { lanes, dst }).1
    } else {
        dispatch(Job::<P, BPP, false> { lanes, dst }).1
    };
    Some(backend)
}

struct Job<'a, P, const BPP: usize, const FIXED: bool> {
    lanes: Lanes<'a, P>,
    dst: &'a mut [u8],
}

/// What every block reads.
struct Lanes<'a, P> {
    data: &'a [u8],
    stride: i32,
    /// The last column and row.
    last: [i32; 2],
    x_range: [f32; 2],
    y_range: [f32; 2],
    points: P,
}

impl<P: LanePoints, const BPP: usize, const FIXED: bool> U8Kernel for Job<'_, P, BPP, FIXED> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(self) {
        let Self { lanes, dst } = self;
        let len = lanes.points.len().min(dst.len() / BPP);
        if BPP == 4 {
            let quarter = I32Of::<V>::LANES;
            let full = len / quarter * quarter;
            if FIXED && V::LANES >= 4 && lanes.last[0] >= 1 {
                lanes.fixed_byte_rows::<V>(full, dst);
            } else if !FIXED {
                lanes.float_pixel_rows::<V>(full, dst);
            } else {
                for x in (0..full).step_by(quarter) {
                    lanes.pixels::<V, FIXED>(x, dst);
                }
            }
            for x in full..len {
                lanes.pixels::<Lane1, FIXED>(x, dst);
            }
            return;
        }
        let full = len / V::LANES * V::LANES;
        for x in (0..full).step_by(V::LANES) {
            lanes.block::<V, BPP, FIXED>(x, dst);
        }
        for x in full..len {
            lanes.block::<Lane1, BPP, FIXED>(x, dst);
        }
    }
}

/// The tap offsets and weights of one quarter of points.
#[derive(Clone, Copy)]
struct Taps<I> {
    /// The offsets of the left taps in the two source rows.
    rows: [I; 2],
    /// All-ones where the right taps are the left ones (Clamp at the left
    /// or right edge).
    same_x: I,
    /// Float contract: the bits of `wx` and `wy`. Fixed point: `fx` and
    /// `fy` in `0..32`, `fx` zero where `same_x` is set.
    weights: [I; 2],
}

impl<P: LanePoints> Lanes<'_, P> {
    /// Writes the samples of points `x..x + W::LANES`, one-byte or
    /// three-byte pixels, from the doubly widened quarters of the block.
    #[inline(always)]
    fn block<W: U8x, const BPP: usize, const FIXED: bool>(&self, x: usize, dst: &mut [u8]) {
        let [[[x0, x1], [x2, x3]], [[y0, y1], [y2, y3]]] = self.points.load::<W>(x);
        let quarters = [
            self.quarter::<W, BPP, FIXED>(x0, y0),
            self.quarter::<W, BPP, FIXED>(x1, y1),
            self.quarter::<W, BPP, FIXED>(x2, y2),
            self.quarter::<W, BPP, FIXED>(x3, y3),
        ];
        let dst = &mut dst[x * BPP..];
        match BPP {
            1 => narrow::<W>(quarters, 0).store(dst),
            _ => W::store3(
                [
                    narrow::<W>(quarters, 0),
                    narrow::<W>(quarters, 1),
                    narrow::<W>(quarters, 2),
                ],
                dst,
            ),
        }
    }

    /// The first `BPP` channels (up to three) of the samples at one quarter
    /// of points, as `i32`; the float contract leaves the clamp to
    /// `0..=255` to the narrows.
    #[inline(always)]
    fn quarter<W: U8x, const BPP: usize, const FIXED: bool>(
        &self,
        x: F32Of<W>,
        y: F32Of<W>,
    ) -> [I32Of<W>; 3] {
        let taps = self.taps::<W, BPP, FIXED>(x, y);
        let words = self.words::<W, BPP>(taps);
        let zero = I32Of::<W>::splat(0);
        if FIXED {
            if BPP == 1 {
                let top = luma_row::<W>(words[0], taps.weights[0]);
                let bottom = luma_row::<W>(words[2], taps.weights[0]);
                return [vertical::<W>(top, bottom, taps.weights[1]), zero, zero];
            }
            let [c0, c1, c2, _] = fixed_channels::<W, false>(words, taps.weights);
            return [c0, c1, c2];
        }
        let words = selected::<W>(words, taps.same_x);
        let (wx, wy) = float_weights::<W>(taps);
        let mut out = [zero; 3];
        for (channel, value) in out.iter_mut().enumerate().take(BPP) {
            *value = interpolate_float::<W, false>(channel_taps::<W>(words, channel), wx, wy);
        }
        out
    }

    /// Writes the four-byte samples of points `x..x + LANES / 4` (one for
    /// [`Lane1`]), one register of 32-bit lanes per channel. Each channel
    /// lies in `0..=255`, so the four shift into one little-endian word per
    /// pixel.
    #[inline(always)]
    fn pixels<W: U8x, const FIXED: bool>(&self, x: usize, dst: &mut [u8]) {
        let [xs, ys] = self.points.quarter::<W>(x);
        let taps = self.taps::<W, 4, FIXED>(xs, ys);
        let words = self.words::<W, 4>(taps);
        let [c0, c1, c2, c3] = if FIXED {
            fixed_channels::<W, true>(words, taps.weights)
        } else {
            let words = selected::<W>(words, taps.same_x);
            let (wx, wy) = float_weights::<W>(taps);
            [
                interpolate_float::<W, true>(channel_taps::<W>(words, 0), wx, wy),
                interpolate_float::<W, true>(channel_taps::<W>(words, 1), wx, wy),
                interpolate_float::<W, true>(channel_taps::<W>(words, 2), wx, wy),
                interpolate_float::<W, true>(channel_taps::<W>(words, 3), wx, wy),
            ]
        };
        c0.or(c1.shl::<8>())
            .or(c2.shl::<16>())
            .or(c3.shl::<24>())
            .store_bytes(&mut dst[x * 4..]);
    }

    /// Writes the float-contract four-byte samples of points `0..full` (a
    /// multiple of `LANES / 4`) as [`Lanes::pixels`] does, reading each
    /// step's taps while the previous step's are interpolated, as
    /// [`Lanes::fixed_byte_rows`] does.
    #[inline(always)]
    fn float_pixel_rows<W: U8x>(&self, full: usize, dst: &mut [u8]) {
        let quarter = I32Of::<W>::LANES;
        if full == 0 {
            return;
        }
        let (mut even, mut odd) = ([[0i32; 8]; 4], [[0i32; 8]; 4]);
        let mut even_taps = self.read_taps::<W>(0, &mut even);
        let mut x = 0;
        loop {
            if x + quarter >= full {
                float_pixels::<W>(&even, even_taps, &mut dst[x * 4..]);
                return;
            }
            let odd_taps = self.read_taps::<W>(x + quarter, &mut odd);
            float_pixels::<W>(&even, even_taps, &mut dst[x * 4..]);
            x += quarter;
            if x + quarter >= full {
                float_pixels::<W>(&odd, odd_taps, &mut dst[x * 4..]);
                return;
            }
            even_taps = self.read_taps::<W>(x + quarter, &mut even);
            float_pixels::<W>(&odd, odd_taps, &mut dst[x * 4..]);
            x += quarter;
        }
    }

    /// Reads the float-contract tap words `[p00, p10, p01, p11]` of the
    /// four-byte points `x..x + LANES / 4` into `words`, and returns the
    /// taps.
    #[inline(always)]
    fn read_taps<W: U8x>(&self, x: usize, words: &mut [[i32; 8]; 4]) -> Taps<I32Of<W>> {
        let [xs, ys] = self.points.quarter::<W>(x);
        let taps = self.taps::<W, 4, false>(xs, ys);
        let [p00, p10, p01, p11] = words;
        read_words::<W, 4>(self.data, taps.rows[0], p00, p10);
        read_words::<W, 4>(self.data, taps.rows[1], p01, p11);
        taps
    }

    /// Writes the fixed-point four-byte samples of points `0..full` (a
    /// multiple of `LANES / 4`) with every channel in a byte lane: each
    /// point's left and right taps of a row are read as one 8-byte pair,
    /// `unzip_quads` splits the pairs into left and right pixels, and the
    /// steps run in 16-bit lanes, so no channel is shifted out of its word.
    /// Needs at least two source columns: a pair is read from the column
    /// before a left tap clamped to the last one, with step 32, so it never
    /// passes a row's end.
    ///
    /// Each step's pairs are read while the previous step's are
    /// interpolated, so registers load the pairs well after their lane
    /// stores rather than stalling on store forwarding.
    #[inline(always)]
    fn fixed_byte_rows<W: U8x>(&self, full: usize, dst: &mut [u8]) {
        let quarter = I32Of::<W>::LANES;
        if full == 0 {
            return;
        }
        // Two buffers in turn: one being read while the other is consumed.
        let (mut even, mut odd) = ([[0u8; 64]; 2], [[0u8; 64]; 2]);
        let mut even_steps = self.fixed_pairs::<W>(0, &mut even);
        let mut x = 0;
        loop {
            if x + quarter >= full {
                fixed_bytes::<W>(&even, even_steps, &mut dst[x * 4..]);
                return;
            }
            let odd_steps = self.fixed_pairs::<W>(x + quarter, &mut odd);
            fixed_bytes::<W>(&even, even_steps, &mut dst[x * 4..]);
            x += quarter;
            if x + quarter >= full {
                fixed_bytes::<W>(&odd, odd_steps, &mut dst[x * 4..]);
                return;
            }
            even_steps = self.fixed_pairs::<W>(x + quarter, &mut even);
            fixed_bytes::<W>(&odd, odd_steps, &mut dst[x * 4..]);
            x += quarter;
        }
    }

    /// Reads the tap pairs of points `x..x + LANES / 4` into `pairs` and
    /// returns their steps `[fx, fy]`, see [`Lanes::fixed_byte_rows`].
    #[inline(always)]
    fn fixed_pairs<W: U8x>(&self, x: usize, pairs: &mut [[u8; 64]; 2]) -> [I32Of<W>; 2] {
        type I<W> = I32Of<W>;
        let [xs, ys] = self.points.quarter::<W>(x);
        let (qx, qy) = (
            quantize::<W>(xs, self.x_range),
            quantize::<W>(ys, self.y_range),
        );
        let step = I::<W>::splat(FIXED_ONE - 1);
        let (whole_x, whole_y) = (qx.shr::<FIXED_BITS>(), qy.shr::<FIXED_BITS>());
        let (zero, one) = (I::<W>::splat(0), I::<W>::splat(1));
        let (last_x, last_y) = (I::<W>::splat(self.last[0]), I::<W>::splat(self.last[1]));
        let x0 = whole_x.max(zero).min(last_x);
        let x1 = whole_x.wrapping_add(one).max(zero).min(last_x);
        let y0 = whole_y.max(zero).min(last_y);
        let y1 = whole_y.wrapping_add(one).max(zero).min(last_y);
        let read = x0.min(I::<W>::splat(self.last[0] - 1));
        let right_edge = x0.gt_mask(read);
        let fx = qx
            .and(step)
            .and(x1.eq_mask(x0).xor(I::<W>::all_ones()))
            .or(right_edge.and(I::<W>::splat(FIXED_ONE)));
        let stride = I::<W>::splat(self.stride);
        let column = read.shl::<2>();
        read_pairs::<W>(
            self.data,
            y0.wrapping_mul(stride).wrapping_add(column),
            &mut pairs[0],
        );
        read_pairs::<W>(
            self.data,
            y1.wrapping_mul(stride).wrapping_add(column),
            &mut pairs[1],
        );
        [fx, qy.and(step)]
    }

    /// The taps of one quarter of points under either contract.
    #[inline(always)]
    fn taps<W: U8x, const BPP: usize, const FIXED: bool>(
        &self,
        x: F32Of<W>,
        y: F32Of<W>,
    ) -> Taps<I32Of<W>> {
        type I<W> = I32Of<W>;
        let (whole_x, whole_y, weights) = if FIXED {
            // In 1/32 pixels, clamped where the coordinate reaches past an
            // edge, then split into pixel and step.
            let (qx, qy) = (
                quantize::<W>(x, self.x_range),
                quantize::<W>(y, self.y_range),
            );
            let step = I::<W>::splat(FIXED_ONE - 1);
            (
                qx.shr::<FIXED_BITS>(),
                qy.shr::<FIXED_BITS>(),
                [qx.and(step), qy.and(step)],
            )
        } else {
            // `floor`: truncation, one lower where it rounded up; masks
            // are -1.
            let floor_x = x.to_i32_trunc();
            let floor_x = floor_x.wrapping_add(floor_x.to_f32().gt_mask(x));
            let floor_y = y.to_i32_trunc();
            let floor_y = floor_y.wrapping_add(floor_y.to_f32().gt_mask(y));
            (
                floor_x,
                floor_y,
                [
                    x.sub(floor_x.to_f32()).to_bits(),
                    y.sub(floor_y.to_f32()).to_bits(),
                ],
            )
        };
        let (zero, one) = (I::<W>::splat(0), I::<W>::splat(1));
        let (last_x, last_y) = (I::<W>::splat(self.last[0]), I::<W>::splat(self.last[1]));
        let x0 = whole_x.max(zero).min(last_x);
        let x1 = whole_x.wrapping_add(one).max(zero).min(last_x);
        let y0 = whole_y.max(zero).min(last_y);
        let y1 = whole_y.wrapping_add(one).max(zero).min(last_y);
        let stride = I::<W>::splat(self.stride);
        let column = x0.wrapping_mul(I::<W>::splat(BPP as i32));
        let same_x = x1.eq_mask(x0);
        // A fixed-point right tap clamped onto the left one gets step
        // zero: its weight vanishes, and the sample is the pixel either way.
        let weights = if FIXED {
            [weights[0].and(same_x.xor(I::<W>::all_ones())), weights[1]]
        } else {
            weights
        };
        Taps {
            rows: [
                y0.wrapping_mul(stride).wrapping_add(column),
                y1.wrapping_mul(stride).wrapping_add(column),
            ],
            same_x,
            weights,
        }
    }

    /// The little-endian words at the four taps `[p00, p10, p01, p11]` of a
    /// quarter; each tap's bytes start the word. The right words are the
    /// raw next pixels: the float contract selects the left ones where
    /// Clamp repeats them, the fixed-point one weighs them zero.
    #[inline(always)]
    fn words<W: U8x, const BPP: usize>(&self, taps: Taps<I32Of<W>>) -> [I32Of<W>; 4] {
        let [p00, p10] = gather_pair::<W, BPP>(self.data, taps.rows[0]);
        let [p01, p11] = gather_pair::<W, BPP>(self.data, taps.rows[1]);
        [p00, p10, p01, p11]
    }
}

/// Interpolates the float-contract tap words `read_taps` read and stores
/// the `LANES / 4` four-byte samples.
#[inline(always)]
fn float_pixels<W: U8x>(words: &[[i32; 8]; 4], taps: Taps<I32Of<W>>, dst: &mut [u8]) {
    let words = selected::<W>(
        [
            I32Of::<W>::load(&words[0]),
            I32Of::<W>::load(&words[1]),
            I32Of::<W>::load(&words[2]),
            I32Of::<W>::load(&words[3]),
        ],
        taps.same_x,
    );
    let (wx, wy) = float_weights::<W>(taps);
    let [c0, c1, c2, c3] = [
        interpolate_float::<W, true>(channel_taps::<W>(words, 0), wx, wy),
        interpolate_float::<W, true>(channel_taps::<W>(words, 1), wx, wy),
        interpolate_float::<W, true>(channel_taps::<W>(words, 2), wx, wy),
        interpolate_float::<W, true>(channel_taps::<W>(words, 3), wx, wy),
    ];
    c0.or(c1.shl::<8>())
        .or(c2.shl::<16>())
        .or(c3.shl::<24>())
        .store_bytes(dst);
}

/// Interpolates the tap pairs `fixed_pairs` read, with their steps, and
/// stores the `LANES / 4` four-byte samples. The vertical step `32 * h0 +
/// (h1 - h0) * fy` needs 18 bits; it is split over `h = 4a + b` as `4 *
/// (32a0 + (a1 - a0) fy) + (32b0 + (b1 - b0) fy)`, whose parts fit 16 bits
/// unsigned, and `(4u + v + 2^9) >> 10` is `(u + ((v + 2^9) >> 2)) >> 8`
/// because `2^9` and `2^10` are multiples of four.
#[inline(always)]
fn fixed_bytes<W: U8x>(pairs: &[[u8; 64]; 2], [fx, fy]: [I32Of<W>; 2], dst: &mut [u8]) {
    let lanes = W::LANES;
    let [l0, r0] = W::unzip_quads(W::load(&pairs[0]), W::load(&pairs[0][lanes..]));
    let [l1, r1] = W::unzip_quads(W::load(&pairs[1]), W::load(&pairs[1][lanes..]));
    let (fx, fy) = (spread::<W>(fx), spread::<W>(fy));
    let ([l0a, l0b], [r0a, r0b]) = (l0.widen(), r0.widen());
    let ([l1a, l1b], [r1a, r1b]) = (l1.widen(), r1.widen());
    let ([fxa, fxb], [fya, fyb]) = (fx.widen(), fy.widen());
    W::narrow_sat([
        fixed_lanes16(l0a, r0a, l1a, r1a, fxa, fya),
        fixed_lanes16(l0b, r0b, l1b, r1b, fxb, fyb),
    ])
    .store(dst);
}

/// Each lane's byte value repeated in all four bytes of its pixel, as a
/// byte register in point order.
#[inline(always)]
fn spread<W: U8x>(value: I32Of<W>) -> W {
    let mut bytes = [0u8; 32];
    value
        .wrapping_mul(I32Of::<W>::splat(0x0101_0101))
        .store_bytes(&mut bytes);
    W::load(&bytes)
}

/// The fixed-point contract on 16-bit lanes of left and right taps of the
/// two rows, see [`fixed_bytes`]. Products wrap: every final part fits 16
/// bits unsigned.
#[inline(always)]
fn fixed_lanes16<T: I16x>(l0: T, r0: T, l1: T, r1: T, fx: T, fy: T) -> T {
    let h0 = l0
        .shl::<FIXED_BITS>()
        .wrapping_add(r0.wrapping_sub(l0).wrapping_mul(fx));
    let h1 = l1
        .shl::<FIXED_BITS>()
        .wrapping_add(r1.wrapping_sub(l1).wrapping_mul(fx));
    let low = T::splat(3);
    let (a0, b0) = (h0.shr::<2>(), h0.and(low));
    let (a1, b1) = (h1.shr::<2>(), h1.and(low));
    let coarse = a0
        .shl::<FIXED_BITS>()
        .wrapping_add(a1.wrapping_sub(a0).wrapping_mul(fy));
    let fine = b0
        .shl::<FIXED_BITS>()
        .wrapping_add(b1.wrapping_sub(b0).wrapping_mul(fy));
    coarse
        .wrapping_add(
            fine.wrapping_add(T::splat(1 << (2 * FIXED_BITS - 1)))
                .shr::<2>(),
        )
        .shr_logical::<8>()
}

/// Copies the eight bytes at each lane's offset into `pairs`, in lane
/// order. An offset past the plane's last eight bytes reads them instead.
#[inline(always)]
#[allow(unsafe_code)]
fn read_pairs<W: U8x>(data: &[u8], offsets: I32Of<W>, pairs: &mut [u8; 64]) {
    let mut lanes = [0i32; 8];
    offsets.store(&mut lanes);
    let last_start = (data.len() - 8) as u32;
    for (lane, pair) in lanes[..I32Of::<W>::LANES]
        .iter()
        .zip(pairs.chunks_exact_mut(8))
    {
        let start = (*lane as u32).min(last_start);
        // SAFETY: `write` requires at least eight bytes, and `start + 8 <=
        // data.len()`.
        let word = unsafe {
            data.as_ptr()
                .add(start as usize)
                .cast::<u64>()
                .read_unaligned()
        };
        pair.copy_from_slice(&word.to_ne_bytes());
    }
}

/// Channel `channel` of four quarters narrowed back to bytes, saturating.
#[inline(always)]
fn narrow<W: U8x>(quarters: [[I32Of<W>; 3]; 4], channel: usize) -> W {
    W::narrow_sat([
        <W::I16 as I16x>::narrow_sat([quarters[0][channel], quarters[1][channel]]),
        <W::I16 as I16x>::narrow_sat([quarters[2][channel], quarters[3][channel]]),
    ])
}

/// The words with the right taps replaced by the left ones where `same_x`.
#[inline(always)]
fn selected<W: U8x>(words: [I32Of<W>; 4], same_x: I32Of<W>) -> [I32Of<W>; 4] {
    [
        words[0],
        I32Of::<W>::select(same_x, words[0], words[1]),
        words[2],
        I32Of::<W>::select(same_x, words[2], words[3]),
    ]
}

/// The float weights `wx`, `wy` of a quarter.
#[inline(always)]
fn float_weights<W: U8x>(taps: Taps<I32Of<W>>) -> (F32Of<W>, F32Of<W>) {
    (
        F32Of::<W>::from_bits(taps.weights[0]),
        F32Of::<W>::from_bits(taps.weights[1]),
    )
}

/// `value` clamped to `range`, in 1/32 pixels rounded half to even: `(c +
/// 1.5 * 2^23) - 1.5 * 2^23` rounds like the FPU below 2^22.
#[inline(always)]
fn quantize<W: U8x>(value: F32Of<W>, [low, high]: [f32; 2]) -> I32Of<W> {
    let scaled = value
        .max(F32Of::<W>::splat(low))
        .min(F32Of::<W>::splat(high))
        .mul(F32Of::<W>::splat(FIXED_ONE as f32));
    let magic = F32Of::<W>::splat(12_582_912.0);
    scaled.add(magic).sub(magic).to_i32_trunc()
}

/// The fixed-point contract on the channels of four-byte (or, without
/// `FOUR`, three-byte) tap words. Channels 0 and 2, and 1 and 3, share the
/// horizontal step in 16-bit fields.
#[inline(always)]
fn fixed_channels<W: U8x, const FOUR: bool>(
    words: [I32Of<W>; 4],
    [fx, fy]: [I32Of<W>; 2],
) -> [I32Of<W>; 4] {
    let [top_even, top_odd] = horizontal_pairs::<W>(words[0], words[1], fx);
    let [bottom_even, bottom_odd] = horizontal_pairs::<W>(words[2], words[3], fx);
    let low = I32Of::<W>::splat(0xffff);
    [
        vertical::<W>(top_even.and(low), bottom_even.and(low), fy),
        vertical::<W>(top_odd.and(low), bottom_odd.and(low), fy),
        vertical::<W>(top_even.shr::<16>(), bottom_even.shr::<16>(), fy),
        if FOUR {
            vertical::<W>(top_odd.shr::<16>(), bottom_odd.shr::<16>(), fy)
        } else {
            I32Of::<W>::splat(0)
        },
    ]
}

/// The horizontal step of a luma row whose word holds the left tap in its
/// low byte and the right one above it.
#[inline(always)]
fn luma_row<W: U8x>(word: I32Of<W>, fx: I32Of<W>) -> I32Of<W> {
    let byte = I32Of::<W>::splat(0xff);
    horizontal::<W>(word.and(byte), word.shr::<8>().and(byte), fx)
}

/// `32 * left + (right - left) * fx`: the horizontal step of the
/// fixed-point contract, `(32 - fx) * left + fx * right`.
#[inline(always)]
fn horizontal<W: U8x>(left: I32Of<W>, right: I32Of<W>, fx: I32Of<W>) -> I32Of<W> {
    left.shl::<FIXED_BITS>()
        .wrapping_add(right.wrapping_sub(left).wrapping_mul(fx))
}

/// The horizontal step of channels 0 and 2 (`[even, _]`) and 1 and 3 (`[_,
/// odd]`) of four-byte words at once, in 16-bit fields. A field's result
/// lies in `0..=8160`, and the step is linear, so the borrows of negative
/// field differences cancel out of the final fields.
#[inline(always)]
fn horizontal_pairs<W: U8x>(left: I32Of<W>, right: I32Of<W>, fx: I32Of<W>) -> [I32Of<W>; 2] {
    let fields = I32Of::<W>::splat(0x00ff_00ff);
    [
        horizontal::<W>(left.and(fields), right.and(fields), fx),
        horizontal::<W>(
            left.shr::<8>().and(fields),
            right.shr::<8>().and(fields),
            fx,
        ),
    ]
}

/// The vertical step and OpenCV's rounding: `((32 - fy) * top + fy *
/// bottom + 2^9) >> 10`, a value in `0..=255`.
#[inline(always)]
fn vertical<W: U8x>(top: I32Of<W>, bottom: I32Of<W>, fy: I32Of<W>) -> I32Of<W> {
    horizontal::<W>(top, bottom, fy)
        .wrapping_add(I32Of::<W>::splat(1 << (2 * FIXED_BITS - 1)))
        .shr::<{ 2 * FIXED_BITS }>()
}

/// The float contract on one channel of a quarter of samples: taps `[p00,
/// p10, p01, p11]` in `0..=255`, result as `i32`. The clamp to `0..=255` is
/// left to the saturating narrows, or made here with `CLAMP`.
#[inline(always)]
fn interpolate_float<W: U8x, const CLAMP: bool>(
    [p00, p10, p01, p11]: [I32Of<W>; 4],
    wx: F32Of<W>,
    wy: F32Of<W>,
) -> I32Of<W> {
    let one = F32Of::<W>::splat(1.0);
    let inverse_x = one.sub(wx);
    let top = p00.to_f32().mul_add(inverse_x, p10.to_f32().mul(wx));
    let bottom = p01.to_f32().mul_add(inverse_x, p11.to_f32().mul(wx));
    let mut value = top.mul_add(one.sub(wy), bottom.mul(wy));
    if CLAMP {
        // Rounding is monotonic and keeps 255, so clamping first gives the
        // scalar round-then-clamp.
        value = value.min(F32Of::<W>::splat(255.0));
    }
    // Taps and weights are non-negative, so `value` is too, and rounding
    // half away from zero only ever steps up: truncate and add one where
    // the exact fraction reaches a half.
    let whole = value.to_i32_trunc();
    whole.wrapping_sub(value.sub(whole.to_f32()).ge_mask(F32Of::<W>::splat(0.5)))
}

/// Byte `channel` of the four tap words, zero-extended.
#[inline(always)]
fn channel_taps<W: U8x>(words: [I32Of<W>; 4], channel: usize) -> [I32Of<W>; 4] {
    [
        word_channel::<W>(words[0], channel),
        word_channel::<W>(words[1], channel),
        word_channel::<W>(words[2], channel),
        word_channel::<W>(words[3], channel),
    ]
}

/// Byte `channel` of each word, zero-extended.
#[inline(always)]
fn word_channel<W: U8x>(word: I32Of<W>, channel: usize) -> I32Of<W> {
    let byte = I32Of::<W>::splat(0xff);
    match channel {
        0 => word.and(byte),
        1 => word.shr::<8>().and(byte),
        2 => word.shr::<16>().and(byte),
        _ => word.shr::<24>().and(byte),
    }
}

/// For each lane, the little-endian word at its byte offset. A read that
/// would pass the plane's end moves back to end there and shifts its bytes
/// down; the bytes it then lacks lie past the plane, in a right tap that
/// Clamp replaces with the left one (or weighs zero).
#[inline(always)]
#[allow(unsafe_code)]
fn gather_word<W: U8x>(data: &[u8], offsets: I32Of<W>) -> I32Of<W> {
    let mut words = [0i32; 8];
    offsets.store(&mut words);
    // `write` keeps the plane below 2^31 bytes, so offsets compare as
    // `u32`, which vectorizes where `usize` does not.
    let last_start = (data.len() - 4) as u32;
    for word in &mut words[..I32Of::<W>::LANES] {
        let offset = *word as u32;
        let start = offset.min(last_start);
        // SAFETY: `write` requires at least eight bytes, and `start + 4 <=
        // data.len()`.
        *word = (u32::from_le(unsafe {
            data.as_ptr()
                .add(start as usize)
                .cast::<u32>()
                .read_unaligned()
        }) >> (8 * (offset - start))) as i32;
    }
    I32Of::<W>::load(&words)
}

/// For each lane, the little-endian words at its byte offset and one pixel
/// on, read as [`gather_word`] reads one. Luma keeps both taps in one
/// 32-bit read, its right tap shifted down in the register, whose plain
/// loads assemble into registers with fewer shuffles than 8-byte ones
/// (1.2x faster luma rows on AVX2); wider pixels take both taps from one
/// 8-byte read, which beat two 32-bit reads on four-byte rows.
#[inline(always)]
#[allow(unsafe_code)]
fn gather_pair<W: U8x, const BPP: usize>(data: &[u8], offsets: I32Of<W>) -> [I32Of<W>; 2] {
    if BPP == 1 {
        // One 32-bit read per lane: `gather_pairs` measured 0.9x here
        // (luma Linear on AVX2).
        let word = gather_word::<W>(data, offsets);
        return [word, word.shr::<8>()];
    }
    if BPP == 3 {
        // Assembled in registers: 1.13-1.24x faster RGB24 rows on AVX2
        // than lane stores read back (Myra 640 and 1080p shear, keystone
        // and remap cells). Four-byte rows keep the stores, which their
        // pipelined loops hide; there the register assembly measured
        // 0.85-0.95x.
        return I32Of::<W>::gather_pairs::<3>(data, offsets);
    }
    let (mut left, mut right) = ([0i32; 8], [0i32; 8]);
    read_words::<W, BPP>(data, offsets, &mut left, &mut right);
    [I32Of::<W>::load(&left), I32Of::<W>::load(&right)]
}

/// The left and right words of [`gather_pair`] for pixels of three or
/// four bytes, stored in lane order.
#[inline(always)]
#[allow(unsafe_code)]
fn read_words<W: U8x, const BPP: usize>(
    data: &[u8],
    offsets: I32Of<W>,
    left: &mut [i32; 8],
    right: &mut [i32; 8],
) {
    offsets.store(left);
    let last_start = (data.len() - 8) as u32;
    for lane in 0..I32Of::<W>::LANES {
        let offset = left[lane] as u32;
        let start = offset.min(last_start);
        // SAFETY: `write` requires at least eight bytes, and `start + 8 <=
        // data.len()`.
        let word = u64::from_le(unsafe {
            data.as_ptr()
                .add(start as usize)
                .cast::<u64>()
                .read_unaligned()
        }) >> (8 * (offset - start));
        left[lane] = word as i32;
        right[lane] = (word >> (8 * BPP)) as i32;
    }
}
