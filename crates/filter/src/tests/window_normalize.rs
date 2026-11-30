//! Window mean/stddev normalizers against a direct per-window reference.

use super::*;

/// Mostly 0, 255 and flat runs, so windows reach flat and extreme sums.
fn fill(frame: &mut FrameLease, seed: usize) {
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = match (x * 7 + y * 13 + seed) % 6 {
                    0 => 0,
                    1 | 2 => 255,
                    3 => 128,
                    _ => (x * 37 + y * 101 + seed * 11) as u8,
                };
            }
        });
}

fn luma_of(frame: &FrameLease) -> Vec<Vec<u8>> {
    let source = luma_source(frame, LumaPolicy::PreferNative).expect("source");
    let rows = source.rows().expect("rows");
    (0..rows.len())
        .map(|y| {
            let row = rows.row(y).expect("row");
            (0..rows.width())
                .map(|x| row.value(x).expect("value"))
                .collect()
        })
        .collect()
}

/// The scalar normalization formula over exact clipped window sums.
fn reference(luma: &[Vec<u8>], radius: usize, mean: u8, stddev: u8, min: u8) -> Vec<Vec<u8>> {
    let height = luma.len();
    let width = luma.first().map_or(0, Vec::len);
    let (target_mean, target_stddev, min_stddev) =
        (f32::from(mean), f32::from(stddev), f32::from(min));
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| {
                    let (mut sum, mut squares, mut count) = (0u32, 0u64, 0usize);
                    for row in &luma[y.saturating_sub(radius)..(y + radius + 1).min(height)] {
                        for &value in &row[x.saturating_sub(radius)..(x + radius + 1).min(width)] {
                            sum += u32::from(value);
                            squares += u64::from(value) * u64::from(value);
                            count += 1;
                        }
                    }
                    let count = count as f32;
                    let mean = sum as f32 / count;
                    let variance = (squares as f32 / count - mean * mean).max(0.0);
                    let stddev = variance.sqrt().max(min_stddev);
                    let normalized =
                        ((f32::from(luma[y][x]) - mean) * (target_stddev / stddev)) + target_mean;
                    normalized.round().clamp(0.0, 255.0) as u8
                })
                .collect()
        })
        .collect()
}

const PARAMS: [(u8, u8, u8); 4] = [(128, 48, 4), (0, 255, 1), (255, 1, 255), (37, 200, 2)];

fn sizes(format: FixtureFormat) -> impl Iterator<Item = (usize, usize)> {
    let even = matches!(format, FixtureFormat::Nv12);
    (1..70)
        .map(|width| (width, 1 + width % 23))
        .chain([(257, 9), (96, 40)])
        .map(move |(w, h)| if even { (w + w % 2, h + h % 2) } else { (w, h) })
}

#[test]
fn row_ring_normalize_matches_the_window_formula_for_every_layout() {
    crate::accel::conform_all(
        &[
            (
                "eidos.filter.row_ring_mean_stddev_normalize",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.filter.row_ring_mean_stddev_normalize",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.filter.row_ring_mean_stddev_normalize",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.row_ring_mean_stddev_normalize",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.row_ring_mean_stddev_normalize",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            for format in [
                FixtureFormat::R8,
                FixtureFormat::Nv12,
                FixtureFormat::Yuyv,
                FixtureFormat::Rgb3,
                FixtureFormat::Bgra,
            ] {
                for (width, height) in sizes(format) {
                    let size = FixtureSize {
                        width: width as u32,
                        height: height as u32,
                    };
                    for radius in [0, 1, 3, 8] {
                        for (index, (mean, stddev, min)) in PARAMS.into_iter().enumerate() {
                            let mut src =
                                FrameFixture::new(size).format(format).build().expect("src");
                            fill(&mut src, radius + index);
                            let mut dst = LumaFrame::from_frame_unchecked(
                                FrameFixture::new(size).build().expect("dst"),
                            );
                            RowRingMeanStddevNormalize::new(RowRingMeanStddevNormalizeConfig {
                                radius,
                                target_mean: mean,
                                target_stddev: stddev,
                                min_stddev: min,
                            })
                            .apply(FrameToFrameArgs {
                                src: (&src).into(),
                                dst: &mut dst,
                            })
                            .expect("row ring");
                            assert_eq!(
                                luma_of(dst.as_frame()),
                                reference(&luma_of(&src), radius, mean, stddev, min),
                                "{format:?} {width}x{height} r{radius} {mean}/{stddev}/{min}"
                            );
                        }
                    }
                }
            }
        },
    );
}

#[test]
fn integral_normalize_matches_the_window_formula() {
    crate::accel::conform_all(
        &[
            (
                "eidos.filter.integral_mean_stddev_normalize",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.filter.integral_mean_stddev_normalize",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.filter.integral_mean_stddev_normalize",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.integral_mean_stddev_normalize",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.integral_mean_stddev_normalize",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            for (width, height) in sizes(FixtureFormat::R8) {
                let size = FixtureSize {
                    width: width as u32,
                    height: height as u32,
                };
                for radius in [0, 1, 3, 8] {
                    for (index, (mean, stddev, min)) in PARAMS.into_iter().enumerate() {
                        let mut frame = FrameFixture::new(size)
                            .stride_padding(3)
                            .build()
                            .expect("frame");
                        fill(&mut frame, radius + index);
                        let expected = reference(&luma_of(&frame), radius, mean, stddev, min);
                        let mut frame = LumaFrame::from_frame_unchecked(frame);
                        IntegralMeanStddevNormalize::new(IntegralMeanStddevNormalizeConfig {
                            radius,
                            target_mean: mean,
                            target_stddev: stddev,
                            min_stddev: min,
                        })
                        .apply(LumaInPlaceArgs { frame: &mut frame })
                        .expect("integral");
                        assert_eq!(
                            luma_of(frame.as_frame()),
                            expected,
                            "{width}x{height} r{radius} {mean}/{stddev}/{min}"
                        );
                    }
                }
            }
        },
    );
}

#[test]
fn round_to_u8_matches_round_then_clamp() {
    use crate::lanes::round_to_u8;
    use eidos_frame::vector::{F32x, I32x, U8Kernel, U8x, dispatch};

    struct Round<'a>(&'a [f32], &'a mut [i32]);
    impl U8Kernel for Round<'_> {
        type Output = ();
        fn run<V: U8x>(self) {
            type F<V> = eidos_frame::vector::F32Of<V>;
            let lanes = F::<V>::LANES;
            for (src, dst) in self
                .0
                .chunks_exact(lanes)
                .zip(self.1.chunks_exact_mut(lanes))
            {
                round_to_u8(F::<V>::load(src)).store(dst);
            }
        }
    }
    // Every half-integer boundary and its neighbouring floats, plus a sweep.
    let mut values = vec![f32::MIN, -1.0e9, -0.5, -0.0, 0.0, 1.0e9, f32::MAX];
    for step in -4..=520 {
        let boundary = step as f32 * 0.5;
        let (mut below, mut above) = (boundary, boundary);
        for _ in 0..8 {
            below = f32::from_bits(below.to_bits().wrapping_sub(1).max(1));
            above = f32::from_bits(above.to_bits() + 1);
            values.extend([below, above, -below, -above]);
        }
        values.push(boundary);
    }
    values.extend((0..200_000).map(|i| i as f32 * 0.001_37 - 10.0));
    // `round_to_u8` takes no NaN (the neighbour walk below 0.0 wraps to one),
    // and `F32x::max` leaves NaN unspecified: `wide` on riscv64 keeps it.
    values.retain(|value| !value.is_nan());
    values.resize(values.len().div_ceil(64) * 64, 0.0);
    let mut actual = vec![0i32; values.len()];
    dispatch(Round(&values, &mut actual));
    for (value, actual) in values.iter().zip(actual) {
        assert_eq!(
            actual,
            i32::from(value.round().clamp(0.0, 255.0) as u8),
            "{value:e}"
        );
    }
}

/// Past 2^32 / 255 pixels a u32 integral of the frame no longer holds its
/// sums, and past that many pixels in one window neither does the window's.
/// A flat frame normalizes to the target mean everywhere.
#[test]
fn integral_normalize_holds_its_sums_past_a_u32_integral() {
    let (width, height) = (4200u32, 4100u32);
    assert!(u64::from(width) * u64::from(height) * 255 > u64::from(u32::MAX));
    for radius in [1usize, 5000] {
        let mut frame = LumaFrame::from_frame_unchecked(
            FrameFixture::new(FixtureSize { width, height })
                .pattern(FixturePattern::Solid(255))
                .build()
                .expect("frame"),
        );
        IntegralMeanStddevNormalize::new(IntegralMeanStddevNormalizeConfig {
            radius,
            target_mean: 100,
            target_stddev: 48,
            min_stddev: 4,
        })
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("integral");
        let luma = luma_of(frame.as_frame());
        let wrong = luma.iter().flatten().filter(|value| **value != 100).count();
        assert_eq!(wrong, 0, "r{radius}: {wrong} pixels off the target mean");
    }
}
