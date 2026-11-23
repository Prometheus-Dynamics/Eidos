//! Backend conformance: each op with more than one backend runs on every
//! backend this build and machine have, against its scalar reference, within
//! the tolerance declared once in its entry ([`CASES`]).
//!
//! - **CPU**: the op's CPU path in this build: scalar in the default build,
//!   the vector kernels with `simd`, `x86`, `neon` or `rvv`. The NEON and
//!   RVV lanes run this test under qemu, as they run the op crates' tests.
//! - **GPU**: the op's GPU path (`gpu` feature) on the device the engine
//!   would open (Daedalus's wgpu backend; `VK_DRIVER_FILES` picks the Vulkan
//!   driver). Without the feature or an
//!   adapter the GPU column is skipped, with a line saying so.
//!
//! Adding an op's GPU path is one entry: its inputs, its reference, its CPU
//! path, its GPU path and its tolerance. Every backend of every entry is
//! checked; a failure names the op, the input and the backend.
//!
//! The report (one line per op and backend: `conformance <op> <backend>
//! <status> <detail>`) is printed for the CI log.

#![cfg(feature = "gpu")]
#![allow(clippy::print_stderr)] // the report is the output

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, RotationMatrix3,
    Se3Transform, Translation3,
};
use eidos_depth::{
    BmPreFilter, CoarseToFine, ConsistencyConfig, ConsistencyFilter, DepthFilter,
    DepthFilterConfig, DepthMap, FamilyCombine, PlaneFill, PlaneFillConfig, PlaneSweep,
    PlaneSweepConfig, PosedDepth, SemiDenseConfig, SemiDenseFilter, SgbmMode, SgmPaths, StereoBm,
    StereoBmConfig, StereoSgbm, StereoSgbmConfig, SweepView, UpdateReport,
};
use eidos_features::{
    BinaryDescriptors, Brief, BriefConfig, BruteForceMatcher, CornerSubPix, CornerSubPixConfig,
    DMatch, FastConfig, FastDetector, FastType, KeyPoint, KnnMatches, Orb, OrbConfig,
};
use eidos_filter::{BorderMode, FrameToFrameArgs, LumaFrame, SpeckleDenoise, SpeckleDenoiseConfig};
use eidos_frame::{BorrowedLuma, LumaDifferenceMode, PackedChannels};
use eidos_motion::{
    MotionPoint, SparseFlowObservation, SparseFlowStatus, SparseLucasKanade, SparseLucasKanadeArgs,
    SparseLucasKanadeConfig,
};
use eidos_reconstruction::{
    BLOCK_VOXELS, DepthImage, ExtractionConfig, IntegrationConfig, MeshExtractor, RaycastConfig,
    Raycaster, RenderedView, TriangleMesh, TsdfConfig, TsdfIntegrator, TsdfVolume,
};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

#[path = "conformance/aruco.rs"]
mod aruco;
#[path = "conformance/block_matching.rs"]
mod block_matching;
#[path = "conformance/color.rs"]
mod color;
#[path = "conformance/components.rs"]
mod components;
#[path = "conformance/contour.rs"]
mod contour;
#[path = "conformance/contour_analysis.rs"]
mod contour_analysis;
#[path = "conformance/draw.rs"]
mod draw;
#[path = "conformance/features_detect.rs"]
mod features_detect;
#[path = "conformance/filter_adjust.rs"]
mod filter_adjust;
#[path = "conformance/filter_blur.rs"]
mod filter_blur;
#[path = "conformance/filter_ops.rs"]
mod filter_ops;
#[path = "conformance/geometry.rs"]
mod geometry;
#[path = "conformance/guided.rs"]
mod guided;
#[path = "conformance/mask.rs"]
mod mask;
#[path = "conformance/mask_filters.rs"]
mod mask_filters;
#[path = "conformance/motion.rs"]
mod motion;
#[path = "conformance/pnp.rs"]
mod pnp;
#[path = "conformance/run_quads.rs"]
mod run_quads;
#[path = "conformance/sampling.rs"]
mod sampling;
#[path = "conformance/schur.rs"]
mod schur;
#[path = "conformance/tracked_windows.rs"]
mod tracked_windows;

/// How close a backend's output must be to the reference.
#[derive(Clone, Copy, Debug)]
enum Tolerance {
    /// Byte for byte.
    Exact,
    /// Per element, at most this far apart.
    #[allow(dead_code)]
    MaxAbs(f64),
    /// Depth maps: of the reference's valid pixels (depth above 0), at least
    /// `fraction` have a depth within `inverse_step` of the reference in
    /// inverse depth (a missing depth counts as off).
    #[allow(dead_code)]
    DepthWithin { inverse_step: f64, fraction: f64 },
    /// At least `fraction` of the elements within `close` of the
    /// reference's (0: equal; a float path's comparisons at a limit flip a
    /// few elements), and none further than `max_abs` off.
    #[allow(dead_code)]
    MostlyEqual {
        fraction: f64,
        close: f64,
        max_abs: f64,
    },
    /// Depth maps: of the pixels with depth in either map, at least
    /// `fraction` have depth in both within `inverse_step` in inverse depth.
    #[allow(dead_code)]
    DepthAgree { inverse_step: f64, fraction: f64 },
}

/// An op's output, as the tolerance compares it.
#[derive(Clone, Debug, PartialEq)]
enum Output {
    Bytes(Vec<u8>),
    #[allow(dead_code)]
    Floats(Vec<f32>),
}

impl Output {
    fn values(&self) -> Vec<f64> {
        match self {
            Self::Bytes(b) => b.iter().map(|&v| f64::from(v)).collect(),
            Self::Floats(f) => f.iter().map(|&v| f64::from(v)).collect(),
        }
    }
}

/// Checks `got` against `reference`: `Err` with what differs.
fn check(tolerance: Tolerance, reference: &Output, got: &Output) -> Result<String, String> {
    let (a, b) = (reference.values(), got.values());
    if a.len() != b.len() {
        return Err(format!("length {} vs reference {}", b.len(), a.len()));
    }
    if let Tolerance::DepthWithin {
        inverse_step,
        fraction,
    } = tolerance
    {
        let valid = a.iter().filter(|&&d| d > 0.0).count();
        let within = a
            .iter()
            .zip(&b)
            .filter(|&(&x, &y)| x > 0.0 && y > 0.0 && (1.0 / x - 1.0 / y).abs() <= inverse_step)
            .count();
        let got = within as f64 / valid.max(1) as f64;
        let detail = format!("{within} of {valid} valid pixels within a plane step ({got:.4})");
        return if valid > 0 && got >= fraction {
            Ok(detail)
        } else {
            Err(detail)
        };
    }
    if let Tolerance::DepthAgree {
        inverse_step,
        fraction,
    } = tolerance
    {
        let either = a
            .iter()
            .zip(&b)
            .filter(|&(&x, &y)| x > 0.0 || y > 0.0)
            .count();
        let within = a
            .iter()
            .zip(&b)
            .filter(|&(&x, &y)| x > 0.0 && y > 0.0 && (1.0 / x - 1.0 / y).abs() <= inverse_step)
            .count();
        let got = within as f64 / either.max(1) as f64;
        let detail = format!("{within} of {either} pixels with depth agree ({got:.4})");
        return if either > 0 && got >= fraction {
            Ok(detail)
        } else {
            Err(detail)
        };
    }
    if let Tolerance::MostlyEqual {
        fraction,
        close,
        max_abs,
    } = tolerance
    {
        let equal = a
            .iter()
            .zip(&b)
            .filter(|(x, y)| (*x - *y).abs() <= close)
            .count();
        let worst = a
            .iter()
            .zip(&b)
            .map(|(x, y)| (x - y).abs())
            .fold(0.0, f64::max);
        let got = equal as f64 / a.len().max(1) as f64;
        let detail = format!(
            "{equal} of {} within {close} ({got:.5}), max abs difference {worst}",
            a.len()
        );
        return if got >= fraction && worst <= max_abs {
            Ok(detail)
        } else {
            Err(detail)
        };
    }
    let worst = a
        .iter()
        .zip(&b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f64::max);
    let limit = match tolerance {
        Tolerance::Exact => 0.0,
        Tolerance::MaxAbs(limit) => limit,
        Tolerance::DepthWithin { .. }
        | Tolerance::MostlyEqual { .. }
        | Tolerance::DepthAgree { .. } => {
            unreachable!("handled above")
        }
    };
    if worst > limit {
        let over: Vec<usize> = a
            .iter()
            .zip(&b)
            .enumerate()
            .filter(|(_, (x, y))| (*x - *y).abs() > limit)
            .map(|(i, _)| i)
            .collect();
        let first = over.first().copied().unwrap_or(0);
        Err(format!(
            "max abs difference {worst} > {limit} at {} of {} values (first at {first}: {} vs {})",
            over.len(),
            a.len(),
            a[first],
            b[first]
        ))
    } else {
        Ok(format!("max abs difference {worst}"))
    }
}

/// One op's entry: its inputs, its scalar reference and its backends.
struct Case {
    op: &'static str,
    tolerance: Tolerance,
    inputs: fn() -> Vec<Input>,
    /// The scalar rule the backends are held to.
    reference: fn(&Input) -> Output,
    /// The CPU path of this build.
    cpu: fn(&Input) -> Output,
    /// The GPU paths, each a backend cell of its own (`gpu`, or
    /// `gpu-fragment` and `gpu-compute` for an op with both forms).
    #[cfg(feature = "gpu")]
    gpu: &'static [(&'static str, GpuPath)],
}

#[cfg(feature = "gpu")]
type GpuPath = fn(&eidos_daedalus::gpu::GpuDevice, &Input) -> Output;

/// An op's input: a grey image, and for the multi-view ops the other views
/// of the scene with the poses of all of them (`views[0]` is `grey`'s).
#[derive(Clone, Debug)]
struct Input {
    name: String,
    width: usize,
    height: usize,
    grey: Vec<u8>,
    others: Vec<Vec<u8>>,
    poses: Vec<Se3Transform>,
    calibration: Option<CameraCalibration>,
}

impl Input {
    fn grey(name: String, width: usize, height: usize, grey: Vec<u8>) -> Self {
        Self {
            name,
            width,
            height,
            grey,
            others: Vec::new(),
            poses: Vec::new(),
            calibration: None,
        }
    }
}

/// Grey images of awkward sizes (not a multiple of the 4-pixel word, one
/// row, one column) and contents (ramps, noise, flat).
fn grey_inputs() -> Vec<Input> {
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 24) as u8
    };
    let mut out = Vec::new();
    for &(w, h) in &[(1, 1), (3, 1), (1, 5), (17, 9), (130, 37), (640, 400)] {
        let grey: Vec<u8> = (0..w * h).map(|_| noise()).collect();
        out.push(Input::grey(format!("noise {w}x{h}"), w, h, grey));
        let ramp: Vec<u8> = (0..w * h).map(|i| (i % w * 255 / w.max(1)) as u8).collect();
        out.push(Input::grey(format!("ramp {w}x{h}"), w, h, ramp));
    }
    out
}

/// Smooth value noise with corners everywhere (the sweep's texture).
fn texture(x: f64, y: f64) -> f64 {
    let noise = |cell: f64, seed: u32| {
        let lattice = |i: i64, j: i64| -> f64 {
            let mut h = (i as u32).wrapping_mul(0x9E37_79B1)
                ^ (j as u32).wrapping_mul(0x85EB_CA77)
                ^ seed.wrapping_mul(0xC2B2_AE3D);
            h ^= h >> 15;
            h = h.wrapping_mul(0x2C1B_3C6D);
            h ^= h >> 12;
            f64::from(h & 0xFF)
        };
        let (gx, gy) = (x / cell, y / cell);
        let (i, j) = (gx.floor() as i64, gy.floor() as i64);
        let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
        let (u, v) = (smooth(gx - gx.floor()), smooth(gy - gy.floor()));
        let top = lattice(i, j) * (1.0 - u) + lattice(i + 1, j) * u;
        let bottom = lattice(i, j + 1) * (1.0 - u) + lattice(i + 1, j + 1) * u;
        top * (1.0 - v) + bottom * v
    };
    0.5 * noise(40.0, 1) + 0.3 * noise(13.0, 2) + 0.2 * noise(5.0, 3)
}

/// Scenes for the plane sweep: a textured near patch over a textured
/// background (and a floor below for the slanted family), seen by a
/// reference camera and two neighbours along x, pinhole and fisheye.
fn sweep_inputs() -> Vec<Input> {
    let (w, h) = (320usize, 200usize);
    let mut out = Vec::new();
    for (lens, name) in [
        (LensModel::Pinhole, "pinhole"),
        (LensModel::Fisheye, "fisheye"),
    ] {
        let mut calibration = CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: 250.0,
                fy: 250.0,
                cx: 160.0,
                cy: 100.0,
                skew: 0.0,
            },
            distortion: DistortionCoefficients::default(),
            undistort_iters: 8,
            lens_model: lens,
        };
        if lens == LensModel::Fisheye {
            calibration.distortion.k1 = 0.03;
        }
        let render = |camera_x: f64| -> Vec<u8> {
            let mut img = vec![0u8; w * h];
            for y in 0..h {
                for x in 0..w {
                    let ray = eidos_calibration::unproject_pixel(
                        eidos_calibration::PixelCoordinate {
                            u: x as f64,
                            v: y as f64,
                        },
                        &calibration,
                    )
                    .map_or((0.0, 0.0), |p| (p.x, p.y));
                    let (near, far) = (1.5, 3.0);
                    let (nx, ny) = (ray.0 * near + camera_x, ray.1 * near);
                    img[y * w + x] = if nx.abs() < 0.45 && ny.abs() < 0.3 {
                        (texture(nx * 300.0, ny * 300.0) * 0.8 + 40.0) as u8
                    } else {
                        let (fx, fy) = (ray.0 * far + camera_x, ray.1 * far);
                        (texture(fx * 300.0 + 97.0, fy * 300.0 + 31.0) * 0.6 + 100.0) as u8
                    };
                }
            }
            img
        };
        let pose = |x: f64| Se3Transform {
            rotation: RotationMatrix3 {
                m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            },
            translation: Translation3 { x, y: 0.0, z: 0.0 },
        };
        out.push(Input {
            name: format!("two-plane scene {name} {w}x{h}"),
            width: w,
            height: h,
            grey: render(0.0),
            others: vec![render(-0.12), render(0.12)],
            poses: vec![pose(0.0), pose(-0.12), pose(0.12)],
            calibration: Some(calibration),
        });
    }
    out
}

/// The dense node's sweep settings (quarter size, 96 planes, the floor
/// family, the 1/16 coarse pass and its band of 3).
fn dense_sweep() -> (PlaneSweepConfig, CoarseToFine) {
    let config = PlaneSweepConfig {
        min_depth: 0.3,
        max_depth: 8.0,
        planes: 96,
        census_radius: 3,
        cost_radius: 2,
        p2: 240,
        min_margin: 0.25,
        directions: [Some([0.0, 1.0, 0.0]), None, None, None],
        opposite: false,
        combine: FamilyCombine::Cost,
        paths: Some(SgmPaths::Four),
        ..PlaneSweepConfig::default()
    };
    let coarse = CoarseToFine {
        band: 3,
        halvings: 2,
        planes: 24,
    };
    (config, coarse)
}

/// The views of a sweep input.
fn views(input: &Input) -> (SweepView<'_>, Vec<SweepView<'_>>) {
    fn view(grey: &[u8], w: usize, h: usize, pose: Se3Transform) -> SweepView<'_> {
        SweepView {
            image: BorrowedLuma::tight_grey(grey, w, h).expect("view"),
            reference_from_camera: pose,
        }
    }
    let view = |grey, pose| view(grey, input.width, input.height, pose);
    let reference = view(&input.grey, input.poses[0]);
    let neighbours = input
        .others
        .iter()
        .zip(&input.poses[1..])
        .map(|(g, &p)| view(g, p))
        .collect();
    (reference, neighbours)
}

fn sweep_cpu(input: &Input) -> Output {
    let (config, coarse) = dense_sweep();
    let (reference, neighbours) = views(input);
    let mut map = DepthMap::new();
    PlaneSweep::new(config)
        .compute_coarse_to_fine(
            input.calibration.as_ref().expect("calibration"),
            reference,
            &neighbours,
            &mut map,
            coarse.band,
            coarse.halvings,
            coarse.planes,
        )
        .expect("sweep");
    Output::Floats(map.depth)
}

/// The sweep of an input on the GPU, in `form`, aggregated by `sgm`.
#[cfg(feature = "gpu")]
fn gpu_sweep(
    device: &eidos_daedalus::gpu::GpuDevice,
    input: &Input,
    form: eidos_daedalus::gpu::SweepForm,
    sgm: eidos_daedalus::gpu::SgmKernel,
) -> Output {
    gpu_sweep_with(
        device,
        input,
        form,
        sgm,
        eidos_daedalus::gpu::BoxKernel::default(),
    )
}

/// [`gpu_sweep`] with the fragment form's box kernel `boxk`.
#[cfg(feature = "gpu")]
fn gpu_sweep_with(
    device: &eidos_daedalus::gpu::GpuDevice,
    input: &Input,
    form: eidos_daedalus::gpu::SweepForm,
    sgm: eidos_daedalus::gpu::SgmKernel,
    boxk: eidos_daedalus::gpu::BoxKernel,
) -> Output {
    let (config, coarse) = dense_sweep();
    let (reference, neighbours) = views(input);
    let mut gpu = eidos_daedalus::gpu::GpuSweep::new(device, config, form).expect("GPU sweep");
    gpu.set_sgm_kernel(sgm);
    gpu.set_box_kernel(boxk);
    gpu.submit(
        input.calibration.as_ref().expect("calibration"),
        reference,
        &neighbours,
        Some(coarse),
    )
    .expect("submit");
    gpu.wait().expect("wait");
    let mut map = DepthMap::new();
    gpu.take(&mut map).expect("ready").expect("sweep");
    Output::Floats(map.depth)
}

/// The integration of the dense node: 4 cm voxels, weights capped at 16, no
/// carving, silhouettes at full weight; and the depths a sweep gives.
fn integration() -> (TsdfConfig, IntegrationConfig) {
    let volume = TsdfConfig {
        max_weight: 16.0,
        ..TsdfConfig::with_voxel_size(0.04)
    };
    let integration = IntegrationConfig {
        min_depth: 0.3,
        max_depth: 8.0,
        silhouette_weight: 1.0,
        free_space_carving: false,
        ..IntegrationConfig::default()
    };
    (volume, integration)
}

/// The scene's depth seen from each pose of a sweep input: the near patch
/// and the background as the renderer draws them, with a weight and the
/// grey.
fn scene_depth(input: &Input, camera_x: f64) -> Vec<f32> {
    let calibration = input.calibration.as_ref().expect("calibration");
    let (w, h) = (input.width, input.height);
    let mut depth = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            if let Some(p) = eidos_calibration::unproject_pixel(
                eidos_calibration::PixelCoordinate {
                    u: x as f64,
                    v: y as f64,
                },
                calibration,
            ) {
                let (nx, ny) = (p.x * 1.5 + camera_x, p.y * 1.5);
                depth[y * w + x] = if nx.abs() < 0.45 && ny.abs() < 0.3 {
                    1.5
                } else {
                    3.0
                };
            }
        }
    }
    depth
}

/// The voxel codes after integrating the scene's three views on `update`
/// (the CPU's integrator, or the CPU walk and the GPU update), in block
/// order: signed distance, weight, grey, grey weight per voxel.
fn integrate_with(
    input: &Input,
    mut update: impl FnMut(
        &mut TsdfVolume,
        &mut TsdfIntegrator,
        &DepthImage<'_>,
        &CameraCalibration,
        &Se3Transform,
    ),
) -> Output {
    let (volume_config, config) = integration();
    let mut volume = TsdfVolume::new(volume_config).expect("volume");
    let mut integrator = TsdfIntegrator::new(config).expect("integrator");
    let calibration = input.calibration.expect("calibration");
    let images = std::iter::once(&input.grey).chain(&input.others);
    for (pose, grey) in input.poses.iter().zip(images) {
        let depth = scene_depth(input, pose.translation.x);
        let weight = vec![1.0f32; depth.len()];
        let image = DepthImage::tight(&depth, input.width, input.height)
            .and_then(|d| d.with_weight(&weight))
            .and_then(|d| d.with_grey(grey, input.width))
            .expect("depth image");
        update(&mut volume, &mut integrator, &image, &calibration, pose);
    }
    let mut words = vec![0u32; 2 * BLOCK_VOXELS];
    let mut out = Vec::new();
    for block in 0..volume.block_count() {
        volume.block_words(block, &mut words);
        for w in &words {
            out.push((w & 0xffff) as f32);
            out.push((w >> 16) as f32);
        }
    }
    Output::Floats(out)
}

fn integrate_cpu(input: &Input) -> Output {
    integrate_with(input, |volume, integrator, image, calibration, pose| {
        integrator
            .integrate(volume, image, calibration, pose)
            .expect("integrate");
    })
}

/// The CPU walk, the GPU update, and the volume read back: every block
/// whole, and seams of some checked against it (both packing kernels). With
/// `page_blocks`, the GPU volume is kept in pages that small (several).
#[cfg(feature = "gpu")]
fn integrate_gpu(
    device: &eidos_daedalus::gpu::GpuDevice,
    input: &Input,
    form: eidos_daedalus::gpu::SweepForm,
    page_blocks: Option<usize>,
) -> Output {
    let mut gpu = eidos_daedalus::gpu::GpuTsdf::new(device, form).expect("GPU TSDF");
    if let Some(blocks) = page_blocks {
        gpu.set_page_blocks(blocks);
    }
    integrate_gpu_on(&mut gpu, input, page_blocks)
}

/// [`integrate_gpu`] on a volume built by the warm-up, as the node runs it:
/// the reads land in host-cached memory.
#[cfg(feature = "gpu")]
fn integrate_gpu_warmed(
    device: &eidos_daedalus::gpu::GpuDevice,
    input: &Input,
    form: eidos_daedalus::gpu::SweepForm,
) -> Output {
    let mut gpu = eidos_daedalus::gpu::GpuTsdf::deferred(device, form).expect("GPU TSDF");
    let mut steps = 0;
    while gpu.warm(Some((input.width, input.height))).expect("warm") {
        steps += 1;
        assert!(steps < 1_000_000, "the warm-up does not end");
    }
    integrate_gpu_on(&mut gpu, input, None)
}

#[cfg(feature = "gpu")]
fn integrate_gpu_on(
    gpu: &mut eidos_daedalus::gpu::GpuTsdf,
    input: &Input,
    page_blocks: Option<usize>,
) -> Output {
    let mut pages = 0;
    let out = integrate_with(input, |volume, integrator, image, calibration, pose| {
        integrator
            .begin(volume, image, calibration, pose)
            .expect("begin");
        while !integrator
            .advance_to_update(volume, image, usize::MAX)
            .expect("walk")
        {}
        gpu.submit(volume, &integrator.update_plan(), image, calibration)
            .expect("submit");
        gpu.wait();
        integrator.finish_update(0);
        // The voxels back into the CPU volume (the conformance check's
        // comparison reads them there).
        let blocks = volume.block_count() as u32;
        let whole: Vec<u32> = (0..blocks).collect();
        let words: Vec<u32> = gpu
            .gather_blocking(&whole, &[])
            .expect("read")
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_le_bytes(*b))
            .collect();
        let per = 2 * BLOCK_VOXELS;
        for (i, &block) in whole.iter().enumerate() {
            volume.set_block_words(block as usize, &words[i * per..(i + 1) * per]);
        }
        // Seam reads of some blocks (random reaches): each voxel the
        // seam lists, in its order, is the block read's.
        let all_slots = ((1u32 << 27) - 1) & !(1 << 13);
        let seams: Vec<[u32; 2]> = (1..blocks)
            .step_by(3)
            .map(|b| [b, ((b.wrapping_mul(2_654_435_761) >> 5) & all_slots) | 1])
            .collect();
        let bytes = gpu.gather_blocking(&[], &seams).expect("read");
        let mut at = 0;
        let mut voxels = Vec::new();
        for &[b, reach] in &seams {
            eidos_reconstruction::MeshReads::seam_voxels(reach, &mut voxels);
            for &v in &voxels {
                for k in 0..2 {
                    let got = u32::from_le_bytes(bytes[at..at + 4].try_into().expect("a word"));
                    let want = words[b as usize * per + 2 * v as usize + k];
                    assert_eq!(got, want, "block {b} reach {reach:#x} voxel {v}");
                    at += 4;
                }
            }
        }
        assert_eq!(at, bytes.len(), "the seam reads' length");
        pages = gpu.pages();
    });
    if let Some(blocks) = page_blocks {
        assert!(pages > 1, "pages of {blocks} blocks: {pages} page");
    }
    out
}

/// The consistency check's inputs: the scene's depth from each view of a
/// sweep input, with a speckle of wrong depths so some pixels disagree.
fn consistency_maps(input: &Input) -> Vec<DepthMap> {
    let (w, h) = (input.width, input.height);
    input
        .poses
        .iter()
        .enumerate()
        .map(|(v, pose)| {
            let mut map = DepthMap::new();
            map.reset(w, h);
            let depth = scene_depth(input, pose.translation.x);
            for (i, d) in depth.into_iter().enumerate() {
                let hash =
                    (i as u32 ^ (v as u32).wrapping_mul(0x9E37_79B1)).wrapping_mul(0x85EB_CA77);
                map.depth[i] = if hash >> 28 == 0 { d * 1.3 } else { d };
                map.confidence[i] = 0.5;
                map.views[i] = 2;
            }
            map
        })
        .collect()
}

/// The check's output: per pixel the agreeing maps, then the kept depths.
fn consistency_output(agreeing: Vec<u8>, map: &DepthMap) -> Output {
    let mut out: Vec<f32> = agreeing.into_iter().map(f32::from).collect();
    out.extend_from_slice(&map.depth);
    Output::Floats(out)
}

fn consistency_cpu(input: &Input) -> Output {
    let maps = consistency_maps(input);
    let (first, rest) = maps.split_first().expect("maps");
    let mut map = first.clone();
    let others: Vec<PosedDepth<'_>> = rest
        .iter()
        .zip(&input.poses[1..])
        .map(|(m, &p)| PosedDepth {
            map: m,
            reference_from_camera: p,
        })
        .collect();
    let mut agreeing = Vec::new();
    ConsistencyFilter::new(ConsistencyConfig::default())
        .apply(
            input.calibration.as_ref().expect("calibration"),
            &mut map,
            input.poses[0],
            &others,
            &mut agreeing,
        )
        .expect("consistency");
    consistency_output(agreeing, &map)
}

#[cfg(feature = "gpu")]
fn consistency_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let maps = consistency_maps(input);
    let (first, rest) = maps.split_first().expect("maps");
    let mut map = first.clone();
    let others: Vec<PosedDepth<'_>> = rest
        .iter()
        .zip(&input.poses[1..])
        .map(|(m, &p)| PosedDepth {
            map: m,
            reference_from_camera: p,
        })
        .collect();
    let mut agreeing = Vec::new();
    eidos_daedalus::gpu::GpuConsistency::new(device, ConsistencyConfig::default())
        .expect("kernel")
        .apply(
            device,
            input.calibration.as_ref().expect("calibration"),
            &mut map,
            input.poses[0],
            &others,
            &mut agreeing,
        )
        .expect("consistency");
    consistency_output(agreeing, &map)
}

/// The temporal filter's keyframes: the scene from a camera sliding along x
/// (16 keyframes, enough to converge), each depth with a 1/16 hash speckle
/// at 1.3 times the depth (outliers the inlier ratio must reject).
fn temporal_frames(input: &Input) -> Vec<(Se3Transform, DepthMap)> {
    let (w, h) = (input.width, input.height);
    (0..16)
        .map(|k| {
            let x = 0.004 * k as f64;
            let mut pose = input.poses[0];
            pose.translation.x = x;
            let mut map = DepthMap::new();
            map.reset(w, h);
            for (i, d) in scene_depth(input, x).into_iter().enumerate() {
                let hash =
                    (i as u32 ^ (k as u32).wrapping_mul(0x9E37_79B1)).wrapping_mul(0x85EB_CA77);
                map.depth[i] = if hash >> 28 == 0 { d * 1.3 } else { d };
            }
            (pose, map)
        })
        .collect()
}

/// The filter's output: converged depth, confidence and views per pixel.
fn temporal_output(map: &DepthMap) -> Output {
    let mut out = map.depth.clone();
    out.extend_from_slice(&map.confidence);
    out.extend(map.views.iter().map(|&v| f32::from(v)));
    Output::Floats(out)
}

/// The filter's settings in the dense mapper's form (the sweep's step).
fn temporal_config() -> DepthFilterConfig {
    DepthFilterConfig {
        inverse_step: SWEEP_STEP,
        ..DepthFilterConfig::default()
    }
}

fn temporal_cpu(input: &Input) -> Output {
    let calibration = input.calibration.as_ref().expect("calibration");
    let mut filter = DepthFilter::new(temporal_config());
    for (pose, map) in temporal_frames(input) {
        filter.update(calibration, pose, &map).expect("update");
    }
    let mut out = DepthMap::new();
    filter.converged(&mut out);
    // The case holds converged seeds, not two empty maps (a pixel converges
    // in 16 keyframes only without a speckle: (15/16)^16, about 36%).
    assert!(
        out.valid_count() * 4 > out.depth.len(),
        "{} of {} converged",
        out.valid_count(),
        out.depth.len()
    );
    temporal_output(&out)
}

#[cfg(feature = "gpu")]
fn temporal_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let calibration = input.calibration.as_ref().expect("calibration");
    let mut filter =
        eidos_daedalus::gpu::GpuDepthFilter::new(device, temporal_config()).expect("kernel");
    for (pose, map) in temporal_frames(input) {
        filter
            .update(device, calibration, pose, &map)
            .expect("update");
    }
    let mut out = DepthMap::new();
    filter.converged(device, &mut out).expect("converged");
    temporal_output(&out)
}

/// `downsample_half`'s output (empty where the image is too small to halve).
fn halve_cpu(input: &Input) -> Output {
    let src = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("view");
    let mut out = Vec::new();
    if eidos_depth::downsample_half(src, &mut out).is_err() {
        out.clear();
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn halve_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let src = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("view");
    let mut out = Vec::new();
    let mut image = eidos_daedalus::gpu::GpuDownsampleRemap::new(device).expect("kernel");
    if image.downsample_half(device, src, &mut out).is_err() {
        out.clear();
    }
    Output::Bytes(out)
}

/// A remap over `input`: a smooth warp (scale, shear and a ripple) whose
/// points run past every edge of the source, plus exact pixel centres and
/// edges in the first row.
fn remap_map(input: &Input) -> eidos_calibration::UndistortRemap {
    let (w, h) = (input.width, input.height);
    let (ow, oh) = (w + 7, h + 3);
    let mut points = Vec::with_capacity(ow * oh);
    for v in 0..oh {
        for u in 0..ow {
            let (uf, vf) = (u as f32, v as f32);
            points.push(if v == 0 {
                [(u % (w + 2)) as f32 * 0.5 - 0.5, 0.0]
            } else {
                [
                    1.03 * uf - 0.11 * vf - 3.0 + 2.0 * (vf / 17.0).sin(),
                    0.97 * vf + 0.07 * uf - 1.5 + 1.5 * (uf / 13.0).cos(),
                ]
            });
        }
    }
    eidos_calibration::UndistortRemap {
        width: ow as u32,
        height: oh as u32,
        new_intrinsics: CameraIntrinsics {
            fx: 1.0,
            fy: 1.0,
            cx: 0.0,
            cy: 0.0,
            skew: 0.0,
        },
        points,
    }
}

fn remap_cpu(input: &Input) -> Output {
    let src = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("view");
    let mut out = Vec::new();
    eidos_depth::remap_bilinear(src, &remap_map(input), 17, &mut out);
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn remap_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let src = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("view");
    let mut out = Vec::new();
    eidos_daedalus::gpu::GpuDownsampleRemap::new(device)
        .expect("kernel")
        .remap_bilinear(device, src, &remap_map(input), 17, &mut out)
        .expect("remap");
    Output::Bytes(out)
}

/// The plane fill's scene: a tilted plane (`z = 2 + 0.2 x` in the
/// reference frame) with value-noise texture, except three blank (grey 128)
/// patches: two large ones 6 cm apart (about a band at this scale, so the
/// second's band reaches the first's fill) and one below the minimum
/// region. The reference's depth is the plane's with a 1/8 hash speckle of
/// +-0.6 %, and none on the patches. Returns the images (reference first),
/// their poses and the depth map.
fn fill_scene(input: &Input) -> (Vec<Vec<u8>>, Vec<Se3Transform>, DepthMap) {
    let calibration = input.calibration.as_ref().expect("calibration");
    let (w, h) = (input.width, input.height);
    let blank = |x: f64, y: f64| {
        (-0.30..=-0.05).contains(&x) && (-0.20..=0.20).contains(&y)
            || (0.01..=0.30).contains(&x) && (-0.20..=0.05).contains(&y)
            || (0.34..=0.37).contains(&x) && (0.10..=0.13).contains(&y)
    };
    let mut poses = Vec::new();
    let mut images = Vec::new();
    let mut map = DepthMap::new();
    map.reset(w, h);
    for (v, tx) in [0.0, -0.08, 0.08].into_iter().enumerate() {
        let mut pose = input.poses[0];
        pose.translation.x = tx;
        poses.push(pose);
        let mut img = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                let Some(r) = eidos_calibration::unproject_pixel(
                    eidos_calibration::PixelCoordinate {
                        u: x as f64,
                        v: y as f64,
                    },
                    calibration,
                ) else {
                    continue;
                };
                let t = (2.0 + 0.2 * tx) / (1.0 - 0.2 * r.x);
                let (wx, wy) = (tx + r.x * t, r.y * t);
                let i = y * w + x;
                img[i] = if blank(wx, wy) {
                    128
                } else {
                    (texture(wx * 300.0, wy * 300.0) * 0.8 + 40.0) as u8
                };
                if v == 0 && !blank(wx, wy) {
                    let hash = (i as u32).wrapping_mul(0x85EB_CA77) >> 29;
                    let noise = match hash {
                        0 => 1.006,
                        1 => 0.994,
                        _ => 1.0,
                    };
                    map.depth[i] = (t * noise) as f32;
                    map.confidence[i] = 0.5;
                    map.views[i] = 2;
                }
            }
        }
        images.push(img);
    }
    (images, poses, map)
}

/// The fill's output: its depth map, then its confidences.
fn fill_output(map: &DepthMap) -> Output {
    let mut out = map.depth.clone();
    out.extend_from_slice(&map.confidence);
    Output::Floats(out)
}

fn fill_cpu(input: &Input) -> Output {
    let calibration = input.calibration.as_ref().expect("calibration");
    let (w, h) = (input.width, input.height);
    let (images, poses, mut map) = fill_scene(input);
    let views: Vec<SweepView<'_>> = images
        .iter()
        .zip(&poses)
        .map(|(img, &pose)| SweepView {
            image: BorrowedLuma::tight_grey(img, w, h).expect("view"),
            reference_from_camera: pose,
        })
        .collect();
    let report = PlaneFill::new(PlaneFillConfig::default())
        .fill(calibration, views[0], &views[1..], (0.3, 8.0), &mut map)
        .expect("fill");
    // The case fills planes, not nothing.
    assert!(report.planes >= 2, "{report:?}");
    fill_output(&map)
}

#[cfg(feature = "gpu")]
fn fill_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let calibration = input.calibration.as_ref().expect("calibration");
    let (w, h) = (input.width, input.height);
    let (images, poses, mut map) = fill_scene(input);
    let views: Vec<SweepView<'_>> = images
        .iter()
        .zip(&poses)
        .map(|(img, &pose)| SweepView {
            image: BorrowedLuma::tight_grey(img, w, h).expect("view"),
            reference_from_camera: pose,
        })
        .collect();
    eidos_daedalus::gpu::GpuPlaneFill::new(device, PlaneFillConfig::default())
        .expect("kernel")
        .fill(
            device,
            calibration,
            views[0],
            &views[1..],
            (0.3, 8.0),
            &mut map,
        )
        .expect("fill");
    fill_output(&map)
}

/// The semi-dense filter's frames over the scene: the reference at its
/// pose, eight updates alternating the two other views, then the right view
/// as a new reference (carrying the seeds) and six updates alternating the
/// reference and the left view. Each step: (is a reference, image, pose).
fn semidense_steps(input: &Input) -> Vec<(bool, &[u8], Se3Transform)> {
    let (grey, left, right) = (&input.grey[..], &input.others[0][..], &input.others[1][..]);
    let (p0, pl, pr) = (input.poses[0], input.poses[1], input.poses[2]);
    let mut steps = vec![(true, grey, p0)];
    for k in 0..8 {
        steps.push(if k % 2 == 0 {
            (false, left, pl)
        } else {
            (false, right, pr)
        });
    }
    steps.push((true, right, pr));
    for k in 0..6 {
        steps.push(if k % 2 == 0 {
            (false, grey, p0)
        } else {
            (false, left, pl)
        });
    }
    steps
}

/// The filter's settings: a budget below the active count, so the round
/// robin wraps.
fn semidense_config() -> SemiDenseConfig {
    SemiDenseConfig {
        max_pixels: 1500,
        ..SemiDenseConfig::default()
    }
}

/// The filter's output: converged depth, confidence, views and deviation,
/// then the update reports.
fn semidense_output(map: &DepthMap, deviation: &[f32], reports: &[UpdateReport]) -> Output {
    let mut out = map.depth.clone();
    out.extend_from_slice(&map.confidence);
    out.extend(map.views.iter().map(|&v| f32::from(v)));
    out.extend_from_slice(deviation);
    for r in reports {
        out.extend([r.refined as f32, r.matched as f32]);
    }
    Output::Floats(out)
}

fn semidense_cpu(input: &Input) -> Output {
    let calibration = input.calibration.as_ref().expect("calibration");
    let (w, h) = (input.width, input.height);
    let mut filter = SemiDenseFilter::new(semidense_config());
    let mut reports = Vec::new();
    for (reference, image, pose) in semidense_steps(input) {
        let image = BorrowedLuma::tight_grey(image, w, h).expect("view");
        if reference {
            filter
                .set_reference(calibration, image, pose)
                .expect("reference");
        } else {
            reports.push(filter.update(calibration, image, pose).expect("update"));
        }
    }
    let (mut map, mut deviation) = (DepthMap::new(), Vec::new());
    filter.converged(&mut map, &mut deviation);
    // The case holds converged seeds.
    assert!(map.valid_count() > 200, "{} converged", map.valid_count());
    semidense_output(&map, &deviation, &reports)
}

#[cfg(feature = "gpu")]
fn semidense_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let calibration = input.calibration.as_ref().expect("calibration");
    let (w, h) = (input.width, input.height);
    let mut filter =
        eidos_daedalus::gpu::GpuSemiDense::new(device, semidense_config()).expect("kernel");
    let mut reports = Vec::new();
    for (reference, image, pose) in semidense_steps(input) {
        let image = BorrowedLuma::tight_grey(image, w, h).expect("view");
        if reference {
            filter
                .set_reference(device, calibration, image, pose)
                .expect("reference");
        } else {
            reports.push(
                filter
                    .update(device, calibration, image, pose)
                    .expect("update"),
            );
        }
    }
    let (mut map, mut deviation) = (DepthMap::new(), Vec::new());
    filter
        .converged(device, &mut map, &mut deviation)
        .expect("converged");
    semidense_output(&map, &deviation, &reports)
}

/// The scene's volume: its views integrated on the CPU.
fn scene_volume(input: &Input) -> TsdfVolume {
    scene_volume_steps(input, |_| {})
}

/// [`scene_volume`], calling `after` with the volume after each view.
fn scene_volume_steps(input: &Input, mut after: impl FnMut(&TsdfVolume)) -> TsdfVolume {
    let (volume_config, config) = integration();
    let mut volume = TsdfVolume::new(volume_config).expect("volume");
    let mut integrator = TsdfIntegrator::new(config).expect("integrator");
    let calibration = input.calibration.expect("calibration");
    let images = std::iter::once(&input.grey).chain(&input.others);
    for (pose, grey) in input.poses.iter().zip(images) {
        let depth = scene_depth(input, pose.translation.x);
        let weight = vec![1.0f32; depth.len()];
        let image = DepthImage::tight(&depth, input.width, input.height)
            .and_then(|d| d.with_weight(&weight))
            .and_then(|d| d.with_grey(grey, input.width))
            .expect("depth image");
        integrator
            .integrate(&mut volume, &image, &calibration, pose)
            .expect("integrate");
        after(&volume);
    }
    volume
}

/// The scene's volume rendered from a pose between the views and turned
/// slightly, at the input's size: depth, then normals, then grey.
fn raycast_with(
    input: &Input,
    render: impl FnOnce(&TsdfVolume, &CameraCalibration, &Se3Transform, &mut RenderedView),
) -> Output {
    let calibration = input.calibration.expect("calibration");
    let volume = scene_volume(input);
    let (c, s) = (0.03f64.cos(), 0.03f64.sin());
    let pose = Se3Transform {
        rotation: RotationMatrix3 {
            m: [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        },
        translation: Translation3 {
            x: 0.05,
            y: -0.02,
            z: 0.1,
        },
    };
    let mut view = RenderedView::default();
    render(&volume, &calibration, &pose, &mut view);
    assert!(view.hits() * 2 > view.depth.len(), "{} hits", view.hits());
    let mut out = view.depth.clone();
    out.extend(view.normals.iter().flatten());
    out.extend_from_slice(&view.grey);
    Output::Floats(out)
}

fn raycast_cpu(input: &Input) -> Output {
    raycast_with(input, |volume, calibration, pose, view| {
        Raycaster::new()
            .render(
                volume,
                calibration,
                pose,
                input.width,
                input.height,
                &RaycastConfig::default(),
                view,
            )
            .expect("render");
    })
}

#[cfg(feature = "gpu")]
fn raycast_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    raycast_with(input, |volume, calibration, pose, view| {
        eidos_daedalus::gpu::GpuRaycaster::new(device)
            .expect("kernel")
            .render(
                device,
                volume,
                calibration,
                pose,
                input.width,
                input.height,
                &RaycastConfig::default(),
                view,
            )
            .expect("render");
    })
}

/// The scene volume's meshes, one extractor kept across them: after each
/// view is integrated (the later ones rebuilding only the blocks the view
/// changed) and once more unchanged. Per mesh: positions, normals, grey,
/// then the triangles' indices times 1000 (so an index one off is outside
/// any position's tolerance).
fn mesh_with(input: &Input, mut extract: impl FnMut(&TsdfVolume, &mut TriangleMesh)) -> Output {
    let mut out: Vec<f32> = Vec::new();
    let mut mesh = TriangleMesh::default();
    let mut push = |mesh: &TriangleMesh| {
        out.extend(mesh.positions.iter().flatten());
        out.extend(mesh.normals.iter().flatten());
        out.extend(mesh.grey.iter().map(|&g| f32::from(g)));
        out.extend(mesh.triangles.iter().flatten().map(|&i| i as f32 * 1000.0));
    };
    let mut volume = scene_volume_steps(input, |volume| {
        extract(volume, &mut mesh);
        push(&mesh);
    });
    // The first view again over its left fifth only: a few blocks change.
    let (_, config) = integration();
    let pose = &input.poses[0];
    let mut depth = scene_depth(input, pose.translation.x);
    for (i, d) in depth.iter_mut().enumerate() {
        if i % input.width >= input.width / 5 {
            *d = 0.0;
        }
    }
    let weight = vec![1.0f32; depth.len()];
    let image = DepthImage::tight(&depth, input.width, input.height)
        .and_then(|d| d.with_weight(&weight))
        .and_then(|d| d.with_grey(&input.grey, input.width))
        .expect("depth image");
    TsdfIntegrator::new(config)
        .expect("integrator")
        .integrate(
            &mut volume,
            &image,
            &input.calibration.expect("calibration"),
            pose,
        )
        .expect("integrate");
    extract(&volume, &mut mesh);
    push(&mesh);
    extract(&volume, &mut mesh);
    assert!(
        mesh.triangle_count() > 1000,
        "{} triangles",
        mesh.triangle_count()
    );
    push(&mesh);
    Output::Floats(out)
}

fn mesh_cpu(input: &Input) -> Output {
    let mut extractor = MeshExtractor::new();
    mesh_with(input, |volume, mesh| {
        extractor.extract(volume, &ExtractionConfig::default(), mesh);
    })
}

#[cfg(feature = "gpu")]
fn mesh_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let mut extractor = eidos_daedalus::gpu::GpuMeshExtractor::new(device).expect("kernel");
    let mut rebuilt = Vec::new();
    let out = mesh_with(input, |volume, mesh| {
        extractor
            .extract(device, volume, &ExtractionConfig::default(), mesh)
            .expect("extract");
        rebuilt.push(extractor.rebuilt_blocks());
    });
    // The repeat of an unchanged volume rebuilds nothing.
    assert_eq!(rebuilt.last(), Some(&0), "rebuilt blocks {rebuilt:?}");
    // The partial view rebuilds some blocks, not all.
    let partial = rebuilt[rebuilt.len() - 2];
    assert!(
        partial > 0 && partial < rebuilt[rebuilt.len() - 3],
        "rebuilt blocks {rebuilt:?}"
    );
    out
}

/// The stereo matchers' pair: the scene from the reference camera and from
/// the camera 0.12 to its right.
fn stereo_pair(input: &Input) -> (BorrowedLuma<'_>, BorrowedLuma<'_>) {
    let (w, h) = (input.width, input.height);
    (
        BorrowedLuma::tight_grey(&input.grey, w, h).expect("left"),
        BorrowedLuma::tight_grey(&input.others[1], w, h).expect("right"),
    )
}

/// Both pre-filters, the second with every post-filter on.
fn bm_configs() -> [StereoBmConfig; 2] {
    [
        StereoBmConfig {
            num_disparities: 32,
            block_size: 9,
            ..StereoBmConfig::default()
        },
        StereoBmConfig {
            pre_filter: BmPreFilter::NormalizedResponse,
            min_disparity: 2,
            num_disparities: 48,
            block_size: 11,
            texture_threshold: 5,
            uniqueness_ratio: 10,
            speckle_window_size: 50,
            speckle_range: 2,
            disp12_max_diff: 1,
            ..StereoBmConfig::default()
        },
    ]
}

/// Both modes, with the post-filters on.
fn sgbm_configs() -> [StereoSgbmConfig; 2] {
    [
        StereoSgbmConfig {
            num_disparities: 32,
            block_size: 5,
            p1: 8 * 25,
            p2: 32 * 25,
            uniqueness_ratio: 10,
            speckle_window_size: 50,
            speckle_range: 2,
            mode: SgbmMode::Sgbm,
            ..StereoSgbmConfig::default()
        },
        StereoSgbmConfig {
            min_disparity: 1,
            num_disparities: 32,
            block_size: 7,
            p1: 8 * 49,
            p2: 32 * 49,
            disp12_max_diff: 2,
            pre_filter_cap: 20,
            uniqueness_ratio: 5,
            speckle_window_size: 30,
            speckle_range: 1,
            mode: SgbmMode::Hh,
        },
    ]
}

/// The disparities of every configuration, each with more than a third of
/// the pixels matched.
fn disparities(maps: impl IntoIterator<Item = (i32, Vec<i16>)>) -> Output {
    let mut out = Vec::new();
    for (min_disparity, map) in maps {
        let invalid = ((min_disparity - 1) * 16) as i16;
        let valid = map.iter().filter(|&&d| d != invalid).count();
        assert!(valid * 3 > map.len(), "{valid} of {} matched", map.len());
        out.extend(map.iter().map(|&d| f32::from(d)));
    }
    Output::Floats(out)
}

fn bm_cpu(input: &Input) -> Output {
    let (l, r) = stereo_pair(input);
    disparities(bm_configs().map(|config| {
        let mut map = Vec::new();
        StereoBm::new(config).compute(l, r, &mut map).expect("bm");
        (config.min_disparity, map)
    }))
}

#[cfg(feature = "gpu")]
fn bm_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (l, r) = stereo_pair(input);
    disparities(bm_configs().map(|config| {
        let mut map = Vec::new();
        eidos_daedalus::gpu::GpuStereoBm::new(device, config)
            .expect("kernel")
            .compute(device, l, r, &mut map)
            .expect("bm");
        (config.min_disparity, map)
    }))
}

fn sgbm_cpu(input: &Input) -> Output {
    let (l, r) = stereo_pair(input);
    disparities(sgbm_configs().map(|config| {
        let mut map = Vec::new();
        StereoSgbm::new(config)
            .compute(l, r, &mut map)
            .expect("sgbm");
        (config.min_disparity, map)
    }))
}

#[cfg(feature = "gpu")]
fn sgbm_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (l, r) = stereo_pair(input);
    disparities(sgbm_configs().map(|config| {
        let mut map = Vec::new();
        eidos_daedalus::gpu::GpuStereoSgbm::new(device, config)
            .expect("kernel")
            .compute(device, l, r, &mut map)
            .expect("sgbm");
        (config.min_disparity, map)
    }))
}

/// Two byte rows in which every byte pair appears (the vector layer's own
/// operands, as eidos-frame's tests make them).
fn lane_inputs() -> Vec<Input> {
    let len = 65536;
    let lhs = (0..len).map(|i| (i % 256) as u8).collect();
    let rhs = (0..len)
        .map(|i| ((i / 256) as u8).wrapping_add((i % 3) as u8))
        .collect();
    let mut input = Input::grey("every byte pair".into(), len, 1, lhs);
    input.others = vec![rhs];
    vec![input]
}

/// The scalar form of every lane operation (see
/// `eidos_daedalus::gpu::LANE_BYTE_OPS` and `LANE_FLOAT_OPS`).
fn lane_reference(input: &Input) -> Output {
    let mask = |c: bool| 0u8.wrapping_sub(u8::from(c));
    let clamp = |v: i32| v.clamp(0, 255) as u8;
    let byte = |op: usize, a: u8, b: u8| -> u8 {
        let (x, y) = (i32::from(a), i32::from(b));
        match op {
            0 => a.min(b),
            1 => a.max(b),
            2 => a.saturating_add(b),
            3 => a.saturating_sub(b),
            4 => a & b,
            5 => a | b,
            6 => a ^ b,
            7 => mask(a == b),
            8 => mask(a > b),
            9 => a.abs_diff(b),
            10 => {
                if a > b {
                    a
                } else {
                    b.saturating_add(7)
                }
            }
            11 => clamp(x + y),
            12 => clamp(x - y),
            13 => clamp((((x - 128) * (y - 128)) >> 7) + 128),
            14 => clamp(x.min(y) << 1),
            15 => clamp((19_595 * x + 38_470 * y + 32_768) >> 16),
            16 => clamp(((((x - 128) * (y - 128)).wrapping_mul(-7)) >> 8) + 128),
            _ => clamp((x - y).clamp(-40, 40) + 128),
        }
    };
    let float = |op: usize, a: u8, b: u8| -> f32 {
        let (fa, fb) = ((f32::from(a) - 128.0) * 0.37, (f32::from(b) + 1.0) * 1.3);
        match op {
            0 => fa + fb,
            1 => fa - fb,
            2 => fa * fb,
            3 => fa.min(fb),
            4 => fa.max(fb),
            5 => fa.abs(),
            _ => {
                if fa > fb {
                    fa
                } else {
                    fb
                }
            }
        }
    };
    let (lhs, rhs) = (&input.grey, &input.others[0]);
    let mut out = Vec::new();
    for op in 0..18 {
        out.extend(
            lhs.iter()
                .zip(rhs)
                .map(|(&a, &b)| f32::from(byte(op, a, b))),
        );
    }
    for op in 0..7 {
        out.extend(lhs.iter().zip(rhs).map(|(&a, &b)| float(op, a, b)));
    }
    Output::Floats(out)
}

#[cfg(feature = "gpu")]
fn lane_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let rows = eidos_daedalus::gpu::GpuLaneCheck::new(device)
        .expect("kernel")
        .run(device, &input.grey, &input.others[0])
        .expect("lanes");
    let mut out: Vec<f32> = rows.bytes.iter().flatten().map(|&b| f32::from(b)).collect();
    out.extend(rows.floats.iter().flatten());
    Output::Floats(out)
}

/// Bitset shapes around the word and byte edges.
fn bitset_inputs() -> Vec<Input> {
    [
        (1, 3),
        (7, 5),
        (8, 4),
        (9, 6),
        (31, 7),
        (32, 8),
        (33, 9),
        (100, 12),
        (257, 16),
    ]
    .into_iter()
    .map(|(w, h)| Input::grey(format!("bitset {w}x{h}"), w, h, vec![0; w * h]))
    .collect()
}

/// A bitset scene per shape: per row in four, the whole row, nothing, a
/// range, or a few points.
fn bitset_scene(width: usize, height: usize) -> (Vec<[u32; 2]>, Vec<[u32; 3]>) {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64 ^ (width * 131 + height) as u64;
    let mut next = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as u32
    };
    let (mut points, mut ranges) = (Vec::new(), Vec::new());
    for y in 0..height as u32 {
        match y % 4 {
            0 => ranges.push([y, 0, width as u32 - 1]),
            1 => {}
            2 => {
                let a = next(width);
                let b = a + next(width - a as usize);
                ranges.push([y, a, b]);
            }
            _ => {
                for _ in 0..1 + y % 5 {
                    points.push([next(width), y]);
                }
            }
        }
    }
    (points, ranges)
}

/// The bitset's bytes (eidos_scratch's layout) then per row any, all and
/// the first set bit (-1 for none).
fn bitset_output(bytes: &[u8], scans: &[(bool, bool, Option<usize>)]) -> Output {
    let mut out: Vec<f32> = bytes.iter().map(|&b| f32::from(b)).collect();
    for &(any, all, first) in scans {
        out.extend([
            f32::from(u8::from(any)),
            f32::from(u8::from(all)),
            first.map_or(-1.0, |f| f as f32),
        ]);
    }
    Output::Floats(out)
}

/// The CPU bitset frame's semantics (eidos_scratch::BitsetFrameMut: set,
/// set_row_range and the row scans) on its byte rows.
fn bitset_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (points, ranges) = bitset_scene(w, h);
    let stride = w.div_ceil(8);
    let mut bytes = vec![0u8; stride * h];
    for &[x, y] in &points {
        bytes[y as usize * stride + (x as usize >> 3)] |= 1 << (x & 7);
    }
    for &[y, a, b] in &ranges {
        for x in a..=b {
            bytes[y as usize * stride + (x as usize >> 3)] |= 1 << (x & 7);
        }
    }
    let scans: Vec<_> = (0..h)
        .map(|y| {
            let bit = |x: usize| bytes[y * stride + (x >> 3)] >> (x & 7) & 1 == 1;
            let first = (0..w).find(|&x| bit(x));
            (first.is_some(), (0..w).all(bit), first)
        })
        .collect();
    bitset_output(&bytes, &scans)
}

#[cfg(feature = "gpu")]
fn bitset_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (points, ranges) = bitset_scene(w, h);
    let (bytes, scans) = eidos_daedalus::gpu::GpuBitsetCheck::new(device)
        .expect("kernel")
        .run(device, w, h, &points, &ranges)
        .expect("bitset");
    let scans: Vec<_> = scans.iter().map(|s| (s.any, s.all, s.first)).collect();
    bitset_output(&bytes, &scans)
}

/// The packed layouts of the frame row kernels.
const PACKED: [PackedChannels; 4] = [
    PackedChannels::Rgb,
    PackedChannels::Bgr,
    PackedChannels::Rgba,
    PackedChannels::Bgra,
];

/// A packed image of `bpp` bytes a pixel: green from the grey input, the
/// other channels a hash of the position and `salt`.
fn packed_image(input: &Input, bpp: usize, salt: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.grey.len() * bpp);
    for (i, &g) in input.grey.iter().enumerate() {
        let mut h = (i as u32).wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
        for c in 0..bpp {
            out.push(if c == 1 { g } else { (h >> (8 * c)) as u8 });
        }
    }
    out
}

/// `bytes` moved by a small hashed step (-24..=24) each, some untouched: a
/// next frame.
fn perturbed(bytes: &[u8], salt: u32) -> Vec<u8> {
    bytes
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let mut h = (i as u32 ^ salt).wrapping_mul(0x7feb_352d);
            h ^= h >> 15;
            let step = (h % 49) as i32 - 24;
            if h & 0x100 == 0 {
                v
            } else {
                (i32::from(v) + step).clamp(0, 255) as u8
            }
        })
        .collect()
}

const THRESHOLD_LEVELS: [u8; 5] = [0, 1, 77, 128, 255];

fn threshold_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for level in THRESHOLD_LEVELS {
        let mut dst = vec![0u8; w * h];
        for y in 0..h {
            eidos_frame::threshold_luma_native_row_with_backend(
                level,
                &input.grey[y * w..(y + 1) * w],
                &mut dst[y * w..(y + 1) * w],
            );
        }
        out.extend(dst);
    }
    for channels in PACKED {
        let bpp = channels.bytes_per_pixel();
        let src = packed_image(input, bpp, 1);
        for rounded in [false, true] {
            let mut dst = vec![0u8; w * h];
            for y in 0..h {
                let row = &src[y * w * bpp..(y + 1) * w * bpp];
                let dst = &mut dst[y * w..(y + 1) * w];
                if rounded {
                    eidos_frame::packed_luma_row_rounded(channels, w, row, dst);
                } else {
                    eidos_frame::packed_luma_row(channels, w, row, dst);
                }
            }
            out.extend(dst);
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn threshold_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut rows = eidos_daedalus::gpu::GpuFrameRows::new(device).expect("kernel");
    let mut out = Vec::new();
    for level in THRESHOLD_LEVELS {
        out.extend(
            rows.threshold_luma(device, level, w, h, &input.grey)
                .expect("threshold"),
        );
    }
    for channels in PACKED {
        let src = packed_image(input, channels.bytes_per_pixel(), 1);
        for rounded in [false, true] {
            out.extend(
                rows.packed_luma(device, channels, rounded, w, h, &src)
                    .expect("luma"),
            );
        }
    }
    Output::Bytes(out)
}

/// Per row the byte `(y * 37 + 11) mod 256`.
fn fill_values(height: usize) -> Vec<u8> {
    (0..height).map(|y| (y * 37 + 11) as u8).collect()
}

fn fill_cpu_rows(input: &Input) -> Output {
    let w = input.width;
    let mut out = vec![0u8; w * input.height];
    for (y, value) in fill_values(input.height).into_iter().enumerate() {
        eidos_frame::fill_u8_row(w, &mut out[y * w..(y + 1) * w], value);
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn fill_gpu_rows(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let mut rows = eidos_daedalus::gpu::GpuFrameRows::new(device).expect("kernel");
    Output::Bytes(
        rows.fill_rows(device, input.width, &fill_values(input.height))
            .expect("fill"),
    )
}

fn downscale_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let half = w / 2;
    let mut out = vec![0u8; half * (h / 2)];
    for y in 0..h / 2 {
        eidos_frame::downscale_2x2_u8_row(
            &input.grey[2 * y * w..(2 * y + 1) * w],
            &input.grey[(2 * y + 1) * w..(2 * y + 2) * w],
            &mut out[y * half..(y + 1) * half],
        );
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn downscale_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let mut rows = eidos_daedalus::gpu::GpuFrameRows::new(device).expect("kernel");
    Output::Bytes(
        rows.downscale_2x2(device, input.width, input.height, &input.grey)
            .expect("downscale"),
    )
}

fn luma_difference_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for channels in PACKED {
        let bpp = channels.bytes_per_pixel();
        let previous = packed_image(input, bpp, 2);
        let current = perturbed(&previous, 3);
        let mut dst = vec![0u8; w * h];
        for y in 0..h {
            let span = y * w * bpp..(y + 1) * w * bpp;
            eidos_frame::abs_diff_packed_luma_pair_row(
                channels,
                channels,
                w,
                &previous[span.clone()],
                &current[span],
                &mut dst[y * w..(y + 1) * w],
            );
        }
        out.extend(dst);
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn luma_difference_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut rows = eidos_daedalus::gpu::GpuFrameRows::new(device).expect("kernel");
    let mut out = Vec::new();
    for channels in PACKED {
        let previous = packed_image(input, channels.bytes_per_pixel(), 2);
        let current = perturbed(&previous, 3);
        out.extend(
            rows.abs_diff_packed_luma(device, channels, w, h, &previous, &current)
                .expect("difference"),
        );
    }
    Output::Bytes(out)
}

const DIFFERENCE_MODES: [LumaDifferenceMode; 3] = [
    LumaDifferenceMode::Absolute,
    LumaDifferenceMode::CurrentBrighter,
    LumaDifferenceMode::CurrentDarker,
];

/// Each layout pair with a mode and threshold of its own (all modes and
/// the thresholds 0, 1, 7, 20 and 255 come round).
fn difference_mask_settings() -> Vec<(PackedChannels, PackedChannels, LumaDifferenceMode, u8)> {
    let thresholds = [0u8, 1, 7, 20, 255];
    let mut out = Vec::new();
    for (i, previous) in PACKED.into_iter().enumerate() {
        for (j, current) in PACKED.into_iter().enumerate() {
            let k = i * 4 + j;
            out.push((
                previous,
                current,
                DIFFERENCE_MODES[k % 3],
                thresholds[k % 5],
            ));
        }
    }
    out
}

fn difference_mask_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for (pc, cc, mode, threshold) in difference_mask_settings() {
        let (pb, cb) = (pc.bytes_per_pixel(), cc.bytes_per_pixel());
        let previous = packed_image(input, pb, 4);
        let current = perturbed(&packed_image(input, cb, 4), 5);
        let mut dst = vec![0u8; w * h];
        for y in 0..h {
            eidos_frame::packed_luma_difference_mask_row(
                pc,
                cc,
                w,
                mode,
                threshold,
                &previous[y * w * pb..(y + 1) * w * pb],
                &current[y * w * cb..(y + 1) * w * cb],
                &mut dst[y * w..(y + 1) * w],
            );
        }
        out.extend(dst);
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn difference_mask_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut rows = eidos_daedalus::gpu::GpuFrameRows::new(device).expect("kernel");
    let mut out = Vec::new();
    for (pc, cc, mode, threshold) in difference_mask_settings() {
        let previous = packed_image(input, pc.bytes_per_pixel(), 4);
        let current = perturbed(&packed_image(input, cc.bytes_per_pixel(), 4), 5);
        out.extend(
            rows.luma_difference_mask(device, pc, cc, mode, threshold, w, h, &previous, &current)
                .expect("mask"),
        );
    }
    Output::Bytes(out)
}

fn median_rows_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = vec![0u8; w * h];
    let row = |y: isize| {
        let y = y.clamp(0, h as isize - 1) as usize;
        &input.grey[y * w..(y + 1) * w]
    };
    for y in 0..h {
        let c = y as isize;
        eidos_frame::row_kernels::median_5x5_u8_clamp_row(
            [row(c - 2), row(c - 1), row(c), row(c + 1), row(c + 2)],
            w,
            &mut out[y * w..(y + 1) * w],
        );
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn median_rows_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let mut rows = eidos_daedalus::gpu::GpuFrameRows::new(device).expect("kernel");
    Output::Bytes(
        rows.median_5x5(device, input.width, input.height, &input.grey)
            .expect("median"),
    )
}

const SPECKLE_THRESHOLDS: [u8; 4] = [0, 1, 8, 127];

/// A grey fixture frame holding `luma`.
fn grey_frame(luma: &[u8], width: usize, height: usize) -> eidos_core::FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(FixtureFormat::Grey)
    .stride_padding(3)
    .build()
    .expect("grey frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[..width].copy_from_slice(&luma[y * width..(y + 1) * width]);
        });
    frame
}

fn speckle_rows_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let src = grey_frame(&input.grey, w, h);
    let mut out = Vec::new();
    for threshold in SPECKLE_THRESHOLDS {
        let mut dst = LumaFrame::from_frame_unchecked(grey_frame(&vec![0; w * h], w, h));
        SpeckleDenoise::new(SpeckleDenoiseConfig {
            radius: 1,
            threshold,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("speckle");
        let plane = dst.as_frame().planes().pop().expect("plane");
        for y in 0..h {
            out.extend_from_slice(&plane.data()[y * plane.stride()..][..w]);
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn speckle_rows_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let mut rows = eidos_daedalus::gpu::GpuFrameRows::new(device).expect("kernel");
    let mut out = Vec::new();
    for threshold in SPECKLE_THRESHOLDS {
        out.extend(
            rows.speckle_3x3(device, threshold, input.width, input.height, &input.grey)
                .expect("speckle"),
        );
    }
    Output::Bytes(out)
}

/// The rule of an adaptive mean threshold: luma above the window mean
/// (`value * count > sum`), integer exact.
#[derive(Clone, Copy)]
struct AboveMean;

impl eidos_frame::window_stats::WindowRule for AboveMean {
    fn lanes<V: eidos_frame::vector::U8x>(
        self,
        value: eidos_frame::vector::I32Of<V>,
        sum: eidos_frame::vector::I32Of<V>,
        _squares: eidos_frame::vector::I32Of<V>,
        count: i32,
    ) -> eidos_frame::vector::I32Of<V> {
        use eidos_frame::vector::I32x;
        let splat = eidos_frame::vector::I32Of::<V>::splat;
        value
            .wrapping_mul(splat(count))
            .gt_mask(sum)
            .and(splat(255))
    }

    fn scalar(self, value: u8, sum: u32, _squares: u64, count: u32) -> u8 {
        if u32::from(value) * count > sum {
            255
        } else {
            0
        }
    }
}

const WINDOW_RADII: [usize; 3] = [1, 3, 8];

fn window_output(sums: &[u32], squares: &[u32], mask: &[u8], out: &mut Vec<u8>) {
    out.extend(sums.iter().flat_map(|v| v.to_le_bytes()));
    out.extend(squares.iter().flat_map(|v| v.to_le_bytes()));
    out.extend_from_slice(mask);
}

/// The window machinery of `box_window_rows` (column sums sliding down,
/// prefix rows, `window_row`), its per-pixel sums read off the prefix rows.
fn window_stats_cpu(input: &Input) -> Output {
    use eidos_frame::window_stats::{Band, WindowRow, prefix_rows, update_columns, window_row};
    let (w, h) = (input.width, input.height);
    let row = |y: usize| &input.grey[y * w..(y + 1) * w];
    let mut out = Vec::new();
    for radius in WINDOW_RADII {
        let (mut sums, mut squares) = (vec![0i32; w], vec![0i32; w]);
        let (mut sum_prefix, mut square_prefix) = (vec![0i32; w + 1], vec![0i32; w + 1]);
        let (mut window_sums, mut window_squares) = (Vec::new(), Vec::new());
        let mut mask = vec![0u8; w * h];
        let mut summed = 0..0;
        for y in 0..h {
            let window = y.saturating_sub(radius)..(y + radius + 1).min(h);
            while summed.end < window.end {
                update_columns(&mut sums, &mut squares, Some(row(summed.end)), None);
                summed.end += 1;
            }
            while summed.start < window.start {
                update_columns(&mut sums, &mut squares, None, Some(row(summed.start)));
                summed.start += 1;
            }
            prefix_rows(&sums, &squares, &mut sum_prefix, &mut square_prefix);
            for x in 0..w {
                let (x0, x1) = (x.saturating_sub(radius), (x + radius + 1).min(w));
                window_sums.push(sum_prefix[x1].wrapping_sub(sum_prefix[x0]) as u32);
                window_squares.push(square_prefix[x1].wrapping_sub(square_prefix[x0]) as u32);
            }
            let band = |upper| Band { upper, lower: None };
            window_row(
                AboveMean,
                WindowRow {
                    values: row(y),
                    sums: band(&sum_prefix),
                    squares: band(&square_prefix),
                    radius,
                    rows: window.len() as u32,
                },
                &mut mask[y * w..(y + 1) * w],
            );
        }
        window_output(&window_sums, &window_squares, &mask, &mut out);
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn window_stats_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let mut rows = eidos_daedalus::gpu::GpuFrameRows::new(device).expect("kernel");
    let mut out = Vec::new();
    for radius in WINDOW_RADII {
        let stats = rows
            .window_stats(device, radius, input.width, input.height, &input.grey)
            .expect("window");
        window_output(&stats.sums, &stats.squares, &stats.above_mean, &mut out);
    }
    Output::Bytes(out)
}

fn row_sums_output(sums: impl IntoIterator<Item = u64>) -> Output {
    Output::Bytes(sums.into_iter().flat_map(|v| v.to_le_bytes()).collect())
}

fn source_stats_cpu(input: &Input) -> Output {
    let w = input.width;
    let current = perturbed(&input.grey, 6);
    row_sums_output((0..input.height).map(|y| {
        eidos_frame::row_kernels::scalar::sum_absdiff_luma(
            &input.grey[y * w..(y + 1) * w],
            &current[y * w..(y + 1) * w],
        )
    }))
}

#[cfg(feature = "gpu")]
fn source_stats_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let mut rows = eidos_daedalus::gpu::GpuFrameRows::new(device).expect("kernel");
    let current = perturbed(&input.grey, 6);
    row_sums_output(
        rows.row_sad(device, input.width, input.height, &input.grey, &current)
            .expect("row sums"),
    )
}

/// FAST over every circle, with and without suppression, at two
/// thresholds.
fn fast_configs() -> Vec<FastConfig> {
    let mut out = Vec::new();
    for kind in [FastType::Type9_16, FastType::Type7_12, FastType::Type5_8] {
        for nonmax_suppression in [true, false] {
            for threshold in [10, 40] {
                out.push(FastConfig {
                    threshold,
                    nonmax_suppression,
                    kind,
                });
            }
        }
    }
    out
}

/// Keypoints as values: per config the count, then per point x, y, size,
/// angle, response and octave.
fn keypoint_output(sets: impl IntoIterator<Item = Vec<KeyPoint>>) -> Output {
    let mut out = Vec::new();
    for points in sets {
        out.push(points.len() as f32);
        for p in points {
            out.extend([p.x, p.y, p.size, p.angle, p.response, p.octave as f32]);
        }
    }
    Output::Floats(out)
}

fn fast_cpu(input: &Input) -> Output {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    keypoint_output(fast_configs().into_iter().map(|config| {
        let mut points = Vec::new();
        FastDetector::new(config)
            .detect(image, &mut points)
            .expect("fast");
        points
    }))
}

#[cfg(feature = "gpu")]
fn fast_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    let mut fast = eidos_daedalus::gpu::GpuFast::new(device).expect("kernel");
    keypoint_output(fast_configs().into_iter().map(|config| {
        let mut points = Vec::new();
        fast.detect(device, image, config, &mut points)
            .expect("fast");
        points
    }))
}

/// ORB's pyramid (8 levels 1.2 apart, the default 32-pixel border) and a
/// short steep one with the least border.
const PYRAMIDS: [(usize, f32, usize); 2] = [(8, 1.2, 32), (3, 2.0, 3)];

fn pyramid_levels(levels: &[eidos_features::PyramidLevel], smoothed: bool) -> Vec<u8> {
    let mut out = Vec::new();
    for level in levels {
        out.extend((level.width as u32).to_le_bytes());
        out.extend((level.height as u32).to_le_bytes());
        out.extend(if smoothed {
            &level.smoothed
        } else {
            &level.padded
        });
    }
    out
}

fn pyramid_cpu_with(input: &Input, smoothed: bool) -> Output {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    let mut out = Vec::new();
    for (levels, scale, border) in PYRAMIDS {
        let pyramid = eidos_features::orb_pyramid(image, levels, scale, border);
        out.extend(pyramid_levels(&pyramid, smoothed));
    }
    Output::Bytes(out)
}

fn pyramid_cpu(input: &Input) -> Output {
    pyramid_cpu_with(input, false)
}

fn pyramid_smoothed_cpu(input: &Input) -> Output {
    pyramid_cpu_with(input, true)
}

#[cfg(feature = "gpu")]
fn pyramid_gpu_with(
    device: &eidos_daedalus::gpu::GpuDevice,
    input: &Input,
    smoothed: bool,
) -> Output {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    let mut kernel = eidos_daedalus::gpu::GpuPyramid::new(device).expect("kernel");
    let mut out = Vec::new();
    for (levels, scale, border) in PYRAMIDS {
        let pyramid = kernel
            .build(device, image, levels, scale, border)
            .expect("pyramid");
        out.extend(pyramid_levels(&pyramid, smoothed));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn pyramid_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    pyramid_gpu_with(device, input, false)
}

#[cfg(feature = "gpu")]
fn pyramid_smoothed_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    pyramid_gpu_with(device, input, true)
}

/// Descriptor sets: `others[0]` the query rows, `others[1]` the train
/// rows, `others[2][0]` the bytes a row (`width` queries, `height` train
/// rows). Some queries are train rows with a few bits flipped, and some
/// train rows repeat, so ties and near ties come up.
fn match_inputs() -> Vec<Input> {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut out = Vec::new();
    for &(queries, trains, bytes) in &[
        (0usize, 5usize, 32usize),
        (3, 0, 32),
        (1, 1, 32),
        (37, 53, 32),
        (200, 300, 32),
        (64, 90, 8),
        (50, 70, 61),
    ] {
        let mut train: Vec<u8> = (0..trains * bytes).map(|_| next() as u8).collect();
        for t in (5..trains).step_by(7) {
            let (a, b) = ((t - 5) * bytes, t * bytes);
            train.copy_within(a..a + bytes, b);
        }
        let mut query = Vec::with_capacity(queries * bytes);
        for q in 0..queries {
            if trains > 0 && q % 3 != 0 {
                let t = (next() as usize) % trains;
                let mut row = train[t * bytes..(t + 1) * bytes].to_vec();
                for _ in 0..(next() % 6) {
                    let bit = (next() as usize) % (bytes * 8);
                    row[bit / 8] ^= 1 << (bit % 8);
                }
                query.extend(row);
            } else {
                query.extend((0..bytes).map(|_| next() as u8));
            }
        }
        let mut input = Input::grey(
            format!("{queries} queries, {trains} train rows of {bytes} bytes"),
            queries,
            trains,
            vec![0; queries * trains],
        );
        input.others = vec![query, train, vec![bytes as u8]];
        out.push(input);
    }
    out
}

fn match_sets(input: &Input) -> (BinaryDescriptors, BinaryDescriptors) {
    let bytes = usize::from(input.others[2][0]);
    let rows = |data: &[u8]| {
        let mut set = BinaryDescriptors::new(bytes);
        for row in data.chunks_exact(bytes) {
            set.push_bytes(row).expect("row");
        }
        set
    };
    (rows(&input.others[0]), rows(&input.others[1]))
}

const KNN_KS: [usize; 4] = [1, 2, 3, 7];

fn matches_output(sets: impl IntoIterator<Item = Vec<DMatch>>) -> Output {
    let mut out = Vec::new();
    for set in sets {
        out.push(set.len() as f32);
        for m in set {
            out.extend([m.query_index as f32, m.train_index as f32, m.distance]);
        }
    }
    Output::Floats(out)
}

fn knn_flat(knn: &KnnMatches) -> Vec<DMatch> {
    let mut out = Vec::new();
    for q in 0..knn.len() {
        out.push(DMatch {
            query_index: u32::MAX,
            train_index: knn.of(q).len() as u32,
            distance: 0.0,
        });
        out.extend_from_slice(knn.of(q));
    }
    out
}

fn match_cpu(input: &Input) -> Output {
    let (query, train) = match_sets(input);
    let mut sets = Vec::new();
    for cross_check in [false, true] {
        let mut out = Vec::new();
        BruteForceMatcher::new(cross_check)
            .match_hamming(&query, &train, &mut out)
            .expect("match");
        sets.push(out);
    }
    for k in KNN_KS {
        let mut knn = KnnMatches::default();
        BruteForceMatcher::new(false)
            .knn_match_hamming(&query, &train, k, &mut knn)
            .expect("knn");
        sets.push(knn_flat(&knn));
    }
    matches_output(sets)
}

#[cfg(feature = "gpu")]
fn match_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (query, train) = match_sets(input);
    let mut matcher = eidos_daedalus::gpu::GpuMatcher::new(device).expect("kernel");
    let mut sets = Vec::new();
    for cross_check in [false, true] {
        let mut out = Vec::new();
        matcher
            .match_hamming(device, &query, &train, cross_check, &mut out)
            .expect("match");
        sets.push(out);
    }
    for k in KNN_KS {
        let mut knn = KnnMatches::default();
        matcher
            .knn_match_hamming(device, &query, &train, k, &mut knn)
            .expect("knn");
        sets.push(knn_flat(&knn));
    }
    matches_output(sets)
}

/// Keypoints to describe: FAST corners of the input (at most 400), with
/// octaves 0..4 and assorted angles for ORB.
fn describe_keypoints(input: &Input) -> Vec<KeyPoint> {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    let mut points = Vec::new();
    FastDetector::new(FastConfig::default())
        .detect(image, &mut points)
        .expect("fast");
    points.truncate(400);
    for (i, p) in points.iter_mut().enumerate() {
        p.octave = (i % 4) as i32;
        p.angle = (i * 37 % 360) as f32 + 0.25 * (i % 4) as f32;
        if i % 5 == 0 {
            p.x += 0.5;
        }
    }
    points
}

fn descriptor_output(keypoints: &[KeyPoint], descriptors: &BinaryDescriptors, out: &mut Vec<u8>) {
    out.extend((keypoints.len() as u32).to_le_bytes());
    for p in keypoints {
        out.extend(p.x.to_le_bytes());
        out.extend(p.y.to_le_bytes());
        out.extend(p.octave.to_le_bytes());
    }
    let mut row = vec![0u8; descriptors.bytes_per_row()];
    for i in 0..descriptors.len() {
        descriptors.row_bytes(i, &mut row);
        out.extend_from_slice(&row);
    }
}

const BRIEF_PATCHES: [u32; 2] = [31, 17];

fn brief_cpu(input: &Input) -> Output {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    let mut out = Vec::new();
    for patch_size in BRIEF_PATCHES {
        let mut keypoints = describe_keypoints(input);
        let mut descriptors = BinaryDescriptors::default();
        Brief::new(BriefConfig { patch_size })
            .compute(image, &mut keypoints, &mut descriptors)
            .expect("brief");
        descriptor_output(&keypoints, &descriptors, &mut out);
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn brief_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    let mut kernel = eidos_daedalus::gpu::GpuPyramid::new(device).expect("kernel");
    let mut out = Vec::new();
    for patch_size in BRIEF_PATCHES {
        let mut keypoints = describe_keypoints(input);
        let mut descriptors = BinaryDescriptors::default();
        kernel
            .brief(device, image, patch_size, &mut keypoints, &mut descriptors)
            .expect("brief");
        descriptor_output(&keypoints, &descriptors, &mut out);
    }
    Output::Bytes(out)
}

/// ORB's defaults, and a smaller patch on a steeper pyramid.
fn orb_configs() -> [OrbConfig; 2] {
    [
        OrbConfig::default(),
        OrbConfig {
            scale_factor: 1.5,
            n_levels: 4,
            edge_threshold: 12,
            patch_size: 21,
            ..OrbConfig::default()
        },
    ]
}

fn orb_cpu(input: &Input) -> Output {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    let mut out = Vec::new();
    for config in orb_configs() {
        let mut keypoints = describe_keypoints(input);
        let mut descriptors = BinaryDescriptors::default();
        Orb::new(config)
            .compute(image, &mut keypoints, &mut descriptors)
            .expect("orb");
        descriptor_output(&keypoints, &descriptors, &mut out);
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn orb_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    let mut kernel = eidos_daedalus::gpu::GpuPyramid::new(device).expect("kernel");
    let mut out = Vec::new();
    for config in orb_configs() {
        let mut keypoints = describe_keypoints(input);
        let mut descriptors = BinaryDescriptors::default();
        kernel
            .orb_compute(device, image, config, &mut keypoints, &mut descriptors)
            .expect("orb");
        descriptor_output(&keypoints, &descriptors, &mut out);
    }
    Output::Bytes(out)
}

/// Corners to refine: FAST corners of the scene (at most 300), nudged off
/// the pixel grid.
fn subpix_corners(input: &Input) -> Vec<KeyPoint> {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    let mut points = Vec::new();
    FastDetector::new(FastConfig {
        threshold: 8,
        ..FastConfig::default()
    })
    .detect(image, &mut points)
    .expect("fast");
    points.truncate(300);
    for (i, p) in points.iter_mut().enumerate() {
        p.x += 0.1 * (i % 7) as f32 - 0.3;
        p.y -= 0.1 * (i % 5) as f32 - 0.2;
    }
    points
}

fn subpix_configs() -> [CornerSubPixConfig; 3] {
    [
        CornerSubPixConfig::default(),
        CornerSubPixConfig {
            half_window: (3, 4),
            zero_zone: Some((1, 1)),
            max_iterations: Some(100),
            epsilon: None,
        },
        CornerSubPixConfig {
            half_window: (7, 7),
            zero_zone: None,
            max_iterations: Some(5),
            epsilon: Some(0.01),
        },
    ]
}

fn subpix_output(sets: impl IntoIterator<Item = Vec<KeyPoint>>) -> Output {
    Output::Floats(
        sets.into_iter()
            .flat_map(|set| set.into_iter().flat_map(|p| [p.x, p.y]))
            .collect(),
    )
}

fn subpix_cpu(input: &Input) -> Output {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    subpix_output(subpix_configs().into_iter().map(|config| {
        let mut corners = subpix_corners(input);
        CornerSubPix::new(config)
            .refine(image, &mut corners)
            .expect("refine");
        corners
    }))
}

#[cfg(feature = "gpu")]
fn subpix_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let image = BorrowedLuma::tight_grey(&input.grey, input.width, input.height).expect("image");
    let mut kernel = eidos_daedalus::gpu::GpuCornerSubPix::new(device).expect("kernel");
    subpix_output(subpix_configs().into_iter().map(|config| {
        let mut corners = subpix_corners(input);
        kernel
            .refine(device, image, config, &mut corners)
            .expect("refine");
        corners
    }))
}

/// The sweep's pairs, a textured image moved by a sub-pixel shift, and a
/// small noise pair (levels dropped, windows over every border).
fn lk_inputs() -> Vec<Input> {
    let mut out: Vec<Input> = sweep_inputs()
        .into_iter()
        .filter(|input| !input.others.is_empty())
        .take(2)
        .collect();
    let (w, h) = (173usize, 121usize);
    let render = |dx: f64, dy: f64| -> Vec<u8> {
        (0..w * h)
            .map(|i| texture((i % w) as f64 + dx, (i / w) as f64 + dy).round() as u8)
            .collect()
    };
    let mut moved = Input::grey(format!("shifted texture {w}x{h}"), w, h, render(0.0, 0.0));
    moved.others.push(render(2.3, -1.7));
    out.push(moved);
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 24) as u8
    };
    let (w, h) = (23usize, 17usize);
    let grey: Vec<u8> = (0..w * h).map(|_| noise()).collect();
    let next: Vec<u8> = (0..w * h).map(|_| noise()).collect();
    let mut small = Input::grey(format!("noise {w}x{h}"), w, h, grey);
    small.others.push(next);
    out.push(small);
    out
}

/// Points on a 7-pixel grid over the whole image, edges included, a few off
/// the pixel centres.
fn lk_points(input: &Input) -> Vec<MotionPoint> {
    let mut points = Vec::new();
    for y in (0..input.height).step_by(7) {
        for x in (0..input.width).step_by(7) {
            let i = points.len();
            points.push(MotionPoint {
                x: (x as f32 + 0.37 * (i % 3) as f32).min(input.width as f32 - 0.25),
                y: (y as f32 + 0.21 * (i % 4) as f32).min(input.height as f32 - 0.25),
            });
        }
    }
    points
}

fn lk_configs() -> [SparseLucasKanadeConfig; 4] {
    let default = SparseLucasKanadeConfig::default();
    [
        default,
        SparseLucasKanadeConfig {
            window_radius: 2,
            pyramid_levels: 1,
            max_iterations: 30,
            epsilon: 0.001,
            ..default
        },
        SparseLucasKanadeConfig {
            window_radius: 15,
            pyramid_levels: 5,
            ..default
        },
        SparseLucasKanadeConfig::opencv(21, 3, 30, 0.01, 1.0e-4),
    ]
}

/// The guesses of the guessed run: each point moved by (3, 0.5).
fn lk_guesses(points: &[MotionPoint]) -> Vec<MotionPoint> {
    points
        .iter()
        .map(|p| MotionPoint {
            x: p.x + 3.0,
            y: p.y + 0.5,
        })
        .collect()
}

/// Per observation: end x, end y (-1 when not finite), status, error.
fn lk_output(runs: impl Iterator<Item = Vec<SparseFlowObservation>>) -> Output {
    let mut out = Vec::new();
    for run in runs {
        for o in run {
            let finite = |v: f32| if v.is_finite() { v } else { -1.0 };
            let status = match o.status {
                SparseFlowStatus::Pending => 0.0,
                SparseFlowStatus::Tracked => 1.0,
                SparseFlowStatus::OutOfBounds => 2.0,
                SparseFlowStatus::LowTexture => 3.0,
                SparseFlowStatus::NotConverged => 4.0,
            };
            out.extend([finite(o.flow.end.x), finite(o.flow.end.y), status, o.error]);
        }
    }
    Output::Floats(out)
}

fn lk_runs_cpu(input: &Input) -> Vec<Vec<SparseFlowObservation>> {
    let (w, h) = (input.width, input.height);
    let prev = grey_frame(&input.grey, w, h);
    let current = grey_frame(&input.others[0], w, h);
    let points = lk_points(input);
    let args = || SparseLucasKanadeArgs {
        prev: &prev,
        current: &current,
        points: &points,
    };
    let mut runs: Vec<Vec<SparseFlowObservation>> = lk_configs()
        .into_iter()
        .map(|config| {
            let mut out = Vec::new();
            SparseLucasKanade::new(config)
                .track_into(args(), &mut out)
                .expect("track");
            out
        })
        .collect();
    let mut tracker = SparseLucasKanade::new(SparseLucasKanadeConfig::default());
    tracker.set_guess_levels(2);
    let mut out = Vec::new();
    tracker
        .track_from_guesses_into(args(), &lk_guesses(&points), &mut out)
        .expect("track");
    runs.push(out);
    runs
}

#[cfg(feature = "gpu")]
fn lk_runs_gpu(
    device: &eidos_daedalus::gpu::GpuDevice,
    input: &Input,
) -> Vec<Vec<SparseFlowObservation>> {
    let (w, h) = (input.width, input.height);
    let prev = BorrowedLuma::tight_grey(&input.grey, w, h).expect("prev");
    let current = BorrowedLuma::tight_grey(&input.others[0], w, h).expect("current");
    let points = lk_points(input);
    let mut kernel = eidos_daedalus::gpu::GpuSparseLucasKanade::new(device).expect("kernel");
    let mut runs: Vec<Vec<SparseFlowObservation>> = lk_configs()
        .into_iter()
        .map(|config| {
            let mut out = Vec::new();
            kernel
                .track(device, prev, current, config, &points, &mut out)
                .expect("track");
            out
        })
        .collect();
    let mut out = Vec::new();
    kernel
        .track_from_guesses(
            device,
            prev,
            current,
            SparseLucasKanadeConfig::default(),
            &points,
            &lk_guesses(&points),
            2,
            &mut out,
        )
        .expect("track");
    runs.push(out);
    runs
}

fn lk_cpu(input: &Input) -> Output {
    lk_output(lk_runs_cpu(input).into_iter())
}

#[cfg(feature = "gpu")]
fn lk_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    lk_output(lk_runs_gpu(device, input).into_iter())
}

/// One plane step of the dense sweep in inverse depth.
const SWEEP_STEP: f64 = (1.0 / 0.3 - 1.0 / 8.0) / 95.0;

/// The ops with more than one backend.
const CASES: &[Case] = &[
    Case {
        op: "sampling.sample_grid",
        tolerance: Tolerance::Exact,
        inputs: sampling::sampling_inputs,
        reference: sampling::sample_grid_cpu,
        cpu: sampling::sample_grid_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", sampling::sample_grid_gpu)],
    },
    Case {
        op: "sampling.sample_grid_direct",
        tolerance: Tolerance::Exact,
        inputs: sampling::sampling_inputs,
        reference: sampling::sample_grid_direct_cpu,
        cpu: sampling::sample_grid_direct_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", sampling::sample_grid_direct_gpu)],
    },
    Case {
        op: "sampling.sample_cell_grid_direct",
        tolerance: Tolerance::Exact,
        inputs: sampling::sampling_inputs,
        reference: sampling::sample_cell_grid_cpu,
        cpu: sampling::sample_cell_grid_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", sampling::sample_cell_grid_gpu)],
    },
    Case {
        op: "sampling.sample_homography_grid_direct",
        tolerance: Tolerance::Exact,
        inputs: sampling::sampling_inputs,
        reference: sampling::sample_homography_grid_cpu,
        cpu: sampling::sample_homography_grid_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", sampling::sample_homography_grid_gpu)],
    },
    Case {
        op: "sampling.sample_remap",
        tolerance: Tolerance::Exact,
        inputs: sampling::sampling_inputs,
        reference: sampling::sample_remap_cpu,
        cpu: sampling::sample_remap_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", sampling::sample_remap_gpu)],
    },
    Case {
        op: "sampling.sample_remap_linear",
        tolerance: Tolerance::Exact,
        inputs: sampling::sampling_inputs,
        reference: sampling::sample_remap_linear_cpu,
        cpu: sampling::sample_remap_linear_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", sampling::sample_remap_linear_gpu)],
    },
    Case {
        op: "sampling.extract_patch",
        tolerance: Tolerance::Exact,
        inputs: sampling::sampling_inputs,
        reference: sampling::extract_patch_cpu,
        cpu: sampling::extract_patch_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", sampling::extract_patch_gpu)],
    },
    Case {
        op: "mask.connected_components",
        tolerance: Tolerance::Exact,
        inputs: components::component_inputs,
        reference: components::labels_cpu,
        cpu: components::labels_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", components::labels_gpu)],
    },
    Case {
        op: "mask.component_stats_run_length",
        tolerance: Tolerance::Exact,
        inputs: components::component_inputs,
        reference: components::stats_cpu,
        cpu: components::stats_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", components::stats_gpu)],
    },
    Case {
        op: "mask.component_stats_run_length_release_workspace",
        tolerance: Tolerance::Exact,
        inputs: components::component_inputs,
        reference: components::release_cpu,
        cpu: components::release_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", components::release_gpu)],
    },
    Case {
        op: "mask.component_stats_block2x2_run_length",
        tolerance: Tolerance::Exact,
        inputs: components::component_inputs,
        reference: components::block2x2_cpu,
        cpu: components::block2x2_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", components::block2x2_gpu)],
    },
    Case {
        op: "mask.component_stats_quad_like_candidates",
        tolerance: Tolerance::Exact,
        inputs: components::filter_inputs,
        reference: components::filter_cpu,
        cpu: components::filter_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", components::filter_gpu)],
    },
    Case {
        op: "mask.remove_small_noise",
        tolerance: Tolerance::Exact,
        inputs: components::component_inputs,
        reference: components::noise_cpu,
        cpu: components::noise_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", components::noise_gpu)],
    },
    Case {
        op: "mask.remove_small_holes",
        tolerance: Tolerance::Exact,
        inputs: components::component_inputs,
        reference: components::holes_cpu,
        cpu: components::holes_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", components::holes_gpu)],
    },
    Case {
        op: "contour.component_boundaries",
        tolerance: Tolerance::Exact,
        inputs: contour::contour_inputs,
        reference: contour::component_cpu,
        cpu: contour::component_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", contour::component_gpu)],
    },
    Case {
        op: "contour.component_external_boundaries",
        tolerance: Tolerance::Exact,
        inputs: contour::contour_inputs,
        reference: contour::component_external_cpu,
        cpu: contour::component_external_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", contour::component_external_gpu)],
    },
    Case {
        op: "contour.link_runs_ccomp",
        tolerance: Tolerance::Exact,
        inputs: contour::contour_inputs,
        reference: contour::link_ccomp_cpu,
        cpu: contour::link_ccomp_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", contour::link_ccomp_gpu)],
    },
    Case {
        op: "contour.link_runs_external",
        tolerance: Tolerance::Exact,
        inputs: contour::contour_inputs,
        reference: contour::link_external_cpu,
        cpu: contour::link_external_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", contour::link_external_gpu)],
    },
    Case {
        op: "contour.raster_boundary_scan",
        tolerance: Tolerance::Exact,
        inputs: contour::contour_inputs,
        reference: contour::raster_cpu,
        cpu: contour::raster_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", contour::raster_gpu)],
    },
    Case {
        op: "contour.suzuki_abe_external",
        tolerance: Tolerance::Exact,
        inputs: contour::contour_inputs,
        reference: contour::suzuki_external_cpu,
        cpu: contour::suzuki_external_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", contour::suzuki_external_gpu)],
    },
    Case {
        op: "contour.suzuki_abe_ccomp",
        tolerance: Tolerance::Exact,
        inputs: contour::contour_inputs,
        reference: contour::suzuki_ccomp_cpu,
        cpu: contour::suzuki_ccomp_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", contour::suzuki_ccomp_gpu)],
    },
    Case {
        op: "contour.suzuki_abe_ccomp_release_scratch",
        tolerance: Tolerance::Exact,
        inputs: contour::contour_inputs,
        reference: contour::ccomp_reuse_cpu,
        cpu: contour::ccomp_reuse_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", contour::ccomp_reuse_gpu)],
    },
    Case {
        op: "draw.overlay_frame",
        tolerance: Tolerance::Exact,
        inputs: draw::draw_inputs,
        reference: draw::overlay_frame_cpu,
        cpu: draw::overlay_frame_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", draw::overlay_frame_gpu)],
    },
    Case {
        op: "draw.overlay_mask",
        tolerance: Tolerance::Exact,
        inputs: draw::draw_inputs,
        reference: draw::overlay_mask_cpu,
        cpu: draw::overlay_mask_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", draw::overlay_mask_gpu)],
    },
    Case {
        op: "draw.heat_map",
        tolerance: Tolerance::Exact,
        inputs: draw::draw_inputs,
        reference: draw::heat_map_cpu,
        cpu: draw::heat_map_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", draw::heat_map_gpu)],
    },
    Case {
        op: "draw.label_map",
        tolerance: Tolerance::Exact,
        inputs: draw::draw_inputs,
        reference: draw::label_map_cpu,
        cpu: draw::label_map_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", draw::label_map_gpu)],
    },
    Case {
        op: "draw.primitives",
        tolerance: Tolerance::Exact,
        inputs: draw::draw_inputs,
        reference: draw::primitives_cpu,
        cpu: draw::primitives_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", draw::primitives_gpu)],
    },
    Case {
        op: "draw.contours",
        tolerance: Tolerance::Exact,
        inputs: draw::draw_inputs,
        reference: draw::contours_cpu,
        cpu: draw::contours_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", draw::contours_gpu)],
    },
    Case {
        op: "draw.detections",
        tolerance: Tolerance::Exact,
        inputs: draw::draw_inputs,
        reference: draw::detections_cpu,
        cpu: draw::detections_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", draw::detections_gpu)],
    },
    Case {
        op: "draw.component_labels",
        tolerance: Tolerance::Exact,
        inputs: draw::draw_inputs,
        reference: draw::component_labels_cpu,
        cpu: draw::component_labels_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", draw::component_labels_gpu)],
    },
    Case {
        op: "draw.flow_vectors",
        tolerance: Tolerance::Exact,
        inputs: draw::draw_inputs,
        reference: draw::flow_vectors_cpu,
        cpu: draw::flow_vectors_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", draw::flow_vectors_gpu)],
    },
    Case {
        op: "draw.pose_axes",
        tolerance: Tolerance::Exact,
        inputs: draw::draw_inputs,
        reference: draw::pose_axes_cpu,
        cpu: draw::pose_axes_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", draw::pose_axes_gpu)],
    },
    Case {
        op: "mask.combine",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::combine_cpu,
        cpu: mask::combine_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::combine_gpu)],
    },
    Case {
        op: "mask.fill_copy",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::fill_copy_cpu,
        cpu: mask::fill_copy_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::fill_copy_gpu)],
    },
    Case {
        op: "mask.apply_luma_arithmetic",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::arithmetic_cpu,
        cpu: mask::arithmetic_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::arithmetic_gpu)],
    },
    Case {
        op: "mask.morphology",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::morphology_cpu,
        cpu: mask::morphology_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::morphology_gpu)],
    },
    Case {
        op: "mask.hit_or_miss",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::hit_or_miss_cpu,
        cpu: mask::hit_or_miss_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::hit_or_miss_gpu)],
    },
    Case {
        op: "mask.reconstruct_morphology",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::reconstruct_cpu,
        cpu: mask::reconstruct_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::reconstruct_gpu)],
    },
    Case {
        op: "color.rgb_to_hsv",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::rgb_to_hsv_cpu,
        cpu: color::rgb_to_hsv_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::rgb_to_hsv_gpu)],
    },
    Case {
        op: "color.hsv_to_rgb",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::hsv_to_rgb_cpu,
        cpu: color::hsv_to_rgb_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::hsv_to_rgb_gpu)],
    },
    Case {
        op: "color.rgb_to_hls",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::rgb_to_hls_cpu,
        cpu: color::rgb_to_hls_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::rgb_to_hls_gpu)],
    },
    Case {
        op: "color.hls_to_rgb",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::hls_to_rgb_cpu,
        cpu: color::hls_to_rgb_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::hls_to_rgb_gpu)],
    },
    Case {
        op: "color.rgb_to_lab",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::rgb_to_lab_cpu,
        cpu: color::rgb_to_lab_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::rgb_to_lab_gpu)],
    },
    Case {
        op: "color.lab_to_rgb",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::lab_to_rgb_cpu,
        cpu: color::lab_to_rgb_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::lab_to_rgb_gpu)],
    },
    Case {
        op: "color.rgb_to_luv",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::rgb_to_luv_cpu,
        cpu: color::rgb_to_luv_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::rgb_to_luv_gpu)],
    },
    Case {
        op: "color.luv_to_rgb",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::luv_to_rgb_cpu,
        cpu: color::luv_to_rgb_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::luv_to_rgb_gpu)],
    },
    Case {
        op: "color.rgb_to_xyz",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::rgb_to_xyz_cpu,
        cpu: color::rgb_to_xyz_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::rgb_to_xyz_gpu)],
    },
    Case {
        op: "color.xyz_to_rgb",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::xyz_to_rgb_cpu,
        cpu: color::xyz_to_rgb_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::xyz_to_rgb_gpu)],
    },
    Case {
        op: "color.rgb_to_ycbcr",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::rgb_to_ycbcr_cpu,
        cpu: color::rgb_to_ycbcr_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::rgb_to_ycbcr_gpu)],
    },
    Case {
        op: "color.ycbcr_to_rgb",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::ycbcr_to_rgb_cpu,
        cpu: color::ycbcr_to_rgb_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::ycbcr_to_rgb_gpu)],
    },
    Case {
        op: "color.channel_swap",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::channel_swap_cpu,
        cpu: color::channel_swap_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::channel_swap_gpu)],
    },
    Case {
        op: "color.in_place_channel_swap",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::in_place_swap_cpu,
        cpu: color::in_place_swap_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::in_place_swap_gpu)],
    },
    Case {
        op: "color.alpha_premultiply",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::premultiply_cpu,
        cpu: color::premultiply_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::premultiply_gpu)],
    },
    Case {
        op: "color.alpha_unpremultiply",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::unpremultiply_cpu,
        cpu: color::unpremultiply_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::unpremultiply_gpu)],
    },
    Case {
        op: "color.adjust_color",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::adjust_cpu,
        cpu: color::adjust_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::adjust_gpu)],
    },
    Case {
        op: "color.apply_mask",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::apply_mask_cpu,
        cpu: color::apply_mask_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::apply_mask_gpu)],
    },
    Case {
        op: "color.bayer_demosaic_bilinear_3x3_to_rgb",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::demosaic_bilinear_cpu,
        cpu: color::demosaic_bilinear_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::demosaic_bilinear_gpu)],
    },
    Case {
        op: "color.bayer_demosaic_to_rgb",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::demosaic_default_cpu,
        cpu: color::demosaic_default_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::demosaic_default_gpu)],
    },
    Case {
        op: "color.bayer_to_luma",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::bayer_to_luma_cpu,
        cpu: color::bayer_to_luma_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::bayer_to_luma_gpu)],
    },
    Case {
        op: "color.convert_to_luma",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::to_luma_cpu,
        cpu: color::to_luma_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::to_luma_gpu)],
    },
    Case {
        op: "color.yuv_to_rgb",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::yuv_cpu,
        cpu: color::yuv_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::yuv_gpu)],
    },
    Case {
        op: "color.threshold_color",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::color_mask_cpu,
        cpu: color::color_mask_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::color_mask_gpu)],
    },
    Case {
        op: "color.merge_masks",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::merge_cpu,
        cpu: color::merge_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::merge_gpu)],
    },
    Case {
        op: "color.histogram_color",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::histogram_cpu,
        cpu: color::histogram_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::histogram_gpu)],
    },
    Case {
        op: "color.joint_histogram",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::joint_cpu,
        cpu: color::joint_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::joint_gpu)],
    },
    Case {
        op: "color.measure_color_percentiles",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::percentiles_cpu,
        cpu: color::percentiles_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::percentiles_gpu)],
    },
    Case {
        op: "color.measure_color_stats",
        tolerance: Tolerance::Exact,
        inputs: color::color_inputs,
        reference: color::stats_cpu,
        cpu: color::stats_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", color::stats_gpu)],
    },
    Case {
        op: "mask.distance_transform",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask_filters::distance_cpu,
        cpu: mask_filters::distance_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask_filters::distance_gpu)],
    },
    Case {
        op: "mask.prepare_watershed",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask_filters::watershed_cpu,
        cpu: mask_filters::watershed_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask_filters::watershed_gpu)],
    },
    Case {
        op: "mask.skeletonize",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask_filters::skeleton_morphology_cpu,
        cpu: mask_filters::skeleton_morphology_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask_filters::skeleton_morphology_gpu)],
    },
    Case {
        op: "mask.skeletonize_zhang_suen",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask_filters::skeleton_zhang_suen_cpu,
        cpu: mask_filters::skeleton_zhang_suen_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask_filters::skeleton_zhang_suen_gpu)],
    },
    Case {
        op: "mask.fill_holes_clear_border",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask_filters::holes_border_cpu,
        cpu: mask_filters::holes_border_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask_filters::holes_border_gpu)],
    },
    Case {
        op: "mask.flood_fill",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask_filters::flood_cpu,
        cpu: mask_filters::flood_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask_filters::flood_gpu)],
    },
    Case {
        op: "mask.majority_prune",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask_filters::windows_cpu,
        cpu: mask_filters::windows_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask_filters::windows_gpu)],
    },
    Case {
        op: "mask.gate_by_gradient",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask_filters::gradient_gate_cpu,
        cpu: mask_filters::gradient_gate_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask_filters::gradient_gate_gpu)],
    },
    Case {
        op: "mask.downscale_apply_sparse",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask_filters::downscale_sparse_cpu,
        cpu: mask_filters::downscale_sparse_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask_filters::downscale_sparse_gpu)],
    },
    Case {
        op: "geometry.flip",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::flip_cpu,
        cpu: geometry::flip_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::flip_gpu)],
    },
    Case {
        op: "geometry.rotate",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::rotate_cpu,
        cpu: geometry::rotate_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::rotate_gpu)],
    },
    Case {
        op: "geometry.crop",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::crop_cpu,
        cpu: geometry::crop_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::crop_gpu)],
    },
    Case {
        op: "geometry.resize_nearest",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::resize_nearest_cpu,
        cpu: geometry::resize_nearest_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::resize_nearest_gpu)],
    },
    Case {
        op: "geometry.resize_linear",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::resize_linear_cpu,
        cpu: geometry::resize_linear_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::resize_linear_gpu)],
    },
    Case {
        op: "geometry.resize_area",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::resize_area_cpu,
        cpu: geometry::resize_area_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::resize_area_gpu)],
    },
    Case {
        op: "geometry.resize_cubic",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::resize_cubic_cpu,
        cpu: geometry::resize_cubic_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::resize_cubic_gpu)],
    },
    Case {
        op: "geometry.resize_lanczos3",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::resize_lanczos_cpu,
        cpu: geometry::resize_lanczos_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::resize_lanczos_gpu)],
    },
    Case {
        op: "geometry.remap",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::remap_cpu,
        cpu: geometry::remap_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::remap_gpu)],
    },
    Case {
        op: "geometry.remap_linear",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::remap_linear_cpu,
        cpu: geometry::remap_linear_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::remap_linear_gpu)],
    },
    Case {
        op: "geometry.remap_cubic",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::remap_cubic_cpu,
        cpu: geometry::remap_cubic_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::remap_cubic_gpu)],
    },
    Case {
        op: "geometry.remap_lanczos3",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::remap_lanczos_cpu,
        cpu: geometry::remap_lanczos_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::remap_lanczos_gpu)],
    },
    Case {
        op: "geometry.remap_general_nearest",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::remap_general_nearest_cpu,
        cpu: geometry::remap_general_nearest_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::remap_general_nearest_gpu)],
    },
    Case {
        op: "geometry.remap_prepared_fixed_point_linear",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::prepared_fixed_cpu,
        cpu: geometry::prepared_fixed_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::prepared_fixed_gpu)],
    },
    Case {
        op: "geometry.remap_prepared_compact_fixed_point_linear",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::prepared_compact_cpu,
        cpu: geometry::prepared_compact_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::prepared_compact_gpu)],
    },
    Case {
        op: "geometry.remap_prepared_translation_nearest",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::prepared_translation_cpu,
        cpu: geometry::prepared_translation_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::prepared_translation_gpu)],
    },
    Case {
        op: "geometry.warp_affine_identity_copy",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::identity_copy_cpu,
        cpu: geometry::identity_copy_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::identity_copy_gpu)],
    },
    Case {
        op: "geometry.warp_affine_translation_nearest",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::translation_nearest_cpu,
        cpu: geometry::translation_nearest_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::translation_nearest_gpu)],
    },
    Case {
        op: "geometry.warp_affine_linear",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::affine_linear_cpu,
        cpu: geometry::affine_linear_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::affine_linear_gpu)],
    },
    Case {
        op: "geometry.warp_affine_cubic",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::affine_cubic_cpu,
        cpu: geometry::affine_cubic_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::affine_cubic_gpu)],
    },
    Case {
        op: "geometry.warp_affine_lanczos3",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::affine_lanczos_cpu,
        cpu: geometry::affine_lanczos_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::affine_lanczos_gpu)],
    },
    Case {
        op: "geometry.warp_perspective_linear",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::perspective_linear_cpu,
        cpu: geometry::perspective_linear_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::perspective_linear_gpu)],
    },
    Case {
        op: "geometry.warp_perspective_cubic",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::perspective_cubic_cpu,
        cpu: geometry::perspective_cubic_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::perspective_cubic_gpu)],
    },
    Case {
        op: "geometry.warp_perspective_lanczos3",
        tolerance: Tolerance::Exact,
        inputs: geometry::geometry_inputs,
        reference: geometry::perspective_lanczos_cpu,
        cpu: geometry::perspective_lanczos_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", geometry::perspective_lanczos_gpu)],
    },
    Case {
        op: "gpu.wide_arithmetic",
        tolerance: Tolerance::Exact,
        inputs: mask::wide_inputs,
        reference: mask::wide_cpu,
        cpu: mask::wide_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::wide_gpu)],
    },
    Case {
        op: "mask.threshold",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::fixed_cpu,
        cpu: mask::fixed_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::fixed_gpu)],
    },
    Case {
        op: "mask.threshold_adaptive_mean",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::adaptive_mean_cpu,
        cpu: mask::adaptive_mean_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::adaptive_mean_gpu)],
    },
    Case {
        op: "mask.threshold_adaptive_gaussian",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::gaussian_cpu,
        cpu: mask::gaussian_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::gaussian_gpu)],
    },
    Case {
        op: "mask.threshold_bradley_roth",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::bradley_cpu,
        cpu: mask::bradley_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::bradley_gpu)],
    },
    Case {
        op: "mask.threshold_sauvola",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::sauvola_cpu,
        cpu: mask::sauvola_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::sauvola_gpu)],
    },
    Case {
        op: "mask.threshold_niblack",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::niblack_cpu,
        cpu: mask::niblack_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::niblack_gpu)],
    },
    Case {
        op: "mask.threshold_integral_sauvola",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::integral_sauvola_cpu,
        cpu: mask::integral_sauvola_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::sauvola_gpu)],
    },
    Case {
        op: "mask.threshold_integral_niblack",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::integral_niblack_cpu,
        cpu: mask::integral_niblack_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::niblack_gpu)],
    },
    Case {
        op: "mask.threshold_mean_sauvola_cascade",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::cascade_cpu,
        cpu: mask::cascade_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::cascade_gpu)],
    },
    Case {
        op: "mask.threshold_otsu",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::otsu_cpu,
        cpu: mask::otsu_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::otsu_gpu)],
    },
    Case {
        op: "mask.threshold_triangle",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::triangle_cpu,
        cpu: mask::triangle_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::triangle_gpu)],
    },
    Case {
        op: "mask.threshold_hysteresis",
        tolerance: Tolerance::Exact,
        inputs: mask::mask_inputs,
        reference: mask::hysteresis_cpu,
        cpu: mask::hysteresis_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mask::hysteresis_gpu)],
    },
    Case {
        op: "depth.consistency",
        // f32 projection against the CPU's f64: a pixel at a limit flips
        // (its count by one, its depth kept or not).
        tolerance: Tolerance::MostlyEqual {
            fraction: 0.995,
            close: 0.0,
            max_abs: 4.0,
        },
        inputs: sweep_inputs,
        reference: consistency_cpu,
        cpu: consistency_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", consistency_gpu)],
    },
    Case {
        op: "depth.temporal_filter",
        // f32 updates against the CPU's f64: depths and ratios agree to
        // f32 rounding; a seed at the convergence or carry limit falls the
        // other way (a whole depth, ratio and count apart).
        tolerance: Tolerance::MostlyEqual {
            fraction: 0.995,
            close: 1.0e-3,
            max_abs: 16.0,
        },
        inputs: sweep_inputs,
        reference: temporal_cpu,
        cpu: temporal_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", temporal_gpu)],
    },
    Case {
        op: "depth.downsample_half",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: halve_cpu,
        cpu: halve_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", halve_gpu)],
    },
    Case {
        op: "depth.remap_bilinear",
        // The CPU's f32 sample, its products kept unfused.
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: remap_cpu,
        cpu: remap_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", remap_gpu)],
    },
    Case {
        op: "depth.fill_planes",
        // Algorithmic, not rounding: band points in scan order (the CPU's in
        // flood order) feed an f32 fit, so the same plane within the fit's
        // 2 % tolerance.
        tolerance: Tolerance::DepthAgree {
            inverse_step: 0.01,
            fraction: 0.995,
        },
        inputs: sweep_inputs,
        reference: fill_cpu,
        cpu: fill_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", fill_gpu)],
    },
    Case {
        op: "depth.semidense",
        // f32 search and fold against the CPU's f64: estimates agree to
        // f32 rounding; a search at a limit goes the other way (a seed
        // converged on one side only, a report count one apart).
        tolerance: Tolerance::MostlyEqual {
            fraction: 0.995,
            close: 1.0e-3,
            max_abs: 255.0,
        },
        inputs: sweep_inputs,
        reference: semidense_cpu,
        cpu: semidense_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", semidense_gpu)],
    },
    Case {
        op: "reconstruction.raycast",
        // An f32 march against the CPU's f64: hits within a rounding; a ray
        // grazing a block corner or an unobserved voxel goes the other way.
        tolerance: Tolerance::MostlyEqual {
            fraction: 0.995,
            close: 2.0e-3,
            max_abs: 256.0,
        },
        inputs: sweep_inputs,
        reference: raycast_cpu,
        cpu: raycast_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", raycast_gpu)],
    },
    Case {
        op: "reconstruction.marching_cubes",
        // The CPU's f32 vertex formulas, kept exact (`gpu::EXACT_WGSL`:
        // products unfused, divisions and square roots correctly rounded).
        tolerance: Tolerance::Exact,
        inputs: sweep_inputs,
        reference: mesh_cpu,
        cpu: mesh_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", mesh_gpu)],
    },
    Case {
        op: "depth.stereo_block_matching",
        tolerance: Tolerance::Exact,
        inputs: sweep_inputs,
        reference: bm_cpu,
        cpu: bm_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", bm_gpu)],
    },
    Case {
        op: "depth.stereo_sgbm",
        tolerance: Tolerance::Exact,
        inputs: sweep_inputs,
        reference: sgbm_cpu,
        cpu: sgbm_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", sgbm_gpu)],
    },
    Case {
        op: "frame.vector_layer",
        tolerance: Tolerance::Exact,
        inputs: lane_inputs,
        reference: lane_reference,
        cpu: lane_reference,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", lane_gpu)],
    },
    Case {
        op: "scratch.bitset_row_scan",
        tolerance: Tolerance::Exact,
        inputs: bitset_inputs,
        reference: bitset_cpu,
        cpu: bitset_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", bitset_gpu)],
    },
    Case {
        op: "frame.luma_threshold_rows",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: threshold_cpu,
        cpu: threshold_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", threshold_gpu)],
    },
    Case {
        op: "frame.packed_pixel_io_rows",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: fill_cpu_rows,
        cpu: fill_cpu_rows,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", fill_gpu_rows)],
    },
    Case {
        op: "frame.color_downscale_rows",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: downscale_cpu,
        cpu: downscale_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", downscale_gpu)],
    },
    Case {
        op: "frame.luma_difference_rows",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: luma_difference_cpu,
        cpu: luma_difference_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", luma_difference_gpu)],
    },
    Case {
        op: "frame.packed_luma_alpha_rows",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: difference_mask_cpu,
        cpu: difference_mask_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", difference_mask_gpu)],
    },
    Case {
        op: "frame.median_rows",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: median_rows_cpu,
        cpu: median_rows_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", median_rows_gpu)],
    },
    Case {
        op: "frame.speckle_rows",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: speckle_rows_cpu,
        cpu: speckle_rows_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", speckle_rows_gpu)],
    },
    Case {
        op: "frame.window_stats_rows",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: window_stats_cpu,
        cpu: window_stats_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", window_stats_gpu)],
    },
    Case {
        op: "frame.source_stats",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: source_stats_cpu,
        cpu: source_stats_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", source_stats_gpu)],
    },
    Case {
        op: "contour.perimeter_area",
        tolerance: Tolerance::Exact,
        inputs: contour_analysis::analysis_inputs,
        reference: contour_analysis::measures_cpu,
        cpu: contour_analysis::measures_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", contour_analysis::measures_gpu)],
    },
    Case {
        op: "contour.convex_hull",
        tolerance: Tolerance::Exact,
        inputs: contour_analysis::analysis_inputs,
        reference: contour_analysis::hull_cpu,
        cpu: contour_analysis::hull_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", contour_analysis::hull_gpu)],
    },
    Case {
        op: "contour.douglas_peucker",
        tolerance: Tolerance::Exact,
        inputs: contour_analysis::analysis_inputs,
        reference: contour_analysis::dp_cpu,
        cpu: contour_analysis::dp_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", contour_analysis::dp_gpu)],
    },
    Case {
        op: "contour.run_quad_tracer",
        tolerance: Tolerance::Exact,
        inputs: run_quads::run_quad_inputs,
        reference: run_quads::run_quads_cpu,
        cpu: run_quads::run_quads_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", run_quads::run_quads_gpu)],
    },
    Case {
        op: "detectors.tracked_window_masks",
        tolerance: Tolerance::Exact,
        inputs: tracked_windows::tracked_inputs,
        reference: tracked_windows::tracked_cpu,
        cpu: tracked_windows::tracked_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", tracked_windows::tracked_gpu)],
    },
    Case {
        op: "aruco.decode",
        tolerance: Tolerance::Exact,
        inputs: aruco::aruco_inputs,
        reference: aruco::aruco_cpu,
        cpu: aruco::aruco_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", aruco::aruco_gpu)],
    },
    Case {
        op: "aruco.decode_retry",
        tolerance: Tolerance::Exact,
        inputs: aruco::retry_inputs,
        reference: aruco::retry_cpu,
        cpu: aruco::retry_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", aruco::retry_gpu)],
    },
    Case {
        op: "aruco.decode_libm",
        tolerance: Tolerance::Exact,
        inputs: aruco::libm_inputs,
        reference: aruco::libm_cpu,
        cpu: aruco::libm_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", aruco::libm_gpu)],
    },
    Case {
        op: "aruco.corner_refine",
        tolerance: Tolerance::Exact,
        inputs: aruco::aruco_inputs,
        reference: aruco::refine_cpu,
        cpu: aruco::refine_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", aruco::refine_gpu)],
    },
    Case {
        op: "calibration.pnp_normal_equations",
        tolerance: Tolerance::Exact,
        inputs: pnp::pnp_inputs,
        reference: pnp::normal_cpu,
        cpu: pnp::normal_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", pnp::normal_gpu)],
    },
    Case {
        op: "calibration.pnp_robust_cost",
        tolerance: Tolerance::Exact,
        inputs: pnp::pnp_inputs,
        reference: pnp::cost_cpu,
        cpu: pnp::cost_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", pnp::cost_gpu)],
    },
    Case {
        op: "estimation.schur_eliminate",
        tolerance: Tolerance::Exact,
        inputs: schur::schur_inputs,
        reference: schur::schur_cpu,
        cpu: schur::schur_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", schur::schur_gpu)],
    },
    Case {
        op: "mapping.guided_template_build",
        tolerance: Tolerance::Exact,
        inputs: guided::guided_inputs,
        reference: guided::template_cpu,
        cpu: guided::template_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", guided::template_gpu)],
    },
    Case {
        op: "mapping.guided_template_align",
        tolerance: Tolerance::Exact,
        inputs: guided::guided_inputs,
        reference: guided::align_cpu,
        cpu: guided::align_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", guided::align_gpu)],
    },
    Case {
        op: "features.response_map",
        tolerance: Tolerance::Exact,
        inputs: features_detect::detect_inputs,
        reference: features_detect::response_map_cpu,
        cpu: features_detect::response_map_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", features_detect::response_map_gpu)],
    },
    Case {
        op: "features.good_features",
        tolerance: Tolerance::Exact,
        inputs: features_detect::detect_inputs,
        reference: features_detect::detect_cpu,
        cpu: features_detect::detect_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", features_detect::detect_gpu)],
    },
    Case {
        op: "features.good_features_region",
        tolerance: Tolerance::Exact,
        inputs: features_detect::detect_inputs,
        reference: features_detect::region_cpu,
        cpu: features_detect::region_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", features_detect::region_gpu)],
    },
    Case {
        op: "motion.dense_block_matching",
        tolerance: Tolerance::Exact,
        inputs: block_matching::block_inputs,
        reference: block_matching::block_matching_cpu,
        cpu: block_matching::block_matching_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", block_matching::block_matching_gpu)],
    },
    Case {
        op: "features.fast",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: fast_cpu,
        cpu: fast_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", fast_gpu)],
    },
    Case {
        op: "features.feature_pyramid",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: pyramid_cpu,
        cpu: pyramid_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", pyramid_gpu)],
    },
    Case {
        op: "features.feature_pyramid_smoothed",
        // The Gaussian's f32 products kept unfused (`gpu::EXACT_WGSL`).
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: pyramid_smoothed_cpu,
        cpu: pyramid_smoothed_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", pyramid_smoothed_gpu)],
    },
    Case {
        op: "features.match",
        tolerance: Tolerance::Exact,
        inputs: match_inputs,
        reference: match_cpu,
        cpu: match_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", match_gpu)],
    },
    Case {
        op: "features.brief",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: brief_cpu,
        cpu: brief_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", brief_gpu)],
    },
    Case {
        op: "features.orb",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: orb_cpu,
        cpu: orb_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", orb_gpu)],
    },
    Case {
        op: "features.corner_subpix",
        // f32 sums where the CPU's are f64: positions within a thousandth
        // of a pixel; a corner at an iteration's stopping limit stops a step
        // apart.
        tolerance: Tolerance::MostlyEqual {
            fraction: 0.99,
            close: 1.0e-3,
            max_abs: 16.0,
        },
        inputs: sweep_inputs,
        reference: subpix_cpu,
        cpu: subpix_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", subpix_gpu)],
    },
    Case {
        op: "motion.sparse_lucas_kanade",
        // Integer windows and sums as the CPU's, and the f32 solve kept
        // exact (`gpu::EXACT_WGSL`): positions, statuses and errors equal.
        tolerance: Tolerance::Exact,
        inputs: lk_inputs,
        reference: lk_cpu,
        cpu: lk_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", lk_gpu)],
    },
    Case {
        op: "gpu.invert",
        tolerance: Tolerance::Exact,
        inputs: grey_inputs,
        reference: |input| Output::Bytes(input.grey.iter().map(|&p| 255 - p).collect()),
        cpu: |input| Output::Bytes(input.grey.iter().map(|&p| 255 - p).collect()),
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", |device, input| {
            let mut kernel =
                eidos_daedalus::gpu::GpuInvert::new(device, input.grey.len()).expect("kernel");
            kernel.submit(device, &input.grey).expect("submit");
            kernel.readback_mut().wait();
            let mut out = Vec::new();
            assert!(
                kernel.try_finish(&mut out),
                "readback not ready after its wait"
            );
            Output::Bytes(out)
        })],
    },
    Case {
        op: "depth.plane_sweep",
        tolerance: Tolerance::DepthWithin {
            inverse_step: SWEEP_STEP,
            fraction: 0.99,
        },
        inputs: sweep_inputs,
        // The scalar sweep is the reference (the vector kernels match it byte for
        // byte, which eidos-depth's own tests pin).
        reference: sweep_cpu,
        cpu: sweep_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[
            ("gpu-fragment", |device, input| {
                use eidos_daedalus::gpu::{SgmKernel, SweepForm};
                gpu_sweep(device, input, SweepForm::Fragment, SgmKernel::Lanes)
            }),
            ("gpu-compute", |device, input| {
                use eidos_daedalus::gpu::{SgmKernel, SweepForm};
                gpu_sweep(device, input, SweepForm::Compute, SgmKernel::Lanes)
            }),
            ("gpu-fragment-lines", |device, input| {
                use eidos_daedalus::gpu::{SgmKernel, SweepForm};
                gpu_sweep(device, input, SweepForm::Fragment, SgmKernel::Lines)
            }),
            ("gpu-fragment-fullbox", |device, input| {
                use eidos_daedalus::gpu::{BoxKernel, SgmKernel, SweepForm};
                gpu_sweep_with(
                    device,
                    input,
                    SweepForm::Fragment,
                    SgmKernel::Lanes,
                    BoxKernel::Full,
                )
            }),
            ("gpu-fragment-packed", |device, input| {
                use eidos_daedalus::gpu::{GpuSweep, SgmKernel, SweepForm};
                let (config, coarse) = dense_sweep();
                let (reference, neighbours) = views(input);
                let mut gpu = GpuSweep::new_packed(device, config, SweepForm::Fragment, 16)
                    .expect("GPU sweep");
                gpu.set_sgm_kernel(SgmKernel::Lines);
                gpu.submit(
                    input.calibration.as_ref().expect("calibration"),
                    reference,
                    &neighbours,
                    Some(coarse),
                )
                .expect("submit");
                gpu.wait().expect("wait");
                let mut map = DepthMap::new();
                gpu.take(&mut map).expect("ready").expect("sweep");
                Output::Floats(map.depth)
            }),
            // As the node runs it: built by the warm-up, so the grids go
            // through their host-mapped staging.
            ("gpu-fragment-warmed", |device, input| {
                use eidos_daedalus::gpu::{GpuSweep, SweepForm};
                let (config, coarse) = dense_sweep();
                let (reference, neighbours) = views(input);
                let calibration = input.calibration.as_ref().expect("calibration");
                let mut gpu = GpuSweep::deferred(device, config, SweepForm::Fragment);
                let mut steps = 0;
                while gpu
                    .warm(calibration, input.width, input.height, Some(coarse))
                    .expect("warm")
                {
                    steps += 1;
                    assert!(steps < 1_000_000, "the warm-up does not end");
                }
                gpu.submit(calibration, reference, &neighbours, Some(coarse))
                    .expect("submit");
                gpu.wait().expect("wait");
                let mut map = DepthMap::new();
                gpu.take(&mut map).expect("ready").expect("sweep");
                Output::Floats(map.depth)
            }),
            // Mali's pick (`SweepForm::for_device`, `SgmKernel::for_device`).
            ("gpu-compute-lines", |device, input| {
                use eidos_daedalus::gpu::{SgmKernel, SweepForm};
                gpu_sweep(device, input, SweepForm::Compute, SgmKernel::Lines)
            }),
        ],
    },
    Case {
        op: "reconstruction.integrate",
        // One code step of the signed distance, the weight and the grey (the
        // GPU's f32 range per depth and division round a few voxels the
        // other way).
        tolerance: Tolerance::MaxAbs(1.0),
        inputs: sweep_inputs,
        reference: integrate_cpu,
        cpu: integrate_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[
            ("gpu-fragment", |device, input| {
                integrate_gpu(
                    device,
                    input,
                    eidos_daedalus::gpu::SweepForm::Fragment,
                    None,
                )
            }),
            ("gpu-compute", |device, input| {
                integrate_gpu(device, input, eidos_daedalus::gpu::SweepForm::Compute, None)
            }),
            ("gpu-fragment-warmed", |device, input| {
                integrate_gpu_warmed(device, input, eidos_daedalus::gpu::SweepForm::Fragment)
            }),
            ("gpu-fragment-pages", |device, input| {
                integrate_gpu(
                    device,
                    input,
                    eidos_daedalus::gpu::SweepForm::Fragment,
                    Some(64),
                )
            }),
            ("gpu-compute-pages", |device, input| {
                integrate_gpu(
                    device,
                    input,
                    eidos_daedalus::gpu::SweepForm::Compute,
                    Some(64),
                )
            }),
        ],
    },
    Case {
        op: "motion.absolute_difference",
        tolerance: Tolerance::Exact,
        inputs: motion::motion_inputs,
        reference: motion::absolute_cpu,
        cpu: motion::absolute_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", motion::absolute_gpu)],
    },
    Case {
        op: "motion.difference",
        tolerance: Tolerance::Exact,
        inputs: motion::motion_inputs,
        reference: motion::difference_cpu,
        cpu: motion::difference_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", motion::difference_gpu)],
    },
    Case {
        op: "motion.threshold_difference",
        tolerance: Tolerance::Exact,
        inputs: motion::motion_inputs,
        reference: motion::threshold_cpu,
        cpu: motion::threshold_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", motion::threshold_gpu)],
    },
    Case {
        op: "motion.running_average_background",
        tolerance: Tolerance::Exact,
        inputs: motion::motion_inputs,
        reference: motion::average_cpu,
        cpu: motion::average_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", motion::average_gpu)],
    },
    Case {
        op: "motion.running_variance_background",
        tolerance: Tolerance::Exact,
        inputs: motion::motion_inputs,
        reference: motion::variance_cpu,
        cpu: motion::variance_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", motion::variance_gpu)],
    },
    Case {
        op: "motion.scene_change",
        tolerance: Tolerance::Exact,
        inputs: motion::motion_inputs,
        reference: motion::scene_cpu,
        cpu: motion::scene_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", motion::scene_gpu)],
    },
    Case {
        op: "motion.highlight_motion",
        tolerance: Tolerance::Exact,
        inputs: motion::motion_inputs,
        reference: motion::highlight_cpu,
        cpu: motion::highlight_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", motion::highlight_gpu)],
    },
    Case {
        op: "motion.heat_map_fade",
        tolerance: Tolerance::Exact,
        inputs: motion::motion_inputs,
        reference: motion::fade_cpu,
        cpu: motion::fade_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", motion::fade_gpu)],
    },
    Case {
        op: "motion.trail_motion",
        tolerance: Tolerance::Exact,
        inputs: motion::motion_inputs,
        reference: motion::trail_cpu,
        cpu: motion::trail_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", motion::trail_gpu)],
    },
    Case {
        op: "motion.extract_regions",
        tolerance: Tolerance::Exact,
        inputs: motion::motion_inputs,
        reference: motion::regions_cpu,
        cpu: motion::regions_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", motion::regions_gpu)],
    },
    Case {
        op: "filter.convolve_luma",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::filter_inputs,
        reference: filter_ops::convolve_int_cpu,
        cpu: filter_ops::convolve_int_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::convolve_int_gpu)],
    },
    Case {
        op: "filter.convolve_luma_f32",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::filter_inputs,
        reference: filter_ops::convolve_f32_cpu,
        cpu: filter_ops::convolve_f32_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::convolve_f32_gpu)],
    },
    Case {
        op: "filter.compute_gradient",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::filter_inputs,
        reference: filter_ops::gradient_cpu,
        cpu: filter_ops::gradient_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::gradient_gpu)],
    },
    Case {
        op: "filter.sobel_edges",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::filter_inputs,
        reference: filter_ops::sobel_edges_cpu,
        cpu: filter_ops::sobel_edges_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::sobel_edges_gpu)],
    },
    Case {
        op: "filter.scharr_edges",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::filter_inputs,
        reference: filter_ops::scharr_edges_cpu,
        cpu: filter_ops::scharr_edges_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::scharr_edges_gpu)],
    },
    Case {
        op: "filter.prewitt_edges",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::filter_inputs,
        reference: filter_ops::prewitt_edges_cpu,
        cpu: filter_ops::prewitt_edges_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::prewitt_edges_gpu)],
    },
    Case {
        op: "filter.canny",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::filter_inputs,
        reference: filter_ops::canny_cpu,
        cpu: filter_ops::canny_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::canny_gpu)],
    },
    Case {
        op: "filter.laplacian_of_gaussian",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::gaussian_edge_inputs,
        reference: filter_ops::log_cpu,
        cpu: filter_ops::log_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::log_gpu)],
    },
    Case {
        op: "filter.difference_of_gaussians",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::gaussian_edge_inputs,
        reference: filter_ops::dog_cpu,
        cpu: filter_ops::dog_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::dog_gpu)],
    },
    Case {
        op: "filter.edge_luma",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::filter_inputs,
        reference: filter_ops::edge_luma_cpu,
        cpu: filter_ops::edge_luma_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::edge_luma_gpu)],
    },
    Case {
        op: "filter.non_max_suppression",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::filter_inputs,
        reference: filter_ops::nms_cpu,
        cpu: filter_ops::nms_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::nms_gpu)],
    },
    Case {
        op: "filter.build_pyramid",
        tolerance: Tolerance::Exact,
        inputs: filter_ops::filter_inputs,
        reference: filter_ops::pyramid_cpu,
        cpu: filter_ops::pyramid_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_ops::pyramid_gpu)],
    },
    Case {
        op: "filter.blur_box",
        tolerance: Tolerance::Exact,
        inputs: filter_blur::blur_inputs,
        reference: filter_blur::box_blur_cpu,
        cpu: filter_blur::box_blur_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_blur::box_blur_gpu)],
    },
    Case {
        op: "filter.blur_gaussian",
        tolerance: Tolerance::Exact,
        inputs: filter_blur::blur_inputs,
        reference: filter_blur::gaussian_blur_cpu,
        cpu: filter_blur::gaussian_blur_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_blur::gaussian_blur_gpu)],
    },
    Case {
        op: "filter.blur_median",
        tolerance: Tolerance::Exact,
        inputs: filter_blur::blur_inputs,
        reference: filter_blur::median_blur_cpu,
        cpu: filter_blur::median_blur_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_blur::median_blur_gpu)],
    },
    Case {
        op: "filter.denoise_speckles",
        tolerance: Tolerance::Exact,
        inputs: filter_blur::blur_inputs,
        reference: filter_blur::speckle_cpu,
        cpu: filter_blur::speckle_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_blur::speckle_gpu)],
    },
    Case {
        op: "filter.filter_bilateral",
        tolerance: Tolerance::Exact,
        inputs: filter_blur::blur_inputs,
        reference: filter_blur::bilateral_cpu,
        cpu: filter_blur::bilateral_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_blur::bilateral_gpu)],
    },
    Case {
        op: "filter.filter_fast_guided",
        tolerance: Tolerance::Exact,
        inputs: filter_blur::blur_inputs,
        reference: filter_blur::fast_guided_cpu,
        cpu: filter_blur::fast_guided_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_blur::fast_guided_gpu)],
    },
    Case {
        op: "filter.filter_local",
        tolerance: Tolerance::Exact,
        inputs: filter_blur::blur_inputs,
        reference: filter_blur::local_filter_cpu,
        cpu: filter_blur::local_filter_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_blur::local_filter_gpu)],
    },
    Case {
        op: "filter.apply_lut",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::apply_lut_cpu,
        cpu: filter_adjust::apply_lut_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::apply_lut_gpu)],
    },
    Case {
        op: "filter.gamma_correction",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::gamma_cpu,
        cpu: filter_adjust::gamma_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::gamma_gpu)],
    },
    Case {
        op: "filter.log_intensity_correction",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::log_intensity_cpu,
        cpu: filter_adjust::log_intensity_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::log_intensity_gpu)],
    },
    Case {
        op: "filter.contrast_stretch",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::contrast_cpu,
        cpu: filter_adjust::contrast_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::contrast_gpu)],
    },
    Case {
        op: "filter.min_max_normalize",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::min_max_cpu,
        cpu: filter_adjust::min_max_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::min_max_gpu)],
    },
    Case {
        op: "filter.equalize_histogram",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::equalize_cpu,
        cpu: filter_adjust::equalize_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::equalize_gpu)],
    },
    Case {
        op: "filter.high_boost_sharpen",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::high_boost_cpu,
        cpu: filter_adjust::high_boost_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::high_boost_gpu)],
    },
    Case {
        op: "filter.unsharp_mask",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::unsharp_cpu,
        cpu: filter_adjust::unsharp_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::unsharp_gpu)],
    },
    Case {
        op: "filter.integral_mean_stddev_normalize",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::integral_norm_cpu,
        cpu: filter_adjust::integral_norm_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::integral_norm_gpu)],
    },
    Case {
        op: "filter.row_ring_mean_stddev_normalize",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::row_ring_cpu,
        cpu: filter_adjust::row_ring_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::row_ring_gpu)],
    },
    Case {
        op: "filter.tile_mean_gain_map_correction",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::tile_gain_cpu,
        cpu: filter_adjust::tile_gain_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::tile_gain_gpu)],
    },
    Case {
        op: "filter.tile_mean_stddev_fixed_point_normalize",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::tile_stddev_q16_cpu,
        cpu: filter_adjust::tile_stddev_q16_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::tile_stddev_q16_gpu)],
    },
    Case {
        op: "filter.tile_mean_stddev_normalize",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::tile_stddev_cpu,
        cpu: filter_adjust::tile_stddev_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::tile_stddev_gpu)],
    },
    Case {
        op: "filter.tile_percentile_contrast_stretch",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::tile_percentile_cpu,
        cpu: filter_adjust::tile_percentile_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::tile_percentile_gpu)],
    },
    Case {
        op: "filter.clahe",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::clahe_cpu,
        cpu: filter_adjust::clahe_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::clahe_gpu)],
    },
    Case {
        op: "filter.clahe_64bin",
        tolerance: Tolerance::Exact,
        inputs: filter_adjust::adjust_inputs,
        reference: filter_adjust::clahe_64_cpu,
        cpu: filter_adjust::clahe_64_cpu,
        #[cfg(feature = "gpu")]
        gpu: &[("gpu", filter_adjust::clahe_64_gpu)],
    },
];

/// The acceleration-inventory ops (eidos-accel-registry) a case checks: the
/// sweep's output covers its census and SGM stages too.
#[cfg(feature = "gpu")]
fn inventory_ops(case_op: &str) -> &'static [&'static str] {
    match case_op {
        "gpu.invert" => &["eidos.mask.invert"],
        "sampling.sample_grid" => &["eidos.sampling.sample_grid"],
        "sampling.sample_grid_direct" => &["eidos.sampling.sample_grid_direct"],
        "sampling.sample_cell_grid_direct" => &["eidos.sampling.sample_cell_grid_direct"],
        "sampling.sample_homography_grid_direct" => {
            &["eidos.sampling.sample_homography_grid_direct"]
        }
        "sampling.sample_remap" => &["eidos.sampling.sample_remap"],
        "sampling.sample_remap_linear" => &["eidos.sampling.sample_remap_linear"],
        "sampling.extract_patch" => &["eidos.sampling.extract_patch"],
        "color.rgb_to_hsv" => &["eidos.color.rgb_to_hsv"],
        "color.hsv_to_rgb" => &["eidos.color.hsv_to_rgb"],
        "color.rgb_to_hls" => &["eidos.color.rgb_to_hls"],
        "color.hls_to_rgb" => &["eidos.color.hls_to_rgb"],
        "color.rgb_to_lab" => &["eidos.color.rgb_to_lab"],
        "color.lab_to_rgb" => &["eidos.color.lab_to_rgb"],
        "color.rgb_to_luv" => &["eidos.color.rgb_to_luv"],
        "color.luv_to_rgb" => &["eidos.color.luv_to_rgb"],
        "color.rgb_to_xyz" => &["eidos.color.rgb_to_xyz"],
        "color.xyz_to_rgb" => &["eidos.color.xyz_to_rgb"],
        "color.rgb_to_ycbcr" => &["eidos.color.rgb_to_ycbcr"],
        "color.ycbcr_to_rgb" => &["eidos.color.ycbcr_to_rgb"],
        "color.channel_swap" => &["eidos.color.channel_swap"],
        "color.in_place_channel_swap" => &["eidos.color.in_place_channel_swap"],
        "color.alpha_premultiply" => &["eidos.color.alpha_premultiply"],
        "color.alpha_unpremultiply" => &["eidos.color.alpha_unpremultiply"],
        "color.adjust_color" => &["eidos.color.adjust_color"],
        "color.apply_mask" => &["eidos.color.apply_mask"],
        "color.bayer_demosaic_bilinear_3x3_to_rgb" => {
            &["eidos.color.bayer_demosaic_bilinear_3x3_to_rgb"]
        }
        "color.bayer_demosaic_to_rgb" => &["eidos.color.bayer_demosaic_to_rgb"],
        "color.bayer_to_luma" => &["eidos.color.bayer_to_luma"],
        "color.convert_to_luma" => &["eidos.color.convert_to_luma"],
        "color.yuv_to_rgb" => &["eidos.color.yuv_to_rgb"],
        "color.threshold_color" => &["eidos.color.threshold_color"],
        "color.merge_masks" => &["eidos.color.merge_masks"],
        "color.histogram_color" => &["eidos.color.histogram_color"],
        "color.joint_histogram" => &["eidos.color.joint_histogram"],
        "color.measure_color_percentiles" => &["eidos.color.measure_color_percentiles"],
        "color.measure_color_stats" => &["eidos.color.measure_color_stats"],
        "mask.connected_components" => &["eidos.mask.connected_components"],
        "mask.component_stats_run_length" => &["eidos.mask.component_stats_run_length"],
        "mask.component_stats_run_length_release_workspace" => {
            &["eidos.mask.component_stats_run_length_release_workspace"]
        }
        "mask.component_stats_block2x2_run_length" => {
            &["eidos.mask.component_stats_block2x2_run_length"]
        }
        "mask.component_stats_quad_like_candidates" => {
            &["eidos.mask.component_stats_quad_like_candidates"]
        }
        "mask.remove_small_noise" => &["eidos.mask.remove_small_noise"],
        "mask.remove_small_holes" => &["eidos.mask.remove_small_holes"],
        "contour.component_boundaries" => &["eidos.contour.connected_component_boundaries"],
        "contour.component_external_boundaries" => {
            &["eidos.contour.connected_component_external_boundaries"]
        }
        "contour.link_runs_ccomp" => &["eidos.contour.link_runs_ccomp_boundaries"],
        "contour.link_runs_external" => &["eidos.contour.link_runs_external_boundaries"],
        "contour.raster_boundary_scan" => &["eidos.contour.raster_boundary_scan"],
        "contour.suzuki_abe_external" => &["eidos.contour.suzuki_abe_external_border_following"],
        "contour.suzuki_abe_ccomp" => &["eidos.contour.suzuki_abe_ccomp_border_following"],
        "contour.suzuki_abe_ccomp_release_scratch" => {
            &["eidos.contour.suzuki_abe_ccomp_border_following_release_scratch"]
        }
        "draw.overlay_frame" => &[
            "eidos.draw.overlay_frame",
            "eidos.draw.overlay_frame_additive",
            "eidos.draw.overlay_frame_replace",
            "eidos.draw.overlay_frame_source_over",
        ],
        "draw.overlay_mask" => &[
            "eidos.draw.overlay_mask",
            "eidos.draw.overlay_mask_additive",
            "eidos.draw.overlay_mask_replace",
            "eidos.draw.overlay_mask_source_over",
        ],
        "draw.heat_map" => &["eidos.draw.draw_heat_map"],
        "draw.label_map" => &["eidos.draw.draw_label_map"],
        "draw.primitives" => &["eidos.draw.draw_primitives"],
        "draw.contours" => &["eidos.draw.draw_contours"],
        "draw.detections" => &["eidos.draw.draw_detections"],
        "draw.component_labels" => &["eidos.draw.draw_component_labels"],
        "draw.flow_vectors" => &["eidos.draw.draw_flow_vectors"],
        "draw.pose_axes" => &["eidos.draw.draw_pose_axes"],
        "mask.combine" => &["eidos.mask.combine"],
        "mask.fill_copy" => &["eidos.mask.fill", "eidos.mask.copy"],
        "mask.apply_luma_arithmetic" => &["eidos.mask.apply_luma_arithmetic"],
        "mask.morphology" => &[
            "eidos.mask.morphology",
            "eidos.mask.morphology_dilate_rect_radius2",
            "eidos.mask.morphology_erode_rect_radius2",
        ],
        "mask.hit_or_miss" => &["eidos.mask.hit_or_miss"],
        "mask.distance_transform" => &[
            "eidos.mask.distance_transform",
            "eidos.mask.distance_transform_chessboard",
            "eidos.mask.distance_transform_cityblock",
            "eidos.mask.distance_transform_l2",
            "eidos.mask.distance_transform_signed_l2_bias128",
        ],
        "mask.prepare_watershed" => &["eidos.mask.prepare_watershed"],
        "mask.skeletonize" => &["eidos.mask.skeletonize"],
        "mask.skeletonize_zhang_suen" => &["eidos.mask.skeletonize_zhang_suen"],
        "mask.fill_holes_clear_border" => &["eidos.mask.fill_holes", "eidos.mask.clear_border"],
        "mask.flood_fill" => &[
            "eidos.mask.flood_fill_seeded",
            "eidos.mask.flood_fill_luma_tolerance",
        ],
        "mask.majority_prune" => &["eidos.mask.filter_majority", "eidos.mask.prune_sparse"],
        "mask.gate_by_gradient" => &["eidos.mask.gate_by_gradient"],
        "geometry.flip" => &["eidos.geometry.flip"],
        "geometry.rotate" => &["eidos.geometry.rotate"],
        "geometry.crop" => &["eidos.geometry.crop"],
        "geometry.resize_nearest" => &["eidos.geometry.resize_nearest"],
        "geometry.resize_linear" => &["eidos.geometry.resize_linear"],
        "geometry.resize_area" => &["eidos.geometry.resize_area"],
        "geometry.resize_cubic" => &["eidos.geometry.resize_cubic"],
        "geometry.resize_lanczos3" => &["eidos.geometry.resize_lanczos3"],
        "geometry.remap" => &["eidos.geometry.remap"],
        "geometry.remap_linear" => &["eidos.geometry.remap_linear"],
        "geometry.remap_cubic" => &["eidos.geometry.remap_cubic"],
        "geometry.remap_lanczos3" => &["eidos.geometry.remap_lanczos3"],
        "geometry.remap_general_nearest" => &["eidos.geometry.remap_general_nearest"],
        "geometry.remap_prepared_fixed_point_linear" => {
            &["eidos.geometry.remap_prepared_fixed_point_linear"]
        }
        "geometry.remap_prepared_compact_fixed_point_linear" => {
            &["eidos.geometry.remap_prepared_compact_fixed_point_linear"]
        }
        "geometry.remap_prepared_translation_nearest" => {
            &["eidos.geometry.remap_prepared_translation_nearest"]
        }
        "geometry.warp_affine_identity_copy" => &["eidos.geometry.warp_affine_identity_copy"],
        "geometry.warp_affine_translation_nearest" => {
            &["eidos.geometry.warp_affine_translation_nearest"]
        }
        "geometry.warp_affine_linear" => &["eidos.geometry.warp_affine_linear"],
        "geometry.warp_affine_cubic" => &["eidos.geometry.warp_affine_cubic"],
        "geometry.warp_affine_lanczos3" => &["eidos.geometry.warp_affine_lanczos3"],
        "geometry.warp_perspective_linear" => &["eidos.geometry.warp_perspective_linear"],
        "geometry.warp_perspective_cubic" => &["eidos.geometry.warp_perspective_cubic"],
        "geometry.warp_perspective_lanczos3" => &["eidos.geometry.warp_perspective_lanczos3"],
        "mask.downscale_apply_sparse" => &["eidos.mask.downscale", "eidos.mask.apply_sparse"],
        "mask.reconstruct_morphology" => &["eidos.mask.reconstruct_morphology"],
        "mask.threshold" => &["eidos.mask.threshold"],
        "mask.threshold_adaptive_mean" => &[
            "eidos.mask.threshold_adaptive_mean",
            "eidos.mask.threshold_adaptive_mean_radius5",
            "eidos.mask.threshold_adaptive_mean_radius8",
        ],
        "mask.threshold_adaptive_gaussian" => &["eidos.mask.threshold_adaptive_gaussian"],
        "mask.threshold_bradley_roth" => &["eidos.mask.threshold_bradley_roth"],
        "mask.threshold_sauvola" => &["eidos.mask.threshold_sauvola"],
        "mask.threshold_niblack" => &["eidos.mask.threshold_niblack"],
        "mask.threshold_integral_sauvola" => &["eidos.mask.threshold_integral_sauvola"],
        "mask.threshold_integral_niblack" => &["eidos.mask.threshold_integral_niblack"],
        "mask.threshold_mean_sauvola_cascade" => &["eidos.mask.threshold_mean_sauvola_cascade"],
        "mask.threshold_otsu" => &["eidos.mask.threshold_otsu"],
        "mask.threshold_triangle" => &["eidos.mask.threshold_triangle"],
        "mask.threshold_hysteresis" => &["eidos.mask.threshold_hysteresis"],
        "depth.consistency" => &["eidos.depth.depth_consistency"],
        "depth.temporal_filter" => &["eidos.depth.depth_temporal_filter"],
        "depth.fill_planes" => &["eidos.depth.fill_planes"],
        "depth.semidense" => &["eidos.depth.semidense_depth"],
        "reconstruction.raycast" => &["eidos.reconstruction.tsdf_raycast"],
        "reconstruction.marching_cubes" => &["eidos.reconstruction.marching_cubes"],
        "depth.stereo_block_matching" => &["eidos.depth.stereo_block_matching"],
        "depth.stereo_sgbm" => &["eidos.depth.stereo_sgbm"],
        "frame.vector_layer" => &["eidos.frame.vector_layer"],
        "scratch.bitset_row_scan" => &["eidos.scratch.bitset_row_scan"],
        "features.fast" => &["eidos.features.fast"],
        "motion.dense_block_matching" => &["eidos.motion.dense_block_matching"],
        "contour.perimeter_area" => &[
            "eidos.contour.contour_perimeter",
            "eidos.contour.contour_area_and_hull",
        ],
        "contour.convex_hull" => &["eidos.contour.contour_area_and_hull"],
        "contour.douglas_peucker" => &["eidos.contour.approximate_douglas_peucker"],
        "contour.run_quad_tracer" => &["eidos.contour.run_quad_tracer"],
        "aruco.decode" | "aruco.decode_libm" | "aruco.decode_retry" => {
            &["eidos.aruco.aruco_decode"]
        }
        "aruco.corner_refine" => &["eidos.aruco.aruco_corner_refine"],
        "detectors.tracked_window_masks" => &["eidos.detectors.tracked_window_masks"],
        "calibration.pnp_normal_equations" => &["eidos.calibration.pnp_normal_equations"],
        "calibration.pnp_robust_cost" => &["eidos.calibration.pnp_robust_cost"],
        "estimation.schur_eliminate" => &["eidos.estimation.schur_eliminate"],
        "mapping.guided_template_build" => &["eidos.mapping.guided_template_build"],
        "mapping.guided_template_align" => &["eidos.mapping.guided_template_align"],
        "features.response_map" => &["eidos.features.response_box_sums"],
        "features.good_features" => &["eidos.features.good_features"],
        "features.good_features_region" => &["eidos.features.response_reach_scan"],
        "features.match" => &["eidos.features.match"],
        "features.corner_subpix" => &["eidos.features.corner_subpix"],
        "motion.sparse_lucas_kanade" => &[
            "eidos.motion.sparse_lucas_kanade",
            "eidos.motion.lucas_kanade_driver",
        ],
        "features.brief" => &["eidos.features.brief"],
        "features.orb" => &["eidos.features.orb"],
        "features.feature_pyramid" | "features.feature_pyramid_smoothed" => {
            &["eidos.features.feature_pyramid"]
        }
        "frame.luma_threshold_rows" => &["eidos.frame.luma_threshold_rows"],
        "frame.packed_pixel_io_rows" => &["eidos.frame.packed_pixel_io_rows"],
        "frame.color_downscale_rows" => &["eidos.frame.color_downscale_rows"],
        "frame.luma_difference_rows" => &["eidos.frame.luma_difference_rows"],
        "frame.packed_luma_alpha_rows" => &["eidos.frame.packed_luma_alpha_rows"],
        "frame.median_rows" => &["eidos.frame.median_rows"],
        "frame.speckle_rows" => &["eidos.frame.speckle_rows"],
        "frame.window_stats_rows" => &["eidos.frame.window_stats_rows"],
        "frame.source_stats" => &["eidos.frame.source_stats"],
        "depth.downsample_half" | "depth.remap_bilinear" => &["eidos.depth.depth_downsample_remap"],
        "depth.plane_sweep" => &[
            "eidos.depth.plane_sweep",
            "eidos.depth.census_transform",
            "eidos.depth.sgm_aggregate",
        ],
        "reconstruction.integrate" => &["eidos.reconstruction.tsdf_integrate"],
        "motion.absolute_difference" => &["eidos.motion.absolute_difference"],
        "motion.difference" => &["eidos.motion.difference"],
        "motion.threshold_difference" => &["eidos.motion.threshold_difference"],
        "motion.running_average_background" => &["eidos.motion.running_average_background"],
        "motion.running_variance_background" => &["eidos.motion.running_variance_background"],
        "motion.scene_change" => &["eidos.motion.scene_change"],
        "motion.highlight_motion" => &["eidos.motion.highlight_motion"],
        "motion.heat_map_fade" => &["eidos.motion.heat_map_fade"],
        "motion.trail_motion" => &["eidos.motion.trail_motion"],
        "motion.extract_regions" => &["eidos.motion.extract_regions"],
        "filter.convolve_luma" => &["eidos.filter.convolve_luma"],
        "filter.convolve_luma_f32" => &["eidos.filter.convolve_luma_f32"],
        "filter.compute_gradient" => &["eidos.filter.compute_gradient"],
        "filter.sobel_edges" => &["eidos.filter.sobel_edges"],
        "filter.scharr_edges" => &["eidos.filter.scharr_edges"],
        "filter.prewitt_edges" => &["eidos.filter.prewitt_edges"],
        "filter.canny" => &["eidos.filter.canny"],
        "filter.laplacian_of_gaussian" => &["eidos.filter.laplacian_of_gaussian"],
        "filter.difference_of_gaussians" => &["eidos.filter.difference_of_gaussians"],
        "filter.edge_luma" => &["eidos.filter.edge_luma"],
        "filter.non_max_suppression" => &["eidos.filter.non_max_suppression"],
        "filter.build_pyramid" => &["eidos.filter.build_pyramid"],
        "filter.blur_box" => &["eidos.filter.blur_box"],
        "filter.blur_gaussian" => &["eidos.filter.blur_gaussian"],
        "filter.blur_median" => &[
            "eidos.filter.blur_median",
            "eidos.filter.blur_median_radius2",
        ],
        "filter.denoise_speckles" => &["eidos.filter.denoise_speckles"],
        "filter.filter_bilateral" => &["eidos.filter.filter_bilateral"],
        "filter.filter_fast_guided" => &["eidos.filter.filter_fast_guided"],
        "filter.filter_local" => &[
            "eidos.filter.filter_local",
            "eidos.filter.filter_local_range_radius2",
        ],
        "filter.apply_lut" => &["eidos.filter.apply_lut"],
        "filter.gamma_correction" => &["eidos.filter.gamma_correction"],
        "filter.log_intensity_correction" => &["eidos.filter.log_intensity_correction"],
        "filter.contrast_stretch" => &["eidos.filter.contrast_stretch"],
        "filter.min_max_normalize" => &["eidos.filter.min_max_normalize"],
        "filter.equalize_histogram" => &["eidos.filter.equalize_histogram"],
        "filter.high_boost_sharpen" => &["eidos.filter.high_boost_sharpen"],
        "filter.unsharp_mask" => &["eidos.filter.unsharp_mask"],
        "filter.integral_mean_stddev_normalize" => &["eidos.filter.integral_mean_stddev_normalize"],
        "filter.row_ring_mean_stddev_normalize" => &["eidos.filter.row_ring_mean_stddev_normalize"],
        "filter.tile_mean_gain_map_correction" => &["eidos.filter.tile_mean_gain_map_correction"],
        "filter.tile_mean_stddev_fixed_point_normalize" => {
            &["eidos.filter.tile_mean_stddev_fixed_point_normalize"]
        }
        "filter.tile_mean_stddev_normalize" => &["eidos.filter.tile_mean_stddev_normalize"],
        "filter.tile_percentile_contrast_stretch" => {
            &["eidos.filter.tile_percentile_contrast_stretch"]
        }
        "filter.clahe" => &["eidos.filter.clahe"],
        "filter.clahe_64bin" => &["eidos.filter.clahe_64bin"],
        _ => &[],
    }
}

/// Records a GPU variant's result as conformance evidence (with
/// `ACCEL_RESULTS_DIR` set, as in `scripts/ci-accel.sh`). The variant is the
/// backend label without its `gpu` prefix (`gpu-fragment` is `fragment`).
#[cfg(feature = "gpu")]
fn record_gpu(
    case_op: &str,
    backend: &str,
    device: Option<&eidos_daedalus::gpu::GpuDevice>,
    result: &Result<String, String>,
) {
    let variant = backend.strip_prefix("gpu-");
    let adapter = device.map(|d| format!("{} ({:?})", d.info.name, d.info.backend));
    for op in inventory_ops(case_op) {
        let mut evidence = daedalus_accel::Evidence::new(op, daedalus_accel::Backend::Gpu);
        if let Some(v) = variant {
            evidence = evidence.variant(v);
        }
        if let Some(a) = adapter.as_deref() {
            evidence = evidence.adapter(a);
        }
        // A failure is reported (and fails the test) below, after every case
        // ran; here it is only recorded.
        let _ = std::panic::catch_unwind(|| {
            daedalus_accel::conform_with(evidence, || result.clone().map(|_| ()))
        });
    }
}

/// The CPU verdict of one case over all its inputs.
fn run_cpu(case: &Case) -> Result<String, String> {
    let inputs = (case.inputs)();
    let mut worst = Ok(String::new());
    for input in &inputs {
        assert_eq!(input.grey.len(), input.width * input.height);
        let reference = (case.reference)(input);
        if let Err(e) = check(case.tolerance, &reference, &(case.cpu)(input)) {
            worst = Err(format!("{}: {e}", input.name));
        }
    }
    worst.map(|_| format!("{} inputs", inputs.len()))
}

/// One verdict per GPU path of a case (`None` where no adapter ran it).
#[cfg(feature = "gpu")]
type GpuRun = Vec<Option<Result<String, String>>>;

/// The GPU verdicts of one case over all its inputs.
#[cfg(feature = "gpu")]
fn run_gpu(case: &Case, device: Option<&eidos_daedalus::gpu::GpuDevice>) -> GpuRun {
    let mut worst_gpu: GpuRun = vec![None; case.gpu.len()];
    let Some(device) = device else {
        return worst_gpu;
    };
    if case.gpu.is_empty() {
        return worst_gpu;
    }
    for input in &(case.inputs)() {
        let reference = (case.reference)(input);
        let name = &input.name;
        for ((_, gpu), worst) in case.gpu.iter().zip(&mut worst_gpu) {
            let result = check(case.tolerance, &reference, &gpu(device, input))
                .map(|d| format!("{name}: {d}"))
                .map_err(|e| format!("{name}: {e}"));
            if worst.as_ref().is_none_or(|w| w.is_ok()) {
                *worst = Some(result);
            }
        }
    }
    worst_gpu
}

/// [`run_gpu`], with a panic (a driver validation error, say) caught and
/// reported as that case's failure on every GPU backend, so one case cannot
/// hide the verdicts of the cases after it.
#[cfg(feature = "gpu")]
fn run_gpu_caught(case: &Case, device: Option<&eidos_daedalus::gpu::GpuDevice>) -> GpuRun {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_gpu(case, device))).unwrap_or_else(
        |panic| {
            let message = panic
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied())
                .unwrap_or("a non-string panic");
            let message = format!("panicked: {}", message.replace('\n', " "));
            vec![Some(Err(message)); case.gpu.len()]
        },
    )
}

#[test]
fn every_backend_matches_the_reference() {
    #[cfg(feature = "gpu")]
    let device = eidos_daedalus::gpu::GpuDevice::open().ok();
    #[cfg(feature = "gpu")]
    match &device {
        Some(d) => eprintln!(
            "conformance gpu adapter {} ({:?})",
            d.info.name, d.info.backend
        ),
        None => eprintln!("conformance gpu skipped: no adapter"),
    }
    #[cfg(not(feature = "gpu"))]
    eprintln!("conformance gpu skipped: no GPU backend in this build (feature `gpu`)");
    #[cfg(feature = "gpu")]
    let device = device.as_ref();
    // The cases are independent, so their CPU halves run on a pool of
    // threads. The GPU paths share one device, so one more thread runs them
    // in case order. Results are reported and recorded here, in case order.
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done: Vec<std::sync::Mutex<Option<Result<String, String>>>> =
        CASES.iter().map(|_| std::sync::Mutex::new(None)).collect();
    #[cfg(feature = "gpu")]
    let mut gpu_runs: Vec<GpuRun> = Vec::new();
    std::thread::scope(|scope| {
        #[cfg(feature = "gpu")]
        let gpu_thread = scope.spawn(|| {
            CASES
                .iter()
                .map(|case| run_gpu_caught(case, device))
                .collect::<Vec<_>>()
        });
        for _ in 0..workers.min(CASES.len()) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(case) = CASES.get(i) else { break };
                    *done[i].lock().expect("a case slot") = Some(run_cpu(case));
                }
            });
        }
        #[cfg(feature = "gpu")]
        {
            gpu_runs = gpu_thread.join().expect("the GPU cases");
        }
    });
    let mut failures = Vec::new();
    #[cfg(feature = "gpu")]
    let mut gpu_runs = gpu_runs.into_iter();
    for (case, cpu) in CASES.iter().zip(done) {
        let cpu = cpu
            .into_inner()
            .expect("a case slot")
            .expect("every case ran");
        let mut report = |backend: &str, result: Result<String, String>| match result {
            Ok(detail) => eprintln!("conformance {} {backend} ok {detail}", case.op),
            Err(detail) => {
                eprintln!("conformance {} {backend} FAIL {detail}", case.op);
                failures.push(format!("{} on {backend}: {detail}", case.op));
            }
        };
        report("cpu", cpu);
        #[cfg(feature = "gpu")]
        for ((backend, _), worst) in case
            .gpu
            .iter()
            .zip(gpu_runs.next().expect("a GPU run per case"))
        {
            match worst {
                Some(result) => {
                    record_gpu(case.op, backend, device, &result);
                    report(backend, result)
                }
                None => eprintln!("conformance {} {backend} skipped", case.op),
            }
        }
    }
    assert!(
        failures.is_empty(),
        "backends off their reference: {failures:#?}"
    );
}
