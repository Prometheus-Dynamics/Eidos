//! Shared by the `filter.*` kernels (`shaders/luma_source.wgsl`): the uniform
//! block, the source layout and the border mode as the shaders read them.

use eidos_filter::BorderMode;

use super::motion::luma_layout;
use super::{GpuDevice, LumaImage, kernel::ComputeKernel};

pub(super) const SRC: usize = 0;
pub(super) const LUMA: usize = 1;
pub(super) const PARAMS_LEN: u64 = 96;

/// The uniform block (see `shaders/luma_source.wgsl`).
#[derive(Clone, Copy)]
pub(super) struct Params {
    pub size: [u32; 4],
    pub source: [u32; 4],
    pub border: [u32; 4],
    pub args: [u32; 4],
    pub extra: [u32; 4],
    pub fargs: [f32; 4],
}

impl Params {
    pub(super) fn new(width: usize, height: usize, border: BorderMode) -> Self {
        Self {
            size: [
                width as u32,
                height as u32,
                (width * height).div_ceil(4) as u32,
                0,
            ],
            source: [1, 0, 0xffff_ffff, 0],
            border: border_code(border),
            args: [0; 4],
            extra: [0; 4],
            fargs: [0.0; 4],
        }
    }

    pub(super) fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(PARAMS_LEN as usize);
        for v in [self.size, self.source, self.border, self.args, self.extra]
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

/// The shader's border code and constant.
fn border_code(border: BorderMode) -> [u32; 4] {
    match border {
        BorderMode::Clamp => [0, 0, 0, 0],
        BorderMode::Constant(value) => [1, u32::from(value), 0, 0],
        BorderMode::Mirror => [2, 0, 0, 0],
        BorderMode::Repeat => [3, 0, 0, 0],
        BorderMode::Reflect101 => [4, 0, 0, 0],
        // `Skip` never reaches a shader: the CPU op fails on its first read
        // outside the image and the host paths refuse the same inputs.
        BorderMode::Transparent | BorderMode::Skip => [5, 0, 0, 0],
    }
}

pub(super) fn groups(items: usize, size: usize) -> u32 {
    items.div_ceil(size).max(1) as u32
}

/// Uploads `image`, sets the source layout in `params`, and returns the
/// pixel count. `Err` when its length does not match.
pub(super) fn upload_luma(
    kernel: &mut ComputeKernel,
    gpu: &GpuDevice,
    params: &mut Params,
    image: LumaImage<'_>,
    width: usize,
    height: usize,
) -> Result<usize, String> {
    let layout = luma_layout(image.kind);
    let n = width * height;
    if image.data.len() != n * layout[0] as usize {
        return Err(format!(
            "filter: the frame holds {} bytes, not {}",
            image.data.len(),
            n * layout[0] as usize
        ));
    }
    params.source = layout;
    kernel.write(gpu, SRC, image.data)?;
    Ok(n)
}
