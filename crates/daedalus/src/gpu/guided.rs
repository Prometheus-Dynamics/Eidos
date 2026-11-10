//! `mapping.guided` on the GPU (`shaders/guided.wgsl`): the guided
//! tracker's template build ([`eidos_mapping::guided_template`]) and its
//! two-level inverse-compositional alignment ([`eidos_mapping::guided_align`]),
//! over a batch of jobs, one invocation per job: the CPU's f32 arithmetic
//! unfused and in its order (its taps, sums, step rule, clamp and early
//! stop).
//!
//! Refused where the CPU runs: levels of 2^28 pixels or more and batches of
//! 2^24 jobs or more. `tests/backend_conformance.rs` holds both ops to the
//! CPU, bit for bit; written, untested on board.

use eidos_frame::BorrowedLuma;
use eidos_mapping::{GuidedReference, GuidedTemplate};

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/guided.wgsl")
);

const JOBS: usize = 0;
const LEVEL0: usize = 1;
const LEVEL1: usize = 2;
const RESULTS: usize = 3;
const SLOTS: usize = 4;

const TEMPLATE: usize = 0;
const ALIGN: usize = 1;

const PARAMS_LEN: u64 = 64;
const TEMPLATE_OUT: usize = 198;
const ALIGN_OUT: usize = 5;
const MAX_PIXELS: usize = 1 << 28;
const MAX_JOBS: usize = 1 << 24;

/// One alignment job: the reference levels 0 and 1, and the projection
/// (`x`, `y`) with its warp (row-major, current offsets per reference
/// offset).
#[derive(Clone, Copy, Debug)]
pub struct GuidedAlignJob {
    pub levels: [GuidedReference; 2],
    pub x: f32,
    pub y: f32,
    pub warp: [f32; 4],
}

/// One alignment's result: the level-0 position and correlation, or
/// `None`, and whether the warp asks for a new reference.
pub type GuidedAligned = (Option<(f32, f32, f32)>, bool);

/// The guided tracker's template and alignment kernels with their buffers,
/// kept across calls.
pub struct GpuGuided {
    kernel: ComputeKernel,
}

fn push_reference(out: &mut Vec<u8>, r: &GuidedReference) {
    out.extend_from_slice(&r.px);
    out.extend(r.x.to_bits().to_le_bytes());
    out.extend(r.y.to_bits().to_le_bytes());
}

fn push_f32s(out: &mut Vec<u8>, values: &[f32]) {
    for v in values {
        out.extend(v.to_bits().to_le_bytes());
    }
}

/// A level's rows packed tight.
fn tight(level: BorrowedLuma<'_>) -> Result<Vec<u8>, String> {
    let (w, h) = (level.width(), level.height());
    if w * h >= MAX_PIXELS {
        return Err("guided: a level of 2^28 pixels or more".into());
    }
    let (data, stride) = (level.data(), level.stride());
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        out.extend_from_slice(&data[y * stride..y * stride + w]);
    }
    Ok(out)
}

fn params(jobs: usize, l0: (usize, usize), l1: (usize, usize)) -> Vec<u8> {
    [
        jobs as u32,
        l0.0 as u32,
        l0.1 as u32,
        0,
        l1.0 as u32,
        l1.1 as u32,
        0,
        0f32.to_bits(),
        1e-3f32.to_bits(),
        1e-6f32.to_bits(),
        0.8f32.to_bits(),
        1.25f32.to_bits(),
        0.25f32.to_bits(),
        256f32.to_bits(),
        0,
        0,
    ]
    .iter()
    .flat_map(|v| v.to_le_bytes())
    .collect()
}

impl GpuGuided {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.mapping.guided",
                SOURCE,
                &[
                    ("template_jobs", &[JOBS, RESULTS]),
                    ("align_jobs", &[JOBS, LEVEL0, LEVEL1, RESULTS]),
                ],
                PARAMS_LEN,
                SLOTS,
            )?,
        })
    }

    /// `guided_template(reference, inverse)` of each job.
    pub fn templates(
        &mut self,
        gpu: &GpuDevice,
        jobs: &[(GuidedReference, [f32; 4])],
    ) -> Result<Vec<Option<GuidedTemplate>>, String> {
        if jobs.is_empty() {
            return Ok(Vec::new());
        }
        if jobs.len() >= MAX_JOBS {
            return Err("guided: 2^24 jobs or more".into());
        }
        let mut words = Vec::with_capacity(jobs.len() * 106 * 4);
        for (reference, inverse) in jobs {
            push_reference(&mut words, reference);
            push_f32s(&mut words, inverse);
        }
        self.kernel.write(gpu, JOBS, &words)?;
        self.kernel
            .reserve(gpu, RESULTS, (jobs.len() * TEMPLATE_OUT * 4) as u64)?;
        let read = self.kernel.run(
            gpu,
            &params(jobs.len(), (0, 0), (0, 0)),
            &[Dispatch {
                entry: TEMPLATE,
                groups: groups(jobs.len(), 64),
            }],
            &[(RESULTS, jobs.len() * TEMPLATE_OUT * 4)],
        )?;
        let words: Vec<u32> = bytes_u32(&read[0]).collect();
        Ok(words
            .as_chunks::<TEMPLATE_OUT>()
            .0
            .iter()
            .map(|w| {
                (w[0] == 1).then(|| {
                    let f = |i: usize| f32::from_bits(w[i]);
                    GuidedTemplate {
                        value: core::array::from_fn(|o| f(1 + o)),
                        gx: core::array::from_fn(|o| f(65 + o)),
                        gy: core::array::from_fn(|o| f(129 + o)),
                        hinv: core::array::from_fn(|o| f(193 + o)),
                        norm: f(197),
                    }
                })
            })
            .collect())
    }

    /// `guided_align(levels, x, y, warp, l0, l1)` of each job in the frame
    /// with levels `l0` and `l1`: the level-0 position and correlation, or
    /// `None`, and whether the warp asks for a new reference.
    pub fn align(
        &mut self,
        gpu: &GpuDevice,
        jobs: &[GuidedAlignJob],
        l0: BorrowedLuma<'_>,
        l1: BorrowedLuma<'_>,
    ) -> Result<Vec<GuidedAligned>, String> {
        if jobs.is_empty() {
            return Ok(Vec::new());
        }
        if jobs.len() >= MAX_JOBS {
            return Err("guided: 2^24 jobs or more".into());
        }
        let mut words = Vec::with_capacity(jobs.len() * 210 * 4);
        for job in jobs {
            push_reference(&mut words, &job.levels[0]);
            push_reference(&mut words, &job.levels[1]);
            push_f32s(&mut words, &[job.x, job.y]);
            push_f32s(&mut words, &job.warp);
        }
        self.kernel.write(gpu, JOBS, &words)?;
        self.kernel.write(gpu, LEVEL0, &tight(l0)?)?;
        self.kernel.write(gpu, LEVEL1, &tight(l1)?)?;
        self.kernel
            .reserve(gpu, RESULTS, (jobs.len() * ALIGN_OUT * 4) as u64)?;
        let read = self.kernel.run(
            gpu,
            &params(
                jobs.len(),
                (l0.width(), l0.height()),
                (l1.width(), l1.height()),
            ),
            &[Dispatch {
                entry: ALIGN,
                groups: groups(jobs.len(), 64),
            }],
            &[(RESULTS, jobs.len() * ALIGN_OUT * 4)],
        )?;
        let words: Vec<u32> = bytes_u32(&read[0]).collect();
        Ok(words
            .as_chunks::<ALIGN_OUT>()
            .0
            .iter()
            .map(|w| {
                let found = (w[0] == 1).then(|| {
                    (
                        f32::from_bits(w[1]),
                        f32::from_bits(w[2]),
                        f32::from_bits(w[3]),
                    )
                });
                (found, w[4] == 1)
            })
            .collect())
    }
}
