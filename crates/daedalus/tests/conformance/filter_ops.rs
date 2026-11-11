//! The `filter.convolution`, `filter.edges` and `filter.pyramid` cases: each
//! eidos-filter op on frames of every luma layout (the reference and this
//! build's CPU path, tight and strided), and its GPU path, byte for byte.
//! An input's own grey image runs the op's full parameter list; the other
//! layouts run the first parameters at the sizes where they exist. A
//! parameter both paths must refuse (a read outside the image under `Skip`)
//! compares equal as the [`REFUSED`] marker, so nothing is skipped.

use eidos_core::FrameLease;
use eidos_filter::{
    BorderMode, Canny, CannyAperture, CannyConfig, ConvolutionConfig, ConvolveLuma,
    ConvolveLumaF32, DifferenceOfGaussians, DifferenceOfGaussiansConfig, EdgeArgs, EdgeConfig,
    EdgeFrame, EdgeKernel, EdgeLuma, EdgeToEdgeArgs, F32KernelConfig, F32KernelPlan,
    FrameToFrameArgs, FrameToOwnedPyramidArgs, GradientOutput, GradientOutputArgs, ImagePyramid,
    ImagePyramidConfig, KernelNormalization, LaplacianOfGaussian, LaplacianOfGaussianConfig,
    LumaFrame, NonMaxSuppression, NonMaxSuppressionConfig, SobelEdges,
};

use super::motion::{Layout, both_routes, frame_of, grey_of, layout_bytes, tight_bytes, xorshift};
use super::{Input, Output, texture};

#[cfg(feature = "gpu")]
use eidos_daedalus::gpu::{GpuConvolution, GpuEdges, GpuImagePyramid, LumaImage};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

const REFUSED: u8 = 0xee;

const SIZES: [(usize, usize); 10] = [
    (1, 1),
    (3, 1),
    (1, 5),
    (2, 2),
    (3, 3),
    (4, 3),
    (5, 4),
    (17, 9),
    (64, 1),
    (130, 37),
];

/// The largest input of each kind runs grey only, to keep the CPU half lean
/// under qemu; the sizes above carry the layouts.
const LARGE: [(usize, usize); 2] = [(211, 97), (320, 200)];

/// Noise and a smooth scene at the small sizes, one of each large size.
/// [`filter_inputs`] and a saturated image, where a Gaussian's sums are
/// largest (the LoG and DoG cases).
pub(super) fn gaussian_edge_inputs() -> Vec<Input> {
    let mut out = filter_inputs();
    out.push(Input::grey("white 11x9".into(), 11, 9, vec![255; 11 * 9]));
    out
}

pub(super) fn filter_inputs() -> Vec<Input> {
    let mut seed = 0x51ed_270b_9d3a_4c71u64;
    let mut out = Vec::new();
    let scene = |w: usize, h: usize| -> Vec<u8> {
        (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f64, (i / w) as f64);
                (texture(x * 0.7, y * 0.7) * 2.0).clamp(0.0, 255.0) as u8
            })
            .collect()
    };
    for &(w, h) in &SIZES {
        let noise: Vec<u8> = (0..w * h)
            .map(|_| (xorshift(&mut seed) >> 16) as u8)
            .collect();
        let mut input = Input::grey(format!("noise {w}x{h}"), w, h, noise);
        input.others.push(
            (0..w * h)
                .map(|_| (xorshift(&mut seed) >> 24) as u8)
                .collect(),
        );
        out.push(input);
        let mut input = Input::grey(format!("scene {w}x{h}"), w, h, scene(w, h));
        input.others.push(
            (0..w * h)
                .map(|_| (xorshift(&mut seed) >> 24) as u8)
                .collect(),
        );
        out.push(input);
    }
    for (i, &(w, h)) in LARGE.iter().enumerate() {
        let grey = if i == 0 {
            (0..w * h)
                .map(|_| (xorshift(&mut seed) >> 16) as u8)
                .collect()
        } else {
            scene(w, h)
        };
        let mut input = Input::grey(format!("large {w}x{h}"), w, h, grey);
        input.others.push(
            (0..w * h)
                .map(|_| (xorshift(&mut seed) >> 24) as u8)
                .collect(),
        );
        out.push(input);
    }
    out
}

/// A frame of an input: its own grey image, or a noise frame of a layout at
/// the size that layout exists.
pub(super) struct Variant {
    pub(super) layout: Layout,
    pub(super) w: usize,
    pub(super) h: usize,
    pub(super) bytes: Vec<u8>,
    pub(super) full: bool,
}

const LAYOUTS: [Layout; 8] = [
    Layout::Rgb,
    Layout::Bgr,
    Layout::Rgba,
    Layout::Bgra,
    Layout::Yuyv,
    Layout::Uyvy,
    Layout::Nv12,
    Layout::R8,
];

pub(super) fn variants(input: &Input) -> Vec<Variant> {
    let mut out = vec![Variant {
        layout: Layout::Grey,
        w: input.width,
        h: input.height,
        bytes: input.grey.clone(),
        full: true,
    }];
    if input.width * input.height <= 130 * 37 {
        let mut seed = (input.width as u64) << 32 | input.height as u64 | 0x51;
        for layout in LAYOUTS {
            let (w, h) = layout.size(input.width, input.height);
            out.push(Variant {
                layout,
                w,
                h,
                bytes: layout_bytes(layout, w, h, &mut seed),
                full: false,
            });
        }
    }
    out
}

/// The parameters of an input's variant: all of them for its own image,
/// the first two for a layout variant.
pub(super) fn cases<P: Clone>(variant: &Variant, params: &[P]) -> Vec<P> {
    let take = if variant.full { params.len() } else { 2 };
    params[..take.min(params.len())].to_vec()
}

pub(super) fn frame_for(variant: &Variant, pad: usize) -> FrameLease {
    frame_of(variant.layout, variant.w, variant.h, &variant.bytes, pad)
}

pub(super) fn outcome(result: Result<Vec<u8>, impl core::fmt::Debug>) -> Vec<u8> {
    result.unwrap_or_else(|_| vec![REFUSED])
}

fn edge_dst(w: usize, h: usize, pad: usize) -> EdgeFrame {
    EdgeFrame::from_frame_unchecked(grey_of(&vec![0; w * h], w, h, pad))
}

pub(super) fn luma_dst(w: usize, h: usize, pad: usize) -> LumaFrame {
    LumaFrame::from_frame_unchecked(grey_of(&vec![0; w * h], w, h, pad))
}

#[cfg(feature = "gpu")]
pub(super) fn luma_image(variant: &Variant) -> LumaImage<'_> {
    LumaImage {
        kind: variant.layout.kind(),
        data: &variant.bytes,
    }
}

// ----------------------------------------------------------------- convolution

const BORDERS: [BorderMode; 6] = [
    BorderMode::Clamp,
    BorderMode::Reflect101,
    BorderMode::Mirror,
    BorderMode::Repeat,
    BorderMode::Constant(9),
    BorderMode::Transparent,
];

static SHARPEN: [i16; 9] = [0, -1, 0, -1, 5, -1, 0, -1, 0];
static BLUR3: [i16; 9] = [1, 2, 1, 2, 4, 2, 1, 2, 1];
static EMBOSS3: [i16; 9] = [-2, -1, 0, -1, 1, 1, 0, 1, 2];
static LAP3: [i16; 9] = [1, 1, 1, 1, -8, 1, 1, 1, 1];
static STRONG3: [i16; 9] = [30000, -30000, 12, 7, 0, -30000, 30000, 1, -5];
static BOX5: [i16; 25] = [1; 25];
static WEIGHTED5: [i16; 25] = [
    1, 4, 7, 4, 1, 4, 16, 26, 16, 4, 7, 26, 41, 26, 7, 4, 16, 26, 16, 4, 1, 4, 7, 4, 1,
];
static WIDE7X3: [i16; 21] = [
    1, -2, 3, -4, 5, -6, 7, -8, 9, -10, 11, -12, 13, -14, 15, -16, 17, -18, 19, -20, 21,
];
static ONE: [i16; 1] = [3];

fn int_config(
    kernel: &'static [i16],
    width: usize,
    height: usize,
    divisor: i32,
    offset: i32,
    border: BorderMode,
    normalization: KernelNormalization,
) -> ConvolutionConfig {
    ConvolutionConfig {
        kernel,
        width,
        height,
        divisor,
        offset,
        border,
        normalization,
    }
}

fn int_configs() -> Vec<ConvolutionConfig> {
    use KernelNormalization::{None as NoNorm, Sum};
    let mut out = vec![
        int_config(&SHARPEN, 3, 3, 1, 0, BorderMode::Clamp, NoNorm),
        int_config(&BLUR3, 3, 3, 16, 0, BorderMode::Reflect101, Sum),
        int_config(&BLUR3, 3, 3, 16, 0, BorderMode::Clamp, Sum),
        int_config(&EMBOSS3, 3, 3, 3, 7, BorderMode::Clamp, NoNorm),
        int_config(&EMBOSS3, 3, 3, -2, 128, BorderMode::Clamp, NoNorm),
        int_config(&LAP3, 3, 3, 1, 128, BorderMode::Clamp, NoNorm),
        int_config(&STRONG3, 3, 3, 777, -3, BorderMode::Clamp, NoNorm),
        int_config(&BOX5, 5, 5, 25, 0, BorderMode::Clamp, NoNorm),
        int_config(&WEIGHTED5, 5, 5, 1, 0, BorderMode::Clamp, Sum),
        int_config(&WIDE7X3, 7, 3, 9, -1, BorderMode::Clamp, NoNorm),
        int_config(&ONE, 1, 1, 2, -1, BorderMode::Clamp, NoNorm),
        // Reads nothing outside the image, so Skip succeeds on the CPU.
        int_config(&ONE, 1, 1, 1, 0, BorderMode::Skip, NoNorm),
        // A wider kernel under Skip fails on the CPU, and on the GPU.
        int_config(&BLUR3, 3, 3, 16, 0, BorderMode::Skip, Sum),
    ];
    for border in BORDERS {
        out.push(int_config(&WEIGHTED5, 5, 5, 3, -7, border, NoNorm));
        out.push(int_config(&EMBOSS3, 3, 3, 1, 128, border, NoNorm));
    }
    out
}

pub(super) fn convolve_int_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &int_configs()) {
            out.extend(both_routes(|pad| {
                let src = frame_for(&variant, pad);
                let mut dst = luma_dst(variant.w, variant.h, pad);
                let result = ConvolveLuma::new(config).apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                });
                outcome(result.map(|_| tight_bytes(dst.as_frame(), variant.w, variant.h)))
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn convolve_int_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuConvolution::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &int_configs()) {
            out.extend(outcome(gpu.convolve_luma(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}

fn f32_kernel(
    kernel: Vec<f32>,
    width: usize,
    height: usize,
    anchor: (usize, usize),
    scale: f32,
    offset: f32,
    border: BorderMode,
) -> F32KernelConfig {
    F32KernelConfig {
        kernel,
        width,
        height,
        anchor_x: anchor.0,
        anchor_y: anchor.1,
        scale,
        offset,
        border,
    }
}

fn f32_configs() -> Vec<F32KernelConfig> {
    use BorderMode::{Clamp, Constant, Mirror, Reflect101, Repeat, Skip, Transparent};
    let sharpen = vec![0.0, -1.0, 0.0, -1.0, 5.0, -1.0, 0.0, -1.0, 0.0];
    let emboss = vec![-2.0, -1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 2.0];
    let fractional = vec![
        0.0625, 0.125, 0.0625, 0.125, 0.25, 0.125, 0.0625, 0.125, 0.0625,
    ];
    let thirds: Vec<f32> = (0..9).map(|i| (i as f32 - 4.0) / 3.0).collect();
    let gauss5: Vec<f32> = [1.0, 4.0, 6.0, 4.0, 1.0]
        .into_iter()
        .flat_map(|a: f32| [1.0, 4.0, 6.0, 4.0, 1.0].map(|b: f32| a * b / 256.0))
        .collect();
    let tall: Vec<f32> = vec![1.0 / 19.0; 19];
    let mut out = vec![
        // A cross sharpen and an emboss: the exact integer routes.
        f32_kernel(sharpen, 3, 3, (1, 1), 1.0, 0.0, Clamp),
        f32_kernel(emboss.clone(), 3, 3, (1, 1), 1.0, 128.0, Clamp),
        f32_kernel(fractional.clone(), 3, 3, (1, 1), 1.0, 0.0, Clamp),
        // Ties: an integer-and-a-half output from an exact sum.
        f32_kernel(vec![0.5; 9], 3, 3, (1, 1), 1.0, 0.0, Clamp),
        f32_kernel(vec![0.5; 9], 3, 3, (1, 1), 1.0, 0.25, Reflect101),
        f32_kernel(thirds.clone(), 3, 3, (1, 1), 1.0 / 3.0, 0.1, Clamp),
        f32_kernel(gauss5.clone(), 5, 5, (2, 2), 1.0, 0.5, Clamp),
        f32_kernel(gauss5.clone(), 5, 5, (0, 4), 0.75, -3.25, Clamp),
        // An even width with a corner anchor.
        f32_kernel(vec![0.5, 0.25, -0.25, 1.5], 4, 1, (3, 0), 1.0, 0.125, Clamp),
        f32_kernel(
            vec![0.5, 0.25, -0.25, 1.5],
            2,
            2,
            (1, 0),
            2.0,
            1.0,
            Reflect101,
        ),
        // Taller than the vector route takes.
        f32_kernel(tall, 1, 19, (0, 9), 1.0, 0.0, Clamp),
        // Magnitudes whose product and offset cancel far from 1.
        f32_kernel(
            vec![1e9, -1e9, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            3,
            3,
            (1, 1),
            1.0,
            -1e9,
            Clamp,
        ),
        f32_kernel(vec![1e20; 9], 3, 3, (1, 1), 1e-20, -1e20, Clamp),
        f32_kernel(vec![1e30; 9], 3, 3, (1, 1), 1e8, 0.0, Clamp),
        f32_kernel(vec![1e-30; 9], 3, 3, (1, 1), 1e30, 0.0625, Clamp),
        // Reads nothing outside the image under Skip.
        f32_kernel(vec![1.5], 1, 1, (0, 0), 0.5, 0.25, Skip),
        // Reads outside it and is refused on both paths.
        f32_kernel(fractional, 3, 3, (1, 1), 1.0, 0.0, Skip),
    ];
    for border in [Reflect101, Mirror, Repeat, Constant(9), Transparent] {
        out.push(f32_kernel(gauss5.clone(), 5, 5, (2, 2), 1.0, 0.5, border));
        out.push(f32_kernel(thirds.clone(), 3, 3, (1, 1), 2.5, -1.75, border));
    }
    out
}

pub(super) fn convolve_f32_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &f32_configs()) {
            out.extend(both_routes(|pad| {
                let src = frame_for(&variant, pad);
                let mut dst = luma_dst(variant.w, variant.h, pad);
                let plan = F32KernelPlan::new(config.clone()).expect("plan");
                let result = ConvolveLumaF32::new(plan).apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                });
                outcome(result.map(|_| tight_bytes(dst.as_frame(), variant.w, variant.h)))
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn convolve_f32_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuConvolution::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &f32_configs()) {
            out.extend(outcome(gpu.convolve_luma_f32(
                device,
                &config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    // A sum that could overflow to infinity is refused, not diverged on.
    let huge = f32_kernel(vec![1e38; 9], 3, 3, (1, 1), 1.0, 0.0, BorderMode::Clamp);
    let image = LumaImage {
        kind: eidos_frame::LumaSourceKind::Native,
        data: &input.grey,
    };
    assert!(
        gpu.convolve_luma_f32(device, &huge, image, input.width, input.height)
            .is_err(),
        "a kernel past the finite bound must be refused"
    );
    Output::Bytes(out)
}

// ------------------------------------------------------------------- pyramid

fn pyramid_cpu_levels(variant: &Variant, levels: usize, border: BorderMode, pad: usize) -> Vec<u8> {
    let src = frame_for(variant, pad);
    let result = ImagePyramid::new(ImagePyramidConfig { levels, border })
        .apply(FrameToOwnedPyramidArgs { src: &src });
    outcome(result.map(|output| {
        let mut out = vec![output.levels.len() as u8];
        for level in &output.levels {
            let d = level.as_frame().descriptor();
            out.extend((d.width as u16).to_le_bytes());
            out.extend((d.height as u16).to_le_bytes());
            out.extend(tight_bytes(
                level.as_frame(),
                d.width as usize,
                d.height as usize,
            ));
        }
        out
    }))
}

fn pyramid_cases() -> Vec<(usize, BorderMode)> {
    let mut out = vec![(3, BorderMode::Clamp), (3, BorderMode::Reflect101)];
    for levels in [1, 2, 5, 16] {
        out.push((levels, BorderMode::Clamp));
    }
    for border in [
        BorderMode::Mirror,
        BorderMode::Repeat,
        BorderMode::Constant(9),
        BorderMode::Transparent,
        BorderMode::Skip,
    ] {
        out.push((4, border));
    }
    out
}

pub(super) fn pyramid_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for (levels, border) in cases(&variant, &pyramid_cases()) {
            out.extend(both_routes(|pad| {
                pyramid_cpu_levels(&variant, levels, border, pad)
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn pyramid_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuImagePyramid::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for (levels, border) in cases(&variant, &pyramid_cases()) {
            let result = gpu.build(
                device,
                levels,
                border,
                luma_image(&variant),
                variant.w,
                variant.h,
            );
            out.extend(outcome(result.map(|output| {
                let mut bytes = vec![output.len() as u8];
                for (w, h, data) in output {
                    bytes.extend((w as u16).to_le_bytes());
                    bytes.extend((h as u16).to_le_bytes());
                    bytes.extend(data);
                }
                bytes
            })));
        }
    }
    Output::Bytes(out)
}

// --------------------------------------------------------------------- edges

fn edge_cases(kernels: &[EdgeKernel]) -> Vec<EdgeConfig> {
    let mut out = Vec::new();
    for &kernel in kernels {
        out.push(EdgeConfig {
            kernel,
            border: BorderMode::Clamp,
        });
    }
    for &kernel in kernels {
        for border in [
            BorderMode::Reflect101,
            BorderMode::Mirror,
            BorderMode::Repeat,
            BorderMode::Constant(9),
            BorderMode::Transparent,
            BorderMode::Skip,
        ] {
            out.push(EdgeConfig { kernel, border });
        }
    }
    out
}

const ALL_EDGES: [EdgeKernel; 5] = [
    EdgeKernel::Sobel,
    EdgeKernel::Prewitt,
    EdgeKernel::Scharr,
    EdgeKernel::Laplacian,
    EdgeKernel::Roberts,
];

fn edge_cpu_bytes(variant: &Variant, config: EdgeConfig, pad: usize) -> Vec<u8> {
    let src = frame_for(variant, pad);
    let mut dst = edge_dst(variant.w, variant.h, pad);
    let result = EdgeLuma::new(config).apply(EdgeArgs {
        src: &src,
        dst: &mut dst,
    });
    outcome(result.map(|_| tight_bytes(dst.as_frame(), variant.w, variant.h)))
}

fn edge_output(input: &Input, config_list: Vec<EdgeConfig>) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &config_list) {
            out.extend(both_routes(|pad| edge_cpu_bytes(&variant, config, pad)));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn edge_gpu_output(device: &Device, input: &Input, config_list: Vec<EdgeConfig>) -> Output {
    let mut gpu = GpuEdges::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &config_list) {
            out.extend(outcome(gpu.edge_luma(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}

pub(super) fn edge_luma_cpu(input: &Input) -> Output {
    edge_output(input, edge_cases(&ALL_EDGES))
}

#[cfg(feature = "gpu")]
pub(super) fn edge_luma_gpu(device: &Device, input: &Input) -> Output {
    edge_gpu_output(device, input, edge_cases(&ALL_EDGES))
}

fn single(kernel: EdgeKernel) -> Vec<EdgeConfig> {
    vec![
        EdgeConfig {
            kernel,
            border: BorderMode::Clamp,
        },
        EdgeConfig {
            kernel,
            border: BorderMode::Reflect101,
        },
    ]
}

pub(super) fn sobel_edges_cpu(input: &Input) -> Output {
    // `SobelEdges` is `EdgeLuma` with a Sobel Clamp config.
    let mut out = Vec::new();
    for variant in variants(input) {
        out.extend(both_routes(|pad| {
            let src = frame_for(&variant, pad);
            let mut dst = edge_dst(variant.w, variant.h, pad);
            SobelEdges::new()
                .apply(EdgeArgs {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("sobel");
            tight_bytes(dst.as_frame(), variant.w, variant.h)
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn sobel_edges_gpu(device: &Device, input: &Input) -> Output {
    edge_gpu_output(device, input, vec![EdgeConfig::sobel()])
}

pub(super) fn scharr_edges_cpu(input: &Input) -> Output {
    edge_output(input, single(EdgeKernel::Scharr))
}

#[cfg(feature = "gpu")]
pub(super) fn scharr_edges_gpu(device: &Device, input: &Input) -> Output {
    edge_gpu_output(device, input, single(EdgeKernel::Scharr))
}

pub(super) fn prewitt_edges_cpu(input: &Input) -> Output {
    edge_output(input, single(EdgeKernel::Prewitt))
}

#[cfg(feature = "gpu")]
pub(super) fn prewitt_edges_gpu(device: &Device, input: &Input) -> Output {
    edge_gpu_output(device, input, single(EdgeKernel::Prewitt))
}

const GRADIENT_KERNELS: [EdgeKernel; 3] =
    [EdgeKernel::Sobel, EdgeKernel::Prewitt, EdgeKernel::Scharr];

fn gradient_cases() -> Vec<(EdgeConfig, bool)> {
    let mut out = Vec::new();
    for kernel in GRADIENT_KERNELS {
        for orientation in [true, false] {
            out.push((
                EdgeConfig {
                    kernel,
                    border: BorderMode::Clamp,
                },
                orientation,
            ));
        }
    }
    for border in [
        BorderMode::Reflect101,
        BorderMode::Constant(9),
        BorderMode::Mirror,
        BorderMode::Transparent,
        BorderMode::Repeat,
        BorderMode::Skip,
    ] {
        for kernel in GRADIENT_KERNELS {
            out.push((EdgeConfig { kernel, border }, true));
        }
    }
    // Non-directional kernels are refused on both paths.
    for kernel in [EdgeKernel::Laplacian, EdgeKernel::Roberts] {
        out.push((
            EdgeConfig {
                kernel,
                border: BorderMode::Clamp,
            },
            true,
        ));
    }
    out
}

fn gradient_cpu_case(
    variant: &Variant,
    config: EdgeConfig,
    orientation: bool,
    pad: usize,
) -> Vec<u8> {
    let src = frame_for(variant, pad);
    let mut magnitude = edge_dst(variant.w, variant.h, pad);
    let mut orient = luma_dst(variant.w, variant.h, pad);
    let result = GradientOutput::new(config).apply(GradientOutputArgs {
        src: &src,
        magnitude: &mut magnitude,
        orientation: if orientation { Some(&mut orient) } else { None },
    });
    outcome(result.map(|_| {
        let mut bytes = tight_bytes(magnitude.as_frame(), variant.w, variant.h);
        if orientation {
            bytes.extend(tight_bytes(orient.as_frame(), variant.w, variant.h));
        }
        bytes
    }))
}

pub(super) fn gradient_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for (config, orientation) in cases(&variant, &gradient_cases()) {
            out.extend(both_routes(|pad| {
                gradient_cpu_case(&variant, config, orientation, pad)
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn gradient_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuEdges::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for (config, orientation) in cases(&variant, &gradient_cases()) {
            let result = gpu.gradient_output(
                device,
                config,
                orientation,
                luma_image(&variant),
                variant.w,
                variant.h,
            );
            out.extend(outcome(result.map(|images| {
                let mut bytes = images.magnitude;
                if let Some(angle) = images.orientation {
                    bytes.extend(angle);
                }
                bytes
            })));
        }
    }
    Output::Bytes(out)
}

fn canny_cases() -> Vec<CannyConfig> {
    let config = |low, high, aperture, l2_gradient| CannyConfig {
        low_threshold: low,
        high_threshold: high,
        aperture,
        l2_gradient,
    };
    use CannyAperture::{Scharr, Sobel};
    vec![
        config(50.0, 150.0, Sobel, false),
        config(30.0, 90.0, Scharr, true),
        config(50.0, 150.0, Sobel, true),
        config(0.0, 0.0, Sobel, false),
        config(200.0, 50.0, Sobel, false),
        config(30.5, 90.25, Sobel, true),
        config(100.0, 400.0, Scharr, false),
        config(100_000.0, 300_000.0, Scharr, true),
        config(20.0, 1e9, Sobel, false),
        config(10.0, 20.0, Scharr, false),
    ]
}

pub(super) fn canny_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &canny_cases()) {
            out.extend(both_routes(|pad| {
                let src = frame_for(&variant, pad);
                let mut dst = edge_dst(variant.w, variant.h, pad);
                let result = Canny::new(config).apply(EdgeArgs {
                    src: &src,
                    dst: &mut dst,
                });
                outcome(result.map(|_| tight_bytes(dst.as_frame(), variant.w, variant.h)))
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn canny_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuEdges::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &canny_cases()) {
            out.extend(outcome(gpu.canny(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}

fn log_cases() -> Vec<LaplacianOfGaussianConfig> {
    let config = |radius, border| LaplacianOfGaussianConfig { radius, border };
    vec![
        config(1, BorderMode::Clamp),
        config(2, BorderMode::Reflect101),
        config(3, BorderMode::Clamp),
        config(2, BorderMode::Clamp),
        config(0, BorderMode::Skip),
        config(3, BorderMode::Mirror),
        config(1, BorderMode::Repeat),
        config(4, BorderMode::Constant(9)),
        config(5, BorderMode::Transparent),
        config(6, BorderMode::Reflect101),
        config(2, BorderMode::Skip),
        // Past radius 6 the blur is the Gaussian's exact route (u32 sums
        // would overflow on bright images).
        config(7, BorderMode::Clamp),
        config(8, BorderMode::Reflect101),
        config(15, BorderMode::Constant(255)),
        config(16, BorderMode::Transparent),
        config(31, BorderMode::Mirror),
        config(9, BorderMode::Skip),
        // Past the exact Gaussian's radius: refused, as GaussianBlur is.
        config(64, BorderMode::Clamp),
    ]
}

pub(super) fn log_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &log_cases()) {
            out.extend(both_routes(|pad| {
                let src = frame_for(&variant, pad);
                let mut dst = edge_dst(variant.w, variant.h, pad);
                let result = LaplacianOfGaussian::new(config).apply(EdgeArgs {
                    src: &src,
                    dst: &mut dst,
                });
                outcome(result.map(|_| tight_bytes(dst.as_frame(), variant.w, variant.h)))
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn log_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuEdges::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &log_cases()) {
            out.extend(outcome(gpu.laplacian_of_gaussian(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}

fn dog_cases() -> Vec<DifferenceOfGaussiansConfig> {
    let config = |small_radius, large_radius, border| DifferenceOfGaussiansConfig {
        small_radius,
        large_radius,
        border,
    };
    vec![
        config(1, 2, BorderMode::Clamp),
        config(1, 3, BorderMode::Reflect101),
        config(1, 3, BorderMode::Clamp),
        config(2, 2, BorderMode::Clamp),
        config(1, 2, BorderMode::Reflect101),
        config(2, 5, BorderMode::Mirror),
        config(0, 0, BorderMode::Skip),
        config(1, 3, BorderMode::Repeat),
        config(2, 4, BorderMode::Constant(9)),
        config(1, 2, BorderMode::Transparent),
        config(3, 1, BorderMode::Clamp),
        config(1, 3, BorderMode::Skip),
        // Past radius 6 a blur is the Gaussian's exact route, for one radius
        // or both.
        config(2, 7, BorderMode::Clamp),
        config(6, 8, BorderMode::Reflect101),
        config(7, 15, BorderMode::Constant(255)),
        config(14, 16, BorderMode::Transparent),
        config(16, 31, BorderMode::Repeat),
        config(8, 9, BorderMode::Skip),
        // Past the exact Gaussian's radius: refused, as GaussianBlur is.
        config(1, 64, BorderMode::Clamp),
    ]
}

pub(super) fn dog_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &dog_cases()) {
            out.extend(both_routes(|pad| {
                let src = frame_for(&variant, pad);
                let mut dst = luma_dst(variant.w, variant.h, pad);
                let result = DifferenceOfGaussians::new(config).apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                });
                outcome(result.map(|_| tight_bytes(dst.as_frame(), variant.w, variant.h)))
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn dog_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuEdges::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &dog_cases()) {
            out.extend(outcome(gpu.difference_of_gaussians(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}

fn nms_thresholds() -> [u8; 4] {
    [0, 32, 200, 255]
}

pub(super) fn nms_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for threshold in nms_thresholds() {
        out.extend(both_routes(|pad| {
            let magnitude = edge_from(&input.grey, w, h, pad);
            let orientation = LumaFrame::from_frame_unchecked(grey_of(&input.others[0], w, h, pad));
            let mut dst = edge_dst(w, h, pad);
            NonMaxSuppression::new(NonMaxSuppressionConfig { threshold })
                .apply(EdgeToEdgeArgs {
                    magnitude: &magnitude,
                    orientation: &orientation,
                    dst: &mut dst,
                })
                .expect("nms");
            tight_bytes(dst.as_frame(), w, h)
        }));
    }
    Output::Bytes(out)
}

fn edge_from(bytes: &[u8], w: usize, h: usize, pad: usize) -> EdgeFrame {
    EdgeFrame::from_frame_unchecked(grey_of(bytes, w, h, pad))
}

#[cfg(feature = "gpu")]
pub(super) fn nms_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuEdges::new(device).expect("kernel");
    let mut out = Vec::new();
    for threshold in nms_thresholds() {
        out.extend(
            gpu.non_max_suppression(
                device,
                threshold,
                &input.grey,
                &input.others[0],
                input.width,
                input.height,
            )
            .expect("nms"),
        );
    }
    Output::Bytes(out)
}
