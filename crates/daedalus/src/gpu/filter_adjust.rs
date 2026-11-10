//! `filter.adjustments` on the GPU (`shaders/filter_adjust.wgsl`,
//! `filter_sharpen.wgsl`, `filter_window_norm.wgsl`): the lookup tables, the
//! global folds (`equalize_histogram`, `min_max_normalize`), the tile maps
//! (CLAHE, percentile stretch, gain map, mean/stddev normalization),
//! sharpening and the local mean/stddev windows.
//!
//! Tables the CPU derives from its configuration alone are computed on the
//! host the way the CPU computes them; every fold over pixels runs on the
//! GPU in passes that stay within a cell or a tile, and each result is the
//! CPU's own exact f32, f64 and integer arithmetic.
//! `tests/backend_conformance.rs` holds every op to the eidos-filter op,
//! byte for byte; written, untested on board.

use eidos_filter::{
    BorderMode, ClaheConfig, ContrastStretchConfig, GammaConfig, HighBoostConfig,
    IntegralMeanStddevNormalizeConfig, LogIntensityConfig, LogIntensityCorrection,
    RowRingMeanStddevNormalizeConfig, TileMeanGainMapConfig, TileMeanStddevNormalizeConfig,
    TilePercentileContrastConfig, UnsharpMaskConfig,
};
use eidos_frame::LumaSourceKind;

use super::filter_blur::{
    GAUSSIAN_MAX_RADIUS, GAUSSIAN_U32_MAX_RADIUS, binomial_limbs, binomial_taps,
};
use super::filter_common::{LUMA, PARAMS_LEN, Params, SRC, groups, upload_luma};
use super::kernel::{ComputeKernel, Dispatch};
use super::{GpuDevice, LumaImage};

const TILE_SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/luma_source.wgsl"),
    include_str!("shaders/filter_adjust.wgsl")
);

const SHARPEN_SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/luma_source.wgsl"),
    include_str!("shaders/filter_blur.wgsl"),
    include_str!("shaders/filter_sharpen.wgsl")
);

const WINDOW_SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/luma_source.wgsl"),
    include_str!("shaders/filter_window_norm.wgsl")
);

const DST: usize = 2;
const CELLS: usize = 3;
const TABLES: usize = 4;

const DECODE: usize = 0;
const CELL_HISTOGRAM: usize = 1;
const CELL_SUMS: usize = 2;
const CELL_MINMAX: usize = 3;
const TILE_DIRECT: usize = 4;
const TILE_MERGED: usize = 5;
const APPLY_TABLE: usize = 6;

const MODE_EQUALIZE: u32 = 0;
const MODE_CLAHE: u32 = 1;
const MODE_CLAHE_64: u32 = 2;
const MODE_PERCENTILE: u32 = 3;
const MODE_GAIN: u32 = 4;
const MODE_STDDEV_F32: u32 = 5;
const MODE_STDDEV_Q16: u32 = 6;
const MODE_MINMAX: u32 = 7;

/// Each cell's side: a fold over a larger tile adds its cells' reductions.
const CELL_SIDE: usize = 64;
const CELL_PIXELS: usize = CELL_SIDE * CELL_SIDE;

/// The words one cell's reduction takes, for a mode.
fn cell_words(mode: u32) -> usize {
    match mode {
        MODE_MINMAX => 1,
        MODE_GAIN | MODE_STDDEV_F32 | MODE_STDDEV_Q16 => 2,
        _ => 128,
    }
}

fn cell_entry(mode: u32) -> usize {
    match mode {
        MODE_MINMAX => CELL_MINMAX,
        MODE_GAIN | MODE_STDDEV_F32 | MODE_STDDEV_Q16 => CELL_SUMS,
        _ => CELL_HISTOGRAM,
    }
}

/// The CPU's in-place ops take a luma plane; anything else is refused the
/// way they refuse it.
fn require_luma(src: LumaImage<'_>) -> Result<(), String> {
    if src.kind == LumaSourceKind::Native {
        Ok(())
    } else {
        Err("adjustments: the frame must be a luma plane".to_string())
    }
}

/// The lookup tables, global folds and tile maps with their buffers, kept
/// across calls.
pub struct GpuAdjustments {
    kernel: ComputeKernel,
}

impl GpuAdjustments {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.filter.adjustments",
                TILE_SOURCE,
                &[
                    ("decode_luma", &[SRC, LUMA]),
                    ("cell_histogram", &[LUMA, CELLS]),
                    ("cell_sums", &[LUMA, CELLS]),
                    ("cell_minmax", &[LUMA, CELLS]),
                    ("tile_direct", &[LUMA, TABLES]),
                    ("tile_merged", &[CELLS, TABLES]),
                    ("apply_table", &[LUMA, DST, TABLES]),
                ],
                PARAMS_LEN,
                5,
            )?,
        })
    }

    /// Runs a tile fold of `mode` over `src`, then maps each pixel through
    /// its tile's table. Returns the output and the first bytes of the
    /// tables slot.
    #[allow(clippy::too_many_arguments)]
    fn run_tiles(
        &mut self,
        gpu: &GpuDevice,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
        mode: u32,
        tile: (u32, u32),
        op: [u32; 4],
    ) -> Result<(Vec<u8>, Vec<u8>), String> {
        require_luma(src)?;
        let n = width * height;
        if n == 0 {
            return Ok((Vec::new(), Vec::new()));
        }
        let tile_width = (tile.0.max(1) as usize).min(width);
        let tile_height = (tile.1.max(1) as usize).min(height);
        let tiles_x = width.div_ceil(tile_width);
        let tiles_y = height.div_ceil(tile_height);
        let tiles = tiles_x * tiles_y;
        let sub_x = tile_width.div_ceil(CELL_SIDE);
        let sub_y = tile_height.div_ceil(CELL_SIDE);
        let mut params = Params::new(width, height, BorderMode::Clamp);
        params.border = op;
        params.args = [
            tile_width as u32,
            tile_height as u32,
            tiles_x as u32,
            tiles_y as u32,
        ];
        params.extra = [sub_x as u32, sub_y as u32, mode, 0];
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        let words = n.div_ceil(4);
        self.kernel.reserve(gpu, LUMA, 4 * words as u64)?;
        self.kernel.reserve(gpu, DST, 4 * words as u64)?;
        self.kernel
            .reserve(gpu, TABLES, 4 * (64 * tiles as u64 + 1))?;
        let mut dispatches = vec![Dispatch {
            entry: DECODE,
            groups: groups(words, 64),
        }];
        if tile_width * tile_height <= CELL_PIXELS {
            dispatches.push(Dispatch {
                entry: TILE_DIRECT,
                groups: groups(tiles, 64),
            });
        } else {
            let cells = tiles_x * sub_x * tiles_y * sub_y;
            self.kernel
                .reserve(gpu, CELLS, 4 * (cells * cell_words(mode)) as u64)?;
            dispatches.push(Dispatch {
                entry: cell_entry(mode),
                groups: groups(cells, 64),
            });
            dispatches.push(Dispatch {
                entry: TILE_MERGED,
                groups: groups(tiles, 64),
            });
        }
        dispatches.push(Dispatch {
            entry: APPLY_TABLE,
            groups: groups(words, 64),
        });
        let reads: &[(usize, usize)] = if mode == MODE_MINMAX {
            &[(DST, n), (TABLES, 260)]
        } else {
            &[(DST, n)]
        };
        let mut read = self
            .kernel
            .run(gpu, &params.bytes(), &dispatches, reads)?
            .into_iter();
        let dst = read.next().unwrap_or_default();
        Ok((dst, read.next().unwrap_or_default()))
    }

    /// Maps every pixel through a table the CPU derives from its config.
    fn run_table(
        &mut self,
        gpu: &GpuDevice,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
        table: &[u8; 256],
    ) -> Result<Vec<u8>, String> {
        require_luma(src)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        let mut params = Params::new(width, height, BorderMode::Clamp);
        params.args = [width as u32, height as u32, 1, 1];
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        self.kernel.write(gpu, TABLES, table)?;
        let words = n.div_ceil(4);
        self.kernel.reserve(gpu, LUMA, 4 * words as u64)?;
        self.kernel.reserve(gpu, DST, 4 * words as u64)?;
        let dispatches = [
            Dispatch {
                entry: DECODE,
                groups: groups(words, 64),
            },
            Dispatch {
                entry: APPLY_TABLE,
                groups: groups(words, 64),
            },
        ];
        let read = self
            .kernel
            .run(gpu, &params.bytes(), &dispatches, &[(DST, n)])?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// `ApplyLut::apply`.
    pub fn apply_lut(
        &mut self,
        gpu: &GpuDevice,
        table: &[u8; 256],
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        self.run_table(gpu, src, width, height, table)
    }

    /// `GammaCorrection::apply`.
    pub fn gamma_correction(
        &mut self,
        gpu: &GpuDevice,
        config: GammaConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let gamma = config.gamma.max(0.001);
        let inv = 1.0 / gamma;
        let mut table = [0u8; 256];
        for (i, value) in table.iter_mut().enumerate() {
            *value = (((i as f32 / 255.0).powf(inv) * 255.0).round()).clamp(0.0, 255.0) as u8;
        }
        self.run_table(gpu, src, width, height, &table)
    }

    /// `LogIntensityCorrection::apply`.
    pub fn log_intensity_correction(
        &mut self,
        gpu: &GpuDevice,
        config: LogIntensityConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let table = *LogIntensityCorrection::new(config).table();
        self.run_table(gpu, src, width, height, &table)
    }

    /// `ContrastStretch::apply`. `Err` when `low >= high`, as on the CPU.
    pub fn contrast_stretch(
        &mut self,
        gpu: &GpuDevice,
        config: ContrastStretchConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        require_luma(src)?;
        if config.low >= config.high {
            return Err("contrast stretch low must be less than high".to_string());
        }
        let low = i32::from(config.low);
        let range = i32::from(config.high) - low;
        let mut table = [0u8; 256];
        for (input, value) in table.iter_mut().enumerate() {
            let scaled = ((input as i32 - low) * 255 + range / 2) / range;
            *value = scaled.clamp(0, 255) as u8;
        }
        self.run_table(gpu, src, width, height, &table)
    }

    /// `MinMaxNormalize::apply`: the normalized bytes and the (min, max) it
    /// returns.
    pub fn min_max_normalize(
        &mut self,
        gpu: &GpuDevice,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<(Vec<u8>, (u8, u8)), String> {
        let (dst, tables) = self.run_tiles(
            gpu,
            src,
            width,
            height,
            MODE_MINMAX,
            (width as u32, height as u32),
            [0; 4],
        )?;
        let range = match tables.get(256..258) {
            Some(bytes) => (bytes[0], bytes[1]),
            None => (u8::MAX, u8::MIN),
        };
        Ok((dst, range))
    }

    /// `EqualizeHistogram::apply`.
    pub fn equalize_histogram(
        &mut self,
        gpu: &GpuDevice,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        self.run_tiles(
            gpu,
            src,
            width,
            height,
            MODE_EQUALIZE,
            (width as u32, height as u32),
            [0; 4],
        )
        .map(|(dst, _)| dst)
    }

    /// `Clahe::apply`.
    pub fn clahe(
        &mut self,
        gpu: &GpuDevice,
        config: ClaheConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        self.run_tiles(
            gpu,
            src,
            width,
            height,
            MODE_CLAHE,
            (config.tile_width, config.tile_height),
            [config.clip_limit, 0, 0, 0],
        )
        .map(|(dst, _)| dst)
    }

    /// `Clahe64::apply`.
    pub fn clahe_64bin(
        &mut self,
        gpu: &GpuDevice,
        config: ClaheConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        self.run_tiles(
            gpu,
            src,
            width,
            height,
            MODE_CLAHE_64,
            (config.tile_width, config.tile_height),
            [config.clip_limit, 0, 0, 0],
        )
        .map(|(dst, _)| dst)
    }

    /// `TilePercentileContrastStretch::apply`. `Err` unless
    /// `low < high <= 1000`, as on the CPU.
    pub fn tile_percentile_contrast_stretch(
        &mut self,
        gpu: &GpuDevice,
        config: TilePercentileContrastConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        if config.low_percentile_milli >= config.high_percentile_milli
            || config.high_percentile_milli > 1000
        {
            return Err("tile percentile: percentiles must satisfy low < high <= 1000".to_string());
        }
        self.run_tiles(
            gpu,
            src,
            width,
            height,
            MODE_PERCENTILE,
            (config.tile_width, config.tile_height),
            [
                u32::from(config.low_percentile_milli),
                u32::from(config.high_percentile_milli),
                0,
                0,
            ],
        )
        .map(|(dst, _)| dst)
    }

    /// `TileMeanGainMapCorrection::apply`. `Err` for a zero minimum mean or
    /// maximum gain, as on the CPU.
    pub fn tile_mean_gain_map_correction(
        &mut self,
        gpu: &GpuDevice,
        config: TileMeanGainMapConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        if config.min_mean == 0 || config.max_gain_milli == 0 {
            return Err("gain map: min mean and max gain must be non-zero".to_string());
        }
        self.run_tiles(
            gpu,
            src,
            width,
            height,
            MODE_GAIN,
            (config.tile_width, config.tile_height),
            [
                u32::from(config.target_mean),
                u32::from(config.min_mean),
                u32::from(config.max_gain_milli),
                0,
            ],
        )
        .map(|(dst, _)| dst)
    }

    /// `TileMeanStddevNormalize::apply`.
    pub fn tile_mean_stddev_normalize(
        &mut self,
        gpu: &GpuDevice,
        config: TileMeanStddevNormalizeConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        self.mean_stddev(gpu, MODE_STDDEV_F32, config, src, width, height)
    }

    /// `TileMeanStddevFixedPointNormalize::apply`.
    pub fn tile_mean_stddev_fixed_point_normalize(
        &mut self,
        gpu: &GpuDevice,
        config: TileMeanStddevNormalizeConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        self.mean_stddev(gpu, MODE_STDDEV_Q16, config, src, width, height)
    }

    fn mean_stddev(
        &mut self,
        gpu: &GpuDevice,
        mode: u32,
        config: TileMeanStddevNormalizeConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        if config.target_stddev == 0 || config.min_stddev == 0 {
            return Err("tile mean/stddev: stddev values must be non-zero".to_string());
        }
        self.run_tiles(
            gpu,
            src,
            width,
            height,
            mode,
            (config.tile_width, config.tile_height),
            [
                u32::from(config.target_mean),
                u32::from(config.target_stddev),
                u32::from(config.min_stddev),
                0,
            ],
        )
        .map(|(dst, _)| dst)
    }
}

const SHARP_DST: usize = 2;
const SUMS: usize = 3;
const WEIGHTS: usize = 4;
const SHARPENED: usize = 7;
const BLEND: usize = 8;

const SHARP_DECODE: usize = 0;
const BLUR_H: usize = 1;
const BLUR_V: usize = 2;
const SHARPEN_BLEND: usize = 3;
const GAUSS_H: usize = 4;
const GAUSS_V: usize = 5;

/// The two sharpening ops: their kernel and blend table, kept across calls.
pub struct GpuSharpen {
    kernel: ComputeKernel,
    /// The op and factor bits the uploaded blend table holds.
    blend_key: Option<(bool, u32)>,
}

impl GpuSharpen {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.filter.sharpen",
                SHARPEN_SOURCE,
                &[
                    ("decode_luma", &[SRC, LUMA]),
                    ("blur_horizontal", &[LUMA, SUMS, WEIGHTS]),
                    ("blur_vertical", &[SHARP_DST, SUMS, WEIGHTS]),
                    ("sharpen_blend", &[LUMA, SHARP_DST, SHARPENED, BLEND]),
                    ("gauss_horizontal", &[LUMA, SUMS, WEIGHTS]),
                    ("gauss_vertical", &[SHARP_DST, SUMS, WEIGHTS]),
                ],
                PARAMS_LEN,
                9,
            )?,
            blend_key: None,
        })
    }

    /// `UnsharpMask::apply`.
    pub fn unsharp_mask(
        &mut self,
        gpu: &GpuDevice,
        config: UnsharpMaskConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let amount = config.amount.max(0.0);
        self.set_blend(gpu, (false, amount.to_bits()), |original, blurred| {
            original + (original - blurred) * amount
        })?;
        self.run(gpu, config.radius, config.border, src, width, height)
    }

    /// `HighBoostSharpen::apply`. `Err` for a boost that is not finite or
    /// below 1, as on the CPU.
    pub fn high_boost(
        &mut self,
        gpu: &GpuDevice,
        config: HighBoostConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        if !config.boost.is_finite() || config.boost < 1.0 {
            return Err("high-boost factor must be finite and at least 1.0".to_string());
        }
        let boost = config.boost;
        let blur_weight = boost - 1.0;
        self.set_blend(gpu, (true, boost.to_bits()), |original, blurred| {
            original * boost - blurred * blur_weight
        })?;
        self.run(gpu, config.radius, config.border, src, width, height)
    }

    /// Builds the CPU's blend table for `key`, unless it is already there.
    fn set_blend(
        &mut self,
        gpu: &GpuDevice,
        key: (bool, u32),
        blend: impl Fn(f32, f32) -> f32,
    ) -> Result<(), String> {
        if self.blend_key == Some(key) {
            return Ok(());
        }
        let mut table = vec![0u8; 256 * 256];
        for original in 0..=255usize {
            for blurred in 0..=255usize {
                table[(original << 8) | blurred] = blend(original as f32, blurred as f32)
                    .round_ties_even()
                    .clamp(0.0, 255.0) as u8;
            }
        }
        self.kernel.write(gpu, BLEND, &table)?;
        self.blend_key = Some(key);
        Ok(())
    }

    fn run(
        &mut self,
        gpu: &GpuDevice,
        radius: u32,
        border: BorderMode,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        require_luma(src)?;
        if radius > GAUSSIAN_MAX_RADIUS {
            return Err("sharpen: radius is above 63".to_string());
        }
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if border == BorderMode::Skip && radius > 0 {
            return Err("sharpen: sample skipped by border policy".to_string());
        }
        let mut params = Params::new(width, height, border);
        params.args[0] = radius;
        // Past radius 6 the CPU blurs with the Gaussian's exact route: the
        // multi-word kernels of filter_blur.wgsl. Up to 6 the u32 passes are
        // exact.
        let exact = radius > GAUSSIAN_U32_MAX_RADIUS;
        let sums_words = if exact {
            let r = radius as usize;
            let limbs = |bits: usize| bits.div_ceil(32) as u32;
            let (hl, vl) = (limbs(2 * r + 8), limbs(4 * r + 9));
            params.extra[2] = hl;
            params.extra[3] = vl;
            upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
            self.kernel.write(gpu, WEIGHTS, &binomial_limbs(r))?;
            u64::from(hl)
        } else {
            let taps = binomial_taps(radius as usize);
            let kernel_sum = taps.iter().sum::<u32>().max(1);
            let fill = match border {
                BorderMode::Constant(value) => u32::from(value),
                _ => 0,
            };
            params.extra[0] = fill * kernel_sum;
            params.extra[1] = kernel_sum * kernel_sum;
            upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
            let bytes: Vec<u8> = taps.iter().flat_map(|v| v.to_le_bytes()).collect();
            self.kernel.write(gpu, WEIGHTS, &bytes)?;
            1
        };
        let words = n.div_ceil(4);
        self.kernel.reserve(gpu, LUMA, 4 * words as u64)?;
        self.kernel.reserve(gpu, SHARP_DST, 4 * words as u64)?;
        self.kernel.reserve(gpu, SUMS, 4 * sums_words * n as u64)?;
        self.kernel.reserve(gpu, SHARPENED, 4 * words as u64)?;
        let (blur_h, blur_v) = if exact {
            (GAUSS_H, GAUSS_V)
        } else {
            (BLUR_H, BLUR_V)
        };
        let dispatches = [
            (SHARP_DECODE, groups(words, 64)),
            (blur_h, groups(n, 64)),
            (blur_v, groups(words, 64)),
            (SHARPEN_BLEND, groups(words, 64)),
        ]
        .map(|(entry, groups)| Dispatch { entry, groups });
        let read = self
            .kernel
            .run(gpu, &params.bytes(), &dispatches, &[(SHARPENED, n)])?;
        Ok(read.into_iter().next().unwrap_or_default())
    }
}

const WINDOW_DST: usize = 2;
const INTEGRAL: usize = 3;
const SQUARES: usize = 4;
const INTEGRAL_HI: usize = 5;
const SQUARES_HI: usize = 6;

const WINDOW_DECODE: usize = 0;
const INTEGRAL_ROWS: usize = 1;
const INTEGRAL_COLUMNS: usize = 2;
const NORMALIZE: usize = 3;

/// The mean/stddev window normalizers with their buffers, kept across calls.
pub struct GpuWindowNormalize {
    kernel: ComputeKernel,
}

impl GpuWindowNormalize {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.filter.window_normalize",
                WINDOW_SOURCE,
                &[
                    ("decode_luma", &[SRC, LUMA]),
                    (
                        "integral_rows",
                        &[LUMA, INTEGRAL, SQUARES, INTEGRAL_HI, SQUARES_HI],
                    ),
                    (
                        "integral_columns",
                        &[INTEGRAL, SQUARES, INTEGRAL_HI, SQUARES_HI],
                    ),
                    (
                        "normalize_window",
                        &[LUMA, WINDOW_DST, INTEGRAL, SQUARES, INTEGRAL_HI, SQUARES_HI],
                    ),
                ],
                PARAMS_LEN,
                7,
            )?,
        })
    }

    /// `IntegralMeanStddevNormalize::apply`. `Err` for a zero stddev, as on
    /// the CPU.
    pub fn integral_mean_stddev_normalize(
        &mut self,
        gpu: &GpuDevice,
        config: IntegralMeanStddevNormalizeConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        require_luma(src)?;
        if config.target_stddev == 0 || config.min_stddev == 0 {
            return Err("integral mean/stddev: stddev values must be non-zero".to_string());
        }
        // A wrapping u32 integral holds every window's sum while no window
        // sums past u32; past that the integral is u64, as on the CPU.
        let side = config.radius.saturating_mul(2).saturating_add(1) as u64;
        let wide = side.min(width.max(1) as u64) * side.min(height.max(1) as u64) * 255
            > u64::from(u32::MAX);
        self.run(
            gpu,
            config.radius,
            (config.target_mean, config.target_stddev, config.min_stddev),
            src,
            width,
            height,
            wide,
        )
    }

    /// `RowRingMeanStddevNormalize::apply`: any luma layout. `Err` for a
    /// zero stddev, as on the CPU, and when a window could sum past u32.
    pub fn row_ring_mean_stddev_normalize(
        &mut self,
        gpu: &GpuDevice,
        config: RowRingMeanStddevNormalizeConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        if config.target_stddev == 0 || config.min_stddev == 0 {
            return Err("row-ring mean/stddev: stddev values must be non-zero".to_string());
        }
        let side = config.radius.saturating_mul(2).saturating_add(1) as u64;
        if side.min(width as u64) * side.min(height as u64) * 255 > u64::from(u32::MAX) {
            return Err("row-ring mean/stddev: a window can sum past u32".to_string());
        }
        self.run(
            gpu,
            config.radius,
            (config.target_mean, config.target_stddev, config.min_stddev),
            src,
            width,
            height,
            false,
        )
    }

    /// `wide`: the integral in u64, for windows that can sum past u32.
    #[allow(clippy::too_many_arguments)]
    fn run(
        &mut self,
        gpu: &GpuDevice,
        radius: usize,
        (goal_mean, goal_stddev, min_stddev): (u8, u8, u8),
        src: LumaImage<'_>,
        width: usize,
        height: usize,
        wide: bool,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        let mut params = Params::new(width, height, BorderMode::Clamp);
        params.extra[0] = u32::from(wide);
        params.args = [
            radius.min(width.max(height)) as u32,
            u32::from(goal_mean),
            u32::from(goal_stddev),
            u32::from(min_stddev),
        ];
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        let words = n.div_ceil(4);
        let entries = ((width + 1) * (height + 1)) as u64;
        self.kernel.reserve(gpu, LUMA, 4 * words as u64)?;
        self.kernel.reserve(gpu, WINDOW_DST, 4 * words as u64)?;
        self.kernel.reserve(gpu, INTEGRAL, 4 * entries)?;
        if wide {
            self.kernel.reserve(gpu, INTEGRAL_HI, 4 * entries)?;
        }
        self.kernel.reserve(gpu, SQUARES, 4 * entries)?;
        self.kernel.reserve(gpu, SQUARES_HI, 4 * entries)?;
        let dispatches = [
            (WINDOW_DECODE, groups(words, 64)),
            (INTEGRAL_ROWS, groups(height, 64)),
            (INTEGRAL_COLUMNS, groups(width, 64)),
            (NORMALIZE, groups(words, 64)),
        ]
        .map(|(entry, groups)| Dispatch { entry, groups });
        let read = self
            .kernel
            .run(gpu, &params.bytes(), &dispatches, &[(WINDOW_DST, n)])?;
        Ok(read.into_iter().next().unwrap_or_default())
    }
}
