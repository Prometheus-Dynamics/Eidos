//! `mask.ops` on the GPU (`shaders/mask_ops.wgsl`): eidos-mask's mask ops
//! over whole images, each the CPU op's rule exactly: combine, fill and copy
//! with a region, grayscale arithmetic, morphology with any structuring
//! element (the rectangle in separable passes) and its compositions,
//! hit-or-miss, and morphological reconstruction by tile propagation to a
//! fixed point. Images are tight (stride the width) and come back tight.
//! `tests/backend_conformance.rs` holds every one to the eidos-mask op, byte
//! for byte. (`mask.invert` is [`GpuInvert`](super::GpuInvert).)

use eidos_mask::{
    Connectivity, GrayscaleArithmeticOp, HitOrMissKernel, HitOrMissValue, MaskCombineOp,
    MorphologyKernel, MorphologyOp,
};

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch};
use super::mask_threshold::{PASSES, SIDE, propagate};

const SOURCE: &str = concat!(
    include_str!("shaders/propagate.wgsl"),
    include_str!("shaders/mask_ops.wgsl")
);

const SRC: usize = 0;
const SRC2: usize = 1;
const DST: usize = 2;
const TMP: usize = 3;
const OFFSETS: usize = 4;
const LEVEL: usize = 5;
const BUF6: usize = 6;
const BUF7: usize = 7;

const COMBINE: usize = 0;
const ARITHMETIC: usize = 1;
const FILL_REGION: usize = 2;
const COPY_REGION: usize = 3;
const MORPHOLOGY: usize = 4;
const HIT_OR_MISS: usize = 5;
const RECON_CLASSIFY: usize = 6;
const PROPAGATE: usize = 7;
const RECON_DIFFERS: usize = 8;
const RECON_DIFFERS_REDUCE: usize = 9;
const RECON_EMIT: usize = 10;

// Morphology buffers and passes (the shader's BUF_* and PASS_*).
const BUF_SRC: u32 = 0;
const BUF_TMP: u32 = 1;
const BUF_DST: u32 = 2;
const BUF_ROWS: u32 = 3;
const PASS_OFFSETS_ERODE: u32 = 0;
const PASS_ROWS_ERODE: u32 = 2;
const PASS_COLUMNS_ERODE: u32 = 4;
const PASS_SUBTRACT: u32 = 6;
const CPU_BINARY_RECT_RADIUS: u32 = 3;

/// A region: x, y, width, height.
pub type MaskRegion = (usize, usize, usize, usize);

#[derive(Default, Clone, Copy)]
struct Params {
    size: [u32; 4],
    args: [u32; 4],
    roi: [u32; 4],
    extra: [u32; 4],
}

impl Params {
    fn new(width: usize, height: usize, op: u32) -> Self {
        Self {
            size: [
                width as u32,
                height as u32,
                (width * height).div_ceil(4) as u32,
                op,
            ],
            ..Self::default()
        }
    }

    fn bytes(&self) -> Vec<u8> {
        [self.size, self.args, self.roi, self.extra]
            .iter()
            .flatten()
            .flat_map(|v| v.to_le_bytes())
            .collect()
    }
}

fn check_len(name: &str, data: &[u8], width: usize, height: usize) -> Result<(), String> {
    if data.len() == width * height {
        Ok(())
    } else {
        Err(format!(
            "mask ops: {name} holds {} bytes, not {width} x {height}",
            data.len()
        ))
    }
}

fn groups(items: usize, size: usize) -> u32 {
    items.div_ceil(size).max(1) as u32
}

/// The structuring element's offsets, as eidos-mask makes them
/// (`kernel_offsets_into`), the rectangle aside.
fn kernel_offsets(kernel: &MorphologyKernel) -> Result<Vec<(isize, isize)>, String> {
    let mut offsets = Vec::new();
    match kernel {
        MorphologyKernel::Rect { radius } => {
            let radius = *radius as isize;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    offsets.push((dx, dy));
                }
            }
        }
        MorphologyKernel::Cross { radius } => {
            let radius = *radius as isize;
            for delta in -radius..=radius {
                offsets.push((delta, 0));
                if delta != 0 {
                    offsets.push((0, delta));
                }
            }
        }
        MorphologyKernel::Ellipse { radius } => {
            let radius_i = *radius as isize;
            let radius_f = (*radius).max(1) as f32;
            for dy in -radius_i..=radius_i {
                for dx in -radius_i..=radius_i {
                    let nx = dx as f32 / radius_f;
                    let ny = dy as f32 / radius_f;
                    if nx * nx + ny * ny <= 1.0 {
                        offsets.push((dx, dy));
                    }
                }
            }
        }
        MorphologyKernel::Binary {
            width,
            height,
            anchor_x,
            anchor_y,
            values,
        } => {
            if *width == 0
                || *height == 0
                || *anchor_x >= *width
                || *anchor_y >= *height
                || values.len() != width.saturating_mul(*height)
            {
                return Err("mask ops: invalid binary morphology kernel".into());
            }
            for ky in 0..*height {
                for kx in 0..*width {
                    if values[ky * *width + kx] != 0 {
                        offsets.push((
                            kx as isize - *anchor_x as isize,
                            ky as isize - *anchor_y as isize,
                        ));
                    }
                }
            }
        }
    }
    if offsets.is_empty() {
        return Err("mask ops: a morphology kernel needs an active sample".into());
    }
    Ok(offsets)
}

fn offset_bytes(offsets: impl IntoIterator<Item = (isize, isize, i32)>) -> Vec<u8> {
    offsets
        .into_iter()
        .flat_map(|(dx, dy, e)| [dx as i32, dy as i32, e, 0])
        .flat_map(i32::to_le_bytes)
        .collect()
}

/// The mask ops with their buffers, kept across calls.
pub struct GpuMaskOps {
    kernel: ComputeKernel,
}

impl GpuMaskOps {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        let pixelwise: &[usize] = &[SRC, SRC2, DST];
        let morph: &[usize] = &[SRC, DST, TMP, OFFSETS, BUF6];
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.mask.ops",
                SOURCE,
                &[
                    ("combine", pixelwise),
                    ("arithmetic", pixelwise),
                    ("fill_region", &[SRC, DST]),
                    ("copy_region", pixelwise),
                    ("morphology", morph),
                    ("hit_or_miss", morph),
                    ("recon_classify", &[SRC, SRC2, BUF6]),
                    ("propagate_tile", &[LEVEL, BUF6, BUF7]),
                    ("recon_differs", &[SRC, SRC2, LEVEL]),
                    ("recon_differs_reduce", &[LEVEL]),
                    ("recon_emit", &[SRC, DST, LEVEL, BUF6]),
                ],
                64,
                9,
            )?,
        })
    }

    fn run_bytes(
        &mut self,
        gpu: &GpuDevice,
        params: &Params,
        entry: usize,
        a: &[u8],
        b: Option<&[u8]>,
    ) -> Result<Vec<u8>, String> {
        let n = a.len();
        if n == 0 {
            return Ok(Vec::new());
        }
        self.kernel.write(gpu, SRC, a)?;
        if let Some(b) = b {
            self.kernel.write(gpu, SRC2, b)?;
        }
        self.kernel
            .reserve(gpu, DST, n.next_multiple_of(4) as u64)?;
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[Dispatch {
                entry,
                groups: groups(n.div_ceil(4), 64),
            }],
            &[(DST, n)],
        )?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// `MaskCombine`: `op` of the two masks per pixel, 0 or 255.
    pub fn combine(
        &mut self,
        gpu: &GpuDevice,
        op: MaskCombineOp,
        width: usize,
        height: usize,
        lhs: &[u8],
        rhs: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("lhs", lhs, width, height)?;
        check_len("rhs", rhs, width, height)?;
        let code = match op {
            MaskCombineOp::And => 0,
            MaskCombineOp::Or => 1,
            MaskCombineOp::Xor => 2,
            MaskCombineOp::Subtract => 3,
            MaskCombineOp::Replace => 4,
        };
        let params = Params::new(width, height, code);
        self.run_bytes(gpu, &params, COMBINE, lhs, Some(rhs))
    }

    /// `GrayscaleArithmetic`: `op(lhs, rhs)` per pixel, thresholded to 0 or
    /// 255 when `threshold` is set.
    #[allow(clippy::too_many_arguments)]
    pub fn arithmetic(
        &mut self,
        gpu: &GpuDevice,
        op: GrayscaleArithmeticOp,
        threshold: Option<u8>,
        width: usize,
        height: usize,
        lhs: &[u8],
        rhs: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("lhs", lhs, width, height)?;
        check_len("rhs", rhs, width, height)?;
        let code = match op {
            GrayscaleArithmeticOp::AbsDiff => 0,
            GrayscaleArithmeticOp::SaturatingAdd => 1,
            GrayscaleArithmeticOp::SaturatingSubtract => 2,
            GrayscaleArithmeticOp::Min => 3,
            GrayscaleArithmeticOp::Max => 4,
        };
        let mut params = Params::new(width, height, code);
        params.args[0] = threshold.map_or(256, u32::from);
        self.run_bytes(gpu, &params, ARITHMETIC, lhs, Some(rhs))
    }

    fn region(params: &mut Params, region: Option<MaskRegion>, width: usize, height: usize) {
        let (x, y, w, h) = region.unwrap_or((0, 0, width, height));
        params.roi = [x as u32, y as u32, w as u32, h as u32];
    }

    /// `MaskFill`: `mask` with `region` (all of it when `None`) set to
    /// `value` (0, or 255 for any other value).
    pub fn fill(
        &mut self,
        gpu: &GpuDevice,
        value: u8,
        region: Option<MaskRegion>,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("mask", mask, width, height)?;
        let mut params = Params::new(width, height, 0);
        params.args[0] = if value == 0 { 0 } else { 255 };
        Self::region(&mut params, region, width, height);
        self.run_bytes(gpu, &params, FILL_REGION, mask, None)
    }

    /// `MaskCopy`: `dst` with `region` (all of it when `None`) copied from
    /// `src`.
    pub fn copy(
        &mut self,
        gpu: &GpuDevice,
        region: Option<MaskRegion>,
        width: usize,
        height: usize,
        src: &[u8],
        dst: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("src", src, width, height)?;
        check_len("dst", dst, width, height)?;
        let mut params = Params::new(width, height, 0);
        Self::region(&mut params, region, width, height);
        self.run_bytes(gpu, &params, COPY_REGION, src, Some(dst))
    }

    /// `Morphology::apply_kernel` (and `Morphology::apply`, a rectangle):
    /// `op` with the structuring element `kernel`; a rectangle runs as a
    /// row pass and a column pass.
    pub fn morphology(
        &mut self,
        gpu: &GpuDevice,
        op: MorphologyOp,
        kernel: &MorphologyKernel,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("mask", mask, width, height)?;
        let n = width * height;
        let offsets = kernel_offsets(kernel)?;
        if n == 0 {
            return Ok(Vec::new());
        }
        let rect = match kernel {
            MorphologyKernel::Rect { radius } => Some(*radius as u32),
            _ => None,
        };
        self.kernel.write(gpu, SRC, mask)?;
        let bytes = n.next_multiple_of(4) as u64;
        self.kernel.reserve(gpu, DST, bytes)?;
        self.kernel.reserve(gpu, TMP, bytes)?;
        self.kernel.reserve(gpu, BUF6, bytes)?;
        if rect.is_none() {
            self.kernel.write(
                gpu,
                OFFSETS,
                &offset_bytes(offsets.iter().map(|&(dx, dy)| (dx, dy, 0))),
            )?;
        }
        // One erosion or dilation from `input` into `output`: the offsets
        // pass, or the rectangle's two.
        let base = Params::new(width, height, 0);
        let count = offsets.len() as u32;
        // The CPU's rectangles past its fused rows keep the byte values:
        // the windows' minimum and maximum, not on or off.
        let grey = rect.is_some_and(|radius| radius > CPU_BINARY_RECT_RADIUS);
        let stage = |dilate: bool, input: u32, output: u32| -> Vec<Params> {
            let d = u32::from(dilate);
            let pass = |pass: u32, input: u32, output: u32| {
                let mut p = base;
                p.size[3] = pass + d;
                p.args = [u32::from(grey), count, input, output];
                p.extra[3] = rect.unwrap_or(0);
                p
            };
            match rect {
                Some(_) => vec![
                    pass(PASS_ROWS_ERODE, input, BUF_ROWS),
                    pass(PASS_COLUMNS_ERODE, BUF_ROWS, output),
                ],
                None => vec![pass(PASS_OFFSETS_ERODE, input, output)],
            }
        };
        let subtract = |first: u32, second: u32| {
            let mut p = base;
            p.size[3] = PASS_SUBTRACT;
            p.args = [0, second, first, BUF_DST];
            p
        };
        let passes: Vec<Params> = match op {
            MorphologyOp::Erode => stage(false, BUF_SRC, BUF_DST),
            MorphologyOp::Dilate => stage(true, BUF_SRC, BUF_DST),
            MorphologyOp::Open => [
                stage(false, BUF_SRC, BUF_TMP),
                stage(true, BUF_TMP, BUF_DST),
            ]
            .concat(),
            MorphologyOp::Close => [
                stage(true, BUF_SRC, BUF_TMP),
                stage(false, BUF_TMP, BUF_DST),
            ]
            .concat(),
            MorphologyOp::Gradient => [
                stage(false, BUF_SRC, BUF_TMP),
                stage(true, BUF_SRC, BUF_DST),
                vec![subtract(BUF_DST, BUF_TMP)],
            ]
            .concat(),
            MorphologyOp::TopHat => [
                stage(false, BUF_SRC, BUF_TMP),
                stage(true, BUF_TMP, BUF_DST),
                vec![subtract(BUF_SRC, BUF_DST)],
            ]
            .concat(),
            MorphologyOp::BlackHat => [
                stage(true, BUF_SRC, BUF_TMP),
                stage(false, BUF_TMP, BUF_DST),
                vec![subtract(BUF_DST, BUF_SRC)],
            ]
            .concat(),
        };
        let blocks: Vec<Vec<u8>> = passes.iter().map(Params::bytes).collect();
        let dispatches: Vec<Dispatch> = passes
            .iter()
            .map(|_| Dispatch {
                entry: MORPHOLOGY,
                groups: groups(n.div_ceil(4), 64),
            })
            .collect();
        let read = self
            .kernel
            .run_blocks(gpu, 8, &blocks, &dispatches, &[(DST, n)])?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// `HitOrMiss`: 255 where every foreground cell of `kernel` is on and
    /// every background cell off (pixels outside the image are off).
    pub fn hit_or_miss(
        &mut self,
        gpu: &GpuDevice,
        kernel: &HitOrMissKernel,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("mask", mask, width, height)?;
        if kernel.width == 0
            || kernel.height == 0
            || kernel.anchor_x >= kernel.width
            || kernel.anchor_y >= kernel.height
            || kernel.values.len() != kernel.width * kernel.height
        {
            return Err("mask ops: invalid hit-or-miss kernel".into());
        }
        let mut offsets = Vec::new();
        for ky in 0..kernel.height {
            for kx in 0..kernel.width {
                let expected = match kernel.values[ky * kernel.width + kx] {
                    HitOrMissValue::Any => continue,
                    HitOrMissValue::Foreground => 1,
                    HitOrMissValue::Background => 2,
                };
                offsets.push((
                    kx as isize - kernel.anchor_x as isize,
                    ky as isize - kernel.anchor_y as isize,
                    expected,
                ));
            }
        }
        let count = offsets.len() as u32;
        if !offsets.is_empty() {
            self.kernel.write(gpu, OFFSETS, &offset_bytes(offsets))?;
        }
        let n = width * height;
        self.kernel
            .reserve(gpu, TMP, n.next_multiple_of(4) as u64)?;
        self.kernel
            .reserve(gpu, BUF6, n.next_multiple_of(4) as u64)?;
        let mut params = Params::new(width, height, 0);
        params.args[1] = count;
        self.run_bytes(gpu, &params, HIT_OR_MISS, mask, None)
    }

    /// `MorphologicalReconstruction`: the parts of `mask` connected (by
    /// `connectivity`) to `marker`'s pixels on in both, 0 or 255; the
    /// marker itself when it equals the mask.
    pub fn reconstruct(
        &mut self,
        gpu: &GpuDevice,
        connectivity: Connectivity,
        width: usize,
        height: usize,
        marker: &[u8],
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("marker", marker, width, height)?;
        check_len("mask", mask, width, height)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        self.kernel.write(gpu, SRC, marker)?;
        self.kernel.write(gpu, SRC2, mask)?;
        self.kernel
            .reserve(gpu, DST, n.next_multiple_of(4) as u64)?;
        self.kernel.reserve(gpu, BUF6, 4 * n as u64)?;
        self.kernel.reserve(gpu, BUF7, 4 * n as u64)?;
        let tiles = width.div_ceil(SIDE) * height.div_ceil(SIDE);
        let words = n.div_ceil(4);
        let differ_groups = words.div_ceil(256);
        let flags = PASSES * tiles;
        self.kernel
            .reserve(gpu, LEVEL, 4 * (flags + 1 + differ_groups) as u64)?;
        let connectivity = match connectivity {
            Connectivity::Four => 4,
            Connectivity::Eight => 8,
        };
        let base = Params::new(width, height, 0);
        let pass = |p: usize| {
            let mut params = base;
            params.extra = [(p % 2) as u32, (p * tiles) as u32, connectivity, 0];
            params.bytes()
        };
        propagate(
            &mut self.kernel,
            gpu,
            (base.bytes(), RECON_CLASSIFY, groups(n, 64)),
            PROPAGATE,
            tiles,
            pass,
        )?;
        let mut tail = base;
        tail.args = [flags as u32, differ_groups as u32, 0, 0];
        let tail = tail.bytes();
        let read = self.kernel.run_blocks(
            gpu,
            8,
            &[tail.clone(), tail.clone(), tail],
            &[
                Dispatch {
                    entry: RECON_DIFFERS,
                    groups: differ_groups as u32,
                },
                Dispatch {
                    entry: RECON_DIFFERS_REDUCE,
                    groups: 1,
                },
                Dispatch {
                    entry: RECON_EMIT,
                    groups: groups(words, 64),
                },
            ],
            &[(DST, n)],
        )?;
        Ok(read.into_iter().next().unwrap_or_default())
    }
}
