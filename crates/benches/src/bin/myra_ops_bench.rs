//! Reproducible Myra image-operation microbenchmarks for Eidos and image-rs.
//!
//! JPEG decode, frame construction, operation construction, and destination
//! allocation are outside Eidos timed regions. image-rs allocation is included
//! when its public operation has no caller-provided destination API. Each CSV
//! row is one independent timing window over a calibrated batch.

use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::hint::black_box;
use std::io::{self, BufWriter, Write as _};
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eidos_color::{ColorToLuma, ColorToLumaArgs};
use eidos_core::{EdgeFrame, FourCc, FrameLease, FrameLeaseCompat as _, LumaFrame, MaskFrame};
use eidos_filter::{
    BlurConfig, BorderMode, BoxBlur, ConvolutionConfig, ConvolveLuma, EdgeArgs, FrameToFrameArgs,
    GaussianBlur, KernelNormalization, MedianBlur, SobelEdges,
};
use eidos_geometry::{
    AffineTransform, CropArgs, FlipArgs, FlipAxis, FrameCropper, FrameFlipper, FrameRotator,
    FrameWarper, Interpolation, NearestResizer, RectI, ResizeArgs, RotateArgs, Rotation,
    WarpAffineArgs,
};
use eidos_mask::{
    Morphology, MorphologyArgs, MorphologyConfig, MorphologyOp, ThresholdArgs, ThresholdConfig,
    ThresholdLuma,
};
use image::{GrayImage, RgbImage, imageops};
use sha2::{Digest, Sha256};

type AnyError = Box<dyn Error>;
type BenchResult<T> = Result<T, AnyError>;

const FNV_OFFSET: u64 = 14_695_981_039_346_656_037;
const FNV_PRIME: u64 = 1_099_511_628_211;
const IMAGE_RS_VERSION: &str = "0.25.10";
const SHARPEN_3X3_KERNEL: &[i16; 9] = &[0, -1, 0, -1, 5, -1, 0, -1, 0];
const AFFINE_TRANSLATE_X: f32 = 7.0;
const AFFINE_TRANSLATE_Y: f32 = -5.0;

#[derive(Clone, Debug)]
struct Args {
    input: PathBuf,
    csv_out: Option<PathBuf>,
    canonical_rgb_out: Option<PathBuf>,
    canonical_luma_out: Option<PathBuf>,
    samples: usize,
    warmup: u64,
    min_sample_time: Duration,
    max_batch: u64,
    implementations: BTreeSet<String>,
    operations: Option<BTreeSet<String>>,
}

#[derive(Clone, Copy, Debug)]
struct Dimensions {
    input_width: u32,
    input_height: u32,
    output_width: u32,
    output_height: u32,
}

impl Dimensions {
    fn full(width: u32, height: u32) -> Self {
        Self {
            input_width: width,
            input_height: height,
            output_width: width,
            output_height: height,
        }
    }

    fn half(width: u32, height: u32) -> Self {
        Self {
            input_width: width,
            input_height: height,
            output_width: (width / 2).max(1),
            output_height: (height / 2).max(1),
        }
    }

    fn output_pixels(self) -> u128 {
        u128::from(self.output_width) * u128::from(self.output_height)
    }
}

#[derive(Clone, Debug)]
struct SampleRow {
    implementation: String,
    operation: &'static str,
    sample: usize,
    batch: u64,
    elapsed_ns: u128,
    ns_per_iter: f64,
    mpix_per_s: f64,
    dimensions: Dimensions,
    checksum: u64,
}

#[derive(Clone, Copy, Debug)]
enum BenchAction {
    Run,
    Checksum,
}

struct Inputs {
    rgb_image: RgbImage,
    gray_image: GrayImage,
    rgb_frame: FrameLease,
    luma_frame: LumaFrame,
}

fn main() -> BenchResult<()> {
    let args = parse_args()?;
    let input_bytes = fs::read(&args.input)?;
    let input_sha256 = sha256_hex(&input_bytes);
    let decoded = image::load_from_memory(&input_bytes)?;
    let rgb_image = decoded.to_rgb8();
    let gray_image = decoded.to_luma8();
    drop(decoded);

    if rgb_image.dimensions() != gray_image.dimensions() {
        return Err(invalid_input("decoded RGB and luma dimensions differ").into());
    }
    let (width, height) = gray_image.dimensions();
    if width < 2 || height < 2 {
        return Err(invalid_input("benchmark input must be at least 2x2").into());
    }
    if wants_operation(&args, "resize_area_half_2x2")
        && (!width.is_multiple_of(2) || !height.is_multiple_of(2))
    {
        return Err(invalid_input(
            "resize_area_half_2x2 requires even input dimensions for an exact 2x2 block mapping",
        )
        .into());
    }

    if let Some(path) = args.canonical_rgb_out.as_deref() {
        write_binary_pnm(path, b"P6", width, height, rgb_image.as_raw())?;
    }
    if let Some(path) = args.canonical_luma_out.as_deref() {
        write_binary_pnm(path, b"P5", width, height, gray_image.as_raw())?;
    }

    let rgb_frame = rgb_frame_from_image(&rgb_image)?;
    let luma_frame = luma_frame_from_image(&gray_image)?;
    let inputs = Inputs {
        rgb_image,
        gray_image,
        rgb_frame,
        luma_frame,
    };

    let mut rows = Vec::new();
    if args.implementations.contains("eidos") {
        run_eidos_benchmarks(&args, &inputs, &mut rows)?;
    }
    if args.implementations.contains("image-rs") {
        run_image_rs_benchmarks(&args, &inputs, &mut rows)?;
    }

    let mut output = String::new();
    write_provenance(&mut output, &args, &inputs, &input_sha256, rows.len())?;
    write_csv(&mut output, &rows)?;
    match args.csv_out.as_deref() {
        Some(path) => fs::write(path, output)?,
        None => print!("{output}"),
    }
    Ok(())
}

fn run_eidos_benchmarks(
    args: &Args,
    inputs: &Inputs,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let (width, height) = inputs.gray_image.dimensions();
    let full = Dimensions::full(width, height);
    let half = Dimensions::half(width, height);
    let implementation = eidos_implementation_label();
    let wants_binary_morphology = wants_operation(args, "morphology_erode_binary_3x3")
        || wants_operation(args, "morphology_open_binary_3x3");
    // Morphology's source construction is deliberately outside every timed
    // region. Both Eidos and OpenCV consume the same >=128 binary workload.
    let mut binary_mask = if wants_binary_morphology {
        let mut mask = allocate_mask(width, height)?;
        ThresholdLuma::new(ThresholdConfig { level: 128 }).apply(ThresholdArgs {
            src: inputs.luma_frame.as_frame().into(),
            dst: &mut mask,
        })?;
        Some(mask)
    } else {
        None
    };

    if wants_operation(args, "rgb_to_luma") {
        let mut op = ColorToLuma::new();
        let mut dst = allocate_luma(width, height)?;
        measure_operation(
            args,
            &implementation,
            "rgb_to_luma",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.apply(ColorToLumaArgs {
                        src: (&inputs.rgb_frame).into(),
                        dst: &mut dst,
                    })?;
                    black_box(dst.as_frame());
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(dst.as_frame()),
            },
            rows,
        )?;
    }

    if wants_operation(args, "threshold_fixed_128") {
        let mut op = ThresholdLuma::new(ThresholdConfig { level: 128 });
        let mut dst = allocate_mask(width, height)?;
        measure_operation(
            args,
            &implementation,
            "threshold_fixed_128",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.apply(ThresholdArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                    })?;
                    black_box(dst.as_frame());
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(dst.as_frame()),
            },
            rows,
        )?;
    }

    if wants_operation(args, "resize_nearest_half") {
        let mut op = NearestResizer::new();
        let mut dst = eidos_frame::allocate(FourCc::R8, half.output_width, half.output_height)?;
        measure_operation(
            args,
            &implementation,
            "resize_nearest_half",
            half,
            |action| match action {
                BenchAction::Run => {
                    op.apply(ResizeArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                        interpolation: Interpolation::Nearest,
                    })?;
                    black_box(&dst);
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(&dst),
            },
            rows,
        )?;
    }

    if wants_operation(args, "resize_linear_half") {
        let mut op = NearestResizer::new();
        let mut dst = eidos_frame::allocate(FourCc::R8, half.output_width, half.output_height)?;
        measure_operation(
            args,
            &implementation,
            "resize_linear_half",
            half,
            |action| match action {
                BenchAction::Run => {
                    op.apply(ResizeArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                        interpolation: Interpolation::Linear,
                    })?;
                    black_box(&dst);
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(&dst),
            },
            rows,
        )?;
    }

    if wants_operation(args, "resize_area_half_2x2") {
        let mut op = NearestResizer::new();
        let mut dst = eidos_frame::allocate(FourCc::R8, half.output_width, half.output_height)?;
        measure_operation(
            args,
            &implementation,
            "resize_area_half_2x2",
            half,
            |action| match action {
                BenchAction::Run => {
                    op.apply(ResizeArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                        interpolation: Interpolation::Area,
                    })?;
                    black_box(&dst);
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(&dst),
            },
            rows,
        )?;
    }

    if wants_operation(args, "box_blur_3x3") {
        let mut op = BoxBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        });
        let mut dst = allocate_luma(width, height)?;
        measure_operation(
            args,
            &implementation,
            "box_blur_3x3",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.apply(FrameToFrameArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                    })?;
                    black_box(dst.as_frame());
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(dst.as_frame()),
            },
            rows,
        )?;
    }

    if wants_operation(args, "gaussian_binomial_3x3") {
        let mut op = GaussianBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        });
        let mut dst = allocate_luma(width, height)?;
        measure_operation(
            args,
            &implementation,
            "gaussian_binomial_3x3",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.apply(FrameToFrameArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                    })?;
                    black_box(dst.as_frame());
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(dst.as_frame()),
            },
            rows,
        )?;
    }

    if wants_operation(args, "median_3x3_clamp") {
        let mut op = MedianBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        });
        let mut dst = allocate_luma(width, height)?;
        measure_operation(
            args,
            &implementation,
            "median_3x3_clamp",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.apply(FrameToFrameArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                    })?;
                    black_box(dst.as_frame());
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(dst.as_frame()),
            },
            rows,
        )?;
    }

    if wants_operation(args, "sharpen_cross_3x3_clamp") {
        let mut op = ConvolveLuma::new(ConvolutionConfig {
            kernel: SHARPEN_3X3_KERNEL,
            width: 3,
            height: 3,
            divisor: 1,
            offset: 0,
            border: BorderMode::Clamp,
            normalization: KernelNormalization::None,
        });
        let mut dst = allocate_luma(width, height)?;
        measure_operation(
            args,
            &implementation,
            "sharpen_cross_3x3_clamp",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.apply(FrameToFrameArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                    })?;
                    black_box(dst.as_frame());
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(dst.as_frame()),
            },
            rows,
        )?;
    }

    if wants_operation(args, "sobel_l1_div4") {
        let mut op = SobelEdges::new();
        let mut dst = allocate_edge(width, height)?;
        measure_operation(
            args,
            &implementation,
            "sobel_l1_div4",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.apply(EdgeArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                    })?;
                    black_box(dst.as_frame());
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(dst.as_frame()),
            },
            rows,
        )?;
    }

    if wants_operation(args, "flip_horizontal") {
        let mut op = FrameFlipper::new();
        let mut dst = eidos_frame::allocate(FourCc::R8, width, height)?;
        measure_operation(
            args,
            &implementation,
            "flip_horizontal",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.apply(FlipArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                        axis: FlipAxis::Horizontal,
                    })?;
                    black_box(&dst);
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(&dst),
            },
            rows,
        )?;
    }

    if wants_operation(args, "rotate_180") {
        let mut op = FrameRotator::new();
        let mut dst = eidos_frame::allocate(FourCc::R8, width, height)?;
        measure_operation(
            args,
            &implementation,
            "rotate_180",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.apply(RotateArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                        rotation: Rotation::Rotate180,
                    })?;
                    black_box(&dst);
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(&dst),
            },
            rows,
        )?;
    }

    if wants_operation(args, "center_crop_half") {
        let mut op = FrameCropper::new();
        let mut dst = eidos_frame::allocate(FourCc::R8, half.output_width, half.output_height)?;
        let rect = center_half_rect(width, height);
        measure_operation(
            args,
            &implementation,
            "center_crop_half",
            half,
            |action| match action {
                BenchAction::Run => {
                    op.apply(CropArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                        rect,
                    })?;
                    black_box(&dst);
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(&dst),
            },
            rows,
        )?;
    }

    if wants_operation(args, "morphology_erode_binary_3x3") {
        let src = binary_mask
            .as_ref()
            .ok_or_else(|| invalid_input("binary morphology source was not prepared"))?;
        let mut op = Morphology::new(MorphologyConfig {
            op: MorphologyOp::Erode,
            radius: 1,
        });
        let mut dst = allocate_mask(width, height)?;
        measure_operation(
            args,
            &implementation,
            "morphology_erode_binary_3x3",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.apply(MorphologyArgs { src, dst: &mut dst })?;
                    black_box(dst.as_frame());
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(dst.as_frame()),
            },
            rows,
        )?;
    }

    if wants_operation(args, "morphology_open_binary_3x3") {
        let src = binary_mask
            .take()
            .ok_or_else(|| invalid_input("binary morphology source was not prepared"))?;
        let mut op = Morphology::new(MorphologyConfig {
            op: MorphologyOp::Open,
            radius: 1,
        });
        let mut dst = allocate_mask(width, height)?;
        measure_operation(
            args,
            &implementation,
            "morphology_open_binary_3x3",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.apply(MorphologyArgs {
                        src: &src,
                        dst: &mut dst,
                    })?;
                    black_box(dst.as_frame());
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(dst.as_frame()),
            },
            rows,
        )?;
    }

    if wants_operation(args, "warp_affine_translate_nearest_replicate") {
        let mut op = FrameWarper::new();
        let mut dst = eidos_frame::allocate(FourCc::R8, width, height)?;
        let dst_to_src = AffineTransform::translation(AFFINE_TRANSLATE_X, AFFINE_TRANSLATE_Y);
        measure_operation(
            args,
            &implementation,
            "warp_affine_translate_nearest_replicate",
            full,
            |action| match action {
                BenchAction::Run => {
                    op.warp_affine(WarpAffineArgs {
                        src: inputs.luma_frame.as_frame().into(),
                        dst: &mut dst,
                        dst_to_src,
                        interpolation: Interpolation::Nearest,
                        border: BorderMode::Clamp,
                    })?;
                    black_box(&dst);
                    Ok(0)
                }
                BenchAction::Checksum => checksum_r8_frame(&dst),
            },
            rows,
        )?;
    }

    Ok(())
}

fn run_image_rs_benchmarks(
    args: &Args,
    inputs: &Inputs,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let (width, height) = inputs.gray_image.dimensions();
    let full = Dimensions::full(width, height);
    let half = Dimensions::half(width, height);
    let implementation = format!("image-rs-{IMAGE_RS_VERSION}");

    if wants_operation(args, "rgb_to_luma") {
        let mut dst = GrayImage::new(width, height);
        measure_operation(
            args,
            &implementation,
            "rgb_to_luma",
            full,
            |action| match action {
                BenchAction::Run => {
                    dst = imageops::grayscale(&inputs.rgb_image);
                    black_box(dst.as_raw());
                    Ok(0)
                }
                BenchAction::Checksum => Ok(checksum_bytes(dst.as_raw())),
            },
            rows,
        )?;
    }

    if wants_operation(args, "resize_nearest_half_image_rs_center") {
        let mut dst = GrayImage::new(half.output_width, half.output_height);
        measure_operation(
            args,
            &implementation,
            "resize_nearest_half_image_rs_center",
            half,
            |action| match action {
                BenchAction::Run => {
                    dst = imageops::resize(
                        &inputs.gray_image,
                        half.output_width,
                        half.output_height,
                        imageops::FilterType::Nearest,
                    );
                    black_box(dst.as_raw());
                    Ok(0)
                }
                BenchAction::Checksum => Ok(checksum_bytes(dst.as_raw())),
            },
            rows,
        )?;
    }

    if wants_operation(args, "resize_triangle_half_image_rs_antialias") {
        let mut dst = GrayImage::new(half.output_width, half.output_height);
        measure_operation(
            args,
            &implementation,
            "resize_triangle_half_image_rs_antialias",
            half,
            |action| match action {
                BenchAction::Run => {
                    dst = imageops::resize(
                        &inputs.gray_image,
                        half.output_width,
                        half.output_height,
                        imageops::FilterType::Triangle,
                    );
                    black_box(dst.as_raw());
                    Ok(0)
                }
                BenchAction::Checksum => Ok(checksum_bytes(dst.as_raw())),
            },
            rows,
        )?;
    }

    if wants_operation(args, "gaussian_sigma_0_8_image_rs") {
        let mut dst = GrayImage::new(width, height);
        measure_operation(
            args,
            &implementation,
            "gaussian_sigma_0_8_image_rs",
            full,
            |action| match action {
                BenchAction::Run => {
                    dst = imageops::blur(&inputs.gray_image, 0.8);
                    black_box(dst.as_raw());
                    Ok(0)
                }
                BenchAction::Checksum => Ok(checksum_bytes(dst.as_raw())),
            },
            rows,
        )?;
    }

    if wants_operation(args, "flip_horizontal") {
        let mut dst = GrayImage::new(width, height);
        measure_operation(
            args,
            &implementation,
            "flip_horizontal",
            full,
            |action| match action {
                BenchAction::Run => {
                    imageops::flip_horizontal_in(&inputs.gray_image, &mut dst)?;
                    black_box(dst.as_raw());
                    Ok(0)
                }
                BenchAction::Checksum => Ok(checksum_bytes(dst.as_raw())),
            },
            rows,
        )?;
    }

    if wants_operation(args, "rotate_180") {
        let mut dst = GrayImage::new(width, height);
        measure_operation(
            args,
            &implementation,
            "rotate_180",
            full,
            |action| match action {
                BenchAction::Run => {
                    imageops::rotate180_in(&inputs.gray_image, &mut dst)?;
                    black_box(dst.as_raw());
                    Ok(0)
                }
                BenchAction::Checksum => Ok(checksum_bytes(dst.as_raw())),
            },
            rows,
        )?;
    }

    if wants_operation(args, "center_crop_half") {
        let rect = center_half_rect(width, height);
        let mut dst = GrayImage::new(half.output_width, half.output_height);
        measure_operation(
            args,
            &implementation,
            "center_crop_half",
            half,
            |action| match action {
                BenchAction::Run => {
                    dst = imageops::crop_imm(
                        &inputs.gray_image,
                        rect.x as u32,
                        rect.y as u32,
                        rect.width,
                        rect.height,
                    )
                    .to_image();
                    black_box(dst.as_raw());
                    Ok(0)
                }
                BenchAction::Checksum => Ok(checksum_bytes(dst.as_raw())),
            },
            rows,
        )?;
    }

    Ok(())
}

fn measure_operation<Run>(
    args: &Args,
    implementation: &str,
    operation: &'static str,
    dimensions: Dimensions,
    mut action: Run,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()>
where
    Run: FnMut(BenchAction) -> BenchResult<u64>,
{
    for _ in 0..args.warmup {
        let _ = action(BenchAction::Run)?;
    }
    let batch = calibrate_batch(args, &mut action)?;
    eprintln!("benchmarking {implementation}/{operation} batch={batch}");
    for sample in 0..args.samples {
        let elapsed = time_batch(batch, &mut action)?;
        let elapsed_ns = elapsed.as_nanos();
        let ns_per_iter = elapsed_ns as f64 / batch as f64;
        let mpix_per_s = if ns_per_iter > 0.0 {
            dimensions.output_pixels() as f64 * 1_000.0 / ns_per_iter
        } else {
            0.0
        };
        rows.push(SampleRow {
            implementation: implementation.to_owned(),
            operation,
            sample,
            batch,
            elapsed_ns,
            ns_per_iter,
            mpix_per_s,
            dimensions,
            checksum: action(BenchAction::Checksum)?,
        });
    }
    Ok(())
}

fn calibrate_batch<Run>(args: &Args, run_once: &mut Run) -> BenchResult<u64>
where
    Run: FnMut(BenchAction) -> BenchResult<u64>,
{
    let target_ns = args.min_sample_time.as_nanos().max(1);
    let mut batch = 1u64;
    loop {
        let elapsed_ns = time_batch(batch, run_once)?.as_nanos();
        if elapsed_ns >= target_ns || batch >= args.max_batch {
            return Ok(batch);
        }
        let estimated = if elapsed_ns == 0 {
            batch.saturating_mul(8)
        } else {
            let numerator = target_ns.saturating_mul(u128::from(batch));
            u64::try_from(numerator.div_ceil(elapsed_ns)).unwrap_or(u64::MAX)
        };
        batch = estimated
            .max(batch.saturating_add(1))
            .min(batch.saturating_mul(8))
            .min(args.max_batch);
    }
}

fn time_batch<Run>(batch: u64, run_once: &mut Run) -> BenchResult<Duration>
where
    Run: FnMut(BenchAction) -> BenchResult<u64>,
{
    let start = Instant::now();
    for _ in 0..batch {
        let _ = run_once(BenchAction::Run)?;
    }
    Ok(start.elapsed())
}

fn rgb_frame_from_image(image: &RgbImage) -> BenchResult<FrameLease> {
    let (width, height) = image.dimensions();
    let mut frame = eidos_frame::allocate(FourCc::RGB3, width, height)?;
    let row_bytes = width as usize * 3;
    let source = image.as_raw();
    let mut rows = frame.visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        let start = y * row_bytes;
        row.data()[..row_bytes].copy_from_slice(&source[start..start + row_bytes]);
    });
    Ok(frame)
}

fn luma_frame_from_image(image: &GrayImage) -> BenchResult<LumaFrame> {
    let (width, height) = image.dimensions();
    let mut frame = eidos_frame::allocate(FourCc::R8, width, height)?;
    let row_bytes = width as usize;
    let source = image.as_raw();
    let mut rows = frame.visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        let start = y * row_bytes;
        row.data()[..row_bytes].copy_from_slice(&source[start..start + row_bytes]);
    });
    Ok(LumaFrame::try_from_frame(frame)?)
}

fn allocate_luma(width: u32, height: u32) -> BenchResult<LumaFrame> {
    Ok(LumaFrame::try_from_frame(eidos_frame::allocate(
        FourCc::R8,
        width,
        height,
    )?)?)
}

fn allocate_mask(width: u32, height: u32) -> BenchResult<MaskFrame> {
    Ok(MaskFrame::try_from_frame(eidos_frame::allocate(
        FourCc::R8,
        width,
        height,
    )?)?)
}

fn allocate_edge(width: u32, height: u32) -> BenchResult<EdgeFrame> {
    Ok(EdgeFrame::try_from_frame(eidos_frame::allocate(
        FourCc::R8,
        width,
        height,
    )?)?)
}

fn center_half_rect(width: u32, height: u32) -> RectI {
    let crop_width = (width / 2).max(1);
    let crop_height = (height / 2).max(1);
    RectI {
        x: ((width - crop_width) / 2) as i32,
        y: ((height - crop_height) / 2) as i32,
        width: crop_width,
        height: crop_height,
    }
}

fn checksum_r8_frame(frame: &FrameLease) -> BenchResult<u64> {
    let width = frame.descriptor().width as usize;
    let height = frame.descriptor().height as usize;
    let rows = frame.visible_rows(0)?;
    let mut hash = FNV_OFFSET;
    for row in rows.iter().take(height) {
        for byte in row.data().iter().take(width) {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(FNV_PRIME);
        }
    }
    Ok(hash)
}

fn checksum_bytes(bytes: &[u8]) -> u64 {
    let mut hash = FNV_OFFSET;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

fn checksum_thresholded_bytes(bytes: &[u8], level: u8) -> u64 {
    let mut hash = FNV_OFFSET;
    for byte in bytes {
        hash ^= u64::from(if *byte >= level { 255u8 } else { 0u8 });
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

fn sha256_hex(bytes: &[u8]) -> String {
    // sha2 0.11 digests are `hybrid_array::Array`s, which have no `LowerHex`.
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .fold(String::with_capacity(64), |mut out, byte| {
            use std::fmt::Write as _;
            let _ = write!(out, "{byte:02x}");
            out
        })
}

fn write_binary_pnm(
    path: &std::path::Path,
    magic: &[u8; 2],
    width: u32,
    height: u32,
    pixels: &[u8],
) -> BenchResult<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let mut writer = BufWriter::new(fs::File::create(path)?);
    writer.write_all(magic)?;
    writeln!(writer, "\n{width} {height}\n255")?;
    writer.write_all(pixels)?;
    writer.flush()?;
    Ok(())
}

fn wants_operation(args: &Args, operation: &str) -> bool {
    args.operations
        .as_ref()
        .is_none_or(|operations| operations.contains(operation))
}

fn eidos_implementation_label() -> String {
    implementation_label(
        cfg!(feature = "x86"),
        cfg!(feature = "simd"),
        cfg!(feature = "neon"),
        cfg!(feature = "rayon"),
    )
}

fn implementation_label(x86: bool, simd: bool, neon: bool, rayon: bool) -> String {
    let mut features = Vec::new();
    if x86 {
        features.push("x86");
    }
    if simd {
        features.push("simd");
    }
    if neon {
        features.push("neon");
    }
    if rayon {
        features.push("rayon");
    }
    if features.is_empty() {
        "eidos-scalar".to_owned()
    } else {
        format!("eidos-{}", features.join("+"))
    }
}

fn write_provenance(
    out: &mut String,
    args: &Args,
    inputs: &Inputs,
    input_sha256: &str,
    row_count: usize,
) -> std::fmt::Result {
    let (width, height) = inputs.gray_image.dimensions();
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    let features = [
        ("x86", cfg!(feature = "x86")),
        ("simd", cfg!(feature = "simd")),
        ("neon", cfg!(feature = "neon")),
        ("rayon", cfg!(feature = "rayon")),
    ]
    .into_iter()
    .filter_map(|(name, enabled)| enabled.then_some(name))
    .collect::<Vec<_>>()
    .join(",");
    let features = if features.is_empty() {
        "none".to_owned()
    } else {
        features
    };
    let git_status = command_output("git", &["status", "--porcelain"]);
    let git_dirty = !git_status.trim().is_empty() && git_status != "unknown";
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };

    writeln!(out, "# format=eidos-myra-ops-bench-v2")?;
    writeln!(out, "# unix_timestamp={timestamp}")?;
    writeln!(
        out,
        "# input={}",
        sanitize(&args.input.display().to_string())
    )?;
    writeln!(out, "# input_sha256={input_sha256}")?;
    writeln!(out, "# input_dimensions={width}x{height}")?;
    writeln!(
        out,
        "# input_rgb_fnv1a64={}",
        checksum_bytes(inputs.rgb_image.as_raw())
    )?;
    writeln!(
        out,
        "# input_luma_fnv1a64={}",
        checksum_bytes(inputs.gray_image.as_raw())
    )?;
    writeln!(
        out,
        "# morphology_binary_input_fnv1a64={}",
        checksum_thresholded_bytes(inputs.gray_image.as_raw(), 128)
    )?;
    writeln!(out, "# decode_timed=false")?;
    writeln!(
        out,
        "# canonical_rgb_out={}",
        args.canonical_rgb_out.as_deref().map_or_else(
            || "none".to_owned(),
            |path| sanitize(&path.display().to_string())
        )
    )?;
    writeln!(
        out,
        "# canonical_luma_out={}",
        args.canonical_luma_out.as_deref().map_or_else(
            || "none".to_owned(),
            |path| sanitize(&path.display().to_string())
        )
    )?;
    writeln!(out, "# eidos_version={}", env!("CARGO_PKG_VERSION"))?;
    writeln!(out, "# image_rs_version={IMAGE_RS_VERSION}")?;
    writeln!(out, "# profile={profile}")?;
    writeln!(
        out,
        "# rustc={}",
        sanitize(&command_output("rustc", &["-Vv"]))
    )?;
    writeln!(out, "# target_arch={}", std::env::consts::ARCH)?;
    writeln!(out, "# target_os={}", std::env::consts::OS)?;
    writeln!(out, "# cpu_model={}", sanitize(&cpu_model()))?;
    writeln!(out, "# eidos_features={features}")?;
    writeln!(
        out,
        "# rayon_num_threads={}",
        sanitize(&std::env::var("RAYON_NUM_THREADS").unwrap_or_else(|_| "unset".to_owned()))
    )?;
    writeln!(
        out,
        "# git_commit={}",
        sanitize(&command_output("git", &["rev-parse", "HEAD"]))
    )?;
    writeln!(out, "# git_dirty={git_dirty}")?;
    writeln!(out, "# samples={}", args.samples)?;
    writeln!(out, "# warmup_iterations={}", args.warmup)?;
    writeln!(
        out,
        "# min_sample_time_ns={}",
        args.min_sample_time.as_nanos()
    )?;
    writeln!(out, "# max_batch={}", args.max_batch)?;
    writeln!(
        out,
        "# implementations={}",
        args.implementations
            .iter()
            .cloned()
            .collect::<Vec<_>>()
            .join(",")
    )?;
    writeln!(
        out,
        "# operations={}",
        args.operations.as_ref().map_or_else(
            || "all".to_owned(),
            |operations| operations.iter().cloned().collect::<Vec<_>>().join(",")
        )
    )?;
    writeln!(out, "# rows={row_count}")?;
    writeln!(out, "# checksum=fnv1a64-visible-output-row-major")?;
    writeln!(
        out,
        "# timed_region=operation-only; setup/decode/eidos-destination-allocation excluded"
    )?;
    writeln!(
        out,
        "# semantic.rgb_to_luma=Rec.601 RGB-to-luma; integer rounding may differ by implementation"
    )?;
    writeln!(
        out,
        "# semantic.threshold_fixed_128=255 when source >= 128, otherwise 0"
    )?;
    writeln!(
        out,
        "# semantic.resize_nearest_half=Eidos corner mapping floor(d*src/dst); OpenCV INTER_NEAREST comparison"
    )?;
    writeln!(
        out,
        "# semantic.resize_linear_half=OpenCV-compatible half-pixel bilinear resize"
    )?;
    writeln!(
        out,
        "# semantic.resize_area_half_2x2=exact 2x luma downsample; each output is round-nearest mean of a non-overlapping 2x2 source block"
    )?;
    writeln!(
        out,
        "# semantic.resize_nearest_half_image_rs_center=image-rs center-mapped nearest; intentionally separate operation ID"
    )?;
    writeln!(
        out,
        "# semantic.resize_triangle_half_image_rs_antialias=image-rs antialiased Triangle downsample; intentionally separate operation ID"
    )?;
    writeln!(
        out,
        "# semantic.box_blur_3x3=normalized 3x3 box, clamp/replicate border, nearest integer rounding"
    )?;
    writeln!(
        out,
        "# semantic.gaussian_binomial_3x3=separable [1,2,1] kernel, clamp/replicate border, divide 16 with nearest rounding"
    )?;
    writeln!(
        out,
        "# semantic.gaussian_sigma_0_8_image_rs=image-rs continuous Gaussian sigma 0.8; not binomial-3x3 equivalent"
    )?;
    writeln!(
        out,
        "# semantic.median_3x3_clamp=3x3 luma median with replicated/clamped source coordinates"
    )?;
    writeln!(
        out,
        "# semantic.sharpen_cross_3x3_clamp=3x3 [0,-1,0;-1,5,-1;0,-1,0] luma correlation with replicate border and u8 saturation"
    )?;
    writeln!(
        out,
        "# semantic.sobel_l1_div4=3x3 Sobel, clamp/replicate border, min(255,(abs(gx)+abs(gy))/4)"
    )?;
    writeln!(
        out,
        "# semantic.flip_horizontal=out-of-place horizontal flip of luma"
    )?;
    writeln!(
        out,
        "# semantic.rotate_180=out-of-place 180-degree rotation of luma"
    )?;
    writeln!(
        out,
        "# semantic.center_crop_half=copy centered floor(width/2) by floor(height/2) luma rectangle; floor-leading offset for odd dimensions"
    )?;
    writeln!(
        out,
        "# semantic.morphology_erode_binary_3x3=3x3 rectangular erosion of precomputed source>=128 mask with constant-zero exterior"
    )?;
    writeln!(
        out,
        "# semantic.morphology_open_binary_3x3=3x3 rectangular binary erosion then dilation of precomputed source>=128 mask; constant-zero exterior for both stages"
    )?;
    writeln!(
        out,
        "# semantic.warp_affine_translate_nearest_replicate=integer destination-to-source translation (+7,-5), nearest sampling, replicate border"
    )?;
    writeln!(
        out,
        "# allocation.eidos=operation/destination/scratch reused after same-instance warmup"
    )?;
    writeln!(
        out,
        "# allocation.image-rs.rgb_to_luma=public API allocates output per iteration"
    )?;
    writeln!(
        out,
        "# allocation.image-rs.resize=public API allocates output and intermediate per iteration"
    )?;
    writeln!(
        out,
        "# allocation.image-rs.gaussian=public API allocates output per iteration"
    )?;
    writeln!(
        out,
        "# allocation.image-rs.flip_rotate=caller-provided destination reused"
    )?;
    writeln!(
        out,
        "# allocation.image-rs.center_crop_half=public crop view materialized with to_image; allocation included per iteration"
    )?;
    writeln!(
        out,
        "# excluded.image-rs.threshold=no public threshold operation"
    )?;
    writeln!(
        out,
        "# excluded.image-rs.box_blur_3x3=filter3x3 leaves borders zero instead of clamp/replicate"
    )?;
    writeln!(out, "# excluded.image-rs.sobel=no public Sobel operation")?;
    writeln!(
        out,
        "# excluded.image-rs.new_filter_ops=no public exact median, 2x2-area, binary-morphology, or affine-warp destination-reuse APIs"
    )?;
    writeln!(
        out,
        "# excluded.equalize_histogram=Eidos API is in-place; repeated calls mutate the benchmark input, while restoring it would time a full-frame copy rather than isolate equalization"
    )?;
    Ok(())
}

fn write_csv(out: &mut String, rows: &[SampleRow]) -> std::fmt::Result {
    writeln!(
        out,
        "implementation,operation,sample,batch,elapsed_ns,ns_per_iter,mpix_per_s,input_width,input_height,output_width,output_height,checksum"
    )?;
    for row in rows {
        writeln!(
            out,
            "{},{},{},{},{},{:.3},{:.6},{},{},{},{},{}",
            row.implementation,
            row.operation,
            row.sample,
            row.batch,
            row.elapsed_ns,
            row.ns_per_iter,
            row.mpix_per_s,
            row.dimensions.input_width,
            row.dimensions.input_height,
            row.dimensions.output_width,
            row.dimensions.output_height,
            row.checksum,
        )?;
    }
    Ok(())
}

fn parse_args() -> BenchResult<Args> {
    let mut args = Args {
        input: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../Myra.jpg"),
        csv_out: None,
        canonical_rgb_out: None,
        canonical_luma_out: None,
        samples: 20,
        warmup: 3,
        min_sample_time: Duration::from_millis(100),
        max_batch: 1_048_576,
        implementations: ["eidos".to_owned(), "image-rs".to_owned()]
            .into_iter()
            .collect(),
        operations: None,
    };
    let raw = std::env::args().skip(1).collect::<Vec<_>>();
    let mut index = 0usize;
    while index < raw.len() {
        let name = raw[index].as_str();
        match name {
            "--input" => args.input = PathBuf::from(value_after(&raw, &mut index, name)?),
            "--csv-out" => {
                let value = value_after(&raw, &mut index, name)?;
                args.csv_out = (value != "-").then(|| PathBuf::from(value));
            }
            "--canonical-rgb-out" => {
                args.canonical_rgb_out = Some(PathBuf::from(value_after(&raw, &mut index, name)?));
            }
            "--canonical-luma-out" => {
                args.canonical_luma_out = Some(PathBuf::from(value_after(&raw, &mut index, name)?));
            }
            "--samples" => {
                args.samples = parse_value(value_after(&raw, &mut index, name)?, name)?;
            }
            "--warmup" => {
                args.warmup = parse_value(value_after(&raw, &mut index, name)?, name)?;
            }
            "--min-sample-ms" => {
                let milliseconds: f64 = parse_value(value_after(&raw, &mut index, name)?, name)?;
                if !milliseconds.is_finite() || milliseconds <= 0.0 {
                    return Err(invalid_input("--min-sample-ms must be finite and > 0").into());
                }
                args.min_sample_time = Duration::from_secs_f64(milliseconds / 1_000.0);
            }
            "--max-batch" => {
                args.max_batch = parse_value(value_after(&raw, &mut index, name)?, name)?;
            }
            "--implementations" => {
                args.implementations = csv_set(value_after(&raw, &mut index, name)?);
            }
            "--operations" => {
                args.operations = Some(csv_set(value_after(&raw, &mut index, name)?));
            }
            "--help" | "-h" => {
                print_help();
                std::process::exit(0);
            }
            _ => return Err(invalid_input(format!("unknown argument `{name}`")).into()),
        }
        index += 1;
    }
    if args.samples == 0 {
        return Err(invalid_input("--samples must be > 0").into());
    }
    if args.max_batch == 0 {
        return Err(invalid_input("--max-batch must be > 0").into());
    }
    if args.implementations.is_empty()
        || !args
            .implementations
            .iter()
            .all(|name| matches!(name.as_str(), "eidos" | "image-rs"))
    {
        return Err(invalid_input("--implementations must contain eidos and/or image-rs").into());
    }
    if args.operations.as_ref().is_some_and(BTreeSet::is_empty) {
        return Err(invalid_input("--operations must not be empty").into());
    }
    Ok(args)
}

fn value_after<'a>(raw: &'a [String], index: &mut usize, name: &str) -> BenchResult<&'a str> {
    *index += 1;
    raw.get(*index)
        .map(String::as_str)
        .ok_or_else(|| invalid_input(format!("{name} requires a value")).into())
}

fn parse_value<T>(value: &str, name: &str) -> BenchResult<T>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    value
        .parse()
        .map_err(|error| invalid_input(format!("invalid {name} value `{value}`: {error}")).into())
}

fn csv_set(value: &str) -> BTreeSet<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

fn print_help() {
    println!(
        "usage: myra_ops_bench [options]\n\
         \n\
         --input PATH             Image input (default: repository Myra.jpg)\n\
         --csv-out PATH|-         CSV output; '-' writes stdout (default: stdout)\n\
         --canonical-rgb-out PATH Export decoded RGB pixels as binary PPM\n\
         --canonical-luma-out PATH Export decoded luma pixels as binary PGM\n\
         --samples N              Independent samples per operation (default: 20)\n\
         --warmup N               Untimed same-instance warmup calls (default: 3)\n\
         --min-sample-ms MS       Minimum calibrated timing window (default: 100)\n\
         --max-batch N            Calibration batch cap (default: 1048576)\n\
         --implementations CSV    eidos,image-rs (default: both)\n\
         --operations CSV         Optional exact operation-ID filter\n"
    );
}

fn command_output(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|output| !output.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn cpu_model() -> String {
    fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|contents| {
            contents.lines().find_map(|line| {
                let (name, value) = line.split_once(':')?;
                matches!(name.trim(), "model name" | "Model" | "Hardware")
                    .then(|| value.trim().to_owned())
            })
        })
        .unwrap_or_else(|| "unknown".to_owned())
}

fn sanitize(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

#[cfg(test)]
mod tests {
    use super::{eidos_implementation_label, implementation_label};

    #[test]
    fn implementation_labels_are_truthful_and_canonical() {
        let canonical = ["x86", "simd", "neon", "rayon"];
        for mask in 0_u8..16 {
            let enabled = [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0, mask & 8 != 0];
            let suffix = canonical
                .iter()
                .zip(enabled)
                .filter_map(|(feature, enabled)| enabled.then_some(*feature))
                .collect::<Vec<_>>()
                .join("+");
            let expected = if suffix.is_empty() {
                "eidos-scalar".to_owned()
            } else {
                format!("eidos-{suffix}")
            };
            assert_eq!(
                implementation_label(enabled[0], enabled[1], enabled[2], enabled[3]),
                expected,
            );
        }

        assert_eq!(
            eidos_implementation_label(),
            implementation_label(
                cfg!(feature = "x86"),
                cfg!(feature = "simd"),
                cfg!(feature = "neon"),
                cfg!(feature = "rayon"),
            ),
        );
    }
}
