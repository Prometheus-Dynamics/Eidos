use super::lane_points::{LANE_COORDINATE_LIMIT, LanePoints, SpanPoints};
use super::*;

/// Prevalidated first-plane source for bilinear Clamp sampling.
///
/// Public warp/remap entry points validate compatible, non-aliasing frames
/// before reaching this helper. Proving the first-plane extent once lets the
/// hot pixel loop use fixed-width reads without repeating row lookup, border,
/// bounds, and error machinery for each of the four taps.
#[derive(Clone, Copy)]
pub(crate) struct ValidatedLinearClampSource<'a> {
    data: &'a [u8],
    stride: usize,
    width: usize,
    height: usize,
    /// Which rows sample on the vector lanes.
    lanes: LinearLanes,
}

impl<'a> ValidatedLinearClampSource<'a> {
    pub(crate) fn new<const BPP: usize>(
        src: &'a eidos_core::FrameLease,
        width: usize,
        height: usize,
    ) -> EidosResult<Self> {
        if !matches!(BPP, 1 | 3 | 4) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "linear Clamp sampling supports one, three, or four bytes per pixel",
            });
        }
        if width == 0 || height == 0 {
            return invalid_linear_clamp_coordinate();
        }
        let row_bytes = width
            .checked_mul(BPP)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "warp source pixel byte offset overflowed",
            })?;
        let planes = src.planes();
        let plane = planes.first().ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp source row is outside frame data",
        })?;
        let stride = plane.stride();
        let data = plane.data();
        let last_row_start =
            (height - 1)
                .checked_mul(stride)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "warp source row byte offset overflowed",
                })?;
        let required_len =
            last_row_start
                .checked_add(row_bytes)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "warp source row byte extent overflowed",
                })?;
        if stride < row_bytes || data.len() < required_len {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source row is outside frame data",
            });
        }
        Ok(Self {
            data,
            stride,
            width,
            height,
            lanes: linear_lanes(),
        })
    }

    #[inline(always)]
    pub(crate) fn row_sampler<const BPP: usize>(self) -> LinearClampRowSampler<'a, BPP> {
        debug_assert!(matches!(BPP, 1 | 3 | 4));
        LinearClampRowSampler {
            source: self,
            cached_y0: usize::MAX,
            cached_y1: usize::MAX,
            cached_row0_start: 0,
            cached_row1_start: 0,
        }
    }
}

/// Row-local bilinear Clamp sampler with cached source-row starts.
///
/// Arbitrary dense maps remain supported. Coherent affine and perspective
/// rows normally reuse the same `(y0, y1)` pair for several adjacent pixels,
/// avoiding two stride multiplications until that pair changes.
pub(crate) struct LinearClampRowSampler<'a, const BPP: usize> {
    source: ValidatedLinearClampSource<'a>,
    cached_y0: usize,
    cached_y1: usize,
    cached_row0_start: usize,
    cached_row1_start: usize,
}

impl<const BPP: usize> LinearClampRowSampler<'_, BPP> {
    /// Writes one bilinearly interpolated pixel.
    ///
    /// The floating-point expression deliberately mirrors `sample_linear`:
    /// floor and fractional weights are formed in the same order, every
    /// channel uses the same two `mul_add` stages, then round/clamp/cast is
    /// applied in the same order. This is an implementation optimization, not
    /// a new interpolation contract.
    ///
    /// Quantized weights take an exact integer shortcut only with `TRY_Q8`:
    /// perspective division normally produces arbitrary fractions, so its
    /// rows skip two failed Q8 checks per pixel.
    #[inline(always)]
    #[allow(unsafe_code)]
    pub(crate) fn write_point<const TRY_Q8: bool>(
        &mut self,
        point: PointF,
        dst: &mut [u8],
    ) -> EidosResult<()> {
        debug_assert_eq!(dst.len(), BPP);
        if !point.x.is_finite() || !point.y.is_finite() {
            return invalid_linear_clamp_coordinate();
        }

        let x0f = point.x.floor();
        let y0f = point.y.floor();
        let wx = point.x - x0f;
        let wy = point.y - y0f;
        let x0i = x0f as i32;
        let y0i = y0f as i32;
        let x0 = clamp_linear_coordinate(x0i, self.source.width);
        let x1 = clamp_linear_coordinate(x0i.saturating_add(1), self.source.width);
        let y0 = clamp_linear_coordinate(y0i, self.source.height);
        let y1 = clamp_linear_coordinate(y0i.saturating_add(1), self.source.height);

        if y0 != self.cached_y0 || y1 != self.cached_y1 {
            // `new` proves the last visible row start and extent. Both row
            // indices are clamped below `height`, so these products select
            // valid starts and cannot overflow.
            self.cached_row0_start = y0 * self.source.stride;
            self.cached_row1_start = y1 * self.source.stride;
            self.cached_y0 = y0;
            self.cached_y1 = y1;
        }

        // `new` proves `width * BPP` and every visible row extent. `x0` and
        // `x1` are clamped below `width`, so the four fixed-width tap pointers
        // and all channel reads lie inside the first-plane backing.
        let x0_start = x0 * BPP;
        let x1_start = x1 * BPP;
        unsafe {
            let data = self.source.data.as_ptr();
            let p00 = data.add(self.cached_row0_start + x0_start);
            let p10 = data.add(self.cached_row0_start + x1_start);
            let p01 = data.add(self.cached_row1_start + x0_start);
            let p11 = data.add(self.cached_row1_start + x1_start);
            if TRY_Q8
                && let (Some(wx_q8), Some(wy_q8)) = (linear_q8_weight(wx), linear_q8_weight(wy))
            {
                write_q8_linear_pixel::<BPP>(p00, p10, p01, p11, dst, wx_q8, wy_q8);
                return Ok(());
            }
            match BPP {
                1 => {
                    dst[0] = interpolate_linear_channel(p00, p10, p01, p11, 0, wx, wy);
                }
                3 => {
                    dst[0] = interpolate_linear_channel(p00, p10, p01, p11, 0, wx, wy);
                    dst[1] = interpolate_linear_channel(p00, p10, p01, p11, 1, wx, wy);
                    dst[2] = interpolate_linear_channel(p00, p10, p01, p11, 2, wx, wy);
                }
                4 => {
                    dst[0] = interpolate_linear_channel(p00, p10, p01, p11, 0, wx, wy);
                    dst[1] = interpolate_linear_channel(p00, p10, p01, p11, 1, wx, wy);
                    dst[2] = interpolate_linear_channel(p00, p10, p01, p11, 2, wx, wy);
                    dst[3] = interpolate_linear_channel(p00, p10, p01, p11, 3, wx, wy);
                }
                _ => unreachable!("BPP is validated when the sampler is constructed"),
            }
        }
        Ok(())
    }
}

/// Returns an exact 8-bit fractional weight when `weight` is a multiple of
/// 1/256. For those weights every intermediate in the floating-point
/// interpolation contract is exactly representable: the final numerator is
/// at most `255 * 256 * 256`, which still fits the 24-bit `f32` significand.
/// Integer evaluation can therefore reproduce the existing `mul_add` and
/// positive `round` result exactly.
#[inline(always)]
fn linear_q8_weight(weight: f32) -> Option<u32> {
    let scaled = weight * 256.0;
    let quantized = scaled as u32;
    (quantized < 256 && scaled == quantized as f32).then_some(quantized)
}

#[inline(always)]
#[allow(unsafe_code)]
unsafe fn write_q8_linear_pixel<const BPP: usize>(
    p00: *const u8,
    p10: *const u8,
    p01: *const u8,
    p11: *const u8,
    dst: &mut [u8],
    wx: u32,
    wy: u32,
) {
    match BPP {
        1 => {
            dst[0] = unsafe { interpolate_q8_channel(p00, p10, p01, p11, 0, wx, wy) };
        }
        3 => {
            let pair = unsafe { interpolate_q8_pair(p00, p10, p01, p11, wx, wy) };
            dst[0] = pair as u8;
            dst[1] = (pair >> 8) as u8;
            dst[2] = unsafe { interpolate_q8_channel(p00, p10, p01, p11, 2, wx, wy) };
        }
        4 => {
            // Each tap is proven to contain four visible bytes, so one
            // unaligned word load per tap is valid even at the final pixel.
            let p00 = u32::from_le(unsafe { p00.cast::<u32>().read_unaligned() });
            let p10 = u32::from_le(unsafe { p10.cast::<u32>().read_unaligned() });
            let p01 = u32::from_le(unsafe { p01.cast::<u32>().read_unaligned() });
            let p11 = u32::from_le(unsafe { p11.cast::<u32>().read_unaligned() });
            let pair01 =
                interpolate_q8_raw_pair(p00 as u16, p10 as u16, p01 as u16, p11 as u16, wx, wy);
            let pair23 = interpolate_q8_raw_pair(
                (p00 >> 16) as u16,
                (p10 >> 16) as u16,
                (p01 >> 16) as u16,
                (p11 >> 16) as u16,
                wx,
                wy,
            );
            dst[0] = pair01 as u8;
            dst[1] = (pair01 >> 8) as u8;
            dst[2] = pair23 as u8;
            dst[3] = (pair23 >> 8) as u8;
        }
        _ => unreachable!("BPP is validated when the sampler is constructed"),
    }
}

#[inline(always)]
#[allow(unsafe_code)]
unsafe fn interpolate_q8_channel(
    p00: *const u8,
    p10: *const u8,
    p01: *const u8,
    p11: *const u8,
    channel: usize,
    wx: u32,
    wy: u32,
) -> u8 {
    let p00 = u32::from(unsafe { p00.add(channel).read() });
    let p10 = u32::from(unsafe { p10.add(channel).read() });
    let p01 = u32::from(unsafe { p01.add(channel).read() });
    let p11 = u32::from(unsafe { p11.add(channel).read() });
    interpolate_q8_scalar(p00, p10, p01, p11, wx, wy)
}

#[inline(always)]
#[allow(unsafe_code)]
unsafe fn interpolate_q8_pair(
    p00: *const u8,
    p10: *const u8,
    p01: *const u8,
    p11: *const u8,
    wx: u32,
    wy: u32,
) -> u16 {
    interpolate_q8_raw_pair(
        u16::from_le(unsafe { p00.cast::<u16>().read_unaligned() }),
        u16::from_le(unsafe { p10.cast::<u16>().read_unaligned() }),
        u16::from_le(unsafe { p01.cast::<u16>().read_unaligned() }),
        u16::from_le(unsafe { p11.cast::<u16>().read_unaligned() }),
        wx,
        wy,
    )
}

#[inline(always)]
fn interpolate_q8_scalar(p00: u32, p10: u32, p01: u32, p11: u32, wx: u32, wy: u32) -> u8 {
    let inverse_x = 256 - wx;
    let inverse_y = 256 - wy;
    let top = p00 * inverse_x + p10 * wx;
    let bottom = p01 * inverse_x + p11 * wx;
    ((top * inverse_y + bottom * wy + (1 << 15)) >> 16) as u8
}

/// Interpolates two adjacent channels in parallel. The horizontal numerators
/// fit independent 16-bit lanes. Widening those lanes to 32 bits before the
/// vertical pass prevents carry between channels while retaining ordinary
/// scalar integer instructions on every architecture.
#[inline(always)]
fn interpolate_q8_raw_pair(p00: u16, p10: u16, p01: u16, p11: u16, wx: u32, wy: u32) -> u16 {
    let p00 = unpack_u8_pair(p00);
    let p10 = unpack_u8_pair(p10);
    let p01 = unpack_u8_pair(p01);
    let p11 = unpack_u8_pair(p11);
    let inverse_x = 256 - wx;
    let inverse_y = 256 - wy;
    let top = p00 * inverse_x + p10 * wx;
    let bottom = p01 * inverse_x + p11 * wx;
    let top = widen_u16_pair(top);
    let bottom = widen_u16_pair(bottom);
    let rounded = top * u64::from(inverse_y) + bottom * u64::from(wy) + 0x0000_8000_0000_8000;
    let values = (rounded >> 16) & 0x0000_00ff_0000_00ff;
    (values as u16) | ((values >> 24) as u16)
}

#[inline(always)]
fn unpack_u8_pair(value: u16) -> u32 {
    u32::from(value & 0x00ff) | (u32::from(value & 0xff00) << 8)
}

#[inline(always)]
fn widen_u16_pair(value: u32) -> u64 {
    u64::from(value & 0x0000_ffff) | (u64::from(value & 0xffff_0000) << 16)
}

#[inline(always)]
#[allow(unsafe_code)]
unsafe fn interpolate_linear_channel(
    p00: *const u8,
    p10: *const u8,
    p01: *const u8,
    p11: *const u8,
    channel: usize,
    wx: f32,
    wy: f32,
) -> u8 {
    let p00 = unsafe { p00.add(channel).read() } as f32;
    let p10 = unsafe { p10.add(channel).read() } as f32;
    let p01 = unsafe { p01.add(channel).read() } as f32;
    let p11 = unsafe { p11.add(channel).read() } as f32;
    let top = p00.mul_add(1.0 - wx, p10 * wx);
    let bottom = p01.mul_add(1.0 - wx, p11 * wx);
    top.mul_add(1.0 - wy, bottom * wy).round().clamp(0.0, 255.0) as u8
}

/// The points of a row for [`ValidatedLinearClampSource::write_row`], in
/// order: from a closure, or read from a dense map row.
pub(crate) trait RowPoints {
    fn next_point(&mut self) -> PointF;
    /// Splits the next `xs.len()` points into `xs` and `ys`.
    #[inline(always)]
    fn fill(&mut self, xs: &mut [f32], ys: &mut [f32]) {
        for (x, y) in xs.iter_mut().zip(ys) {
            PointF { x: *x, y: *y } = self.next_point();
        }
    }
}

impl<F: FnMut() -> PointF> RowPoints for F {
    #[inline(always)]
    fn next_point(&mut self) -> PointF {
        self()
    }
}

/// The points of a dense map row, one per destination pixel. Splitting
/// them in one plain loop made the bilinear checker remaps 1.16-1.3x faster
/// on AVX2 and 1.04-1.19x on `wide` and the arrays than a closure per point
/// with a checked map index.
pub(crate) struct MapRowPoints<'a>(pub(crate) std::slice::Iter<'a, PointF>);

impl RowPoints for MapRowPoints<'_> {
    #[inline(always)]
    fn next_point(&mut self) -> PointF {
        *self.0.next().expect("a map point per destination pixel")
    }

    #[inline(always)]
    fn fill(&mut self, xs: &mut [f32], ys: &mut [f32]) {
        let points = &self.0.as_slice()[..xs.len()];
        for ((x, y), point) in xs.iter_mut().zip(ys.iter_mut()).zip(points) {
            (*x, *y) = (point.x, point.y);
        }
        self.0 = self.0.as_slice()[xs.len()..].iter();
    }
}

/// Points per lane span of a row: enough to amortize dispatch, small enough
/// for the stack.
const LINEAR_LANE_SPAN: usize = 256;

/// Which bilinear rows sample on the vector lanes, chosen once per frame.
#[derive(Clone, Copy)]
pub(crate) struct LinearLanes {
    /// Every row: on AVX2, where affine, perspective and remap rows
    /// measured 2.6-3.4x faster than the scalar sampler (Myra shear,
    /// keystone and checker-remap cells).
    pub(crate) all: bool,
    /// Perspective rows: also on `wide` and the portable arrays on x86-64,
    /// 1.1-1.8x faster there. Without native FMA each lane `mul_add` is a
    /// library call; the scalar sampler's quantized-weight shortcut avoids
    /// it on affine and remap rows (the lanes measured 0.5-0.9x there) but
    /// not on perspective ones. NEON and SSE2 keep the scalar sampler until
    /// measured.
    pub(crate) perspective: bool,
}

pub(crate) fn linear_lanes() -> LinearLanes {
    let backend = crate::helpers::dispatched_backend();
    let all = backend == CvBackendKind::X86Avx2;
    let portable = matches!(
        backend,
        CvBackendKind::PortableSimd | CvBackendKind::ScalarSpecialized
    );
    LinearLanes {
        all,
        perspective: all || (portable && cfg!(any(target_arch = "x86", target_arch = "x86_64"))),
    }
}

impl ValidatedLinearClampSource<'_> {
    /// Writes a row of bilinear samples at the points `next` yields, one per
    /// `BPP`-byte pixel of `dst`, and returns the backend that wrote most of
    /// them. Where [`linear_lanes`] takes every row, spans of points run on
    /// the lanes; a span they refuse (a non-finite or huge point) takes the
    /// scalar sampler, which reports the non-finite ones. `TRY_Q8` is passed
    /// to [`LinearClampRowSampler::write_point`] for scalar pixels.
    pub(crate) fn write_row<const BPP: usize, const TRY_Q8: bool>(
        self,
        dst: &mut [u8],
        mut next: impl RowPoints,
    ) -> EidosResult<CvBackendKind> {
        if !self.lanes.all {
            let mut sampler = self.row_sampler::<BPP>();
            for pixel in dst.chunks_exact_mut(BPP) {
                sampler.write_point::<TRY_Q8>(next.next_point(), pixel)?;
            }
            return Ok(CvBackendKind::ScalarSpecialized);
        }
        let (mut xs, mut ys) = ([0f32; LINEAR_LANE_SPAN], [0f32; LINEAR_LANE_SPAN]);
        let (mut lane_pixels, mut lane_backend) = (0, CvBackendKind::ScalarSpecialized);
        for span in dst.chunks_mut(LINEAR_LANE_SPAN * BPP) {
            let count = span.len() / BPP;
            next.fill(&mut xs[..count], &mut ys[..count]);
            let points = SpanPoints {
                xs: &xs[..count],
                ys: &ys[..count],
            };
            if let Some(backend) = self.write_span_on_lanes::<BPP>(points, span) {
                lane_pixels += count;
                lane_backend = backend;
                continue;
            }
            let mut sampler = self.row_sampler::<BPP>();
            for ((&x, &y), pixel) in points
                .xs
                .iter()
                .zip(points.ys)
                .zip(span.chunks_exact_mut(BPP))
            {
                sampler.write_point::<TRY_Q8>(PointF { x, y }, pixel)?;
            }
        }
        Ok(if 2 * lane_pixels > dst.len() / BPP {
            lane_backend
        } else {
            CvBackendKind::ScalarSpecialized
        })
    }

    /// Writes the bilinear samples at `points` into `dst` on the vector
    /// lanes and returns the backend, or `None` without writing when a point
    /// is not finite or not below 2^23 in magnitude, or the plane is too
    /// large for 32-bit gather indices.
    fn write_span_on_lanes<const BPP: usize>(
        self,
        points: SpanPoints<'_>,
        dst: &mut [u8],
    ) -> Option<CvBackendKind> {
        let inside = |values: &[f32]| {
            values.iter().fold(true, |inside, value| {
                inside & (value.abs() < LANE_COORDINATE_LIMIT)
            })
        };
        if !inside(points.xs) || !inside(points.ys) {
            return None;
        }
        self.write_lanes::<BPP, _>(points, dst)
    }

    /// Writes a row of bilinear samples at generated `points` on the vector
    /// lanes and returns the backend, or `None` without writing where
    /// [`linear_lanes`] keeps such rows scalar or the plane is too large for
    /// 32-bit gather indices.
    pub(crate) fn write_generated_row<const BPP: usize, P: LanePoints>(
        self,
        points: P,
        dst: &mut [u8],
    ) -> Option<CvBackendKind> {
        if !(self.lanes.all || (P::PERSPECTIVE && self.lanes.perspective)) {
            return None;
        }
        self.write_lanes::<BPP, P>(points, dst)
    }

    /// Each output byte is the result of [`LinearClampRowSampler::write_point`]
    /// for that point: the float contract's fused `mul_add` stages, `round`
    /// and clamp, lane for lane (its quantized-weight shortcut returns the
    /// same bytes). Only the taps are gathered one lane at a time, each
    /// lane reading its left and right taps of a source row as one word.
    /// Four-byte pixels finish each quarter of a register of points on its
    /// own, one 32-bit lane per pixel and channel, and store the quarter's
    /// pixels as words: 1.05-1.15x faster on AVX2 than narrowing all four
    /// quarters for `store4`, whose channel registers spill.
    fn write_lanes<const BPP: usize, P: LanePoints>(
        self,
        points: P,
        dst: &mut [u8],
    ) -> Option<CvBackendKind> {
        use eidos_frame::vector::{F32Of, F32x, I16x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};
        if self.data.len() > i32::MAX as usize
            || self.data.len() < 8
            || self.width > LANE_COORDINATE_LIMIT as usize
            || self.height > LANE_COORDINATE_LIMIT as usize
        {
            return None;
        }
        struct Job<'a, P, const BPP: usize> {
            data: &'a [u8],
            stride: i32,
            last_x: i32,
            last_y: i32,
            points: P,
            dst: &'a mut [u8],
        }
        /// The taps and weights of one quarter of points.
        #[derive(Clone, Copy)]
        struct Taps<I, F> {
            /// The offsets of the left taps in the two source rows.
            rows: [I; 2],
            /// All-ones where the right taps are the left ones (Clamp at
            /// the left or right edge).
            same_x: I,
            wx: F,
            wy: F,
        }
        impl<P: LanePoints, const BPP: usize> U8Kernel for Job<'_, P, BPP> {
            type Output = ();
            #[inline(always)]
            fn run<V: U8x>(mut self) {
                let len = self.points.len().min(self.dst.len() / BPP);
                if BPP == 4 {
                    let quarter = I32Of::<V>::LANES;
                    let full = len / quarter * quarter;
                    for x in (0..full).step_by(quarter) {
                        self.pixels::<V>(x);
                    }
                    for x in full..len {
                        self.pixels::<Lane1>(x);
                    }
                    return;
                }
                let full = len / V::LANES * V::LANES;
                for x in (0..full).step_by(V::LANES) {
                    self.block::<V>(x);
                }
                for x in full..len {
                    self.block::<Lane1>(x);
                }
            }
        }
        impl<P: LanePoints, const BPP: usize> Job<'_, P, BPP> {
            /// Writes the samples of points `x..x + LANES`.
            #[inline(always)]
            fn block<V: U8x>(&mut self, x: usize) {
                let [[[x0, x1], [x2, x3]], [[y0, y1], [y2, y3]]] = self.points.load::<V>(x);
                let taps = [
                    self.taps::<V>(x0, y0),
                    self.taps::<V>(x1, y1),
                    self.taps::<V>(x2, y2),
                    self.taps::<V>(x3, y3),
                ];
                let words = [
                    self.words::<V>(taps[0]),
                    self.words::<V>(taps[1]),
                    self.words::<V>(taps[2]),
                    self.words::<V>(taps[3]),
                ];
                let mut channels = [V::splat(0); 4];
                for (channel, out) in channels[..BPP].iter_mut().enumerate() {
                    let mut quarters = [I32Of::<V>::splat(0); 4];
                    for (quarter, value) in quarters.iter_mut().enumerate() {
                        *value = interpolate::<V, false>(
                            channel_taps::<V>(words[quarter], channel),
                            taps[quarter].wx,
                            taps[quarter].wy,
                        );
                    }
                    *out = V::narrow_sat([
                        I16x::narrow_sat([quarters[0], quarters[1]]),
                        I16x::narrow_sat([quarters[2], quarters[3]]),
                    ]);
                }
                let dst = &mut self.dst[x * BPP..];
                match BPP {
                    1 => channels[0].store(dst),
                    3 => V::store3([channels[0], channels[1], channels[2]], dst),
                    _ => V::store4(channels, dst),
                }
            }

            /// Writes the four-byte samples of points `x..x + LANES / 4`
            /// (one for [`Lane1`]), one register of 32-bit lanes per
            /// channel. Each channel is clamped to `0..=255`, so the four
            /// shift into one little-endian word per pixel.
            #[inline(always)]
            fn pixels<V: U8x>(&mut self, x: usize) {
                let [xs, ys] = self.points.quarter::<V>(x);
                let taps = self.taps::<V>(xs, ys);
                let words = self.words::<V>(taps);
                let [c0, c1, c2, c3] = [
                    interpolate::<V, true>(channel_taps::<V>(words, 0), taps.wx, taps.wy),
                    interpolate::<V, true>(channel_taps::<V>(words, 1), taps.wx, taps.wy),
                    interpolate::<V, true>(channel_taps::<V>(words, 2), taps.wx, taps.wy),
                    interpolate::<V, true>(channel_taps::<V>(words, 3), taps.wx, taps.wy),
                ];
                c0.or(c1.shl::<8>())
                    .or(c2.shl::<16>())
                    .or(c3.shl::<24>())
                    .store_bytes(&mut self.dst[x * BPP..]);
            }

            /// Floors, weights and clamped tap offsets, as the scalar
            /// sampler forms them.
            #[inline(always)]
            fn taps<V: U8x>(&self, x: F32Of<V>, y: F32Of<V>) -> Taps<I32Of<V>, F32Of<V>> {
                type I<V> = I32Of<V>;
                let one = I::<V>::splat(1);
                let zero = I::<V>::splat(0);
                // `floor`: truncation, one lower where it rounded up; masks
                // are -1.
                let floor_x = x.to_i32_trunc();
                let floor_x = floor_x.wrapping_add(floor_x.to_f32().gt_mask(x));
                let floor_y = y.to_i32_trunc();
                let floor_y = floor_y.wrapping_add(floor_y.to_f32().gt_mask(y));
                let (last_x, last_y) = (I::<V>::splat(self.last_x), I::<V>::splat(self.last_y));
                let x0 = floor_x.max(zero).min(last_x);
                let x1 = floor_x.wrapping_add(one).max(zero).min(last_x);
                let y0 = floor_y.max(zero).min(last_y);
                let y1 = floor_y.wrapping_add(one).max(zero).min(last_y);
                let stride = I::<V>::splat(self.stride);
                let column = x0.wrapping_mul(I::<V>::splat(BPP as i32));
                Taps {
                    rows: [
                        y0.wrapping_mul(stride).wrapping_add(column),
                        y1.wrapping_mul(stride).wrapping_add(column),
                    ],
                    same_x: x1.eq_mask(x0),
                    wx: x.sub(floor_x.to_f32()),
                    wy: y.sub(floor_y.to_f32()),
                }
            }

            /// The little-endian words at the four taps `[p00, p10, p01,
            /// p11]` of a quarter; each tap's bytes start the word.
            #[inline(always)]
            fn words<V: U8x>(&self, taps: Taps<I32Of<V>, F32Of<V>>) -> [I32Of<V>; 4] {
                let [p00, p10] = gather_pair::<V, BPP>(self.data, taps.rows[0]);
                let [p01, p11] = gather_pair::<V, BPP>(self.data, taps.rows[1]);
                [
                    p00,
                    I32Of::<V>::select(taps.same_x, p00, p10),
                    p01,
                    I32Of::<V>::select(taps.same_x, p01, p11),
                ]
            }
        }
        /// The bilinear contract on one channel of a quarter of samples:
        /// taps `[p00, p10, p01, p11]` in `0..=255`, result as `i32`. The
        /// clamp to `0..=255` is left to the saturating narrows, or made
        /// here with `CLAMP`.
        #[inline(always)]
        fn interpolate<V: U8x, const CLAMP: bool>(
            [p00, p10, p01, p11]: [I32Of<V>; 4],
            wx: F32Of<V>,
            wy: F32Of<V>,
        ) -> I32Of<V> {
            let one = F32Of::<V>::splat(1.0);
            let inverse_x = one.sub(wx);
            let top = p00.to_f32().mul_add(inverse_x, p10.to_f32().mul(wx));
            let bottom = p01.to_f32().mul_add(inverse_x, p11.to_f32().mul(wx));
            let mut value = top.mul_add(one.sub(wy), bottom.mul(wy));
            if CLAMP {
                // Rounding is monotonic and keeps 255, so clamping first
                // gives the scalar round-then-clamp.
                value = value.min(F32Of::<V>::splat(255.0));
            }
            // Taps and weights are non-negative, so `value` is too, and
            // rounding half away from zero only ever steps up: truncate and
            // add one where the exact fraction reaches a half.
            let whole = value.to_i32_trunc();
            whole.wrapping_sub(value.sub(whole.to_f32()).ge_mask(F32Of::<V>::splat(0.5)))
        }
        /// Byte `channel` of the four tap words, zero-extended.
        #[inline(always)]
        fn channel_taps<V: U8x>(words: [I32Of<V>; 4], channel: usize) -> [I32Of<V>; 4] {
            [
                word_channel::<V>(words[0], channel),
                word_channel::<V>(words[1], channel),
                word_channel::<V>(words[2], channel),
                word_channel::<V>(words[3], channel),
            ]
        }
        /// Byte `channel` of each word, zero-extended.
        #[inline(always)]
        fn word_channel<V: U8x>(word: I32Of<V>, channel: usize) -> I32Of<V> {
            let byte = I32Of::<V>::splat(0xff);
            match channel {
                0 => word.and(byte),
                1 => word.shr::<8>().and(byte),
                2 => word.shr::<16>().and(byte),
                _ => word.shr::<24>().and(byte),
            }
        }
        /// For each lane, the little-endian word at its byte offset. A read
        /// that would pass the plane's end moves back to end there and
        /// shifts its bytes down; the bytes it then lacks lie past the
        /// plane, in a right tap that Clamp replaces with the left one.
        #[inline(always)]
        #[allow(unsafe_code)]
        fn gather_word<V: U8x>(data: &[u8], offsets: I32Of<V>) -> I32Of<V> {
            let mut words = [0i32; 8];
            offsets.store(&mut words);
            // `write_lanes` keeps the plane below 2^31 bytes, so offsets
            // compare as `u32`, which vectorizes where `usize` does not.
            let last_start = (data.len() - 4) as u32;
            for word in &mut words[..I32Of::<V>::LANES] {
                let offset = *word as u32;
                let start = offset.min(last_start);
                // SAFETY: `write_lanes` requires at least eight bytes, and
                // `start + 4 <= data.len()`.
                *word = (u32::from_le(unsafe {
                    data.as_ptr()
                        .add(start as usize)
                        .cast::<u32>()
                        .read_unaligned()
                }) >> (8 * (offset - start))) as i32;
            }
            I32Of::<V>::load(&words)
        }
        /// For each lane, the little-endian words at its byte offset and one
        /// pixel on, read as [`gather_word`] reads one. Luma keeps both
        /// taps in one 32-bit read, its right tap shifted down in the
        /// register, whose plain loads assemble into registers with fewer
        /// shuffles than 8-byte ones (1.2x faster luma rows on AVX2); wider
        /// pixels take both taps from one 8-byte read, which beat two
        /// 32-bit reads on four-byte rows.
        #[inline(always)]
        #[allow(unsafe_code)]
        fn gather_pair<V: U8x, const BPP: usize>(data: &[u8], offsets: I32Of<V>) -> [I32Of<V>; 2] {
            if BPP == 1 {
                let word = gather_word::<V>(data, offsets);
                return [word, word.shr::<8>()];
            }
            let (mut left, mut right) = ([0i32; 8], [0i32; 8]);
            offsets.store(&mut left);
            let last_start = (data.len() - 8) as u32;
            for lane in 0..I32Of::<V>::LANES {
                let offset = left[lane] as u32;
                let start = offset.min(last_start);
                // SAFETY: `write_lanes` requires at least eight bytes, and
                // `start + 8 <= data.len()`.
                let word = u64::from_le(unsafe {
                    data.as_ptr()
                        .add(start as usize)
                        .cast::<u64>()
                        .read_unaligned()
                }) >> (8 * (offset - start));
                left[lane] = word as i32;
                right[lane] = (word >> (8 * BPP)) as i32;
            }
            [I32Of::<V>::load(&left), I32Of::<V>::load(&right)]
        }
        let (_, backend) = dispatch(Job::<P, BPP> {
            data: self.data,
            stride: self.stride as i32,
            last_x: self.width as i32 - 1,
            last_y: self.height as i32 - 1,
            points,
            dst,
        });
        Some(backend)
    }
}

#[inline(always)]
fn clamp_linear_coordinate(value: i32, len: usize) -> usize {
    if value <= 0 {
        0
    } else {
        (value as usize).min(len - 1)
    }
}

#[cold]
#[inline(never)]
fn invalid_linear_clamp_coordinate<T>() -> EidosResult<T> {
    Err(EidosError::InvalidFrameDescriptor {
        reason: "warp source coordinate is outside a sampleable frame",
    })
}

#[cfg(test)]
mod tests {
    use super::{
        SpanPoints, ValidatedLinearClampSource, interpolate_q8_raw_pair, interpolate_q8_scalar,
        linear_q8_weight,
    };
    use crate::warp::sample_linear;
    use eidos_core::FrameLease;
    use eidos_sampling::BorderMode;
    use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

    #[test]
    fn prevalidated_linear_source_rejects_zero_and_unsupported_geometry() {
        let frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .format(FixtureFormat::R8)
        .build()
        .expect("frame");

        assert!(ValidatedLinearClampSource::new::<1>(&frame, 0, 1).is_err());
        assert!(ValidatedLinearClampSource::new::<1>(&frame, 1, 0).is_err());
        assert!(ValidatedLinearClampSource::new::<2>(&frame, 1, 1).is_err());
    }

    #[test]
    fn prevalidated_linear_sampler_exactly_matches_general_sampler_across_fraction_grid() {
        assert_sampler_matches_general::<1>(FixtureFormat::R8);
        assert_sampler_matches_general::<3>(FixtureFormat::Rgb3);
        assert_sampler_matches_general::<4>(FixtureFormat::Rgba);
    }

    #[test]
    fn q8_weights_are_detected_without_approximating_other_fractions() {
        for weight in 0..256u32 {
            let exact = weight as f32 / 256.0;
            assert_eq!(linear_q8_weight(exact), Some(weight));
        }
        for weight in [0.1f32, 1.0 / 3.0, 0.999_99] {
            assert_eq!(linear_q8_weight(weight), None);
        }
    }

    #[test]
    fn q8_scalar_and_pair_interpolation_exactly_match_float_contract() {
        let adversarial = [
            [0u8, 0, 0, 0],
            [255, 255, 255, 255],
            [0, 255, 255, 0],
            [255, 0, 0, 255],
            [0, 1, 0, 1],
            [1, 0, 1, 0],
            [1, 254, 127, 128],
            [254, 1, 128, 127],
        ];
        for [p00, p10, p01, p11] in adversarial {
            for qy in 0..256u32 {
                for qx in 0..256u32 {
                    let wx = qx as f32 / 256.0;
                    let wy = qy as f32 / 256.0;
                    let expected = float_linear_channel(p00, p10, p01, p11, wx, wy);
                    assert_eq!(
                        interpolate_q8_scalar(
                            u32::from(p00),
                            u32::from(p10),
                            u32::from(p01),
                            u32::from(p11),
                            qx,
                            qy,
                        ),
                        expected,
                        "taps={:?}, qx={qx}, qy={qy}",
                        [p00, p10, p01, p11]
                    );
                }
            }
        }

        // The positive half tie must retain `f32::round`'s away-from-zero
        // result rather than ties-to-even behavior.
        assert_eq!(interpolate_q8_scalar(0, 1, 0, 1, 128, 0), 1);

        let mut state = 0x6c69_6e65_6172_7138u64;
        for _ in 0..65_536 {
            let p00 = next_u8(&mut state);
            let p10 = next_u8(&mut state);
            let p01 = next_u8(&mut state);
            let p11 = next_u8(&mut state);
            let qx = u32::from(next_u8(&mut state));
            let qy = u32::from(next_u8(&mut state));
            let wx = qx as f32 / 256.0;
            let wy = qy as f32 / 256.0;
            let expected = float_linear_channel(p00, p10, p01, p11, wx, wy);
            assert_eq!(
                interpolate_q8_scalar(
                    u32::from(p00),
                    u32::from(p10),
                    u32::from(p01),
                    u32::from(p11),
                    qx,
                    qy,
                ),
                expected
            );

            let p00_b = next_u8(&mut state);
            let p10_b = next_u8(&mut state);
            let p01_b = next_u8(&mut state);
            let p11_b = next_u8(&mut state);
            let expected_b = float_linear_channel(p00_b, p10_b, p01_b, p11_b, wx, wy);
            let pair = interpolate_q8_raw_pair(
                u16::from(p00) | (u16::from(p00_b) << 8),
                u16::from(p10) | (u16::from(p10_b) << 8),
                u16::from(p01) | (u16::from(p01_b) << 8),
                u16::from(p11) | (u16::from(p11_b) << 8),
                qx,
                qy,
            );
            assert_eq!(pair as u8, expected);
            assert_eq!((pair >> 8) as u8, expected_b);
        }
    }

    fn next_u8(state: &mut u64) -> u8 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state as u8
    }

    fn float_linear_channel(p00: u8, p10: u8, p01: u8, p11: u8, wx: f32, wy: f32) -> u8 {
        let top = (p00 as f32).mul_add(1.0 - wx, p10 as f32 * wx);
        let bottom = (p01 as f32).mul_add(1.0 - wx, p11 as f32 * wx);
        top.mul_add(1.0 - wy, bottom * wy).round().clamp(0.0, 255.0) as u8
    }

    fn assert_sampler_matches_general<const BPP: usize>(format: FixtureFormat) {
        let width = 7usize;
        let height = 5usize;
        let frame = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .format(format)
        .stride_padding(11)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x6c69_6e65,
            low: 0,
            high: 255,
        })
        .build()
        .expect("frame");
        let rows = frame.visible_rows(0).expect("visible rows");
        let source = ValidatedLinearClampSource::new::<BPP>(&frame, width, height).expect("source");
        let mut sampler = source.row_sampler::<BPP>();
        let fractions = [0.0f32, 0.25, 0.5, 0.75];
        let mut points = Vec::new();
        for y in -2..=height as i32 + 1 {
            for fy in fractions {
                for x in -2..=width as i32 + 1 {
                    for fx in fractions {
                        points.push(crate::PointF {
                            x: x as f32 + fx,
                            y: y as f32 + fy,
                        });
                    }
                }
            }
        }
        points.extend([
            crate::PointF {
                x: -f32::MAX,
                y: -f32::MAX,
            },
            crate::PointF {
                x: f32::MAX,
                y: f32::MAX,
            },
            crate::PointF {
                x: -f32::MAX,
                y: f32::MAX,
            },
            crate::PointF {
                x: f32::MAX,
                y: -f32::MAX,
            },
        ]);

        for point in points {
            let expected = sample_linear(rows, width, height, BPP, BorderMode::Clamp, point)
                .expect("general sampler");
            let mut actual = [0u8; 4];
            sampler
                .write_point::<true>(point, &mut actual[..BPP])
                .expect("prevalidated sampler");
            assert_eq!(
                &actual[..BPP],
                &expected[..BPP],
                "BPP={BPP}, point={point:?}"
            );
        }
    }

    #[test]
    fn lane_samples_match_the_row_sampler_for_every_layout_and_tail() {
        for padding in [0, 5] {
            lane_samples_match::<1>(FixtureFormat::Grey, padding);
            lane_samples_match::<3>(FixtureFormat::Rgb3, padding);
            lane_samples_match::<4>(FixtureFormat::Rgba, padding);
        }
    }

    fn noise_frame(
        format: FixtureFormat,
        width: usize,
        height: usize,
        padding: usize,
    ) -> FrameLease {
        FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .format(format)
        .stride_padding(padding)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x6c61_6e65,
            low: 0,
            high: 255,
        })
        .build()
        .expect("frame")
    }

    /// Samples `points` with the scalar row sampler.
    fn scalar_row<const BPP: usize>(
        source: ValidatedLinearClampSource<'_>,
        points: impl Iterator<Item = crate::PointF>,
        count: usize,
    ) -> Vec<u8> {
        let mut expected = vec![0u8; count * BPP];
        let mut sampler = source.row_sampler::<BPP>();
        for (point, pixel) in points.zip(expected.chunks_exact_mut(BPP)) {
            sampler
                .write_point::<true>(point, pixel)
                .expect("row sampler");
        }
        expected
    }

    fn lane_samples_match<const BPP: usize>(format: FixtureFormat, padding: usize) {
        let (width, height) = (37usize, 9usize);
        let frame = noise_frame(format, width, height, padding);
        let source = ValidatedLinearClampSource::new::<BPP>(&frame, width, height).expect("source");
        // Fractions of every quarter and arbitrary ones, over and past each
        // edge, plus the largest magnitudes the lanes take.
        let points: Vec<crate::PointF> = (0..1200)
            .map(|index| {
                let fraction = [0.0f32, 0.25, 0.5, 0.75, 0.1, 0.999_999, 0.37][index % 7];
                crate::PointF {
                    x: (index % 47) as f32 - 4.0 + fraction,
                    y: ((index / 7) % 15) as f32 - 3.0 + [0.0f32, 0.5, 0.3, 0.8][index % 4],
                }
            })
            .chain([
                crate::PointF {
                    x: 8_388_607.0,
                    y: -8_388_607.0,
                },
                crate::PointF {
                    x: -8_388_607.5,
                    y: 8_388_607.5,
                },
            ])
            .collect();
        let xs: Vec<f32> = points.iter().map(|point| point.x).collect();
        let ys: Vec<f32> = points.iter().map(|point| point.y).collect();
        for count in (0..70).chain([255, 256, 257, points.len()]) {
            let expected = scalar_row::<BPP>(source, points[..count].iter().copied(), count);
            let mut actual = vec![0xa5; count * BPP];
            let span = SpanPoints {
                xs: &xs[..count],
                ys: &ys[..count],
            };
            source
                .write_span_on_lanes::<BPP>(span, &mut actual)
                .expect("finite points");
            assert_eq!(actual, expected, "BPP={BPP} count={count}");
            // The row driver agrees whichever route it takes.
            let mut row = vec![0x5a; count * BPP];
            let mut next = points[..count].iter().copied();
            source
                .write_row::<BPP, true>(&mut row, || next.next().expect("point"))
                .expect("row");
            assert_eq!(row, expected, "BPP={BPP} count={count}");
        }
        let mut dst = [0u8; 4];
        let span = SpanPoints {
            xs: &[f32::NAN],
            ys: &[0.0],
        };
        assert!(source.write_span_on_lanes::<BPP>(span, &mut dst).is_none());
        assert!(
            source
                .write_row::<BPP, true>(&mut dst[..BPP], || crate::PointF {
                    x: f32::NAN,
                    y: 0.0
                })
                .is_err()
        );
    }

    /// Prints 1080p lane timings of shear, keystone and map rows; run with
    /// `--release -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing; run with --ignored --nocapture in release"]
    #[allow(clippy::print_stdout)]
    fn time_lane_rows() {
        use crate::warp::{
            AffineRowPoints, FixedAffine2d, FixedPerspective3d, PerspectiveRowPoints,
        };
        use std::time::Instant;
        let (width, height) = (1920usize, 1080usize);
        fn best(mut run: impl FnMut()) -> f64 {
            let mut best = f64::MAX;
            for _ in 0..7 {
                let start = Instant::now();
                run();
                best = best.min(start.elapsed().as_secs_f64() * 1e6);
            }
            best
        }
        fn time<const BPP: usize>(format: FixtureFormat, width: usize, height: usize) {
            let frame = noise_frame(format, width, height, 0);
            let source =
                ValidatedLinearClampSource::new::<BPP>(&frame, width, height).expect("source");
            let mut dst = vec![0u8; width * BPP];
            // The Myra shear and keystone in 16.16.
            let shear = FixedAffine2d {
                m00: 65_536,
                m01: 2_048,
                m02: 475_136,
                m10: -1_024,
                m11: 65_536,
                m12: -311_296,
            };
            let affine = best(|| {
                for y in 0..height as i64 {
                    let points = AffineRowPoints::new(
                        width,
                        shear.m01 * y + shear.m02,
                        shear.m11 * y + shear.m12,
                        shear,
                    )
                    .expect("row");
                    source
                        .write_lanes::<BPP, _>(points, &mut dst)
                        .expect("lanes");
                }
            });
            let keystone = FixedPerspective3d {
                m00: 65_536,
                m01: 2_048,
                m02: 475_136,
                m10: -1_024,
                m11: 65_536,
                m12: -311_296,
                m20: 8,
                m21: -4,
                m22: 65_536,
            };
            let perspective = best(|| {
                for y in 0..height as i64 {
                    let points = PerspectiveRowPoints::new(
                        width,
                        keystone.m01 * y + keystone.m02,
                        keystone.m11 * y + keystone.m12,
                        keystone.m21 * y + keystone.m22,
                        keystone,
                    )
                    .expect("row");
                    source
                        .write_lanes::<BPP, _>(points, &mut dst)
                        .expect("lanes");
                }
            });
            let xs: Vec<f32> = (0..width).map(|x| x as f32 * 0.97 + 3.3).collect();
            let rows: Vec<Vec<f32>> = (0..height)
                .map(|y| {
                    (0..width)
                        .map(|x| y as f32 * 1.01 + (x % 7) as f32 * 0.3)
                        .collect()
                })
                .collect();
            let map = best(|| {
                for ys in &rows {
                    for (xs, (ys, dst)) in xs
                        .chunks(256)
                        .zip(ys.chunks(256).zip(dst.chunks_mut(256 * BPP)))
                    {
                        source
                            .write_lanes::<BPP, _>(SpanPoints { xs, ys }, dst)
                            .expect("lanes");
                    }
                }
            });
            println!(
                "BPP {BPP}: affine {affine:.0} us, perspective {perspective:.0} us, map {map:.0} us"
            );
        }
        time::<1>(FixtureFormat::Grey, width, height);
        time::<3>(FixtureFormat::Rgb3, width, height);
        time::<4>(FixtureFormat::Rgba, width, height);
    }

    #[test]
    fn generated_affine_and_perspective_rows_match_the_row_sampler() {
        for padding in [0, 3] {
            generated_rows_match::<1>(FixtureFormat::Grey, padding);
            generated_rows_match::<3>(FixtureFormat::Rgb3, padding);
            generated_rows_match::<4>(FixtureFormat::Rgba, padding);
        }
    }

    fn generated_rows_match<const BPP: usize>(format: FixtureFormat, padding: usize) {
        use crate::warp::{
            AffineRowPoints, FixedAffine2d, FixedPerspective3d, PerspectiveRowPoints,
            fixed_affine_point, fixed_perspective_point,
        };
        let (width, height) = (29usize, 11usize);
        let frame = noise_frame(format, width, height, padding);
        let source = ValidatedLinearClampSource::new::<BPP>(&frame, width, height).expect("source");
        let counts = || (0..70).chain([255, 256, 257]);
        // Shears, scales, reversed steps and rows starting outside the frame,
        // in 16.16 fixed point.
        let affine = [
            (65_536, 13_107, -9_000, -3_276, 65_536, 40_000),
            (-47_000, 0, 30 << 16, 7_000, 70_000, -2 << 16),
            (1 << 16, 0, 1 << 15, 0, 0, 5 << 16),
            (3_333, -65_536, 2_000_000, 91_000, 1_234, -700_000),
        ];
        for (m00, m01, m02, m10, m11, m12) in affine {
            let fixed = FixedAffine2d {
                m00,
                m01,
                m02,
                m10,
                m11,
                m12,
            };
            for dy in [0i64, 4, 17] {
                for count in counts() {
                    let (x, y) = (m01 * dy + m02, m11 * dy + m12);
                    let points = AffineRowPoints::new(count, x, y, fixed).expect("i32 row");
                    let expected = scalar_row::<BPP>(
                        source,
                        (0..count as i64).map(|k| fixed_affine_point(x + k * m00, y + k * m10)),
                        count,
                    );
                    let mut actual = vec![0xa5; count * BPP];
                    source
                        .write_lanes::<BPP, _>(points, &mut actual)
                        .expect("lanes");
                    assert_eq!(actual, expected, "BPP={BPP} affine count={count} dy={dy}");
                }
            }
        }
        // A keystone, a steep one whose quotients leave the frame by far,
        // and a mirrored denominator.
        let perspective = [
            [
                [70_000, 9_000, -30_000],
                [1_000, 66_000, 20_000],
                [300, 900, 65_536],
            ],
            [[65_536, 0, 0], [0, 65_536, 0], [-4_000, 0, 65_536 * 40]],
            [
                [-65_536, 2_000, 1 << 20],
                [-500, -65_536, 3 << 19],
                [-10, -20, -65_536],
            ],
        ];
        let mut perspective_rows = 0;
        for m in perspective {
            let fixed = FixedPerspective3d {
                m00: m[0][0],
                m01: m[0][1],
                m02: m[0][2],
                m10: m[1][0],
                m11: m[1][1],
                m12: m[1][2],
                m20: m[2][0],
                m21: m[2][1],
                m22: m[2][2],
            };
            for dy in [0i64, 5, 13] {
                for count in counts() {
                    let (x, y, w) = (
                        m[0][1] * dy + m[0][2],
                        m[1][1] * dy + m[1][2],
                        m[2][1] * dy + m[2][2],
                    );
                    let Some(points) = PerspectiveRowPoints::new(count, x, y, w, fixed) else {
                        continue;
                    };
                    perspective_rows += 1;
                    let expected = scalar_row::<BPP>(
                        source,
                        (0..count as i64).map(|k| {
                            fixed_perspective_point(
                                x + k * m[0][0],
                                y + k * m[1][0],
                                w + k * m[2][0],
                            )
                        }),
                        count,
                    );
                    let mut actual = vec![0xa5; count * BPP];
                    source
                        .write_lanes::<BPP, _>(points, &mut actual)
                        .expect("lanes");
                    assert_eq!(
                        actual, expected,
                        "BPP={BPP} perspective count={count} dy={dy}"
                    );
                }
            }
        }
        assert!(
            perspective_rows > 3 * 3 * 70,
            "{perspective_rows} perspective rows"
        );
        // Rows whose values leave `i32`, or whose denominator crosses zero,
        // stay on the scalar rows.
        let wide = FixedAffine2d {
            m00: 1 << 30,
            m01: 0,
            m02: 0,
            m10: 0,
            m11: 0,
            m12: 0,
        };
        assert!(AffineRowPoints::new(3, 0, 0, wide).is_none());
        let crossing = FixedPerspective3d {
            m00: 65_536,
            m01: 0,
            m02: 0,
            m10: 0,
            m11: 65_536,
            m12: 0,
            m20: -65_536,
            m21: 0,
            m22: 65_536,
        };
        assert!(PerspectiveRowPoints::new(3, 0, 0, 65_536, crossing).is_none());
    }
}
