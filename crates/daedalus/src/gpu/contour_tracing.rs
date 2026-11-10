//! `contour.tracing` on the GPU (`shaders/contour_tracing.wgsl`):
//! [`eidos_contour::ContourFinder`]'s trace algorithms (component
//! boundaries, Suzuki-Abe external and CCOMP border following, the raster
//! boundary scan and the run linker, with or without holes), their points in
//! the CPU's order and their hierarchy.
//!
//! Serial tracing keeps the CPU's order by component: the components and
//! hole regions are labelled by tile propagation to a fixed point, then one
//! invocation per component runs the CPU's traversal of that component (its
//! marks never reach another), recording each contour at its start key; a
//! prefix sum over the keys ranks the contours as the CPU's raster scan
//! emits them and places their points. The host turns pixel indices into
//! points with the CPU's offsets, links the hierarchy from each contour's
//! parent key and applies the TC89 approximation, the output gate and the
//! measurements as `ContourFinder` does after tracing.
//!
//! Masks are tight (stride the width), nonzero bytes set. A mask of 2^28
//! pixels or more is refused (the walks' step bounds are 32-bit).
//! `tests/backend_conformance.rs` holds every algorithm to the CPU op, point
//! for point; written, untested on board.

use eidos_contour::{
    Contour, ContourApproximationMode, ContourConnectivity, ContourFinderConfig,
    ContourFinderOutput, ContourHierarchyEntry, ContourMeasurement, ContourMeasurements,
    ContourTraceAlgorithm, Contours, PointI, RectI, TehChinScratch,
    approximate_contour_teh_chin_into,
};

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = include_str!("shaders/contour_tracing.wgsl");

const SRC: usize = 0;
const STA: usize = 1;
const STB: usize = 2;
const LEVEL: usize = 3;
const WORK: usize = 4;
const LINKS: usize = 5;
const KEYS: usize = 6;
const SCAN: usize = 7;
const SUMS: usize = 8;
const RECORDS: usize = 9;
const POINTS: usize = 10;
const STAGE: usize = 11;
const SLOTS: usize = 12;

const CLASSIFY: usize = 0;
const PROPAGATE: usize = 1;
const ALL_FOREGROUND: usize = 2;
const CLEAR_WORK: usize = 3;
const CLEAR_KEYS: usize = 4;
const WALK_FILL: usize = 5;
const WALK_BORDER: usize = 6;
const SCAN_BLOCKS: usize = 7;
const SCAN_SUMS: usize = 8;
const SCAN_ADD: usize = 9;
const COMPACT: usize = 10;

const PARAMS_LEN: u64 = 64;

const ALGO_COMPONENT: u32 = 0;
const ALGO_SUZUKI_EXTERNAL: u32 = 1;
const ALGO_SUZUKI_CCOMP: u32 = 2;
const ALGO_RASTER: u32 = 3;
const ALGO_LINK: u32 = 4;

const FLAG_EXTERNAL_ONLY: u32 = 1;
const FLAG_SIMPLE: u32 = 2;
const FLAG_WRITE: u32 = 4;

/// Propagation tile side (the shader's `SIDE`).
const SIDE: usize = 16;
/// Propagation passes per submission (even: the labels end where they began).
const PASSES: usize = 8;
/// The largest mask the walks' step bounds hold.
pub const GPU_CONTOUR_MAX_PIXELS: usize = 1 << 28;
/// The uniform block (the shader's `Params`).
#[derive(Clone, Copy, Default)]
struct Params {
    size: [u32; 4],
    args: [u32; 4],
    prop: [u32; 4],
    scan: [u32; 4],
}

impl Params {
    fn bytes(&self) -> Vec<u8> {
        self.size
            .iter()
            .chain(&self.args)
            .chain(&self.prop)
            .chain(&self.scan)
            .flat_map(|v| v.to_le_bytes())
            .collect()
    }
}

/// One traced contour as the walk recorded it.
#[derive(Clone, Copy)]
struct Record {
    key: usize,
    len: usize,
    a: u32,
    b: u32,
}

/// [`eidos_contour::ContourFinder`] on the GPU, with its buffers kept across
/// calls.
pub struct GpuContourTracing {
    kernel: ComputeKernel,
    teh_chin: TehChinScratch,
}

fn new_kernel(gpu: &GpuDevice) -> Result<ComputeKernel, String> {
    ComputeKernel::new(
        gpu,
        "eidos.contour.tracing",
        SOURCE,
        &[
            ("classify", &[SRC, STA]),
            ("propagate_tile", &[SRC, STA, STB, LEVEL]),
            ("all_foreground", &[SRC, LEVEL]),
            ("clear_work", &[WORK]),
            ("clear_keys", &[KEYS]),
            ("walk_fill", &[SRC, STA, WORK, LINKS, KEYS, SCAN, POINTS]),
            ("walk_border", &[SRC, STA, LEVEL, WORK, KEYS, SCAN, POINTS]),
            ("scan_blocks", &[KEYS, SCAN, SUMS]),
            ("scan_sums", &[SUMS]),
            ("scan_add", &[SCAN, SUMS]),
            ("compact", &[KEYS, SCAN, RECORDS]),
        ],
        PARAMS_LEN,
        SLOTS,
    )
}

impl GpuContourTracing {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: new_kernel(gpu)?,
            teh_chin: TehChinScratch::default(),
        })
    }

    /// `ContourFinder::release_retained_scratch`: drops every buffer the
    /// traces grew.
    pub fn release_retained_scratch(&mut self, gpu: &GpuDevice) -> Result<(), String> {
        self.kernel = new_kernel(gpu)?;
        self.teh_chin = TehChinScratch::default();
        Ok(())
    }

    /// `ContourFinder::apply` with `config` on the `width` x `height` mask
    /// `mask` (tight), then `take_output`: the contours, their hierarchy and
    /// their measurements.
    pub fn find(
        &mut self,
        gpu: &GpuDevice,
        config: ContourFinderConfig,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<ContourFinderOutput, String> {
        let n = width
            .checked_mul(height)
            .ok_or("contour tracing: mask size overflowed")?;
        if n == 0 {
            return Err("contour tracing: the mask is empty".into());
        }
        if mask.len() != n {
            return Err(format!(
                "contour tracing: mask holds {} bytes, not {width} x {height}",
                mask.len()
            ));
        }
        if n >= GPU_CONTOUR_MAX_PIXELS {
            return Err("contour tracing: mask of 2^28 pixels or more".into());
        }
        let (algo, conn) = match config.algorithm {
            ContourTraceAlgorithm::ConnectedComponentBoundary => {
                (ALGO_COMPONENT, config.connectivity)
            }
            ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing => {
                (ALGO_SUZUKI_EXTERNAL, ContourConnectivity::Eight)
            }
            ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing => {
                (ALGO_SUZUKI_CCOMP, ContourConnectivity::Eight)
            }
            ContourTraceAlgorithm::RasterBoundaryScan => (ALGO_RASTER, ContourConnectivity::Eight),
            ContourTraceAlgorithm::LinkRunsExternalBoundary => (ALGO_LINK, config.connectivity),
        };
        let suzuki = algo == ALGO_SUZUKI_EXTERNAL || algo == ALGO_SUZUKI_CCOMP;
        let mut flags = 0;
        if config.external_only {
            flags |= FLAG_EXTERNAL_ONLY;
        }
        if config.approximation == ContourApproximationMode::ChainApproxSimple {
            flags |= FLAG_SIMPLE;
        }
        let m = 2 * n;
        let blocks = m.div_ceil(256);
        let tiles = width.div_ceil(SIDE) * height.div_ceil(SIDE);
        let base = Params {
            size: [width as u32, height as u32, n as u32, m as u32],
            args: [
                algo,
                match conn {
                    ContourConnectivity::Four => 4,
                    ContourConnectivity::Eight => 8,
                },
                flags,
                0,
            ],
            prop: [0; 4],
            scan: [blocks as u32, 0, 0, 0],
        };

        let k = &mut self.kernel;
        k.write(gpu, SRC, mask)?;
        k.reserve(gpu, STA, 16 * n as u64)?;
        k.reserve(gpu, STB, 16 * n as u64)?;
        k.reserve(gpu, LEVEL, (4 * PASSES * tiles) as u64)?;
        k.reserve(gpu, WORK, 4 * n as u64)?;
        k.reserve(gpu, LINKS, 8 * n as u64)?;
        k.reserve(gpu, KEYS, 16 * m as u64)?;
        k.reserve(gpu, SCAN, 8 * m as u64)?;
        k.reserve(gpu, SUMS, 8 * (blocks as u64 + 1))?;

        // Labels and boxes, to a fixed point.
        let pass = |p: usize| {
            let mut params = base;
            params.prop = [(p % 2) as u32, (p * tiles) as u32, 0, 0];
            params.bytes()
        };
        let mut blocks_list = vec![base.bytes()];
        let mut dispatches = vec![Dispatch {
            entry: CLASSIFY,
            groups: groups(n, 64),
        }];
        loop {
            for p in 0..PASSES {
                blocks_list.push(pass(p));
                dispatches.push(Dispatch {
                    entry: PROPAGATE,
                    groups: tiles as u32,
                });
            }
            let read = k.run_blocks(
                gpu,
                STAGE,
                &blocks_list,
                &dispatches,
                &[(LEVEL, 4 * PASSES * tiles)],
            )?;
            blocks_list.clear();
            dispatches.clear();
            if bytes_u32(&read[0]).all(|f| f == 0) {
                break;
            }
        }

        // Count: every contour's points at its key, then the ranks.
        let walk = if suzuki { WALK_BORDER } else { WALK_FILL };
        let mut count = Vec::new();
        if suzuki {
            count.push(Dispatch {
                entry: ALL_FOREGROUND,
                groups: 1,
            });
        }
        count.extend([
            Dispatch {
                entry: CLEAR_WORK,
                groups: groups(n, 64),
            },
            Dispatch {
                entry: CLEAR_KEYS,
                groups: groups(m, 64),
            },
            Dispatch {
                entry: walk,
                groups: groups(n, 64),
            },
            Dispatch {
                entry: SCAN_BLOCKS,
                groups: blocks as u32,
            },
            Dispatch {
                entry: SCAN_SUMS,
                groups: 1,
            },
            Dispatch {
                entry: SCAN_ADD,
                groups: blocks as u32,
            },
        ]);
        let read = k.run(
            gpu,
            &base.bytes(),
            &count,
            &[(SUMS, 8 * (blocks + 1)), (LEVEL, 4)],
        )?;
        let totals: Vec<u32> = bytes_u32(&read[0]).skip(2 * blocks).collect();
        let (contours, total_points) = (totals[0] as usize, totals[1] as usize);
        // `mask_all_nonzero`: the Suzuki-Abe tracers' frame contour.
        let frame = suzuki && bytes_u32(&read[1]).next() == Some(1);

        if contours == 0 || total_points == 0 {
            return Ok(ContourFinderOutput::default());
        }
        // Write: the walks again, each contour's points at its offset.
        k.reserve(gpu, RECORDS, 16 * contours as u64)?;
        k.reserve(gpu, POINTS, 4 * total_points as u64)?;
        let mut write = base;
        write.args[2] |= FLAG_WRITE;
        let read = k.run(
            gpu,
            &write.bytes(),
            &[
                Dispatch {
                    entry: CLEAR_WORK,
                    groups: groups(n, 64),
                },
                Dispatch {
                    entry: walk,
                    groups: groups(n, 64),
                },
                Dispatch {
                    entry: COMPACT,
                    groups: groups(m, 64),
                },
            ],
            &[(RECORDS, 16 * contours), (POINTS, 4 * total_points)],
        )?;
        let words: Vec<u32> = bytes_u32(&read[0]).collect();
        let records: Vec<Record> = words
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&[key, len, a, b]| Record {
                key: key as usize,
                len: len as usize,
                a,
                b,
            })
            .collect();
        let indices: Vec<u32> = bytes_u32(&read[1]).collect();
        if records.iter().map(|r| r.len).sum::<usize>() != indices.len() {
            return Err("contour tracing: record lengths disagree with the points".into());
        }

        let mut output = match algo {
            ALGO_SUZUKI_CCOMP | ALGO_SUZUKI_EXTERNAL if frame => {
                assemble_frame(config, width, height, &records, &indices)
            }
            ALGO_SUZUKI_CCOMP => assemble_ccomp(config, width, &records, &indices),
            ALGO_SUZUKI_EXTERNAL | ALGO_RASTER => assemble_plain(config, width, &records, &indices),
            _ => assemble_with_holes(config, width, n, &records, &indices),
        };
        self.finish(config, &mut output);
        Ok(output)
    }

    /// `sync_contour_measurements`: the TC89 approximation of each traced
    /// border, then every contour's measurement.
    fn finish(&mut self, config: ContourFinderConfig, output: &mut ContourFinderOutput) {
        if let Some(curvature) = config.approximation.teh_chin_curvature() {
            let mut approximated = Vec::new();
            for contour in &mut output.contours.items {
                approximate_contour_teh_chin_into(
                    &contour.points,
                    curvature,
                    &mut approximated,
                    &mut self.teh_chin,
                );
                core::mem::swap(&mut contour.points, &mut approximated);
            }
        }
        output.measurements = ContourMeasurements {
            items: output
                .contours
                .items
                .iter()
                .map(|contour| measure(&contour.points))
                .collect(),
        };
    }
}

/// `measure_contour_points`.
fn measure(points: &[PointI]) -> ContourMeasurement {
    if points.is_empty() {
        return ContourMeasurement {
            bounds: RectI {
                x: 0,
                y: 0,
                width: 0,
                height: 0,
            },
            point_count: 0,
        };
    }
    let min_x = points.iter().map(|p| p.x).min().unwrap_or(0);
    let min_y = points.iter().map(|p| p.y).min().unwrap_or(0);
    let max_x = points.iter().map(|p| p.x).max().unwrap_or(0);
    let max_y = points.iter().map(|p| p.y).max().unwrap_or(0);
    ContourMeasurement {
        bounds: RectI {
            x: min_x,
            y: min_y,
            width: (max_x - min_x + 1) as u32,
            height: (max_y - min_y + 1) as u32,
        },
        point_count: points.len(),
    }
}

/// The records' point slices in rank order.
fn slices<'a>(records: &'a [Record], indices: &'a [u32]) -> impl Iterator<Item = &'a [u32]> {
    let mut at = 0;
    records.iter().map(move |r| {
        let s = &indices[at..at + r.len];
        at += r.len;
        s
    })
}

/// A pixel index as a point offset by `roi` (saturating, as the tracers add
/// `roi_offset`).
fn offset_points(indices: &[u32], width: usize, roi: PointI) -> Vec<PointI> {
    indices
        .iter()
        .map(|&i| PointI {
            x: ((i as usize % width) as i32).saturating_add(roi.x),
            y: ((i as usize / width) as i32).saturating_add(roi.y),
        })
        .collect()
}

/// Contours without hierarchy (the Suzuki-Abe external tracer, the raster
/// scan, the frame contour of an all-foreground mask).
fn assemble_plain(
    config: ContourFinderConfig,
    width: usize,
    records: &[Record],
    indices: &[u32],
) -> ContourFinderOutput {
    let items: Vec<Contour> = slices(records, indices)
        .map(|s| Contour {
            points: offset_points(s, width, config.roi_offset),
        })
        .collect();
    ContourFinderOutput {
        hierarchy: vec![ContourHierarchyEntry::default(); items.len()],
        contours: Contours { items },
        measurements: ContourMeasurements::default(),
    }
}

/// `trace_all_foreground_frame_contour`: the frame border the kernel walked,
/// there and back on a one-row or one-column CCOMP frame, only its turns
/// under ChainApproxSimple, and gated on a CCOMP external-only call.
fn assemble_frame(
    config: ContourFinderConfig,
    width: usize,
    height: usize,
    records: &[Record],
    indices: &[u32],
) -> ContourFinderOutput {
    let ccomp = config.algorithm == ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing;
    let mut output = assemble_plain(config, width, records, indices);
    for contour in &mut output.contours.items {
        let points = &mut contour.points;
        if ccomp && (width == 1) != (height == 1) {
            for index in (1..points.len() - 1).rev() {
                points.push(points[index]);
            }
        }
        if config.approximation == ContourApproximationMode::ChainApproxSimple {
            let mut kept: Vec<PointI> = Vec::with_capacity(points.len());
            let mut emitted = None;
            for (index, &point) in points.iter().enumerate() {
                let step = index.checked_sub(1).map(|previous| {
                    let p = points[previous];
                    ((point.x - p.x).signum(), (point.y - p.y).signum())
                });
                if kept.len() >= 2 && step.is_some() && emitted == step {
                    *kept.last_mut().unwrap() = point;
                    continue;
                }
                if !kept.is_empty() {
                    emitted = step;
                }
                kept.push(point);
            }
            *points = kept;
        }
    }
    if ccomp
        && config.external_only
        && let Some(gate) = config.output_filter
    {
        output
            .contours
            .items
            .retain(|contour| gate.accepts(measure(&contour.points)));
        output.hierarchy.truncate(output.contours.items.len());
    }
    output
}

/// `first_child` and `next_sibling` as the CPU links them: each new child
/// goes first in its parent's list.
fn push_child(hierarchy: &mut Vec<ContourHierarchyEntry>, parent: Option<usize>, is_hole: bool) {
    let index = hierarchy.len();
    let next_sibling = parent.and_then(|p| hierarchy[p].first_child);
    hierarchy.push(ContourHierarchyEntry {
        parent,
        first_child: None,
        next_sibling,
        is_hole,
    });
    if let Some(p) = parent {
        hierarchy[p].first_child = Some(index);
    }
}

/// The component tracer and the run linker: outer contours keyed by their
/// component root, then holes keyed `n + region root` with their parent's
/// root in `a`.
fn assemble_with_holes(
    config: ContourFinderConfig,
    width: usize,
    n: usize,
    records: &[Record],
    indices: &[u32],
) -> ContourFinderOutput {
    let mut items = Vec::with_capacity(records.len());
    let mut hierarchy = Vec::with_capacity(records.len());
    let mut outer_by_root = std::collections::HashMap::new();
    for (record, s) in records.iter().zip(slices(records, indices)) {
        if record.key < n {
            outer_by_root.insert(record.key, items.len());
            hierarchy.push(ContourHierarchyEntry::default());
        } else {
            let parent = outer_by_root.get(&(record.a as usize)).copied();
            push_child(&mut hierarchy, parent, true);
        }
        items.push(Contour {
            points: offset_points(s, width, config.roi_offset),
        });
    }
    ContourFinderOutput {
        contours: Contours { items },
        hierarchy,
        measurements: ContourMeasurements::default(),
    }
}

/// Suzuki-Abe CCOMP: borders keyed `2 start + hole`; an outer border's
/// parent is the hole border of the background region left of its start
/// (`a`, 0 outside), a hole's the outer border of its component (`b`).
/// Points take the CPU's offsets: the foreground's bounding box is cropped
/// first, then the offset saturates onto the cropped coordinate. Only
/// external-only calls gate contours by the output filter.
fn assemble_ccomp(
    config: ContourFinderConfig,
    width: usize,
    records: &[Record],
    indices: &[u32],
) -> ContourFinderOutput {
    let roi = config.roi_offset;
    let left = indices
        .iter()
        .map(|&i| i as usize % width)
        .min()
        .unwrap_or(0);
    let top = indices
        .iter()
        .map(|&i| i as usize / width)
        .min()
        .unwrap_or(0);
    let off = PointI {
        x: roi.x.saturating_add(left as i32),
        y: roi.y.saturating_add(top as i32),
    };
    let gate = config.output_filter.filter(|_| config.external_only);
    let point = |i: u32| {
        let (x, y) = (i as usize % width - left, i as usize / width - top);
        PointI {
            x: (x as i32).saturating_add(off.x),
            y: (y as i32).saturating_add(off.y),
        }
    };
    let mut items = Vec::with_capacity(records.len());
    let mut hierarchy = Vec::with_capacity(records.len());
    let mut hole_by_region = std::collections::HashMap::new();
    let mut outer_by_root = std::collections::HashMap::new();
    for (record, s) in records.iter().zip(slices(records, indices)) {
        let is_hole = record.key % 2 == 1;
        let points: Vec<PointI> = s.iter().map(|&i| point(i)).collect();
        let kept = gate.is_none_or(|f| f.accepts(measure(&points)));
        if !kept {
            continue;
        }
        let index = items.len();
        if config.external_only {
            hierarchy.push(ContourHierarchyEntry::default());
        } else if is_hole {
            let parent = outer_by_root.get(&record.b).copied();
            push_child(&mut hierarchy, parent, true);
            if record.a != 0 {
                hole_by_region.insert(record.a, index);
            }
        } else {
            let parent = if record.a == 0 {
                None
            } else {
                hole_by_region.get(&record.a).copied()
            };
            push_child(&mut hierarchy, parent, false);
            outer_by_root.entry(record.b).or_insert(index);
        }
        items.push(Contour { points });
    }
    ContourFinderOutput {
        contours: Contours { items },
        hierarchy,
        measurements: ContourMeasurements::default(),
    }
}
