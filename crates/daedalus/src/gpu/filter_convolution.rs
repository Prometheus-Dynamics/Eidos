//! `filter.convolution` on the GPU (`shaders/filter_convolution.wgsl`):
//! `ConvolveLuma` and `ConvolveLumaF32` on any luma layout, each tap read
//! through the border rule. The f32 form accumulates the CPU's unfused f32
//! sum and maps it through its fused `mul_add` (scale, offset) in integers,
//! exact at every border and kernel. `tests/backend_conformance.rs` holds
//! both to the eidos-filter op, byte for byte; written, untested on board.

use eidos_filter::{BorderMode, ConvolutionConfig, F32KernelConfig, KernelNormalization};

use super::filter_common::{LUMA, PARAMS_LEN, Params, SRC, groups, upload_luma};
use super::kernel::{ComputeKernel, Dispatch, f32_bytes};
use super::{GpuDevice, LumaImage};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/luma_source.wgsl"),
    include_str!("shaders/filter_convolution.wgsl")
);

const DST: usize = 2;
const KERNEL_I: usize = 3;
const KERNEL_F: usize = 4;

const DECODE: usize = 0;
const CONVOLVE_INT: usize = 1;
const CONVOLVE_F32: usize = 2;

/// The bound of the CPU's f32 weighted sum past which it may overflow to
/// infinity; the GPU kernel works in finite values only (the CPU's lane
/// route draws the same line: `f32_vector_route`).
const F32_SUM_BOUND: f64 = f32::MAX as f64 / 2.0;

/// `filter.convolution`'s kernels with their buffers, kept across calls.
pub struct GpuConvolution {
    kernel: ComputeKernel,
}

impl GpuConvolution {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.filter.convolution",
                SOURCE,
                &[
                    ("decode_luma", &[SRC, LUMA]),
                    ("convolve_int", &[LUMA, DST, KERNEL_I]),
                    ("convolve_f32", &[LUMA, DST, KERNEL_F]),
                ],
                PARAMS_LEN,
                5,
            )?,
        })
    }

    fn run(
        &mut self,
        gpu: &GpuDevice,
        params: &Params,
        n: usize,
        entry: usize,
    ) -> Result<Vec<u8>, String> {
        let words = n.div_ceil(4);
        self.kernel.reserve(gpu, LUMA, 4 * words as u64)?;
        self.kernel.reserve(gpu, DST, 4 * words as u64)?;
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[
                Dispatch {
                    entry: DECODE,
                    groups: groups(words, 64),
                },
                Dispatch {
                    entry,
                    groups: groups(words, 64),
                },
            ],
            &[(DST, n)],
        )?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// `ConvolveLuma::apply`. An invalid kernel, or a read outside the image
    /// under [`BorderMode::Skip`], is `Err` as on the CPU.
    pub fn convolve_luma(
        &mut self,
        gpu: &GpuDevice,
        config: ConvolutionConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        check_int_kernel(config)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if config.border == BorderMode::Skip && (config.width > 1 || config.height > 1) {
            return Err("convolve_luma: sample skipped by border policy".to_string());
        }
        let divisor = if config.normalization == KernelNormalization::Sum {
            config.kernel.iter().map(|&v| i32::from(v)).sum()
        } else {
            config.divisor
        };
        let mut params = Params::new(width, height, config.border);
        params.args = [
            config.width as u32,
            config.height as u32,
            (config.width / 2) as u32,
            (config.height / 2) as u32,
        ];
        params.extra[0] = divisor as u32;
        params.extra[1] = config.offset as u32;
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        let weights: Vec<i32> = config.kernel.iter().map(|&v| i32::from(v)).collect();
        let bytes: Vec<u8> = weights.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.kernel.write(gpu, KERNEL_I, &bytes)?;
        self.run(gpu, &params, n, CONVOLVE_INT)
    }

    /// `ConvolveLumaF32::apply`. `Err` for what the CPU refuses, and for a
    /// kernel whose weighted sum could overflow to infinity (the shader's
    /// sum is finite; the CPU's scalar route carries such a sum through
    /// infinity and NaN).
    pub fn convolve_luma_f32(
        &mut self,
        gpu: &GpuDevice,
        config: &F32KernelConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        check_f32_kernel(config)?;
        let bound: f64 = config
            .kernel
            .iter()
            .map(|weight| f64::from(weight.abs()) * 255.0)
            .sum();
        if bound >= F32_SUM_BOUND {
            return Err("convolve_luma_f32: the weighted sum could overflow".to_string());
        }
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if config.border == BorderMode::Skip && (config.width > 1 || config.height > 1) {
            return Err("convolve_luma_f32: sample skipped by border policy".to_string());
        }
        let mut params = Params::new(width, height, config.border);
        params.args = [
            config.width as u32,
            config.height as u32,
            config.anchor_x as u32,
            config.anchor_y as u32,
        ];
        params.fargs = [0.0, config.scale, config.offset, 0.0];
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        self.kernel
            .write(gpu, KERNEL_F, &f32_bytes(&config.kernel))?;
        self.run(gpu, &params, n, CONVOLVE_F32)
    }
}

fn check_int_kernel(config: ConvolutionConfig) -> Result<(), String> {
    if config.width == 0
        || config.height == 0
        || config.kernel.len() != config.width * config.height
    {
        return Err("convolve_luma: kernel dimensions must match kernel data".to_string());
    }
    if config.width.is_multiple_of(2) || config.height.is_multiple_of(2) {
        return Err("convolve_luma: kernel dimensions must be odd".to_string());
    }
    if config.normalization == KernelNormalization::Sum {
        let sum: i32 = config.kernel.iter().map(|&v| i32::from(v)).sum();
        if sum == 0 {
            return Err("convolve_luma: sum-normalized kernel must have non-zero sum".to_string());
        }
    } else if config.divisor == 0 {
        return Err("convolve_luma: divisor must be non-zero".to_string());
    }
    Ok(())
}

fn check_f32_kernel(config: &F32KernelConfig) -> Result<(), String> {
    if config.width == 0
        || config.height == 0
        || config.anchor_x >= config.width
        || config.anchor_y >= config.height
        || config.kernel.len() != config.width.saturating_mul(config.height)
    {
        return Err(
            "convolve_luma_f32: kernel dimensions must match kernel data and anchor".to_string(),
        );
    }
    if !config.scale.is_finite() || !config.offset.is_finite() {
        return Err("convolve_luma_f32: scale and offset must be finite".to_string());
    }
    if config.kernel.iter().any(|value| !value.is_finite()) {
        return Err("convolve_luma_f32: kernel values must be finite".to_string());
    }
    Ok(())
}
