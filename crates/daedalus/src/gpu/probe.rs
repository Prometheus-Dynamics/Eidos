//! What [`ComputeBackend::Auto`](crate::backend::ComputeBackend) measures: the
//! real kernels of a keyframe on both backends, once per device, to decide
//! whether the GPU can hold the CPU's keyframe rate at less of the vision
//! core, and which of the device's bit-identical GPU variants is the fastest.
//!
//! The sweep runs [`PROBE_PLANES`] planes of the whole image with no coarse
//! level: the planes a pixel searches in a real coarse-to-fine sweep (18 of 96
//! on the recorded scenes), so it stands for a whole sweep without scaling.
//! The volume update runs on a scattered depth, scaled by its visited blocks to
//! a real keyframe's `NOMINAL_VISITS`. Mesh costs are left out: they are
//! about the same on both paths (70-78 ms against 88 ms on the CM5).
//!
//! This says nothing of the tick tail, which only a board A/B can tell.
//!
//! Two steps, two costs. [`probe`] decides the backend on the node's setup
//! tick with one variant only, the stored one or the device class's: it
//! compiles nothing the GPU path would not. [`choose_variant`] compiles and
//! times the others, seconds or a minute cold, so it never runs in a tick: a
//! consumer calls it (or `gpu_probe --mode dense-variants`) once per device
//! outside its real-time path, and the node reads what it stored.
//!
//! Every measure is repeated: repeats further apart than `NOISE_RATIO` (a
//! job beside it on the GPU or the core) still decide this run, but are not
//! stored. A stored CPU pick lasts `CPU_PICK_SECS`, then is measured again;
//! a new driver or new kernels change the key.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, Se3Transform,
    Translation3, se3_identity,
};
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

/// Timed repeats of each measure.
const REPEATS: usize = 3;
/// Repeats further apart than this (longest over shortest) are noise.
const NOISE_RATIO: f64 = 1.5;
/// How long a stored choice of the CPU lasts (a week), seconds.
const CPU_PICK_SECS: u64 = 7 * 24 * 3600;

/// Sweeps the probe ran in this process (CPU and GPU, warm-ups included).
static SWEEPS: AtomicUsize = AtomicUsize::new(0);

/// Sweeps the probe ran in this process: a start that found its probe stored
/// runs none (tests).
#[doc(hidden)]
pub fn sweeps_run() -> usize {
    SWEEPS.load(Ordering::Relaxed)
}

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
    /// The repeats disagreed: it decides this run and is not stored.
    pub noisy: bool,
    /// Read from the store: this start measured nothing.
    pub stored: bool,
}

impl ProbeResult {
    /// One line of the inputs, for the node's status.
    pub fn describe(&self, share: f64) -> String {
        let t = &self.times;
        let (cpu, gpu) = t.rates(share);
        format!(
            "probe: t_cpu {:.1} ms (sweep {:.1}, fill {:.1}, integrate {:.1}), t_gpu {:.1} ms (sweep {:.1}, update {:.1}), v_gpu {:.1} ms (sweep {:.1}, fill, walk {:.1}), share {share:.3}, rate cpu {cpu:.2} gpu {gpu:.2} keyframes/s, variant {:?} {:?} pack {}{}",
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
            if self.noisy {
                ", noisy repeats: not stored"
            } else if self.stored {
                ", stored"
            } else {
                ""
            },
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
            sgm_index(self.variant.sgm),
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
                sgm: sgm_from(*sgm as usize)?,
                pack: *pack as usize,
            },
            noisy: false,
            stored: true,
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

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Stored text under `key`: `(values, stored at)`.
fn load(path: &std::path::Path, key: &str) -> Option<(String, u64)> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut lines = text.lines();
    if lines.next()? != key {
        return None;
    }
    let at = lines.next()?.parse().ok()?;
    Some((lines.next()?.to_string(), at))
}

/// Stores `values` under `key`. A probe not stored is measured again next
/// start: nothing depends on it.
fn store(path: &std::path::Path, key: &str, values: &str) {
    let _ = std::fs::write(path, format!("{key}\n{}\n{values}\n", now_secs()));
}

/// The longest over the shortest of `values`.
fn spread(values: &[f64]) -> f64 {
    let (lo, hi) = values
        .iter()
        .fold((f64::INFINITY, 0.0f64), |(l, h), &v| (l.min(v), h.max(v)));
    if lo > 0.0 { hi / lo } else { 1.0 }
}

fn shortest(values: &[f64]) -> f64 {
    values.iter().copied().fold(f64::INFINITY, f64::min)
}

/// A kernel's number in a stored probe (its place in `SgmKernel::ALL`).
fn sgm_index(kernel: SgmKernel) -> usize {
    SgmKernel::ALL
        .iter()
        .position(|&k| k == kernel)
        .expect("every kernel is in ALL")
}

fn sgm_from(index: usize) -> Option<SgmKernel> {
    SgmKernel::ALL.get(index).copied()
}

/// The device class's variant.
fn class_variant(gpu: &GpuDevice) -> GpuVariant {
    GpuVariant {
        form: SweepForm::for_device(gpu),
        sgm: SgmKernel::for_device(gpu),
        pack: 4,
    }
}

/// The variant [`choose_variant`] stored beside the pipeline cache file `cache`
/// for this device, else the class's.
fn stored_variant(
    gpu: &GpuDevice,
    cache: Option<&std::path::Path>,
    config: &PlaneSweepConfig,
    size: (usize, usize),
) -> GpuVariant {
    let key = cache_key(gpu, config, size);
    cache
        .and_then(|c| load(&c.with_extension("eidos-variants"), &key))
        .and_then(|(values, _)| {
            let [form, sgm, pack] = values
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<Vec<usize>, _>>()
                .ok()?[..]
            else {
                return None;
            };
            Some(GpuVariant {
                form: if form == 1 {
                    SweepForm::Compute
                } else {
                    SweepForm::Fragment
                },
                sgm: sgm_from(sgm)?,
                pack,
            })
        })
        .unwrap_or_else(|| class_variant(gpu))
}

/// The probe of this device for the node's setup: the one stored beside the
/// pipeline cache file `cache` ([`GpuDevice::pipeline_cache_path`]; a pick of
/// the CPU only while it is young), else measured, and stored when
/// its repeats agree. `share` is the core's share the rule is judged at, `grey`
/// a frame at sweep size, `calibration` its camera, `integrator` and `volume`
/// the node's (the update runs on scratch copies).
#[allow(clippy::too_many_arguments)]
pub fn probe(
    gpu: &GpuDevice,
    cache: Option<&std::path::Path>,
    share: f64,
    config: &PlaneSweepConfig,
    calibration: &CameraCalibration,
    grey: &[u8],
    size: (usize, usize),
    integrator: &TsdfIntegrator,
    volume: &TsdfVolume,
) -> Result<ProbeResult, String> {
    let key = cache_key(gpu, config, size);
    let path = cache.map(|c| c.with_extension("eidos-backends"));
    if let Some((values, at)) = path.as_deref().and_then(|p| load(p, &key))
        && let Some(found) = ProbeResult::from_text(&values)
        && (found.times.prefers_gpu(share) || now_secs().saturating_sub(at) < CPU_PICK_SECS)
    {
        // A variant chosen since the probe was stored runs; the rule's
        // times stay the stored ones (the variants give the same output).
        return Ok(ProbeResult {
            variant: stored_variant(gpu, cache, config, size),
            ..found
        });
    }
    let variant = stored_variant(gpu, cache, config, size);
    let result = measure(
        gpu,
        config,
        variant,
        calibration,
        grey,
        size,
        integrator,
        volume,
    )?;
    if let Some(path) = path
        && !result.noisy
    {
        store(&path, &key, result.to_text().trim());
    }
    Ok(result)
}

/// Stores `result` as [`probe`] does after agreeing repeats (tests: a warm
/// start without depending on a quiet machine).
#[doc(hidden)]
pub fn store_probe(
    gpu: &GpuDevice,
    cache: &std::path::Path,
    config: &PlaneSweepConfig,
    size: (usize, usize),
    result: &ProbeResult,
) {
    store(
        &cache.with_extension("eidos-backends"),
        &cache_key(gpu, config, size),
        result.to_text().trim(),
    );
}

/// The fastest of the device's variants by a sweep's submit to ready, greedy
/// from its class's: the other form, the other aggregation, 16 planes a cell.
/// Stored beside the pipeline cache file `cache` when the winner's repeats
/// agree; returns it and whether they did. This
/// compiles every variant (a minute cold is possible), so it never runs in a
/// tick: call it once per device outside the real-time path.
pub fn choose_variant(
    gpu: &GpuDevice,
    cache: Option<&std::path::Path>,
    config: &PlaneSweepConfig,
    size: (usize, usize),
) -> Result<(GpuVariant, bool), String> {
    let (w, h) = size;
    // Any texture will do: the kernels' cost does not read the scene's.
    let grey: Vec<u8> = (0..w * h)
        .map(|i| ((i as u32).wrapping_mul(2_654_435_761) >> 24) as u8)
        .collect();
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: w as f64,
            fy: w as f64,
            cx: w as f64 / 2.0,
            cy: h as f64 / 2.0,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: 8,
        lens_model: LensModel::Pinhole,
    };
    let config = PlaneSweepConfig {
        planes: PROBE_PLANES,
        ..*config
    };
    let e = |e: eidos_core::EidosError| format!("{e:?}");
    let view = |x: f64| -> Result<SweepView<'_>, String> {
        Ok(SweepView {
            image: BorrowedLuma::tight_grey(&grey, w, h).map_err(e)?,
            reference_from_camera: Se3Transform {
                translation: Translation3 { x, y: 0.0, z: 0.0 },
                ..se3_identity()
            },
        })
    };
    let (reference, neighbours) = (view(0.0)?, [view(0.05)?, view(-0.05)?]);
    let run = |v: GpuVariant| gpu_sweeps(gpu, config, v, &calibration, reference, &neighbours);
    let mut variant = class_variant(gpu);
    let (mut best, _) = run(variant)?;
    let other_form = match variant.form {
        SweepForm::Fragment => SweepForm::Compute,
        SweepForm::Compute => SweepForm::Fragment,
    };
    // The other form, then each other aggregation kernel, then the packed
    // fragment cells, each against the best so far.
    let sgm_changes = SgmKernel::ALL.len();
    for change in 0..2 + sgm_changes {
        let candidate = match change {
            0 => GpuVariant {
                form: other_form,
                ..variant
            },
            c if c <= sgm_changes => {
                let sgm = SgmKernel::ALL[c - 1];
                if sgm == variant.sgm {
                    continue;
                }
                GpuVariant { sgm, ..variant }
            }
            _ if variant.form == SweepForm::Fragment => GpuVariant {
                pack: 16,
                ..variant
            },
            _ => continue,
        };
        // A variant the device cannot build just loses.
        if let Ok((ms, _)) = run(candidate)
            && shortest(&ms) < shortest(&best)
        {
            variant = candidate;
            best = ms;
        }
    }
    let agreed = spread(&best) <= NOISE_RATIO;
    if let Some(cache) = cache
        && agreed
    {
        store(
            &cache.with_extension("eidos-variants"),
            &cache_key(gpu, &config, size),
            &format!(
                "{} {} {}",
                u8::from(variant.form == SweepForm::Compute),
                sgm_index(variant.sgm),
                variant.pack
            ),
        );
    }
    Ok((variant, agreed))
}

/// `REPEATS` GPU sweeps of the probe's planes, after one that builds the
/// kernels (a cold compile can be seconds) and touches the buffers: each one's
/// submit to ready and the vision core's time in it.
fn gpu_sweeps(
    gpu: &GpuDevice,
    config: PlaneSweepConfig,
    variant: GpuVariant,
    calibration: &CameraCalibration,
    reference: SweepView<'_>,
    neighbours: &[SweepView<'_>],
) -> Result<(Vec<f64>, Vec<f64>), String> {
    let mut sweep = GpuSweep::with_variant(gpu, config, variant)?;
    let (mut ms, mut core) = (Vec::new(), Vec::new());
    for run in 0..=REPEATS {
        SWEEPS.fetch_add(1, Ordering::Relaxed);
        sweep.submit(calibration, reference, neighbours, None)?;
        sweep.wait()?;
        let mut map = DepthMap::new();
        sweep
            .take(&mut map)
            .ok_or("the probe's GPU sweep gave nothing")??;
        if run > 0 {
            let cost = sweep.cost();
            ms.push(cost.gpu_ms);
            core.push(cost.cpu_ms);
        }
    }
    Ok((ms, core))
}

#[allow(clippy::too_many_arguments)]
fn measure(
    gpu: &GpuDevice,
    config: &PlaneSweepConfig,
    variant: GpuVariant,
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
    let mut cpu_sweeps = Vec::new();
    for _ in 0..REPEATS {
        SWEEPS.fetch_add(1, Ordering::Relaxed);
        let tick = Instant::now();
        cpu.compute(calibration, reference, &neighbours, &mut map)
            .map_err(e)?;
        cpu_sweeps.push(tick.elapsed().as_secs_f64() * 1e3);
    }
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

    let (gpu_ms, core_ms) = gpu_sweeps(gpu, config, variant, calibration, reference, &neighbours)?;
    let noisy = spread(&cpu_sweeps) > NOISE_RATIO || spread(&gpu_ms) > NOISE_RATIO;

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
        noisy,
        stored: false,
        times: ProbeTimes {
            cpu_sweep_ms: shortest(&cpu_sweeps),
            cpu_integrate_ms,
            fill_ms,
            gpu_sweep_ms: shortest(&gpu_ms),
            gpu_update_ms: update_ms * scale,
            gpu_sweep_core_ms: shortest(&core_ms),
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
    fn repeats_far_apart_are_noise() {
        assert!(spread(&[10.0, 11.0, 12.0]) <= NOISE_RATIO);
        // Another job on the GPU for one repeat: not stored.
        assert!(spread(&[11.0, 971.0, 12.0]) > NOISE_RATIO);
    }

    #[test]
    fn a_stored_entry_is_of_its_key() {
        let dir = std::env::temp_dir().join(format!("eidos-probe-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("entry.txt");
        store(&path, "key", "1 2 3");
        let (values, at) = load(&path, "key").expect("stored");
        assert_eq!(values, "1 2 3");
        assert!(now_secs() - at < 60);
        assert!(load(&path, "another driver").is_none());
        let _ = std::fs::remove_dir_all(&dir);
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
            noisy: false,
            stored: true,
        };
        assert_eq!(ProbeResult::from_text(&result.to_text()), Some(result));
        assert_eq!(ProbeResult::from_text("1 2 3"), None);
    }
}
