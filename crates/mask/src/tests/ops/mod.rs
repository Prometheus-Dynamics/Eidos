use super::*;
#[cfg(feature = "rayon")]
use eidos_core::CvBackendKind;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::{CvInstrumentedOp, CvMetricsLevel, CvParallelismKind, CvPathKind, MaskFrame};
use eidos_frame::FrameRoi;
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};
mod basic;
mod cleanup_watershed;
mod distance;
mod flood_downscale;
mod morphology;
mod skeletonize;
mod topology;

fn mask_frame(width: u32, height: u32, stride_padding: usize, pixels: &[u8]) -> MaskFrame {
    let mut mask = FrameFixture::new(FixtureSize { width, height })
        .stride_padding(stride_padding)
        .build_mask()
        .expect("mask");
    {
        let mut write = mask.as_frame_mut().write().expect("write");
        let plane = write.plane(0).expect("plane");
        let stride = plane.stride;
        let width = width as usize;
        for (index, value) in pixels.iter().enumerate() {
            let y = index / width;
            let x = index % width;
            plane.data[y * stride + x] = *value;
        }
    }
    mask
}

fn visible_mask_bytes(mask: &MaskFrame, width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height);
    let plane = mask.as_frame().planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride;
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}

fn assert_padding_bytes(
    frame: &eidos_core::FrameLease,
    visible_row_bytes: usize,
    height: usize,
    padding: usize,
) {
    let plane = frame.planes().pop().expect("plane");
    for y in 0..height {
        let start = y * plane.stride() + visible_row_bytes;
        assert!(
            plane.data()[start..start + padding]
                .iter()
                .all(|value| *value == 0xa5),
            "padding changed on row {y}"
        );
    }
}

fn binarize_mask(mask: &mut MaskFrame, threshold: u8) {
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            for byte in row.data() {
                *byte = if *byte >= threshold { 255 } else { 0 };
            }
        });
}

fn assert_mask_padding(mask: &MaskFrame, width: usize, height: usize, padding: usize) {
    let plane = mask.as_frame().planes().pop().expect("plane");
    let expected = vec![0xA5; padding];
    for y in 0..height {
        let row_padding = &plane.data()[y * plane.stride() + width..(y + 1) * plane.stride()];
        assert_eq!(row_padding, expected.as_slice());
    }
}

fn morphology_rect_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    op: MorphologyOp,
    radius: usize,
) -> Vec<u8> {
    match op {
        MorphologyOp::Erode => erode_rect_oracle(src, width, height, radius),
        MorphologyOp::Dilate => dilate_rect_oracle(src, width, height, radius),
        MorphologyOp::Open => {
            let eroded = erode_rect_oracle(src, width, height, radius);
            dilate_rect_oracle(&eroded, width, height, radius)
        }
        MorphologyOp::Close => {
            let dilated = dilate_rect_oracle(src, width, height, radius);
            erode_rect_oracle(&dilated, width, height, radius)
        }
        MorphologyOp::Gradient => {
            let eroded = erode_rect_oracle(src, width, height, radius);
            let dilated = dilate_rect_oracle(src, width, height, radius);
            subtract_mask_oracle(&dilated, &eroded)
        }
        MorphologyOp::TopHat => {
            let opened = morphology_rect_oracle(src, width, height, MorphologyOp::Open, radius);
            subtract_mask_oracle(src, &opened)
        }
        MorphologyOp::BlackHat => {
            let closed = morphology_rect_oracle(src, width, height, MorphologyOp::Close, radius);
            subtract_mask_oracle(&closed, src)
        }
    }
}

fn neighborhood_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    config: NeighborhoodConfig,
    majority: bool,
) -> Vec<u8> {
    let radius = config.radius as usize;
    if radius == 0 {
        return src.to_vec();
    }
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let y0 = y.saturating_sub(radius);
            let x1 = x.saturating_add(radius).min(width.saturating_sub(1));
            let y1 = y.saturating_add(radius).min(height.saturating_sub(1));
            let mut sum = 0u32;
            for ny in y0..=y1 {
                for nx in x0..=x1 {
                    sum += u32::from(src[ny * width + nx] != 0);
                }
            }
            let current = src[y * width + x];
            out[y * width + x] = if majority {
                let threshold = if config.threshold == 0 {
                    (((x1 - x0 + 1) * (y1 - y0 + 1)) / 2 + 1) as u32
                } else {
                    config.threshold
                };
                if sum >= threshold { 255 } else { 0 }
            } else if current != 0 && sum <= config.threshold.max(1) {
                0
            } else {
                current
            };
        }
    }
    out
}

fn erode_rect_oracle(src: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            if x < radius || y < radius || x + radius >= width || y + radius >= height {
                continue;
            }
            let mut keep = true;
            for yy in y - radius..=y + radius {
                for xx in x - radius..=x + radius {
                    keep &= src[yy * width + xx] != 0;
                }
            }
            out[y * width + x] = if keep { 255 } else { 0 };
        }
    }
    out
}

fn dilate_rect_oracle(src: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let mut out = vec![0; width * height];
    for y in 0..height {
        let y_min = y.saturating_sub(radius);
        let y_max = (y + radius).min(height - 1);
        for x in 0..width {
            let x_min = x.saturating_sub(radius);
            let x_max = (x + radius).min(width - 1);
            let mut set = false;
            for yy in y_min..=y_max {
                for xx in x_min..=x_max {
                    set |= src[yy * width + xx] != 0;
                }
            }
            out[y * width + x] = if set { 255 } else { 0 };
        }
    }
    out
}

fn subtract_mask_oracle(lhs: &[u8], rhs: &[u8]) -> Vec<u8> {
    lhs.iter()
        .zip(rhs)
        .map(|(lhs, rhs)| if *lhs != 0 && *rhs == 0 { 255 } else { 0 })
        .collect()
}

fn downscale_average_oracle(src: &[u8], width: usize, height: usize, factor: usize) -> Vec<u8> {
    let dst_width = (width / factor).max(1);
    let dst_height = (height / factor).max(1);
    let mut out = vec![0; dst_width * dst_height];
    for dy in 0..dst_height {
        for dx in 0..dst_width {
            let mut sum = 0u32;
            let mut count = 0u32;
            for sy in dy * factor..(dy * factor + factor).min(height) {
                for sx in dx * factor..(dx * factor + factor).min(width) {
                    sum += u32::from(src[sy * width + sx]);
                    count += 1;
                }
            }
            out[dy * dst_width + dx] = sum.checked_div(count).unwrap_or(0) as u8;
        }
    }
    out
}

fn distance_transform_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    metric: DistanceMetric,
) -> Vec<u8> {
    let background: Vec<(usize, usize)> = src
        .iter()
        .enumerate()
        .filter_map(|(index, &value)| (value == 0).then_some((index % width, index / width)))
        .collect();
    if background.is_empty() {
        return vec![255; width * height];
    }

    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if src[index] == 0 {
                continue;
            }
            let best = background
                .iter()
                .map(|&(bx, by)| metric_distance(x, y, bx, by, metric))
                .min()
                .unwrap_or(255);
            out[index] = best.min(255) as u8;
        }
    }
    out
}

fn signed_l2_bias128_oracle(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let inside = distance_transform_oracle(src, width, height, DistanceMetric::L2);
    let inverted = src
        .iter()
        .map(|&value| if value == 0 { 255 } else { 0 })
        .collect::<Vec<_>>();
    let outside = distance_transform_oracle(&inverted, width, height, DistanceMetric::L2);
    src.iter()
        .enumerate()
        .map(|(index, &value)| {
            if value == 0 {
                128u8.saturating_sub(outside[index].min(128))
            } else {
                128u8.saturating_add(inside[index].min(127))
            }
        })
        .collect()
}

fn metric_distance(x: usize, y: usize, bx: usize, by: usize, metric: DistanceMetric) -> u32 {
    let dx = x.abs_diff(bx) as u32;
    let dy = y.abs_diff(by) as u32;
    match metric {
        DistanceMetric::L1 => dx + dy,
        DistanceMetric::Chessboard => dx.max(dy),
        DistanceMetric::L2 | DistanceMetric::SignedL2Bias128 => {
            (((dx * dx + dy * dy) as f64).sqrt().round()) as u32
        }
    }
}

fn seeded_flood_fill_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    seed_x: usize,
    seed_y: usize,
    fill: u8,
) -> (Vec<u8>, u32) {
    let mut out = src.to_vec();
    let fill_value = if fill == 0 { 0 } else { 255 };
    let target_on = src[seed_y * width + seed_x] != 0;
    if target_on == (fill_value != 0) {
        return (out, 0);
    }

    let mut visited = vec![false; width * height];
    let mut queue = alloc::collections::VecDeque::from([(seed_x, seed_y)]);
    visited[seed_y * width + seed_x] = true;
    let mut count = 0u32;
    while let Some((x, y)) = queue.pop_front() {
        let index = y * width + x;
        if (src[index] != 0) != target_on {
            continue;
        }
        out[index] = fill_value;
        count += 1;

        let neighbors = [
            x.checked_sub(1).map(|nx| (nx, y)),
            (x + 1 < width).then_some((x + 1, y)),
            y.checked_sub(1).map(|ny| (x, ny)),
            (y + 1 < height).then_some((x, y + 1)),
        ];
        for neighbor in neighbors.into_iter().flatten() {
            let index = neighbor.1 * width + neighbor.0;
            if !visited[index] {
                visited[index] = true;
                queue.push_back(neighbor);
            }
        }
    }
    (out, count)
}

fn hole_fill_oracle(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = src.to_vec();
    let mut visited = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if src[index] != 0 || visited[index] {
                continue;
            }
            let region = four_connected_region(src, width, height, x, y, false, &mut visited);
            let touches_border = region
                .iter()
                .any(|&(x, y)| x == 0 || y == 0 || x + 1 == width || y + 1 == height);
            if !touches_border {
                for (x, y) in region {
                    out[y * width + x] = 255;
                }
            }
        }
    }
    out
}

fn border_clear_oracle(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = src.to_vec();
    let mut visited = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if src[index] == 0 || visited[index] {
                continue;
            }
            let region = four_connected_region(src, width, height, x, y, true, &mut visited);
            let touches_border = region
                .iter()
                .any(|&(x, y)| x == 0 || y == 0 || x + 1 == width || y + 1 == height);
            if touches_border {
                for (x, y) in region {
                    out[y * width + x] = 0;
                }
            }
        }
    }
    out
}

fn remove_small_noise_oracle(src: &[u8], width: usize, height: usize, max_area: u32) -> Vec<u8> {
    let mut out = src.to_vec();
    let mut visited = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if src[index] == 0 || visited[index] {
                continue;
            }
            let region = four_connected_region(src, width, height, x, y, true, &mut visited);
            if region.len() as u32 <= max_area {
                for (x, y) in region {
                    out[y * width + x] = 0;
                }
            }
        }
    }
    out
}

fn remove_small_holes_oracle(src: &[u8], width: usize, height: usize, max_area: u32) -> Vec<u8> {
    let mut out = src.to_vec();
    let mut visited = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if src[index] != 0 || visited[index] {
                continue;
            }
            let region = four_connected_region(src, width, height, x, y, false, &mut visited);
            let touches_border = region
                .iter()
                .any(|&(x, y)| x == 0 || y == 0 || x + 1 == width || y + 1 == height);
            if !touches_border && region.len() as u32 <= max_area {
                for (x, y) in region {
                    out[y * width + x] = 255;
                }
            }
        }
    }
    out
}

fn four_connected_region(
    src: &[u8],
    width: usize,
    height: usize,
    seed_x: usize,
    seed_y: usize,
    target_on: bool,
    visited: &mut [bool],
) -> Vec<(usize, usize)> {
    let mut region = Vec::new();
    let mut queue = alloc::collections::VecDeque::from([(seed_x, seed_y)]);
    visited[seed_y * width + seed_x] = true;
    while let Some((x, y)) = queue.pop_front() {
        if (src[y * width + x] != 0) != target_on {
            continue;
        }
        region.push((x, y));
        let neighbors = [
            x.checked_sub(1).map(|nx| (nx, y)),
            (x + 1 < width).then_some((x + 1, y)),
            y.checked_sub(1).map(|ny| (x, ny)),
            (y + 1 < height).then_some((x, y + 1)),
        ];
        for neighbor in neighbors.into_iter().flatten() {
            let index = neighbor.1 * width + neighbor.0;
            if !visited[index] {
                visited[index] = true;
                queue.push_back(neighbor);
            }
        }
    }
    region
}
