//! `Interpolation::LinearFixedPoint` against an independent scalar
//! reference: OpenCV's `BilinearTab_i` built as `initInterTab2D` builds it,
//! `cvRound` coordinate quantization and `remapBilinear`'s weighted sum.

use super::*;

const TAB: usize = 32;

/// OpenCV's 15-bit bilinear table, entry `fy * 32 + fx` holding the weights
/// of the taps `[(y0, x0), (y0, x1), (y1, x0), (y1, x1)]`. Like OpenCV, a
/// sum that misses 2^15 is corrected on the extreme weight among taps
/// `ksize / 2..ksize / 2 + 2` of each axis, which for `ksize = 2` reads
/// past the entry into the next, still zero, one.
fn opencv_table() -> Vec<[i32; 4]> {
    let scale = 1.0f32 / TAB as f32;
    let one_d: Vec<[f32; 2]> = (0..TAB)
        .map(|i| {
            let x = i as f32 * scale;
            [1.0 - x, x]
        })
        .collect();
    // Room for the reads past the last entry.
    let mut itab = vec![0i16; TAB * TAB * 4 + 8];
    for i in 0..TAB {
        for j in 0..TAB {
            let base = (i * TAB + j) * 4;
            let mut isum = 0i32;
            for k1 in 0..2 {
                let vy = one_d[i][k1];
                for k2 in 0..2 {
                    let v = vy * one_d[j][k2];
                    // `saturate_cast<short>(float)`: `cvRound`, then clamp.
                    let value = (v * 32768.0)
                        .round_ties_even()
                        .clamp(f32::from(i16::MIN), f32::from(i16::MAX))
                        as i16;
                    itab[base + k1 * 2 + k2] = value;
                    isum += i32::from(value);
                }
            }
            if isum != 32768 {
                let diff = isum - 32768;
                let at = |itab: &[i16], (k1, k2): (usize, usize)| itab[base + k1 * 2 + k2];
                let (mut smallest, mut largest) = ((1, 1), (1, 1));
                for k1 in 1..3 {
                    for k2 in 1..3 {
                        let value = at(&itab, (k1, k2));
                        if value < at(&itab, smallest) {
                            smallest = (k1, k2);
                        } else if value > at(&itab, largest) {
                            largest = (k1, k2);
                        }
                    }
                }
                let (k1, k2) = if diff < 0 { largest } else { smallest };
                itab[base + k1 * 2 + k2] = (i32::from(itab[base + k1 * 2 + k2]) - diff) as i16;
            }
        }
    }
    itab.chunks_exact(4)
        .take(TAB * TAB)
        .map(|w| [w[0], w[1], w[2], w[3]].map(i32::from))
        .collect()
}

/// A plane read through a border mode, for the reference.
struct Plane {
    data: Vec<u8>,
    width: usize,
    height: usize,
    bpp: usize,
}

impl Plane {
    fn of(frame: &FrameLease, bpp: usize) -> Self {
        let descriptor = frame.descriptor();
        let (width, height) = (descriptor.width as usize, descriptor.height as usize);
        Self {
            data: visible_plane_bytes(frame, width * bpp, height),
            width,
            height,
            bpp,
        }
    }

    fn tap(&self, border: BorderMode, x: i32, y: i32, channel: usize) -> i32 {
        match border_coord(border, self.width, self.height, x, y) {
            Some((x, y)) => i32::from(self.data[(y * self.width + x) * self.bpp + channel]),
            None => match border {
                BorderMode::Constant(value) => i32::from(value),
                _ => 0,
            },
        }
    }

    /// OpenCV's `remapBilinear` sample at `point`, quantized by `cvRound`.
    fn reference(&self, table: &[[i32; 4]], border: BorderMode, point: PointF) -> Vec<u8> {
        let quantize = |value: f32| (value * TAB as f32).round_ties_even() as i32;
        let (qx, qy) = (quantize(point.x), quantize(point.y));
        let (x, y) = (qx >> 5, qy >> 5);
        let weights = table[((qy & 31) * 32 + (qx & 31)) as usize];
        (0..self.bpp)
            .map(|channel| {
                let sum = self.tap(border, x, y, channel) * weights[0]
                    + self.tap(border, x.saturating_add(1), y, channel) * weights[1]
                    + self.tap(border, x, y.saturating_add(1), channel) * weights[2]
                    + self.tap(border, x.saturating_add(1), y.saturating_add(1), channel)
                        * weights[3];
                ((sum + (1 << 14)) >> 15).clamp(0, 255) as u8
            })
            .collect()
    }
}

fn noise(format: FixtureFormat, width: u32, height: u32, padding: usize, seed: u32) -> FrameLease {
    FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .stride_padding(padding)
        .pattern(FixturePattern::DeterministicNoise {
            seed,
            low: 0,
            high: 255,
        })
        .build()
        .expect("frame")
}

const FORMATS: [(FixtureFormat, usize); 3] = [
    (FixtureFormat::Grey, 1),
    (FixtureFormat::Rgb3, 3),
    (FixtureFormat::Rgba, 4),
];

/// Maps of every kind of point: 1/32-step ties (odd multiples of 1/64),
/// exact steps, arbitrary fractions, and points past each edge.
fn map_point(x: usize, y: usize, salt: usize) -> PointF {
    let k = x * 7 + y * 13 + salt;
    let fraction = |k: usize| match k % 6 {
        0 => (k % 64) as f32 / 64.0,
        1 => (k % 32) as f32 / 32.0,
        2 => (k % 1000) as f32 * 0.000_731,
        3 => -((k % 64) as f32) / 64.0,
        4 => 0.5,
        _ => (k % 97) as f32 * 0.0103,
    };
    PointF {
        x: x as f32 * 1.03 - 3.0 + fraction(k),
        y: y as f32 * 0.97 - 2.0 + fraction(k / 6 + 1),
    }
}

fn remap_fixed(src: &FrameLease, map: &[PointF], border: BorderMode) -> FrameLease {
    let descriptor = src.descriptor();
    let mut dst =
        eidos_frame::allocate(descriptor.fourcc, descriptor.width, descriptor.height).expect("dst");
    Remapper::new()
        .apply(RemapArgs {
            src: src.into(),
            dst: &mut dst,
            map,
            interpolation: Interpolation::LinearFixedPoint,
            border,
        })
        .expect("fixed-point remap");
    dst
}

#[test]
fn opencv_table_is_the_separable_product_except_at_zero() {
    let table = opencv_table();
    for fy in 0..32 {
        for fx in 0..32 {
            let w = table[fy * 32 + fx];
            let (fx, fy) = (fx as i32, fy as i32);
            let product = [
                (32 - fx) * (32 - fy) * 32,
                fx * (32 - fy) * 32,
                (32 - fx) * fy * 32,
                fx * fy * 32,
            ];
            if (fx, fy) == (0, 0) {
                assert_eq!(w, [32767, 0, 0, 1]);
            } else {
                assert_eq!(w, product, "fx={fx} fy={fy}");
            }
        }
    }
    // The saturated entry rounds like the exact one for every pair of taps.
    for p00 in 0..=255 {
        for p11 in 0..=255 {
            let sum = p00 * 32767 + p11;
            assert_eq!((sum + (1 << 14)) >> 15, p00);
        }
    }
}

#[test]
fn blend_matches_the_opencv_weighted_sum_for_every_step() {
    use crate::warp::blend_fixed;
    let table = opencv_table();
    let mut state = 0x6669_7865_645f_7071u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as u8
    };
    for fy in 0..32u32 {
        for fx in 0..32u32 {
            let w = table[(fy * 32 + fx) as usize];
            let mut taps: Vec<[u8; 4]> = vec![
                [0, 0, 0, 0],
                [255, 255, 255, 255],
                [255, 0, 0, 255],
                [0, 255, 255, 0],
                [0, 1, 0, 1],
                [255, 254, 255, 254],
            ];
            taps.extend((0..64).map(|_| [next(), next(), next(), next()]));
            for [p00, p10, p01, p11] in taps {
                let sum = i32::from(p00) * w[0]
                    + i32::from(p10) * w[1]
                    + i32::from(p01) * w[2]
                    + i32::from(p11) * w[3];
                let expected = ((sum + (1 << 14)) >> 15) as u8;
                assert_eq!(
                    blend_fixed(p00, p10, p01, p11, fx, fy),
                    expected,
                    "fx={fx} fy={fy} taps={:?}",
                    [p00, p10, p01, p11]
                );
            }
        }
    }
}

#[test]
fn fixed_point_remaps_match_the_reference_for_every_format_border_and_tail() {
    let table = opencv_table();
    let borders = [
        BorderMode::Clamp,
        BorderMode::Constant(17),
        BorderMode::Reflect101,
    ];
    for (format, bpp) in FORMATS {
        for (width, padding) in (1..=70u32).map(|w| (w, (w % 3) as usize)).chain([(257, 5)]) {
            let height = 1 + width % 5;
            let src = noise(format, width, height, padding, width);
            let plane = Plane::of(&src, bpp);
            let map: Vec<PointF> = (0..height as usize)
                .flat_map(|y| (0..width as usize).map(move |x| map_point(x, y, width as usize)))
                .collect();
            for border in borders {
                let dst = remap_fixed(&src, &map, border);
                let actual = visible_plane_bytes(&dst, width as usize * bpp, height as usize);
                for (index, point) in map.iter().enumerate() {
                    let expected = plane.reference(&table, border, *point);
                    assert_eq!(
                        &actual[index * bpp..(index + 1) * bpp],
                        &expected[..],
                        "{format:?} {width}x{height} {border:?} pixel {index} at {point:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn fixed_point_remaps_reject_non_finite_points_like_linear() {
    let src = noise(FixtureFormat::Rgba, 9, 3, 0, 3);
    let mut map = vec![PointF { x: 1.0, y: 1.0 }; 27];
    map[20] = PointF {
        x: f32::NAN,
        y: 0.0,
    };
    let mut dst = eidos_frame::allocate(src.descriptor().fourcc, 9, 3).expect("dst");
    for interpolation in [Interpolation::Linear, Interpolation::LinearFixedPoint] {
        let result = Remapper::new().apply(RemapArgs {
            src: (&src).into(),
            dst: &mut dst,
            map: &map,
            interpolation,
            border: BorderMode::Clamp,
        });
        assert!(result.is_err(), "{interpolation:?}");
    }
}

/// Dyadic transforms whose 16.16 rows and float points are exact on small
/// frames, so the reference point is the transform's exact value.
const AFFINE: [[[f32; 3]; 2]; 4] = [
    [[1.0, 0.03125, 7.25], [-0.015625, 1.0, -4.75]],
    [[0.75, -0.5, 3.0], [0.5, 0.75, -2.0]],
    [[2.5, 0.0, -1.0], [0.0, 1.5, 0.5]],
    [[-1.0, 0.0, 40.0], [0.0, -0.25, 9.0]],
];

#[test]
fn fixed_point_affine_warps_match_the_reference() {
    let table = opencv_table();
    for (format, bpp) in FORMATS {
        for width in (1..=70u32).chain([129]) {
            let height = 2 + width % 4;
            let src = noise(format, width, height, (width % 2) as usize, 7);
            let plane = Plane::of(&src, bpp);
            for m in AFFINE {
                for border in [BorderMode::Clamp, BorderMode::Constant(3)] {
                    let mut dst =
                        eidos_frame::allocate(src.descriptor().fourcc, width, height).expect("dst");
                    FrameWarper::new()
                        .warp_affine(WarpAffineArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                            dst_to_src: AffineTransform { m },
                            interpolation: Interpolation::LinearFixedPoint,
                            border,
                        })
                        .expect("warp");
                    let actual = visible_plane_bytes(&dst, width as usize * bpp, height as usize);
                    for y in 0..height as usize {
                        for x in 0..width as usize {
                            let (fx, fy) = (x as f64, y as f64);
                            let point = PointF {
                                x: (f64::from(m[0][0]) * fx
                                    + f64::from(m[0][1]) * fy
                                    + f64::from(m[0][2])) as f32,
                                y: (f64::from(m[1][0]) * fx
                                    + f64::from(m[1][1]) * fy
                                    + f64::from(m[1][2])) as f32,
                            };
                            let index = (y * width as usize + x) * bpp;
                            assert_eq!(
                                &actual[index..index + bpp],
                                &plane.reference(&table, border, point)[..],
                                "{format:?} {width}x{height} {m:?} {border:?} at ({x}, {y})"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn fixed_point_perspective_warps_match_the_reference() {
    let table = opencv_table();
    let keystones = [
        [
            [1.0f32, 0.03125, 7.25],
            [-0.015625, 1.0, -4.75],
            [0.000_122_070_31, -0.000_061_035_156, 1.0],
        ],
        [
            [0.75, 0.125, -2.0],
            [-0.0625, 1.25, 1.5],
            [0.001_953_125, 0.000_976_562_5, 1.0],
        ],
    ];
    for (format, bpp) in FORMATS {
        for width in (1..=70u32).chain([200]) {
            let height = 2 + width % 5;
            let src = noise(format, width, height, (width % 3) as usize, 11);
            let plane = Plane::of(&src, bpp);
            for m in keystones {
                let mut dst =
                    eidos_frame::allocate(src.descriptor().fourcc, width, height).expect("dst");
                FrameWarper::new()
                    .warp_perspective(WarpPerspectiveArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        dst_to_src: PerspectiveTransform { m },
                        interpolation: Interpolation::LinearFixedPoint,
                        border: BorderMode::Clamp,
                    })
                    .expect("warp");
                let actual = visible_plane_bytes(&dst, width as usize * bpp, height as usize);
                for y in 0..height as usize {
                    for x in 0..width as usize {
                        // Numerators and denominator are exact in `f32`
                        // here; the point is their `f32` quotient.
                        let row = |r: [f32; 3]| {
                            (f64::from(r[0]) * x as f64
                                + f64::from(r[1]) * y as f64
                                + f64::from(r[2])) as f32
                        };
                        let w = row(m[2]);
                        let point = PointF {
                            x: row(m[0]) / w,
                            y: row(m[1]) / w,
                        };
                        let index = (y * width as usize + x) * bpp;
                        assert_eq!(
                            &actual[index..index + bpp],
                            &plane.reference(&table, BorderMode::Clamp, point)[..],
                            "{format:?} {width}x{height} at ({x}, {y})"
                        );
                    }
                }
            }
        }
    }
}

/// Where both fractions are multiples of 1/32 the two contracts agree;
/// elsewhere the fixed-point sample stays within the quantization error of
/// the float one. Prints the largest difference seen with `--nocapture`.
#[test]
#[allow(clippy::print_stdout)]
fn fixed_point_tracks_the_float_contract() {
    let (width, height) = (61u32, 7u32);
    for (format, bpp) in FORMATS {
        let src = noise(format, width, height, 1, 5);
        let exact: Vec<PointF> = (0..height as usize)
            .flat_map(|y| {
                (0..width as usize).map(move |x| PointF {
                    x: x as f32 - 2.0 + ((x * 5 + y) % 32) as f32 / 32.0,
                    y: y as f32 - 1.0 + ((x + y * 3) % 32) as f32 / 32.0,
                })
            })
            .collect();
        let mut float = eidos_frame::allocate(src.descriptor().fourcc, width, height).expect("dst");
        Remapper::new()
            .apply(RemapArgs {
                src: (&src).into(),
                dst: &mut float,
                map: &exact,
                interpolation: Interpolation::Linear,
                border: BorderMode::Clamp,
            })
            .expect("float remap");
        let fixed = remap_fixed(&src, &exact, BorderMode::Clamp);
        let row_bytes = width as usize * bpp;
        assert_eq!(
            visible_plane_bytes(&fixed, row_bytes, height as usize),
            visible_plane_bytes(&float, row_bytes, height as usize),
            "{format:?}"
        );

        let arbitrary: Vec<PointF> = (0..height as usize)
            .flat_map(|y| (0..width as usize).map(move |x| map_point(x, y, 3)))
            .collect();
        Remapper::new()
            .apply(RemapArgs {
                src: (&src).into(),
                dst: &mut float,
                map: &arbitrary,
                interpolation: Interpolation::Linear,
                border: BorderMode::Clamp,
            })
            .expect("float remap");
        let fixed = remap_fixed(&src, &arbitrary, BorderMode::Clamp);
        let largest = visible_plane_bytes(&fixed, row_bytes, height as usize)
            .iter()
            .zip(visible_plane_bytes(&float, row_bytes, height as usize))
            .map(|(&a, b)| a.abs_diff(b))
            .max()
            .unwrap_or(0);
        println!("{format:?}: largest fixed-point difference {largest}");
        // A 1/64-pixel quantization error per axis moves a sample by at most
        // 255 * (1/64 + 1/64), plus one level of rounding.
        assert!(largest <= 9, "{format:?}: {largest}");
    }
}
