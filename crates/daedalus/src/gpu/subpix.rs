//! `features.corner_subpix` on the GPU (`shaders/subpix.wgsl`):
//! [`GpuCornerSubPix`] refines corners as eidos-features'
//! [`CornerSubPix`](eidos_features::CornerSubPix) (OpenCV `cornerSubPix`):
//! a workgroup a corner, the patch sampled into workgroup memory and the
//! gradient sums reduced across the workgroup each iteration. The window
//! weights are the CPU's (computed on the host as it does). The sums are
//! `f32` where the CPU's are `f64`, so `tests/backend_conformance.rs`
//! holds the refined positions to the CPU's within a small fraction of a
//! pixel.

use eidos_features::{CornerSubPixConfig, KeyPoint, MAX_SUBPIX_ITERATIONS};
use eidos_frame::BorrowedLuma;

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, f32_bytes};

const SOURCE: &str = include_str!("shaders/subpix.wgsl");

/// The largest half window of [`GpuCornerSubPix`] on either axis (the
/// patch lives in workgroup memory).
pub const GPU_SUBPIX_MAX_HALF_WINDOW: u32 = 15;

const IMAGE: usize = 0;
const WEIGHTS: usize = 1;
const CORNERS: usize = 2;

/// The refinement kernel with its buffers.
pub struct GpuCornerSubPix {
    kernel: ComputeKernel,
    tight: Vec<u8>,
}

impl GpuCornerSubPix {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.features.corner_subpix",
                SOURCE,
                &[("subpix", &[IMAGE, WEIGHTS, CORNERS])],
                48,
                3,
            )?,
            tight: Vec::new(),
        })
    }

    /// Refines the positions of `corners` in place, as
    /// [`CornerSubPix::refine`](eidos_features::CornerSubPix::refine) with
    /// `config`.
    pub fn refine(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        config: CornerSubPixConfig,
        corners: &mut [KeyPoint],
    ) -> Result<(), String> {
        let (hw, hh) = config.half_window;
        if hw == 0 || hh == 0 {
            return Err("sub-pixel window halves must be positive".into());
        }
        if hw > GPU_SUBPIX_MAX_HALF_WINDOW || hh > GPU_SUBPIX_MAX_HALF_WINDOW {
            return Err(format!(
                "sub-pixel window halves above {GPU_SUBPIX_MAX_HALF_WINDOW}"
            ));
        }
        if corners.is_empty() {
            return Ok(());
        }
        let (hw, hh) = (hw as usize, hh as usize);
        let (win_w, win_h) = (2 * hw + 1, 2 * hh + 1);
        let max_iterations = config
            .max_iterations
            .map_or(MAX_SUBPIX_ITERATIONS, |n| n.clamp(1, MAX_SUBPIX_ITERATIONS));
        let eps = config.epsilon.map_or(0.0, |e| e.max(0.0));
        // The CPU's weights, as it computes them.
        let mut weights = Vec::with_capacity(win_w * win_h);
        for i in 0..win_h {
            let y = (i as f32 - hh as f32) / hh as f32;
            let vy = (-y * y).exp();
            for j in 0..win_w {
                let x = (j as f32 - hw as f32) / hw as f32;
                weights.push(vy * (-x * x).exp());
            }
        }
        if let Some((zw, zh)) = config.zero_zone {
            let (zw, zh) = (zw as usize, zh as usize);
            if 2 * zw + 1 < win_w && 2 * zh + 1 < win_h {
                for i in hh - zh..=hh + zh {
                    for j in hw - zw..=hw + zw {
                        weights[i * win_w + j] = 0.0;
                    }
                }
            }
        }
        let (width, height) = (image.width(), image.height());
        self.tight.clear();
        for row in image.rows() {
            self.tight.extend_from_slice(&row[..width]);
        }
        self.kernel.write(gpu, IMAGE, &self.tight)?;
        self.kernel.write(gpu, WEIGHTS, &f32_bytes(&weights))?;
        let points: Vec<f32> = corners.iter().flat_map(|c| [c.x, c.y]).collect();
        self.kernel.write(gpu, CORNERS, &f32_bytes(&points))?;
        let mut params = Vec::with_capacity(48);
        for v in [
            corners.len() as u32,
            hw as u32,
            hh as u32,
            max_iterations,
            width as u32,
            height as u32,
            0,
            0,
        ] {
            params.extend(v.to_le_bytes());
        }
        params.extend(((eps * eps) as f32).to_le_bytes());
        params.resize(48, 0);
        let read = self.kernel.run(
            gpu,
            &params,
            &[Dispatch {
                entry: 0,
                groups: corners.len() as u32,
            }],
            &[(CORNERS, corners.len() * 8)],
        )?;
        for (corner, xy) in corners.iter_mut().zip(read[0].as_chunks::<8>().0) {
            corner.x = f32::from_le_bytes([xy[0], xy[1], xy[2], xy[3]]);
            corner.y = f32::from_le_bytes([xy[4], xy[5], xy[6], xy[7]]);
        }
        Ok(())
    }
}
