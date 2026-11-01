//! What [`ComputeBackend::Auto`](crate::backend::ComputeBackend) measures: the
//! real kernels of a keyframe on both backends, once per device, to decide
//! whether the GPU can hold the CPU's keyframe rate at less of the vision
//! core, and which of the device's bit-identical GPU variants is the fastest.
//!
//! The sweep runs [`PROBE_PLANES`] planes of the whole image with no coarse
//! level: the planes a pixel searches in a real coarse-to-fine sweep (18 of 96
//! on the recorded scenes), so it stands for a whole sweep without scaling.
//! The volume update runs on a scattered depth, scaled by its visited blocks to
//! a real keyframe's [`NOMINAL_VISITS`]. Mesh costs are left out: they are
//! about the same on both paths (70-78 ms against 88 ms on the CM5).
//!
//! This says nothing of the tick tail, which only a board A/B can tell.

use std::time::Instant;

use eidos_calibration::{CameraCalibration, Se3Transform, Translation3, se3_identity};
use eidos_depth::{DepthMap, PlaneFill, PlaneFillConfig, PlaneSweep, PlaneSweepConfig, SweepView};
use eidos_frame::BorrowedLuma;
use eidos_reconstruction::{DepthImage, TsdfIntegrator, TsdfVolume};

use super::{GpuDevice, GpuSweep, GpuTsdf, SgmKernel, SweepForm};

/// Planes of the probe's sweep.
pub const PROBE_PLANES: usize = 24;
/// Blocks a real keyframe's update visits (4000-5000 on the recorded scenes).
const NOMINAL_VISITS: f64 = 4000.0;
/// The GPU's keyframe rate may be this much of the CPU's and still win: the
/// model cannot see the stream's own limits (the camera's motion, the mesh
/// job), and handing the core back is what the GPU is for.
const RATE_TOLERANCE: f64 = 0.9;
/// The frame period assumed for the tick budget's share of the core: the
/// first tick has seen one frame only.
const NOMINAL_FRAME_MS: f64 = 8.333;

/// A GPU variant (each gives the same output).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuVariant {
    pub form: SweepForm,
    pub sgm: SgmKernel,
    /// Planes per atlas cell of the fragment form (4 or 16).
    pub pack: usize,
}

/// A keyframe's measured costs, milliseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProbeTimes {
    /// The CPU path, all on the vision core.
    pub cpu_sweep_ms: f64,
    pub cpu_integrate_ms: f64,
    /// The fill, on the CPU on both paths.
    pub fill_ms: f64,
    /// The GPU path: on the GPU, submit to ready.
    pub gpu_sweep_ms: f64,
    pub gpu_update_ms: f64,
    /// The GPU path: on the vision core.
    pub gpu_sweep_core_ms: f64,
    pub gpu_walk_ms: f64,
}

impl ProbeTimes {
    /// The vision core per keyframe on the CPU path.
    pub fn t_cpu(&self) -> f64 {
        self.cpu_sweep_ms + self.fill_ms + self.cpu_integrate_ms
    }

    /// The GPU's time per keyframe.
    pub fn t_gpu(&self) -> f64 {
        self.gpu_sweep_ms + self.gpu_update_ms
    }

    /// The vision core per keyframe on the GPU path.
    pub fn v_gpu(&self) -> f64 {
        self.gpu_sweep_core_ms + self.fill_ms + self.gpu_walk_ms
    }

    /// The keyframes per second of each path at `share` of the core:
    /// `(cpu, gpu)`.
    pub fn rates(&self, share: f64) -> (f64, f64) {
        (
            share * 1e3 / self.t_cpu().max(1e-3),
            (1e3 / self.t_gpu().max(1e-3)).min(share * 1e3 / self.v_gpu().max(1e-3)),
        )
    }

    /// Whether the GPU is the better path at `share` of the core: less of
    /// the vision core, at the CPU's keyframe rate (within the tolerance).
    pub fn prefers_gpu(&self, share: f64) -> bool {
        let (cpu, gpu) = self.rates(share);
        self.v_gpu() < self.t_cpu() && gpu >= RATE_TOLERANCE * cpu
    }
}

/// The tick budget's share of the core (the whole core without a budget).
pub fn core_share(budget_ms: f64) -> f64 {
    if budget_ms > 0.0 {
        (budget_ms / NOMINAL_FRAME_MS).min(1.0)
    } else {
        1.0
    }
}

/// What a probe found.
#[derive(Clone, Debug, PartialEq)]
pub struct ProbeResult {
    pub times: ProbeTimes,
    pub variant: GpuVariant,
}

impl ProbeResult {
    /// One line of the inputs, for the node's status.
    pub fn describe(&self, share: f64) -> String {
        let t = &self.times;
        let (cpu, gpu) = t.rates(share);
        format!(
            "probe: t_cpu {:.1} ms (sweep {:.1}, fill {:.1}, integrate {:.1}), t_gpu {:.1} ms (sweep {:.1}, update {:.1}), v_gpu {:.1} ms (sweep {:.1}, fill, walk {:.1}), share {share:.3}, rate cpu {cpu:.2} gpu {gpu:.2} keyframes/s, variant {:?} {:?} pack {}",
            t.t_cpu(),
            t.cpu_sweep_ms,
            t.fill_ms,
            t.cpu_integrate_ms,
            t.t_gpu(),
            t.gpu_sweep_ms,
            t.gpu_update_ms,
            t.v_gpu(),
            t.gpu_sweep_core_ms,
            t.gpu_walk_ms,
            self.variant.form,
            self.variant.sgm,
            self.variant.pack,
        )
    }

    fn to_text(&self) -> String {
        let t = &self.times;
        format!(
            "{} {} {} {} {} {} {} {} {} {}\n",
            t.cpu_sweep_ms,
            t.cpu_integrate_ms,
            t.fill_ms,
            t.gpu_sweep_ms,
            t.gpu_update_ms,
            t.gpu_sweep_core_ms,
            t.gpu_walk_ms,
            matches!(self.variant.form, SweepForm::Compute) as u8,
            matches!(self.variant.sgm, SgmKernel::Lines) as u8,
            self.variant.pack,
        )
    }

    fn from_text(text: &str) -> Option<Self> {
        let v: Vec<f64> = text
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        let [a, b, c, d, e, f, g, form, sgm, pack] = v.as_slice() else {
            return None;
        };
        Some(Self {
            times: ProbeTimes {
                cpu_sweep_ms: *a,
                cpu_integrate_ms: *b,
                fill_ms: *c,
                gpu_sweep_ms: *d,
                gpu_update_ms: *e,
                gpu_sweep_core_ms: *f,
                gpu_walk_ms: *g,
            },
            variant: GpuVariant {
                form: if *form == 1.0 {
                    SweepForm::Compute
                } else {
                    SweepForm::Fragment
                },
                sgm: if *sgm == 1.0 {
                    SgmKernel::Lines
                } else {
                    SgmKernel::Lanes
                },
                pack: *pack as usize,
            },
        })
    }
}

/// What invalidates a stored probe: the device, its driver, the kernels and
/// the sweep's size.
fn cache_key(gpu: &GpuDevice, config: &PlaneSweepConfig, size: (usize, usize)) -> String {
    let info = &gpu.info;
    format!(
        "v1 {:?} {} {:x} {:x} {} {} {:016x} {:?} {size:?}",
        info.backend,
        info.name,
        info.vendor,
        info.device,
        info.driver,
        info.driver_info,
        super::sweep::kernels_hash(),
        config.census_radius,
    )
}

/// The stored probe at `path` for `key`, if any.
fn load(path: &std::path::Path, key: &str) -> Option<ProbeResult> {
    let text = std::fs::read_to_string(path).ok()?;
    let (stored, values) = text.split_once('\n')?;
    (stored == key)
        .then(|| ProbeResult::from_text(values))
        .flatten()
}

/// The probe of this device: the stored one under `dir`, else measured (and
/// stored there). `grey` is a frame at sweep size, `calibration` its camera,
/// `integrator` and `volume` the node's (the update runs on scratch copies).
#[allow(clippy::too_many_arguments)]
pub fn probe(
    gpu: &GpuDevice,
    dir: Option<&std::path::Path>,
    config: &PlaneSweepConfig,
    calibration: &CameraCalibration,
    grey: &[u8],
    size: (usize, usize),
    integrator: &TsdfIntegrator,
    volume: &TsdfVolume,
) -> Result<ProbeResult, String> {
    let key = cache_key(gpu, config, size);
    let path = dir.map(|d| d.join("eidos-dense-probe.txt"));
    if let Some(found) = path.as_deref().and_then(|p| load(p, &key)) {
        return Ok(found);
    }
    let result = measure(gpu, config, calibration, grey, size, integrator, volume)?;
    if let Some(path) = path {
        // A probe not stored is measured again next start: nothing depends on it.
        let _ = std::fs::write(path, format!("{key}\n{}", result.to_text()));
    }
    Ok(result)
}

/// A GPU sweep of the probe's planes: submit to ready, and the vision core's
/// time in it.
fn gpu_sweep_once(
    gpu: &GpuDevice,
    config: PlaneSweepConfig,
    variant: GpuVariant,
    calibration: &CameraCalibration,
    reference: SweepView<'_>,
    neighbours: &[SweepView<'_>],
) -> Result<(f64, f64), String> {
    let mut sweep = GpuSweep::with_variant(gpu, config, variant)?;
    // Twice, the second timed: the first builds the kernels it needs (a cold
    // pipeline compile can be seconds) and touches its buffers.
    for _ in 0..2 {
        sweep.submit(calibration, reference, neighbours, None)?;
        sweep.wait()?;
        let mut map = DepthMap::new();
        sweep
            .take(&mut map)
            .ok_or("the probe's GPU sweep gave nothing")??;
    }
    let cost = sweep.cost();
    Ok((cost.gpu_ms, cost.cpu_ms))
}

fn measure(
    gpu: &GpuDevice,
    config: &PlaneSweepConfig,
    calibration: &CameraCalibration,
    grey: &[u8],
    (w, h): (usize, usize),
    integrator: &TsdfIntegrator,
    volume: &TsdfVolume,
) -> Result<ProbeResult, String> {
    let e = |e: eidos_core::EidosError| format!("{e:?}");
    let config = PlaneSweepConfig {
        planes: PROBE_PLANES,
        ..*config
    };
    let view = |x: f64| -> Result<SweepView<'_>, String> {
        let pose = Se3Transform {
            translation: Translation3 { x, y: 0.0, z: 0.0 },
            ..se3_identity()
        };
        Ok(SweepView {
            image: BorrowedLuma::tight_grey(grey, w, h).map_err(e)?,
            reference_from_camera: pose,
        })
    };
    let reference = view(0.0)?;
    let neighbours = [view(0.05)?, view(-0.05)?];

    // The CPU path's sweep and fill.
    let mut map = DepthMap::new();
    let mut cpu = PlaneSweep::new(config);
    let tick = Instant::now();
    cpu.compute(calibration, reference, &neighbours, &mut map)
        .map_err(e)?;
    let cpu_sweep_ms = tick.elapsed().as_secs_f64() * 1e3;
    let mut filler = PlaneFill::new(PlaneFillConfig::default());
    let tick = Instant::now();
    filler
        .fill(
            calibration,
            reference,
            &neighbours,
            (config.min_depth, config.max_depth),
            &mut map,
        )
        .map_err(e)?;
    let fill_ms = tick.elapsed().as_secs_f64() * 1e3;

    // The variants, greedy: from the device's class, the other form, then
    // the other aggregation, then the packed atlases, each kept if faster.
    let mut variant = GpuVariant {
        form: SweepForm::for_device(gpu),
        sgm: SgmKernel::for_device(gpu),
        pack: 4,
    };
    let run = |v: GpuVariant| gpu_sweep_once(gpu, config, v, calibration, reference, &neighbours);
    let (mut gpu_sweep_ms, mut gpu_sweep_core_ms) = run(variant)?;
    let other_form = match variant.form {
        SweepForm::Fragment => SweepForm::Compute,
        SweepForm::Compute => SweepForm::Fragment,
    };
    let other_sgm = match variant.sgm {
        SgmKernel::Lines => SgmKernel::Lanes,
        SgmKernel::Lanes => SgmKernel::Lines,
    };
    for change in 0..3 {
        let candidate = match change {
            0 => GpuVariant {
                form: other_form,
                ..variant
            },
            1 => GpuVariant {
                sgm: other_sgm,
                ..variant
            },
            _ if variant.form == SweepForm::Fragment => GpuVariant {
                pack: 16,
                ..variant
            },
            _ => continue,
        };
        // A variant the device cannot build just loses.
        if let Ok((ms, core)) = run(candidate)
            && ms < gpu_sweep_ms
        {
            variant = candidate;
            gpu_sweep_ms = ms;
            gpu_sweep_core_ms = core;
        }
    }

    // The winner again, the shortest kept: another job on the GPU or the core
    // during one run must not decide the backend for good.
    for _ in 0..2 {
        let (ms, core) = run(variant)?;
        gpu_sweep_ms = gpu_sweep_ms.min(ms);
        gpu_sweep_core_ms = gpu_sweep_core_ms.min(core);
    }

    // The update: a scattered depth (a depth per 8-pixel tile, so it visits
    // about as many blocks as a real keyframe) through the walk, the GPU and
    // the CPU, scaled by its visited blocks to a real keyframe's.
    let depth: Vec<f32> = (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as u32 / 8, (i / w) as u32 / 8);
            let hash = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
            1.0 + 5.0 * ((hash >> 16) & 0xff) as f32 / 255.0
        })
        .collect();
    let weight = vec![1.0f32; w * h];
    let image = DepthImage::tight(&depth, w, h)
        .and_then(|d| d.with_weight(&weight))
        .and_then(|d| d.with_grey(grey, w))
        .map_err(|e| format!("{e:?}"))?;
    let pose = se3_identity();
    let mut scratch = TsdfVolume::new(*volume.config()).map_err(|e| format!("{e:?}"))?;
    scratch.set_voxels_elsewhere(true);
    let mut walker = integrator.clone();
    let mut tsdf = GpuTsdf::deferred(gpu, variant.form)?;
    while tsdf.warm(Some((w, h)))? {}
    tsdf.upload_image(&image)?;
    let tick = Instant::now();
    walker
        .begin(&mut scratch, &image, calibration, &pose)
        .map_err(|e| format!("{e:?}"))?;
    while !walker
        .advance_to_update(&mut scratch, &image, usize::MAX)
        .map_err(|e| format!("{e:?}"))?
    {}
    let walk_ms = tick.elapsed().as_secs_f64() * 1e3;
    let plan = walker.update_plan();
    let visits = plan.visit.len().max(1) as f64;
    // Twice, the second timed: the first's first-use costs are the setup's.
    tsdf.submit(&scratch, &plan, &image, calibration)?;
    tsdf.wait();
    tsdf.upload_image(&image)?;
    tsdf.submit(&scratch, &plan, &image, calibration)?;
    let tick = Instant::now();
    tsdf.wait();
    let update_ms = tick.elapsed().as_secs_f64() * 1e3;
    let scale = NOMINAL_VISITS / visits;

    let mut cpu_volume = TsdfVolume::new(*volume.config()).map_err(|e| format!("{e:?}"))?;
    let mut cpu_integrator = integrator.clone();
    let tick = Instant::now();
    cpu_integrator
        .integrate(&mut cpu_volume, &image, calibration, &pose)
        .map_err(|e| format!("{e:?}"))?;
    let cpu_integrate_ms = tick.elapsed().as_secs_f64() * 1e3 * scale;

    Ok(ProbeResult {
        times: ProbeTimes {
            cpu_sweep_ms,
            cpu_integrate_ms,
            fill_ms,
            gpu_sweep_ms,
            gpu_update_ms: update_ms * scale,
            gpu_sweep_core_ms,
            gpu_walk_ms: walk_ms * scale,
        },
        variant,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn times(cpu: f64, core: f64, gpu: f64) -> ProbeTimes {
        ProbeTimes {
            cpu_sweep_ms: cpu,
            gpu_sweep_core_ms: core,
            gpu_sweep_ms: gpu,
            ..ProbeTimes::default()
        }
    }

    #[test]
    fn the_rule_wants_less_of_the_core_at_the_cpus_rate() {
        // The CM5's sizes: the GPU slower to a keyframe but freeing the core.
        assert!(times(540.0, 170.0, 1400.0).prefers_gpu(0.24));
        // A GPU far slower than the core's share of the CPU loses.
        assert!(!times(50.0, 20.0, 5000.0).prefers_gpu(0.24));
        // No core handed back: the CPU, whatever the GPU's rate.
        assert!(!times(100.0, 150.0, 1.0).prefers_gpu(1.0));
        // Within the tolerance of the CPU's rate the core decides.
        let t = times(1000.0, 100.0, 1000.0 / (0.95));
        assert!(t.prefers_gpu(1.0));
    }

    #[test]
    fn a_stored_probe_reads_back() {
        let result = ProbeResult {
            times: times(1.5, 2.5, 3.5),
            variant: GpuVariant {
                form: SweepForm::Compute,
                sgm: SgmKernel::Lines,
                pack: 4,
            },
        };
        assert_eq!(ProbeResult::from_text(&result.to_text()), Some(result));
        assert_eq!(ProbeResult::from_text("1 2 3"), None);
    }
}
