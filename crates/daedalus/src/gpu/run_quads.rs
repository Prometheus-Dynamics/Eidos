//! `contour.runs` on the GPU (`shaders/run_mask.wgsl`,
//! `shaders/run_quads.wgsl`): the tag quad tracer,
//! [`eidos_contour::ContourCandidateQuadFinder::apply_runs_quads_into`],
//! over a run image.
//!
//! The CPU joins the runs into 8-connected components, gates each by its
//! bounding box and holes, traces the kept ones with the byte-mask route's
//! Suzuki-Abe rules and extracts a quad from each contour. Here the runs are
//! painted into a byte mask, [`GpuComponents`] labels it (8-connected), each
//! run's links to the row above are summed per component (its holes), the
//! CPU's gate runs per component and the kept components are painted;
//! [`GpuContourTracing`] traces that mask with the finder's contour settings
//! (the byte-mask route, whose contours the run tracer reproduces), and the
//! quad stage takes the CPU's route per contour on lists
//! [`GpuContourAnalysis`] builds (hulls, Douglas-Peucker approximations,
//! their hulls and the hull quads in both windings). The host moves data
//! between the stages and lists the structure (each run's row, the hull
//! reversed); no value is computed on the host.
//!
//! The route comes from the finder (`run_quad_route`, `None` where the CPU
//! refuses the run route too). Refused where the CPU runs: images of 2^28
//! pixels or more or with a side over 65535 (the component labels' bound),
//! and run images a mask cannot carry (a row's runs unsorted, empty, past
//! the width or touching; row offsets not ending at the run count).
//! `tests/backend_conformance.rs` holds the op to the CPU, candidate for
//! candidate, bit for bit; written, untested on board.

use eidos_contour::{PointF, PointI, Quad, QuadCandidate, RunQuadRoute};
use eidos_mask::{CompactRunImage, ConnectedComponentsAlgorithm, Connectivity};

use super::GpuDevice;
use super::contour_analysis::GpuContourAnalysis;
use super::contour_tracing::GpuContourTracing;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};
use super::mask_components::GpuComponents;

const MASK_SOURCE: &str = include_str!("shaders/run_mask.wgsl");
const QUAD_SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/contour_analysis.wgsl"),
    include_str!("shaders/run_quads.wgsl")
);

// Mask kernel slots.
const RUNS: usize = 0;
const OFFSETS: usize = 1;
const RUN_ROWS: usize = 2;
const MASK: usize = 3;
const LABELS: usize = 4;
const BOXES: usize = 5;
const EXCESS: usize = 6;
const KEEP: usize = 7;
const MASK_SLOTS: usize = 8;

const PAINT_RUNS: usize = 0;
const CLEAR_EXCESS: usize = 1;
const LINKS: usize = 2;
const GATE: usize = 3;
const PAINT_KEPT: usize = 4;
const MASK_PARAMS_LEN: u64 = 48;

// Quad kernel slots (contour_analysis.wgsl's).
const POINTS: usize = 0;
const CONTOURS: usize = 1;
const RESULTS: usize = 2;
const PATHS: usize = 7;
const QUAD_SLOTS: usize = 8;
const QUAD_PARAMS_LEN: u64 = 80;
const LISTS: usize = 6;
const QUAD_WORDS: usize = 12;
const SETTINGS: usize = 8;

/// The most pixels an image may hold.
pub const GPU_RUN_QUADS_MAX_PIXELS: usize = 1 << 28;

/// The run quad tracer with its kernels and buffers, kept across calls.
pub struct GpuRunQuads {
    mask: ComputeKernel,
    quads: ComputeKernel,
    components: GpuComponents,
    tracing: GpuContourTracing,
    analysis: GpuContourAnalysis,
}

fn u32_bytes(values: impl IntoIterator<Item = u32>) -> Vec<u8> {
    values.into_iter().flat_map(u32::to_le_bytes).collect()
}

/// Whether `runs` covers every pixel of its image (the CPU's special case).
fn all_foreground(runs: &CompactRunImage) -> bool {
    let width = runs.width() as usize;
    runs.runs().len() == runs.height() as usize
        && runs
            .runs()
            .iter()
            .all(|run| run.start_x == 0 && run.end_x as usize == width)
}

impl GpuRunQuads {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            mask: ComputeKernel::new(
                gpu,
                "eidos.contour.run_mask",
                MASK_SOURCE,
                &[
                    ("paint_runs", &[RUNS, OFFSETS, MASK]),
                    ("clear_excess", &[EXCESS]),
                    ("links", &[RUNS, OFFSETS, RUN_ROWS, LABELS, EXCESS]),
                    ("gate", &[BOXES, EXCESS, KEEP]),
                    ("paint_kept", &[MASK, LABELS, KEEP]),
                ],
                MASK_PARAMS_LEN,
                MASK_SLOTS,
            )?,
            quads: ComputeKernel::new(
                gpu,
                "eidos.contour.run_quads",
                QUAD_SOURCE,
                &[("quads", &[POINTS, CONTOURS, RESULTS, PATHS])],
                QUAD_PARAMS_LEN,
                QUAD_SLOTS,
            )?,
            components: GpuComponents::new(gpu)?,
            tracing: GpuContourTracing::new(gpu)?,
            analysis: GpuContourAnalysis::new(gpu)?,
        })
    }

    /// `apply_runs_quads_into(runs, dst)` of the finder whose run route is
    /// `route`: the candidates it appends, in its order.
    pub fn apply(
        &mut self,
        gpu: &GpuDevice,
        route: RunQuadRoute,
        runs: &CompactRunImage,
    ) -> Result<Vec<QuadCandidate>, String> {
        let (width, height) = (runs.width() as usize, runs.height() as usize);
        let all = runs.runs();
        let offsets = runs.row_offsets();
        // The CPU's empty cases: no runs, or no row offsets.
        if all.is_empty() || offsets.len() != height + 1 {
            return Ok(Vec::new());
        }
        let n = width
            .checked_mul(height)
            .filter(|&n| n < GPU_RUN_QUADS_MAX_PIXELS)
            .ok_or("run quads: an image of 2^28 pixels or more")?;
        if offsets[height] != all.len() || offsets.windows(2).any(|w| w[0] > w[1]) {
            return Err("run quads: row offsets that do not end at the run count".into());
        }
        let mut run_rows = Vec::with_capacity(all.len());
        for y in 0..height {
            let row = &all[offsets[y]..offsets[y + 1]];
            for (i, run) in row.iter().enumerate() {
                if run.start_x >= run.end_x
                    || run.end_x as usize > width
                    || (i > 0 && run.start_x <= row[i - 1].end_x)
                {
                    return Err(
                        "run quads: a row's runs unsorted, empty, past the width or touching"
                            .into(),
                    );
                }
                run_rows.push(y as u32);
            }
        }
        let words = n.div_ceil(4);
        let packed = u32_bytes(
            all.iter()
                .map(|r| u32::from(r.start_x) | (u32::from(r.end_x) << 16)),
        );
        let mut params = [0u32; 12];
        params[..4].copy_from_slice(&[width as u32, height as u32, words as u32, all.len() as u32]);
        params[4..8].copy_from_slice(&[
            route.min_width,
            route.min_height,
            route.solid_max_side,
            route.min_side,
        ]);
        let k = &mut self.mask;
        k.write(gpu, RUNS, &packed)?;
        k.write(gpu, OFFSETS, &u32_bytes(offsets.iter().map(|&o| o as u32)))?;
        k.write(gpu, RUN_ROWS, &u32_bytes(run_rows))?;
        k.reserve(gpu, MASK, (words * 4) as u64)?;
        let read = k.run(
            gpu,
            &u32_bytes(params),
            &[Dispatch {
                entry: PAINT_RUNS,
                groups: groups(words, 64),
            }],
            &[(MASK, words * 4)],
        )?;
        let mask = &read[0][..n];

        // The components and their boxes.
        let (labels, components) = self.components.label(
            gpu,
            ConnectedComponentsAlgorithm::RunLength,
            Connectivity::Eight,
            width,
            height,
            mask,
        )?;
        let count = components.len();
        let mut boxes = vec![0u32; count * 4];
        for c in &components {
            let at = (c.label as usize)
                .checked_sub(1)
                .filter(|&at| at < count)
                .ok_or("run quads: a component label outside the components")?;
            boxes[at * 4..at * 4 + 4].copy_from_slice(&[c.min_x, c.min_y, c.max_x, c.max_y]);
        }
        params[8] = count as u32;
        params[9] = u32::from(all_foreground(runs));
        let k = &mut self.mask;
        k.write(gpu, LABELS, &u32_bytes(labels))?;
        k.write(gpu, BOXES, &u32_bytes(boxes))?;
        k.reserve(gpu, EXCESS, (count.max(1) * 4) as u64)?;
        k.reserve(gpu, KEEP, (count.max(1) * 4) as u64)?;
        let read = k.run(
            gpu,
            &u32_bytes(params),
            &[
                Dispatch {
                    entry: CLEAR_EXCESS,
                    groups: groups(count, 64),
                },
                Dispatch {
                    entry: LINKS,
                    groups: groups(all.len(), 64),
                },
                Dispatch {
                    entry: GATE,
                    groups: groups(count, 64),
                },
                Dispatch {
                    entry: PAINT_KEPT,
                    groups: groups(words, 64),
                },
            ],
            &[(MASK, words * 4)],
        )?;
        let kept = &read[0][..n];

        // The kept components traced as the byte-mask route traces them.
        let traced = self
            .tracing
            .find(gpu, route.contours, width, height, kept)?;
        let contours: Vec<&[PointI]> = traced
            .contours
            .items
            .iter()
            .map(|c| c.points.as_slice())
            .collect();
        if contours.is_empty() {
            return Ok(Vec::new());
        }
        let hulls = self.analysis.convex_hulls(gpu, &contours)?;
        let empty = vec![Vec::new(); contours.len()];
        let (dp, dp_hulls, quads, reversed) = match route.quads.douglas_peucker {
            Some(config) => {
                let dp = self.analysis.douglas_peucker(gpu, &contours, config)?;
                let lists: Vec<&[PointI]> = dp.iter().map(Vec::as_slice).collect();
                let dp_hulls = self.analysis.convex_hulls(gpu, &lists)?;
                let lists: Vec<&[PointI]> = dp_hulls.iter().map(Vec::as_slice).collect();
                let quads = self.analysis.douglas_peucker(gpu, &lists, config)?;
                let flipped: Vec<Vec<PointI>> = dp_hulls
                    .iter()
                    .map(|h| h.iter().rev().copied().collect())
                    .collect();
                let lists: Vec<&[PointI]> = flipped.iter().map(Vec::as_slice).collect();
                let reversed = self.analysis.douglas_peucker(gpu, &lists, config)?;
                (dp, dp_hulls, quads, reversed)
            }
            None => (empty.clone(), empty.clone(), empty.clone(), empty),
        };

        // The quad stage.
        let mut points: Vec<i32> = Vec::new();
        let mut ranges: Vec<u32> = Vec::with_capacity(contours.len() * LISTS * 2);
        for c in 0..contours.len() {
            for list in [
                contours[c],
                &hulls[c],
                &dp[c],
                &dp_hulls[c],
                &quads[c],
                &reversed[c],
            ] {
                ranges.extend([(points.len() / 2) as u32, list.len() as u32]);
                points.extend(list.iter().flat_map(|p| [p.x, p.y]));
            }
        }
        if points.len() / 2 >= GPU_RUN_QUADS_MAX_PIXELS {
            return Err("run quads: 2^28 points or more".into());
        }
        let q = route.quads;
        let mut paths = vec![
            q.min_points.min(u32::MAX as usize) as u32,
            q.min_width,
            q.min_height,
            q.hull_fallback_min_side,
            u32::from(q.douglas_peucker.is_some()),
            0,
            0,
            0,
        ];
        debug_assert_eq!(paths.len(), SETTINGS);
        for m in &traced.measurements.items {
            paths.extend([m.bounds.width, m.bounds.height]);
        }
        let mut params = [0u32; 20];
        params[0] = contours.len() as u32;
        let k = &mut self.quads;
        k.write(gpu, POINTS, &u32_bytes(points.iter().map(|&v| v as u32)))?;
        k.write(gpu, CONTOURS, &u32_bytes(ranges))?;
        k.write(gpu, PATHS, &u32_bytes(paths))?;
        k.reserve(gpu, RESULTS, (contours.len() * QUAD_WORDS * 4) as u64)?;
        let read = k.run(
            gpu,
            &u32_bytes(params),
            &[Dispatch {
                entry: 0,
                groups: groups(contours.len(), 64),
            }],
            &[(RESULTS, contours.len() * QUAD_WORDS * 4)],
        )?;
        let words: Vec<u32> = bytes_u32(&read[0]).collect();
        Ok(words
            .as_chunks::<QUAD_WORDS>()
            .0
            .iter()
            .filter(|w| w[0] == 1)
            .map(|w| {
                let f = |i: usize| f32::from_bits(w[i]);
                QuadCandidate {
                    quad: Quad {
                        corners: core::array::from_fn(|i| PointF {
                            x: f(1 + 2 * i),
                            y: f(2 + 2 * i),
                        }),
                    },
                    area: f(9),
                    perimeter: f(10),
                    score: f(11),
                }
            })
            .collect())
    }
}
