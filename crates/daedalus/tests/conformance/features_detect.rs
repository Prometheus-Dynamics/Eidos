//! The `features.detect` cases: `eidos_features`' corner response maps
//! (`corner_min_eigen_val`, `corner_harris`), `GoodFeatures::detect` and
//! `GoodFeatures::detect_region` against `eidos_daedalus::gpu::GpuGoodFeatures`,
//! value for value.
//!
//! The jobs walk the CPU's routes: odd and even block sizes from 1 to 31
//! (an even block's window is anchored at `block / 2`), both measures, images of one
//! row or column (every border reflected onto itself), several bands of
//! rows; the quality threshold (an infinite quality too), no minimum
//! distance with and without a corner limit, distances whose grid cells are
//! one pixel, a few pixels and wider than the image (an infinite distance
//! too); the region search's bounded route (block 3, minimum eigenvalue:
//! the reach bound, the image border rows and columns, an infinite negative
//! threshold that lets every pixel through) and its sub-image route (other
//! blocks, Harris), with rectangles inside, on the borders, empty and past
//! the image, and a NaN region threshold, which both refuse.

use eidos_features::{
    CornerMeasure, GoodFeatures, GoodFeaturesConfig, KeyPoint, corner_harris, corner_min_eigen_val,
};
use eidos_frame::BorrowedLuma;

use super::motion::xorshift;
use super::{Input, Output, keypoint_output, texture};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

/// Noise of awkward sizes, flat and ramp images, periodic blobs (tied
/// responses), and textured scenes with corners everywhere (one taller than
/// a band of rows).
pub(super) fn detect_inputs() -> Vec<Input> {
    let mut seed = 0x510e_527f_ade6_82d1u64;
    let mut out = Vec::new();
    for &(w, h) in &[(1, 1), (3, 1), (1, 5), (2, 2), (17, 9), (40, 23)] {
        let grey = (0..w * h)
            .map(|_| (xorshift(&mut seed) >> 24) as u8)
            .collect();
        out.push(Input::grey(format!("noise {w}x{h}"), w, h, grey));
    }
    out.push(Input::grey("flat 9x7".into(), 9, 7, vec![77; 63]));
    let ramp = (0..31 * 12).map(|i| (i % 31 * 8) as u8).collect();
    out.push(Input::grey("ramp 31x12".into(), 31, 12, ramp));
    // Equal blobs on a period: equal responses, so the order of ties and
    // the corner limit pick by pixel index.
    let dots = (0..37 * 29)
        .map(|i| {
            let (x, y) = (i % 37, i / 37);
            if x % 6 < 2 && y % 5 < 2 { 200 } else { 30 }
        })
        .collect();
    out.push(Input::grey("dots 37x29".into(), 37, 29, dots));
    for &(w, h) in &[(57, 150), (160, 96)] {
        let grey = (0..w * h)
            .map(|i| texture((i % w) as f64 * 1.7, (i / w) as f64 * 1.7).round() as u8)
            .collect();
        out.push(Input::grey(format!("texture {w}x{h}"), w, h, grey));
    }
    out
}

fn image(input: &Input) -> BorrowedLuma<'_> {
    BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image")
}

/// Block sizes and measures of the response maps.
fn map_jobs() -> Vec<(u32, CornerMeasure)> {
    let harris = CornerMeasure::Harris { k: 0.04 };
    vec![
        (1, CornerMeasure::MinEigenValue),
        (2, harris),
        (3, CornerMeasure::MinEigenValue),
        (3, harris),
        (4, CornerMeasure::MinEigenValue),
        (7, CornerMeasure::Harris { k: 0.15 }),
        (31, CornerMeasure::MinEigenValue),
    ]
}

pub(super) fn response_map_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for (block, measure) in map_jobs() {
        let mut map = Vec::new();
        match measure {
            CornerMeasure::MinEigenValue => corner_min_eigen_val(image(input), block, &mut map),
            CornerMeasure::Harris { k } => corner_harris(image(input), block, k, &mut map),
        }
        .expect("response map");
        out.extend(map);
    }
    Output::Floats(out)
}

#[cfg(feature = "gpu")]
pub(super) fn response_map_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuGoodFeatures::new(device).expect("kernel");
    let mut out = Vec::new();
    for (block, measure) in map_jobs() {
        let mut map = Vec::new();
        kernel
            .response_map(device, image(input), block, measure, &mut map)
            .expect("response map");
        out.extend(map);
    }
    Output::Floats(out)
}

fn config(
    max_corners: u32,
    quality_level: f64,
    min_distance: f64,
    block_size: u32,
    harris: Option<f32>,
) -> GoodFeaturesConfig {
    GoodFeaturesConfig {
        max_corners,
        quality_level,
        min_distance,
        block_size,
        use_harris: harris.is_some(),
        harris_k: harris.unwrap_or(0.04),
    }
}

/// Good features configurations, one per selection route.
fn detect_jobs() -> Vec<GoodFeaturesConfig> {
    vec![
        GoodFeaturesConfig::default(),
        config(0, 0.001, 0.0, 3, None),
        config(5, 0.01, 0.5, 3, Some(0.04)),
        config(0, 0.02, 2.5, 3, None),
        config(12, 0.005, 6.0, 5, None),
        config(0, 0.001, 4.4, 2, Some(0.06)),
        config(0, 0.01, 1.0e9, 3, None),
        config(3, 0.01, f64::INFINITY, 3, None),
        config(0, f64::INFINITY, 1.0, 3, None),
    ]
}

pub(super) fn detect_cpu(input: &Input) -> Output {
    keypoint_output(detect_jobs().into_iter().map(|config| {
        let mut points = Vec::new();
        GoodFeatures::new(config)
            .detect(image(input), &mut points)
            .expect("good features");
        points
    }))
}

#[cfg(feature = "gpu")]
pub(super) fn detect_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuGoodFeatures::new(device).expect("kernel");
    keypoint_output(detect_jobs().into_iter().map(|config| {
        let mut points = Vec::new();
        kernel
            .detect(device, image(input), config, &mut points)
            .expect("good features");
        points
    }))
}

/// A region search: configuration, rectangle, threshold.
type RegionJob = (GoodFeaturesConfig, (usize, usize, usize, usize), f32);

/// Region searches: (configuration, rectangle, threshold), the thresholds
/// taken from the image's largest response.
fn region_jobs(input: &Input) -> Vec<RegionJob> {
    let (w, h) = (input.width, input.height);
    let mut map = Vec::new();
    corner_min_eigen_val(image(input), 3, &mut map).expect("map");
    let top = map.iter().copied().fold(0.0f32, f32::max);
    let rects = [
        (0, 0, w, h),
        (w / 4, h / 4, 3 * w / 4 + 1, 3 * h / 4 + 1),
        (0, h / 2, w / 3 + 2, h + 10),
        (5, 5, 5, 9),
        (w + 1, 0, w + 5, h),
    ];
    let bounded = GoodFeaturesConfig::default();
    let mut jobs = Vec::new();
    for rect in rects {
        jobs.push((bounded, rect, top * 0.05));
        jobs.push((config(0, 0.01, 1.0, 5, None), rect, top * 0.02));
        jobs.push((config(0, 0.01, 1.0, 3, Some(0.04)), rect, -top * 1.0e-3));
    }
    jobs.push((bounded, (1, 1, w, h), f32::NEG_INFINITY));
    jobs.push((bounded, (0, 0, w, h), 0.0));
    jobs.push((bounded, (0, 0, w, h), f32::INFINITY));
    jobs.push((bounded, (0, 0, w, h), f32::NAN));
    jobs.push((config(0, 0.01, 1.0, 5, None), (5, 5, 5, 9), f32::NAN));
    jobs
}

/// A refused region search's output: one keypoint no search finds.
fn refused() -> Vec<KeyPoint> {
    vec![KeyPoint::new(-1.0, -1.0, -1.0)]
}

pub(super) fn region_cpu(input: &Input) -> Output {
    keypoint_output(
        region_jobs(input)
            .into_iter()
            .map(|(config, rect, threshold)| {
                let mut points: Vec<KeyPoint> = Vec::new();
                match GoodFeatures::new(config).detect_region(
                    image(input),
                    rect,
                    threshold,
                    &mut points,
                ) {
                    Ok(()) => points,
                    Err(_) => refused(),
                }
            }),
    )
}

#[cfg(feature = "gpu")]
pub(super) fn region_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuGoodFeatures::new(device).expect("kernel");
    keypoint_output(
        region_jobs(input)
            .into_iter()
            .map(|(config, rect, threshold)| {
                let mut points = Vec::new();
                match kernel.detect_region(
                    device,
                    image(input),
                    config,
                    rect,
                    threshold,
                    &mut points,
                ) {
                    Ok(()) => points,
                    Err(_) => refused(),
                }
            }),
    )
}
