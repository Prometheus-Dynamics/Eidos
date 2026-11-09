//! `filter.pyramid` on the GPU (`shaders/filter_pyramid.wgsl`):
//! `ImagePyramid::apply` on any luma layout: every level reduced 2x2 from the
//! level before it, in place in one buffer, with the CPU's early stop at a
//! 1x1 level. `tests/backend_conformance.rs` holds it to the eidos-filter op,
//! byte for byte; written, untested on board.

use eidos_filter::BorderMode;

use super::filter_common::{LUMA, PARAMS_LEN, Params, SRC, groups, upload_luma};
use super::kernel::{ComputeKernel, Dispatch};
use super::{GpuDevice, LumaImage};

const SOURCE: &str = concat!(
    include_str!("shaders/luma_source.wgsl"),
    include_str!("shaders/filter_pyramid.wgsl")
);

const STAGE: usize = 2;
const DECODE: usize = 0;
const REDUCE: usize = 1;

/// One level's size and where it starts in the pyramid buffer.
#[derive(Clone, Copy)]
struct Level {
    width: usize,
    height: usize,
    base: usize,
}

/// The kernel of `ImagePyramid` with its buffer, kept across calls.
pub struct GpuImagePyramid {
    kernel: ComputeKernel,
}

impl GpuImagePyramid {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.filter.pyramid",
                SOURCE,
                &[("decode_luma", &[SRC, LUMA]), ("reduce_level", &[LUMA])],
                PARAMS_LEN,
                3,
            )?,
        })
    }

    /// `ImagePyramid::apply`: the levels, each `(width, height, bytes)`
    /// tight. Level zero is the source luma. `Err` for no levels, or for a
    /// read outside a level under [`BorderMode::Skip`], as on the CPU.
    #[allow(clippy::type_complexity)]
    pub fn build(
        &mut self,
        gpu: &GpuDevice,
        levels: usize,
        border: BorderMode,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<(usize, usize, Vec<u8>)>, String> {
        if levels == 0 {
            return Err("image pyramid must request at least one level".to_string());
        }
        if width == 0 || height == 0 {
            return Ok(Vec::new());
        }
        let layout = self.layout(levels, border, width, height)?;
        let words: usize = layout.last().map_or(0, |level| {
            level.base + (level.width * level.height).div_ceil(4)
        });
        self.kernel.reserve(gpu, LUMA, 4 * words as u64)?;
        let mut decode = Params::new(width, height, border);
        let n = upload_luma(&mut self.kernel, gpu, &mut decode, src, width, height)?;
        let mut blocks = vec![decode.bytes()];
        let mut dispatches = vec![Dispatch {
            entry: DECODE,
            groups: groups(n.div_ceil(4), 64),
        }];
        for pair in layout.windows(2) {
            let [from, to] = [pair[0], pair[1]];
            let mut params = Params::new(to.width, to.height, border);
            params.args = [
                from.base as u32,
                to.base as u32,
                from.width as u32,
                from.height as u32,
            ];
            blocks.push(params.bytes());
            dispatches.push(Dispatch {
                entry: REDUCE,
                groups: groups((to.width * to.height).div_ceil(4), 64),
            });
        }
        let read =
            self.kernel
                .run_blocks(gpu, STAGE, &blocks, &dispatches, &[(LUMA, 4 * words)])?;
        let bytes = &read[0];
        Ok(layout
            .iter()
            .map(|level| {
                let start = 4 * level.base;
                let len = level.width * level.height;
                (
                    level.width,
                    level.height,
                    bytes[start..start + len].to_vec(),
                )
            })
            .collect())
    }

    /// The levels `ImagePyramid::apply_into_impl` builds and their layout:
    /// the same early stop and truncation, and `Err` where the CPU's level
    /// loop reads outside a level under Skip.
    fn layout(
        &self,
        levels: usize,
        border: BorderMode,
        width: usize,
        height: usize,
    ) -> Result<Vec<Level>, String> {
        let words_of = |w: usize, h: usize| (w * h).div_ceil(4);
        let mut out = vec![Level {
            width,
            height,
            base: 0,
        }];
        let mut base = words_of(width, height);
        let fused = levels > 1 && width >= 2 && height >= 2;
        let mut first = 1;
        if fused {
            let (w, h) = (width / 2, height / 2);
            out.push(Level {
                width: w,
                height: h,
                base,
            });
            base += words_of(w, h);
            first = 2;
            if w == 1 && h == 1 {
                out.truncate(2);
                return Ok(out);
            }
        }
        for level in first..levels {
            let previous = out[level - 1];
            let (w, h) = ((previous.width / 2).max(1), (previous.height / 2).max(1));
            if border == BorderMode::Skip && (previous.width == 1 || previous.height == 1) {
                return Err("image pyramid: sample skipped by border policy".to_string());
            }
            out.push(Level {
                width: w,
                height: h,
                base,
            });
            base += words_of(w, h);
            if w == 1 && h == 1 {
                break;
            }
        }
        out.truncate(levels);
        Ok(out)
    }
}
