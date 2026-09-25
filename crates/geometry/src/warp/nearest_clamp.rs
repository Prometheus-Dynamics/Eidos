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
}

impl<'a> ValidatedNearestClampSource<'a> {
    pub(crate) fn new<const BPP: usize>(
        src: &'a eidos_core::FrameLease,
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
    use eidos_test_fixtures::{FixtureSize, FrameFixture};

    #[test]
    fn prevalidated_source_rejects_zero_geometry() {
        let frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .build()
        .expect("frame");

        assert!(ValidatedNearestClampSource::new::<1>(&frame, 0, 1).is_err());
        assert!(ValidatedNearestClampSource::new::<1>(&frame, 1, 0).is_err());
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
}
