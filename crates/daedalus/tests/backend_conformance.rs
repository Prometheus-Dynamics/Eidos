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

#![allow(clippy::print_stderr)] // the report is the output

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, RotationMatrix3,
    Se3Transform, Translation3,
};
use eidos_depth::{
    CoarseToFine, DepthMap, FamilyCombine, PlaneSweep, PlaneSweepConfig, SgmPaths, SweepView,
};
use eidos_frame::BorrowedLuma;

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
    let worst = a
        .iter()
        .zip(&b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f64::max);
    let limit = match tolerance {
        Tolerance::Exact => 0.0,
        Tolerance::MaxAbs(limit) => limit,
        Tolerance::DepthWithin { .. } => unreachable!("handled above"),
    };
    if worst > limit {
        Err(format!("max abs difference {worst} > {limit}"))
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

/// The sweep of an input on the GPU, in `form`.
#[cfg(feature = "gpu")]
fn gpu_sweep(
    device: &eidos_daedalus::gpu::GpuDevice,
    input: &Input,
    form: eidos_daedalus::gpu::SweepForm,
) -> Output {
    let (config, coarse) = dense_sweep();
    let (reference, neighbours) = views(input);
    let mut gpu = eidos_daedalus::gpu::GpuSweep::new(device, config, form).expect("GPU sweep");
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

/// One plane step of the dense sweep in inverse depth.
const SWEEP_STEP: f64 = (1.0 / 0.3 - 1.0 / 8.0) / 95.0;

/// The ops with more than one backend.
const CASES: &[Case] = &[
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
                gpu_sweep(device, input, eidos_daedalus::gpu::SweepForm::Fragment)
            }),
            ("gpu-compute", |device, input| {
                gpu_sweep(device, input, eidos_daedalus::gpu::SweepForm::Compute)
            }),
        ],
    },
];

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
    let mut failures = Vec::new();
    for case in CASES {
        let inputs = (case.inputs)();
        let mut report = |backend: &str, result: Result<String, String>| match result {
            Ok(detail) => eprintln!("conformance {} {backend} ok {detail}", case.op),
            Err(detail) => {
                eprintln!("conformance {} {backend} FAIL {detail}", case.op);
                failures.push(format!("{} on {backend}: {detail}", case.op));
            }
        };
        let mut worst_cpu = Ok(String::new());
        #[cfg(feature = "gpu")]
        let mut worst_gpu: Vec<Option<Result<String, String>>> = vec![None; case.gpu.len()];
        for input in &inputs {
            assert_eq!(input.grey.len(), input.width * input.height);
            let reference = (case.reference)(input);
            let name = &input.name;
            if let Err(e) = check(case.tolerance, &reference, &(case.cpu)(input)) {
                worst_cpu = Err(format!("{name}: {e}"));
            }
            #[cfg(feature = "gpu")]
            if let Some(device) = device.as_ref() {
                for ((_, gpu), worst) in case.gpu.iter().zip(&mut worst_gpu) {
                    let result = check(case.tolerance, &reference, &gpu(device, input))
                        .map(|d| format!("{name}: {d}"))
                        .map_err(|e| format!("{name}: {e}"));
                    if worst.as_ref().is_none_or(|w| w.is_ok()) {
                        *worst = Some(result);
                    }
                }
            }
        }
        report("cpu", worst_cpu.map(|_| format!("{} inputs", inputs.len())));
        #[cfg(feature = "gpu")]
        for ((backend, _), worst) in case.gpu.iter().zip(worst_gpu) {
            match worst {
                Some(result) => report(backend, result),
                None => eprintln!("conformance {} {backend} skipped", case.op),
            }
        }
    }
    assert!(
        failures.is_empty(),
        "backends off their reference: {failures:#?}"
    );
}
