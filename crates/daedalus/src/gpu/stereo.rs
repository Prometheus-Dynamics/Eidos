//! `depth.stereo_block_matching` and `depth.stereo_sgbm` on the GPU:
//! [`eidos_depth::StereoBm::compute`] and
//! [`eidos_depth::StereoSgbm::compute`] (OpenCV's `StereoBM` and
//! `StereoSGBM`), see `shaders/stereo_bm.wgsl` and
//! `shaders/stereo_sgbm.wgsl`. Both are integer throughout, so the
//! disparities are the CPU's exactly; both block on the readback.

use eidos_depth::{BmPreFilter, SgbmMode, StereoBmConfig, StereoSgbmConfig};
use eidos_frame::BorrowedLuma;

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const BM_SOURCE: &str = concat!(
    include_str!("shaders/stereo_common.wgsl"),
    include_str!("shaders/stereo_bm.wgsl")
);
const SGBM_SOURCE: &str = concat!(
    include_str!("shaders/stereo_common.wgsl"),
    include_str!("shaders/stereo_sgbm.wgsl")
);

const DISP: usize = 0;
const LABELS: usize = 1;
const COUNTS: usize = 2;
const LEFT: usize = 3;
const RIGHT: usize = 4;

/// Fractional bits of the disparities (`eidos_depth::DISP_SHIFT`).
const SCALE: i32 = 16;

/// Both images packed four bytes a word (tight rows).
fn packed(image: BorrowedLuma<'_>) -> Vec<u8> {
    let (width, height) = (image.width(), image.height());
    let mut bytes = Vec::with_capacity(width * height + 3);
    for y in 0..height {
        bytes.extend_from_slice(&image.line(y)[..width]);
    }
    bytes
}

fn uniform(words: &[[i32; 4]]) -> Vec<u8> {
    words
        .iter()
        .flatten()
        .flat_map(|v| v.to_le_bytes())
        .collect()
}

fn speckle_entries() -> [(&'static str, &'static [usize]); 4] {
    [
        ("speckle_init", &[DISP, LABELS, COUNTS]),
        ("speckle_merge", &[DISP, LABELS]),
        ("speckle_count", &[LABELS, COUNTS]),
        ("speckle_apply", &[DISP, LABELS, COUNTS]),
    ]
}

fn speckle_dispatches(first: usize, pixels: usize) -> [Dispatch; 4] {
    let groups = pixels.div_ceil(64) as u32;
    [0, 1, 2, 3].map(|k| Dispatch {
        entry: first + k,
        groups,
    })
}

fn read_disparities(bytes: &[u8], out: &mut Vec<i16>) {
    out.clear();
    out.extend(bytes_u32(bytes).map(|v| v as i32 as i16));
}

/// Validates both images' sizes alike.
fn same_size(left: BorrowedLuma<'_>, right: BorrowedLuma<'_>, what: &str) -> Result<(), String> {
    if left.width() != right.width() || left.height() != right.height() {
        return Err(format!("{what} images differ in size"));
    }
    Ok(())
}

mod bm {
    pub(super) const PRE_LEFT: usize = 5;
    pub(super) const PRE_RIGHT: usize = 6;
    pub(super) const ROWS_LEFT: usize = 7;
    pub(super) const ROWS_RIGHT: usize = 8;
    pub(super) const COST: usize = 9;
    pub(super) const DISP2: usize = 10;
    pub(super) const DISP2_COST: usize = 11;

    pub(super) const XSOBEL: usize = 0;
    pub(super) const NORM_ROWS: usize = 1;
    pub(super) const NORM_COLS: usize = 2;
    pub(super) const CLEAR: usize = 3;
    pub(super) const MATCH: usize = 4;
    pub(super) const VALIDATE: usize = 5;
    pub(super) const SPECKLE: usize = 6;
}

/// [`eidos_depth::StereoBm`] on the GPU, with its buffers kept across calls.
pub struct GpuStereoBm {
    config: StereoBmConfig,
    kernel: ComputeKernel,
}

impl GpuStereoBm {
    pub fn new(gpu: &GpuDevice, config: StereoBmConfig) -> Result<Self, String> {
        use bm::*;
        let [s0, s1, s2, s3] = speckle_entries();
        let kernel = ComputeKernel::new(
            gpu,
            "eidos.depth.stereo_block_matching",
            BM_SOURCE,
            &[
                ("xsobel", &[LEFT, RIGHT, PRE_LEFT, PRE_RIGHT]),
                ("norm_rows", &[LEFT, RIGHT, ROWS_LEFT, ROWS_RIGHT]),
                (
                    "norm_cols",
                    &[LEFT, RIGHT, PRE_LEFT, PRE_RIGHT, ROWS_LEFT, ROWS_RIGHT],
                ),
                ("clear", &[DISP, COST]),
                ("block_match", &[DISP, PRE_LEFT, PRE_RIGHT, COST]),
                ("validate", &[DISP, COST, DISP2, DISP2_COST]),
                s0,
                s1,
                s2,
                s3,
            ],
            5 * 16,
            12,
        )?;
        Ok(Self { config, kernel })
    }

    pub fn config(&self) -> &StereoBmConfig {
        &self.config
    }

    /// As [`eidos_depth::StereoBm::compute`]: the disparity of `left`
    /// against `right` (same size) into `out` (tight, OpenCV's fixed point).
    pub fn compute(
        &mut self,
        gpu: &GpuDevice,
        left: BorrowedLuma<'_>,
        right: BorrowedLuma<'_>,
        out: &mut Vec<i16>,
    ) -> Result<(), String> {
        use bm::*;
        same_size(left, right, "BM")?;
        let (width, height) = (left.width(), left.height());
        let c = self.config;
        if c.num_disparities == 0 || !c.num_disparities.is_multiple_of(16) {
            return Err("BM num_disparities must be a positive multiple of 16".into());
        }
        if c.block_size.is_multiple_of(2)
            || !(5..=255).contains(&c.block_size)
            || c.block_size >= width.min(height)
        {
            return Err("BM block_size must be odd, 5 to 255 and below the image size".into());
        }
        if c.pre_filter_size.is_multiple_of(2) || !(5..=255).contains(&c.pre_filter_size) {
            return Err("BM pre_filter_size must be odd, 5 to 255".into());
        }
        if !(1..=63).contains(&c.pre_filter_cap) {
            return Err("BM pre_filter_cap must be 1 to 63".into());
        }
        if c.texture_threshold < 0 || c.uniqueness_ratio < 0 || c.min_disparity < 0 {
            return Err("BM texture_threshold, uniqueness_ratio and min_disparity >= 0".into());
        }
        let filtered = (c.min_disparity - 1) * SCALE;
        let pixels = width * height;
        out.clear();
        out.resize(pixels, filtered as i16);
        let ndisp = c.num_disparities;
        let half = c.block_size / 2;
        let max_d = c.min_disparity as usize + ndisp - 1;
        let (x_min, x_max) = (max_d + half, width.saturating_sub(half));
        let (y_min, y_max) = (half, height - half);
        if x_min >= x_max || y_min >= y_max {
            return Ok(());
        }
        self.kernel.write(gpu, LEFT, &packed(left))?;
        self.kernel.write(gpu, RIGHT, &packed(right))?;
        for slot in [
            DISP, LABELS, COUNTS, PRE_LEFT, PRE_RIGHT, ROWS_LEFT, ROWS_RIGHT, COST, DISP2,
            DISP2_COST,
        ] {
            self.kernel.reserve(gpu, slot, (pixels * 4) as u64)?;
        }
        let mut scale_g = (c.pre_filter_size * c.pre_filter_size / 8) as i32;
        let scale_s = (1024 + scale_g) / (scale_g * 2);
        scale_g *= scale_s;
        let speckle = c.speckle_window_size > 0 && c.speckle_range >= 0;
        let params = uniform(&[
            [
                width as i32,
                height as i32,
                ndisp as i32,
                c.block_size as i32,
            ],
            [
                filtered,
                c.speckle_window_size.min(u32::MAX as usize) as u32 as i32,
                c.speckle_range,
                0,
            ],
            [
                c.min_disparity,
                c.pre_filter_cap,
                c.texture_threshold,
                c.uniqueness_ratio,
            ],
            [x_min as i32, x_max as i32, y_min as i32, y_max as i32],
            [
                c.pre_filter_size as i32,
                scale_g,
                scale_s,
                c.disp12_max_diff,
            ],
        ]);
        let groups = pixels.div_ceil(64) as u32;
        let mut dispatches = Vec::new();
        match c.pre_filter {
            BmPreFilter::XSobel => dispatches.push(Dispatch {
                entry: XSOBEL,
                groups,
            }),
            BmPreFilter::NormalizedResponse => {
                dispatches.push(Dispatch {
                    entry: NORM_ROWS,
                    groups,
                });
                dispatches.push(Dispatch {
                    entry: NORM_COLS,
                    groups,
                });
            }
        }
        dispatches.push(Dispatch {
            entry: CLEAR,
            groups,
        });
        dispatches.push(Dispatch {
            entry: MATCH,
            groups: ((x_max - x_min).div_ceil(64) * (y_max - y_min)) as u32,
        });
        if c.disp12_max_diff >= 0 {
            dispatches.push(Dispatch {
                entry: VALIDATE,
                groups: height.div_ceil(64) as u32,
            });
        }
        if speckle {
            dispatches.extend(speckle_dispatches(SPECKLE, pixels));
        }
        let read = self
            .kernel
            .run(gpu, &params, &dispatches, &[(DISP, pixels * 4)])?;
        read_disparities(&read[0], out);
        Ok(())
    }
}

mod sgbm {
    pub(super) const PRE: usize = 5;
    pub(super) const SUMS: usize = 6;
    pub(super) const COSTS: usize = 7;
    pub(super) const LINES: usize = 8;
    pub(super) const BEST: usize = 9;
    pub(super) const DISP2: usize = 10;
    pub(super) const DISP2_COST: usize = 11;
    pub(super) const BEFORE: usize = 12;

    pub(super) const PREFILTER: usize = 0;
    pub(super) const HSUM: usize = 1;
    pub(super) const VSUM: usize = 2;
    pub(super) const ZERO: usize = 3;
    pub(super) const CLAMP: usize = 4;
    /// The eight directions from here: right, left, down, up, down-right,
    /// down-left, up-right, up-left.
    pub(super) const PATHS: usize = 5;
    pub(super) const CLEAR: usize = 13;
    pub(super) const DECIDE: usize = 14;
    pub(super) const ROWS: usize = 15;
    pub(super) const KEEP: usize = 16;
    pub(super) const MEDIAN: usize = 17;
    pub(super) const SPECKLE: usize = 18;

    pub(super) const PATH_NAMES: [&str; 8] = [
        "path_right",
        "path_left",
        "path_down",
        "path_up",
        "path_down_right",
        "path_down_left",
        "path_up_right",
        "path_up_left",
    ];
}

/// [`eidos_depth::StereoSgbm`] on the GPU, with its buffers kept across
/// calls. Its cost volume and sums are `height * matched columns *
/// disparities` 32-bit values each.
pub struct GpuStereoSgbm {
    config: StereoSgbmConfig,
    kernel: ComputeKernel,
}

impl GpuStereoSgbm {
    pub fn new(gpu: &GpuDevice, config: StereoSgbmConfig) -> Result<Self, String> {
        use sgbm::*;
        let [s0, s1, s2, s3] = speckle_entries();
        let mut entries: Vec<(&str, &[usize])> = vec![
            ("prefilter", &[LEFT, RIGHT, PRE]),
            ("hsum", &[PRE, SUMS]),
            ("vsum", &[SUMS, COSTS]),
            ("zero_sums", &[SUMS]),
            ("clamp_sums", &[SUMS]),
        ];
        for name in PATH_NAMES {
            entries.push((name, &[SUMS, COSTS, LINES]));
        }
        entries.extend([
            ("clear_disp", &[DISP][..]),
            ("decide", &[DISP, SUMS, BEST]),
            ("rows", &[DISP, BEST, DISP2, DISP2_COST]),
            ("keep_before", &[DISP, BEFORE]),
            ("median", &[DISP, BEFORE]),
            s0,
            s1,
            s2,
            s3,
        ]);
        let kernel = ComputeKernel::new(
            gpu,
            "eidos.depth.stereo_sgbm",
            SGBM_SOURCE,
            &entries,
            5 * 16,
            13,
        )?;
        Ok(Self { config, kernel })
    }

    pub fn config(&self) -> &StereoSgbmConfig {
        &self.config
    }

    /// As [`eidos_depth::StereoSgbm::compute`]: the disparity of `left`
    /// against `right` (same size) into `out` (tight, OpenCV's fixed point).
    pub fn compute(
        &mut self,
        gpu: &GpuDevice,
        left: BorrowedLuma<'_>,
        right: BorrowedLuma<'_>,
        out: &mut Vec<i16>,
    ) -> Result<(), String> {
        use sgbm::*;
        let c = self.config;
        if c.num_disparities == 0
            || !c.num_disparities.is_multiple_of(16)
            || c.num_disparities > 4096
        {
            return Err("SGBM num_disparities must be a positive multiple of 16".into());
        }
        let block = if c.block_size > 0 { c.block_size } else { 5 };
        if block % 2 == 0 || block > 11 {
            return Err("SGBM block_size must be odd and at most 11".into());
        }
        same_size(left, right, "SGBM")?;
        let p1 = if c.p1 > 0 { c.p1 } else { 2 };
        let p2 = (if c.p2 > 0 { c.p2 } else { 5 }).max(p1 + 1);
        let disp12 = if c.disp12_max_diff > 0 {
            c.disp12_max_diff
        } else {
            1
        };
        let ftzero = c.pre_filter_cap.max(15) | 1;
        let uniqueness = if c.uniqueness_ratio >= 0 {
            c.uniqueness_ratio
        } else {
            10
        };
        let hh = c.mode == SgbmMode::Hh;
        let offset = if hh { 8 } else { 5 } * p2;

        let (width, height) = (left.width(), left.height());
        let invalid = (c.min_disparity - 1) * SCALE;
        let pixels = width * height;
        out.clear();
        out.resize(pixels, invalid as i16);
        let labels = c.num_disparities;
        let max_d = c.min_disparity + labels as i32;
        let min_x1 = max_d.max(0);
        let max_x1 = width as i32 + c.min_disparity.min(0);
        if min_x1 >= max_x1 {
            return Ok(());
        }
        let width1 = (max_x1 - min_x1) as usize;
        let volume = height * width1 * labels;

        self.kernel.write(gpu, LEFT, &packed(left))?;
        self.kernel.write(gpu, RIGHT, &packed(right))?;
        for (slot, bytes) in [
            (DISP, pixels * 4),
            (LABELS, pixels * 4),
            (COUNTS, pixels * 4),
            (PRE, 2 * pixels * 4),
            (SUMS, volume * 4),
            (COSTS, volume * 4),
            (LINES, (width1 + height) * 2 * (labels + 2) * 4),
            (BEST, 2 * height * width1 * 4),
            (DISP2, pixels * 4),
            (DISP2_COST, pixels * 4),
            (BEFORE, pixels * 4),
        ] {
            self.kernel.reserve(gpu, slot, bytes as u64)?;
        }
        let params = uniform(&[
            [width as i32, height as i32, labels as i32, width1 as i32],
            [
                invalid,
                c.speckle_window_size.min(u32::MAX as usize) as u32 as i32,
                SCALE * c.speckle_range,
                0,
            ],
            [c.min_disparity, min_x1, (block / 2) as i32, ftzero],
            [p1, p2, uniqueness, offset],
            [disp12, 0, 0, 0],
        ]);
        let groups = pixels.div_ceil(64) as u32;
        let volume_groups = volume.div_ceil(64) as u32;
        let path = |k: usize| {
            let lines = match k {
                0 | 1 => height,
                2 | 3 => width1,
                _ => width1 + height - 1,
            };
            Dispatch {
                entry: PATHS + k,
                groups: lines as u32,
            }
        };
        let mut dispatches = vec![
            Dispatch {
                entry: PREFILTER,
                groups,
            },
            Dispatch {
                entry: HSUM,
                groups: volume_groups,
            },
            Dispatch {
                entry: VSUM,
                groups: volume_groups,
            },
            Dispatch {
                entry: ZERO,
                groups: volume_groups,
            },
            // The forward pass: left, up-left, up and up-right (each pixel
            // from the one to its left, up-left, above, up-right).
            path(0),
            path(4),
            path(2),
            path(5),
            Dispatch {
                entry: CLAMP,
                groups: volume_groups,
            },
        ];
        if hh {
            dispatches.extend([path(1), path(6), path(3), path(7)]);
        } else {
            dispatches.push(path(1));
        }
        dispatches.extend([
            Dispatch {
                entry: CLAMP,
                groups: volume_groups,
            },
            Dispatch {
                entry: CLEAR,
                groups,
            },
            Dispatch {
                entry: DECIDE,
                groups: (height * width1).div_ceil(64) as u32,
            },
            Dispatch {
                entry: ROWS,
                groups: height.div_ceil(64) as u32,
            },
            Dispatch {
                entry: KEEP,
                groups,
            },
            Dispatch {
                entry: MEDIAN,
                groups,
            },
        ]);
        if c.speckle_window_size > 0 {
            dispatches.extend(speckle_dispatches(SPECKLE, pixels));
        }
        let read = self
            .kernel
            .run(gpu, &params, &dispatches, &[(DISP, pixels * 4)])?;
        read_disparities(&read[0], out);
        Ok(())
    }
}
