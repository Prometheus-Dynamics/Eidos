//! The `color.conversions` cases: each eidos-color op on every packed layout
//! pair, YUV layout, Bayer pattern and config route (the reference and this
//! build's CPU path, tight and strided; region and prepared routes where the
//! op has them), and its GPU path, byte for byte.
//!
//! A job is listed with whether the CPU must refuse it; the CPU half asserts
//! that, so no job can pass because both sides refused it, and a refused job
//! compares equal as the [`REFUSED`](super::filter_ops) marker. Layouts the
//! typed GPU API cannot express refusing (a wrong format) are not listed.
//! The GPU region jobs crop, convert and paste, which is how a caller runs a
//! region on the GPU.

use eidos_color::{
    AlphaPremultiply, AlphaUnpremultiply, ApplyMaskArgs, BayerDemosaicAlgorithm,
    BayerDemosaicToRgb, BayerToLuma, ChannelSwap, ColorAdjust, ColorAdjustArgs, ColorAdjustConfig,
    ColorConvertArgs, ColorConvertRoiArgs, ColorHistogram, ColorHistogramArgs,
    ColorHistogramRoiArgs, ColorMask, ColorMaskArgs, ColorMaskConfig, ColorMaskMaskedArgs,
    ColorMaskRoiArgs, ColorPercentileStats, ColorStats, ColorStatsArgs, ColorStatsMaskedArgs,
    ColorStatsResult, ColorStatsRoiArgs, ColorToLuma, ColorToLumaArgs, ColorToLumaRoiArgs,
    HlsToRgbFrame, HslRange, HsvRange, HsvToRgbFrame, InPlaceChannelSwap, JointHistogram,
    JointHistogramArgs, LabToRgbFrame, LumaCoefficients, LuvToRgbFrame, MaskApplicator, MergeMasks,
    MergeMasksArgs, Rgb8, RgbToHlsFrame, RgbToHsvFrame, RgbToLabFrame, RgbToLuvFrame,
    RgbToXyzFrame, RgbToYcbcrFrame, WeightedColorSample, XyzToRgbFrame, YcbcrToRgbFrame, YuvMatrix,
    YuvRange, YuvToRgbArgs, YuvToRgbConfig, YuvToRgbFrame,
};
use eidos_core::{EidosError, FrameLease, MaskFrame};
use eidos_frame::{FrameRoi, PackedChannels};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

use super::filter_ops::{luma_dst, outcome};
use super::mask::{mask_bytes, mask_frame};
use super::motion::{both_routes, tight_bytes};
use super::{Input, Output};

#[cfg(feature = "gpu")]
use eidos_daedalus::gpu::{ColorImage, ColorMaskSource, GpuColor, MaskImage, YuvImage, YuvLayout};
#[cfg(feature = "gpu")]
use eidos_frame::BayerPattern;

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

/// The packed layouts the CPU ops take (fourcc aliases included).
const PACKED: [(FixtureFormat, PackedChannels); 6] = [
    (FixtureFormat::Rgb3, PackedChannels::Rgb),
    (FixtureFormat::Rgb3FourCc, PackedChannels::Rgb),
    (FixtureFormat::Bgr3, PackedChannels::Bgr),
    (FixtureFormat::Bg24, PackedChannels::Bgr),
    (FixtureFormat::Rgba, PackedChannels::Rgba),
    (FixtureFormat::Bgra, PackedChannels::Bgra),
];

/// A packed layout.
type Packed = (FixtureFormat, PackedChannels);

fn xorshift(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

/// The sizes (the small ones run every layout pair), plus patterned inputs:
/// a colour cube, near-grey ties, and the channel extremes.
pub(super) fn color_inputs() -> Vec<Input> {
    let mut out = Vec::new();
    for &(w, h) in &[
        (1, 1),
        (2, 1),
        (1, 5),
        (2, 2),
        (3, 2),
        (9, 4),
        (17, 9),
        (64, 3),
        (130, 37),
    ] {
        out.push(Input::grey(format!("random {w}x{h}"), w, h, vec![0; w * h]));
    }
    out.push(Input::grey(
        "cube 216x216".into(),
        216,
        216,
        vec![0; 216 * 216],
    ));
    out.push(Input::grey("ties 256x4".into(), 256, 4, vec![0; 256 * 4]));
    out.push(Input::grey("extremes 36x6".into(), 36, 6, vec![0; 36 * 6]));
    out
}

/// The RGBA of each pixel of `input`.
fn rgba_pixels(input: &Input) -> Vec<[u8; 4]> {
    let (w, h) = (input.width, input.height);
    if input.name.starts_with("cube") {
        return (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                [
                    ((x % 36) * 7) as u8,
                    ((x / 36) * 51) as u8,
                    ((y % 36) * 7) as u8,
                    ((y / 36) * 51) as u8,
                ]
            })
            .collect();
    }
    if input.name.starts_with("ties") {
        return (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let v = x as u8;
                match y {
                    0 => [v, v, v, 255],
                    1 => [v, v.saturating_add(1), v, v],
                    2 => [v.saturating_add(1), v, v, 1],
                    _ => [v, v, v.saturating_sub(1), 0],
                }
            })
            .collect();
    }
    if input.name.starts_with("extremes") {
        const LEVELS: [u8; 6] = [0, 1, 127, 128, 254, 255];
        return (0..w * h)
            .map(|i| {
                [
                    LEVELS[i % 6],
                    LEVELS[(i / 6) % 6],
                    LEVELS[(i / 36) % 6],
                    LEVELS[(i * 5 + i / 36) % 6],
                ]
            })
            .collect();
    }
    let mut seed = (w as u64) << 32 | (h as u64) << 8 | 0x77;
    (0..w * h)
        .map(|_| (xorshift(&mut seed) >> 16).to_le_bytes())
        .map(|b| [b[0], b[1], b[2], b[3]])
        .collect()
}

fn pack(pixels: &[[u8; 4]], channels: PackedChannels) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len() * channels.bytes_per_pixel());
    for &[r, g, b, a] in pixels {
        match channels {
            PackedChannels::Rgb => out.extend([r, g, b]),
            PackedChannels::Bgr => out.extend([b, g, r]),
            PackedChannels::Rgba => out.extend([r, g, b, a]),
            PackedChannels::Bgra => out.extend([b, g, r, a]),
        }
    }
    out
}

/// A frame with each `(bytes, row width)` of `planes` as its plane.
fn frame(
    format: FixtureFormat,
    w: usize,
    h: usize,
    planes: &[(&[u8], usize)],
    pad: usize,
) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: w as u32,
        height: h as u32,
    })
    .format(format)
    .stride_padding(pad)
    .build()
    .expect("frame");
    for (p, &(bytes, row)) in planes.iter().enumerate() {
        frame
            .visible_rows_mut(p)
            .expect("rows")
            .for_each_row_mut(|y, mut r| {
                r.data()[..row].copy_from_slice(&bytes[y * row..(y + 1) * row]);
            });
    }
    frame
}

fn packed_frame(layout: Packed, w: usize, h: usize, bytes: &[u8], pad: usize) -> FrameLease {
    frame(
        layout.0,
        w,
        h,
        &[(bytes, w * layout.1.bytes_per_pixel())],
        pad,
    )
}

fn blank(layout: Packed, w: usize, h: usize, pad: usize) -> FrameLease {
    packed_frame(
        layout,
        w,
        h,
        &vec![0; w * h * layout.1.bytes_per_pixel()],
        pad,
    )
}

fn packed_output(frame: &FrameLease, layout: Packed, w: usize, h: usize) -> Vec<u8> {
    tight_bytes(frame, w * layout.1.bytes_per_pixel(), h)
}

fn full_pairs(input: &Input) -> bool {
    input.width * input.height <= 64
}

/// The layout pairs of a conversion on `input`: every pair on the small
/// sizes and a rotation (each layout as a source and as a destination) on
/// the rest.
fn pairs(input: &Input) -> Vec<(Packed, Packed)> {
    let mut out = Vec::new();
    for (i, &src) in PACKED.iter().enumerate() {
        if full_pairs(input) {
            for &dst in &PACKED {
                out.push((src, dst));
            }
        } else {
            out.push((src, PACKED[(i + 1) % PACKED.len()]));
        }
    }
    out
}

/// The layouts of a one-layout op on `input`.
fn layouts(input: &Input) -> Vec<Packed> {
    if input.width * input.height <= 40_000 {
        PACKED.to_vec()
    } else {
        vec![PACKED[4]]
    }
}

/// A centered region of the frame, half its size at least one pixel wide.
fn region(w: usize, h: usize) -> (usize, usize, usize, usize) {
    let (x, y) = (w / 4, h / 4);
    (x, y, ((w - x) / 2).max(1), ((h - y) / 2).max(1))
}

fn roi_of(region: (usize, usize, usize, usize)) -> FrameRoi {
    FrameRoi {
        x: region.0 as u32,
        y: region.1 as u32,
        width: region.2 as u32,
        height: region.3 as u32,
    }
}

/// `data` (tight, `bpp` per pixel) cropped to `region`.
#[cfg(feature = "gpu")]
fn crop(
    data: &[u8],
    width: usize,
    bpp: usize,
    (x, y, w, h): (usize, usize, usize, usize),
) -> Vec<u8> {
    let mut out = Vec::with_capacity(w * h * bpp);
    for row in y..y + h {
        out.extend_from_slice(&data[(row * width + x) * bpp..(row * width + x + w) * bpp]);
    }
    out
}

/// `patch` written over zeros at `region` of a `width` x `height` image.
#[cfg(feature = "gpu")]
fn paste(
    patch: &[u8],
    width: usize,
    height: usize,
    bpp: usize,
    (x, y, w, h): (usize, usize, usize, usize),
) -> Vec<u8> {
    let mut out = vec![0; width * height * bpp];
    for row in 0..h {
        let at = ((y + row) * width + x) * bpp;
        out[at..at + w * bpp].copy_from_slice(&patch[row * w * bpp..(row + 1) * w * bpp]);
    }
    out
}

type Convert<'a> = &'a dyn Fn(&FrameLease, &mut FrameLease) -> Result<(), EidosError>;
type ConvertRoi<'a> = &'a dyn Fn(&FrameLease, &mut FrameLease, FrameRoi) -> Result<(), EidosError>;

/// A conversion over every pair, tight and strided; `apply_prepared` and
/// `apply` must agree where the op has both.
fn convert_cpu(
    input: &Input,
    apply: Convert<'_>,
    apply_roi: ConvertRoi<'_>,
    prepared: Option<Convert<'_>>,
) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut out = Vec::new();
    for (src, dst) in pairs(input) {
        let bytes = pack(&pixels, src.1);
        out.extend(both_routes(|pad| {
            let source = packed_frame(src, w, h, &bytes, pad);
            let mut target = blank(dst, w, h, pad);
            apply(&source, &mut target).expect("conversion");
            let result = packed_output(&target, dst, w, h);
            if let Some(prepared) = prepared {
                let mut again = blank(dst, w, h, pad);
                prepared(&source, &mut again).expect("prepared conversion");
                assert_eq!(result, packed_output(&again, dst, w, h), "prepared route");
            }
            let mut boxed = blank(dst, w, h, pad);
            apply_roi(&source, &mut boxed, roi_of(region(w, h))).expect("region conversion");
            let mut joined = result;
            joined.extend(packed_output(&boxed, dst, w, h));
            joined
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn convert_gpu(
    device: &Device,
    input: &Input,
    run: impl Fn(&mut GpuColor, &Device, ColorImage<'_>, PackedChannels) -> Result<Vec<u8>, String>,
) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for (src, dst) in pairs(input) {
        let bytes = pack(&pixels, src.1);
        let image = ColorImage {
            channels: src.1,
            width: w,
            height: h,
            data: &bytes,
        };
        out.extend(run(&mut gpu, device, image, dst.1).expect("gpu conversion"));
        let area = region(w, h);
        let cropped = crop(&bytes, w, src.1.bytes_per_pixel(), area);
        let part = ColorImage {
            channels: src.1,
            width: area.2,
            height: area.3,
            data: &cropped,
        };
        let patch = run(&mut gpu, device, part, dst.1).expect("gpu region");
        out.extend(paste(&patch, w, h, dst.1.bytes_per_pixel(), area));
    }
    Output::Bytes(out)
}

macro_rules! conversion_case {
    ($cpu:ident, $gpu:ident, $op:ident, $method:ident) => {
        pub(super) fn $cpu(input: &Input) -> Output {
            convert_cpu(
                input,
                &|src, dst| $op::new().apply(ColorConvertArgs { src, dst }),
                &|src, dst, roi| $op::new().apply_roi(ColorConvertRoiArgs { src, dst, roi }),
                Some(&|src, dst| {
                    let mut op = $op::new();
                    let plan = op.prepare(src, dst)?;
                    op.apply_prepared(plan, ColorConvertArgs { src, dst })
                }),
            )
        }

        #[cfg(feature = "gpu")]
        pub(super) fn $gpu(device: &Device, input: &Input) -> Output {
            convert_gpu(device, input, |gpu, d, image, dst| {
                gpu.$method(d, image, dst)
            })
        }
    };
}

conversion_case!(rgb_to_hsv_cpu, rgb_to_hsv_gpu, RgbToHsvFrame, rgb_to_hsv);
conversion_case!(hsv_to_rgb_cpu, hsv_to_rgb_gpu, HsvToRgbFrame, hsv_to_rgb);
conversion_case!(rgb_to_hls_cpu, rgb_to_hls_gpu, RgbToHlsFrame, rgb_to_hls);
conversion_case!(hls_to_rgb_cpu, hls_to_rgb_gpu, HlsToRgbFrame, hls_to_rgb);
conversion_case!(rgb_to_lab_cpu, rgb_to_lab_gpu, RgbToLabFrame, rgb_to_lab);
conversion_case!(lab_to_rgb_cpu, lab_to_rgb_gpu, LabToRgbFrame, lab_to_rgb);
conversion_case!(rgb_to_luv_cpu, rgb_to_luv_gpu, RgbToLuvFrame, rgb_to_luv);
conversion_case!(luv_to_rgb_cpu, luv_to_rgb_gpu, LuvToRgbFrame, luv_to_rgb);
conversion_case!(rgb_to_xyz_cpu, rgb_to_xyz_gpu, RgbToXyzFrame, rgb_to_xyz);
conversion_case!(xyz_to_rgb_cpu, xyz_to_rgb_gpu, XyzToRgbFrame, xyz_to_rgb);
conversion_case!(
    rgb_to_ycbcr_cpu,
    rgb_to_ycbcr_gpu,
    RgbToYcbcrFrame,
    rgb_to_ycbcr
);
conversion_case!(
    ycbcr_to_rgb_cpu,
    ycbcr_to_rgb_gpu,
    YcbcrToRgbFrame,
    ycbcr_to_rgb
);

pub(super) fn channel_swap_cpu(input: &Input) -> Output {
    convert_cpu(
        input,
        &|src, dst| ChannelSwap::new().apply(ColorConvertArgs { src, dst }),
        &|src, dst, roi| ChannelSwap::new().apply_roi(ColorConvertRoiArgs { src, dst, roi }),
        None,
    )
}

#[cfg(feature = "gpu")]
pub(super) fn channel_swap_gpu(device: &Device, input: &Input) -> Output {
    convert_gpu(device, input, |gpu, d, image, dst| {
        gpu.channel_swap(d, image, dst)
    })
}

/// An in-place op over each layout, tight and strided.
fn in_place_cpu(
    input: &Input,
    apply: impl Fn(&mut FrameLease) -> Result<(), EidosError>,
) -> Vec<u8> {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        out.extend(both_routes(|pad| {
            let mut frame = packed_frame(layout, w, h, &bytes, pad);
            apply(&mut frame).expect("in place op");
            packed_output(&frame, layout, w, h)
        }));
    }
    out
}

#[cfg(feature = "gpu")]
fn in_place_gpu(
    device: &Device,
    input: &Input,
    gpu: &mut GpuColor,
    run: impl Fn(&mut GpuColor, &Device, ColorImage<'_>) -> Result<Vec<u8>, String>,
) -> Vec<u8> {
    let pixels = rgba_pixels(input);
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        let image = ColorImage {
            channels: layout.1,
            width: input.width,
            height: input.height,
            data: &bytes,
        };
        out.extend(run(gpu, device, image).expect("gpu in place op"));
    }
    out
}

pub(super) fn in_place_swap_cpu(input: &Input) -> Output {
    Output::Bytes(in_place_cpu(input, |frame| {
        InPlaceChannelSwap::new().apply(ColorAdjustArgs { frame })
    }))
}

#[cfg(feature = "gpu")]
pub(super) fn in_place_swap_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuColor::new();
    Output::Bytes(in_place_gpu(device, input, &mut gpu, |g, d, image| {
        g.in_place_channel_swap(d, image)
    }))
}

pub(super) fn premultiply_cpu(input: &Input) -> Output {
    Output::Bytes(in_place_cpu(input, |frame| {
        AlphaPremultiply::new().apply(ColorAdjustArgs { frame })
    }))
}

#[cfg(feature = "gpu")]
pub(super) fn premultiply_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuColor::new();
    Output::Bytes(in_place_gpu(device, input, &mut gpu, |g, d, image| {
        g.alpha_premultiply(d, image)
    }))
}

pub(super) fn unpremultiply_cpu(input: &Input) -> Output {
    Output::Bytes(in_place_cpu(input, |frame| {
        AlphaUnpremultiply::new().apply(ColorAdjustArgs { frame })
    }))
}

#[cfg(feature = "gpu")]
pub(super) fn unpremultiply_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuColor::new();
    Output::Bytes(in_place_gpu(device, input, &mut gpu, |g, d, image| {
        g.alpha_unpremultiply(d, image)
    }))
}

fn adjust_configs() -> Vec<ColorAdjustConfig> {
    let base = ColorAdjustConfig::default();
    let with =
        |brightness: f32, contrast: f32, saturation: f32, hue_degrees: f32| ColorAdjustConfig {
            brightness,
            contrast,
            saturation,
            hue_degrees,
        };
    vec![
        base,
        with(12.5, 1.25, 1.0, 0.0),
        with(-40.0, 0.5, 1.0, 0.0),
        with(0.5, f32::NAN, 1.0, 0.0),
        with(0.0, 1.0, 0.5, 0.0),
        with(3.0, 1.1, 1.75, 33.0),
        with(0.0, 1.0, 1.0, -90.5),
        with(0.0, 1.0, 1.0, 720.25),
        with(0.0, 1.0, 0.0, 15.0),
        with(0.0, 1.0, 1.5, 1.0e7),
        with(0.0, 1.0, 1.5, -3.0e9),
        with(0.0, 1.0, -0.5, 200.0),
        with(0.0, 1.0, 1.25, f32::NAN),
        with(0.0, 1.0, 1.25, f32::INFINITY),
        with(0.0, 1.0, f32::NAN, 40.0),
        with(0.0, 1.0, f32::INFINITY, 40.0),
        with(0.0, 1.0, f32::NEG_INFINITY, 40.0),
    ]
}

pub(super) fn adjust_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for config in adjust_configs() {
        out.extend(in_place_cpu(input, |frame| {
            ColorAdjust::new(config).apply(ColorAdjustArgs { frame })
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn adjust_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for config in adjust_configs() {
        out.extend(in_place_gpu(device, input, &mut gpu, |g, d, image| {
            g.adjust_color(d, image, config)
        }));
    }
    Output::Bytes(out)
}

/// A mask with zero and several non-zero values, or one of a wrong size.
fn test_mask(w: usize, h: usize) -> Vec<u8> {
    (0..w * h)
        .map(|i| match i % 4 {
            0 => 0,
            1 => 1,
            2 => 128,
            _ => 255,
        })
        .collect()
}

/// The mask sizes of the mask-taking ops and whether the CPU must refuse.
fn mask_sizes(w: usize, h: usize) -> [(usize, usize, bool); 2] {
    [(w, h, false), (w + 1, h, true)]
}

pub(super) fn apply_mask_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        for (mw, mh, refused) in mask_sizes(w, h) {
            let mask = mask_frame(&test_mask(mw, mh), mw, mh);
            out.extend(both_routes(|pad| {
                let mut frame = packed_frame(layout, w, h, &bytes, pad);
                let result = MaskApplicator::new().apply(ApplyMaskArgs {
                    frame: &mut frame,
                    mask: &mask,
                });
                assert_eq!(result.is_err(), refused, "apply_mask refusal");
                outcome(result.map(|()| packed_output(&frame, layout, w, h)))
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn apply_mask_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        for (mw, mh, _) in mask_sizes(w, h) {
            let plane = test_mask(mw, mh);
            let image = ColorImage {
                channels: layout.1,
                width: w,
                height: h,
                data: &bytes,
            };
            let mask = MaskImage {
                width: mw,
                height: mh,
                data: &plane,
            };
            out.extend(outcome(gpu.apply_mask(device, image, mask)));
        }
    }
    Output::Bytes(out)
}

const BAYERS: [FixtureFormat; 4] = [
    FixtureFormat::BayerRggb,
    FixtureFormat::BayerBggr,
    FixtureFormat::BayerGbrg,
    FixtureFormat::BayerGrbg,
];

#[cfg(feature = "gpu")]
fn bayer_pattern(format: FixtureFormat) -> BayerPattern {
    match format {
        FixtureFormat::BayerRggb => BayerPattern::Rggb,
        FixtureFormat::BayerBggr => BayerPattern::Bggr,
        FixtureFormat::BayerGbrg => BayerPattern::Gbrg,
        FixtureFormat::BayerGrbg => BayerPattern::Grbg,
        _ => unreachable!("a Bayer format"),
    }
}

fn demosaic_jobs(input: &Input) -> Vec<(FixtureFormat, Packed)> {
    let mut out = Vec::new();
    for (i, &format) in BAYERS.iter().enumerate() {
        if full_pairs(input) {
            for &dst in &PACKED {
                out.push((format, dst));
            }
        } else {
            out.push((format, PACKED[i * 2 % PACKED.len()]));
            out.push((format, PACKED[(i * 2 + 5) % PACKED.len()]));
        }
    }
    out
}

fn mosaic_bytes(input: &Input) -> Vec<u8> {
    rgba_pixels(input).iter().map(|p| p[0]).collect()
}

fn demosaic_cpu(input: &Input, make: impl Fn() -> BayerDemosaicToRgb) -> Output {
    let (w, h) = (input.width, input.height);
    let bytes = mosaic_bytes(input);
    let mut out = Vec::new();
    for (format, dst) in demosaic_jobs(input) {
        out.extend(both_routes(|pad| {
            let source = frame(format, w, h, &[(&bytes, w)], pad);
            let mut target = blank(dst, w, h, pad);
            make()
                .apply(ColorConvertArgs {
                    src: &source,
                    dst: &mut target,
                })
                .expect("demosaic");
            packed_output(&target, dst, w, h)
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn demosaic_gpu(device: &Device, input: &Input, algorithm: BayerDemosaicAlgorithm) -> Output {
    let (w, h) = (input.width, input.height);
    let bytes = mosaic_bytes(input);
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for (format, dst) in demosaic_jobs(input) {
        let image = MaskImage {
            width: w,
            height: h,
            data: &bytes,
        };
        out.extend(
            gpu.bayer_demosaic(device, bayer_pattern(format), algorithm, image, dst.1)
                .expect("gpu demosaic"),
        );
    }
    Output::Bytes(out)
}

pub(super) fn demosaic_default_cpu(input: &Input) -> Output {
    demosaic_cpu(input, BayerDemosaicToRgb::new)
}

pub(super) fn demosaic_bilinear_cpu(input: &Input) -> Output {
    demosaic_cpu(input, || {
        BayerDemosaicToRgb::new_with_algorithm(BayerDemosaicAlgorithm::Bilinear3x3)
    })
}

#[cfg(feature = "gpu")]
pub(super) fn demosaic_default_gpu(device: &Device, input: &Input) -> Output {
    demosaic_gpu(
        device,
        input,
        BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3,
    )
}

#[cfg(feature = "gpu")]
pub(super) fn demosaic_bilinear_gpu(device: &Device, input: &Input) -> Output {
    demosaic_gpu(device, input, BayerDemosaicAlgorithm::Bilinear3x3)
}

pub(super) fn bayer_to_luma_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let bytes = mosaic_bytes(input);
    let mut out = Vec::new();
    for &format in &BAYERS {
        out.extend(both_routes(|pad| {
            let source = frame(format, w, h, &[(&bytes, w)], pad);
            let mut dst = luma_dst(w, h, pad);
            BayerToLuma::new()
                .apply(ColorToLumaArgs {
                    src: &source,
                    dst: &mut dst,
                })
                .expect("bayer to luma");
            tight_bytes(dst.as_frame(), w, h)
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn bayer_to_luma_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let bytes = mosaic_bytes(input);
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for _ in &BAYERS {
        let image = MaskImage {
            width: w,
            height: h,
            data: &bytes,
        };
        out.extend(gpu.bayer_to_luma(device, image).expect("gpu copy"));
    }
    Output::Bytes(out)
}

const COEFFICIENTS: [LumaCoefficients; 3] = [
    LumaCoefficients::Rec601,
    LumaCoefficients::Rec709,
    LumaCoefficients::Average,
];

pub(super) fn to_luma_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        for coefficients in COEFFICIENTS {
            out.extend(both_routes(|pad| {
                let source = packed_frame(layout, w, h, &bytes, pad);
                let mut dst = luma_dst(w, h, pad);
                ColorToLuma::new()
                    .apply_with_coefficients(
                        ColorToLumaArgs {
                            src: &source,
                            dst: &mut dst,
                        },
                        coefficients,
                    )
                    .expect("luma");
                let mut region_dst = luma_dst(w, h, pad);
                ColorToLuma::new()
                    .apply_roi_with_coefficients(
                        ColorToLumaRoiArgs {
                            src: &source,
                            dst: &mut region_dst,
                            roi: roi_of(region(w, h)),
                        },
                        coefficients,
                    )
                    .expect("region luma");
                let mut joined = tight_bytes(dst.as_frame(), w, h);
                joined.extend(tight_bytes(region_dst.as_frame(), w, h));
                joined
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn to_luma_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        for coefficients in COEFFICIENTS {
            let image = ColorImage {
                channels: layout.1,
                width: w,
                height: h,
                data: &bytes,
            };
            out.extend(
                gpu.convert_to_luma(device, image, coefficients)
                    .expect("gpu luma"),
            );
            let area = region(w, h);
            let cropped = crop(&bytes, w, layout.1.bytes_per_pixel(), area);
            let part = ColorImage {
                channels: layout.1,
                width: area.2,
                height: area.3,
                data: &cropped,
            };
            let patch = gpu
                .convert_to_luma(device, part, coefficients)
                .expect("gpu region luma");
            out.extend(paste(&patch, w, h, 1, area));
        }
    }
    Output::Bytes(out)
}

/// One YUV source of the jobs: the layout, the fixture and the tight planes.
struct YuvJob {
    #[cfg(feature = "gpu")]
    layout: YuvLayout,
    format: FixtureFormat,
    w: usize,
    h: usize,
    luma: Vec<u8>,
    chroma: Vec<u8>,
    luma_row: usize,
}

impl YuvJob {
    fn planes(&self) -> Vec<(&[u8], usize)> {
        if self.chroma.is_empty() {
            vec![(self.luma.as_slice(), self.luma_row)]
        } else {
            vec![
                (self.luma.as_slice(), self.luma_row),
                (self.chroma.as_slice(), self.w),
            ]
        }
    }

    fn source(&self, pad: usize) -> FrameLease {
        frame(self.format, self.w, self.h, &self.planes(), pad)
    }

    #[cfg(feature = "gpu")]
    fn tight(&self) -> Vec<u8> {
        let mut out = self.luma.clone();
        out.extend(&self.chroma);
        out
    }
}

/// `input`'s size rounded up to even, in each YUV layout.
fn yuv_jobs(input: &Input) -> Vec<YuvJob> {
    let (w, h) = (
        input.width.next_multiple_of(2),
        input.height.next_multiple_of(2),
    );
    let mut seed = (w as u64) << 20 | (h as u64) | 0x1b5;
    let mut bytes =
        |n: usize| -> Vec<u8> { (0..n).map(|_| (xorshift(&mut seed) >> 9) as u8).collect() };
    let nv = |format, _kind: u8, bytes: &mut dyn FnMut(usize) -> Vec<u8>| YuvJob {
        #[cfg(feature = "gpu")]
        layout: if _kind == 0 {
            YuvLayout::Nv12
        } else {
            YuvLayout::Nv21
        },
        format,
        w,
        h,
        luma: bytes(w * h),
        chroma: bytes(w * (h / 2)),
        luma_row: w,
    };
    let packed = |format, _kind: u8, bytes: &mut dyn FnMut(usize) -> Vec<u8>| YuvJob {
        #[cfg(feature = "gpu")]
        layout: if _kind == 0 {
            YuvLayout::Yuyv
        } else {
            YuvLayout::Uyvy
        },
        format,
        w,
        h,
        luma: bytes(w * h * 2),
        chroma: Vec::new(),
        luma_row: w * 2,
    };
    vec![
        nv(FixtureFormat::Nv12, 0, &mut bytes),
        nv(FixtureFormat::Nv21, 1, &mut bytes),
        packed(FixtureFormat::Yuyv, 0, &mut bytes),
        packed(FixtureFormat::Uyvy, 1, &mut bytes),
    ]
}

const YUV_CONFIGS: [YuvToRgbConfig; 4] = [
    YuvToRgbConfig {
        matrix: YuvMatrix::Bt601,
        range: YuvRange::Limited,
    },
    YuvToRgbConfig {
        matrix: YuvMatrix::Bt601,
        range: YuvRange::Full,
    },
    YuvToRgbConfig {
        matrix: YuvMatrix::Bt709,
        range: YuvRange::Limited,
    },
    YuvToRgbConfig {
        matrix: YuvMatrix::Bt709,
        range: YuvRange::Full,
    },
];

fn yuv_dsts(input: &Input) -> Vec<Packed> {
    if full_pairs(input) {
        PACKED.to_vec()
    } else {
        vec![PACKED[2], PACKED[5]]
    }
}

pub(super) fn yuv_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for job in yuv_jobs(input) {
        for config in YUV_CONFIGS {
            for dst in yuv_dsts(input) {
                out.extend(both_routes(|pad| {
                    let source = job.source(pad);
                    let mut target = blank(dst, job.w, job.h, pad);
                    YuvToRgbFrame::new()
                        .apply(YuvToRgbArgs {
                            src: &source,
                            dst: &mut target,
                            config,
                        })
                        .expect("yuv to rgb");
                    packed_output(&target, dst, job.w, job.h)
                }));
            }
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn yuv_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for job in yuv_jobs(input) {
        let data = job.tight();
        for config in YUV_CONFIGS {
            for dst in yuv_dsts(input) {
                let image = YuvImage {
                    layout: job.layout,
                    width: job.w,
                    height: job.h,
                    data: &data,
                };
                out.extend(
                    gpu.yuv_to_rgb(device, image, config, dst.1)
                        .expect("gpu yuv"),
                );
            }
        }
    }
    Output::Bytes(out)
}

fn hsv(min_h: f32, max_h: f32, min_s: f32, max_s: f32, min_v: f32, max_v: f32) -> HsvRange {
    HsvRange {
        min_h,
        max_h,
        min_s,
        max_s,
        min_v,
        max_v,
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Rgb8 {
    Rgb8 { r, g, b }
}

fn mask_configs() -> Vec<ColorMaskConfig> {
    vec![
        ColorMaskConfig::RgbRange {
            min: rgb(10, 20, 30),
            max: rgb(200, 240, 120),
        },
        ColorMaskConfig::RgbRanges(vec![
            (rgb(0, 0, 0), rgb(10, 255, 255)),
            (rgb(200, 0, 100), rgb(255, 40, 255)),
        ]),
        ColorMaskConfig::RgbRanges(Vec::new()),
        ColorMaskConfig::HsvRange(hsv(30.0, 180.0, 0.1, 1.0, 0.0, 0.9)),
        // The hue range wraps past 360.
        ColorMaskConfig::HsvRange(hsv(300.0, 40.0, 0.0, 1.0, 0.0, 1.0)),
        ColorMaskConfig::HsvRange(hsv(f32::NAN, 40.0, 0.0, 1.0, 0.0, 1.0)),
        ColorMaskConfig::HsvRange(hsv(10.0, 340.0, f32::NAN, 1.0, 0.0, 1.0)),
        ColorMaskConfig::HsvRanges(vec![
            hsv(0.0, 60.0, 0.0, 1.0, 0.25, 0.75),
            hsv(200.0, 260.0, 0.5, 1.0, 0.0, 1.0),
        ]),
        ColorMaskConfig::HsvRanges(Vec::new()),
        ColorMaskConfig::HslRange(HslRange {
            min_h: 90.0,
            max_h: 300.0,
            min_s: 0.0,
            max_s: 0.8,
            min_l: 0.1,
            max_l: 0.7,
        }),
        ColorMaskConfig::HslRange(HslRange {
            min_h: 300.0,
            max_h: 10.0,
            min_s: 0.0,
            max_s: 1.0,
            min_l: 0.0,
            max_l: 1.0,
        }),
        ColorMaskConfig::LumaRange { min: 40, max: 180 },
        ColorMaskConfig::AlphaRange { min: 10, max: 250 },
    ]
}

/// The sources of the color mask: every packed layout, then every YUV
/// layout with whether the CPU must refuse it.
fn mask_yuv_refused(job: &YuvJob) -> bool {
    matches!(job.format, FixtureFormat::Nv21 | FixtureFormat::Uyvy)
}

pub(super) fn color_mask_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let configs = mask_configs();
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        for config in &configs {
            out.extend(both_routes(|pad| {
                let source = packed_frame(layout, w, h, &bytes, pad);
                mask_three_routes(config, &source, w, h, pad)
            }));
        }
    }
    let (w, h) = (w.next_multiple_of(2), h.next_multiple_of(2));
    for job in yuv_jobs(input) {
        let refused = mask_yuv_refused(&job);
        for config in &configs {
            out.extend(both_routes(|pad| {
                let source = job.source(pad);
                let mut dst = MaskFrame::from_frame_unchecked(blank_grey(w, h, pad));
                let result = ColorMask::new(config.clone()).apply(ColorMaskArgs {
                    src: &source,
                    dst: &mut dst,
                });
                assert_eq!(result.is_err(), refused, "color mask refusal");
                outcome(result.map(|()| mask_bytes(&dst, w, h)))
            }));
        }
    }
    Output::Bytes(out)
}

fn blank_grey(w: usize, h: usize, pad: usize) -> FrameLease {
    frame(
        FixtureFormat::R8,
        w,
        h,
        &[(vec![0; w * h].as_slice(), w)],
        pad,
    )
}

/// The full, region and gated routes of a color mask on `source`.
fn mask_three_routes(
    config: &ColorMaskConfig,
    source: &FrameLease,
    w: usize,
    h: usize,
    pad: usize,
) -> Vec<u8> {
    let mut dst = MaskFrame::from_frame_unchecked(blank_grey(w, h, pad));
    ColorMask::new(config.clone())
        .apply(ColorMaskArgs {
            src: source,
            dst: &mut dst,
        })
        .expect("color mask");
    let mut out = mask_bytes(&dst, w, h);
    let mut region_dst = MaskFrame::from_frame_unchecked(blank_grey(w, h, pad));
    ColorMask::new(config.clone())
        .apply_roi(ColorMaskRoiArgs {
            src: source,
            dst: &mut region_dst,
            roi: roi_of(region(w, h)),
        })
        .expect("color mask region");
    out.extend(mask_bytes(&region_dst, w, h));
    for (mw, mh, refused) in mask_sizes(w, h) {
        let gate = mask_frame(&test_mask(mw, mh), mw, mh);
        let mut gated = MaskFrame::from_frame_unchecked(blank_grey(w, h, pad));
        let result = ColorMask::new(config.clone()).apply_masked(ColorMaskMaskedArgs {
            src: source,
            gate: &gate,
            dst: &mut gated,
        });
        assert_eq!(result.is_err(), refused, "color mask gate refusal");
        out.extend(outcome(result.map(|()| mask_bytes(&gated, w, h))));
    }
    out
}

#[cfg(feature = "gpu")]
pub(super) fn color_mask_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let configs = mask_configs();
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        for config in &configs {
            let image = ColorImage {
                channels: layout.1,
                width: w,
                height: h,
                data: &bytes,
            };
            out.extend(
                gpu.threshold_color(device, ColorMaskSource::Packed(image), config)
                    .expect("gpu color mask"),
            );
            let area = region(w, h);
            let cropped = crop(&bytes, w, layout.1.bytes_per_pixel(), area);
            let part = ColorImage {
                channels: layout.1,
                width: area.2,
                height: area.3,
                data: &cropped,
            };
            let patch = gpu
                .threshold_color(device, ColorMaskSource::Packed(part), config)
                .expect("gpu region mask");
            out.extend(paste(&patch, w, h, 1, area));
            for (mw, mh, _) in mask_sizes(w, h) {
                let plane = test_mask(mw, mh);
                let gate = MaskImage {
                    width: mw,
                    height: mh,
                    data: &plane,
                };
                out.extend(outcome(gpu.threshold_color_masked(
                    device,
                    ColorMaskSource::Packed(image),
                    config,
                    gate,
                )));
            }
        }
    }
    let (w, h) = (w.next_multiple_of(2), h.next_multiple_of(2));
    for job in yuv_jobs(input) {
        let data = job.tight();
        for config in &configs {
            let image = YuvImage {
                layout: job.layout,
                width: w,
                height: h,
                data: &data,
            };
            out.extend(outcome(gpu.threshold_color(
                device,
                ColorMaskSource::Yuv(image),
                config,
            )));
        }
    }
    Output::Bytes(out)
}

/// A mask of a merge job: width, height, bytes.
type MergeMask = (usize, usize, Vec<u8>);

/// The masks of a merge job, and whether the CPU must refuse.
fn merge_jobs(w: usize, h: usize) -> Vec<(Vec<MergeMask>, bool)> {
    let plane = |seed: u64| {
        let mut state = seed;
        (0..w * h)
            .map(|_| {
                if xorshift(&mut state).is_multiple_of(3) {
                    (xorshift(&mut state) >> 4) as u8
                } else {
                    0
                }
            })
            .collect::<Vec<u8>>()
    };
    vec![
        (Vec::new(), false),
        (vec![(w, h, plane(11))], false),
        (vec![(w, h, plane(12)), (w, h, plane(13))], false),
        (
            vec![(w, h, plane(14)), (w, h, plane(15)), (w, h, plane(16))],
            false,
        ),
        (
            vec![(w, h, plane(17)), (w + 1, h, vec![9; (w + 1) * h])],
            true,
        ),
    ]
}

pub(super) fn merge_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for (masks, refused) in merge_jobs(w, h) {
        let frames: Vec<MaskFrame> = masks
            .iter()
            .map(|(mw, mh, bytes)| mask_frame(bytes, *mw, *mh))
            .collect();
        let refs: Vec<&MaskFrame> = frames.iter().collect();
        out.extend(both_routes(|pad| {
            let mut dst = MaskFrame::from_frame_unchecked(blank_grey(w, h, pad));
            let result = MergeMasks::new().apply(MergeMasksArgs {
                masks: &refs,
                dst: &mut dst,
            });
            assert_eq!(result.is_err(), refused, "merge refusal");
            outcome(result.map(|()| mask_bytes(&dst, w, h)))
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn merge_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for (masks, _) in merge_jobs(w, h) {
        let images: Vec<MaskImage<'_>> = masks
            .iter()
            .map(|(mw, mh, bytes)| MaskImage {
                width: *mw,
                height: *mh,
                data: bytes,
            })
            .collect();
        out.extend(outcome(gpu.merge_masks(device, &images, w, h)));
    }
    Output::Bytes(out)
}

fn histogram_bytes(channel_count: usize, channels: &[[u32; 256]; 4]) -> Vec<u8> {
    let mut out = vec![channel_count as u8];
    for value in channels.iter().flatten() {
        out.extend(value.to_le_bytes());
    }
    out
}

pub(super) fn histogram_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        out.extend(both_routes(|pad| {
            let source = packed_frame(layout, w, h, &bytes, pad);
            let full = ColorHistogram::new()
                .calculate(ColorHistogramArgs { src: &source })
                .expect("histogram");
            let boxed = ColorHistogram::new()
                .calculate_roi(ColorHistogramRoiArgs {
                    src: &source,
                    roi: roi_of(region(w, h)),
                })
                .expect("histogram region");
            let mut joined = histogram_bytes(full.channel_count, &full.channels);
            joined.extend(histogram_bytes(boxed.channel_count, &boxed.channels));
            joined
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn histogram_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        let bpp = layout.1.bytes_per_pixel();
        let image = ColorImage {
            channels: layout.1,
            width: w,
            height: h,
            data: &bytes,
        };
        let full = gpu.histogram_color(device, image).expect("gpu histogram");
        out.extend(histogram_bytes(bpp, &full));
        let area = region(w, h);
        let cropped = crop(&bytes, w, bpp, area);
        let part = ColorImage {
            channels: layout.1,
            width: area.2,
            height: area.3,
            data: &cropped,
        };
        let boxed = gpu.histogram_color(device, part).expect("gpu region");
        out.extend(histogram_bytes(bpp, &boxed));
    }
    Output::Bytes(out)
}

/// The bin counts of a joint histogram, and whether the CPU must refuse.
const JOINT_BINS: [(usize, bool); 7] = [
    (256, false),
    (64, false),
    (16, false),
    (7, false),
    (1, false),
    (0, true),
    (257, true),
];

fn joint_bytes(bins: &[u32]) -> Vec<u8> {
    bins.iter().flat_map(|v| v.to_le_bytes()).collect()
}

pub(super) fn joint_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        for (bins, refused) in JOINT_BINS {
            out.extend(both_routes(|pad| {
                let source = packed_frame(layout, w, h, &bytes, pad);
                let result = JointHistogram::new()
                    .calculate_quantized(JointHistogramArgs { src: &source }, bins);
                assert_eq!(result.is_err(), refused, "joint histogram refusal");
                outcome(result.map(|histogram| {
                    assert_eq!(
                        (histogram.first_channel, histogram.second_channel),
                        (0, 1),
                        "joint histogram axes"
                    );
                    joint_bytes(&histogram.bins)
                }))
            }));
        }
        let source = packed_frame(layout, w, h, &bytes, 0);
        let plain = JointHistogram::new()
            .calculate(JointHistogramArgs { src: &source })
            .expect("joint histogram");
        out.extend(joint_bytes(&plain.bins));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn joint_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        let image = ColorImage {
            channels: layout.1,
            width: w,
            height: h,
            data: &bytes,
        };
        for (bins, _) in JOINT_BINS {
            out.extend(outcome(
                gpu.joint_histogram(device, image, bins)
                    .map(|counts| joint_bytes(&counts)),
            ));
        }
        out.extend(joint_bytes(
            &gpu.joint_histogram(device, image, 256).expect("gpu joint"),
        ));
    }
    Output::Bytes(out)
}

fn percentile_bytes(channel_count: usize, p50: [u8; 4], p90: [u8; 4]) -> Vec<u8> {
    let mut out = vec![channel_count as u8];
    out.extend(p50);
    out.extend(p90);
    out
}

pub(super) fn percentiles_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        out.extend(both_routes(|pad| {
            let source = packed_frame(layout, w, h, &bytes, pad);
            let result = ColorPercentileStats::new()
                .calculate(ColorStatsArgs { src: &source })
                .expect("percentiles");
            percentile_bytes(result.channel_count, result.p50, result.p90)
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn percentiles_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        let image = ColorImage {
            channels: layout.1,
            width: w,
            height: h,
            data: &bytes,
        };
        let result = gpu
            .measure_color_percentiles(device, image)
            .expect("gpu percentiles");
        out.extend(percentile_bytes(
            result.channel_count,
            result.p50,
            result.p90,
        ));
    }
    Output::Bytes(out)
}

fn stats_bytes(stats: &ColorStatsResult) -> Vec<u8> {
    let mut out = vec![stats.channel_count as u8];
    out.extend(stats.count.to_le_bytes());
    for value in stats.mean.iter().chain(&stats.stddev) {
        out.extend(value.to_bits().to_le_bytes());
    }
    out.extend(stats.min);
    out.extend(stats.max);
    out
}

/// The sample lists of the weighted statistics, from `pixels`.
fn weighted_lists(pixels: &[[u8; 4]]) -> Vec<Vec<WeightedColorSample>> {
    let sample = |p: &[u8; 4], weight: u32| WeightedColorSample {
        rgb: rgb(p[0], p[1], p[2]),
        weight,
    };
    let mut seed = pixels.len() as u64 | 0x3100;
    vec![
        Vec::new(),
        pixels.iter().map(|p| sample(p, 0)).collect(),
        pixels.iter().map(|p| sample(p, 1)).collect(),
        pixels
            .iter()
            .map(|p| sample(p, (xorshift(&mut seed) >> 40) as u32 & 0xffff))
            .collect(),
        pixels
            .iter()
            .map(|p| sample(p, (xorshift(&mut seed) >> 3) as u32))
            .collect(),
    ]
}

pub(super) fn stats_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        out.extend(both_routes(|pad| {
            let source = packed_frame(layout, w, h, &bytes, pad);
            let full = ColorStats::new()
                .calculate(ColorStatsArgs { src: &source })
                .expect("stats");
            let boxed = ColorStats::new()
                .calculate_roi(ColorStatsRoiArgs {
                    src: &source,
                    roi: roi_of(region(w, h)),
                })
                .expect("stats region");
            let mut joined = stats_bytes(&full);
            joined.extend(stats_bytes(&boxed));
            for (mw, mh, refused) in mask_sizes(w, h) {
                let mask = mask_frame(&test_mask(mw, mh), mw, mh);
                let result = ColorStats::new().calculate_masked(ColorStatsMaskedArgs {
                    src: &source,
                    mask: &mask,
                });
                assert_eq!(result.is_err(), refused, "masked stats refusal");
                joined.extend(outcome(result.map(|s| stats_bytes(&s))));
            }
            let empty = mask_frame(&vec![0; w * h], w, h);
            let none = ColorStats::new()
                .calculate_masked(ColorStatsMaskedArgs {
                    src: &source,
                    mask: &empty,
                })
                .expect("empty masked stats");
            joined.extend(stats_bytes(&none));
            joined
        }));
    }
    for list in weighted_lists(&pixels) {
        let result = ColorStats::new()
            .calculate_weighted(&list)
            .expect("weighted stats");
        out.extend(stats_bytes(&result));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn stats_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let pixels = rgba_pixels(input);
    let mut gpu = GpuColor::new();
    let mut out = Vec::new();
    for layout in layouts(input) {
        let bytes = pack(&pixels, layout.1);
        let bpp = layout.1.bytes_per_pixel();
        let image = ColorImage {
            channels: layout.1,
            width: w,
            height: h,
            data: &bytes,
        };
        out.extend(stats_bytes(
            &gpu.measure_color_stats(device, image).expect("gpu stats"),
        ));
        let area = region(w, h);
        let cropped = crop(&bytes, w, bpp, area);
        let part = ColorImage {
            channels: layout.1,
            width: area.2,
            height: area.3,
            data: &cropped,
        };
        out.extend(stats_bytes(
            &gpu.measure_color_stats(device, part).expect("gpu region"),
        ));
        for (mw, mh, _) in mask_sizes(w, h) {
            let plane = test_mask(mw, mh);
            let mask = MaskImage {
                width: mw,
                height: mh,
                data: &plane,
            };
            out.extend(outcome(
                gpu.measure_color_stats_masked(device, image, mask)
                    .map(|s| stats_bytes(&s)),
            ));
        }
        let zeros = vec![0; w * h];
        let empty = MaskImage {
            width: w,
            height: h,
            data: &zeros,
        };
        out.extend(stats_bytes(
            &gpu.measure_color_stats_masked(device, image, empty)
                .expect("gpu empty mask"),
        ));
    }
    for list in weighted_lists(&pixels) {
        out.extend(stats_bytes(
            &gpu.measure_color_stats_weighted(device, &list)
                .expect("gpu weighted"),
        ));
    }
    Output::Bytes(out)
}
