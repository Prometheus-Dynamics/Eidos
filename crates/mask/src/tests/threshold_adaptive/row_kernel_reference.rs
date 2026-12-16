//! The public adaptive mean and Gaussian thresholds against a direct
//! reference of their window rule, over every radius and the row kernels'
//! width and height edges.
//!
//! The reference is the scalar rule written out in the test: the window is
//! clipped at every edge, its weight is the product of the clipped row and
//! column weights (all ones for the mean, binomial for the Gaussian), and a
//! pixel is on when `sum + count / 2 < (value + offset + 1) * count`, with
//! a negative `value + offset` always off. The public path must match it byte
//! for byte in every build (scalar, x86, NEON), and nothing may panic.
use super::*;
use eidos_frame::{LumaPolicy, LumaSourceKind, luma_source};

/// Widths `1..=64` and the 512-bit and 640-pixel edges around 640 and 1280.
fn widths() -> impl Iterator<Item = usize> {
    (1..=64usize).chain([639, 640, 641, 1279, 1280, 1281])
}

/// Heights `1`, `2`, `2r+1`, `2r+2` and `40`, without repeats.
fn heights(radius: usize) -> Vec<usize> {
    let mut out = vec![1, 2, 2 * radius + 1, 2 * radius + 2, 40];
    out.sort_unstable();
    out.dedup();
    out
}

/// Binomial weights of order `2r`, the Gaussian kernel of radius `r`.
fn binomial_weights(radius: usize) -> Vec<u128> {
    let order = 2 * radius;
    let mut row = vec![1u128];
    for _ in 0..order {
        let mut next = vec![1u128; row.len() + 1];
        for k in 1..row.len() {
            next[k] = row[k - 1] + row[k];
        }
        row = next;
    }
    row
}

/// The reference output: `weights` is the window kernel along each axis.
fn reference_threshold(
    luma: &[Vec<u8>],
    radius: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    weights: &[u128],
) -> Vec<Vec<u8>> {
    let height = luma.len();
    let width = luma.first().map_or(0, Vec::len);
    let reach = |center: usize, limit: usize| {
        let lo = center.saturating_sub(radius);
        let hi = (center + radius).min(limit.saturating_sub(1));
        (lo, hi)
    };
    // Horizontal pass: weighted sum and weight of each clipped column window.
    let mut horizontal_sum = vec![vec![0u128; width]; height];
    let mut horizontal_weight = vec![0u128; width];
    for x in 0..width {
        let (lo, hi) = reach(x, width);
        horizontal_weight[x] = (lo..=hi).map(|xx| weights[xx + radius - x]).sum::<u128>();
    }
    for (y, row) in luma.iter().enumerate() {
        for x in 0..width {
            let (lo, hi) = reach(x, width);
            horizontal_sum[y][x] = (lo..=hi)
                .map(|xx| weights[xx + radius - x] * u128::from(row[xx]))
                .sum();
        }
    }
    let mut out = vec![vec![0u8; width]; height];
    for y in 0..height {
        let (lo, hi) = reach(y, height);
        let vertical_weight: u128 = (lo..=hi).map(|yy| weights[yy + radius - y]).sum();
        for x in 0..width {
            let sum: u128 = (lo..=hi)
                .map(|yy| weights[yy + radius - y] * horizontal_sum[yy][x])
                .sum();
            let count = vertical_weight * horizontal_weight[x];
            let value = i32::from(luma[y][x]) + i32::from(offset);
            let on = if value < 0 {
                false
            } else {
                sum + count / 2 < (value as u128 + 1) * count
            };
            let level = if on { 255u8 } else { 0 };
            out[y][x] = match polarity {
                ThresholdPolarity::Binary => level,
                ThresholdPolarity::BinaryInv => !level,
            };
        }
    }
    out
}

/// Luma rows of `src`, one vector per row, as the public path reads them:
/// native and NV12 rows are luma already, YUYV rows hold `Y U Y V` quads
/// whose luma bytes sit at even offsets.
fn luma_rows(src: &FrameLease) -> Vec<Vec<u8>> {
    let descriptor = src.descriptor();
    let width = descriptor.width as usize;
    let source = luma_source(src, LumaPolicy::PreferNative).expect("luma source");
    let rows = source.rows().expect("luma rows");
    (0..descriptor.height as usize)
        .map(|y| {
            let row = rows.row(y).expect("luma row");
            match row.kind() {
                LumaSourceKind::Yuyv => (0..width).map(|x| row.data()[2 * x]).collect(),
                _ => row.data()[..width].to_vec(),
            }
        })
        .collect()
}

/// The mask rows the public path wrote into `dst`.
fn mask_rows(dst: &MaskFrame, width: usize, height: usize) -> Vec<Vec<u8>> {
    let rows = dst.as_frame().visible_rows(0).expect("mask rows");
    (0..height)
        .map(|y| rows.row(y).expect("mask row").data()[..width].to_vec())
        .collect()
}

fn source(format: FixtureFormat, width: usize, height: usize, seed: u32) -> FrameLease {
    let (low, high) = match seed % 3 {
        0 => (0, 255),
        1 => (90, 140),
        _ => (20, 230),
    };
    FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(format)
    .stride_padding((seed % 3) as usize)
    .pattern(FixturePattern::DeterministicNoise { seed, low, high })
    .build()
    .expect("source")
}

fn mean_check(
    src: &FrameLease,
    radius: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    label: &str,
) {
    let descriptor = src.descriptor();
    let (width, height) = (descriptor.width as usize, descriptor.height as usize);
    let weights = vec![1u128; 2 * radius + 1];
    let expected = reference_threshold(&luma_rows(src), radius, offset, polarity, &weights);
    let mut dst = FrameFixture::new(FixtureSize {
        width: descriptor.width,
        height: descriptor.height,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    AdaptiveMeanThreshold::new(AdaptiveThresholdConfig { radius, offset })
        .apply_with_polarity(
            ThresholdArgs {
                src: src.into(),
                dst: &mut dst,
            },
            polarity,
        )
        .expect("mean threshold");
    assert_eq!(mask_rows(&dst, width, height), expected, "mean {label}");
}

fn gaussian_check(src: &FrameLease, radius: usize, offset: i16, label: &str) {
    let descriptor = src.descriptor();
    let (width, height) = (descriptor.width as usize, descriptor.height as usize);
    let weights = binomial_weights(radius);
    let expected = reference_threshold(
        &luma_rows(src),
        radius,
        offset,
        ThresholdPolarity::Binary,
        &weights,
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: descriptor.width,
        height: descriptor.height,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");
    AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig { radius, offset })
        .apply(ThresholdArgs {
            src: src.into(),
            dst: &mut dst,
        })
        .expect("gaussian threshold");
    assert_eq!(mask_rows(&dst, width, height), expected, "gaussian {label}");
}

#[test]
fn public_adaptive_thresholds_match_the_reference_on_sampled_grid() {
    // Every radius, width and height, with the format, polarity and offset
    // rotated per case so that all of them recur across the grid.
    const OFFSETS: [i16; 5] = [0, 3, 7, 9, 12];
    let mut case = 0u32;
    for radius in 1..=15usize {
        for width in widths() {
            for height in heights(radius) {
                case += 1;
                let yuyv = case % 2 == 1 && width % 2 == 0;
                let format = if yuyv {
                    FixtureFormat::Yuyv
                } else {
                    FixtureFormat::R8
                };
                let offset = OFFSETS[(case % OFFSETS.len() as u32) as usize];
                let polarity = if (case / 3).is_multiple_of(2) {
                    ThresholdPolarity::Binary
                } else {
                    ThresholdPolarity::BinaryInv
                };
                let src = source(format, width, height, case);
                let label = format!(
                    "{format:?} r{radius} {width}x{height} o{offset} {polarity:?} case {case}"
                );
                mean_check(&src, radius, offset, polarity, &label);
                gaussian_check(&src, radius, offset, &label);
            }
        }
    }
}

#[test]
fn public_adaptive_thresholds_match_the_reference_on_full_small_grid() {
    crate::accel::conform_scalar(&["eidos.mask.threshold_adaptive_mean"], || {
        // Every format, polarity and offset for every radius and height, over
        // the narrow widths where the vector blocks and scalar edges meet.
        let mut seed = 500u32;
        for radius in 1..=15usize {
            for width in 1..=16usize {
                for height in heights(radius) {
                    for format in [FixtureFormat::R8, FixtureFormat::Yuyv] {
                        if format == FixtureFormat::Yuyv && width % 2 == 1 {
                            continue;
                        }
                        for offset in [0i16, 3, 7, 9, 12] {
                            for polarity in
                                [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv]
                            {
                                seed += 1;
                                let src = source(format, width, height, seed);
                                let label = format!(
                                    "{format:?} r{radius} {width}x{height} o{offset} {polarity:?} seed {seed}"
                                );
                                mean_check(&src, radius, offset, polarity, &label);
                            }
                            seed += 1;
                            let src = source(format, width, height, seed);
                            let label = format!(
                                "{format:?} r{radius} {width}x{height} o{offset} seed {seed}"
                            );
                            gaussian_check(&src, radius, offset, &label);
                        }
                    }
                }
            }
        }
    });
}

#[test]
fn binomial_weights_are_the_gaussian_kernel() {
    assert_eq!(binomial_weights(3), vec![1, 6, 15, 20, 15, 6, 1]);
    assert_eq!(binomial_weights(1), vec![1, 2, 1]);
    assert_eq!(binomial_weights(15).len(), 31);
}

/// Exact unsigned integers for the reference at radii 31 and 63, whose
/// window sums need more than 128 bits: little-endian base-2^32 digits.
type Big = Vec<u32>;

fn big_trim(mut value: Big) -> Big {
    while value.last() == Some(&0) {
        value.pop();
    }
    value
}

fn big_from(value: u128) -> Big {
    big_trim(vec![
        value as u32,
        (value >> 32) as u32,
        (value >> 64) as u32,
        (value >> 96) as u32,
    ])
}

fn big_add(a: &Big, b: &Big) -> Big {
    let mut out = vec![0u32; a.len().max(b.len()) + 1];
    let mut carry = 0u64;
    for (i, digit) in out.iter_mut().enumerate() {
        let sum = u64::from(a.get(i).copied().unwrap_or(0))
            + u64::from(b.get(i).copied().unwrap_or(0))
            + carry;
        *digit = sum as u32;
        carry = sum >> 32;
    }
    big_trim(out)
}

fn big_mul(a: &Big, b: &Big) -> Big {
    let mut out = vec![0u32; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0u64;
        for (j, &y) in b.iter().enumerate() {
            // x * y + out + carry < 2^64, as both digits are below 2^32.
            let t = u64::from(x) * u64::from(y) + u64::from(out[i + j]) + carry;
            out[i + j] = t as u32;
            carry = t >> 32;
        }
        out[i + b.len()] = carry as u32;
    }
    big_trim(out)
}

fn big_half(a: &Big) -> Big {
    let mut out = a.clone();
    for i in 0..out.len() {
        let high = out.get(i + 1).map_or(0, |d| (d & 1) << 31);
        out[i] = (out[i] >> 1) | high;
    }
    big_trim(out)
}

fn big_less(a: &Big, b: &Big) -> bool {
    if a.len() != b.len() {
        return a.len() < b.len();
    }
    for i in (0..a.len()).rev() {
        if a[i] != b[i] {
            return a[i] < b[i];
        }
    }
    false
}

/// `reference_threshold` with exact big-integer sums, for radii whose
/// window sums outgrow `u128`.
fn reference_threshold_big(
    luma: &[Vec<u8>],
    radius: usize,
    offset: i16,
    weights: &[u128],
) -> Vec<Vec<u8>> {
    let height = luma.len();
    let width = luma.first().map_or(0, Vec::len);
    let reach = |center: usize, limit: usize| {
        (
            center.saturating_sub(radius),
            (center + radius).min(limit.saturating_sub(1)),
        )
    };
    let weight = |tap: usize| big_from(weights[tap]);
    let mut out = vec![vec![0u8; width]; height];
    for y in 0..height {
        let (lo, hi) = reach(y, height);
        let vertical: Big = big_trim((lo..=hi).fold(vec![0u32], |acc, yy| {
            big_add(&acc, &big_from(weights[yy + radius - y]))
        }));
        // Column sums of the vertical window, exact.
        let columns: Vec<Big> = (0..width)
            .map(|x| {
                (lo..=hi).fold(vec![0u32], |acc, yy| {
                    big_add(
                        &acc,
                        &big_mul(&weight(yy + radius - y), &big_from(u128::from(luma[yy][x]))),
                    )
                })
            })
            .collect();
        for x in 0..width {
            let (x_lo, x_hi) = reach(x, width);
            let mut sum: Big = vec![0];
            let mut horizontal = 0u128;
            for xx in x_lo..=x_hi {
                let w = weights[xx + radius - x];
                horizontal += w;
                sum = big_add(&sum, &big_mul(&weight(xx + radius - x), &columns[xx]));
            }
            let count = big_mul(&vertical, &big_from(horizontal));
            let numerator = big_add(&sum, &big_half(&count));
            let value = i32::from(luma[y][x]) + i32::from(offset);
            let on = value >= 0 && {
                let upper = big_mul(&big_from((value + 1) as u128), &count);
                big_less(&numerator, &upper)
            };
            out[y][x] = if on { 255 } else { 0 };
        }
    }
    out
}

fn gaussian_check_big(src: &FrameLease, radius: usize, offset: i16, label: &str) {
    let descriptor = src.descriptor();
    let (width, height) = (descriptor.width as usize, descriptor.height as usize);
    let weights = binomial_weights(radius);
    let expected = reference_threshold_big(&luma_rows(src), radius, offset, &weights);
    let mut dst = FrameFixture::new(FixtureSize {
        width: descriptor.width,
        height: descriptor.height,
    })
    .build_mask()
    .expect("mask");
    AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig { radius, offset })
        .apply(ThresholdArgs {
            src: src.into(),
            dst: &mut dst,
        })
        .expect("gaussian threshold");
    assert_eq!(mask_rows(&dst, width, height), expected, "gaussian {label}");
}

#[test]
fn gaussian_wide_radii_match_the_exact_reference() {
    // Radii 15, 16 and 29 fit the `u128` reference; 31 and 63 need big sums.
    let mut seed = 900u32;
    for radius in [15usize, 16, 29] {
        for (width, height) in [
            (1usize, 1usize),
            (2, 2),
            (3, 3),
            (17, 2),
            (64, 40),
            (641, 3),
        ] {
            for offset in [0i16, 3, 7, 9, 12] {
                seed += 1;
                let src = source(FixtureFormat::R8, width, height, seed);
                let label = format!("r{radius} {width}x{height} o{offset} seed {seed}");
                gaussian_check(&src, radius, offset, &label);
            }
        }
    }
    for radius in [31usize, 63] {
        for (width, height) in [(1usize, 1usize), (2, 3), (17, 5), (64, 40)] {
            for offset in [0i16, 9] {
                seed += 1;
                let src = source(FixtureFormat::R8, width, height, seed);
                let label = format!("r{radius} {width}x{height} o{offset} seed {seed}");
                gaussian_check_big(&src, radius, offset, &label);
            }
        }
    }
}
