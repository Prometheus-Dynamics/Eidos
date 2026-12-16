//! Dense block-matching flow: for every `stride`-th pixel of the previous
//! frame, the displacement within `search_radius` whose block in the
//! current frame has the smallest sum of absolute differences (SAD) with
//! the previous block. Ties go to the shorter displacement (city-block
//! length, then row-major order), so a flat block reports no motion. Pixels
//! outside the frame read as its nearest edge pixel.

use crate::{
    DenseBlockMatcher, DenseBlockMatchingConfig, DenseFlowField, EidosResult, FlowVector,
    MotionPoint,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvRun, FourCc, FrameLease, FrameRef,
};
use eidos_frame::LumaRows;

use super::planning::{DENSE_BLOCK_MATCHING_PATHS, validate_dense_block_matching_config};

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
use crate::luma_pair::{luma_pair_path, luma_pair_rows_ref};

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86;

/// Block-matches `prev` against `current` on the configured grid.
pub fn dense_block_matching(
    prev: &FrameLease,
    current: &FrameLease,
    config: DenseBlockMatchingConfig,
) -> EidosResult<DenseFlowField> {
    let mut field = DenseFlowField::default();
    DenseBlockMatcher::new(config).apply_into(prev, current, &mut field)?;
    Ok(field)
}

impl DenseBlockMatcher {
    pub fn new(config: DenseBlockMatchingConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::MotionDenseBlockMatching),
            prev: Vec::new(),
            current: Vec::new(),
        }
    }

    pub fn config(&self) -> DenseBlockMatchingConfig {
        self.config
    }

    /// Replaces `field` with the flow of every grid point, row-major.
    pub fn apply_into<'p, 'c>(
        &mut self,
        prev: impl Into<FrameRef<'p>>,
        current: impl Into<FrameRef<'c>>,
        field: &mut DenseFlowField,
    ) -> EidosResult<()> {
        let (prev, current) = (prev.into(), current.into());
        let config = self.config;
        let (prev_pixels, current_pixels) = (&mut self.prev, &mut self.current);
        let descriptor = prev.descriptor();
        self.metrics.measure(
            descriptor.fourcc,
            FourCc::R8,
            CvDimensions::from(&descriptor),
            || {
                validate_dense_block_matching_config(config)?;
                let (prev_rows, current_rows) = luma_pair_rows_ref(
                    prev,
                    current,
                    config.luma_policy,
                    "dense block-matching luma source shapes differ",
                )?;
                let (width, height) = (prev_rows.width(), prev_rows.len());
                pack_rows(&prev_rows, prev_pixels)?;
                pack_rows(&current_rows, current_pixels)?;
                let stride = config.stride as usize;
                field.width = width;
                field.height = height;
                field.stride = stride;
                field.grid_width = width.div_ceil(stride);
                field.grid_height = height.div_ceil(stride);
                field.vectors.clear();
                field.costs.clear();
                let image = Image {
                    prev: prev_pixels,
                    current: current_pixels,
                    width,
                    height,
                };
                for gy in 0..field.grid_height {
                    for gx in 0..field.grid_width {
                        let (x, y) = (gx * stride, gy * stride);
                        let (dx, dy, cost) = best_match(&image, config, x, y);
                        let start = MotionPoint {
                            x: x as f32,
                            y: y as f32,
                        };
                        field.vectors.push(FlowVector {
                            start,
                            end: MotionPoint {
                                x: start.x + dx as f32,
                                y: start.y + dy as f32,
                            },
                            dx: dx as f32,
                            dy: dy as f32,
                        });
                        field.costs.push(cost);
                    }
                }
                let mut run = CvRun::new(
                    luma_pair_path(prev_rows.kind(), current_rows.kind()),
                    if cfg!(all(feature = "neon", target_arch = "aarch64")) {
                        CvBackendKind::Neon
                    } else {
                        CvBackendKind::Scalar
                    },
                );
                run.input_pixels = 2 * (width * height) as u64;
                run.output_pixels = field.vectors.len() as u64;
                Ok(((), run))
            },
        )
    }
}

fn pack_rows(rows: &LumaRows<'_>, dst: &mut Vec<u8>) -> EidosResult<()> {
    let width = rows.width();
    dst.resize(width * rows.len(), 0);
    for (y, chunk) in dst.chunks_exact_mut(width.max(1)).enumerate() {
        rows.row(y)?.copy_luma_to(chunk)?;
    }
    Ok(())
}

struct Image<'a> {
    prev: &'a [u8],
    current: &'a [u8],
    width: usize,
    height: usize,
}

/// The displacement `(dx, dy)` with the smallest SAD at grid point `(x, y)`.
fn best_match(
    image: &Image<'_>,
    config: DenseBlockMatchingConfig,
    x: usize,
    y: usize,
) -> (isize, isize, u32) {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(best) = rvv::best_match(image, config, x, y) {
        return best;
    }
    let block = config.block_radius as isize;
    let search = config.search_radius as isize;
    let (x, y) = (x as isize, y as isize);
    let (width, height) = (image.width as isize, image.height as isize);
    let inside = x - block - search >= 0
        && y - block - search >= 0
        && x + block + search < width
        && y + block + search < height;
    let span = (2 * block + 1) as usize;
    let eval = |dx: isize, dy: isize, limit: u32| -> u32 {
        let mut sad = 0u32;
        for by in -block..=block {
            if inside {
                let prev = ((y + by) * width + x - block) as usize;
                let current = ((y + by + dy) * width + x + dx - block) as usize;
                let (a, b) = (
                    &image.prev[prev..prev + span],
                    &image.current[current..current + span],
                );
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                {
                    sad += neon::span_sad(a, b);
                }
                #[cfg(all(feature = "x86", target_arch = "x86_64"))]
                {
                    sad += x86::span_sad(a, b);
                }
                #[cfg(not(any(
                    all(feature = "neon", target_arch = "aarch64"),
                    all(feature = "x86", target_arch = "x86_64")
                )))]
                {
                    sad += a
                        .iter()
                        .zip(b)
                        .map(|(&a, &b)| a.abs_diff(b) as u32)
                        .sum::<u32>();
                }
            } else {
                for bx in -block..=block {
                    let a = clamped(image.prev, width, height, x + bx, y + by);
                    let b = clamped(image.current, width, height, x + bx + dx, y + by + dy);
                    sad += a.abs_diff(b) as u32;
                }
            }
            if sad > limit {
                break;
            }
        }
        sad
    };
    // Evaluate (0, 0) first: it has the unique shortest city-block distance 0,
    // so sad == 0 is immediately optimal and any non-zero sad tightens the
    // early-exit bound for every other candidate.
    let zero_sad = eval(0, 0, u32::MAX);
    if zero_sad == 0 {
        return (0, 0, 0);
    }
    let mut best = (0isize, 0isize, zero_sad);
    for dy in -search..=search {
        for dx in -search..=search {
            if dx == 0 && dy == 0 {
                continue;
            }
            let sad = eval(dx, dy, best.2);
            let shorter = dx.abs() + dy.abs() < best.0.abs() + best.1.abs();
            if sad < best.2 || (sad == best.2 && shorter) {
                best = (dx, dy, sad);
            }
        }
    }
    best
}

#[inline]
fn clamped(image: &[u8], width: isize, height: isize, x: isize, y: isize) -> u8 {
    let x = x.clamp(0, width - 1);
    let y = y.clamp(0, height - 1);
    image[(y * width + x) as usize]
}

eidos_core::impl_cv_instrumented_op!(
    DenseBlockMatcher,
    CvOperationId::MotionDenseBlockMatching,
    paths = DENSE_BLOCK_MATCHING_PATHS
);
