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
    #[inline(always)]
    #[allow(unsafe_code)]
    pub(crate) fn write_point(&mut self, point: PointF, dst: &mut [u8]) -> EidosResult<()> {
        self.write_point_impl::<true>(point, dst)
    }

    /// Writes a point through the original floating-point contract without
    /// testing for quantized weights. Perspective division normally produces
    /// arbitrary fractions, so its caller uses this route to avoid two failed
    /// Q8 checks per pixel.
    #[inline(always)]
    #[allow(unsafe_code)]
    pub(crate) fn write_point_float(&mut self, point: PointF, dst: &mut [u8]) -> EidosResult<()> {
        self.write_point_impl::<false>(point, dst)
    }

    #[inline(always)]
    #[allow(unsafe_code)]
    fn write_point_impl<const TRY_Q8: bool>(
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
        ValidatedLinearClampSource, interpolate_q8_raw_pair, interpolate_q8_scalar,
        linear_q8_weight,
    };
    use crate::warp::sample_linear;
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
                .write_point(point, &mut actual[..BPP])
                .expect("prevalidated sampler");
            assert_eq!(
                &actual[..BPP],
                &expected[..BPP],
                "BPP={BPP}, point={point:?}"
            );
        }
    }
}
