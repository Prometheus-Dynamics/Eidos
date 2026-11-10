//! `contour.analysis` on the GPU (`shaders/contour_analysis.wgsl`), over a
//! batch of contours at once: [`eidos_contour::polygon_perimeter`],
//! [`eidos_contour::polygon_area`], [`eidos_contour::convex_hull_into`] and
//! [`eidos_contour::approximate_contour_douglas_peucker_into`].
//!
//! The perimeter and area are one invocation per contour in the CPU's
//! summation order (unfused f32 edge lengths; wrapping i64 cross products).
//! The hull sorts every point by (contour, x, y) and runs the CPU's
//! monotone chain per contour. Douglas-Peucker runs its recursion as rounds
//! over segments: each round gives every active segment its farthest
//! interior point by the CPU's f32 test and first-maximum rule and splits it
//! there, until none splits; closed contours split at the CPU's extreme pair
//! into two paths first. The host joins a closed contour's two paths as the
//! CPU does (drop the joint, remove repeated points, rotate to the first
//! point).
//!
//! Refused where the CPU runs: a NaN epsilon, fraction or minimum, and
//! batches of 2^28 points or more. `tests/backend_conformance.rs` holds every
//! op to the CPU, point for point and bit for bit; written, untested on
//! board.

use eidos_contour::{DouglasPeuckerConfig, DouglasPeuckerEpsilonPolicy, PointI};

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/contour_analysis.wgsl")
);

const POINTS: usize = 0;
const CONTOURS: usize = 1;
const RESULTS: usize = 2;
const HULL_KEYS: usize = 3;
const HULL: usize = 4;
const UPPER: usize = 5;
const INFO: usize = 6;
const PATHS: usize = 7;
const POSITIONS: usize = 8;
const SEGMENTS: usize = 9;
const ENDS: usize = 10;
const ACTIVE: usize = 11;
const FAR: usize = 12;
const MISC: usize = 13;
const SCAN: usize = 14;
const SUMS: usize = 15;
const OUT: usize = 16;
const COUNTS: usize = 17;
const STAGE: usize = 18;
const SLOTS: usize = 19;

const PERIMETER: usize = 0;
const AREA: usize = 1;
const HULL_KEYS_ENTRY: usize = 2;
const HULL_PAD: usize = 3;
const HULL_SORT: usize = 4;
const HULL_CHAIN: usize = 5;
const DP_PREPARE: usize = 6;
const DP_LAYOUT: usize = 7;
const DP_FAR: usize = 8;
const DP_SPLIT: usize = 9;
const DP_PENDING_BLOCKS: usize = 10;
const DP_PENDING_TOTAL: usize = 11;
const SCAN_BLOCKS: usize = 12;
const SCAN_SUMS: usize = 13;
const SCAN_ADD: usize = 14;
const DP_EMIT: usize = 15;
const DP_COUNTS: usize = 16;

const PARAMS_LEN: u64 = 80;

const MODE_EMPTY: u32 = 0;
const MODE_COPY: u32 = 1;
const MODE_OPEN: u32 = 2;

const INFO_WORDS: usize = 5;
const PATH_WORDS: usize = 6;
const MISC_PARTIALS: usize = 16;
/// Split rounds per submission (even: the segments end in their first
/// half).
const ROUNDS: usize = 8;
/// The most points a batch may hold.
pub const GPU_CONTOUR_ANALYSIS_MAX_POINTS: usize = 1 << 28;

/// The uniform block (the shader's `Params`).
#[derive(Clone, Copy, Default)]
struct Params {
    size: [u32; 4],
    eps: [u32; 4],
    sort: [u32; 4],
    scan: [u32; 4],
    round: [u32; 4],
}

impl Params {
    fn bytes(&self) -> Vec<u8> {
        [self.size, self.eps, self.sort, self.scan, self.round]
            .iter()
            .flatten()
            .flat_map(|v| v.to_le_bytes())
            .collect()
    }
}

/// Dispatches with a uniform block each.
#[derive(Default)]
struct Plan {
    blocks: Vec<Vec<u8>>,
    dispatches: Vec<Dispatch>,
}

impl Plan {
    fn push(&mut self, params: &Params, entry: usize, groups: u32) {
        self.blocks.push(params.bytes());
        self.dispatches.push(Dispatch { entry, groups });
    }
}

/// The contour geometry ops of `contour.analysis` with their buffers, kept
/// across calls.
pub struct GpuContourAnalysis {
    kernel: ComputeKernel,
}

impl GpuContourAnalysis {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.contour.analysis",
                SOURCE,
                &[
                    ("perimeter", &[POINTS, CONTOURS, RESULTS]),
                    ("area", &[POINTS, CONTOURS, RESULTS]),
                    ("hull_keys", &[POINTS, CONTOURS, HULL_KEYS]),
                    ("hull_pad", &[HULL_KEYS]),
                    ("hull_sort", &[HULL_KEYS]),
                    ("hull_chain", &[CONTOURS, RESULTS, HULL_KEYS, HULL, UPPER]),
                    ("dp_prepare", &[POINTS, CONTOURS, INFO]),
                    ("dp_layout", &[PATHS, POSITIONS, SEGMENTS, ENDS, ACTIVE]),
                    (
                        "dp_far",
                        &[POINTS, PATHS, POSITIONS, SEGMENTS, ENDS, ACTIVE, FAR],
                    ),
                    ("dp_split", &[SEGMENTS, ENDS, ACTIVE, FAR]),
                    ("dp_pending_blocks", &[SEGMENTS, ACTIVE, MISC]),
                    ("dp_pending_total", &[MISC]),
                    ("scan_blocks", &[SEGMENTS, SCAN, SUMS]),
                    ("scan_sums", &[SUMS]),
                    ("scan_add", &[SCAN, SUMS]),
                    ("dp_emit", &[POINTS, POSITIONS, SEGMENTS, SCAN, OUT]),
                    ("dp_counts", &[PATHS, SEGMENTS, SCAN, COUNTS]),
                ],
                PARAMS_LEN,
                SLOTS,
            )?,
        })
    }

    /// Uploads the contours; returns the uniform block and the offsets.
    fn upload(
        &mut self,
        gpu: &GpuDevice,
        contours: &[&[PointI]],
    ) -> Result<(Params, Vec<usize>), String> {
        let total: usize = contours.iter().map(|c| c.len()).sum();
        if total >= GPU_CONTOUR_ANALYSIS_MAX_POINTS {
            return Err("contour analysis: a batch of 2^28 points or more".into());
        }
        let mut points = Vec::with_capacity(total.max(1) * 8);
        let mut ranges = Vec::with_capacity(contours.len() * 8);
        let mut offsets = Vec::with_capacity(contours.len());
        let mut at = 0usize;
        for contour in contours {
            offsets.push(at);
            ranges.extend((at as u32).to_le_bytes());
            ranges.extend((contour.len() as u32).to_le_bytes());
            for p in contour.iter() {
                points.extend(p.x.to_le_bytes());
                points.extend(p.y.to_le_bytes());
            }
            at += contour.len();
        }
        self.kernel.write(gpu, POINTS, &points)?;
        self.kernel.write(gpu, CONTOURS, &ranges)?;
        self.kernel
            .reserve(gpu, RESULTS, (contours.len() * 4) as u64)?;
        let params = Params {
            size: [contours.len() as u32, 0, 0, 0],
            sort: [0, 0, 0, total as u32],
            ..Params::default()
        };
        Ok((params, offsets))
    }

    /// One f32 result per contour from `entry`.
    fn per_contour(
        &mut self,
        gpu: &GpuDevice,
        contours: &[&[PointI]],
        entry: usize,
        closed: bool,
    ) -> Result<Vec<f32>, String> {
        if contours.is_empty() {
            return Ok(Vec::new());
        }
        let (mut params, _) = self.upload(gpu, contours)?;
        params.size[3] = u32::from(closed);
        let mut plan = Plan::default();
        plan.push(&params, entry, groups(contours.len(), 64));
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &plan.blocks,
            &plan.dispatches,
            &[(RESULTS, contours.len() * 4)],
        )?;
        Ok(bytes_u32(&read[0]).map(f32::from_bits).collect())
    }

    /// `polygon_perimeter(contour, closed)` of each contour.
    pub fn perimeters(
        &mut self,
        gpu: &GpuDevice,
        contours: &[&[PointI]],
        closed: bool,
    ) -> Result<Vec<f32>, String> {
        self.per_contour(gpu, contours, PERIMETER, closed)
    }

    /// `polygon_area(contour)` of each contour.
    pub fn areas(&mut self, gpu: &GpuDevice, contours: &[&[PointI]]) -> Result<Vec<f32>, String> {
        self.per_contour(gpu, contours, AREA, false)
    }

    /// `convex_hull_into` of each contour: its hull points in the CPU's
    /// order.
    pub fn convex_hulls(
        &mut self,
        gpu: &GpuDevice,
        contours: &[&[PointI]],
    ) -> Result<Vec<Vec<PointI>>, String> {
        if contours.is_empty() {
            return Ok(Vec::new());
        }
        let (mut params, offsets) = self.upload(gpu, contours)?;
        let total = params.sort[3] as usize;
        let padded = total.max(1).next_power_of_two();
        self.kernel.reserve(gpu, HULL_KEYS, (padded * 16) as u64)?;
        self.kernel.reserve(gpu, HULL, (total.max(1) * 8) as u64)?;
        self.kernel.reserve(gpu, UPPER, (total.max(1) * 8) as u64)?;
        params.sort[2] = padded as u32;
        let mut plan = Plan::default();
        plan.push(&params, HULL_KEYS_ENTRY, groups(contours.len(), 64));
        plan.push(&params, HULL_PAD, groups(padded, 64));
        let mut k = 2;
        while k <= padded {
            let mut j = k / 2;
            while j > 0 {
                params.sort[0] = k as u32;
                params.sort[1] = j as u32;
                plan.push(&params, HULL_SORT, groups(padded, 64));
                j /= 2;
            }
            k *= 2;
        }
        plan.push(&params, HULL_CHAIN, groups(contours.len(), 64));
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &plan.blocks,
            &plan.dispatches,
            &[(RESULTS, contours.len() * 4), (HULL, total.max(1) * 8)],
        )?;
        let counts: Vec<u32> = bytes_u32(&read[0]).collect();
        let words: Vec<u32> = bytes_u32(&read[1]).collect();
        Ok(counts
            .iter()
            .zip(&offsets)
            .map(|(&count, &off)| points_of(&words[2 * off..2 * (off + count as usize)]))
            .collect())
    }

    /// `approximate_contour_douglas_peucker_into(contour, config)` of each
    /// contour.
    pub fn douglas_peucker(
        &mut self,
        gpu: &GpuDevice,
        contours: &[&[PointI]],
        config: DouglasPeuckerConfig,
    ) -> Result<Vec<Vec<PointI>>, String> {
        let (policy, fraction, min) = match config.epsilon_policy {
            DouglasPeuckerEpsilonPolicy::Absolute => (0, 0.0f32, 0.0f32),
            DouglasPeuckerEpsilonPolicy::PerimeterFraction { fraction, min } => (1, fraction, min),
        };
        if config.epsilon.is_nan() || fraction.is_nan() || min.is_nan() {
            return Err("douglas-peucker: a NaN epsilon, fraction or minimum".into());
        }
        if contours.is_empty() {
            return Ok(Vec::new());
        }
        let (mut params, offsets) = self.upload(gpu, contours)?;
        params.size[3] = u32::from(config.closed);
        params.eps = [
            policy,
            config.epsilon.to_bits(),
            fraction.to_bits(),
            min.to_bits(),
        ];
        let count = contours.len();
        self.kernel
            .reserve(gpu, INFO, (count * INFO_WORDS * 4) as u64)?;
        let mut plan = Plan::default();
        plan.push(&params, DP_PREPARE, groups(count, 64));
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &plan.blocks,
            &plan.dispatches,
            &[(INFO, count * INFO_WORDS * 4)],
        )?;
        let info: Vec<u32> = bytes_u32(&read[0]).collect();
        // The paths: (base, points, first point, length, first position,
        // epsilon bits), and the contour each belongs to.
        let mut paths: Vec<[u32; PATH_WORDS]> = Vec::new();
        let mut owners: Vec<usize> = Vec::new();
        let mut positions = 0usize;
        let info = info.as_chunks::<INFO_WORDS>().0;
        for (c, &[mode, n, start, end, eps]) in info.iter().enumerate() {
            let spans = match mode {
                MODE_EMPTY | MODE_COPY => continue,
                MODE_OPEN => vec![(0, n)],
                _ => vec![(start, end - start + 1), (end, n - end + start + 1)],
            };
            for (a, len) in spans {
                paths.push([offsets[c] as u32, n, a, len, positions as u32, eps]);
                owners.push(c);
                positions += len as usize;
            }
        }
        let mut out: Vec<Vec<PointI>> = info
            .iter()
            .zip(contours)
            .map(|(at, contour)| {
                if at[0] == MODE_COPY {
                    contour[..at[1] as usize].to_vec()
                } else {
                    Vec::new()
                }
            })
            .collect();
        if paths.is_empty() {
            return Ok(out);
        }
        if positions >= GPU_CONTOUR_ANALYSIS_MAX_POINTS {
            return Err("douglas-peucker: 2^28 path positions or more".into());
        }
        let path_bytes: Vec<u8> = paths
            .iter()
            .flatten()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        self.kernel.write(gpu, PATHS, &path_bytes)?;
        for slot in [SEGMENTS, ENDS, ACTIVE] {
            self.kernel.reserve(gpu, slot, (positions * 8) as u64)?;
        }
        self.kernel
            .reserve(gpu, POSITIONS, (positions * 8) as u64)?;
        self.kernel.reserve(gpu, FAR, (positions * 4) as u64)?;
        self.kernel.reserve(gpu, SCAN, (positions * 4) as u64)?;
        let blocks = positions.div_ceil(256);
        self.kernel
            .reserve(gpu, MISC, ((MISC_PARTIALS + blocks) * 4) as u64)?;
        self.kernel.reserve(gpu, SUMS, ((blocks + 1) * 4) as u64)?;
        self.kernel.reserve(gpu, OUT, (positions * 8) as u64)?;
        self.kernel.reserve(gpu, COUNTS, (paths.len() * 4) as u64)?;
        params.size[1] = paths.len() as u32;
        params.size[2] = positions as u32;
        params.round[1] = blocks as u32;
        let mut plan = Plan::default();
        plan.push(&params, DP_LAYOUT, groups(paths.len(), 64));
        loop {
            for round in 0..ROUNDS {
                params.round[0] = (round % 2) as u32;
                plan.push(&params, DP_FAR, groups(positions, 64));
                plan.push(&params, DP_SPLIT, groups(positions, 64));
            }
            params.round[0] = 0;
            plan.push(&params, DP_PENDING_BLOCKS, blocks as u32);
            plan.push(&params, DP_PENDING_TOTAL, 1);
            let read =
                self.kernel
                    .run_blocks(gpu, STAGE, &plan.blocks, &plan.dispatches, &[(MISC, 4)])?;
            plan = Plan::default();
            if bytes_u32(&read[0]).next() == Some(0) {
                break;
            }
        }
        params.scan = [blocks as u32, positions as u32, 0, 0];
        plan.push(&params, SCAN_BLOCKS, blocks as u32);
        plan.push(&params, SCAN_SUMS, 1);
        plan.push(&params, SCAN_ADD, groups(positions, 256));
        plan.push(&params, DP_EMIT, groups(positions, 64));
        plan.push(&params, DP_COUNTS, groups(paths.len(), 64));
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &plan.blocks,
            &plan.dispatches,
            &[
                (SUMS, (blocks + 1) * 4),
                (COUNTS, paths.len() * 4),
                (OUT, positions * 8),
            ],
        )?;
        let kept = bytes_u32(&read[0]).nth(blocks).unwrap_or(0) as usize;
        let counts: Vec<u32> = bytes_u32(&read[1]).collect();
        let all = points_of(&bytes_u32(&read[2]).take(2 * kept).collect::<Vec<u32>>());
        // Each contour from its paths, as the CPU joins them.
        let mut at = 0usize;
        let mut p = 0usize;
        while p < paths.len() {
            let c = owners[p];
            let take = |p: usize, at: &mut usize| {
                let n = counts[p] as usize;
                let slice = &all[*at..*at + n];
                *at += n;
                slice
            };
            let output = &mut out[c];
            if p + 1 < paths.len() && owners[p + 1] == c {
                // Closed: start to end, then end round to start.
                append_dedup(output, take(p, &mut at));
                output.pop();
                append_dedup(output, take(p + 1, &mut at));
                output.pop();
                let first = contours[c][0];
                if let Some(index) = output.iter().position(|&point| point == first) {
                    output.rotate_left(index);
                }
                p += 2;
            } else {
                output.extend_from_slice(take(p, &mut at));
                p += 1;
            }
        }
        Ok(out)
    }
}

/// The CPU's `douglas_peucker_append`: `points` appended, and repeated
/// points removed from the whole output when more than one was appended.
fn append_dedup(output: &mut Vec<PointI>, points: &[PointI]) {
    let before = output.len();
    output.extend_from_slice(points);
    if output.len() > before + 1 {
        output.dedup();
    }
}

fn points_of(words: &[u32]) -> Vec<PointI> {
    words
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[x, y]| PointI {
            x: x as i32,
            y: y as i32,
        })
        .collect()
}
