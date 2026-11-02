//! `features.fast` on the GPU (`shaders/fast.wgsl`): [`GpuFast`] finds
//! eidos-features' FAST corners ([`FastDetector`](eidos_features::FastDetector),
//! OpenCV `FAST`): every pixel's corner test and score in one pass, then
//! the kept corners (with suppression, those scoring above their 8
//! neighbours) compacted in row-major order, so the keypoints come back as
//! the CPU's do. `tests/backend_conformance.rs` holds them to the CPU's,
//! exactly.

use eidos_features::{FastConfig, FastType, KeyPoint};
use eidos_frame::BorrowedLuma;

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = include_str!("shaders/fast.wgsl");

const IMAGE: usize = 0;
const SCORES: usize = 1;
const ROW_COUNTS: usize = 2;
const ROW_OFFSETS: usize = 3;
const CORNERS: usize = 4;

/// The FAST kernel with its buffers.
pub struct GpuFast {
    kernel: ComputeKernel,
    tight: Vec<u8>,
}

impl GpuFast {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.features.fast",
                SOURCE,
                &[
                    ("fast_score", &[IMAGE, SCORES]),
                    ("fast_count", &[SCORES, ROW_COUNTS]),
                    ("fast_offsets", &[ROW_COUNTS, ROW_OFFSETS]),
                    ("fast_emit", &[SCORES, ROW_OFFSETS, CORNERS]),
                ],
                32,
                5,
            )?,
            tight: Vec::new(),
        })
    }

    /// The corners of `image` with `config`, replacing `out`: as
    /// [`FastDetector::detect`](eidos_features::FastDetector::detect).
    pub fn detect(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        config: FastConfig,
        out: &mut Vec<KeyPoint>,
    ) -> Result<(), String> {
        out.clear();
        let (width, height) = (image.width(), image.height());
        if width < 7 || height < 7 {
            return Ok(());
        }
        if width > u16::MAX as usize || height > u16::MAX as usize {
            return Err("fast: an image side above 65535".into());
        }
        self.tight.clear();
        for row in image.rows() {
            self.tight.extend_from_slice(&row[..width]);
        }
        let pixels = width * height;
        self.kernel.write(gpu, IMAGE, &self.tight)?;
        self.kernel.reserve(gpu, SCORES, (pixels * 4) as u64)?;
        self.kernel.reserve(gpu, ROW_COUNTS, (height * 4) as u64)?;
        self.kernel
            .reserve(gpu, ROW_OFFSETS, ((height + 1) * 4) as u64)?;
        let capacity = (width - 6) * (height - 6);
        self.kernel.reserve(gpu, CORNERS, (capacity * 8) as u64)?;
        let points = match config.kind {
            FastType::Type5_8 => 8,
            FastType::Type7_12 => 12,
            FastType::Type9_16 => 16,
        };
        let params: Vec<u8> = [
            width as u32,
            height as u32,
            u32::from(config.threshold),
            points,
            u32::from(config.nonmax_suppression),
            0,
            0,
            0,
        ]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
        let rows = height as u32;
        let read = self.kernel.run(
            gpu,
            &params,
            &[
                Dispatch {
                    entry: 0,
                    groups: pixels.div_ceil(64) as u32,
                },
                Dispatch {
                    entry: 1,
                    groups: rows,
                },
                Dispatch {
                    entry: 2,
                    groups: 1,
                },
                Dispatch {
                    entry: 3,
                    groups: rows,
                },
            ],
            &[(ROW_OFFSETS, (height + 1) * 4)],
        )?;
        let total = bytes_u32(&read[0]).nth(height).unwrap_or(0) as usize;
        if total == 0 {
            return Ok(());
        }
        let read = self
            .kernel
            .run(gpu, &params, &[], &[(CORNERS, total * 8)])?;
        let words: Vec<u32> = bytes_u32(&read[0]).collect();
        out.extend(words.as_chunks::<2>().0.iter().map(|&[at, score]| {
            let mut keypoint = KeyPoint::new((at & 0xffff) as f32, (at >> 16) as f32, 7.0);
            if config.nonmax_suppression {
                keypoint.response = score as f32;
            }
            keypoint
        }));
        Ok(())
    }
}
