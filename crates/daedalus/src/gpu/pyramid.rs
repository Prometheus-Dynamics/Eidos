//! `features.feature_pyramid` on the GPU (`shaders/pyramid.wgsl`):
//! [`GpuPyramid`] builds eidos-features' ORB scale pyramid
//! ([`orb_pyramid`](eidos_features::orb_pyramid)): each level resized from
//! the one before with OpenCV's bit-exact bilinear resize (the host computes
//! the per-index offsets and 8-bit weights, as OpenCV's `getCoeffs` in
//! `f64`), padded with reflected pixels, and its descriptor copy smoothed
//! with the 7x7 Gaussian in `f32`. A dispatch a level and pass, in one
//! submission. `tests/backend_conformance.rs` holds the levels to the
//! CPU's exactly, the smoothed copies within a rounding.

use eidos_features::PyramidLevel;
use eidos_frame::BorrowedLuma;

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch};

const SOURCE: &str = include_str!("shaders/pyramid.wgsl");

const IMAGE: usize = 0;
const DATA: usize = 1;
const SMOOTHED: usize = 2;
const TABLES: usize = 3;
const STAGE: usize = 4;

/// OpenCV `interpolationLinear::getCoeffs` (as eidos-features' pyramid):
/// per destination index the source offset and the weight of the next
/// source pixel (the edges replicate with weight 0).
fn linear_weights(src_len: usize, dst_len: usize, out: &mut Vec<[u32; 2]>) {
    let scale = 1.0 / (dst_len as f64 / src_len as f64);
    for d in 0..dst_len {
        let fval = scale * (d as f64 + 0.5) - 0.5;
        let ival = fval.floor();
        let mut entry = [0u32, 0];
        if ival >= 0.0 && src_len > 1 {
            let i = ival as usize;
            if i < src_len - 1 {
                entry = [i as u32, ((fval - ival) * 256.0).round_ties_even() as u32];
            } else {
                entry = [(src_len - 1) as u32, 0];
            }
        }
        out.push(entry);
    }
}

/// The ORB pyramid kernel with its buffers.
pub struct GpuPyramid {
    kernel: ComputeKernel,
    tight: Vec<u8>,
}

impl GpuPyramid {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.features.feature_pyramid",
                SOURCE,
                &[
                    ("pyramid_build", &[IMAGE, DATA, TABLES]),
                    ("pyramid_smooth", &[DATA, SMOOTHED]),
                ],
                48,
                5,
            )?,
            tight: Vec::new(),
        })
    }

    /// The pyramid of `image`: `levels` levels `scale_factor` apart, padded
    /// by `border` (at least 3) pixels, every level smoothed whole, as
    /// [`orb_pyramid`](eidos_features::orb_pyramid).
    pub fn build(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        levels: usize,
        scale_factor: f32,
        border: usize,
    ) -> Result<Vec<PyramidLevel>, String> {
        if border < 3 {
            return Err("pyramid: a border of at least 3 pixels".into());
        }
        let (width, height) = (image.width(), image.height());
        self.tight.clear();
        for row in image.rows() {
            self.tight.extend_from_slice(&row[..width]);
        }
        // Level sizes and blocks (each start 4-byte aligned).
        let mut shapes = Vec::with_capacity(levels);
        let mut offset = 0usize;
        for level in 0..levels {
            let scale = f64::from(scale_factor).powf(level as f64) as f32;
            let inv_scale = 1.0 / scale;
            let w = (width as f32 * inv_scale).round_ties_even() as usize;
            let h = (height as f32 * inv_scale).round_ties_even() as usize;
            let stride = w + 2 * border;
            let len = stride * (h + 2 * border);
            shapes.push((w, h, stride, offset, len));
            offset += len.next_multiple_of(4);
        }
        let total = offset;
        if total == 0 {
            return Ok(Vec::new());
        }
        let mut tables = Vec::new();
        let mut blocks = Vec::new();
        let mut dispatches = Vec::new();
        let words = |v: [u32; 12]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
        for (level, &(w, h, stride, start, len)) in shapes.iter().enumerate() {
            let (mut source, mut x_table, mut y_table) = ([0u32; 4], 0, 0);
            if level > 0 && w > 0 && h > 0 {
                let (pw, ph, ps, pstart, _) = shapes[level - 1];
                if pw == 0 || ph == 0 {
                    return Err("pyramid: a level resized from an empty one".into());
                }
                source = [
                    pw as u32,
                    ph as u32,
                    ps as u32,
                    (pstart + border * ps + border) as u32,
                ];
                x_table = tables.len() as u32;
                linear_weights(pw, w, &mut tables);
                y_table = tables.len() as u32;
                linear_weights(ph, h, &mut tables);
            }
            let groups = len.div_ceil(4).div_ceil(64) as u32;
            let block = words([
                w as u32,
                h as u32,
                stride as u32,
                start as u32,
                source[0],
                source[1],
                source[2],
                source[3],
                border as u32,
                x_table,
                y_table,
                level as u32,
            ]);
            for entry in [0, 1] {
                blocks.push(block.clone());
                dispatches.push(Dispatch { entry, groups });
            }
        }
        // The smoothing reads the whole level: build every level first.
        let (builds, smooths): (Vec<_>, Vec<_>) =
            (0..dispatches.len()).partition(|i| dispatches[*i].entry == 0);
        let order: Vec<usize> = builds.into_iter().chain(smooths).collect();
        let blocks: Vec<Vec<u8>> = order.iter().map(|&i| blocks[i].clone()).collect();
        let dispatches: Vec<Dispatch> = order.iter().map(|&i| dispatches[i]).collect();
        self.kernel.write(gpu, IMAGE, &self.tight)?;
        self.kernel.reserve(gpu, DATA, total as u64)?;
        self.kernel.reserve(gpu, SMOOTHED, total as u64)?;
        let table_bytes: Vec<u8> = tables
            .iter()
            .flatten()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        self.kernel.write(gpu, TABLES, &table_bytes)?;
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &blocks,
            &dispatches,
            &[(DATA, total), (SMOOTHED, total)],
        )?;
        Ok(shapes
            .iter()
            .map(|&(w, h, _, start, len)| PyramidLevel {
                width: w,
                height: h,
                padded: read[0][start..start + len].to_vec(),
                smoothed: read[1][start..start + len].to_vec(),
            })
            .collect())
    }
}
