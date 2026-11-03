//! `motion.sparse_lucas_kanade` and its driver on the GPU
//! (`shaders/lucas_kanade.wgsl`): [`GpuSparseLucasKanade`] tracks points as
//! eidos-motion's [`SparseLucasKanade`](eidos_motion::SparseLucasKanade)
//! does (OpenCV `calcOpticalFlowPyrLK`). Both pyramids are 2x2 area
//! reductions built on the device, then a workgroup tracks a point coarse
//! to fine. The windows and their sums are the CPU's integers exactly; the
//! 2x2 solve, the eigenvalue test and the error division are `f32`
//! arithmetic a driver may contract, so `tests/backend_conformance.rs` holds
//! the tracks to the CPU's within a small fraction of a pixel, a point at a
//! stopping or texture limit allowed to land a step apart.

use eidos_frame::BorrowedLuma;
use eidos_motion::{
    FlowVector, MotionPoint, SparseFlowObservation, SparseFlowStatus, SparseLucasKanadeConfig,
};

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32, f32_bytes};

const SOURCE: &str = include_str!("shaders/lucas_kanade.wgsl");

/// The largest window radius of [`GpuSparseLucasKanade`] (a window lives in
/// workgroup memory).
pub const GPU_LK_MAX_RADIUS: u32 = 15;

/// The most levels a call tracks on, as the CPU's.
const MAX_LEVELS: usize = 16;

const PYRAMID: usize = 0;
const LEVELS: usize = 1;
const POINTS: usize = 2;
const RESULTS: usize = 3;
const STAGE: usize = 4;

/// The tracking kernels with their buffers.
pub struct GpuSparseLucasKanade {
    kernel: ComputeKernel,
    pyramid: Vec<u8>,
}

/// The levels a call tracks on, as the CPU's `pyramid_level_count`: levels
/// whose side would be smaller than the window are dropped.
fn level_count(config: SparseLucasKanadeConfig, width: usize, height: usize) -> usize {
    let window = 2 * config.window_radius as usize + 1;
    let mut levels = 1;
    let (mut w, mut h) = (width / 2, height / 2);
    while levels < (config.pyramid_levels as usize).min(MAX_LEVELS) && w >= window && h >= window {
        levels += 1;
        w /= 2;
        h /= 2;
    }
    levels
}

fn validate(config: SparseLucasKanadeConfig) -> Result<(), String> {
    if config.window_radius == 0 {
        return Err("sparse Lucas-Kanade window radius must be greater than zero".into());
    }
    if config.window_radius > GPU_LK_MAX_RADIUS {
        return Err(format!(
            "sparse Lucas-Kanade window radius above {GPU_LK_MAX_RADIUS}"
        ));
    }
    if config.pyramid_levels == 0 {
        return Err("sparse Lucas-Kanade pyramid levels must be greater than zero".into());
    }
    if config.max_iterations == 0 {
        return Err("sparse Lucas-Kanade max iterations must be greater than zero".into());
    }
    if !config.epsilon.is_finite() || config.epsilon <= 0.0 {
        return Err("sparse Lucas-Kanade epsilon must be finite and positive".into());
    }
    if !config.min_eigenvalue.is_finite() || config.min_eigenvalue < 0.0 {
        return Err(
            "sparse Lucas-Kanade minimum eigenvalue must be finite and non-negative".into(),
        );
    }
    Ok(())
}

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

impl GpuSparseLucasKanade {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.motion.sparse_lucas_kanade",
                SOURCE,
                &[
                    ("lk_reduce", &[PYRAMID]),
                    ("lk_track", &[PYRAMID, LEVELS, POINTS, RESULTS]),
                ],
                48,
                5,
            )?,
            pyramid: Vec::new(),
        })
    }

    /// Tracks `points` from `prev` into `current`, replacing `out` with one
    /// observation per point, as
    /// [`SparseLucasKanade::track_into`](eidos_motion::SparseLucasKanade::track_into)
    /// with `config` (whose luma policy does not apply: the images are luma).
    pub fn track(
        &mut self,
        gpu: &GpuDevice,
        prev: BorrowedLuma<'_>,
        current: BorrowedLuma<'_>,
        config: SparseLucasKanadeConfig,
        points: &[MotionPoint],
        out: &mut Vec<SparseFlowObservation>,
    ) -> Result<(), String> {
        self.run(gpu, prev, current, config, points, None, out)
    }

    /// [`track`](Self::track) starting each point from its guess in the
    /// current image, refined on the `guess_levels` finest levels (0: every
    /// level), as
    /// [`SparseLucasKanade::track_from_guesses_into`](eidos_motion::SparseLucasKanade::track_from_guesses_into)
    /// after [`set_guess_levels`](eidos_motion::SparseLucasKanade::set_guess_levels).
    #[allow(clippy::too_many_arguments)]
    pub fn track_from_guesses(
        &mut self,
        gpu: &GpuDevice,
        prev: BorrowedLuma<'_>,
        current: BorrowedLuma<'_>,
        config: SparseLucasKanadeConfig,
        points: &[MotionPoint],
        guesses: &[MotionPoint],
        guess_levels: u8,
        out: &mut Vec<SparseFlowObservation>,
    ) -> Result<(), String> {
        if guesses.len() != points.len() {
            return Err("sparse Lucas-Kanade needs one guess per point".into());
        }
        if guesses.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
            return Err("sparse Lucas-Kanade guesses must be finite".into());
        }
        self.run(
            gpu,
            prev,
            current,
            config,
            points,
            Some((guesses, guess_levels)),
            out,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn run(
        &mut self,
        gpu: &GpuDevice,
        prev: BorrowedLuma<'_>,
        current: BorrowedLuma<'_>,
        config: SparseLucasKanadeConfig,
        points: &[MotionPoint],
        guesses: Option<(&[MotionPoint], u8)>,
        out: &mut Vec<SparseFlowObservation>,
    ) -> Result<(), String> {
        out.clear();
        validate(config)?;
        let (width, height) = (prev.width(), prev.height());
        if current.width() != width || current.height() != height {
            return Err("sparse Lucas-Kanade luma source shapes differ".into());
        }
        for p in points {
            if !p.x.is_finite() || !p.y.is_finite() {
                return Err("sparse Lucas-Kanade points must be finite".into());
            }
            if p.x < 0.0 || p.y < 0.0 || p.x >= width as f32 || p.y >= height as f32 {
                return Err("sparse Lucas-Kanade point is outside frame bounds".into());
            }
        }
        if points.is_empty() {
            return Ok(());
        }
        let levels = level_count(config, width, height);
        // Level shapes and byte offsets: every previous level, then every
        // current one, each on a word.
        let mut shapes = Vec::with_capacity(levels);
        let (mut w, mut h) = (width, height);
        for _ in 0..levels {
            shapes.push((w, h));
            w /= 2;
            h /= 2;
        }
        let mut offset = 0usize;
        let mut prev_at = Vec::with_capacity(levels);
        for &(w, h) in &shapes {
            prev_at.push(offset);
            offset += (w * h).next_multiple_of(4);
        }
        let mut current_at = Vec::with_capacity(levels);
        for &(w, h) in &shapes {
            current_at.push(offset);
            offset += (w * h).next_multiple_of(4);
        }
        self.pyramid.clear();
        self.pyramid.resize(offset, 0);
        for (image, at) in [(prev, prev_at[0]), (current, current_at[0])] {
            for (y, row) in image.rows().enumerate() {
                self.pyramid[at + y * width..][..width].copy_from_slice(&row[..width]);
            }
        }
        self.kernel.write(gpu, PYRAMID, &self.pyramid)?;
        let table: Vec<u32> = shapes
            .iter()
            .enumerate()
            .flat_map(|(l, &(w, h))| [w as u32, h as u32, prev_at[l] as u32, current_at[l] as u32])
            .collect();
        self.kernel.write(gpu, LEVELS, &words(&table))?;
        let mut packed = Vec::with_capacity(points.len() * 4);
        for (i, p) in points.iter().enumerate() {
            let g = guesses.map_or(*p, |(g, _)| g[i]);
            packed.extend([p.x, p.y, g.x, g.y]);
        }
        self.kernel.write(gpu, POINTS, &f32_bytes(&packed))?;
        self.kernel
            .reserve(gpu, RESULTS, (points.len() * 16) as u64)?;
        let mut blocks = Vec::new();
        let mut dispatches = Vec::new();
        for l in 1..levels {
            let (w, h) = shapes[l];
            for at in [&prev_at, &current_at] {
                let mut block = words(&[
                    at[l - 1] as u32,
                    at[l] as u32,
                    shapes[l - 1].0 as u32,
                    0,
                    w as u32,
                    h as u32,
                ]);
                block.resize(48, 0);
                blocks.push(block);
                dispatches.push(Dispatch {
                    entry: 0,
                    groups: (w * h).div_ceil(4).div_ceil(64) as u32,
                });
            }
        }
        let top = match guesses {
            Some((_, n)) if n > 0 => (levels - 1).min(n as usize - 1),
            _ => levels - 1,
        };
        let mut block = words(&[
            points.len() as u32,
            config.window_radius,
            levels as u32,
            u32::from(config.max_iterations),
            top as u32,
            u32::from(guesses.is_some()),
            0,
            0,
        ]);
        block.extend(f32_bytes(&[
            config.epsilon * config.epsilon,
            config.min_eigenvalue,
            0.0,
            0.0,
        ]));
        blocks.push(block);
        dispatches.push(Dispatch {
            entry: 1,
            groups: points.len() as u32,
        });
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &blocks,
            &dispatches,
            &[(RESULTS, points.len() * 16)],
        )?;
        let results: Vec<u32> = bytes_u32(&read[0]).collect();
        for (point, r) in points.iter().zip(results.as_chunks::<4>().0) {
            let end = MotionPoint {
                x: f32::from_bits(r[0]),
                y: f32::from_bits(r[1]),
            };
            let status = match r[2] {
                1 => SparseFlowStatus::Tracked,
                2 => SparseFlowStatus::OutOfBounds,
                3 => SparseFlowStatus::LowTexture,
                4 => SparseFlowStatus::NotConverged,
                _ => return Err("sparse Lucas-Kanade: a point was not tracked".into()),
            };
            out.push(SparseFlowObservation {
                flow: FlowVector {
                    start: *point,
                    end,
                    dx: end.x - point.x,
                    dy: end.y - point.y,
                },
                status,
                error: f32::from_bits(r[3]),
            });
        }
        Ok(())
    }
}
