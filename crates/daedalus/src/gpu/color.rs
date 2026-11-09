//! `color.conversions` on the GPU (`shaders/color.wgsl`): the packed color
//! conversions, channel orders, alpha, Bayer, YUV, luma, color masks,
//! histograms and statistics, each the CPU op's rules.
//!
//! A frame is decoded to one pixel word per pixel, mapped in place and
//! encoded into the destination's layout. The tables the CPU derives from
//! its config (the encoded HSV, Lab and Luv lookups, an adjustment's channel
//! map) are computed here with the CPU's own f32 formulas, so a table entry
//! is the CPU's entry on this machine; only the per-pixel float maths runs in
//! the shader, unfused (`exact.wgsl`).
//!
//! `exact_cbrt` in `rgb_to_luv` is the correctly rounded cube root, which is
//! what `f32::cbrt` gave on every f32 of Luv's range where this was checked;
//! a libm that rounds its cube root differently can differ from it by a unit
//! in the last place, and rarely a byte of Luv's output with it.
//! `tests/backend_conformance.rs` holds every op to the eidos-color op, byte
//! for byte; written, untested on board.

use std::sync::OnceLock;

use eidos_color::{
    BayerDemosaicAlgorithm, ColorAdjustConfig, ColorMaskConfig, ColorPercentiles, ColorStatsResult,
    HslRange, HsvRange, LumaCoefficients, WeightedColorSample, YuvMatrix, YuvRange, YuvToRgbConfig,
};
use eidos_frame::{BayerPattern, PackedChannels};

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/color.wgsl")
);

const SRC: usize = 0;
const PIX: usize = 1;
const DST: usize = 2;
const T_HSV: usize = 3;
const T_LAB_F: usize = 4;
const T_LAB_I: usize = 5;
const T_LUV: usize = 6;
const CELLS: usize = 7;
const MASK: usize = 8;
const SLOTS: usize = 9;

const PARAMS_LEN: u64 = 96;
/// The side of a fold's cell (`CELL_SIDE` in the shader).
const CELL_SIDE: usize = 64;
/// Words per cell of the histogram, the stats and the weighted stats.
const HISTOGRAM_WORDS: usize = 512;
const STATS_WORDS: usize = 11;
const WEIGHTED_WORDS: usize = 16;
/// Samples per record of the weighted stats.
const WEIGHTED_SAMPLES: usize = 64;

/// Tight pixels of a packed frame.
#[derive(Clone, Copy, Debug)]
pub struct ColorImage<'a> {
    pub channels: PackedChannels,
    pub width: usize,
    pub height: usize,
    pub data: &'a [u8],
}

/// A tight 8-bit mask or luma plane.
#[derive(Clone, Copy, Debug)]
pub struct MaskImage<'a> {
    pub width: usize,
    pub height: usize,
    pub data: &'a [u8],
}

/// A YUV frame's layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum YuvLayout {
    Nv12,
    Nv21,
    Yuyv,
    Uyvy,
}

/// Tight YUV samples: the luma plane followed by the chroma plane for the
/// semi-planar layouts.
#[derive(Clone, Copy, Debug)]
pub struct YuvImage<'a> {
    pub layout: YuvLayout,
    pub width: usize,
    pub height: usize,
    pub data: &'a [u8],
}

/// What a color mask reads.
#[derive(Clone, Copy, Debug)]
pub enum ColorMaskSource<'a> {
    Packed(ColorImage<'a>),
    Yuv(YuvImage<'a>),
}

/// The kernels of one op group: entries `(name, slots)`, compiled on first
/// use so an op pays only for its own pipelines.
struct Group {
    label: &'static str,
    entries: &'static [(&'static str, &'static [usize])],
    table: Option<Table>,
}

#[derive(Clone, Copy)]
enum Table {
    Hsv,
    LabForward,
    LabInverse,
    Luv,
}

const DECODE: (&str, &[usize]) = ("decode_packed", &[SRC, PIX]);
const ENCODE: (&str, &[usize]) = ("encode_packed", &[PIX, DST]);

macro_rules! map_group {
    ($label:literal, $entry:literal, $table:expr, [$($slot:expr),*]) => {
        Group {
            label: $label,
            entries: &[DECODE, ($entry, &[PIX $(, $slot)*]), ENCODE],
            table: $table,
        }
    };
}

// Group indices, in `GROUPS` order.
const RGB_TO_HSV: usize = 0;
const HSV_TO_RGB: usize = 1;
const RGB_TO_YCBCR: usize = 2;
const YCBCR_TO_RGB: usize = 3;
const RGB_TO_XYZ: usize = 4;
const XYZ_TO_RGB: usize = 5;
const RGB_TO_LAB: usize = 6;
const LAB_TO_RGB: usize = 7;
const RGB_TO_HLS: usize = 8;
const HLS_TO_RGB: usize = 9;
const RGB_TO_LUV: usize = 10;
const LUV_TO_RGB: usize = 11;
const SWAP: usize = 12;
const ADJUST: usize = 13;
const ALPHA: usize = 14;
const TO_LUMA: usize = 15;
const APPLY_MASK: usize = 16;
const COLOR_MASK: usize = 17;
const MERGE: usize = 18;
const BAYER: usize = 19;
const COPY: usize = 20;
const YUV: usize = 21;
const HISTOGRAM: usize = 22;
const JOINT: usize = 23;
const STATS: usize = 24;

static GROUPS: [Group; 25] = [
    map_group!(
        "eidos color rgb_to_hsv",
        "rgb_to_hsv",
        Some(Table::Hsv),
        [T_HSV]
    ),
    map_group!("eidos color hsv_to_rgb", "hsv_to_rgb", None, []),
    map_group!("eidos color rgb_to_ycbcr", "rgb_to_ycbcr", None, []),
    map_group!("eidos color ycbcr_to_rgb", "ycbcr_to_rgb", None, []),
    map_group!("eidos color rgb_to_xyz", "rgb_to_xyz", None, []),
    map_group!("eidos color xyz_to_rgb", "xyz_to_rgb", None, []),
    map_group!(
        "eidos color rgb_to_lab",
        "rgb_to_lab",
        Some(Table::LabForward),
        [T_LAB_F]
    ),
    map_group!(
        "eidos color lab_to_rgb",
        "lab_to_rgb",
        Some(Table::LabInverse),
        [T_LAB_I]
    ),
    map_group!("eidos color rgb_to_hls", "rgb_to_hls", None, []),
    map_group!("eidos color hls_to_rgb", "hls_to_rgb", None, []),
    map_group!(
        "eidos color rgb_to_luv",
        "rgb_to_luv",
        Some(Table::Luv),
        [T_LUV]
    ),
    map_group!(
        "eidos color luv_to_rgb",
        "luv_to_rgb",
        Some(Table::Luv),
        [T_LUV]
    ),
    Group {
        label: "eidos color swap",
        entries: &[DECODE, ENCODE],
        table: None,
    },
    Group {
        label: "eidos color adjust",
        entries: &[
            DECODE,
            ("adjust_lut", &[PIX, CELLS]),
            ("adjust_hsv", &[PIX, CELLS]),
            ENCODE,
        ],
        table: None,
    },
    Group {
        label: "eidos color alpha",
        entries: &[
            DECODE,
            ("alpha_premultiply", &[PIX]),
            ("alpha_unpremultiply", &[PIX]),
            ENCODE,
        ],
        table: None,
    },
    map_group!("eidos color to_luma", "to_luma", None, []),
    map_group!("eidos color apply_mask", "apply_mask", None, [MASK]),
    Group {
        label: "eidos color mask",
        entries: &[
            DECODE,
            ("decode_yuv_mask", &[SRC, PIX]),
            ("decode_yuv_luma", &[SRC, PIX]),
            ("color_mask", &[PIX, CELLS]),
            ("gate_mask", &[PIX, MASK]),
            ENCODE,
        ],
        table: None,
    },
    Group {
        label: "eidos color merge masks",
        entries: &[("merge_masks", &[DST, MASK])],
        table: None,
    },
    Group {
        label: "eidos color demosaic",
        entries: &[("demosaic", &[SRC, PIX]), ENCODE],
        table: None,
    },
    Group {
        label: "eidos color copy plane",
        entries: &[("copy_plane", &[SRC, DST])],
        table: None,
    },
    Group {
        label: "eidos color yuv",
        entries: &[("decode_yuv", &[SRC, PIX]), ENCODE],
        table: None,
    },
    Group {
        label: "eidos color histogram",
        entries: &[
            DECODE,
            ("cell_histogram", &[PIX, CELLS]),
            ("histogram_merge", &[DST, CELLS]),
        ],
        table: None,
    },
    Group {
        label: "eidos color joint histogram",
        entries: &[
            DECODE,
            ("joint_strips", &[PIX, CELLS]),
            ("joint_merge", &[DST, CELLS]),
        ],
        table: None,
    },
    Group {
        label: "eidos color stats",
        entries: &[
            DECODE,
            ("stats_cells", &[PIX, CELLS, MASK]),
            ("stats_weighted", &[PIX, CELLS, MASK]),
        ],
        table: None,
    },
];

#[derive(Clone, Copy, Default)]
struct Params {
    size: [u32; 4],
    src: [u32; 4],
    dst: [u32; 4],
    args: [u32; 4],
    more: [u32; 4],
    fargs: [f32; 4],
}

impl Params {
    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(PARAMS_LEN as usize);
        for v in [self.size, self.src, self.dst, self.args, self.more]
            .iter()
            .flatten()
        {
            out.extend(v.to_le_bytes());
        }
        for v in &self.fargs {
            out.extend(v.to_le_bytes());
        }
        out
    }
}

/// Bytes per pixel, red offset, blue offset, has alpha.
fn layout(channels: PackedChannels) -> [u32; 4] {
    let (r, b) = match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 0),
    };
    let alpha = u32::from(matches!(
        channels,
        PackedChannels::Rgba | PackedChannels::Bgra
    ));
    [channels.bytes_per_pixel() as u32, r, b, alpha]
}

/// The layout of a one-byte-per-pixel output.
const PLANE: [u32; 4] = [1, 0, 0, 0];

fn sized(width: usize, height: usize, dst_bytes: usize) -> Result<Params, String> {
    if width == 0 || height == 0 {
        return Err("color: an empty frame".to_owned());
    }
    Ok(Params {
        size: [
            width as u32,
            height as u32,
            (width * height) as u32,
            dst_bytes as u32,
        ],
        ..Params::default()
    })
}

fn check_packed(image: ColorImage<'_>) -> Result<(), String> {
    let want = image.width * image.height * image.channels.bytes_per_pixel();
    if image.data.len() == want {
        Ok(())
    } else {
        Err(format!(
            "color: the frame holds {} bytes, not {want}",
            image.data.len()
        ))
    }
}

fn check_mask(mask: MaskImage<'_>, width: usize, height: usize) -> Result<(), String> {
    if mask.width != width || mask.height != height {
        return Err("color: the mask's size is not the frame's".to_owned());
    }
    if mask.data.len() != width * height {
        return Err(format!(
            "color: the mask holds {} bytes, not {}",
            mask.data.len(),
            width * height
        ));
    }
    Ok(())
}

fn yuv_code(layout: YuvLayout) -> u32 {
    match layout {
        YuvLayout::Nv12 => 0,
        YuvLayout::Nv21 => 1,
        YuvLayout::Yuyv => 2,
        YuvLayout::Uyvy => 3,
    }
}

fn check_yuv(image: YuvImage<'_>) -> Result<(), String> {
    let (w, h) = (image.width, image.height);
    let semi = matches!(image.layout, YuvLayout::Nv12 | YuvLayout::Nv21);
    if !w.is_multiple_of(2) || (semi && !h.is_multiple_of(2)) {
        return Err("color: a YUV frame's chroma needs even dimensions".to_owned());
    }
    let want = if semi { w * h + w * (h / 2) } else { w * h * 2 };
    if image.data.len() != want {
        return Err(format!(
            "color: the YUV frame holds {} bytes, not {want}",
            image.data.len()
        ));
    }
    Ok(())
}

/// The kinds of `color_mask`.
const MASK_RGB: u32 = 0;
const MASK_HSV: u32 = 1;
const MASK_HSL: u32 = 2;
const MASK_LUMA: u32 = 3;
const MASK_ALPHA: u32 = 4;
const MASK_RAW: u32 = 5;

/// The six float bounds and the flags word of a range: bit `k` a NaN bound,
/// bit 6 `min_h <= max_h`.
fn range_record(bounds: [f32; 6], out: &mut Vec<u8>) {
    let mut flags = 0u32;
    for (k, bound) in bounds.iter().enumerate() {
        out.extend(bound.to_bits().to_le_bytes());
        if bound.is_nan() {
            flags |= 1 << k;
        }
    }
    if bounds[0] <= bounds[1] {
        flags |= 1 << 6;
    }
    out.extend(flags.to_le_bytes());
}

fn hsv_bounds(range: &HsvRange) -> [f32; 6] {
    [
        range.min_h,
        range.max_h,
        range.min_s,
        range.max_s,
        range.min_v,
        range.max_v,
    ]
}

fn hsl_bounds(range: &HslRange) -> [f32; 6] {
    [
        range.min_h,
        range.max_h,
        range.min_s,
        range.max_s,
        range.min_l,
        range.max_l,
    ]
}

/// `color_mask`'s `args` and its records.
fn mask_program(config: &ColorMaskConfig) -> ([u32; 4], Vec<u8>) {
    let mut records = Vec::new();
    let mut rgb = |ranges: &[(eidos_color::Rgb8, eidos_color::Rgb8)]| {
        for (min, max) in ranges {
            records.extend(u32::from_le_bytes([min.r, min.g, min.b, 0]).to_le_bytes());
            records.extend(u32::from_le_bytes([max.r, max.g, max.b, 0]).to_le_bytes());
        }
        [MASK_RGB, ranges.len() as u32, 0, 0]
    };
    let args = match config {
        ColorMaskConfig::RgbRange { min, max } => rgb(&[(*min, *max)]),
        ColorMaskConfig::RgbRanges(ranges) => rgb(ranges),
        ColorMaskConfig::HsvRange(range) => {
            range_record(hsv_bounds(range), &mut records);
            [MASK_HSV, 1, 0, 0]
        }
        ColorMaskConfig::HsvRanges(ranges) => {
            for range in ranges {
                range_record(hsv_bounds(range), &mut records);
            }
            [MASK_HSV, ranges.len() as u32, 0, 0]
        }
        ColorMaskConfig::HslRange(range) => {
            range_record(hsl_bounds(range), &mut records);
            [MASK_HSL, 1, 0, 0]
        }
        ColorMaskConfig::LumaRange { min, max } => [MASK_LUMA, 0, u32::from(*min), u32::from(*max)],
        ColorMaskConfig::AlphaRange { min, max } => {
            [MASK_ALPHA, 0, u32::from(*min), u32::from(*max)]
        }
    };
    (args, records)
}

/// The op's channel map for one byte value.
fn adjust_channel(value: u8, config: &ColorAdjustConfig) -> u8 {
    let adjusted = ((f32::from(value) - 128.0) * config.contrast) + 128.0 + config.brightness;
    adjusted.round().clamp(0.0, 255.0) as u8
}

/// The op's 20-bit YUV coefficients (`YuvCoefficients`), as the shader's
/// `args` and `more`.
fn yuv_args(layout: YuvLayout, config: YuvToRgbConfig) -> ([u32; 4], [u32; 4]) {
    let (cvr, cvg, cug, cub): (i32, i32, i32, i32) = match (config.matrix, config.range) {
        (YuvMatrix::Bt601, YuvRange::Limited) => (1_673_527, -852_492, -409_993, 2_116_026),
        (YuvMatrix::Bt601, YuvRange::Full) => (1_470_104, -748_826, -360_853, 1_858_077),
        (YuvMatrix::Bt709, YuvRange::Limited) => (1_879_825, -558_796, -223_607, 2_215_014),
        (YuvMatrix::Bt709, YuvRange::Full) => (1_651_297, -490_864, -196_424, 1_945_738),
    };
    let (offset, cy): (u32, i32) = match config.range {
        YuvRange::Limited => (16, 1_220_542),
        YuvRange::Full => (0, 1 << 20),
    };
    (
        [yuv_code(layout), offset, cy as u32, cvr as u32],
        [cvg as u32, cug as u32, cub as u32, 0],
    )
}

fn percentile(histogram: &[u32], count: u64, percentile: u64) -> u8 {
    if count == 0 {
        return 0;
    }
    let target = (count.saturating_sub(1).saturating_mul(percentile) + 50) / 100;
    let mut seen = 0u64;
    for (value, frequency) in histogram.iter().enumerate() {
        seen = seen.saturating_add(u64::from(*frequency));
        if seen > target {
            return value as u8;
        }
    }
    255
}

/// Running per-channel totals, finished as the CPU's accumulators.
struct Totals {
    channels: usize,
    count: u64,
    sum: [u64; 4],
    square: [u64; 4],
    min: [u8; 4],
    max: [u8; 4],
}

impl Totals {
    fn new(channels: usize) -> Self {
        Self {
            channels,
            count: 0,
            sum: [0; 4],
            square: [0; 4],
            min: [u8::MAX; 4],
            max: [u8::MIN; 4],
        }
    }

    fn add(&mut self, count: u64, sum: [u64; 4], square: [u64; 4], min: [u8; 4], max: [u8; 4]) {
        self.count = self.count.saturating_add(count);
        for c in 0..self.channels {
            self.sum[c] = self.sum[c].saturating_add(sum[c]);
            self.square[c] = self.square[c].saturating_add(square[c]);
            self.min[c] = self.min[c].min(min[c]);
            self.max[c] = self.max[c].max(max[c]);
        }
    }

    fn finish(mut self) -> ColorStatsResult {
        if self.count == 0 {
            self.min = [0; 4];
        }
        let mut mean = [0.0; 4];
        let mut stddev = [0.0; 4];
        for c in 0..self.channels {
            mean[c] = self.sum[c] as f64 / self.count.max(1) as f64;
            let mean_sq = self.square[c] as f64 / self.count.max(1) as f64;
            stddev[c] = (mean_sq - mean[c] * mean[c]).max(0.0).sqrt();
        }
        ColorStatsResult {
            channel_count: self.channels,
            count: self.count,
            mean,
            stddev,
            min: self.min,
            max: self.max,
        }
    }
}

/// `color.conversions` kernels, compiled per op on first use.
pub struct GpuColor {
    kernels: Vec<Option<ComputeKernel>>,
}

impl Default for GpuColor {
    fn default() -> Self {
        Self::new()
    }
}

macro_rules! conversions {
    ($($(#[$doc:meta])* $name:ident = $group:ident;)*) => {
        impl GpuColor {
            $(
                $(#[$doc])*
                pub fn $name(
                    &mut self,
                    gpu: &GpuDevice,
                    image: ColorImage<'_>,
                    dst: PackedChannels,
                ) -> Result<Vec<u8>, String> {
                    self.convert(gpu, $group, image, dst)
                }
            )*
        }
    };
}

conversions! {
    /// `RgbToHsvFrame`: OpenCV's 8-bit full-range HSV.
    rgb_to_hsv = RGB_TO_HSV;
    /// `HsvToRgbFrame`.
    hsv_to_rgb = HSV_TO_RGB;
    /// `RgbToYcbcrFrame`.
    rgb_to_ycbcr = RGB_TO_YCBCR;
    /// `YcbcrToRgbFrame`.
    ycbcr_to_rgb = YCBCR_TO_RGB;
    /// `RgbToXyzFrame`.
    rgb_to_xyz = RGB_TO_XYZ;
    /// `XyzToRgbFrame`.
    xyz_to_rgb = XYZ_TO_RGB;
    /// `RgbToLabFrame`.
    rgb_to_lab = RGB_TO_LAB;
    /// `LabToRgbFrame`.
    lab_to_rgb = LAB_TO_RGB;
    /// `RgbToHlsFrame`.
    rgb_to_hls = RGB_TO_HLS;
    /// `HlsToRgbFrame`.
    hls_to_rgb = HLS_TO_RGB;
    /// `RgbToLuvFrame`.
    rgb_to_luv = RGB_TO_LUV;
    /// `LuvToRgbFrame`.
    luv_to_rgb = LUV_TO_RGB;
    /// `ChannelSwap`: the pixels in `dst`'s layout.
    channel_swap = SWAP;
}

impl GpuColor {
    pub fn new() -> Self {
        Self {
            kernels: (0..GROUPS.len()).map(|_| None).collect(),
        }
    }

    fn kernel(&mut self, gpu: &GpuDevice, group: usize) -> Result<&mut ComputeKernel, String> {
        if self.kernels[group].is_none() {
            let spec = &GROUPS[group];
            let mut kernel =
                ComputeKernel::new(gpu, spec.label, SOURCE, spec.entries, PARAMS_LEN, SLOTS)?;
            match spec.table {
                Some(Table::Hsv) => kernel.write(gpu, T_HSV, hsv_table())?,
                Some(Table::LabForward) => kernel.write(gpu, T_LAB_F, lab_forward_table())?,
                Some(Table::LabInverse) => kernel.write(gpu, T_LAB_I, lab_inverse_table())?,
                Some(Table::Luv) => kernel.write(gpu, T_LUV, luv_table())?,
                None => {}
            }
            self.kernels[group] = Some(kernel);
        }
        Ok(self.kernels[group].as_mut().expect("built above"))
    }

    /// Runs `entries` of `group` (indices into its entry list; every one a
    /// pixel pass but the last, the encode) with the `extra` slot contents,
    /// and reads the destination.
    fn pipeline(
        &mut self,
        gpu: &GpuDevice,
        group: usize,
        src: &[u8],
        params: Params,
        entries: &[usize],
        extra: &[(usize, &[u8])],
    ) -> Result<Vec<u8>, String> {
        let pixels = params.size[2] as usize;
        let bytes = params.size[3] as usize;
        let kernel = self.kernel(gpu, group)?;
        kernel.write(gpu, SRC, src)?;
        kernel.reserve(gpu, PIX, (pixels * 4) as u64)?;
        kernel.reserve(gpu, DST, bytes as u64)?;
        for &(slot, data) in extra {
            kernel.write(gpu, slot, data)?;
        }
        let (last, passes) = entries.split_last().expect("a pass");
        let mut dispatches: Vec<Dispatch> = passes
            .iter()
            .map(|&entry| Dispatch {
                entry,
                groups: groups(pixels, 64),
            })
            .collect();
        dispatches.push(Dispatch {
            entry: *last,
            groups: groups(bytes.div_ceil(4), 64),
        });
        let mut out = kernel.run(gpu, &params.bytes(), &dispatches, &[(DST, bytes)])?;
        Ok(out.pop().expect("one read"))
    }

    fn convert(
        &mut self,
        gpu: &GpuDevice,
        group: usize,
        image: ColorImage<'_>,
        dst: PackedChannels,
    ) -> Result<Vec<u8>, String> {
        check_packed(image)?;
        let bytes = image.width * image.height * dst.bytes_per_pixel();
        let mut params = sized(image.width, image.height, bytes)?;
        params.src = layout(image.channels);
        params.dst = layout(dst);
        if matches!(group, RGB_TO_LUV | LUV_TO_RGB) {
            let (un, vn) = white_uv();
            params.fargs = [un, vn, 0.0, 0.0];
        }
        let entries: &[usize] = if group == SWAP { &[0, 1] } else { &[0, 1, 2] };
        self.pipeline(gpu, group, image.data, params, entries, &[])
    }

    /// `InPlaceChannelSwap`: red and blue exchanged in every pixel.
    pub fn in_place_channel_swap(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
    ) -> Result<Vec<u8>, String> {
        check_packed(image)?;
        let (from, to) = match image.channels {
            PackedChannels::Rgb | PackedChannels::Bgr => (PackedChannels::Rgb, PackedChannels::Bgr),
            PackedChannels::Rgba | PackedChannels::Bgra => {
                (PackedChannels::Rgba, PackedChannels::Bgra)
            }
        };
        self.convert(
            gpu,
            SWAP,
            ColorImage {
                channels: from,
                ..image
            },
            to,
        )
    }

    /// `ColorAdjust` on a packed frame.
    pub fn adjust_color(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
        config: ColorAdjustConfig,
    ) -> Result<Vec<u8>, String> {
        check_packed(image)?;
        let mut params = sized(image.width, image.height, image.data.len())?;
        params.src = layout(image.channels);
        params.dst = params.src;
        let mut lut = [0u8; 256];
        for (value, adjusted) in lut.iter_mut().enumerate() {
            *adjusted = adjust_channel(value as u8, &config);
        }
        let lut_only = config.saturation == 1.0 && config.hue_degrees == 0.0;
        let entries: &[usize] = if lut_only {
            &[0, 1, 3]
        } else {
            params.args = [
                u32::from(!config.hue_degrees.is_finite()),
                match config.saturation {
                    s if s.is_nan() => 1,
                    f32::INFINITY => 2,
                    f32::NEG_INFINITY => 3,
                    _ => 0,
                },
                0,
                0,
            ];
            params.fargs = [config.hue_degrees, config.saturation, 0.0, 0.0];
            &[0, 2, 3]
        };
        self.pipeline(gpu, ADJUST, image.data, params, entries, &[(CELLS, &lut)])
    }

    fn alpha(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
        entry: usize,
    ) -> Result<Vec<u8>, String> {
        check_packed(image)?;
        let mut params = sized(image.width, image.height, image.data.len())?;
        params.src = layout(image.channels);
        params.dst = params.src;
        self.pipeline(gpu, ALPHA, image.data, params, &[0, entry, 3], &[])
    }

    /// `AlphaPremultiply`; a layout without alpha is unchanged.
    pub fn alpha_premultiply(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
    ) -> Result<Vec<u8>, String> {
        self.alpha(gpu, image, 1)
    }

    /// `AlphaUnpremultiply`; a layout without alpha is unchanged.
    pub fn alpha_unpremultiply(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
    ) -> Result<Vec<u8>, String> {
        self.alpha(gpu, image, 2)
    }

    /// `ColorToLuma` with `coefficients`.
    pub fn convert_to_luma(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
        coefficients: LumaCoefficients,
    ) -> Result<Vec<u8>, String> {
        check_packed(image)?;
        let mut params = sized(image.width, image.height, image.width * image.height)?;
        params.src = layout(image.channels);
        params.dst = PLANE;
        params.args[0] = match coefficients {
            LumaCoefficients::Rec601 => 0,
            LumaCoefficients::Rec709 => 1,
            LumaCoefficients::Average => 2,
        };
        self.pipeline(gpu, TO_LUMA, image.data, params, &[0, 1, 2], &[])
    }

    /// `MaskApplicator`: pixels where the mask is 0 lose their color and
    /// keep their alpha.
    pub fn apply_mask(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
        mask: MaskImage<'_>,
    ) -> Result<Vec<u8>, String> {
        check_packed(image)?;
        check_mask(mask, image.width, image.height)?;
        let mut params = sized(image.width, image.height, image.data.len())?;
        params.src = layout(image.channels);
        params.dst = params.src;
        self.pipeline(
            gpu,
            APPLY_MASK,
            image.data,
            params,
            &[0, 1, 2],
            &[(MASK, mask.data)],
        )
    }

    fn mask_stages(
        &mut self,
        gpu: &GpuDevice,
        source: ColorMaskSource<'_>,
        config: &ColorMaskConfig,
        gate: Option<MaskImage<'_>>,
    ) -> Result<Vec<u8>, String> {
        let (mut args, records) = mask_program(config);
        let (decode, src, width, height, mut params) = match source {
            ColorMaskSource::Packed(image) => {
                check_packed(image)?;
                let mut params = sized(image.width, image.height, image.width * image.height)?;
                params.src = layout(image.channels);
                (0, image.data, image.width, image.height, params)
            }
            ColorMaskSource::Yuv(image) => {
                if !matches!(image.layout, YuvLayout::Nv12 | YuvLayout::Yuyv) {
                    return Err("color: the mask reads NV12 or YUYV".to_owned());
                }
                check_yuv(image)?;
                let mut params = sized(image.width, image.height, image.width * image.height)?;
                params.more[0] = yuv_code(image.layout);
                let decode = if matches!(config, ColorMaskConfig::LumaRange { .. }) {
                    args[0] = MASK_RAW;
                    2
                } else {
                    1
                };
                (decode, image.data, image.width, image.height, params)
            }
        };
        params.dst = PLANE;
        params.args = args;
        let (stages, gate_bytes): (Vec<usize>, &[u8]) = match gate {
            Some(gate) => {
                check_mask(gate, width, height)?;
                (vec![decode, 3, 4, 5], gate.data)
            }
            None => (vec![decode, 3, 5], &[]),
        };
        self.pipeline(
            gpu,
            COLOR_MASK,
            src,
            params,
            &stages,
            &[(CELLS, &records), (MASK, gate_bytes)],
        )
    }

    /// `ColorMask::apply`.
    pub fn threshold_color(
        &mut self,
        gpu: &GpuDevice,
        source: ColorMaskSource<'_>,
        config: &ColorMaskConfig,
    ) -> Result<Vec<u8>, String> {
        self.mask_stages(gpu, source, config, None)
    }

    /// `ColorMask::apply_masked`: pixels where `gate` is 0 are 0.
    pub fn threshold_color_masked(
        &mut self,
        gpu: &GpuDevice,
        source: ColorMaskSource<'_>,
        config: &ColorMaskConfig,
        gate: MaskImage<'_>,
    ) -> Result<Vec<u8>, String> {
        self.mask_stages(gpu, source, config, Some(gate))
    }

    /// `MergeMasks`: the OR of `masks` (none: all zero).
    pub fn merge_masks(
        &mut self,
        gpu: &GpuDevice,
        masks: &[MaskImage<'_>],
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let pixels = width * height;
        let mut params = sized(width, height, pixels)?;
        let words = pixels.div_ceil(4);
        let mut planes = vec![0u8; masks.len() * words * 4];
        for (mask, plane) in masks.iter().zip(planes.chunks_exact_mut(words * 4)) {
            check_mask(*mask, width, height)?;
            plane[..pixels].copy_from_slice(mask.data);
        }
        params.args = [masks.len() as u32, words as u32, 0, 0];
        self.pipeline(gpu, MERGE, &[], params, &[0], &[(MASK, &planes)])
    }

    /// `BayerDemosaicToRgb` of a tight mosaic.
    pub fn bayer_demosaic(
        &mut self,
        gpu: &GpuDevice,
        pattern: BayerPattern,
        algorithm: BayerDemosaicAlgorithm,
        image: MaskImage<'_>,
        dst: PackedChannels,
    ) -> Result<Vec<u8>, String> {
        check_mask(image, image.width, image.height)?;
        let bytes = image.width * image.height * dst.bytes_per_pixel();
        let mut params = sized(image.width, image.height, bytes)?;
        params.dst = layout(dst);
        params.args = [
            match pattern {
                BayerPattern::Rggb => 0,
                BayerPattern::Bggr => 1,
                BayerPattern::Gbrg => 2,
                BayerPattern::Grbg => 3,
            },
            u32::from(algorithm == BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3),
            0,
            0,
        ];
        self.pipeline(gpu, BAYER, image.data, params, &[0, 1], &[])
    }

    /// `BayerToLuma`: the mosaic's bytes, as a luma plane.
    pub fn bayer_to_luma(
        &mut self,
        gpu: &GpuDevice,
        image: MaskImage<'_>,
    ) -> Result<Vec<u8>, String> {
        check_mask(image, image.width, image.height)?;
        let params = sized(image.width, image.height, image.data.len())?;
        self.pipeline(gpu, COPY, image.data, params, &[0], &[])
    }

    /// `YuvToRgbFrame`: alpha 255 where `dst` has it.
    pub fn yuv_to_rgb(
        &mut self,
        gpu: &GpuDevice,
        image: YuvImage<'_>,
        config: YuvToRgbConfig,
        dst: PackedChannels,
    ) -> Result<Vec<u8>, String> {
        check_yuv(image)?;
        let bytes = image.width * image.height * dst.bytes_per_pixel();
        let mut params = sized(image.width, image.height, bytes)?;
        params.dst = layout(dst);
        (params.args, params.more) = yuv_args(image.layout, config);
        self.pipeline(gpu, YUV, image.data, params, &[0, 1], &[])
    }

    /// `ColorHistogram`: per channel 256 saturating counts; channels past
    /// the layout's are zero.
    pub fn histogram_color(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
    ) -> Result<[[u32; 256]; 4], String> {
        check_packed(image)?;
        let mut params = sized(image.width, image.height, 1024 * 4)?;
        params.src = layout(image.channels);
        let cells = image.width.div_ceil(CELL_SIDE) * image.height.div_ceil(CELL_SIDE);
        let pixels = params.size[2] as usize;
        let kernel = self.kernel(gpu, HISTOGRAM)?;
        kernel.write(gpu, SRC, image.data)?;
        kernel.reserve(gpu, PIX, (pixels * 4) as u64)?;
        kernel.reserve(gpu, CELLS, (cells * HISTOGRAM_WORDS * 4) as u64)?;
        kernel.reserve(gpu, DST, 1024 * 4)?;
        let mut out = kernel.run(
            gpu,
            &params.bytes(),
            &[
                Dispatch {
                    entry: 0,
                    groups: groups(pixels, 64),
                },
                Dispatch {
                    entry: 1,
                    groups: cells as u32,
                },
                Dispatch {
                    entry: 2,
                    groups: groups(1024, 64),
                },
            ],
            &[(DST, 1024 * 4)],
        )?;
        let counts: Vec<u32> = bytes_u32(&out.pop().expect("one read")).collect();
        let channel_count = image.channels.bytes_per_pixel();
        let mut channels = [[0u32; 256]; 4];
        for (c, channel) in channels.iter_mut().enumerate().take(channel_count) {
            channel.copy_from_slice(&counts[c * 256..(c + 1) * 256]);
        }
        Ok(channels)
    }

    /// `ColorPercentileStats`: p50 and p90 from the GPU's histogram.
    pub fn measure_color_percentiles(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
    ) -> Result<ColorPercentiles, String> {
        let histograms = self.histogram_color(gpu, image)?;
        let channel_count = image.channels.bytes_per_pixel();
        let count = (image.width * image.height) as u64;
        let (mut p50, mut p90) = ([0u8; 4], [0u8; 4]);
        for c in 0..channel_count {
            p50[c] = percentile(&histograms[c], count, 50);
            p90[c] = percentile(&histograms[c], count, 90);
        }
        Ok(ColorPercentiles {
            channel_count,
            p50,
            p90,
        })
    }

    /// `JointHistogram` over red and green, `bins_per_channel` (1..=256) on
    /// each axis: `bins[first * bins_per_channel + second]`.
    pub fn joint_histogram(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
        bins_per_channel: usize,
    ) -> Result<Vec<u32>, String> {
        check_packed(image)?;
        if !(1..=256).contains(&bins_per_channel) {
            return Err("color: joint histogram bins must be in 1..=256".to_owned());
        }
        let bins = bins_per_channel;
        let total = bins * bins;
        let mut params = sized(image.width, image.height, total * 4)?;
        params.src = layout(image.channels);
        params.args[0] = bins as u32;
        let strips = image.height.div_ceil(CELL_SIDE);
        let pixels = params.size[2] as usize;
        let kernel = self.kernel(gpu, JOINT)?;
        kernel.write(gpu, SRC, image.data)?;
        kernel.reserve(gpu, PIX, (pixels * 4) as u64)?;
        kernel.reserve(gpu, CELLS, (strips * total * 4) as u64)?;
        kernel.reserve(gpu, DST, (total * 4) as u64)?;
        let mut out = kernel.run(
            gpu,
            &params.bytes(),
            &[
                Dispatch {
                    entry: 0,
                    groups: groups(pixels, 64),
                },
                Dispatch {
                    entry: 1,
                    groups: (strips * bins) as u32,
                },
                Dispatch {
                    entry: 2,
                    groups: groups(total, 64),
                },
            ],
            &[(DST, total * 4)],
        )?;
        Ok(bytes_u32(&out.pop().expect("one read")).collect())
    }

    fn stats(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
        mask: Option<MaskImage<'_>>,
    ) -> Result<ColorStatsResult, String> {
        check_packed(image)?;
        let cells = image.width.div_ceil(CELL_SIDE) * image.height.div_ceil(CELL_SIDE);
        let record_bytes = cells * STATS_WORDS * 4;
        let mut params = sized(image.width, image.height, 0)?;
        params.src = layout(image.channels);
        params.args[0] = u32::from(mask.is_some());
        let pixels = params.size[2] as usize;
        let kernel = self.kernel(gpu, STATS)?;
        kernel.write(gpu, SRC, image.data)?;
        kernel.reserve(gpu, PIX, (pixels * 4) as u64)?;
        kernel.reserve(gpu, CELLS, record_bytes as u64)?;
        if let Some(mask) = mask {
            check_mask(mask, image.width, image.height)?;
            kernel.write(gpu, MASK, mask.data)?;
        }
        let mut out = kernel.run(
            gpu,
            &params.bytes(),
            &[
                Dispatch {
                    entry: 0,
                    groups: groups(pixels, 64),
                },
                Dispatch {
                    entry: 1,
                    groups: cells as u32,
                },
            ],
            &[(CELLS, record_bytes)],
        )?;
        let words: Vec<u32> = bytes_u32(&out.pop().expect("one read")).collect();
        let mut totals = Totals::new(image.channels.bytes_per_pixel());
        for record in words.as_chunks::<STATS_WORDS>().0 {
            totals.add(
                u64::from(record[0]),
                [1, 2, 3, 4].map(|k| u64::from(record[k])),
                [5, 6, 7, 8].map(|k| u64::from(record[k])),
                record[9].to_le_bytes(),
                record[10].to_le_bytes(),
            );
        }
        Ok(totals.finish())
    }

    /// `ColorStats::calculate`.
    pub fn measure_color_stats(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
    ) -> Result<ColorStatsResult, String> {
        self.stats(gpu, image, None)
    }

    /// `ColorStats::calculate_masked`: pixels whose mask byte is not 0.
    pub fn measure_color_stats_masked(
        &mut self,
        gpu: &GpuDevice,
        image: ColorImage<'_>,
        mask: MaskImage<'_>,
    ) -> Result<ColorStatsResult, String> {
        self.stats(gpu, image, Some(mask))
    }

    /// `ColorStats::calculate_weighted`.
    pub fn measure_color_stats_weighted(
        &mut self,
        gpu: &GpuDevice,
        samples: &[WeightedColorSample],
    ) -> Result<ColorStatsResult, String> {
        let mut totals = Totals::new(3);
        if samples.is_empty() {
            return Ok(totals.finish());
        }
        let records = samples.len().div_ceil(WEIGHTED_SAMPLES);
        let record_bytes = records * WEIGHTED_WORDS * 4;
        let mut pixels = Vec::with_capacity(samples.len() * 4);
        let mut weights = Vec::with_capacity(samples.len() * 4);
        for sample in samples {
            pixels.extend([sample.rgb.r, sample.rgb.g, sample.rgb.b, 255]);
            weights.extend(sample.weight.to_le_bytes());
        }
        let mut params = sized(samples.len(), 1, 0)?;
        params.size[2] = samples.len() as u32;
        let kernel = self.kernel(gpu, STATS)?;
        kernel.write(gpu, PIX, &pixels)?;
        kernel.write(gpu, MASK, &weights)?;
        kernel.reserve(gpu, CELLS, record_bytes as u64)?;
        let mut out = kernel.run(
            gpu,
            &params.bytes(),
            &[Dispatch {
                entry: 2,
                groups: records as u32,
            }],
            &[(CELLS, record_bytes)],
        )?;
        let words: Vec<u32> = bytes_u32(&out.pop().expect("one read")).collect();
        let wide = |low: u32, high: u32| u64::from(low) | (u64::from(high) << 32);
        for record in words.as_chunks::<WEIGHTED_WORDS>().0 {
            let mut sum = [0u64; 4];
            let mut square = [0u64; 4];
            for c in 0..3 {
                sum[c] = wide(record[2 + c * 2], record[3 + c * 2]);
                square[c] = wide(record[8 + c * 2], record[9 + c * 2]);
            }
            totals.add(
                wide(record[0], record[1]),
                sum,
                square,
                record[14].to_le_bytes(),
                record[15].to_le_bytes(),
            );
        }
        Ok(totals.finish())
    }
}

// ---------------------------------------------------------- the host tables

fn words_to_bytes(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// The tables of the encoded HSV forward conversion: the hue ratio bytes,
/// then the saturation bytes, packed (`table_byte` in the shader).
fn hsv_table() -> &'static [u8] {
    static TABLE: OnceLock<Vec<u8>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut bytes = vec![0u8; 3 * 511 * 256 + 256 * 256];
        for sector in 0..3usize {
            let offset = (sector * 2) as f32;
            for diff in -255i32..=255 {
                for delta in 1..256usize {
                    let ratio = diff as f32 / delta as f32 + offset;
                    bytes[((sector * 511 + (diff + 255) as usize) * 256) + delta] =
                        ((60.0 * ratio.rem_euclid(6.0) / 360.0) * 255.0)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                }
            }
        }
        for delta in 0..256usize {
            for max in 1..256usize {
                bytes[3 * 511 * 256 + delta * 256 + max] = ((delta as f32 / max as f32) * 255.0)
                    .round()
                    .clamp(0.0, 255.0)
                    as u8;
            }
        }
        bytes
    })
}

const UNIT_LOOKUP_LEN: usize = 8_192;
const UNIT_LOOKUP_MAX_INDEX: f32 = (UNIT_LOOKUP_LEN - 1) as f32;
const LAB_F_FIXED_SCALE: i32 = 32_768;
const LAB_DIFF_LOOKUP_LEN: usize = (LAB_F_FIXED_SCALE as usize) * 2 + 1;
const XY_BIAS: (i32, i32, i32) = (-2_451, -1_381, -1_493);
const Z_BIAS: (i32, i32, i32) = (-19_612, -30, -769);
const LINEAR_RGB_TO_XYZ: [[f32; 3]; 3] = [
    [0.412_456_4, 0.357_576_1, 0.180_437_5],
    [0.212_672_9, 0.715_152_2, 0.072_175],
    [0.019_333_9, 0.119_192, 0.950_304_1],
];
const XYZ_WHITE: [f32; 3] = [0.950_47, 1.0, 1.088_83];

fn lab_f(value: f32) -> f32 {
    if value > 0.008_856 {
        value.cbrt()
    } else {
        7.787 * value + 16.0 / 116.0
    }
}

fn lab_f_inv(value: f32) -> f32 {
    let value3 = value * value * value;
    if value3 > 0.008_856 {
        value3
    } else {
        (value - 16.0 / 116.0) / 7.787
    }
}

fn srgb_to_linear(value: u8) -> f32 {
    let value = value as f32 / 255.0;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(value: f32) -> u8 {
    let value = value.clamp(0.0, 1.0);
    let srgb = if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0).round().clamp(0.0, 255.0) as u8
}

fn linear_unit_index_contribution(value: f32) -> i32 {
    (value * UNIT_LOOKUP_MAX_INDEX).round() as i32
}

fn round_fixed_to_u8(numerator: i64, extra_denominator: i64) -> u8 {
    let denominator = i64::from(LAB_F_FIXED_SCALE) * extra_denominator;
    let rounded = if numerator >= 0 {
        (numerator + denominator / 2) / denominator
    } else {
        (numerator - denominator / 2) / denominator
    };
    rounded.clamp(0, 255) as u8
}

fn lab_f_fixed_table() -> Vec<i32> {
    (0..UNIT_LOOKUP_LEN)
        .map(|index| {
            (lab_f(index as f32 / UNIT_LOOKUP_MAX_INDEX) * LAB_F_FIXED_SCALE as f32).round() as i32
        })
        .collect()
}

fn pack_bytes(bytes: &[u8], out: &mut Vec<u32>) {
    for chunk in bytes.chunks(4) {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        out.push(u32::from_le_bytes(word));
    }
}

/// The forward Lab tables, in the shader's word layout.
fn lab_forward_table() -> &'static [u8] {
    static TABLE: OnceLock<Vec<u8>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let lab_f_table = lab_f_fixed_table();
        let mut words: Vec<u32> = lab_f_table.iter().map(|&v| v as u32).collect();
        for (row, white) in LINEAR_RGB_TO_XYZ.iter().zip(XYZ_WHITE) {
            for &coefficient in row {
                for value in 0..=255u8 {
                    let linear = srgb_to_linear(value);
                    words.push(linear_unit_index_contribution(coefficient * linear / white) as u32);
                }
            }
        }
        let l: Vec<u8> = lab_f_table
            .iter()
            .map(|&f| round_fixed_to_u8(i64::from(116 * f - 16 * LAB_F_FIXED_SCALE) * 255, 100))
            .collect();
        pack_bytes(&l, &mut words);
        for scale in [500, 200] {
            let channel: Vec<u8> = (0..LAB_DIFF_LOOKUP_LEN)
                .map(|index| {
                    let diff = index as i32 - LAB_F_FIXED_SCALE;
                    round_fixed_to_u8(i64::from(scale * diff + 128 * LAB_F_FIXED_SCALE), 1)
                })
                .collect();
            pack_bytes(&channel, &mut words);
        }
        words_to_bytes(&words)
    })
}

/// The inverse Lab tables, in the shader's word layout.
fn lab_inverse_table() -> &'static [u8] {
    static TABLE: OnceLock<Vec<u8>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let biased = |r: i32, g: i32, b: i32, bias: (i32, i32, i32)| {
            [
                ((r - bias.0) as u16 as u32) | (((g - bias.1) as u16 as u32) << 16),
                (b - bias.2) as u16 as u32,
            ]
        };
        let mut xy = vec![[0u32; 2]; 256 * 256];
        let mut z = vec![[0u32; 2]; 256 * 256];
        for l in 0..256usize {
            let fy = (l as f32 * 100.0 / 255.0 + 16.0) / 116.0;
            let y = lab_f_inv(fy);
            for a in 0..256usize {
                let x = 0.950_47 * lab_f_inv(fy + (a as f32 - 128.0) / 500.0);
                xy[l * 256 + a] = biased(
                    linear_unit_index_contribution(3.240_454_2 * x - 1.537_138_5 * y),
                    linear_unit_index_contribution(-0.969_266 * x + 1.876_010_8 * y),
                    linear_unit_index_contribution(0.055_643_4 * x - 0.204_025_9 * y),
                    XY_BIAS,
                );
            }
            for b in 0..256usize {
                let z_value = 1.088_83 * lab_f_inv(fy - (b as f32 - 128.0) / 200.0);
                z[l * 256 + b] = biased(
                    linear_unit_index_contribution(-0.498_531_4 * z_value),
                    linear_unit_index_contribution(0.041_556 * z_value),
                    linear_unit_index_contribution(1.057_225_2 * z_value),
                    Z_BIAS,
                );
            }
        }
        let mut words: Vec<u32> = xy.iter().chain(z.iter()).flatten().copied().collect();
        let srgb: Vec<u8> = (0..UNIT_LOOKUP_LEN)
            .map(|index| linear_to_srgb(index as f32 / UNIT_LOOKUP_MAX_INDEX))
            .collect();
        pack_bytes(&srgb, &mut words);
        words_to_bytes(&words)
    })
}

const LUV_WHITE: [f32; 3] = [0.950_456, 1.0, 1.088_754];

fn white_uv() -> (f32, f32) {
    let d = LUV_WHITE[0] + 15.0 * LUV_WHITE[1] + 3.0 * LUV_WHITE[2];
    (4.0 * LUV_WHITE[0] / d, 9.0 * LUV_WHITE[1] / d)
}

fn srgb_decode(value: f32) -> f32 {
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn srgb_encode(value: f32) -> f32 {
    if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    }
}

/// The output byte of `encoded_luv_to_rgb` for a linear value in `[0, 1]`.
fn luv_output_byte(value: f32) -> u8 {
    (srgb_encode(value) * 255.0)
        .round_ties_even()
        .clamp(0.0, 255.0) as u8
}

/// The smallest f32 in `[0, 1]` whose output byte reaches `byte`, by
/// bisection in bit order; the output byte never decreases over `[0, 1]`.
fn luv_threshold(byte: u8) -> f32 {
    let (mut lo, mut hi) = (0u32, 1.0f32.to_bits());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if luv_output_byte(f32::from_bits(mid)) >= byte {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    f32::from_bits(lo)
}

/// The sRGB decode of the 256 byte values and the 256 output thresholds, as
/// bit patterns.
fn luv_table() -> &'static [u8] {
    static TABLE: OnceLock<Vec<u8>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut words: Vec<u32> = (0..=255u8)
            .map(|value| srgb_decode(f32::from(value) * (1.0 / 255.0)).to_bits())
            .collect();
        words.extend((0..=255u8).map(|byte| luv_threshold(byte).to_bits()));
        words_to_bytes(&words)
    })
}
