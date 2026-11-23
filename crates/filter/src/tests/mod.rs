use super::*;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::{
    CvBackendKind, CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvParallelismKind,
    CvPathKind, CvPathPolicy, EidosError, FourCc, FrameLease, cv_path_declaration,
};
use eidos_frame::{LumaPolicy, luma_source};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};
mod adjustments_pyramid;
mod bilateral_routes;
mod border_padding;
mod box_blur;
mod canny;
mod clahe;
mod color_filters;
mod contrast_affine;
mod convolution;
mod convolve_f32_yuyv;
mod denoise;
mod dog_nms;
mod dog_vector;
mod edges;
mod gaussian;
mod gradient_output;
mod guided_routes;
mod local_filters;
mod median5_routes;
mod normalize;
#[cfg(feature = "rayon")]
mod rayon_routes;
mod sharpen;
mod tile_maps;
mod window_normalize;
mod yuv_sources;

/// The backend `vector::dispatch` selects here and its register width.
fn dispatched_vector_backend() -> (CvBackendKind, usize) {
    let (lanes, backend) = crate::lanes::dispatched_lanes();
    (backend, lanes)
}

/// The label of an operation whose output rows run full registers from
/// column `start` to `end` of `width` and single lanes elsewhere.
fn expected_lane_rows_backend(width: usize, start: usize, end: usize) -> CvBackendKind {
    let (backend, lanes) = dispatched_vector_backend();
    let vector = end.saturating_sub(start) / lanes * lanes;
    if vector * 2 > width {
        backend
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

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
        let mut write = frame.write().expect("write");
        let plane = write.plane(0).expect("plane");
        let stride = plane.stride;
        let width = width as usize;
        for (index, value) in pixels.iter().enumerate() {
            let y = index / width;
            let x = index % width;
            plane.data[y * stride + x] = *value;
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

fn materialized_luma_bytes(frame: &FrameLease) -> Vec<u8> {
    let rows = luma_source(frame, LumaPolicy::PreferNative)
        .expect("luma source")
        .rows()
        .expect("luma rows");
    let mut out = Vec::with_capacity(rows.width().saturating_mul(rows.len()));
    for y in 0..rows.len() {
        let row = rows.row(y).expect("luma row");
        for x in 0..rows.width() {
            out.push(row.value(x).expect("luma sample"));
        }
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

fn box_clamp_oracle(src: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let diameter = radius * 2 + 1;
    let area = (diameter * diameter) as u32;
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0u32;
            for dy in -(radius as isize)..=radius as isize {
                let yy = (y as isize + dy).clamp(0, height as isize - 1) as usize;
                for dx in -(radius as isize)..=radius as isize {
                    let xx = (x as isize + dx).clamp(0, width as isize - 1) as usize;
                    sum += u32::from(src[yy * width + xx]);
                }
            }
            out[y * width + x] = ((sum + area / 2) / area) as u8;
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
                .round_ties_even()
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
                .round_ties_even()
                .clamp(0.0, 255.0) as u8
        })
        .collect()
}

/// The executor Auto plans in `pool` for `hint` work over a `width` x
/// `height` luma frame.
#[cfg(feature = "rayon")]
fn planned_in(
    pool: &rayon::ThreadPool,
    hint: eidos_frame::row_execution::RowExecutionWorkHint,
    width: usize,
    height: usize,
) -> CvParallelismKind {
    use eidos_frame::row_execution::{RowExecutionPolicy, planned_parallelism};
    pool.install(|| {
        planned_parallelism(RowExecutionPolicy::Auto, hint, height, width * height).expect("plan")
    })
}

/// The smallest height, doubling from `height`, at which Auto plans `hint`
/// work over `width`-pixel luma rows on Rayon in `pool`, so a test of a
/// parallel route takes it on every target whatever the hint's threshold.
#[cfg(feature = "rayon")]
fn rayon_route_height(
    pool: &rayon::ThreadPool,
    width: usize,
    mut height: usize,
    hint: eidos_frame::row_execution::RowExecutionWorkHint,
) -> usize {
    use eidos_frame::row_execution::{RowExecutionPolicy, planned_parallelism};
    pool.install(|| {
        while planned_parallelism(RowExecutionPolicy::Auto, hint, height, width * height)
            .expect("plan")
            != CvParallelismKind::Rayon
        {
            assert!(height < 1 << 16, "no height selects Rayon for {hint:?}");
            height *= 2;
        }
        height
    })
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
    // The redistributed CDF at the darkest occupied bin.
    let first = histogram.iter().position(|count| *count != 0).unwrap_or(0);
    let first_clipped = if clip_limit == 0 {
        histogram[first]
    } else {
        histogram[first].min(clip_limit)
    };
    let cdf_min = clahe_oracle_redistributed_cdf(add_each, remainder, 0, first + 1)
        .saturating_add(first_clipped);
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
