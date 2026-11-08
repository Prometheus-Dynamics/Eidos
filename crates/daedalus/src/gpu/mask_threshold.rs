//! `mask.threshold` on the GPU (`shaders/mask_threshold.wgsl`): eidos-mask's
//! luma thresholds over whole grey images, each the CPU op's rule exactly:
//! the fixed level, the global levels (Otsu, triangle) from a GPU
//! histogram, the clipped-window rules (adaptive mean, Bradley-Roth,
//! Sauvola, Niblack, their integral forms and the mean-Sauvola cascade), the
//! binomial (Gaussian) window in multi-word integers, and hysteresis by tile
//! propagation to a fixed point. Images are tight (stride the width); the
//! masks come back tight, 255 on and 0 off. `tests/backend_conformance.rs`
//! holds every one to the eidos-mask op, byte for byte.

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/propagate.wgsl"),
    include_str!("shaders/mask_threshold.wgsl")
);

const SRC: usize = 0;
const DST: usize = 1;
const COLS: usize = 2;
const COLSQ: usize = 3;
const HIST: usize = 4;
const LEVEL: usize = 5;
const BUF6: usize = 6;
const BUF7: usize = 7;
const STAGE: usize = 8;

const FIXED: usize = 0;
const WINDOW_COLUMNS: usize = 1;
const WINDOW_RULE: usize = 2;
const GAUSS_COLUMNS: usize = 3;
const GAUSS_ROWS: usize = 4;
const HISTOGRAM_TILES: usize = 5;
const HISTOGRAM_LEVEL: usize = 6;
const LEVEL_THRESHOLD: usize = 7;
const HYST_CLASSIFY: usize = 8;
const HYST_TILE: usize = 9;
const HYST_EMIT: usize = 10;

/// Words of the image one histogram workgroup counts.
const CHUNK_WORDS: usize = 4096;
/// The largest window radius of the Gaussian (the CPU op's range).
pub const GPU_GAUSSIAN_MAX_RADIUS: usize = 63;
/// Propagation tile side (`shaders/propagate.wgsl`).
pub(crate) const SIDE: usize = 16;
/// Propagation passes per submission.
pub(crate) const PASSES: usize = 4;

/// A window rule of [`GpuMaskThreshold::window`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowThreshold {
    /// `AdaptiveMeanThreshold` (`offset`, inverted when `inverted`).
    AdaptiveMean { offset: i16, inverted: bool },
    /// `BradleyRothThreshold`.
    BradleyRoth { sensitivity_milli: u16 },
    /// `SauvolaThreshold` and `IntegralSauvolaThreshold`.
    Sauvola { k_milli: i16 },
    /// `NiblackThreshold` and `IntegralNiblackThreshold`.
    Niblack { k_milli: i16 },
    /// `MeanSauvolaCascadeThreshold`.
    MeanSauvolaCascade {
        mean_offset: i16,
        sauvola_k_milli: i16,
        confidence_margin: u8,
    },
}

/// A global level of [`GpuMaskThreshold::global`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlobalLevel {
    Otsu,
    Triangle,
}

/// The uniform block (see the shader's `Params`).
#[derive(Default)]
struct Params {
    size: [u32; 4],
    args: [u32; 4],
    fargs: [f32; 4],
    extra: [u32; 4],
}

impl Params {
    fn new(width: usize, height: usize) -> Self {
        Self {
            size: [
                width as u32,
                height as u32,
                (width * height).div_ceil(4) as u32,
                0,
            ],
            ..Self::default()
        }
    }

    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(64);
        for v in self.size.iter().chain(&self.args) {
            out.extend(v.to_le_bytes());
        }
        for v in self.fargs {
            out.extend(v.to_le_bytes());
        }
        for v in self.extra {
            out.extend(v.to_le_bytes());
        }
        out
    }
}

fn check_len(luma: &[u8], width: usize, height: usize) -> Result<(), String> {
    if luma.len() == width * height {
        Ok(())
    } else {
        Err(format!(
            "mask threshold: luma holds {} bytes, not {width} x {height}",
            luma.len()
        ))
    }
}

/// `k_milli` as the CPU makes it: `k_milli as f32 * 0.001`.
fn k_of(k_milli: i16) -> f32 {
    k_milli as f32 * 0.001
}

/// Binomial weights of order `2 radius`, four u32 limbs each.
fn binomial_limbs(radius: usize) -> Vec<u8> {
    let mut row = vec![1u128];
    for _ in 0..radius * 2 {
        let mut next = vec![1u128; row.len() + 1];
        for k in 1..row.len() {
            next[k] = row[k - 1] + row[k];
        }
        row = next;
    }
    row.iter()
        .flat_map(|w| (0..4).flat_map(move |l| ((*w >> (32 * l)) as u32).to_le_bytes()))
        .collect()
}

fn limbs(bits: usize) -> u32 {
    bits.div_ceil(32).max(1) as u32
}

fn groups(items: usize, size: usize) -> u32 {
    items.div_ceil(size).max(1) as u32
}

/// Runs `classify` (its uniform block, entry and workgroups), then
/// propagation passes of `tile` over `tiles` tiles (pass `p`'s uniform block
/// `pass(p)`: direction `p % 2`, flags at `p * tiles`) in rounds of
/// [`PASSES`] until a round changes nothing. The passes come in even numbers,
/// so the state ends in slot 6, where it started. The kernel's slot 5 holds
/// the flags, 6 and 7 the states and 8 the uniform blocks' stage.
pub(crate) fn propagate(
    kernel: &mut ComputeKernel,
    gpu: &GpuDevice,
    classify: (Vec<u8>, usize, u32),
    tile: usize,
    tiles: usize,
    pass: impl Fn(usize) -> Vec<u8>,
) -> Result<(), String> {
    let mut blocks = vec![classify.0];
    let mut dispatches = vec![Dispatch {
        entry: classify.1,
        groups: classify.2,
    }];
    loop {
        for p in 0..PASSES {
            blocks.push(pass(p));
            dispatches.push(Dispatch {
                entry: tile,
                groups: tiles as u32,
            });
        }
        let read = kernel.run_blocks(
            gpu,
            STAGE,
            &blocks,
            &dispatches,
            &[(LEVEL, 4 * PASSES * tiles)],
        )?;
        blocks.clear();
        dispatches.clear();
        if bytes_u32(&read[0]).all(|f| f == 0) {
            return Ok(());
        }
    }
}

/// The mask thresholds with their buffers, kept across calls.
pub struct GpuMaskThreshold {
    kernel: ComputeKernel,
}

impl GpuMaskThreshold {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.mask.threshold",
                SOURCE,
                &[
                    ("fixed_threshold", &[SRC, DST]),
                    ("window_columns", &[SRC, COLS, COLSQ]),
                    ("window_rule", &[SRC, DST, COLS, COLSQ]),
                    ("gauss_columns", &[SRC, BUF6, BUF7]),
                    ("gauss_rows", &[SRC, DST, BUF6, BUF7]),
                    ("histogram_tiles", &[SRC, HIST]),
                    ("histogram_level", &[HIST, LEVEL]),
                    ("level_threshold", &[SRC, DST, LEVEL]),
                    ("hyst_classify", &[SRC, BUF6]),
                    ("propagate_tile", &[LEVEL, BUF6, BUF7]),
                    ("hyst_emit", &[DST, BUF6, BUF7]),
                ],
                64,
                9,
            )?,
        })
    }

    /// Uploads `luma` and sizes the output.
    fn prepare(&mut self, gpu: &GpuDevice, luma: &[u8]) -> Result<(), String> {
        self.kernel.write(gpu, SRC, luma)?;
        self.kernel
            .reserve(gpu, DST, luma.len().next_multiple_of(4) as u64)
    }

    fn finish(read: Vec<Vec<u8>>, len: usize) -> Vec<u8> {
        let mut bytes = read.into_iter().next().unwrap_or_default();
        bytes.truncate(len);
        bytes
    }

    /// `ThresholdLuma`: 255 where the luma is at least `level`.
    pub fn fixed(
        &mut self,
        gpu: &GpuDevice,
        level: u8,
        width: usize,
        height: usize,
        luma: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len(luma, width, height)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        self.prepare(gpu, luma)?;
        let mut params = Params::new(width, height);
        params.args[1] = u32::from(level);
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[Dispatch {
                entry: FIXED,
                groups: groups(n.div_ceil(4), 64),
            }],
            &[(DST, n)],
        )?;
        Ok(Self::finish(read, n))
    }

    /// A clipped-window rule over windows of `radius` (side `2 radius +
    /// 1`): the window sums and sums of squares in two passes, then the
    /// rule per pixel.
    pub fn window(
        &mut self,
        gpu: &GpuDevice,
        rule: WindowThreshold,
        radius: usize,
        width: usize,
        height: usize,
        luma: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len(luma, width, height)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if radius > 255 {
            return Err("mask threshold: window radius above 255".into());
        }
        self.prepare(gpu, luma)?;
        self.kernel.reserve(gpu, COLS, 4 * n as u64)?;
        self.kernel.reserve(gpu, COLSQ, 8 * n as u64)?;
        let mut params = Params::new(width, height);
        params.args[0] = radius as u32;
        match rule {
            WindowThreshold::AdaptiveMean { offset, inverted } => {
                params.size[3] = 0;
                params.args[1] = i32::from(offset) as u32;
                params.args[3] = u32::from(inverted);
            }
            WindowThreshold::BradleyRoth { sensitivity_milli } => {
                if sensitivity_milli > 1000 {
                    return Err("mask threshold: Bradley-Roth sensitivity above 1000".into());
                }
                params.size[3] = 1;
                params.args[2] = u32::from(1000 - sensitivity_milli);
            }
            WindowThreshold::Sauvola { k_milli } => {
                params.size[3] = 2;
                params.fargs[0] = k_of(k_milli);
            }
            WindowThreshold::Niblack { k_milli } => {
                params.size[3] = 3;
                params.fargs[0] = k_of(k_milli);
            }
            WindowThreshold::MeanSauvolaCascade {
                mean_offset,
                sauvola_k_milli,
                confidence_margin,
            } => {
                params.size[3] = 4;
                params.args[1] = i32::from(mean_offset) as u32;
                params.args[2] = u32::from(confidence_margin);
                params.fargs[0] = k_of(sauvola_k_milli);
            }
        }
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[
                Dispatch {
                    entry: WINDOW_COLUMNS,
                    groups: groups(n, 64),
                },
                Dispatch {
                    entry: WINDOW_RULE,
                    groups: groups(n.div_ceil(4), 64),
                },
            ],
            &[(DST, n)],
        )?;
        Ok(Self::finish(read, n))
    }

    /// `AdaptiveGaussianThreshold`: the binomial window of order `2
    /// radius`, its sums exact in multi-word integers.
    pub fn gaussian(
        &mut self,
        gpu: &GpuDevice,
        radius: usize,
        offset: i16,
        width: usize,
        height: usize,
        luma: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len(luma, width, height)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if radius > GPU_GAUSSIAN_MAX_RADIUS {
            return Err("mask threshold: Gaussian radius above 63".into());
        }
        self.prepare(gpu, luma)?;
        // A weight is under 2^(2r), a column sum under 255 * 2^(2r) and a
        // window value (sum, count times the luma) under 2^(4r + 9).
        let wl = limbs(2 * radius + 1);
        let cl = limbs(2 * radius + 9);
        let rl = limbs(4 * radius + 10);
        self.kernel.write(gpu, BUF7, &binomial_limbs(radius))?;
        self.kernel
            .reserve(gpu, BUF6, 4 * u64::from(cl) * n as u64)?;
        let mut params = Params::new(width, height);
        params.args[0] = radius as u32;
        params.args[1] = i32::from(offset) as u32;
        params.extra = [wl, cl, rl, 0];
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[
                Dispatch {
                    entry: GAUSS_COLUMNS,
                    groups: groups(n, 64),
                },
                Dispatch {
                    entry: GAUSS_ROWS,
                    groups: groups(n.div_ceil(4), 64),
                },
            ],
            &[(DST, n)],
        )?;
        Ok(Self::finish(read, n))
    }

    /// `OtsuThreshold` or `TriangleThreshold`: the histogram, the level
    /// (soft f64, as the CPU's), and 255 where the luma is at least it.
    /// Returns the level and the mask.
    pub fn global(
        &mut self,
        gpu: &GpuDevice,
        level: GlobalLevel,
        width: usize,
        height: usize,
        luma: &[u8],
    ) -> Result<(u8, Vec<u8>), String> {
        check_len(luma, width, height)?;
        let n = width * height;
        if n == 0 {
            return Ok((0, Vec::new()));
        }
        self.prepare(gpu, luma)?;
        let words = n.div_ceil(4);
        let chunks = words.div_ceil(CHUNK_WORDS);
        self.kernel
            .reserve(gpu, HIST, 4 * 256 * (chunks as u64 + 1))?;
        self.kernel.reserve(gpu, LEVEL, 16)?;
        let mut params = Params::new(width, height);
        params.size[3] = match level {
            GlobalLevel::Otsu => 0,
            GlobalLevel::Triangle => 1,
        };
        params.extra[0] = chunks as u32;
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[
                Dispatch {
                    entry: HISTOGRAM_TILES,
                    groups: chunks as u32,
                },
                Dispatch {
                    entry: HISTOGRAM_LEVEL,
                    groups: 1,
                },
                Dispatch {
                    entry: LEVEL_THRESHOLD,
                    groups: groups(words, 64),
                },
            ],
            &[(DST, n), (LEVEL, 4)],
        )?;
        let level = bytes_u32(&read[1]).next().unwrap_or(0) as u8;
        Ok((level, Self::finish(read, n)))
    }

    /// `HysteresisThreshold`: strong pixels (at least the larger level) and
    /// the weak ones (at least the smaller) 8-connected to them.
    pub fn hysteresis(
        &mut self,
        gpu: &GpuDevice,
        low: u8,
        high: u8,
        width: usize,
        height: usize,
        luma: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len(luma, width, height)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        self.prepare(gpu, luma)?;
        let tiles = width.div_ceil(SIDE) * height.div_ceil(SIDE);
        self.kernel.reserve(gpu, BUF6, 4 * n as u64)?;
        self.kernel.reserve(gpu, BUF7, 4 * n as u64)?;
        self.kernel
            .reserve(gpu, LEVEL, (4 * PASSES * tiles) as u64)?;
        let mut base = Params::new(width, height);
        base.args[1] = u32::from(low.min(high));
        base.args[2] = u32::from(low.max(high));
        let pass = |p: usize| {
            let mut params = Params::new(width, height);
            params.args = base.args;
            params.extra[0] = (p % 2) as u32;
            params.extra[1] = (p * tiles) as u32;
            params.extra[2] = 8;
            params.bytes()
        };
        propagate(
            &mut self.kernel,
            gpu,
            (base.bytes(), HYST_CLASSIFY, groups(n, 64)),
            HYST_TILE,
            tiles,
            pass,
        )?;
        let read = self.kernel.run(
            gpu,
            &base.bytes(),
            &[Dispatch {
                entry: HYST_EMIT,
                groups: groups(n.div_ceil(4), 64),
            }],
            &[(DST, n)],
        )?;
        Ok(Self::finish(read, n))
    }
}
