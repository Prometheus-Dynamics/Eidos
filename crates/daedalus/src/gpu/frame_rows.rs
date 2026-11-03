//! `frame.row_kernels` on the GPU (`shaders/frame_rows.wgsl`): eidos-frame's
//! row kernels over whole images, each the CPU row function applied to
//! every row: the luma threshold and packed luma rows, the row fill, the
//! 2x2 downscale, the packed luma difference and its mask, the 5x5 median
//! and 3x3 speckle rows with replicated borders, the box-window sums with
//! the rule a local threshold runs on them, and the per-row sums of absolute
//! differences a source's motion statistics take. Images are tight (stride
//! the width times the bytes per pixel); `tests/backend_conformance.rs`
//! holds every one to the CPU's row functions, exactly.

use eidos_frame::{LumaDifferenceMode, PackedChannels};

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = include_str!("shaders/frame_rows.wgsl");

const SRC: usize = 0;
const SRC2: usize = 1;
const DST: usize = 2;
const COLS: usize = 3;
const COLSQ: usize = 4;
const SUMS: usize = 5;
const SQUARES: usize = 6;
const ROW_SUMS: usize = 7;

const BYTES: &[usize] = &[SRC, SRC2, DST];

/// The byte ops: entry index and the op code the shader switches on.
#[derive(Clone, Copy)]
enum ByteOp {
    Threshold = 0,
    Fill = 1,
    PackedLuma = 2,
    Downscale = 3,
    LumaDifference = 4,
    DifferenceMask = 5,
    Median5 = 6,
    Speckle3 = 7,
}

const WINDOW_COLUMNS: usize = 8;
const WINDOW_ROWS: usize = 9;
const ROW_SAD: usize = 10;

/// What [`GpuFrameRows::window_stats`] returns per pixel: the sum and the
/// sum of squares of the luma in the window clipped to the image, and the
/// rule's mask (255 where the luma is above the window's mean).
#[derive(Clone, Debug, Default)]
pub struct WindowStatsPlanes {
    pub sums: Vec<u32>,
    pub squares: Vec<u32>,
    pub above_mean: Vec<u8>,
}

/// A packed layout as the shader reads it: bytes per pixel and the red,
/// green and blue offsets.
fn layout(channels: PackedChannels) -> [u32; 4] {
    match channels {
        PackedChannels::Rgb => [3, 0, 1, 2],
        PackedChannels::Bgr => [3, 2, 1, 0],
        PackedChannels::Rgba => [4, 0, 1, 2],
        PackedChannels::Bgra => [4, 2, 1, 0],
    }
}

/// The frame row kernels with their buffers.
pub struct GpuFrameRows {
    kernel: ComputeKernel,
}

/// The uniform block: size (width, height, output bytes, op), the first and
/// second layouts, the op arguments.
struct Params {
    size: [u32; 4],
    first: [u32; 4],
    second: [u32; 4],
    args: [u32; 4],
}

impl Params {
    fn new(width: usize, height: usize, out: usize, op: u32) -> Self {
        Self {
            size: [width as u32, height as u32, out as u32, op],
            first: [1, 0, 0, 0],
            second: [1, 0, 0, 0],
            args: [0; 4],
        }
    }

    fn bytes(&self) -> Vec<u8> {
        [self.size, self.first, self.second, self.args]
            .iter()
            .flatten()
            .flat_map(|v| v.to_le_bytes())
            .collect()
    }
}

fn check_len(name: &str, data: &[u8], len: usize) -> Result<(), String> {
    if data.len() == len {
        Ok(())
    } else {
        Err(format!(
            "frame rows: {name} holds {} bytes, not {len}",
            data.len()
        ))
    }
}

impl GpuFrameRows {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.frame.row_kernels",
                SOURCE,
                &[
                    ("luma_threshold", BYTES),
                    ("fill_rows", BYTES),
                    ("packed_luma", BYTES),
                    ("downscale_2x2", BYTES),
                    ("luma_difference", BYTES),
                    ("difference_mask", BYTES),
                    ("median_5x5", BYTES),
                    ("speckle_3x3", BYTES),
                    ("window_columns", &[SRC, COLS, COLSQ]),
                    ("window_rows", &[SRC, DST, COLS, COLSQ, SUMS, SQUARES]),
                    ("row_sad", &[SRC, SRC2, ROW_SUMS]),
                ],
                64,
                8,
            )?,
        })
    }

    /// One byte op: `src` (and `src2`) in, `out` bytes back.
    fn bytes(
        &mut self,
        gpu: &GpuDevice,
        op: ByteOp,
        params: &Params,
        src: &[u8],
        src2: &[u8],
    ) -> Result<Vec<u8>, String> {
        let out = params.size[2] as usize;
        if out == 0 {
            return Ok(Vec::new());
        }
        self.kernel.write(gpu, SRC, src)?;
        if !src2.is_empty() {
            self.kernel.write(gpu, SRC2, src2)?;
        }
        self.kernel
            .reserve(gpu, DST, out.next_multiple_of(4) as u64)?;
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[Dispatch {
                entry: op as usize,
                groups: out.div_ceil(4).div_ceil(64) as u32,
            }],
            &[(DST, out)],
        )?;
        let mut bytes = read.into_iter().next().unwrap_or_default();
        bytes.truncate(out);
        Ok(bytes)
    }

    /// `threshold_luma_native_row` over every row: 255 where the luma is at
    /// least `level`.
    pub fn threshold_luma(
        &mut self,
        gpu: &GpuDevice,
        level: u8,
        width: usize,
        height: usize,
        luma: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("luma", luma, width * height)?;
        let mut params = Params::new(width, height, width * height, ByteOp::Threshold as u32);
        params.args[0] = u32::from(level);
        self.bytes(gpu, ByteOp::Threshold, &params, luma, &[])
    }

    /// `fill_u8_row` over every row: row `y` filled with `values[y]`.
    pub fn fill_rows(
        &mut self,
        gpu: &GpuDevice,
        width: usize,
        values: &[u8],
    ) -> Result<Vec<u8>, String> {
        let height = values.len();
        let params = Params::new(width, height, width * height, ByteOp::Fill as u32);
        self.bytes(gpu, ByteOp::Fill, &params, values, &[])
    }

    /// `packed_luma_row` (truncating) or `packed_luma_row_rounded` over
    /// every row of a packed image.
    pub fn packed_luma(
        &mut self,
        gpu: &GpuDevice,
        channels: PackedChannels,
        rounded: bool,
        width: usize,
        height: usize,
        packed: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len(
            "packed",
            packed,
            width * height * channels.bytes_per_pixel(),
        )?;
        let mut params = Params::new(width, height, width * height, ByteOp::PackedLuma as u32);
        params.first = layout(channels);
        params.args[2] = u32::from(rounded);
        self.bytes(gpu, ByteOp::PackedLuma, &params, packed, &[])
    }

    /// `downscale_2x2_u8_row` over every row pair: a `width / 2 x height /
    /// 2` image (a last odd row or column dropped).
    pub fn downscale_2x2(
        &mut self,
        gpu: &GpuDevice,
        width: usize,
        height: usize,
        src: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("source", src, width * height)?;
        let out = (width / 2) * (height / 2);
        let params = Params::new(width, height, out, ByteOp::Downscale as u32);
        self.bytes(gpu, ByteOp::Downscale, &params, src, &[])
    }

    /// `abs_diff_packed_luma_pair_row` of two images of one layout over
    /// every row: the absolute difference of their truncated luma.
    pub fn abs_diff_packed_luma(
        &mut self,
        gpu: &GpuDevice,
        channels: PackedChannels,
        width: usize,
        height: usize,
        previous: &[u8],
        current: &[u8],
    ) -> Result<Vec<u8>, String> {
        let len = width * height * channels.bytes_per_pixel();
        check_len("previous", previous, len)?;
        check_len("current", current, len)?;
        let mut params = Params::new(width, height, width * height, ByteOp::LumaDifference as u32);
        params.first = layout(channels);
        params.second = layout(channels);
        self.bytes(gpu, ByteOp::LumaDifference, &params, current, previous)
    }

    /// `packed_luma_difference_mask_row` over every row: 255 where the luma
    /// change of `mode` exceeds `threshold`.
    #[allow(clippy::too_many_arguments)]
    pub fn luma_difference_mask(
        &mut self,
        gpu: &GpuDevice,
        previous_channels: PackedChannels,
        current_channels: PackedChannels,
        mode: LumaDifferenceMode,
        threshold: u8,
        width: usize,
        height: usize,
        previous: &[u8],
        current: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len(
            "previous",
            previous,
            width * height * previous_channels.bytes_per_pixel(),
        )?;
        check_len(
            "current",
            current,
            width * height * current_channels.bytes_per_pixel(),
        )?;
        let mut params = Params::new(width, height, width * height, ByteOp::DifferenceMask as u32);
        params.first = layout(current_channels);
        params.second = layout(previous_channels);
        params.args[0] = u32::from(threshold);
        params.args[1] = match mode {
            LumaDifferenceMode::Absolute => 0,
            LumaDifferenceMode::CurrentBrighter => 1,
            LumaDifferenceMode::CurrentDarker => 2,
        };
        self.bytes(gpu, ByteOp::DifferenceMask, &params, current, previous)
    }

    /// `median_5x5_u8_clamp_row` over every row, the five rows clamped to
    /// the image.
    pub fn median_5x5(
        &mut self,
        gpu: &GpuDevice,
        width: usize,
        height: usize,
        luma: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("luma", luma, width * height)?;
        let params = Params::new(width, height, width * height, ByteOp::Median5 as u32);
        self.bytes(gpu, ByteOp::Median5, &params, luma, &[])
    }

    /// The 3x3 speckle rows (replicated borders): a pixel at least
    /// `threshold` off its 3x3 median takes the median; 0 keeps the image.
    pub fn speckle_3x3(
        &mut self,
        gpu: &GpuDevice,
        threshold: u8,
        width: usize,
        height: usize,
        luma: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("luma", luma, width * height)?;
        let mut params = Params::new(width, height, width * height, ByteOp::Speckle3 as u32);
        params.args[0] = u32::from(threshold);
        self.bytes(gpu, ByteOp::Speckle3, &params, luma, &[])
    }

    /// The box-window rows (`window_stats`) with a `(2 radius + 1)^2`
    /// window clipped to the image: per pixel its sums and the
    /// above-the-mean rule.
    pub fn window_stats(
        &mut self,
        gpu: &GpuDevice,
        radius: usize,
        width: usize,
        height: usize,
        luma: &[u8],
    ) -> Result<WindowStatsPlanes, String> {
        check_len("luma", luma, width * height)?;
        let pixels = width * height;
        if pixels == 0 {
            return Ok(WindowStatsPlanes::default());
        }
        let mut params = Params::new(width, height, pixels, 0);
        params.args[3] = radius as u32;
        self.kernel.write(gpu, SRC, luma)?;
        for slot in [COLS, COLSQ, SUMS, SQUARES] {
            self.kernel.reserve(gpu, slot, (pixels * 4) as u64)?;
        }
        self.kernel
            .reserve(gpu, DST, pixels.next_multiple_of(4) as u64)?;
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[
                Dispatch {
                    entry: WINDOW_COLUMNS,
                    groups: pixels.div_ceil(64) as u32,
                },
                Dispatch {
                    entry: WINDOW_ROWS,
                    groups: pixels.div_ceil(4).div_ceil(64) as u32,
                },
            ],
            &[(SUMS, pixels * 4), (SQUARES, pixels * 4), (DST, pixels)],
        )?;
        let mut above_mean = read[2].clone();
        above_mean.truncate(pixels);
        Ok(WindowStatsPlanes {
            sums: bytes_u32(&read[0]).take(pixels).collect(),
            squares: bytes_u32(&read[1]).take(pixels).collect(),
            above_mean,
        })
    }

    /// `sum_abs_diff_luma_rows` of every row pair of two luma images.
    pub fn row_sad(
        &mut self,
        gpu: &GpuDevice,
        width: usize,
        height: usize,
        previous: &[u8],
        current: &[u8],
    ) -> Result<Vec<u64>, String> {
        check_len("previous", previous, width * height)?;
        check_len("current", current, width * height)?;
        if width == 0 || height == 0 {
            return Ok(vec![0; height]);
        }
        // A row's sum fits u32 below 2^24 pixels a row.
        if width >= 1 << 24 {
            return Err("frame rows: a row of 2^24 pixels or more".into());
        }
        let params = Params::new(width, height, 0, 0);
        self.kernel.write(gpu, SRC, previous)?;
        self.kernel.write(gpu, SRC2, current)?;
        self.kernel.reserve(gpu, ROW_SUMS, (height * 4) as u64)?;
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[Dispatch {
                entry: ROW_SAD,
                groups: height as u32,
            }],
            &[(ROW_SUMS, height * 4)],
        )?;
        Ok(bytes_u32(&read[0]).take(height).map(u64::from).collect())
    }
}
