use super::*;

/// Prevalidated first-plane source for nearest-neighbor Clamp sampling.
///
/// The public warp/remap facades validate the frame before reaching this
/// helper. Keeping the row geometry here lets the hot pixel loop avoid the
/// general border sampler and cache a coherent source row without weakening
/// the safe row abstraction.
#[derive(Clone, Copy)]
pub(crate) struct ValidatedNearestClampSource<'a> {
    data: &'a [u8],
    stride: usize,
    width: usize,
    height: usize,
    /// Whether rows of float coordinates (perspective quotients and dense
    /// maps) take the vector lanes: everywhere but the portable arrays,
    /// where the perspective lanes measured 0.92-1.0x of the scalar sampler
    /// (Myra keystone cells, x86-64). Keystone rows measured 4.9-5.3x
    /// faster on AVX2 and 2.7-3x on `wide`, dense checker remaps 1.25-1.33x
    /// and 1.02-1.06x; reading maps of float points interleaved made those
    /// another 1.14-1.36x faster on AVX2 and 1.15-1.17x on `wide` (the
    /// arrays measured 0.4x). Affine rows take the lanes on every backend.
    float_lanes: bool,
}

impl<'a> ValidatedNearestClampSource<'a> {
    pub(crate) fn new<const BPP: usize>(
        plane: &'a eidos_core::PlaneView<'_>,
        width: usize,
        height: usize,
    ) -> EidosResult<Self> {
        if !matches!(BPP, 1 | 3 | 4) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "nearest Clamp sampling supports one, three, or four bytes per pixel",
            });
        }
        if width == 0 || height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source coordinate is outside a sampleable frame",
            });
        }
        let row_bytes = width
            .checked_mul(BPP)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "warp source pixel byte offset overflowed",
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
            float_lanes: nearest_float_lanes(),
        })
    }

    #[inline(always)]
    pub(crate) fn row_sampler<const BPP: usize>(self) -> NearestClampRowSampler<'a, BPP> {
        debug_assert!(matches!(BPP, 1 | 3 | 4));
        NearestClampRowSampler {
            source: self,
            direct_x_upper: if BPP == 3 && self.width <= (1 << 23) {
                self.width as f32 - 0.5
            } else {
                0.0
            },
            cached_y: usize::MAX,
            cached_row_start: 0,
            cached_y_lower: f32::INFINITY,
            cached_y_upper: f32::NEG_INFINITY,
        }
    }
}

impl ValidatedNearestClampSource<'_> {
    /// Writes one destination row from a dense map row in two passes per
    /// 256-point chunk: index math, then a gather, and returns the backend
    /// that wrote most of it. Where [`Self::float_lanes`] holds, the map is
    /// split into coordinate spans and the index math runs on the vector
    /// lanes; otherwise it is branch-free scalar code the compiler
    /// vectorizes. Results match [`NearestClampRowSampler::write_point`]
    /// exactly: rounding is half away from zero, Clamp is applied in the
    /// float domain (rounding is monotonic, so this commutes), and a
    /// non-finite coordinate returns the same error after writing every
    /// earlier pixel.
    ///
    /// `coordinates`, where given, are the map row's points as interleaved
    /// `x, y` floats, which [`Self::write_interleaved_row`] reads directly.
    #[allow(unsafe_code)]
    pub(crate) fn write_dense_row<const BPP: usize, T>(
        self,
        points: &[T],
        point: impl Fn(&T) -> PointF,
        coordinates: Option<&[f32]>,
        dst: &mut [u8],
    ) -> EidosResult<CvBackendKind> {
        const CHUNK: usize = 256;
        let exact = self.width <= 1 << 23
            && self.height <= 1 << 23
            && u32::try_from(self.data.len()).is_ok();
        if !exact {
            let mut sampler = self.row_sampler::<BPP>();
            for (map_point, dst_pixel) in points.iter().zip(dst.chunks_exact_mut(BPP)) {
                sampler.write_point(point(map_point), dst_pixel)?;
            }
            return Ok(CvBackendKind::ScalarSpecialized);
        }
        let (mut lane_pixels, mut lane_backend) = (0, CvBackendKind::ScalarSpecialized);
        if let Some(coordinates) = coordinates
            && self.float_lanes
            && let Some((written, backend)) = self.write_interleaved_row::<BPP>(coordinates, dst)
        {
            (lane_pixels, lane_backend) = (written, backend);
        }
        let total = points.len();
        if lane_pixels == total {
            // Nothing is left for the chunk arrays below, which are not free
            // to zero on every row.
            return Ok(lane_backend);
        }
        // The rest starts at the first chunk holding a non-finite point.
        let (points, dst) = (&points[lane_pixels..], &mut dst[lane_pixels * BPP..]);
        let x_max = (self.width - 1) as f32;
        let y_max = (self.height - 1) as f32;
        // `new` proved the last row's extent fits `data`, which fits `u32`.
        let stride = self.stride as u32;
        let mut offsets = [0u32; CHUNK];
        let (mut xs, mut ys) = ([0f32; CHUNK], [0f32; CHUNK]);
        for (chunk, dst_chunk) in points.chunks(CHUNK).zip(dst.chunks_mut(CHUNK * BPP)) {
            if self.float_lanes {
                let mut finite = true;
                for ((x, y), map_point) in xs.iter_mut().zip(&mut ys).zip(chunk) {
                    let PointF { x: map_x, y: map_y } = point(map_point);
                    finite &= map_x.is_finite() & map_y.is_finite();
                    (*x, *y) = (map_x, map_y);
                }
                let span = SpanPoints {
                    xs: &xs[..chunk.len()],
                    ys: &ys[..chunk.len()],
                };
                // A non-finite chunk takes the scalar pass, which reports it.
                if finite && let Some(backend) = self.write_lane_row::<BPP, _>(span, dst_chunk) {
                    lane_pixels += chunk.len();
                    lane_backend = backend;
                    continue;
                }
            }
            let mut finite = true;
            for (offset, map_point) in offsets.iter_mut().zip(chunk) {
                let PointF { x, y } = point(map_point);
                finite &= x.is_finite() & y.is_finite();
                // `max` returns the non-NaN operand, so both values land in
                // `0.0..=max` even for NaN or infinity.
                let sx = round_half_up_nonnegative(x.max(0.0).min(x_max));
                let sy = round_half_up_nonnegative(y.max(0.0).min(y_max));
                *offset = sy * stride + sx * BPP as u32;
            }
            if !finite {
                // Keep the serial contract: pixels before the first invalid
                // coordinate are written, then the error is returned.
                let mut sampler = self.row_sampler::<BPP>();
                for (map_point, dst_pixel) in chunk.iter().zip(dst_chunk.chunks_exact_mut(BPP)) {
                    sampler.write_point(point(map_point), dst_pixel)?;
                }
                unreachable!("a non-finite coordinate always fails write_point");
            }
            for (dst_pixel, &offset) in dst_chunk.chunks_exact_mut(BPP).zip(&offsets) {
                // SAFETY: `sx <= width - 1` and `sy <= height - 1`, and `new`
                // proved `(height - 1) * stride + width * BPP <= data.len()`,
                // so `offset..offset + BPP` is inside `data`.
                let source = unsafe {
                    self.data
                        .get_unchecked(offset as usize..offset as usize + BPP)
                };
                dst_pixel.copy_from_slice(source);
            }
        }
        Ok(if 2 * lane_pixels > total {
            lane_backend
        } else {
            CvBackendKind::ScalarSpecialized
        })
    }
}

/// Whether nearest rows of float coordinates take the vector lanes, per
/// [`ValidatedNearestClampSource::float_lanes`].
pub(crate) fn nearest_float_lanes() -> bool {
    crate::helpers::dispatched_backend() != CvBackendKind::ScalarSpecialized
}

impl ValidatedNearestClampSource<'_> {
    /// Writes a row of nearest samples at `points` and returns the backend,
    /// or `None` without writing where the plane is too large for 32-bit
    /// offsets or exact float coordinates, or float rows stay scalar on
    /// this backend. The source offsets of each 256-point chunk are
    /// computed on the vector lanes, then the pixels are copied one at a
    /// time. Affine rows measured 3-5.5x faster than the scalar sampler on
    /// AVX2, 2.5-3.3x on `wide` and 2.5-3x on the portable arrays (Myra
    /// shear cells).
    pub(crate) fn write_lane_row<const BPP: usize, P: NearestLanePoints>(
        self,
        points: P,
        dst: &mut [u8],
    ) -> Option<CvBackendKind> {
        use eidos_frame::vector::{I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};
        const CHUNK: usize = 256;
        if self.data.len() > i32::MAX as usize
            || self.width > 1 << 23
            || self.height > 1 << 23
            || (P::FLOAT && !self.float_lanes)
        {
            return None;
        }
        struct Job<'a, P, const BPP: usize> {
            source: ValidatedNearestClampSource<'a>,
            points: P,
            dst: &'a mut [u8],
        }
        impl<P: NearestLanePoints, const BPP: usize> U8Kernel for Job<'_, P, BPP> {
            type Output = ();
            #[inline(always)]
            fn run<V: U8x>(self) {
                let len = self.points.len().min(self.dst.len() / BPP);
                let mut offsets = [0i32; CHUNK];
                for start in (0..len).step_by(CHUNK) {
                    let count = CHUNK.min(len - start);
                    let full = count / V::LANES * V::LANES;
                    for index in (0..full).step_by(V::LANES) {
                        V::store_i32_wide(self.offsets::<V>(start + index), &mut offsets[index..]);
                    }
                    for index in full..count {
                        Lane1::store_i32_wide(
                            self.offsets::<Lane1>(start + index),
                            &mut offsets[index..],
                        );
                    }
                    self.source.copy_offsets::<BPP>(
                        &offsets[..count],
                        &mut self.dst[start * BPP..(start + count) * BPP],
                    );
                }
            }
        }
        impl<P: NearestLanePoints, const BPP: usize> Job<'_, P, BPP> {
            /// The source byte offsets of points `index..index + LANES`.
            #[inline(always)]
            fn offsets<V: U8x>(&self, index: usize) -> [[I32Of<V>; 2]; 2] {
                type I<V> = I32Of<V>;
                let [[[x0, x1], [x2, x3]], [[y0, y1], [y2, y3]]] = self.points.pixels::<V>(
                    index,
                    self.source.width as i32 - 1,
                    self.source.height as i32 - 1,
                );
                let (stride, bpp) = (
                    I::<V>::splat(self.source.stride as i32),
                    I::<V>::splat(BPP as i32),
                );
                [
                    [
                        y0.wrapping_mul(stride).wrapping_add(x0.wrapping_mul(bpp)),
                        y1.wrapping_mul(stride).wrapping_add(x1.wrapping_mul(bpp)),
                    ],
                    [
                        y2.wrapping_mul(stride).wrapping_add(x2.wrapping_mul(bpp)),
                        y3.wrapping_mul(stride).wrapping_add(x3.wrapping_mul(bpp)),
                    ],
                ]
            }
        }
        let ((), backend) = dispatch(Job::<P, BPP> {
            source: self,
            points,
            dst,
        });
        Some(backend)
    }

    /// Copies the source pixels at byte `offsets` to `dst`, with one bounds
    /// proof for the whole chunk instead of a check per pixel: a coordinate
    /// bug panics here before any read.
    #[inline(always)]
    fn copy_offsets<const BPP: usize>(self, offsets: &[i32], dst: &mut [u8]) {
        let (mut lowest, mut highest) = (0i32, 0i32);
        for &offset in offsets {
            lowest = lowest.min(offset);
            highest = highest.max(offset);
        }
        assert!(
            lowest >= 0 && highest as usize + BPP <= self.data.len(),
            "nearest lane offset outside the source plane"
        );
        for (pixel, &offset) in dst.chunks_exact_mut(BPP).zip(offsets) {
            self.copy_pixel_in_bounds::<BPP>(offset as usize, pixel);
        }
    }

    /// Writes a row of nearest samples at the interleaved `x, y` map
    /// floats `coordinates`, one per `BPP`-byte pixel of `dst`, and returns
    /// how many it wrote and the backend, or `None` without writing where
    /// the plane is too large for 16-bit pixel indices and strides. It
    /// stops before the first 256-point chunk holding a non-finite
    /// coordinate.
    ///
    /// Reading the map as it lies skips the split into coordinate spans:
    /// each register of interleaved floats is checked, clamped and rounded
    /// like [`SpanPoints`], narrowed to 16-bit `x, y` pairs and turned into
    /// byte offsets with one multiply-add of the pairs by `(BPP, stride)`.
    pub(crate) fn write_interleaved_row<const BPP: usize>(
        self,
        coordinates: &[f32],
        dst: &mut [u8],
    ) -> Option<(usize, CvBackendKind)> {
        use super::lane_points::round_clamped;
        use eidos_frame::vector::{F32Of, F32x, I16x, I32Of, I32x, U8Kernel, U8x, dispatch};
        const CHUNK: usize = 256;
        if self.data.len() > i32::MAX as usize
            || self.width > i16::MAX as usize
            || self.height > i16::MAX as usize
            || self.stride > i16::MAX as usize
        {
            return None;
        }
        struct Job<'a, const BPP: usize> {
            source: ValidatedNearestClampSource<'a>,
            coordinates: &'a [f32],
            dst: &'a mut [u8],
        }
        impl<const BPP: usize> U8Kernel for Job<'_, BPP> {
            type Output = usize;
            #[inline(always)]
            fn run<V: U8x>(self) -> usize {
                let len = (self.coordinates.len() / 2).min(self.dst.len() / BPP);
                // A register of floats holds `LANES / 2` points.
                let block = V::LANES / 2;
                if block < 2 {
                    return 0;
                }
                let source = self.source;
                let (x_max, y_max) = ((source.width - 1) as f32, (source.height - 1) as f32);
                let mut pattern = [0f32; 32];
                let mut weights = [0i16; 32];
                for (limit, weight) in pattern.chunks_exact_mut(2).zip(weights.chunks_exact_mut(2))
                {
                    limit.copy_from_slice(&[x_max, y_max]);
                    weight.copy_from_slice(&[BPP as i16, source.stride as i16]);
                }
                let limits = V::load_f32_wide(&pattern);
                let weights = <V::I16 as I16x>::load(&weights);
                let zero = F32Of::<V>::splat(0.0);
                // Rounded `x, y` pairs, then byte offsets, of a chunk.
                let mut pairs = [0i16; 2 * CHUNK];
                let mut offsets = [0i32; CHUNK];
                for start in (0..len).step_by(CHUNK) {
                    let count = CHUNK.min(len - start);
                    let full = count / block * block;
                    // All-ones lanes while every coordinate is finite.
                    let mut finite = I32Of::<V>::all_ones();
                    for index in (0..full).step_by(block) {
                        let floats = V::load_f32_wide(&self.coordinates[2 * (start + index)..]);
                        let mut parts = [<V::I16 as I16x>::splat(0); 2];
                        for (part, (floats, limits)) in
                            parts.iter_mut().zip(floats.iter().zip(&limits))
                        {
                            let mut rounded = [I32Of::<V>::splat(0); 2];
                            for ((value, &coordinate), &limit) in
                                rounded.iter_mut().zip(floats).zip(limits)
                            {
                                // `c - c` is zero exactly when `c` is finite.
                                finite = finite.and(coordinate.sub(coordinate).eq_mask(zero));
                                *value = round_clamped::<V>(coordinate, limit);
                            }
                            *part = <V::I16 as I16x>::narrow_sat(rounded);
                        }
                        V::store_i16_wide(parts, &mut pairs[2 * index..]);
                    }
                    // Pairs are now in point order: one multiply-add of each
                    // by `(BPP, stride)` gives the offsets.
                    let pair_lanes = <V::I16 as I16x>::LANES;
                    for index in (0..2 * full).step_by(pair_lanes) {
                        <V::I16 as I16x>::load(&pairs[index..])
                            .mul_add_pairs(weights)
                            .store(&mut offsets[index / 2..]);
                    }
                    let mut lanes = [0i32; 8];
                    finite.store(&mut lanes);
                    let mut all_finite = lanes[..I32Of::<V>::LANES].iter().all(|&lane| lane == -1);
                    for (index, offset) in offsets[full..count].iter_mut().enumerate() {
                        let at = 2 * (start + full + index);
                        let (x, y) = (self.coordinates[at], self.coordinates[at + 1]);
                        all_finite &= x.is_finite() & y.is_finite();
                        let sx = round_half_up_nonnegative(x.max(0.0).min(x_max));
                        let sy = round_half_up_nonnegative(y.max(0.0).min(y_max));
                        *offset = (sy * source.stride as u32 + sx * BPP as u32) as i32;
                    }
                    if !all_finite {
                        return start;
                    }
                    source.copy_offsets::<BPP>(
                        &offsets[..count],
                        &mut self.dst[start * BPP..(start + count) * BPP],
                    );
                }
                len
            }
        }
        let (written, backend) = dispatch(Job::<BPP> {
            source: self,
            coordinates,
            dst,
        });
        Some((written, backend))
    }

    /// Copies the source pixel at byte `offset`. The caller must have checked
    /// `offset + BPP <= data.len()`; `copy_offsets` asserts that once per
    /// chunk of offsets.
    #[inline(always)]
    #[allow(unsafe_code)]
    fn copy_pixel_in_bounds<const BPP: usize>(self, offset: usize, dst: &mut [u8]) {
        debug_assert!(offset + BPP <= self.data.len());
        // SAFETY: the caller asserted `offset + BPP <= data.len()` for every
        // offset in the chunk before copying.
        let source = unsafe { self.data.get_unchecked(offset..offset + BPP) };
        dst.copy_from_slice(source);
    }
}

/// Rounds a value in `0.0..2^23` half up, exactly: the truncation and the
/// fractional part are both exact in `f32` over that range.
#[inline(always)]
#[allow(unsafe_code)]
fn round_half_up_nonnegative(value: f32) -> u32 {
    debug_assert!((0.0..8_388_608.0).contains(&value));
    // SAFETY: callers clamp into `0.0..2^23`, which is finite and in range, so
    // the unchecked conversion avoids saturating fixups and vectorizes.
    let truncated = unsafe { value.to_int_unchecked::<i32>() };
    (truncated + i32::from(value - truncated as f32 >= 0.5)) as u32
}

/// Row-local nearest Clamp sampler.
///
/// Arbitrary maps still work, while the common case where mapped y remains
/// coherent performs one checked source-row lookup per run instead of one per
/// output pixel.
pub(crate) struct NearestClampRowSampler<'a, const BPP: usize> {
    source: ValidatedNearestClampSource<'a>,
    direct_x_upper: f32,
    cached_y: usize,
    cached_row_start: usize,
    cached_y_lower: f32,
    cached_y_upper: f32,
}

impl<const BPP: usize> NearestClampRowSampler<'_, BPP> {
    #[inline(always)]
    #[allow(unsafe_code)]
    pub(crate) fn write_point(&mut self, point: PointF, dst: &mut [u8]) -> EidosResult<()> {
        let sx = if BPP == 3 && point.x >= 0.0 && point.x < self.direct_x_upper {
            // `direct_x_upper` is enabled only while every integer and
            // half-integer through `width - 0.5` is exactly representable.
            // The ordered comparisons reject non-finite values and prove the
            // truncating conversion and rounded result are both in range.
            let truncated = unsafe { point.x.to_int_unchecked::<i32>() };
            (truncated + i32::from(point.x - truncated as f32 >= 0.5)) as usize
        } else {
            let Some(sx) = round_clamp_coordinate(point.x, self.source.width) else {
                return invalid_nearest_clamp_coordinate();
            };
            sx
        };
        let sy = if point.y >= self.cached_y_lower && point.y < self.cached_y_upper {
            self.cached_y
        } else {
            let Some(sy) = round_clamp_coordinate(point.y, self.source.height) else {
                return invalid_nearest_clamp_coordinate();
            };
            sy
        };
        self.write_clamped(sx, sy, dst);
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn write_integer(&mut self, x: i32, y: i32, dst: &mut [u8]) {
        let (sx, sy) = if x >= 0
            && y >= 0
            && (x as usize) < self.source.width
            && (y as usize) < self.source.height
        {
            (x as usize, y as usize)
        } else {
            nearest_clamp_border_coordinates(x, y, self.source.width, self.source.height)
        };
        self.write_clamped(sx, sy, dst);
    }

    #[inline(always)]
    #[allow(unsafe_code)]
    fn write_clamped(&mut self, sx: usize, sy: usize, dst: &mut [u8]) {
        debug_assert_eq!(dst.len(), BPP);
        debug_assert!(sx < self.source.width);
        debug_assert!(sy < self.source.height);

        if sy != self.cached_y {
            // `new` proves `(height - 1) * stride + width * BPP`
            // fits both `usize` and the first-plane backing. `sy < height`, so
            // this multiplication cannot overflow and selects a valid row.
            self.cached_row_start = sy * self.source.stride;
            self.cached_y = sy;
            (self.cached_y_lower, self.cached_y_upper) =
                nearest_clamp_coordinate_interval(sy, self.source.height)
                    .unwrap_or((f32::INFINITY, f32::NEG_INFINITY));
        }

        // Both the hot inside branch and the cold Clamp branch prove
        // `sx < width`. Together with the checked `width * BPP` and validated
        // last-row extent in `new`, `source_offset..source_offset + BPP` lies
        // inside `data`. A direct fixed-width read is used because safe slice
        // formation retained per-pixel bounds/error machinery in release
        // codegen even after the same operation-wide validation.
        let source_offset = self.cached_row_start + sx * BPP;
        unsafe {
            let source = self.source.data.as_ptr().add(source_offset);
            match BPP {
                1 => {
                    dst[0] = source.read();
                }
                3 => {
                    // Two unaligned bytes plus the tail preserve the raw
                    // packed order on either endian while cutting the common
                    // packed-3 path from three loads/stores to two.
                    let destination = dst.as_mut_ptr();
                    destination
                        .cast::<u16>()
                        .write_unaligned(source.cast::<u16>().read_unaligned());
                    destination.add(2).write(source.add(2).read());
                }
                4 => {
                    dst[0] = source.read();
                    dst[1] = source.add(1).read();
                    dst[2] = source.add(2).read();
                    dst[3] = source.add(3).read();
                }
                _ => unreachable!("BPP is validated when the sampler is constructed"),
            }
        }
    }
}

/// Validates, rounds, and clamps a coordinate to a prevalidated source axis.
///
/// This is equivalent to `(value.round() as i32)` followed by Clamp border
/// handling, but it never materializes a signed out-of-bounds coordinate. The
/// regular positive range is decoded as exact Q24 from its IEEE-754 fields so
/// the hot scalar path avoids a dependent float-to-int-to-float round trip.
#[inline(always)]
fn round_clamp_coordinate(value: f32, len: usize) -> Option<usize> {
    debug_assert!(len > 0);

    let bits = value.to_bits();
    let exponent = (bits >> 23) & 0xff;
    if exponent >= 158 {
        if exponent == 0xff {
            return None;
        }
        if bits & 0x8000_0000 != 0 {
            return Some(0);
        }
        return Some((len - 1).min(i32::MAX as usize));
    }
    if (bits as i32) < 0x3f00_0000_i32 {
        return Some(0);
    }

    // Here `value` is positive, finite, and in `0.5..2^31`. Reconstructing
    // `value * 2^24` is exact and fits in 55 bits. Adding half a Q24 unit then
    // shifting implements positive half-away rounding exactly.
    let significand = (bits & 0x007f_ffff) | 0x0080_0000;
    let fixed_q24 = (significand as u64) << (exponent - 126);
    let rounded = ((fixed_q24 + 0x0080_0000) >> 24) as usize;
    Some(rounded.min(len - 1))
}

/// Returns the exact finite-coordinate interval that rounds and clamps to
/// `index`. Half-integer boundaries remain representable while `len <= 2^23`;
/// larger axes conservatively disable interval reuse.
#[inline(always)]
fn nearest_clamp_coordinate_interval(index: usize, len: usize) -> Option<(f32, f32)> {
    debug_assert!(len > 0);
    debug_assert!(index < len);

    if len > (1 << 23) {
        return None;
    }
    if len == 1 {
        return Some((-f32::MAX, f32::INFINITY));
    }
    if index == 0 {
        return Some((-f32::MAX, 0.5));
    }
    if index + 1 == len {
        return Some((index as f32 - 0.5, f32::INFINITY));
    }
    Some((index as f32 - 0.5, index as f32 + 0.5))
}

#[cold]
#[inline(never)]
fn nearest_clamp_border_coordinates(x: i32, y: i32, width: usize, height: usize) -> (usize, usize) {
    (
        clamp_nearest_coordinate(x, width),
        clamp_nearest_coordinate(y, height),
    )
}

#[inline(always)]
fn clamp_nearest_coordinate(value: i32, len: usize) -> usize {
    if value <= 0 {
        0
    } else {
        (value as usize).min(len - 1)
    }
}

#[cold]
#[inline(never)]
fn invalid_nearest_clamp_coordinate() -> EidosResult<()> {
    Err(EidosError::InvalidFrameDescriptor {
        reason: "warp source coordinate is outside a sampleable frame",
    })
}

#[cfg(test)]
mod tests {
    use super::{
        ValidatedNearestClampSource, nearest_clamp_coordinate_interval, round_clamp_coordinate,
    };
    use eidos_core::FrameLeaseCompat as _;
    use eidos_test_fixtures::{FixtureSize, FrameFixture};

    #[test]
    fn prevalidated_source_rejects_zero_geometry() {
        let frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .build()
        .expect("frame");

        assert!(ValidatedNearestClampSource::new::<1>(&frame.planes()[0], 0, 1).is_err());
        assert!(ValidatedNearestClampSource::new::<1>(&frame.planes()[0], 1, 0).is_err());
    }

    #[test]
    fn checked_direct_round_clamp_matches_rust_round_cast_at_boundaries() {
        let mut values = vec![
            -f32::MAX,
            i32::MIN as f32,
            -16_777_216.0,
            -2.5,
            -1.5,
            -0.5,
            -0.0,
            0.0,
            0.5,
            1.5,
            2.5,
            16_777_216.0,
            i32::MAX as f32,
            f32::MAX,
        ];
        for boundary in [
            16_777_216.0f32,
            16_777_217usize as f32,
            16_777_219usize as f32,
            2_147_483_648.0,
        ] {
            let bits = boundary.to_bits();
            values.push(f32::from_bits(bits - 1));
            values.push(boundary);
            values.push(f32::from_bits(bits + 1));
        }
        for &boundary in &[-2.5f32, -1.5, -0.5, 0.5, 1.5, 2.5] {
            let bits = boundary.to_bits();
            values.push(f32::from_bits(bits - 1));
            values.push(f32::from_bits(bits + 1));
        }
        for exponent in 0..=254u32 {
            for significand in [0, 1, 0x003f_ffff, 0x0040_0000, 0x007f_fffe, 0x007f_ffff] {
                values.push(f32::from_bits((exponent << 23) | significand));
                values.push(f32::from_bits(0x8000_0000 | (exponent << 23) | significand));
            }
        }
        for exponent in -126..=30 {
            let magnitude = 2.0f32.powi(exponent);
            for numerator in -1024..=1024 {
                values.push(numerator as f32 * magnitude);
            }
        }
        let mut state = 0x6d2b_79f5u32;
        for _ in 0..100_000 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let value = f32::from_bits(state);
            if value.is_finite() {
                values.push(value);
            }
        }

        let lengths = [
            1usize,
            2,
            3,
            17,
            4096,
            16_777_218,
            16_777_220,
            i32::MAX as usize,
            i32::MAX as usize + 2,
        ];
        for len in lengths {
            for &value in &values {
                let rounded = value.round() as i32;
                let expected = if rounded <= 0 {
                    0
                } else {
                    (rounded as usize).min(len - 1)
                };
                assert_eq!(
                    round_clamp_coordinate(value, len),
                    Some(expected),
                    "len={len}, value={value:?}, bits={:#010x}",
                    value.to_bits()
                );
                if let Some((lower, upper)) = nearest_clamp_coordinate_interval(expected, len) {
                    assert!(
                        value >= lower && value < upper,
                        "cached interval missed len={len}, index={expected}, value={value:?}, \
                         bits={:#010x}, interval=[{lower:?}, {upper:?})",
                        value.to_bits()
                    );
                }
            }
            for invalid in [
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::from_bits(0x7f80_0001),
                f32::from_bits(0x7fff_ffff),
                f32::from_bits(0xff80_0001),
                f32::from_bits(0xffff_ffff),
            ] {
                assert_eq!(round_clamp_coordinate(invalid, len), None);
            }
        }
    }

    #[test]
    fn dense_row_matches_point_sampler_for_every_bpp_and_edge_value() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.geometry.remap_general_nearest",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.geometry.remap_general_nearest",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.geometry.remap_general_nearest",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.geometry.remap_general_nearest",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.geometry.remap_general_nearest",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                use crate::PointF;
                use eidos_test_fixtures::{FixtureFormat, FixturePattern};

                let mut values = vec![-f32::MAX, -1e30, -1.5, -0.5, -0.49999997, -0.0, 0.0, 0.25];
                for index in [0.0f32, 1.0, 5.0, 17.0, 18.0, 19.0] {
                    for delta in [-0.5f32, 0.5] {
                        let boundary = index + delta;
                        if boundary >= 0.0 {
                            values.push(f32::from_bits(boundary.to_bits().saturating_sub(1)));
                            values.push(boundary);
                            values.push(f32::from_bits(boundary.to_bits() + 1));
                        }
                    }
                    values.push(index);
                }
                values.extend([19.49999, 19.5, 20.0, 1e30, f32::MAX]);

                for (format, bpp) in [
                    (FixtureFormat::Grey, 1usize),
                    (FixtureFormat::Rgb3, 3),
                    (FixtureFormat::Rgba, 4),
                ] {
                    let (width, height) = (20usize, 7usize);
                    let frame = FrameFixture::new(FixtureSize {
                        width: width as u32,
                        height: height as u32,
                    })
                    .format(format)
                    .stride_padding(3)
                    .pattern(FixturePattern::DeterministicNoise {
                        seed: 0x0DE5_E000,
                        low: 0,
                        high: 255,
                    })
                    .build()
                    .expect("frame");
                    // 300 points cross the 256-point chunk boundary.
                    let points: Vec<PointF> = (0..300)
                        .map(|index| PointF {
                            x: values[index % values.len()],
                            y: values[(index * 7 + 3) % values.len()],
                        })
                        .collect();
                    macro_rules! check {
                        ($bpp:literal) => {{
                            let planes = frame.planes();
                            let source =
                                ValidatedNearestClampSource::new::<$bpp>(&planes[0], width, height)
                                    .expect("source");
                            let mut expected = vec![0u8; points.len() * $bpp];
                            let mut sampler = source.row_sampler::<$bpp>();
                            for (point, pixel) in points.iter().zip(expected.chunks_exact_mut($bpp))
                            {
                                sampler.write_point(*point, pixel).expect("finite point");
                            }
                            let mut actual = vec![0u8; points.len() * $bpp];
                            source
                                .write_dense_row::<$bpp, PointF>(
                                    &points,
                                    |point| *point,
                                    None,
                                    &mut actual,
                                )
                                .expect("dense row");
                            assert_eq!(actual, expected, "bpp {}", $bpp);
                            // The interleaved route, on every backend, at every tail.
                            let interleaved = ValidatedNearestClampSource {
                                float_lanes: true,
                                ..source
                            };
                            for count in (0..70).chain([255, 256, 257, 300]) {
                                let mut actual = vec![0xa5; count * $bpp];
                                interleaved
                                    .write_dense_row::<$bpp, PointF>(
                                        &points[..count],
                                        |point| *point,
                                        Some(PointF::interleaved(&points[..count])),
                                        &mut actual,
                                    )
                                    .expect("interleaved row");
                                assert_eq!(
                                    actual,
                                    expected[..count * $bpp],
                                    "bpp {} count {count}",
                                    $bpp
                                );
                            }
                        }};
                    }
                    match bpp {
                        1 => check!(1),
                        3 => check!(3),
                        _ => check!(4),
                    }
                }
            },
        );
    }

    #[test]
    fn interleaved_rows_report_non_finite_points_after_writing_earlier_pixels() {
        use crate::PointF;
        let frame = FrameFixture::new(FixtureSize {
            width: 9,
            height: 5,
        })
        .build()
        .expect("frame");
        let planes = frame.planes();
        let source = ValidatedNearestClampSource {
            float_lanes: true,
            ..ValidatedNearestClampSource::new::<1>(&planes[0], 9, 5).expect("source")
        };
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            for at in [0usize, 5, 255, 256, 290, 299] {
                let mut points: Vec<PointF> = (0..300)
                    .map(|index| PointF {
                        x: (index % 11) as f32 - 1.25,
                        y: (index % 7) as f32 * 0.75,
                    })
                    .collect();
                if at % 2 == 0 {
                    points[at].x = bad;
                } else {
                    points[at].y = bad;
                }
                let mut expected = vec![0u8; 300];
                let mut sampler = source.row_sampler::<1>();
                for (point, pixel) in points.iter().zip(expected.chunks_exact_mut(1)) {
                    if sampler.write_point(*point, pixel).is_err() {
                        break;
                    }
                }
                let mut actual = vec![0u8; 300];
                assert!(
                    source
                        .write_dense_row::<1, PointF>(
                            &points,
                            |point| *point,
                            Some(PointF::interleaved(&points)),
                            &mut actual,
                        )
                        .is_err()
                );
                assert_eq!(actual[..at], expected[..at], "bad={bad} at={at}");
            }
        }
    }

    #[test]
    fn generated_lane_rows_match_the_point_sampler_for_every_bpp_and_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.geometry.remap_general_nearest",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.geometry.remap_general_nearest",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.geometry.remap_general_nearest",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.geometry.remap_general_nearest",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.geometry.remap_general_nearest",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for padding in [0, 3] {
                    generated_rows_match::<1>(eidos_test_fixtures::FixtureFormat::Grey, padding);
                    generated_rows_match::<3>(eidos_test_fixtures::FixtureFormat::Rgb3, padding);
                    generated_rows_match::<4>(eidos_test_fixtures::FixtureFormat::Rgba, padding);
                }
            },
        );
    }

    fn generated_rows_match<const BPP: usize>(
        format: eidos_test_fixtures::FixtureFormat,
        padding: usize,
    ) {
        use crate::warp::{
            AffineRowPoints, FixedAffine2d, FixedPerspective3d, PerspectiveRowPoints,
            fixed_perspective_point, fixed_round_to_i32,
        };
        use eidos_test_fixtures::FixturePattern;
        let (width, height) = (23usize, 13usize);
        let frame = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .format(format)
        .stride_padding(padding)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x6e65_6172,
            low: 0,
            high: 255,
        })
        .build()
        .expect("frame");
        // Every backend runs the perspective lanes here, including the one
        // that keeps them off in production.
        let planes = frame.planes();
        let source = ValidatedNearestClampSource {
            float_lanes: true,
            ..ValidatedNearestClampSource::new::<BPP>(&planes[0], width, height).expect("source")
        };
        let counts = || (0..70).chain([255, 256, 257, 600]);
        // Steps that land on exact half units, reversed steps, rows starting
        // far outside the frame, and values next to the `i32` limit.
        let affine = [
            (1 << 15, 13_107, -9 << 16, -3_276, 65_536, 40_000),
            (-47_000, 0, 30 << 16, 7_000, 70_000, -(2 << 16)),
            (1 << 16, 0, (1 << 15) - 1, 0, 0, 5 << 16),
            (3_333, -65_536, 2_000_000, 91_000, 1_234, -700_000),
            (0, 0, i32::MAX as i64 - (1 << 15), 0, 0, i32::MIN as i64),
        ];
        let mut affine_rows = 0;
        for (m00, m01, m02, m10, m11, m12) in affine {
            let fixed = FixedAffine2d {
                m00,
                m01,
                m02,
                m10,
                m11,
                m12,
            };
            for dy in [0i64, 6, 19] {
                for count in counts() {
                    let (x, y) = (m01 * dy + m02, m11 * dy + m12);
                    let Some(points) = AffineRowPoints::nearest(count, x, y, fixed) else {
                        continue;
                    };
                    affine_rows += 1;
                    let mut expected = vec![0u8; count * BPP];
                    let mut sampler = source.row_sampler::<BPP>();
                    for (k, pixel) in expected.chunks_exact_mut(BPP).enumerate() {
                        let k = k as i64;
                        sampler.write_integer(
                            fixed_round_to_i32(x + k * m00),
                            fixed_round_to_i32(y + k * m10),
                            pixel,
                        );
                    }
                    let mut actual = vec![0xa5; count * BPP];
                    source
                        .write_lane_row::<BPP, _>(points, &mut actual)
                        .expect("lanes");
                    assert_eq!(actual, expected, "BPP={BPP} affine count={count} dy={dy}");
                }
            }
        }
        assert!(affine_rows > 4 * 3 * 70, "{affine_rows} affine rows");
        // The bias would overflow `i32` here.
        let edge = FixedAffine2d {
            m00: 0,
            m01: 0,
            m02: 0,
            m10: 0,
            m11: 0,
            m12: 0,
        };
        assert!(AffineRowPoints::nearest(1, i32::MAX as i64, 0, edge).is_none());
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
            [[1 << 15, 0, 1 << 15], [0, 1 << 15, 0], [0, 0, 1 << 16]],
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
                    let mut expected = vec![0u8; count * BPP];
                    let mut sampler = source.row_sampler::<BPP>();
                    for (k, pixel) in expected.chunks_exact_mut(BPP).enumerate() {
                        let k = k as i64;
                        let point = fixed_perspective_point(
                            x + k * m[0][0],
                            y + k * m[1][0],
                            w + k * m[2][0],
                        );
                        sampler.write_point(point, pixel).expect("finite point");
                    }
                    let mut actual = vec![0xa5; count * BPP];
                    source
                        .write_lane_row::<BPP, _>(points, &mut actual)
                        .expect("lanes");
                    assert_eq!(
                        actual, expected,
                        "BPP={BPP} perspective count={count} dy={dy}"
                    );
                }
            }
        }
        assert!(
            perspective_rows > 4 * 3 * 70,
            "{perspective_rows} perspective rows"
        );
    }
}
