//! Classic two-view stereo on rectified pairs, with OpenCV's semantics:
//! [`StereoSgbm`] (`cv::StereoSGBM`) and [`StereoBm`] (`cv::StereoBM`),
//! their shared post-filters, and [`RectifiedStereo`], which rectifies a
//! calibrated pair with `eidos-calibration`'s Bouguet rectification and
//! turns disparities into depth.

use alloc::vec::Vec;

mod bm;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
mod rectified;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
mod sgbm;

pub use bm::{BmPreFilter, StereoBm, StereoBmConfig};
pub use rectified::{RectifiedStereo, disparity_to_depth_map};
pub use sgbm::{SgbmMode, StereoSgbm, StereoSgbmConfig};

/// Fractional bits of the fixed-point disparities (OpenCV's `DISP_SHIFT`).
pub const DISP_SHIFT: i32 = 4;
/// `1 << DISP_SHIFT`.
pub const DISP_SCALE: i32 = 1 << DISP_SHIFT;

/// OpenCV's `medianBlur(disp, disp, 3)` on a tight `width x height` map:
/// each value the median of its 3x3 neighbourhood, edges replicated.
pub(crate) fn median3(map: &mut [i16], width: usize, height: usize, copy: &mut Vec<i16>) {
    copy.clear();
    copy.extend_from_slice(map);
    for y in 0..height {
        let rows = [y.saturating_sub(1), y, (y + 1).min(height - 1)];
        for x in 0..width {
            let cols = [x.saturating_sub(1), x, (x + 1).min(width - 1)];
            let mut v = [0i16; 9];
            for (i, &ry) in rows.iter().enumerate() {
                for (j, &cx) in cols.iter().enumerate() {
                    v[i * 3 + j] = copy[ry * width + cx];
                }
            }
            v.sort_unstable();
            map[y * width + x] = v[4];
        }
    }
}

/// OpenCV's `filterSpeckles`: the 4-connected regions of values other than
/// `new_value` whose neighbours differ by at most `max_diff`, when they have
/// at most `max_size` pixels, become `new_value`.
pub(crate) fn filter_speckles(
    map: &mut [i16],
    width: usize,
    height: usize,
    new_value: i16,
    max_size: usize,
    max_diff: i32,
    labels: &mut Vec<u32>,
    stack: &mut Vec<u32>,
    small: &mut Vec<bool>,
) {
    labels.clear();
    labels.resize(width * height, 0);
    // At most one region per pixel, and a stack of at most every pixel:
    // reserved at the frame size so a warm call does not grow them.
    small.clear();
    small.reserve(width * height + 1);
    small.push(false);
    stack.clear();
    stack.reserve(width * height);
    for start in 0..width * height {
        if map[start] == new_value || labels[start] != 0 {
            continue;
        }
        let label = small.len() as u32;
        labels[start] = label;
        stack.clear();
        stack.push(start as u32);
        let mut count = 0usize;
        while let Some(at) = stack.pop() {
            let at = at as usize;
            count += 1;
            let value = i32::from(map[at]);
            let (x, y) = (at % width, at / width);
            let mut visit = |next: usize| {
                if labels[next] == 0
                    && map[next] != new_value
                    && (i32::from(map[next]) - value).abs() <= max_diff
                {
                    labels[next] = label;
                    stack.push(next as u32);
                }
            };
            if y + 1 < height {
                visit(at + width);
            }
            if y > 0 {
                visit(at - width);
            }
            if x + 1 < width {
                visit(at + 1);
            }
            if x > 0 {
                visit(at - 1);
            }
        }
        small.push(count <= max_size);
    }
    for (value, &label) in map.iter_mut().zip(labels.iter()) {
        if label != 0 && small[label as usize] {
            *value = new_value;
        }
    }
}
