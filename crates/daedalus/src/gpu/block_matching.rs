//! `motion.flow` dense block matching on the GPU
//! (`shaders/block_matching.wgsl`): [`GpuBlockMatching`] gives every grid
//! point of the previous frame the displacement eidos-motion's
//! [`DenseBlockMatcher`](eidos_motion::DenseBlockMatcher) picks (the least
//! sum of absolute differences within the search radius, ties to the
//! shorter city-block length, then row-major order; pixels outside the frame
//! read as the nearest edge pixel), one invocation per grid point, on any
//! luma layout of the pair.
//!
//! A block radius above 2047 is refused as the CPU refuses it (a block's sum
//! would pass the `u32` cost); refused where the CPU runs: a block plus
//! search radius of 2^30 or more. `tests/backend_conformance.rs` holds the
//! flow to the CPU's, vector for vector; written, untested on board.

use eidos_motion::{DenseBlockMatchingConfig, FlowVector, MotionPoint};

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};
use super::motion::{LumaImage, luma_layout};

const SOURCE: &str = include_str!("shaders/block_matching.wgsl");

const PREV_SRC: usize = 0;
const CUR_SRC: usize = 1;
const PREV_LUMA: usize = 2;
const CUR_LUMA: usize = 3;
const POINTS: usize = 4;

/// The largest block radius, the CPU's
/// [`DENSE_BLOCK_MATCHING_MAX_BLOCK_RADIUS`](eidos_motion::DENSE_BLOCK_MATCHING_MAX_BLOCK_RADIUS).
pub const GPU_BLOCK_MATCHING_MAX_BLOCK_RADIUS: u32 =
    eidos_motion::DENSE_BLOCK_MATCHING_MAX_BLOCK_RADIUS;

/// Dense block matching with its buffers, kept across calls.
pub struct GpuBlockMatching {
    kernel: ComputeKernel,
}

impl GpuBlockMatching {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.motion.dense_block_matching",
                SOURCE,
                &[
                    ("decode_prev", &[PREV_SRC, PREV_LUMA]),
                    ("decode_current", &[CUR_SRC, CUR_LUMA]),
                    ("match_blocks", &[PREV_LUMA, CUR_LUMA, POINTS]),
                ],
                64,
                5,
            )?,
        })
    }

    /// The flow of `prev` to `current` (each `width` x `height`, tight) on
    /// `config`'s grid: replaces `vectors` and `costs` with the grid
    /// points' vectors and costs in row-major order, and returns the grid
    /// width and height. These are the vectors, costs and grid of
    /// [`DenseBlockMatcher::apply_into`](eidos_motion::DenseBlockMatcher::apply_into).
    pub fn apply(
        &mut self,
        gpu: &GpuDevice,
        config: DenseBlockMatchingConfig,
        prev: LumaImage<'_>,
        current: LumaImage<'_>,
        (width, height): (usize, usize),
        vectors: &mut Vec<FlowVector>,
        costs: &mut Vec<u32>,
    ) -> Result<(usize, usize), String> {
        if config.block_radius == 0 {
            return Err("dense block-matching block radius must be greater than zero".into());
        }
        if config.search_radius == 0 {
            return Err("dense block-matching search radius must be greater than zero".into());
        }
        if config.stride == 0 {
            return Err("dense block-matching stride must be greater than zero".into());
        }
        if config.block_radius > GPU_BLOCK_MATCHING_MAX_BLOCK_RADIUS {
            return Err("dense block-matching: a block radius above 2047".into());
        }
        if u64::from(config.block_radius) + u64::from(config.search_radius) >= 1 << 30 {
            return Err("dense block-matching: block plus search radius of 2^30 or more".into());
        }
        let pixels = width
            .checked_mul(height)
            .filter(|&n| n > 0 && n < 1 << 28)
            .ok_or("dense block-matching: frames of 0 or 2^28 and more pixels")?;
        let (first, second) = (luma_layout(prev.kind), luma_layout(current.kind));
        for (name, image, layout) in [("previous", prev, first), ("current", current, second)] {
            let len = pixels * layout[0] as usize;
            if image.data.len() != len {
                return Err(format!(
                    "dense block-matching: the {name} frame holds {} bytes, not {len}",
                    image.data.len()
                ));
            }
        }
        let stride = config.stride as usize;
        let (grid_width, grid_height) = (width.div_ceil(stride), height.div_ceil(stride));
        let count = grid_width * grid_height;
        self.kernel.write(gpu, PREV_SRC, prev.data)?;
        self.kernel.write(gpu, CUR_SRC, current.data)?;
        let words = pixels.div_ceil(4);
        self.kernel.reserve(gpu, PREV_LUMA, (words * 4) as u64)?;
        self.kernel.reserve(gpu, CUR_LUMA, (words * 4) as u64)?;
        self.kernel.reserve(gpu, POINTS, (count * 12) as u64)?;
        let params: Vec<u8> = [
            [
                width as u32,
                height as u32,
                grid_width as u32,
                grid_height as u32,
            ],
            first,
            second,
            [config.block_radius, config.search_radius, config.stride, 0],
        ]
        .iter()
        .flatten()
        .flat_map(|v| v.to_le_bytes())
        .collect();
        let read = self.kernel.run(
            gpu,
            &params,
            &[
                Dispatch {
                    entry: 0,
                    groups: groups(words, 64),
                },
                Dispatch {
                    entry: 1,
                    groups: groups(words, 64),
                },
                Dispatch {
                    entry: 2,
                    groups: groups(count, 64),
                },
            ],
            &[(POINTS, count * 12)],
        )?;
        let words: Vec<u32> = bytes_u32(&read[0]).collect();
        vectors.clear();
        costs.clear();
        for (g, &[dx, dy, cost]) in words.as_chunks::<3>().0.iter().enumerate() {
            let (dx, dy) = (dx as i32, dy as i32);
            let start = MotionPoint {
                x: ((g % grid_width) * stride) as f32,
                y: ((g / grid_width) * stride) as f32,
            };
            vectors.push(FlowVector {
                start,
                end: MotionPoint {
                    x: start.x + dx as f32,
                    y: start.y + dy as f32,
                },
                dx: dx as f32,
                dy: dy as f32,
            });
            costs.push(cost);
        }
        Ok((grid_width, grid_height))
    }
}
