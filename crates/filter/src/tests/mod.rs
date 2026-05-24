use super::*;
use eidos_core::{
    CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvPathKind, CvPathPolicy,
    EidosError, FourCc, FrameLease, cv_path_declaration,
};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

fn luma_dst(width: u32, height: u32, stride_padding: usize) -> LumaFrame {
    LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize { width, height })
            .stride_padding(stride_padding)
            .build()
            .expect("dst"),
    )
}

fn edge_dst(width: u32, height: u32, stride_padding: usize) -> EdgeFrame {
    EdgeFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize { width, height })
            .stride_padding(stride_padding)
            .build()
            .expect("dst"),
    )
}

fn luma_src(width: u32, height: u32, stride_padding: usize, pixels: &[u8]) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .stride_padding(stride_padding)
        .build()
        .expect("src");
    {
        let mut planes = frame.planes_mut();
        let mut plane = planes.pop().expect("plane");
        let stride = plane.stride();
        let width = width as usize;
        for (index, value) in pixels.iter().enumerate() {
            let y = index / width;
            let x = index % width;
            plane.data()[y * stride + x] = *value;
        }
    }
    frame
}

fn luma_frame(width: u32, height: u32, stride_padding: usize, pixels: &[u8]) -> LumaFrame {
    LumaFrame::from_frame_unchecked(luma_src(width, height, stride_padding, pixels))
}

fn visible_luma_bytes(frame: &FrameLease, width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height);
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride;
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}

fn assert_luma_padding(frame: &FrameLease, width: usize, height: usize, expected: u8) {
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let padding = &plane.data()[y * stride + width..(y + 1) * stride];
        assert!(
            padding.iter().all(|&value| value == expected),
            "row {y} padding changed: {padding:?}"
        );
    }
}

fn box_blur_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    border_value: u8,
) -> Vec<u8> {
    let diameter = radius * 2 + 1;
    let area = (diameter * diameter) as u32;
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0u32;
            for yy in y as isize - radius as isize..=y as isize + radius as isize {
                for xx in x as isize - radius as isize..=x as isize + radius as isize {
                    sum += u32::from(sample_constant(src, width, height, xx, yy, border_value));
                }
            }
            out[y * width + x] = ((sum + area / 2) / area).min(255) as u8;
        }
    }
    out
}

fn gaussian_3x3_clamp_oracle(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let kernel = [1u32, 2, 1];
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0u32;
            for (ky, wy) in kernel.iter().enumerate() {
                for (kx, wx) in kernel.iter().enumerate() {
                    let yy = (y as isize + ky as isize - 1).clamp(0, height as isize - 1) as usize;
                    let xx = (x as isize + kx as isize - 1).clamp(0, width as isize - 1) as usize;
                    sum += u32::from(src[yy * width + xx]) * wy * wx;
                }
            }
            out[y * width + x] = ((sum + 8) / 16) as u8;
        }
    }
    out
}

fn gaussian_clamp_oracle(src: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let kernel = gaussian_kernel_oracle(radius);
    let kernel_sum = kernel.iter().sum::<u32>();
    let area = kernel_sum * kernel_sum;
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0u32;
            for (ky, &wy) in kernel.iter().enumerate() {
                for (kx, &wx) in kernel.iter().enumerate() {
                    let yy = (y as isize + ky as isize - radius as isize)
                        .clamp(0, height as isize - 1) as usize;
                    let xx = (x as isize + kx as isize - radius as isize)
                        .clamp(0, width as isize - 1) as usize;
                    sum += u32::from(src[yy * width + xx]) * wy * wx;
                }
            }
            out[y * width + x] = ((sum + area / 2) / area).min(255) as u8;
        }
    }
    out
}

fn gaussian_kernel_oracle(radius: usize) -> Vec<u32> {
    if radius == 0 {
        return vec![1];
    }
    let order = radius * 2;
    let mut weights = Vec::with_capacity(order + 1);
    let mut value = 1u32;
    weights.push(value);
    for k in 1..=order {
        value = value * (order - k + 1) as u32 / k as u32;
        weights.push(value.max(1));
    }
    weights
}

fn dog_clamp_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    small_radius: usize,
    large_radius: usize,
) -> Vec<u8> {
    let small = gaussian_clamp_oracle(src, width, height, small_radius);
    let large = gaussian_clamp_oracle(src, width, height, large_radius);
    small
        .iter()
        .zip(large)
        .map(|(&small, large)| small.abs_diff(large))
        .collect()
}

fn unsharp_oracle(src: &[u8], width: usize, height: usize, radius: usize, amount: f32) -> Vec<u8> {
    let blurred = gaussian_clamp_oracle(src, width, height, radius);
    src.iter()
        .zip(blurred)
        .map(|(&original, blurred)| {
            (f32::from(original) + (f32::from(original) - f32::from(blurred)) * amount)
                .round()
                .clamp(0.0, 255.0) as u8
        })
        .collect()
}

fn high_boost_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    boost: f32,
) -> Vec<u8> {
    let blurred = gaussian_clamp_oracle(src, width, height, radius);
    let blur_weight = boost - 1.0;
    src.iter()
        .zip(blurred)
        .map(|(&original, blurred)| {
            (f32::from(original) * boost - f32::from(blurred) * blur_weight)
                .round()
                .clamp(0.0, 255.0) as u8
        })
        .collect()
}

fn median_blur_oracle(src: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let mut out = vec![0; width * height];
    let mut window = Vec::with_capacity((radius * 2 + 1) * (radius * 2 + 1));
    for y in 0..height {
        for x in 0..width {
            window.clear();
            for yy in y as isize - radius as isize..=y as isize + radius as isize {
                for xx in x as isize - radius as isize..=x as isize + radius as isize {
                    window.push(sample_clamp(src, width, height, xx, yy));
                }
            }
            window.sort_unstable();
            out[y * width + x] = window[window.len() / 2];
        }
    }
    out
}

fn bilateral_clamp_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    config: BilateralConfig,
) -> Vec<u8> {
    let radius = config.radius as isize;
    let spatial_denom = 2.0 * config.spatial_sigma * config.spatial_sigma;
    let range_denom = 2.0 * config.range_sigma * config.range_sigma;
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let center = sample_clamp(src, width, height, x as isize, y as isize);
            let mut weighted = 0.0f32;
            let mut weights = 0.0f32;
            for yy in y as isize - radius..=y as isize + radius {
                for xx in x as isize - radius..=x as isize + radius {
                    let dx = xx - x as isize;
                    let dy = yy - y as isize;
                    if config.spatial_support == BilateralSpatialSupport::Disc
                        && dx * dx + dy * dy > radius * radius
                    {
                        continue;
                    }
                    let sample = sample_clamp(src, width, height, xx, yy);
                    let spatial = (-((dx * dx + dy * dy) as f32) / spatial_denom).exp();
                    let dr = f32::from(sample.abs_diff(center));
                    let range = (-(dr * dr) / range_denom).exp();
                    let weight = spatial * range;
                    weighted += f32::from(sample) * weight;
                    weights += weight;
                }
            }
            out[y * width + x] = (weighted / weights.max(f32::EPSILON))
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
    out
}

fn local_filter_clamp_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    mode: LocalFilterMode,
) -> Vec<u8> {
    let mut out = vec![0; width * height];
    let mut window = Vec::with_capacity((radius * 2 + 1) * (radius * 2 + 1));
    for y in 0..height {
        for x in 0..width {
            window.clear();
            for yy in y as isize - radius as isize..=y as isize + radius as isize {
                for xx in x as isize - radius as isize..=x as isize + radius as isize {
                    window.push(sample_clamp(src, width, height, xx, yy));
                }
            }
            out[y * width + x] = local_filter_oracle_value(&mut window, mode);
        }
    }
    out
}

fn local_filter_oracle_value(window: &mut [u8], mode: LocalFilterMode) -> u8 {
    match mode {
        LocalFilterMode::Min => *window.iter().min().expect("window min"),
        LocalFilterMode::Max => *window.iter().max().expect("window max"),
        LocalFilterMode::Mean => {
            let sum: u32 = window.iter().map(|&value| u32::from(value)).sum();
            ((sum + window.len() as u32 / 2) / window.len() as u32) as u8
        }
        LocalFilterMode::Range => {
            let min = *window.iter().min().expect("window min");
            let max = *window.iter().max().expect("window max");
            max.saturating_sub(min)
        }
        LocalFilterMode::Median => {
            window.sort_unstable();
            window[window.len() / 2]
        }
        LocalFilterMode::Rank { rank } => {
            window.sort_unstable();
            let index = ((rank as usize * window.len().saturating_sub(1)) + 50) / 100;
            window[index]
        }
    }
}

fn non_max_suppression_oracle(
    magnitude: &[u8],
    orientation: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
) -> Vec<u8> {
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            let value = magnitude[index];
            if value < threshold {
                continue;
            }
            let ((x0, y0), (x1, y1)) =
                nms_neighbors_oracle(orientation[index], x, y, width, height);
            let n0 = magnitude[y0 * width + x0];
            let n1 = magnitude[y1 * width + x1];
            out[index] = if value >= n0 && value >= n1 { value } else { 0 };
        }
    }
    out
}

fn nms_neighbors_oracle(
    orientation: u8,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> ((usize, usize), (usize, usize)) {
    let left = x.saturating_sub(1);
    let right = (x + 1).min(width - 1);
    let up = y.saturating_sub(1);
    let down = (y + 1).min(height - 1);
    match ((u16::from(orientation) + 16) / 32) % 4 {
        0 => ((left, y), (right, y)),
        1 => ((right, up), (left, down)),
        2 => ((x, up), (x, down)),
        _ => ((left, up), (right, down)),
    }
}

fn clahe_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    tile_width: usize,
    tile_height: usize,
    clip_limit: u32,
) -> Vec<u8> {
    let mut dst = src.to_vec();
    let tiles_x = width.div_ceil(tile_width);
    let tiles_y = height.div_ceil(tile_height);
    for tile_y in 0..tiles_y {
        for tile_x in 0..tiles_x {
            let x0 = tile_x * tile_width;
            let y0 = tile_y * tile_height;
            let x1 = x0.saturating_add(tile_width).min(width);
            let y1 = y0.saturating_add(tile_height).min(height);
            let mut histogram = [0u32; 256];
            for y in y0..y1 {
                for x in x0..x1 {
                    histogram[src[y * width + x] as usize] += 1;
                }
            }
            let table = clahe_oracle_table(&histogram, clip_limit);
            for y in y0..y1 {
                for x in x0..x1 {
                    let offset = y * width + x;
                    dst[offset] = table[src[offset] as usize];
                }
            }
        }
    }
    dst
}

fn clahe_oracle_table(histogram: &[u32; 256], clip_limit: u32) -> [u8; 256] {
    let total: u32 = histogram.iter().sum();
    if total == 0 {
        return [0; 256];
    }
    let mut excess = 0u32;
    for count in histogram.iter().copied() {
        if clip_limit != 0 && count > clip_limit {
            excess = excess.saturating_add(count - clip_limit);
        }
    }
    let add_each = excess / 256;
    let remainder = excess % 256;
    let cdf_min = if add_each > 0 || remainder > 0 {
        add_each + u32::from(remainder > 0)
    } else {
        histogram
            .iter()
            .copied()
            .find(|count| *count != 0)
            .unwrap_or(0)
    };
    let mut table = [0u8; 256];
    if cdf_min == total {
        for (bin, value) in table.iter_mut().enumerate() {
            *value = bin as u8;
        }
        return table;
    }

    let mut cdf = 0u32;
    let mut previous_bin = 0usize;
    for (bin, count) in histogram.iter().copied().enumerate() {
        if count == 0 {
            continue;
        }
        cdf = cdf.saturating_add(clahe_oracle_redistributed_cdf(
            add_each,
            remainder,
            previous_bin,
            bin,
        ));
        let clipped = if clip_limit == 0 {
            count
        } else {
            count.min(clip_limit)
        };
        cdf = cdf
            .saturating_add(clipped)
            .saturating_add(add_each)
            .saturating_add(u32::from((bin as u32) < remainder));
        let numerator = u64::from(cdf.saturating_sub(cdf_min)).saturating_mul(255);
        let denominator = u64::from(total - cdf_min);
        table[bin] = ((numerator + denominator / 2) / denominator).min(255) as u8;
        previous_bin = bin + 1;
    }
    table
}

fn clahe_oracle_redistributed_cdf(add_each: u32, remainder: u32, start: usize, end: usize) -> u32 {
    if end <= start {
        return 0;
    }
    let len = (end - start) as u32;
    let remainder_before_end = remainder.min(end as u32);
    let remainder_before_start = remainder.min(start as u32);
    add_each
        .saturating_mul(len)
        .saturating_add(remainder_before_end.saturating_sub(remainder_before_start))
}

fn edge_kernel_oracle(src: &[u8], width: usize, height: usize, kernel: EdgeKernel) -> Vec<u8> {
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            out[y * width + x] = match kernel {
                EdgeKernel::Sobel => {
                    let (gx, gy) =
                        gradient_components_oracle(src, width, height, x, y, &SOBEL_X, &SOBEL_Y);
                    gradient_magnitude_oracle(gx, gy, 4)
                }
                EdgeKernel::Scharr => {
                    let (gx, gy) =
                        gradient_components_oracle(src, width, height, x, y, &SCHARR_X, &SCHARR_Y);
                    gradient_magnitude_oracle(gx, gy, 16)
                }
                EdgeKernel::Prewitt => {
                    let (gx, gy) = gradient_components_oracle(
                        src, width, height, x, y, &PREWITT_X, &PREWITT_Y,
                    );
                    gradient_magnitude_oracle(gx, gy, 3)
                }
                EdgeKernel::Laplacian => {
                    let center = sample_clamp(src, width, height, x as isize, y as isize) as i16;
                    let up = sample_clamp(src, width, height, x as isize, y as isize - 1) as i16;
                    let down = sample_clamp(src, width, height, x as isize, y as isize + 1) as i16;
                    let left = sample_clamp(src, width, height, x as isize - 1, y as isize) as i16;
                    let right = sample_clamp(src, width, height, x as isize + 1, y as isize) as i16;
                    (4 * center - up - down - left - right)
                        .unsigned_abs()
                        .min(255) as u8
                }
                EdgeKernel::Roberts => {
                    let center = sample_clamp(src, width, height, x as isize, y as isize) as i16;
                    let right = sample_clamp(src, width, height, x as isize + 1, y as isize) as i16;
                    let down = sample_clamp(src, width, height, x as isize, y as isize + 1) as i16;
                    let diagonal =
                        sample_clamp(src, width, height, x as isize + 1, y as isize + 1) as i16;
                    let gx = center - diagonal;
                    let gy = right - down;
                    (gx.unsigned_abs() + gy.unsigned_abs()).min(255) as u8
                }
            };
        }
    }
    out
}

fn gradient_components_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    kernel_x: &[i16; 9],
    kernel_y: &[i16; 9],
) -> (i16, i16) {
    let mut gx = 0i16;
    let mut gy = 0i16;
    let mut index = 0usize;
    for yy in y as isize - 1..=y as isize + 1 {
        for xx in x as isize - 1..=x as isize + 1 {
            let value = sample_clamp(src, width, height, xx, yy) as i16;
            gx += kernel_x[index] * value;
            gy += kernel_y[index] * value;
            index += 1;
        }
    }
    (gx, gy)
}

fn gradient_magnitude_oracle(gx: i16, gy: i16, divisor: u16) -> u8 {
    ((gx.unsigned_abs() + gy.unsigned_abs()) / divisor).min(255) as u8
}

const SOBEL_X: [i16; 9] = [-1, 0, 1, -2, 0, 2, -1, 0, 1];
const SOBEL_Y: [i16; 9] = [-1, -2, -1, 0, 0, 0, 1, 2, 1];
const PREWITT_X: [i16; 9] = [-1, 0, 1, -1, 0, 1, -1, 0, 1];
const PREWITT_Y: [i16; 9] = [-1, -1, -1, 0, 0, 0, 1, 1, 1];
const SCHARR_X: [i16; 9] = [-3, 0, 3, -10, 0, 10, -3, 0, 3];
const SCHARR_Y: [i16; 9] = [-3, -10, -3, 0, 0, 0, 3, 10, 3];

fn sample_constant(
    src: &[u8],
    width: usize,
    height: usize,
    x: isize,
    y: isize,
    border_value: u8,
) -> u8 {
    if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
        border_value
    } else {
        src[y as usize * width + x as usize]
    }
}

fn sample_clamp(src: &[u8], width: usize, height: usize, x: isize, y: isize) -> u8 {
    let x = x.clamp(0, width as isize - 1) as usize;
    let y = y.clamp(0, height as isize - 1) as usize;
    src[y * width + x]
}

#[test]
fn box_blur_radius_zero_copies_luma_to_destination() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(4, 1, 2);

    BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[0, 1, 2, 3]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
}

#[test]
fn box_blur_uses_constant_border() {
    let src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .pattern(FixturePattern::Solid(90))
    .build()
    .expect("src");
    let mut dst = luma_dst(1, 1, 0);

    BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Constant(0),
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..1], &[10]);
}

#[test]
fn box_blur_reuses_row_scratch_for_large_radius() {
    let src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(5, 5, 0);
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("first blur");
    assert_eq!(blur.scratch_capacity_pixels(), 5);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("second blur");
    assert_eq!(blur.scratch_capacity_pixels(), 5);
}

#[test]
fn box_blur_metrics_report_native_path_destination_writes_and_scratch() {
    let src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(5, 5, 0);
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let metrics = blur.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 25);
    assert_eq!(metrics.counters.output_pixels_written, 25);
    assert_eq!(metrics.counters.input_bytes_read, 25);
    assert_eq!(metrics.counters.output_bytes_written, 25);
    assert!(metrics.counters.scratch_high_water_bytes >= 40);
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert!(
        metrics
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::ReusedScratch)
    );
}

#[test]
fn box_blur_reads_packed_bgr_luma_without_materializing_gray() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 1);

    BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    assert_eq!(&plane.data()[2..3], &[0xA5]);
}

#[test]
fn box_blur_metrics_report_derived_luma_and_native_policy_rejection() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 0);
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    assert_eq!(blur.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(
        blur.metrics().events[0].kind,
        CvEventKind::SelectedDerivedLumaPath
    );

    blur.set_path_policy(CvPathPolicy::RequireNative);
    let err = blur
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect_err("derived path should fail when native is required");

    assert!(matches!(err, EidosError::OperationFailed { .. }));
    assert_eq!(blur.metrics().counters.fallback_paths, 1);
    assert_eq!(
        blur.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn box_blur_supported_paths_can_be_queried_without_running() {
    let native =
        cv_path_declaration(BoxBlur::supported_paths(), FourCc::R8, FourCc::R8).expect("native");
    assert_eq!(native.path_kind, CvPathKind::Native);
    assert!(native.expects_scratch);

    let packed =
        cv_path_declaration(BoxBlur::supported_paths(), FourCc::BGR3, FourCc::R8).expect("packed");
    assert_eq!(packed.path_kind, CvPathKind::DerivedLuma);
    assert_eq!(packed.io_shape.input_reads_per_pixel, 3);
    assert_eq!(packed.io_shape.output_writes_per_pixel, 1);
    assert!(!packed.materializes_intermediate);

    assert!(cv_path_declaration(BoxBlur::supported_paths(), FourCc::MJPG, FourCc::R8).is_none());
}

#[test]
fn box_blur_reads_all_first_cut_luma_sources() {
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
    ] {
        let src = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("src");
        let mut dst = luma_dst(2, 2, 1);

        BoxBlur::new(BlurConfig {
            radius: 0,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("blur");

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        assert_eq!(&plane.data()[0..2], &[255, 255]);
        assert_eq!(&plane.data()[3..5], &[255, 255]);
    }
}

#[test]
fn blur_filters_match_full_frame_luma_oracles() {
    let source = [
        3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149, 163, 181, 193, 211, 223, 227, 239, 251,
    ];
    let src = luma_src(5, 4, 3, &source);

    let mut box_dst = luma_dst(5, 4, 2);
    BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Constant(7),
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut box_dst,
    })
    .expect("box blur");
    assert_eq!(
        visible_luma_bytes(box_dst.as_frame(), 5, 4),
        box_blur_oracle(&source, 5, 4, 1, 7)
    );

    let mut gaussian_dst = luma_dst(5, 4, 1);
    GaussianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut gaussian_dst,
    })
    .expect("gaussian blur");
    assert_eq!(
        visible_luma_bytes(gaussian_dst.as_frame(), 5, 4),
        gaussian_3x3_clamp_oracle(&source, 5, 4)
    );

    let median_source = [
        40, 40, 80, 90, 100, 40, 250, 80, 5, 100, 60, 60, 70, 90, 120, 60, 10, 70, 90, 120,
    ];
    let median_src = luma_src(5, 4, 4, &median_source);
    let mut median_dst = luma_dst(5, 4, 3);
    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &median_src,
        dst: &mut median_dst,
    })
    .expect("median blur");
    assert_eq!(
        visible_luma_bytes(median_dst.as_frame(), 5, 4),
        median_blur_oracle(&median_source, 5, 4, 1)
    );
}

#[test]
fn gaussian_blur_uses_weighted_local_window() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 100;
            }
        });
    let mut dst = luma_dst(3, 3, 1);
    let mut blur = GaussianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("gaussian blur");

    assert_eq!(blur.scratch_capacity_pixels(), 0);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[16, 21, 16]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[21, 33, 21]);
    assert_eq!(&plane.data()[8..11], &[16, 21, 16]);
}

#[test]
fn gaussian_blur_matches_oracle_across_bench_fixture_patterns() {
    let width = 17usize;
    let height = 9usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 3,
                y_step: 5,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 1,
                cols: 2,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 3,
                low: 16,
                high: 240,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 7,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];

    for (pattern_name, pattern) in patterns {
        let src = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build()
            .expect("src");
        let source = visible_luma_bytes(&src, width, height);
        let expected = gaussian_3x3_clamp_oracle(&source, width, height);
        let mut dst = luma_dst(width as u32, height as u32, 3);

        GaussianBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("gaussian blur");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width, height),
            expected,
            "fixture {pattern_name}"
        );
        assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn gaussian_blur_reads_packed_bgr_luma() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 1);

    GaussianBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("gaussian blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    assert_eq!(&plane.data()[2..3], &[0xA5]);
}

#[test]
fn gaussian_blur_metrics_report_path_io_scratch_and_stages() {
    let src = luma_src(3, 3, 1, &[10, 20, 30, 40, 50, 60, 70, 80, 90]);
    let mut dst = luma_dst(3, 3, 1);
    let mut blur = GaussianBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("gaussian blur");

    let metrics = blur.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterGaussianBlur
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 9);
    assert_eq!(metrics.counters.output_pixels_written, 9);
    assert_eq!(metrics.counters.input_bytes_read, 9);
    assert_eq!(metrics.counters.output_bytes_written, 9);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        blur.scratch_capacity_bytes()
    );
    assert_eq!(
        blur.retained_capacity_bytes(),
        blur.scratch_capacity_bytes()
    );
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(metrics.stage_timings.len(), 3);
    assert_eq!(metrics.stage_timings[0].stage_id, 1);
    assert_eq!(metrics.stage_timings[1].stage_id, 2);
    assert_eq!(metrics.stage_timings[2].stage_id, 3);
}

#[test]
fn recursive_gaussian_blur_is_named_opt_in_and_smooths_impulses() {
    let src = luma_src(
        5,
        5,
        1,
        &[
            0, 0, 0, 0, 0, //
            0, 0, 0, 0, 0, //
            0, 0, 255, 0, 0, //
            0, 0, 0, 0, 0, //
            0, 0, 0, 0, 0,
        ],
    );
    let mut dst = luma_dst(5, 5, 1);
    let mut blur = RecursiveGaussianBlur::new(RecursiveGaussianConfig {
        sigma: 2.0,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("recursive gaussian");

    let out = visible_luma_bytes(dst.as_frame(), 5, 5);
    assert!(out[12] < 255);
    assert!(out[12] > out[7]);
    assert!(out[7].abs_diff(out[17]) <= 2);
    assert!(out[11].abs_diff(out[13]) <= 2);
    assert!(blur.scratch_capacity_bytes() >= 25 * std::mem::size_of::<f32>());
    assert_eq!(
        blur.retained_capacity_bytes(),
        blur.scratch_capacity_bytes()
    );
    assert_luma_padding(dst.as_frame(), 5, 5, 0xA5);
}

#[test]
fn recursive_gaussian_rejects_non_positive_sigma_and_non_clamp_border() {
    let src = luma_src(2, 2, 0, &[0, 1, 2, 3]);
    let mut dst = luma_dst(2, 2, 0);

    let err = RecursiveGaussianBlur::new(RecursiveGaussianConfig {
        sigma: 0.0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect_err("invalid sigma");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let err = RecursiveGaussianBlur::new(RecursiveGaussianConfig {
        sigma: 1.0,
        border: BorderMode::Mirror,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect_err("unsupported border");
    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
}

#[test]
fn gaussian_blur_rejects_derived_luma_when_native_path_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 1);
    let mut blur = GaussianBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary)
    .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        blur.apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(blur.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(blur.metrics().counters.fallback_paths, 1);
    assert_eq!(
        blur.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn median_blur_reads_packed_bgr_luma_through_row_cache() {
    let pixels = [10, 90, 20, 40, 255, 60, 70, 30, 80];
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(1)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("src rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..3 {
                let value = pixels[y * 3 + x];
                let start = x * 3;
                row.data()[start..start + 3].copy_from_slice(&[value, value, value]);
            }
        });
    let mut dst = luma_dst(3, 3, 2);

    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), 3, 3),
        median_blur_oracle(&pixels, 3, 3, 1)
    );
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[3..5], &[0xA5, 0xA5]);
}

#[test]
fn median_blur_removes_isolated_impulse() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 255;
            }
        });
    let mut dst = luma_dst(3, 3, 1);
    let mut blur = MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    assert!(blur.scratch_capacity_pixels() >= 9);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 0]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[0, 0, 0]);
    assert_eq!(&plane.data()[8..11], &[0, 0, 0]);
}

#[test]
fn median_blur_radius_two_matches_clamp_oracle() {
    let source = [
        7, 11, 23, 41, 89, 13, 251, 29, 37, 43, 19, 31, 127, 47, 53, 59, 61, 67, 241, 71, 73, 79,
        83, 97, 101,
    ];
    let src = luma_src(5, 5, 1, &source);
    let mut dst = luma_dst(5, 5, 2);
    let mut blur = MedianBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), 5, 5),
        median_blur_oracle(&source, 5, 5, 2)
    );
    assert!(blur.scratch_capacity_pixels() <= 256);
}

#[test]
fn median_blur_radius_three_matches_clamp_oracle_without_window_scratch() {
    let source = [
        7, 11, 23, 41, 89, 107, 131, 13, 251, 29, 37, 43, 97, 103, 19, 31, 127, 47, 53, 59, 61, 67,
        241, 71, 73, 79, 83, 101, 109, 113, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181, 191,
        193,
    ];
    let src = luma_src(7, 6, 1, &source);
    let mut dst = luma_dst(7, 6, 2);
    let mut blur = MedianBlur::new(BlurConfig {
        radius: 3,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), 7, 6),
        median_blur_oracle(&source, 7, 6, 3)
    );
    assert_eq!(
        blur.scratch_capacity_pixels(),
        0,
        "clamp radius > 1 should use the stack histogram path, not per-pixel window scratch"
    );
}

#[test]
fn median_blur_metrics_report_derived_luma_path_and_scratch() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("src");
    let mut dst = luma_dst(3, 3, 0);
    let mut blur = MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    let metrics = blur.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterMedianBlur);
    assert_eq!(metrics.selected_path, CvPathKind::DerivedLuma);
    assert_eq!(metrics.input_format, Some(FourCc::BGR3));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 9);
    assert_eq!(metrics.counters.output_pixels_written, 9);
    assert_eq!(metrics.counters.input_bytes_read, 27);
    assert_eq!(metrics.counters.output_bytes_written, 9);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        blur.scratch_capacity_pixels()
    );
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
}

#[test]
fn median_blur_uses_border_policy() {
    let src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .pattern(FixturePattern::Solid(90))
    .build()
    .expect("src");
    let mut dst = luma_dst(1, 1, 0);

    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Constant(0),
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..1], &[0]);
}

#[test]
fn bilateral_and_speckle_denoise_reduce_impulses_without_padding_writes() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(20))
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 200;
            }
        });
    let mut bilateral = luma_dst(3, 3, 1);
    let mut speckle = luma_dst(3, 3, 1);

    BilateralFilter::new(BilateralConfig {
        radius: 1,
        spatial_sigma: 1.0,
        range_sigma: 80.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut bilateral,
    })
    .expect("bilateral");
    SpeckleDenoise::new(SpeckleDenoiseConfig {
        radius: 1,
        threshold: 80,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut speckle,
    })
    .expect("speckle");

    let bilateral_plane = bilateral
        .as_frame()
        .planes()
        .pop()
        .expect("bilateral plane");
    assert!(bilateral_plane.data()[4] < 200);
    assert_eq!(&bilateral_plane.data()[3..4], &[0xA5]);
    let speckle_plane = speckle.as_frame().planes().pop().expect("speckle plane");
    assert_eq!(speckle_plane.data()[4], 20);
    assert_eq!(&speckle_plane.data()[3..4], &[0xA5]);
}

#[test]
fn speckle_metrics_report_native_path_and_scratch() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(20))
    .build()
    .expect("src");
    let mut dst = luma_dst(3, 3, 0);
    let mut speckle = SpeckleDenoise::new(SpeckleDenoiseConfig {
        radius: 1,
        threshold: 80,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    speckle
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("speckle");

    let metrics = speckle.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterSpeckleDenoise);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 9);
    assert_eq!(metrics.counters.output_pixels_written, 9);
    assert_eq!(metrics.counters.input_bytes_read, 9);
    assert_eq!(metrics.counters.output_bytes_written, 9);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        speckle.scratch_capacity_pixels()
    );
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
}

#[test]
fn bilateral_filter_radius_one_matches_clamp_gaussian_oracle() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    };

    BilateralFilter::new(config)
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("bilateral");

    let actual = visible_luma_bytes(dst.as_frame(), 5, 4);
    let expected = bilateral_clamp_oracle(&source, 5, 4, config);
    for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
        assert!(
            actual.abs_diff(expected) <= 1,
            "bilateral pixel {index}: actual {actual}, expected {expected}"
        );
    }
}

#[test]
fn bilateral_filter_radius_one_unrolled_interior_row_matches_clamp_oracle() {
    let width = 12usize;
    let height = 3usize;
    let source = [
        10, 18, 26, 45, 90, 120, 160, 190, 210, 180, 96, 40, 20, 34, 80, 210, 75, 55, 200, 45, 225,
        85, 60, 30, 15, 28, 50, 100, 130, 170, 205, 220, 190, 120, 70, 35,
    ];
    let src = luma_src(width as u32, height as u32, 1, &source);
    let mut dst = luma_dst(width as u32, height as u32, 1);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    };

    BilateralFilter::new(config)
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("bilateral");

    let actual = visible_luma_bytes(dst.as_frame(), width, height);
    let expected = bilateral_clamp_oracle(&source, width, height, config);
    for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
        assert!(
            actual.abs_diff(expected) <= 1,
            "unrolled bilateral pixel {index}: actual {actual}, expected {expected}"
        );
    }
    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
}

#[test]
fn bilateral_filter_matches_oracle_across_bench_fixture_patterns() {
    let width = 17usize;
    let height = 9usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 3,
                y_step: 5,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 1,
                cols: 2,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 3,
                low: 16,
                high: 240,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 7,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];
    let configs = [
        (
            "square",
            BilateralConfig {
                radius: 1,
                spatial_sigma: 1.25,
                range_sigma: 32.0,
                border: BorderMode::Clamp,
                spatial_support: BilateralSpatialSupport::Square,
            },
        ),
        (
            "disc",
            BilateralConfig {
                radius: 1,
                spatial_sigma: 1.25,
                range_sigma: 32.0,
                border: BorderMode::Clamp,
                spatial_support: BilateralSpatialSupport::Disc,
            },
        ),
    ];

    for (pattern_name, pattern) in patterns {
        for (support_name, config) in configs {
            let src = FrameFixture::new(size)
                .stride_padding(2)
                .pattern(pattern)
                .build()
                .expect("src");
            let source = visible_luma_bytes(&src, width, height);
            let expected = bilateral_clamp_oracle(&source, width, height, config);
            let mut dst = luma_dst(width as u32, height as u32, 3);

            BilateralFilter::new(config)
                .apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("bilateral");

            let actual = visible_luma_bytes(dst.as_frame(), width, height);
            for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
                assert!(
                    actual.abs_diff(expected) <= 1,
                    "{pattern_name} {support_name} bilateral pixel {index}: actual {actual}, expected {expected}"
                );
            }
            assert_luma_padding(dst.as_frame(), width, height, 0xA5);
        }
    }
}

#[test]
fn fast_guided_filter_preserves_constant_luma() {
    let source = [96u8; 25];
    let src = luma_src(5, 5, 2, &source);
    let mut dst = luma_dst(5, 5, 3);
    let config = FastGuidedFilterConfig {
        radius: 2,
        epsilon: 64.0,
        subsampling: 1,
        border: BorderMode::Clamp,
    };

    FastGuidedFilter::new(config)
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("fast guided filter");

    assert_eq!(visible_luma_bytes(dst.as_frame(), 5, 5), source);
    assert_luma_padding(dst.as_frame(), 5, 5, 0xA5);
}

#[test]
fn fast_guided_filter_smooths_impulse_without_flattening_edges() {
    let source = [
        10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 240, 10, 10, 10, 10, 10, 10, 10, 10, 10,
        10, 10, 10,
    ];
    let src = luma_src(5, 5, 1, &source);
    let mut dst = luma_dst(5, 5, 2);
    let config = FastGuidedFilterConfig {
        radius: 2,
        epsilon: 512.0,
        subsampling: 1,
        border: BorderMode::Clamp,
    };

    FastGuidedFilter::new(config)
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("fast guided filter");

    let actual = visible_luma_bytes(dst.as_frame(), 5, 5);
    assert!(
        actual[12] < 240,
        "center impulse was not reduced: {actual:?}"
    );
    assert!(
        actual[12] > actual[11],
        "guided response should preserve the impulse as a local maximum: {actual:?}"
    );
    assert!(
        actual[11] > 10,
        "neighboring pixels should receive some smoothing contribution: {actual:?}"
    );
    assert_luma_padding(dst.as_frame(), 5, 5, 0xA5);
}

#[test]
fn fast_guided_filter_metrics_report_native_path_and_retained_scratch() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let mut filter = FastGuidedFilter::new(FastGuidedFilterConfig {
        radius: 2,
        epsilon: 64.0,
        subsampling: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    filter
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("fast guided filter");

    let metrics = filter.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.operation_id, CvOperationId::FilterFastGuided);
    assert_eq!(metrics.counters.input_pixels_read, 20);
    assert_eq!(metrics.counters.output_pixels_written, 20);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        filter.scratch_capacity_bytes()
    );
    assert!(filter.retained_capacity_bytes() > 20);
}

#[test]
fn bilateral_metrics_report_path_io_scratch_and_stages() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    };
    let mut filter = BilateralFilter::new(config).with_metrics_level(CvMetricsLevel::Detailed);

    filter
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("bilateral");

    let metrics = filter.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterBilateral
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 20);
    assert_eq!(metrics.counters.output_pixels_written, 20);
    assert_eq!(metrics.counters.input_bytes_read, 20);
    assert_eq!(metrics.counters.output_bytes_written, 20);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        filter.scratch_capacity_bytes()
    );
    assert_eq!(
        filter.retained_capacity_bytes(),
        filter.scratch_capacity_bytes()
    );
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4]
    );
}

#[test]
fn bilateral_rejects_derived_luma_when_native_path_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 1);
    let mut filter = BilateralFilter::new(BilateralConfig {
        radius: 1,
        spatial_sigma: 1.0,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    })
    .with_metrics_level(CvMetricsLevel::Summary)
    .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        filter.apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(filter.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(filter.metrics().counters.fallback_paths, 1);
    assert_eq!(
        filter.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn bilateral_filter_radius_one_disc_support_matches_clamp_oracle() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Disc,
    };

    BilateralFilter::new(config)
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("bilateral");

    let actual = visible_luma_bytes(dst.as_frame(), 5, 4);
    let expected = bilateral_clamp_oracle(&source, 5, 4, config);
    for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
        assert!(
            actual.abs_diff(expected) <= 1,
            "disc bilateral pixel {index}: actual {actual}, expected {expected}"
        );
    }
}

#[test]
fn bilateral_cached_derived_luma_matches_native_luma() {
    const VALUES: [[u8; 4]; 3] = [[10, 40, 80, 120], [20, 200, 90, 130], [30, 50, 100, 140]];

    let mut native_src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("native src");
    native_src
        .visible_rows_mut(0)
        .expect("native rows")
        .for_each_row_mut(|y, mut row| row.data().copy_from_slice(&VALUES[y]));
    let mut native_dst = luma_dst(4, 3, 0);
    BilateralFilter::new(BilateralConfig {
        radius: 1,
        spatial_sigma: 1.5,
        range_sigma: 16.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    })
    .apply(FrameToFrameArgs {
        src: &native_src,
        dst: &mut native_dst,
    })
    .expect("native bilateral");
    let expected = native_dst
        .as_frame()
        .planes()
        .pop()
        .expect("native dst")
        .data()
        .to_vec();

    for format in [
        FixtureFormat::Yuyv,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
    ] {
        let mut src = FrameFixture::new(FixtureSize {
            width: 4,
            height: 3,
        })
        .format(format)
        .pattern(FixturePattern::Solid(0))
        .build()
        .expect("derived src");
        src.visible_rows_mut(0)
            .expect("derived rows")
            .for_each_row_mut(|y, mut row| match format {
                FixtureFormat::Yuyv => {
                    for (pixel, value) in row.data().chunks_exact_mut(2).zip(VALUES[y]) {
                        pixel[0] = value;
                        pixel[1] = 128;
                    }
                }
                FixtureFormat::Bgr3 => {
                    for (pixel, value) in row.data().chunks_exact_mut(3).zip(VALUES[y]) {
                        pixel.copy_from_slice(&[value, value, value]);
                    }
                }
                FixtureFormat::Rgba => {
                    for (pixel, value) in row.data().chunks_exact_mut(4).zip(VALUES[y]) {
                        pixel.copy_from_slice(&[value, value, value, 255]);
                    }
                }
                _ => unreachable!("test only covers cached derived-luma formats"),
            });
        let mut dst = luma_dst(4, 3, 0);
        let mut op = BilateralFilter::new(BilateralConfig {
            radius: 1,
            spatial_sigma: 1.5,
            range_sigma: 16.0,
            border: BorderMode::Clamp,
            spatial_support: BilateralSpatialSupport::Square,
        });

        op.apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("derived bilateral");

        let plane = dst.as_frame().planes().pop().expect("derived dst");
        assert_eq!(plane.data(), expected.as_slice());
        assert!(op.scratch_capacity_bytes() >= 3 * 256 * std::mem::size_of::<u32>());
    }
}

#[test]
fn local_filters_cover_rank_min_max_mean_and_range_modes() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 30, 90]));
    let mut min = luma_dst(3, 1, 0);
    let mut max = luma_dst(3, 1, 0);
    let mut mean = luma_dst(3, 1, 0);
    let mut range = luma_dst(3, 1, 0);
    let mut rank = luma_dst(3, 1, 0);

    for (mode, dst) in [
        (LocalFilterMode::Min, &mut min),
        (LocalFilterMode::Max, &mut max),
        (LocalFilterMode::Mean, &mut mean),
        (LocalFilterMode::Range, &mut range),
        (LocalFilterMode::Rank { rank: 100 }, &mut rank),
    ] {
        LocalFilter::new(LocalFilterConfig {
            radius: 1,
            mode,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs { src: &src, dst })
        .expect("local filter");
    }

    assert_eq!(
        min.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[10, 10, 30]
    );
    assert_eq!(
        max.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[30, 90, 90]
    );
    assert_eq!(
        mean.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[17, 43, 70]
    );
    assert_eq!(
        range
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[20, 80, 60]
    );
    assert_eq!(
        rank.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[30, 90, 90]
    );
}

#[test]
fn local_filter_metrics_report_native_path_and_scratch() {
    let src = luma_src(3, 1, 0, &[10, 30, 90]);
    let mut dst = luma_dst(3, 1, 0);
    let mut filter = LocalFilter::new(LocalFilterConfig {
        radius: 1,
        mode: LocalFilterMode::Range,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    filter
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("local filter");

    let metrics = filter.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterLocal);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 3);
    assert_eq!(metrics.counters.output_pixels_written, 3);
    assert_eq!(metrics.counters.input_bytes_read, 3);
    assert_eq!(metrics.counters.output_bytes_written, 3);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        filter.scratch_capacity_pixels()
    );
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
}

#[test]
fn local_filters_match_full_frame_clamp_oracles() {
    let source = [
        5, 30, 80, 120, 160, 20, 45, 90, 140, 180, 15, 60, 110, 150, 210, 35, 70, 100, 170, 220,
    ];
    let src = luma_src(5, 4, 2, &source);

    for mode in [
        LocalFilterMode::Min,
        LocalFilterMode::Max,
        LocalFilterMode::Mean,
        LocalFilterMode::Range,
        LocalFilterMode::Median,
        LocalFilterMode::Rank { rank: 75 },
    ] {
        let mut dst = luma_dst(5, 4, 3);
        LocalFilter::new(LocalFilterConfig {
            radius: 1,
            mode,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("local filter");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 5, 4),
            local_filter_clamp_oracle(&source, 5, 4, 1, mode),
            "mode {mode:?}"
        );
    }
}

#[test]
fn generic_local_min_max_mean_range_stream_without_window_scratch() {
    let source = [
        5, 30, 80, 120, 160, 20, 45, 90, 140, 180, 15, 60, 110, 150, 210, 35, 70, 100, 170, 220,
    ];
    let src = luma_src(5, 4, 2, &source);

    for mode in [
        LocalFilterMode::Min,
        LocalFilterMode::Max,
        LocalFilterMode::Mean,
        LocalFilterMode::Range,
    ] {
        let mut dst = luma_dst(5, 4, 3);
        let mut filter = LocalFilter::new(LocalFilterConfig {
            radius: 2,
            mode,
            border: BorderMode::Clamp,
        });
        filter
            .apply(FrameToFrameArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("local filter");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 5, 4),
            local_filter_clamp_oracle(&source, 5, 4, 2, mode),
            "mode {mode:?}"
        );
        if mode == LocalFilterMode::Mean {
            assert_eq!(filter.scratch_capacity_pixels(), 0);
        } else {
            assert!(filter.scratch_capacity_pixels() <= 10 * 5 + 5 * std::mem::size_of::<usize>());
        }
    }
}

#[test]
fn large_local_min_max_range_use_separable_clamp_path() {
    let source = [
        5, 30, 80, 120, 160, 200, 240, 20, 45, 90, 140, 180, 210, 230, 15, 60, 110, 150, 190, 215,
        235, 35, 70, 100, 170, 220, 225, 245, 10, 55, 95, 135, 175, 205, 250, 25, 65, 105, 145,
        185, 195, 255,
    ];
    let src = luma_src(7, 6, 2, &source);

    for mode in [
        LocalFilterMode::Min,
        LocalFilterMode::Max,
        LocalFilterMode::Range,
    ] {
        let mut dst = luma_dst(7, 6, 3);
        let mut filter = LocalFilter::new(LocalFilterConfig {
            radius: 3,
            mode,
            border: BorderMode::Clamp,
        });
        filter
            .apply(FrameToFrameArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("large local min/max filter");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 7, 6),
            local_filter_clamp_oracle(&source, 7, 6, 3, mode),
            "mode {mode:?}"
        );
        assert!(
            filter.scratch_capacity_pixels()
                <= source.len() * 4 + 13 * std::mem::size_of::<usize>(),
            "unexpected retained scratch for mode {mode:?}: {}",
            filter.scratch_capacity_pixels()
        );
    }
}

#[test]
fn local_window_filters_match_oracles_for_one_row_and_one_column() {
    let one_row = [9, 80, 12, 200, 33];
    let row_src = luma_src(5, 1, 2, &one_row);
    let mut gaussian_row = luma_dst(5, 1, 1);
    GaussianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &row_src,
        dst: &mut gaussian_row,
    })
    .expect("one-row gaussian blur");
    assert_eq!(
        visible_luma_bytes(gaussian_row.as_frame(), 5, 1),
        gaussian_3x3_clamp_oracle(&one_row, 5, 1)
    );

    let mut local_row = luma_dst(5, 1, 1);
    LocalFilter::new(LocalFilterConfig {
        radius: 1,
        mode: LocalFilterMode::Range,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &row_src,
        dst: &mut local_row,
    })
    .expect("one-row local range");
    assert_eq!(
        visible_luma_bytes(local_row.as_frame(), 5, 1),
        local_filter_clamp_oracle(&one_row, 5, 1, 1, LocalFilterMode::Range)
    );

    let one_column = [9, 80, 12, 200, 33];
    let column_src = luma_src(1, 5, 2, &one_column);
    let mut median_column = luma_dst(1, 5, 2);
    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &column_src,
        dst: &mut median_column,
    })
    .expect("one-column median blur");
    assert_eq!(
        visible_luma_bytes(median_column.as_frame(), 1, 5),
        median_blur_oracle(&one_column, 1, 5, 1)
    );
}

#[test]
fn box_blur_rejects_non_luma_destination() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("src");
    let mut dst = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(FixtureFormat::Bgr3)
        .build()
        .expect("dst"),
    );

    let err = BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect_err("non-luma destination should fail");

    assert!(matches!(err, EidosError::InvalidRasterRole { .. }));
}

#[test]
fn box_blur_returns_typed_errors_for_unsupported_sources() {
    let compressed = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed");
    let mut dst = luma_dst(2, 2, 0);

    let err = BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &compressed,
        dst: &mut dst,
    })
    .expect_err("compressed source should fail");

    assert!(matches!(
        err,
        EidosError::FrameNotReadable { .. } | EidosError::UnsupportedFormat { .. }
    ));
}

#[test]
fn sobel_edges_writes_edge_frame_without_touching_padding() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(4, 2, 2);

    let mut sobel = SobelEdges::new();
    sobel
        .apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("sobel");
    assert_eq!(
        sobel.retained_capacity_bytes(),
        sobel.scratch_capacity_bytes()
    );

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[1, 2, 2, 1]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[6..10], &[1, 2, 2, 1]);
}

#[test]
fn sobel_edges_reads_packed_bgr_luma() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(3, 1, 0);

    SobelEdges::new()
        .apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("sobel");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[3, 6, 3]);
}

#[test]
fn convolution_applies_static_kernel_to_luma_rows() {
    static SHARPEN: [i16; 9] = [0, -1, 0, -1, 5, -1, 0, -1, 0];
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(3, 1, 0);

    let mut op = ConvolveLuma::new(ConvolutionConfig {
        kernel: &SHARPEN,
        width: 3,
        height: 3,
        divisor: 1,
        offset: 0,
        border: BorderMode::Clamp,
        normalization: KernelNormalization::None,
    });
    op.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("convolve");
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[0, 1, 3]);
}

#[test]
fn f32_convolution_plan_applies_owned_kernel_anchor_and_border() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 20, 40]));
    let mut dst = luma_dst(3, 1, 1);
    let plan = F32KernelPlan::new(F32KernelConfig {
        kernel: vec![1.0, 1.0, 1.0],
        width: 3,
        height: 1,
        anchor_x: 1,
        anchor_y: 0,
        scale: 1.0 / 3.0,
        offset: 0.0,
        border: BorderMode::Clamp,
    })
    .expect("plan");

    let mut op = ConvolveLumaF32::new(plan);
    op.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("f32 convolve");
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[13, 23, 33]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
}

#[test]
fn laplacian_edge_config_writes_edges() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(3, 1, 0);

    EdgeLuma::new(EdgeConfig::laplacian())
        .apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("laplacian");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[1, 0, 1]);
}

#[test]
fn roberts_edge_config_writes_diagonal_gradient() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data().copy_from_slice(&[10, 20]);
            } else {
                row.data().copy_from_slice(&[30, 60]);
            }
        });
    let mut dst = edge_dst(2, 2, 1);

    EdgeLuma::new(EdgeConfig::roberts())
        .apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("roberts");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[60, 80]);
    assert_eq!(&plane.data()[2..3], &[0xA5]);
}

#[test]
fn named_edge_kernels_match_full_frame_oracles() {
    let source = [
        3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149, 163, 181, 193, 211, 223, 227, 239, 251,
    ];
    let src = luma_src(5, 4, 2, &source);

    for config in [
        EdgeConfig::sobel(),
        EdgeConfig::scharr(),
        EdgeConfig::prewitt(),
        EdgeConfig::laplacian(),
        EdgeConfig::roberts(),
    ] {
        let mut dst = edge_dst(5, 4, 3);
        EdgeLuma::new(config)
            .apply(EdgeArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("edge luma");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 5, 4),
            edge_kernel_oracle(&source, 5, 4, config.kernel),
            "kernel {:?}",
            config.kernel
        );
    }
}

#[test]
fn named_edge_kernels_match_one_column_oracles_without_touching_padding() {
    let source = [9, 80, 12, 200, 33];
    let src = luma_src(1, 5, 2, &source);

    for config in [
        EdgeConfig::sobel(),
        EdgeConfig::scharr(),
        EdgeConfig::prewitt(),
        EdgeConfig::laplacian(),
        EdgeConfig::roberts(),
    ] {
        let mut dst = edge_dst(1, 5, 3);
        EdgeLuma::new(config)
            .apply(EdgeArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("one-column edge luma");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 1, 5),
            edge_kernel_oracle(&source, 1, 5, config.kernel),
            "kernel {:?}",
            config.kernel
        );

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        let stride = plane.stride();
        for y in 0..5 {
            assert_eq!(
                &plane.data()[y * stride + 1..y * stride + stride],
                &[0xA5; 3],
                "kernel {:?} row {y} padding",
                config.kernel
            );
        }
    }
}

#[test]
fn dog_log_and_non_max_suppression_write_edge_primitives() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 0, 255, 0, 0]));
    let mut dog = luma_dst(5, 1, 0);
    let mut log = edge_dst(5, 1, 0);

    DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 0,
        large_radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dog,
    })
    .expect("dog");
    LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(EdgeArgs {
        src: &src,
        dst: &mut log,
    })
    .expect("log");

    assert!(
        dog.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data()[2]
            > 0
    );
    assert!(
        log.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data()[2]
            > 0
    );

    let mut magnitude = edge_dst(5, 1, 0);
    magnitude
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("mag rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 20, 50, 20, 0]));
    let mut orientation = luma_dst(5, 1, 0);
    orientation
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("ori rows")
        .for_each_row_mut(|_, mut row| row.data().fill(0));
    let mut nms = edge_dst(5, 1, 0);

    NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 10 })
        .apply(EdgeToEdgeArgs {
            magnitude: &magnitude,
            orientation: &orientation,
            dst: &mut nms,
        })
        .expect("nms");

    assert_eq!(
        nms.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 0, 50, 0, 0]
    );
}

#[test]
fn dog_metrics_report_path_io_scratch_and_stage_breakdown() {
    let src = luma_src(5, 1, 0, &[0, 0, 255, 0, 0]);
    let mut dst = luma_dst(5, 1, 0);
    let mut dog = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 0,
        large_radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    dog.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("dog");

    let metrics = dog.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterDifferenceOfGaussians
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 5);
    assert_eq!(metrics.counters.output_pixels_written, 5);
    assert_eq!(metrics.counters.input_bytes_read, 5);
    assert_eq!(metrics.counters.output_bytes_written, 5);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        dog.scratch_capacity_bytes()
    );
    assert_eq!(dog.retained_capacity_bytes(), dog.scratch_capacity_bytes());
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5]
    );
}

#[test]
fn dog_rejects_derived_luma_when_native_path_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 0);
    let mut dog = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 0,
        large_radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary)
    .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        dog.apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(dog.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(dog.metrics().counters.fallback_paths, 1);
    assert_eq!(
        dog.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn log_metrics_report_path_io_scratch_and_stage_breakdown() {
    let src = luma_src(5, 1, 0, &[0, 0, 255, 0, 0]);
    let mut dst = edge_dst(5, 1, 0);
    let mut log = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
        radius: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    log.apply(EdgeArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("log");

    let metrics = log.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterLaplacianOfGaussian
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 5);
    assert_eq!(metrics.counters.output_pixels_written, 5);
    assert_eq!(metrics.counters.input_bytes_read, 5);
    assert_eq!(metrics.counters.output_bytes_written, 5);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        log.scratch_capacity_bytes()
    );
    assert_eq!(log.retained_capacity_bytes(), log.scratch_capacity_bytes());
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
}

#[test]
fn log_rejects_derived_luma_when_native_path_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = edge_dst(2, 1, 0);
    let mut log = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary)
    .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        log.apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(log.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(log.metrics().counters.fallback_paths, 1);
    assert_eq!(
        log.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn non_max_suppression_matches_orientation_sector_oracle() {
    let magnitude_values = [
        0, 10, 20, 10, 0, 5, 80, 40, 70, 5, 5, 30, 90, 30, 5, 0, 60, 40, 50, 0,
    ];
    let orientation_values = [
        0, 0, 0, 0, 0, 64, 64, 64, 64, 64, 32, 32, 32, 32, 32, 96, 96, 96, 96, 96,
    ];
    let mut magnitude = edge_dst(5, 4, 2);
    let mut orientation = luma_dst(5, 4, 2);
    {
        let mut rows = magnitude
            .as_frame_mut()
            .visible_rows_mut(0)
            .expect("mag rows");
        rows.for_each_row_mut(|y, mut row| {
            row.data()[0..5].copy_from_slice(&magnitude_values[y * 5..y * 5 + 5]);
        });
    }
    {
        let mut rows = orientation
            .as_frame_mut()
            .visible_rows_mut(0)
            .expect("orientation rows");
        rows.for_each_row_mut(|y, mut row| {
            row.data()[0..5].copy_from_slice(&orientation_values[y * 5..y * 5 + 5]);
        });
    }
    let mut dst = edge_dst(5, 4, 3);

    NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 20 })
        .apply(EdgeToEdgeArgs {
            magnitude: &magnitude,
            orientation: &orientation,
            dst: &mut dst,
        })
        .expect("nms");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), 5, 4),
        non_max_suppression_oracle(&magnitude_values, &orientation_values, 5, 4, 20)
    );
}

#[test]
fn non_max_suppression_unrolled_interior_row_matches_oracle() {
    let width = 12usize;
    let height = 3usize;
    let magnitude_values = [
        0, 20, 30, 40, 50, 60, 70, 80, 90, 80, 70, 0, 10, 40, 90, 30, 120, 20, 130, 40, 140, 30,
        150, 10, 0, 25, 35, 45, 55, 65, 75, 85, 95, 85, 75, 0,
    ];
    let orientation_values = [
        0, 0, 32, 64, 96, 128, 160, 192, 224, 16, 48, 0, 0, 32, 64, 96, 128, 160, 192, 224, 16, 48,
        80, 0, 0, 96, 64, 32, 0, 224, 192, 160, 128, 96, 64, 0,
    ];
    let mut magnitude = edge_dst(width as u32, height as u32, 1);
    let mut orientation = luma_dst(width as u32, height as u32, 1);
    {
        let mut rows = magnitude
            .as_frame_mut()
            .visible_rows_mut(0)
            .expect("mag rows");
        rows.for_each_row_mut(|y, mut row| {
            let start = y * width;
            row.data()[0..width].copy_from_slice(&magnitude_values[start..start + width]);
        });
    }
    {
        let mut rows = orientation
            .as_frame_mut()
            .visible_rows_mut(0)
            .expect("orientation rows");
        rows.for_each_row_mut(|y, mut row| {
            let start = y * width;
            row.data()[0..width].copy_from_slice(&orientation_values[start..start + width]);
        });
    }
    let mut dst = edge_dst(width as u32, height as u32, 1);

    NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 25 })
        .apply(EdgeToEdgeArgs {
            magnitude: &magnitude,
            orientation: &orientation,
            dst: &mut dst,
        })
        .expect("nms");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), width, height),
        non_max_suppression_oracle(&magnitude_values, &orientation_values, width, height, 25)
    );
    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
}

#[test]
fn non_max_suppression_matches_oracle_across_bench_fixture_patterns() {
    let width = 17usize;
    let height = 9usize;
    let threshold = 32u8;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 3,
                y_step: 5,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 1,
                cols: 2,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 3,
                low: 16,
                high: 240,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 7,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];

    for (name, pattern) in patterns {
        let magnitude_frame = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build()
            .expect("magnitude");
        let orientation_frame = FrameFixture::new(size)
            .stride_padding(1)
            .pattern(FixturePattern::SubpixelGradient {
                origin: 11,
                x_step: 37,
                y_step: 73,
            })
            .build()
            .expect("orientation");
        let magnitude_values = visible_luma_bytes(&magnitude_frame, width, height);
        let orientation_values = visible_luma_bytes(&orientation_frame, width, height);
        let expected = non_max_suppression_oracle(
            &magnitude_values,
            &orientation_values,
            width,
            height,
            threshold,
        );
        let magnitude = EdgeFrame::from_frame_unchecked(magnitude_frame);
        let orientation = LumaFrame::from_frame_unchecked(orientation_frame);
        let mut dst = edge_dst(width as u32, height as u32, 3);

        NonMaxSuppression::new(NonMaxSuppressionConfig { threshold })
            .apply(EdgeToEdgeArgs {
                magnitude: &magnitude,
                orientation: &orientation,
                dst: &mut dst,
            })
            .expect("nms");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width, height),
            expected,
            "{name}"
        );
        assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn non_max_suppression_matches_degenerate_orientation_oracles() {
    let cases: &[(usize, usize, &[u8], &[u8], usize)] = &[
        (5, 1, &[0, 90, 140, 90, 0], &[0, 32, 64, 96, 128], 3),
        (1, 5, &[0, 90, 140, 90, 0], &[0, 32, 64, 96, 128], 2),
    ];

    for &(width, height, magnitude_values, orientation_values, padding) in cases {
        let mut magnitude = edge_dst(width as u32, height as u32, padding);
        let mut orientation = luma_dst(width as u32, height as u32, padding);
        {
            let mut rows = magnitude
                .as_frame_mut()
                .visible_rows_mut(0)
                .expect("mag rows");
            rows.for_each_row_mut(|y, mut row| {
                let start = y * width;
                row.data()[0..width].copy_from_slice(&magnitude_values[start..start + width]);
            });
        }
        {
            let mut rows = orientation
                .as_frame_mut()
                .visible_rows_mut(0)
                .expect("orientation rows");
            rows.for_each_row_mut(|y, mut row| {
                let start = y * width;
                row.data()[0..width].copy_from_slice(&orientation_values[start..start + width]);
            });
        }
        let mut dst = edge_dst(width as u32, height as u32, padding);

        NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 20 })
            .apply(EdgeToEdgeArgs {
                magnitude: &magnitude,
                orientation: &orientation,
                dst: &mut dst,
            })
            .expect("nms");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width, height),
            non_max_suppression_oracle(magnitude_values, orientation_values, width, height, 20),
            "width={width} height={height}"
        );
        assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn dog_radius_1_2_preserves_repeated_row_binomial_result() {
    let source_row = [0u8, 16, 64, 128, 255];
    let mut src = FrameFixture::new(FixtureSize {
        width: source_row.len() as u32,
        height: 5,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&source_row));
    let mut dst = luma_dst(source_row.len() as u32, 5, 0);

    DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 1,
        large_radius: 2,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("dog");

    let mut expected = [0u8; 5];
    for x in 0..source_row.len() {
        let xm2 = x.saturating_sub(2);
        let xm1 = x.saturating_sub(1);
        let xp1 = (x + 1).min(source_row.len() - 1);
        let xp2 = (x + 2).min(source_row.len() - 1);
        let small_h =
            u16::from(source_row[xm1]) + 2 * u16::from(source_row[x]) + u16::from(source_row[xp1]);
        let large_h = u16::from(source_row[xm2])
            + 4 * u16::from(source_row[xm1])
            + 6 * u16::from(source_row[x])
            + 4 * u16::from(source_row[xp1])
            + u16::from(source_row[xp2]);
        let small = (4 * small_h + 8) >> 4;
        let large = (16 * large_h + 128) >> 8;
        expected[x] = small.abs_diff(large) as u8;
    }

    let rows = dst.as_frame().visible_rows(0).expect("dst rows");
    for y in 0..5 {
        assert_eq!(
            &rows.row(y).expect("row").data()[..source_row.len()],
            &expected
        );
    }
}

#[test]
fn dog_radius_modes_match_full_frame_gaussian_oracles() {
    let source = [
        3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149, 163, 181, 193, 211, 223, 227, 239, 251,
    ];
    let src = luma_src(5, 4, 2, &source);

    for (small_radius, large_radius) in [(0, 1), (1, 2)] {
        let mut dst = luma_dst(5, 4, 3);
        DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
            small_radius,
            large_radius,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("dog");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 5, 4),
            dog_clamp_oracle(&source, 5, 4, small_radius as usize, large_radius as usize),
            "DoG radius {small_radius}/{large_radius}"
        );
    }
}

#[test]
fn dog_matches_oracle_across_bench_fixture_patterns() {
    let width = 17usize;
    let height = 9usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 3,
                y_step: 5,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xD06_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 1,
                cols: 2,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 3,
                low: 16,
                high: 240,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 7,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];

    for (pattern_name, pattern) in patterns {
        let src = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build()
            .expect("src");
        let source = visible_luma_bytes(&src, width, height);
        let expected = dog_clamp_oracle(&source, width, height, 1, 2);
        let mut dst = luma_dst(width as u32, height as u32, 3);

        DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
            small_radius: 1,
            large_radius: 2,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("dog");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width, height),
            expected,
            "fixture {pattern_name}"
        );
        assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn dog_radius_modes_match_one_column_oracles_without_touching_padding() {
    let source = [8, 49, 200, 83, 17];
    let src = luma_src(1, 5, 2, &source);

    for (small_radius, large_radius) in [(0, 1), (1, 2)] {
        let mut dst = luma_dst(1, 5, 3);
        DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
            small_radius,
            large_radius,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("one-column dog");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 1, 5),
            dog_clamp_oracle(&source, 1, 5, small_radius as usize, large_radius as usize),
            "DoG radius {small_radius}/{large_radius}"
        );

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        let stride = plane.stride();
        for y in 0..5 {
            assert_eq!(
                &plane.data()[y * stride + 1..y * stride + stride],
                &[0xA5; 3],
                "DoG radius {small_radius}/{large_radius} row {y} padding"
            );
        }
    }
}

#[test]
fn scharr_edge_config_writes_edges() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(4, 2, 1);

    EdgeLuma::new(EdgeConfig::scharr())
        .apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("scharr");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[1, 2, 2, 1]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert_eq!(&plane.data()[5..9], &[1, 2, 2, 1]);
}

#[test]
fn prewitt_edge_config_writes_edges() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(4, 2, 1);

    let mut prewitt = EdgeLuma::new(EdgeConfig::prewitt());
    prewitt
        .apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("prewitt");
    assert_eq!(
        prewitt.retained_capacity_bytes(),
        prewitt.scratch_capacity_bytes()
    );

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[1, 2, 2, 1]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert_eq!(&plane.data()[5..9], &[1, 2, 2, 1]);
}

#[test]
fn gradient_output_writes_magnitude_and_orientation_frames() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut magnitude = edge_dst(4, 2, 1);
    let mut orientation = luma_dst(4, 2, 1);

    let mut gradient = GradientOutput::new(EdgeConfig::sobel());
    gradient
        .apply(GradientOutputArgs {
            src: &src,
            magnitude: &mut magnitude,
            orientation: Some(&mut orientation),
        })
        .expect("gradient");
    assert_eq!(
        gradient.retained_capacity_bytes(),
        gradient.scratch_capacity_bytes()
    );

    let magnitude_plane = magnitude
        .as_frame()
        .planes()
        .pop()
        .expect("magnitude plane");
    assert_eq!(&magnitude_plane.data()[0..4], &[1, 2, 2, 1]);
    assert_eq!(&magnitude_plane.data()[4..5], &[0xA5]);
    let orientation_plane = orientation
        .as_frame()
        .planes()
        .pop()
        .expect("orientation plane");
    assert_eq!(&orientation_plane.data()[0..4], &[128, 128, 128, 128]);
    assert_eq!(&orientation_plane.data()[4..5], &[0xA5]);
}

#[test]
fn gradient_output_can_write_magnitude_only() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut magnitude = edge_dst(3, 1, 0);

    GradientOutput::new(EdgeConfig::prewitt())
        .apply(GradientOutputArgs {
            src: &src,
            magnitude: &mut magnitude,
            orientation: None,
        })
        .expect("gradient");

    let plane = magnitude
        .as_frame()
        .planes()
        .pop()
        .expect("magnitude plane");
    assert_eq!(&plane.data()[0..3], &[1, 2, 1]);
}

#[test]
fn clahe_config_is_destination_required_contract() {
    let clahe = Clahe::new(ClaheConfig {
        tile_width: 8,
        tile_height: 8,
        clip_limit: 2,
    });

    assert_eq!(clahe.config().tile_width, 8);
}

#[test]
fn clahe_equalizes_luma_tiles_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame"),
    );

    Clahe::new(ClaheConfig {
        tile_width: 4,
        tile_height: 1,
        clip_limit: 0,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("clahe");

    let plane = frame.as_frame().planes().pop().expect("clahe plane");
    assert_eq!(&plane.data()[0..4], &[0, 85, 170, 255]);
}

#[test]
fn clahe_preserves_tile_padding() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(2)
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame"),
    );

    Clahe::new(ClaheConfig {
        tile_width: 2,
        tile_height: 1,
        clip_limit: 1,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("clahe");

    let plane = frame.as_frame().planes().pop().expect("clahe plane");
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
}

#[test]
fn clahe_exact_8x8_tile_matches_expected_equalization() {
    let mut frame = luma_dst(8, 8, 0);
    {
        let mut planes = frame.as_frame_mut().planes_mut();
        let mut plane = planes.pop().expect("clahe plane");
        for (index, value) in plane.data().iter_mut().take(64).enumerate() {
            *value = index as u8;
        }
    }

    Clahe::new(ClaheConfig {
        tile_width: 8,
        tile_height: 8,
        clip_limit: 0,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("clahe");

    let plane = frame.as_frame().planes().pop().expect("clahe plane");
    for (index, actual) in plane.data()[0..64].iter().copied().enumerate() {
        let expected = ((index as u64 * 255 + 31) / 63) as u8;
        assert_eq!(actual, expected, "equalized value at index {index}");
    }
}

#[test]
fn clahe_64bin_equalizes_quantized_luma_tiles_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[0, 4, 8, 12]));

    Clahe64::new(ClaheConfig {
        tile_width: 4,
        tile_height: 1,
        clip_limit: 0,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("64-bin clahe");

    let plane = frame.as_frame().planes().pop().expect("clahe plane");
    assert_eq!(&plane.data()[0..4], &[0, 85, 170, 255]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
}

#[test]
fn clahe_matches_oracle_across_bench_fixture_patterns() {
    let width = 17usize;
    let height = 10usize;
    let tile_width = 8usize;
    let tile_height = 8usize;
    let clip_limit = 4u32;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 3,
                y_step: 5,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 1,
                cols: 2,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 3,
                low: 16,
                high: 240,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 7,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];
    let formats = [FixtureFormat::R8, FixtureFormat::Grey];

    for (name, pattern) in patterns {
        for format in formats {
            let frame = FrameFixture::new(size)
                .format(format)
                .stride_padding(3)
                .pattern(pattern)
                .build()
                .expect("frame");
            let original = visible_luma_bytes(&frame, width, height);
            let expected = clahe_oracle(
                &original,
                width,
                height,
                tile_width,
                tile_height,
                clip_limit,
            );
            let mut frame = LumaFrame::from_frame_unchecked(frame);

            Clahe::new(ClaheConfig {
                tile_width: tile_width as u32,
                tile_height: tile_height as u32,
                clip_limit,
            })
            .apply(LumaInPlaceArgs { frame: &mut frame })
            .expect("clahe");

            assert_eq!(
                visible_luma_bytes(frame.as_frame(), width, height),
                expected,
                "{name} {format:?}"
            );
            assert_luma_padding(frame.as_frame(), width, height, 0xA5);
        }
    }
}

#[test]
fn clahe_reuses_tile_histogram_table_and_touched_bins() {
    let mut dense = luma_dst(16, 16, 0);
    {
        let mut planes = dense.as_frame_mut().planes_mut();
        let mut plane = planes.pop().expect("dense plane");
        for (index, value) in plane.data().iter_mut().take(16 * 16).enumerate() {
            *value = index as u8;
        }
    }

    let mut sparse = luma_dst(16, 16, 0);
    let mut clahe = Clahe::new(ClaheConfig {
        tile_width: 16,
        tile_height: 16,
        clip_limit: 2,
    });
    let fixed_scratch = std::mem::size_of::<[u32; 256]>() + std::mem::size_of::<[u8; 256]>();
    assert_eq!(clahe.scratch_capacity_bytes(), fixed_scratch + 256);
    assert_eq!(
        clahe.retained_capacity_bytes(),
        clahe.scratch_capacity_bytes()
    );

    clahe
        .apply(LumaInPlaceArgs { frame: &mut dense })
        .expect("dense clahe");
    let dense_capacity = clahe.scratch_capacity_bytes();
    assert_eq!(dense_capacity, fixed_scratch + 256);
    assert_eq!(clahe.retained_capacity_bytes(), dense_capacity);

    clahe
        .apply(LumaInPlaceArgs { frame: &mut sparse })
        .expect("sparse clahe");
    assert_eq!(clahe.scratch_capacity_bytes(), dense_capacity);
}

#[test]
fn clahe_64bin_preallocates_touched_bins_without_first_call_growth() {
    let mut frame = luma_dst(16, 16, 0);
    {
        let mut planes = frame.as_frame_mut().planes_mut();
        let mut plane = planes.pop().expect("plane");
        for (index, value) in plane.data().iter_mut().take(16 * 16).enumerate() {
            *value = index as u8;
        }
    }
    let mut clahe = Clahe64::new(ClaheConfig {
        tile_width: 16,
        tile_height: 16,
        clip_limit: 2,
    });
    let expected = std::mem::size_of::<[u32; 64]>() + std::mem::size_of::<[u8; 64]>() + 64;
    assert_eq!(clahe.scratch_capacity_bytes(), expected);
    assert_eq!(clahe.retained_capacity_bytes(), expected);

    clahe
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("64-bin clahe");
    assert_eq!(clahe.scratch_capacity_bytes(), expected);
    assert_eq!(clahe.retained_capacity_bytes(), expected);
}

#[test]
fn clahe_metrics_report_tile_stage_breakdown() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame"),
    );
    let mut clahe = Clahe::new(ClaheConfig {
        tile_width: 4,
        tile_height: 1,
        clip_limit: 0,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    clahe
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("clahe");

    let metrics = clahe.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterClahe);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 4);
    assert_eq!(metrics.counters.output_pixels_written, 4);
    assert_eq!(metrics.counters.input_bytes_read, 4);
    assert_eq!(metrics.counters.output_bytes_written, 4);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        clahe.scratch_capacity_bytes()
    );
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5]
    );
}

#[test]
fn gamma_and_equalize_mutate_luma_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame"),
    );

    GammaCorrection::new(GammaConfig { gamma: 2.0 })
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("gamma");
    let gamma_plane = frame.as_frame().planes().pop().expect("gamma plane");
    assert!(gamma_plane.data()[1] > 1);

    EqualizeHistogram::new()
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("equalize");
    let equalized = frame.as_frame().planes().pop().expect("equalized plane");
    assert_eq!(equalized.data()[0], 0);
}

#[test]
fn log_intensity_correction_uses_named_lookup_table() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[0, 32, 128, 255]));

    let mut op = LogIntensityCorrection::new(LogIntensityConfig { gain: 8.0 });
    assert_eq!(op.table()[0], 0);
    assert_eq!(op.table()[255], 255);
    assert!(op.table()[32] > 32);
    assert!(op.table()[128] > 128);
    op.apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("log intensity");

    let plane = frame.as_frame().planes().pop().expect("log plane");
    assert_eq!(plane.data()[0], 0);
    assert!(plane.data()[1] > 32);
    assert!(plane.data()[2] > 128);
    assert_eq!(plane.data()[3], 255);
    assert_eq!(plane.data()[4], 0xA5);
}

#[test]
fn equalize_histogram_reports_fixed_scratch_capacity_across_frames() {
    let mut first = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 8,
            height: 1,
        })
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("first"),
    );
    let mut second = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 8,
            height: 1,
        })
        .pattern(FixturePattern::Solid(17))
        .build()
        .expect("second"),
    );
    let mut equalize = EqualizeHistogram::new();
    let fixed_capacity = std::mem::size_of::<[u32; 256]>() + std::mem::size_of::<[u8; 256]>();
    assert_eq!(equalize.scratch_capacity_bytes(), fixed_capacity);
    assert_eq!(equalize.retained_capacity_bytes(), fixed_capacity);

    equalize
        .apply(LumaInPlaceArgs { frame: &mut first })
        .expect("first equalize");
    assert_eq!(equalize.scratch_capacity_bytes(), fixed_capacity);
    assert_eq!(equalize.retained_capacity_bytes(), fixed_capacity);
    equalize
        .apply(LumaInPlaceArgs { frame: &mut second })
        .expect("second equalize");
    assert_eq!(equalize.scratch_capacity_bytes(), fixed_capacity);
    assert_eq!(equalize.retained_capacity_bytes(), fixed_capacity);
}

#[test]
fn lut_contrast_stretch_and_minmax_normalize_mutate_luma_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[10, 20, 30, 40]));

    ContrastStretch::new(ContrastStretchConfig { low: 20, high: 40 })
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("contrast stretch");
    let plane = frame.as_frame().planes().pop().expect("stretched plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 128, 255]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);

    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[10, 20, 30, 40]));
    let range = MinMaxNormalize::new()
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("normalize");
    assert_eq!(range, (10, 40));
    let plane = frame.as_frame().planes().pop().expect("normalized plane");
    assert_eq!(&plane.data()[0..4], &[0, 85, 170, 255]);

    let mut table = [0u8; 256];
    for (index, value) in table.iter_mut().enumerate() {
        *value = 255 - index as u8;
    }
    ApplyLut::new(table)
        .apply(LutArgs { frame: &mut frame })
        .expect("lut");
    let plane = frame.as_frame().planes().pop().expect("lut plane");
    assert_eq!(&plane.data()[0..4], &[255, 170, 85, 0]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
}

#[test]
fn tile_percentile_contrast_stretch_scales_each_tile_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[10, 20, 30, 40]));

    let mut op = TilePercentileContrastStretch::new(TilePercentileContrastConfig {
        tile_width: 2,
        tile_height: 1,
        low_percentile_milli: 0,
        high_percentile_milli: 1000,
    });
    assert_eq!(
        op.scratch_capacity_bytes(),
        std::mem::size_of::<[u32; 256]>()
    );
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());
    op.apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("tile percentile stretch");

    let plane = frame.as_frame().planes().pop().expect("tile stretch plane");
    assert_eq!(&plane.data()[0..4], &[0, 255, 0, 255]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
}

#[test]
fn tile_mean_stddev_normalize_targets_flat_tiles_without_touching_padding() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[10, 10, 200, 200]));

    TileMeanStddevNormalize::new(TileMeanStddevNormalizeConfig {
        tile_width: 2,
        tile_height: 1,
        target_mean: 128,
        target_stddev: 32,
        min_stddev: 4,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("tile mean/stddev normalize");

    let plane = frame.as_frame().planes().pop().expect("normalized plane");
    assert_eq!(&plane.data()[0..4], &[128, 128, 128, 128]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
}

#[test]
fn tile_mean_stddev_fixed_point_normalize_is_named_approximate_mode() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[0, 64, 128, 255]));

    let op_config = TileMeanStddevNormalizeConfig {
        tile_width: 4,
        tile_height: 1,
        target_mean: 128,
        target_stddev: 32,
        min_stddev: 4,
    };
    let mut op = TileMeanStddevFixedPointNormalize::new(op_config);
    assert_eq!(op.config(), op_config);
    op.apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("fixed-point tile mean/stddev normalize");

    let plane = frame.as_frame().planes().pop().expect("normalized plane");
    assert_eq!(&plane.data()[0..4], &[90, 112, 134, 177]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
}

#[test]
fn integral_mean_stddev_normalize_uses_local_windows_and_preserves_padding() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[0, 64, 128, 255]));

    let mut op = IntegralMeanStddevNormalize::new(IntegralMeanStddevNormalizeConfig {
        radius: 1,
        target_mean: 128,
        target_stddev: 32,
        min_stddev: 4,
    });
    op.apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("integral mean/stddev normalize");

    let plane = frame.as_frame().planes().pop().expect("normalized plane");
    assert_eq!(&plane.data()[0..4], &[96, 128, 120, 160]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert!(op.scratch_capacity_bytes() >= 10 * std::mem::size_of::<u32>());
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());
}

#[test]
fn row_ring_mean_stddev_normalize_uses_local_windows_and_preserves_padding() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .stride_padding(1)
    .build()
    .expect("source frame");
    src.visible_rows_mut(0)
        .expect("source rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[0, 64, 128, 255]));
    let mut dst = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("destination frame"),
    );

    let mut op = RowRingMeanStddevNormalize::new(RowRingMeanStddevNormalizeConfig {
        radius: 1,
        target_mean: 128,
        target_stddev: 32,
        min_stddev: 4,
    });
    op.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("row-ring mean/stddev normalize");

    let plane = dst.as_frame().planes().pop().expect("normalized plane");
    assert_eq!(&plane.data()[0..4], &[96, 128, 120, 160]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert!(op.scratch_capacity_bytes() >= 4 * std::mem::size_of::<u32>());
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());
    assert!(
        op.scratch_capacity_bytes()
            <= 4 * (std::mem::size_of::<u32>() + std::mem::size_of::<u64>())
    );
}

#[test]
fn tile_mean_gain_map_correction_scales_tiles_from_downscaled_means() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[64, 64, 128, 128]));

    let mut op = TileMeanGainMapCorrection::new(TileMeanGainMapConfig {
        tile_width: 2,
        tile_height: 1,
        target_mean: 128,
        min_mean: 1,
        max_gain_milli: 4000,
    });
    op.apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("tile mean gain-map correction");

    let plane = frame.as_frame().planes().pop().expect("gain-map plane");
    assert_eq!(&plane.data()[0..4], &[128, 128, 128, 128]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert!(op.scratch_capacity_bytes() >= 2 * std::mem::size_of::<u16>());
    assert!(op.scratch_capacity_bytes() <= 8 * std::mem::size_of::<u16>());
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());
}

#[test]
fn apply_lut_preserves_padding_on_one_column_frames() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 1,
            height: 4,
        })
        .stride_padding(2)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| row.data()[0] = [0, 32, 128, 255][y]);

    let mut table = [0u8; 256];
    for (index, value) in table.iter_mut().enumerate() {
        *value = index.saturating_mul(2).min(255) as u8;
    }
    ApplyLut::new(table)
        .apply(LutArgs { frame: &mut frame })
        .expect("lut");

    let plane = frame.as_frame().planes().pop().expect("lut plane");
    assert_eq!(
        plane.data(),
        &[
            0, 0xA5, 0xA5, 64, 0xA5, 0xA5, 255, 0xA5, 0xA5, 255, 0xA5, 0xA5
        ]
    );
}

#[test]
fn filter_boundary_contracts_are_queryable_from_public_api() {
    assert_eq!(
        GuidedFilterDecision::current(),
        GuidedFilterDecision::BelongsInFilter
    );
    assert_eq!(
        NonLocalMeansBoundary::current(),
        [
            NonLocalMeansBoundary::DenoisePrimitiveBelongsInFilter,
            NonLocalMeansBoundary::PatchSearchAccelerationDeferred,
        ]
    );
    assert_eq!(
        GaborFrequencyBoundary::current(),
        [
            GaborFrequencyBoundary::SpatialGaborBelongsInFilter,
            GaborFrequencyBoundary::FrequencyDomainTransformsBelongOutsideFilter,
        ]
    );
    assert_eq!(
        CannyStageOwner::for_stage(CannyStage::Gradient),
        CannyStageOwner::Filter
    );
    assert_eq!(
        CannyStageOwner::for_stage(CannyStage::Hysteresis),
        CannyStageOwner::Mask
    );
    assert_eq!(
        CannyStageOwner::for_stage(CannyStage::PipelineComposition),
        CannyStageOwner::DetectorOrFacade
    );
    assert_eq!(
        HistogramEqualizationHandoff::unmasked_luma(),
        HistogramEqualizationHandoff::UnmaskedLumaEqualizationInFilter
    );
    assert_eq!(
        HistogramEqualizationHandoff::masked_or_color(),
        HistogramEqualizationHandoff::MaskedHistogramAndColorStatsInColor
    );
}

#[test]
fn filter_format_policy_exposes_supported_and_rejected_sources() {
    let native = FilterFormatPolicy::for_method(FilterMethod::Blur, eidos_core::FourCc::R8);
    let packed = FilterFormatPolicy::for_method(FilterMethod::Edge, eidos_core::FourCc::BGR3);
    let high = FilterFormatPolicy::for_method(FilterMethod::Convolution, eidos_core::FourCc::R16);
    let bayer = FilterFormatPolicy::for_method(FilterMethod::Pyramid, eidos_core::FourCc::RGGB);
    let compressed =
        FilterFormatPolicy::for_method(FilterMethod::Adjustment, eidos_core::FourCc::MJPG);

    assert_eq!(native.support, FilterFormatSupport::NativeLuma8);
    assert!(native.is_supported());
    assert_eq!(packed.support, FilterFormatSupport::DerivedLuma8);
    assert!(packed.is_supported());
    assert_eq!(high.support, FilterFormatSupport::UnsupportedHighBitDepth);
    assert_eq!(bayer.support, FilterFormatSupport::UnsupportedBayer);
    assert_eq!(
        compressed.support,
        FilterFormatSupport::UnsupportedCompressed
    );
}

#[test]
fn image_pyramid_builds_owned_luma_levels() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = (x as u8).saturating_add((y as u8) * 10);
            }
        });
    let output = ImagePyramid::new(ImagePyramidConfig {
        levels: 3,
        border: BorderMode::Clamp,
    })
    .apply(FrameToOwnedPyramidArgs { src: &src })
    .expect("pyramid");

    assert_eq!(output.levels.len(), 3);
    assert_eq!(output.levels[0].as_frame().descriptor().width, 4);
    assert_eq!(output.levels[1].as_frame().descriptor().width, 2);
    assert_eq!(output.levels[2].as_frame().descriptor().width, 1);
    assert_eq!(
        output.levels[1]
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[6, 8]
    );
    assert_eq!(
        output.levels[2]
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[17]
    );
}

#[test]
fn detector_agnostic_luma_2x_downsample_primitives_match_oracles() {
    let src = luma_src(
        4,
        4,
        2,
        &[
            0, 10, 20, 30, //
            40, 50, 60, 70, //
            80, 90, 100, 110, //
            120, 130, 140, 150,
        ],
    );
    let mut nearest = luma_dst(2, 2, 3);
    let mut area = luma_dst(2, 2, 3);

    downsample_luma_2x_nearest(&src, &mut nearest).expect("nearest");
    downsample_luma_2x_area(&src, &mut area).expect("area");

    assert_eq!(
        visible_luma_bytes(nearest.as_frame(), 2, 2),
        vec![0, 20, 80, 100]
    );
    assert_eq!(
        visible_luma_bytes(area.as_frame(), 2, 2),
        vec![25, 45, 105, 125]
    );
    assert_luma_padding(nearest.as_frame(), 2, 2, 0xA5);
    assert_luma_padding(area.as_frame(), 2, 2, 0xA5);
}

#[test]
fn detector_agnostic_luma_2x_downsample_rejects_wrong_destination_size() {
    let src = luma_src(4, 4, 0, &[0; 16]);
    let mut dst = luma_dst(3, 2, 0);

    let err = downsample_luma_2x_area(&src, &mut dst).expect_err("wrong destination size");
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));
}

#[test]
fn image_pyramid_can_reuse_owned_levels_between_frames() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("src");
    src.meta_mut().timestamp = 17;
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = (x as u8).saturating_add((y as u8) * 10);
            }
        });
    let mut pyramid = ImagePyramid::new(ImagePyramidConfig {
        levels: 3,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    let mut output = ImagePyramidOutput::default();

    pyramid
        .apply_into(FrameToOwnedPyramidArgs { src: &src }, &mut output)
        .expect("first pyramid");
    let level_ptrs: Vec<*const u8> = output
        .levels
        .iter()
        .map(|level| level.as_frame().planes().pop().unwrap().data().as_ptr())
        .collect();

    src.meta_mut().timestamp = 44;
    pyramid
        .apply_into(FrameToOwnedPyramidArgs { src: &src }, &mut output)
        .expect("second pyramid");

    assert_eq!(output.levels.len(), 3);
    assert_eq!(output.retained_capacity_bytes(), 21);
    assert_eq!(output.levels[0].as_frame().descriptor().timestamp, 44);
    assert_eq!(
        pyramid.metrics().counters.retained_buffer_high_water_bytes,
        21
    );
    assert_eq!(pyramid.metrics().counters.output_items, 3);
    assert_eq!(pyramid.metrics().counters.output_pixels_written, 21);
    assert_eq!(pyramid.metrics().counters.input_pixels_read, 36);
    assert_eq!(
        output
            .levels
            .iter()
            .map(|level| level.as_frame().planes().pop().unwrap().data().as_ptr())
            .collect::<Vec<_>>(),
        level_ptrs
    );
}

#[test]
fn unsharp_mask_boosts_local_contrast_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 3,
            height: 3,
        })
        .pattern(FixturePattern::Solid(50))
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 100;
            }
        });
    let mut unsharp = UnsharpMask::new(UnsharpMaskConfig {
        radius: 1,
        amount: 1.0,
        border: BorderMode::Clamp,
    });

    unsharp
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("unsharp");

    assert_eq!(unsharp.scratch_capacity_pixels(), 0);
    assert!(unsharp.scratch_capacity_bytes() < 256 * 256);
    let plane = frame.as_frame().planes().pop().expect("unsharp plane");
    assert_eq!(&plane.data()[4..5], &[137]);
}

#[test]
fn unsharp_mask_matches_full_frame_gaussian_blend_oracle() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    let mut frame = luma_frame(5, 4, 2, &source);

    UnsharpMask::new(UnsharpMaskConfig {
        radius: 1,
        amount: 0.75,
        border: BorderMode::Clamp,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("unsharp");

    assert_eq!(
        visible_luma_bytes(frame.as_frame(), 5, 4),
        unsharp_oracle(&source, 5, 4, 1, 0.75)
    );
    let plane = frame.as_frame().planes().pop().expect("unsharp plane");
    assert_eq!(&plane.data()[5..7], &[0xA5, 0xA5]);
}

#[test]
fn common_unsharp_mask_uses_linear_blend_without_full_frame_scratch() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    for amount in [0.5, 0.75, 1.0] {
        let mut frame = luma_frame(5, 4, 2, &source);
        let mut unsharp = UnsharpMask::new(UnsharpMaskConfig {
            radius: 1,
            amount,
            border: BorderMode::Clamp,
        });

        unsharp
            .apply(LumaInPlaceArgs { frame: &mut frame })
            .expect("unsharp");

        assert_eq!(
            visible_luma_bytes(frame.as_frame(), 5, 4),
            unsharp_oracle(&source, 5, 4, 1, amount),
            "amount {amount}"
        );
        assert!(unsharp.scratch_capacity_bytes() < 256 * 256);
    }
}

#[test]
fn unsharp_mask_matches_one_column_oracle_without_touching_padding() {
    let source = [20, 120, 40, 220, 60];
    let mut frame = luma_frame(1, 5, 3, &source);

    UnsharpMask::new(UnsharpMaskConfig {
        radius: 1,
        amount: 0.75,
        border: BorderMode::Clamp,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("one-column unsharp");

    assert_eq!(
        visible_luma_bytes(frame.as_frame(), 1, 5),
        unsharp_oracle(&source, 1, 5, 1, 0.75)
    );
    let plane = frame.as_frame().planes().pop().expect("unsharp plane");
    let stride = plane.stride();
    for y in 0..5 {
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 3]
        );
    }
}

#[test]
fn unsharp_metrics_report_in_place_io_scratch_and_stages() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    let mut frame = luma_frame(5, 4, 0, &source);
    let mut unsharp = UnsharpMask::new(UnsharpMaskConfig {
        radius: 2,
        amount: 0.9,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    unsharp
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("unsharp");

    let metrics = unsharp.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterUnsharpMask
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 20);
    assert_eq!(metrics.counters.output_pixels_written, 20);
    assert_eq!(metrics.counters.input_bytes_read, 20);
    assert_eq!(metrics.counters.output_bytes_written, 20);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        unsharp.scratch_capacity_bytes()
    );
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
}

#[test]
fn high_boost_sharpen_boosts_local_contrast_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 3,
            height: 3,
        })
        .pattern(FixturePattern::Solid(50))
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 100;
            }
        });
    let mut sharpen = HighBoostSharpen::new(HighBoostConfig {
        radius: 1,
        boost: 2.0,
        border: BorderMode::Clamp,
    });

    sharpen
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("high boost");

    assert_eq!(sharpen.scratch_capacity_pixels(), 0);
    assert!(sharpen.scratch_capacity_bytes() < 256 * 256);
    let plane = frame.as_frame().planes().pop().expect("high boost plane");
    assert_eq!(&plane.data()[4..5], &[137]);
}

#[test]
fn high_boost_sharpen_matches_full_frame_gaussian_blend_oracle() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    let mut frame = luma_frame(5, 4, 2, &source);

    HighBoostSharpen::new(HighBoostConfig {
        radius: 1,
        boost: 1.6,
        border: BorderMode::Clamp,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("high boost");

    assert_eq!(
        visible_luma_bytes(frame.as_frame(), 5, 4),
        high_boost_oracle(&source, 5, 4, 1, 1.6)
    );
    let plane = frame.as_frame().planes().pop().expect("high boost plane");
    assert_eq!(&plane.data()[5..7], &[0xA5, 0xA5]);
}

#[test]
fn common_high_boost_uses_linear_blend_without_full_frame_scratch() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    for boost in [1.5, 2.0] {
        let mut frame = luma_frame(5, 4, 2, &source);
        let mut sharpen = HighBoostSharpen::new(HighBoostConfig {
            radius: 1,
            boost,
            border: BorderMode::Clamp,
        });

        sharpen
            .apply(LumaInPlaceArgs { frame: &mut frame })
            .expect("high boost");

        assert_eq!(
            visible_luma_bytes(frame.as_frame(), 5, 4),
            high_boost_oracle(&source, 5, 4, 1, boost),
            "boost {boost}"
        );
        assert!(sharpen.scratch_capacity_bytes() < 256 * 256);
    }
}

#[test]
fn high_boost_sharpen_matches_one_column_oracle_without_touching_padding() {
    let source = [20, 120, 40, 220, 60];
    let mut frame = luma_frame(1, 5, 3, &source);

    HighBoostSharpen::new(HighBoostConfig {
        radius: 1,
        boost: 1.6,
        border: BorderMode::Clamp,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("one-column high boost");

    assert_eq!(
        visible_luma_bytes(frame.as_frame(), 1, 5),
        high_boost_oracle(&source, 1, 5, 1, 1.6)
    );
    let plane = frame.as_frame().planes().pop().expect("high boost plane");
    let stride = plane.stride();
    for y in 0..5 {
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 3]
        );
    }
}

#[test]
fn high_boost_metrics_report_in_place_io_scratch_and_stages() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    let mut frame = luma_frame(5, 4, 0, &source);
    let mut sharpen = HighBoostSharpen::new(HighBoostConfig {
        radius: 2,
        boost: 1.6,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    sharpen
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("high boost");

    let metrics = sharpen.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterHighBoostSharpen
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 20);
    assert_eq!(metrics.counters.output_pixels_written, 20);
    assert_eq!(metrics.counters.input_bytes_read, 20);
    assert_eq!(metrics.counters.output_bytes_written, 20);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        sharpen.scratch_capacity_bytes()
    );
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
}
