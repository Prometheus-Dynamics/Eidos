//! `calibration.pnp` on the GPU (`shaders/pnp.wgsl`): the two passes of the
//! PnP refinement, [`eidos_calibration::pnp_normal_equations`] and
//! [`eidos_calibration::pnp_robust_cost`], every f64 operation in soft f64
//! in the CPU's order.
//!
//! Each point's projection, Jacobian rows and robust weight (or squared
//! residual and robust cost) is one invocation; each of the 27 sums of the
//! normal equations, and the two sums of the cost, is one serial chain over
//! the points in the CPU's order. The fisheye model's `atan` and the Cauchy
//! loss's `ln_1p` are the platform libm's on the CPU (libms differ in the
//! last bit), so the host evaluates those with the same libm between
//! dispatches: the kernel reads back the radii (or the `ln_1p` arguments)
//! and takes their values from the host.
//!
//! Refused where the CPU runs: non-finite or subnormal inputs (points,
//! weights, calibration, pose, loss parameter), weights fewer than the
//! points, and 2^24 points or more. Every intermediate must stay a normal
//! f64 or zero (soft f64 flushes subnormals and does not carry NaN).
//! `tests/backend_conformance.rs` holds both ops to the CPU, bit for bit;
//! written, untested on board.

use eidos_calibration::{
    CameraCalibration, LensModel, PixelCoordinate, Point3, RobustLoss, Se3Transform,
};

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = concat!(
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/pnp.wgsl")
);

const CONSTS: usize = 0;
const POINTS: usize = 1;
const STATUS: usize = 2;
const RADIUS: usize = 3;
const HOST: usize = 4;
const ROWS: usize = 5;
const SUMS: usize = 6;
const SLOTS: usize = 7;

const NE_PREPARE: usize = 0;
const NE_ROWS: usize = 1;
const NE_SUMS: usize = 2;
const RC_PREPARE: usize = 3;
const RC_POINT: usize = 4;
const RC_SUM: usize = 5;

const PARAMS_LEN: u64 = 16;
const POINT_WORDS: usize = 6;
const ROW_WORDS: usize = 16;
const ENTRIES: usize = 27;
const CONST_COUNT: usize = 38;

const FAIL: u32 = 0;
const NEEDS_HOST: u32 = 2;

/// The most points a call may hold.
pub const GPU_PNP_MAX_POINTS: usize = 1 << 24;

/// The normal equations: `J^T W J` and `J^T W r`.
pub type NormalEquations = ([[f64; 6]; 6], [f64; 6]);

/// The PnP refinement's passes with their buffers, kept across calls.
pub struct GpuPnp {
    kernel: ComputeKernel,
}

fn push_f64(out: &mut Vec<u8>, v: f64) {
    out.extend(v.to_bits().to_le_bytes());
}

fn f64s(bytes: &[u8]) -> Vec<f64> {
    bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|b| f64::from_bits(u64::from_le_bytes(*b)))
        .collect()
}

/// Finite and not subnormal: a value soft f64 holds as the CPU does.
fn held(v: f64) -> bool {
    v.is_finite() && (v == 0.0 || v.is_normal())
}

impl GpuPnp {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.calibration.pnp",
                SOURCE,
                &[
                    ("ne_prepare", &[CONSTS, POINTS, STATUS, RADIUS]),
                    ("ne_rows", &[CONSTS, POINTS, STATUS, HOST, ROWS]),
                    ("ne_sums", &[STATUS, ROWS, SUMS]),
                    ("rc_prepare", &[CONSTS, POINTS, STATUS, RADIUS]),
                    ("rc_point", &[CONSTS, POINTS, STATUS, RADIUS, HOST, ROWS]),
                    ("rc_sum", &[CONSTS, POINTS, STATUS, HOST, ROWS, SUMS]),
                ],
                PARAMS_LEN,
                SLOTS,
            )?,
        })
    }

    /// Uploads the job; returns the uniform block and the point count.
    #[allow(clippy::too_many_arguments)]
    fn upload(
        &mut self,
        gpu: &GpuDevice,
        object: &[Point3],
        image: &[PixelCoordinate],
        calibration: &CameraCalibration,
        pose: &Se3Transform,
        loss: RobustLoss,
        weights: Option<&[f64]>,
    ) -> Result<(Vec<u8>, usize), String> {
        let n = object.len().min(image.len());
        if n >= GPU_PNP_MAX_POINTS {
            return Err("pnp: 2^24 points or more".into());
        }
        if weights.is_some_and(|w| w.len() < n) {
            return Err("pnp: fewer weights than points".into());
        }
        let (kind, parameter) = match loss {
            RobustLoss::L2 => (0u32, 0.0),
            RobustLoss::Huber { delta } => (1, delta),
            RobustLoss::Cauchy { c } => (2, c),
            RobustLoss::Tukey { c } => (3, c),
        };
        let k = calibration.intrinsics;
        let d = calibration.distortion;
        let mut consts = Vec::with_capacity(CONST_COUNT * 8);
        let mut inputs = vec![
            k.fx, k.fy, k.cx, k.cy, k.skew, d.k1, d.k2, d.k3, d.k4, d.k5, d.k6, d.p1, d.p2,
        ];
        inputs.extend(pose.rotation.m.iter().flatten());
        inputs.extend([pose.translation.x, pose.translation.y, pose.translation.z]);
        inputs.push(parameter);
        if !inputs.iter().all(|&v| held(v)) {
            return Err("pnp: a non-finite or subnormal calibration, pose or loss value".into());
        }
        for v in inputs {
            push_f64(&mut consts, v);
        }
        for v in [
            1.0,
            2.0,
            3.0,
            5.0,
            6.0,
            7.0,
            9.0,
            1e-9,
            1e-8,
            1e-12,
            1e-24,
            1.0 / 3.0,
        ] {
            push_f64(&mut consts, v);
        }
        debug_assert_eq!(consts.len(), CONST_COUNT * 8);
        let mut points = Vec::with_capacity(n.max(1) * POINT_WORDS * 8);
        for i in 0..n {
            let (o, p) = (object[i], image[i]);
            let w = weights.map_or(1.0, |w| w[i]);
            for v in [o.x, o.y, o.z, p.u, p.v, w] {
                if !held(v) {
                    return Err("pnp: a non-finite or subnormal point or weight".into());
                }
                push_f64(&mut points, v);
            }
        }
        self.kernel.write(gpu, CONSTS, &consts)?;
        self.kernel.write(gpu, POINTS, &points)?;
        for (slot, bytes) in [
            (STATUS, n * 4),
            (RADIUS, n * 8),
            (HOST, n * 8),
            (ROWS, n * ROW_WORDS * 8),
            (SUMS, (ENTRIES + 1) * 8),
        ] {
            self.kernel.reserve(gpu, slot, bytes as u64)?;
        }
        let fisheye = u32::from(calibration.lens_model == LensModel::Fisheye);
        let params: Vec<u8> = [n as u32, fisheye, kind, 0]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        Ok((params, n))
    }

    /// Runs `prepare`, and when a point needs the libm's `atan` of its
    /// radius, evaluates them and uploads them. `Ok(false)` when a point
    /// does not project.
    fn prepare(
        &mut self,
        gpu: &GpuDevice,
        params: &[u8],
        n: usize,
        entry: usize,
        fisheye: bool,
    ) -> Result<bool, String> {
        if !fisheye {
            return Ok(true);
        }
        let read = self.kernel.run(
            gpu,
            params,
            &[Dispatch {
                entry,
                groups: groups(n, 64),
            }],
            &[(STATUS, n * 4), (RADIUS, n * 8)],
        )?;
        let status: Vec<u32> = bytes_u32(&read[0]).collect();
        if status.contains(&FAIL) {
            return Ok(false);
        }
        let radii = f64s(&read[1]);
        let mut host = Vec::with_capacity(n * 8);
        for (s, r) in status.iter().zip(radii) {
            push_f64(&mut host, if *s == NEEDS_HOST { r.atan() } else { 0.0 });
        }
        self.kernel.write(gpu, HOST, &host)?;
        Ok(true)
    }

    /// `pnp_normal_equations(object, image, calibration, pose, loss,
    /// weights)`.
    #[allow(clippy::too_many_arguments)]
    pub fn normal_equations(
        &mut self,
        gpu: &GpuDevice,
        object: &[Point3],
        image: &[PixelCoordinate],
        calibration: &CameraCalibration,
        pose: &Se3Transform,
        loss: RobustLoss,
        weights: Option<&[f64]>,
    ) -> Result<Option<NormalEquations>, String> {
        let (params, n) = self.upload(gpu, object, image, calibration, pose, loss, weights)?;
        let fisheye = calibration.lens_model == LensModel::Fisheye;
        if n == 0 {
            return Ok(Some(([[0.0; 6]; 6], [0.0; 6])));
        }
        if !self.prepare(gpu, &params, n, NE_PREPARE, fisheye)? {
            return Ok(None);
        }
        let mut dispatches = Vec::with_capacity(3);
        if !fisheye {
            dispatches.push(Dispatch {
                entry: NE_PREPARE,
                groups: groups(n, 64),
            });
        }
        dispatches.push(Dispatch {
            entry: NE_ROWS,
            groups: groups(n, 64),
        });
        dispatches.push(Dispatch {
            entry: NE_SUMS,
            groups: 1,
        });
        let read = self
            .kernel
            .run(gpu, &params, &dispatches, &[(SUMS, (ENTRIES + 1) * 8)])?;
        let sums = f64s(&read[0]);
        if sums[ENTRIES].to_bits() != 0 {
            return Ok(None);
        }
        let mut normal = [[0.0f64; 6]; 6];
        let mut gradient = [0.0f64; 6];
        let mut entry = 0;
        for a in 0..6 {
            for b in a..6 {
                normal[a][b] = sums[entry];
                normal[b][a] = sums[entry];
                entry += 1;
            }
        }
        gradient.copy_from_slice(&sums[21..ENTRIES]);
        Ok(Some((normal, gradient)))
    }

    /// `pnp_robust_cost(object, image, calibration, pose, loss, weights)`:
    /// the robust cost and the plain sum of squared pixel errors.
    #[allow(clippy::too_many_arguments)]
    pub fn robust_cost(
        &mut self,
        gpu: &GpuDevice,
        object: &[Point3],
        image: &[PixelCoordinate],
        calibration: &CameraCalibration,
        pose: &Se3Transform,
        loss: RobustLoss,
        weights: Option<&[f64]>,
    ) -> Result<Option<(f64, f64)>, String> {
        let (params, n) = self.upload(gpu, object, image, calibration, pose, loss, weights)?;
        let fisheye = calibration.lens_model == LensModel::Fisheye;
        if n == 0 {
            return Ok(Some((0.0, 0.0)));
        }
        if !self.prepare(gpu, &params, n, RC_PREPARE, fisheye)? {
            return Ok(None);
        }
        let mut dispatches = Vec::with_capacity(3);
        if !fisheye {
            dispatches.push(Dispatch {
                entry: RC_PREPARE,
                groups: groups(n, 64),
            });
        }
        dispatches.push(Dispatch {
            entry: RC_POINT,
            groups: groups(n, 64),
        });
        if let RobustLoss::Cauchy { .. } = loss {
            // The libm's `ln_1p` of each point's `s / c^2`.
            let read = self.kernel.run(
                gpu,
                &params,
                &dispatches,
                &[(STATUS, n * 4), (ROWS, n * 16)],
            )?;
            if bytes_u32(&read[0]).any(|s| s == FAIL) {
                return Ok(None);
            }
            let rows = f64s(&read[1]);
            let mut host = Vec::with_capacity(n * 8);
            for pair in rows.as_chunks::<2>().0 {
                push_f64(&mut host, pair[1].ln_1p());
            }
            self.kernel.write(gpu, HOST, &host)?;
            dispatches.clear();
        }
        dispatches.push(Dispatch {
            entry: RC_SUM,
            groups: 1,
        });
        let read = self.kernel.run(gpu, &params, &dispatches, &[(SUMS, 24)])?;
        let sums = f64s(&read[0]);
        if sums[2].to_bits() != 0 {
            return Ok(None);
        }
        Ok(Some((sums[0], sums[1])))
    }
}
