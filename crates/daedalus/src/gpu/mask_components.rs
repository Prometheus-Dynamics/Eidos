//! `mask.components` on the GPU (`shaders/mask_components.wgsl`):
//! [`eidos_mask::ConnectedComponents`]'s labels and component statistics,
//! the component filter, and the area cleanups built on them
//! ([`eidos_mask::RemoveSmallNoise`], [`eidos_mask::RemoveSmallHoles`]).
//!
//! The components are labelled by tile propagation and pointer jumping to a
//! fixed point (each component takes its raster-first pixel's index); a
//! prefix sum over the pixels gives every run its index and every
//! component its rank in raster order of its first pixel, which is the
//! CPU's numbering for every algorithm (run length, block 2x2 run length,
//! decision tree, flood fill). The runs, sorted by (rank, index), are summed
//! per component by doubling: area and box, one writer per word, no
//! atomics.
//!
//! Masks are tight (stride the width), nonzero bytes set. The outputs are
//! bounded: at most one component per pixel, and a mask of 2^28 pixels or
//! more is refused. The run-length ops refuse a side over 65535 as the CPU
//! does. `tests/backend_conformance.rs` holds every op to the CPU, label for
//! label; written, untested on board.

use eidos_mask::{Component, ComponentFilterConfig, ConnectedComponentsAlgorithm, Connectivity};

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = concat!(
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/mask_components.wgsl")
);

const SRC: usize = 0;
const LA: usize = 1;
const LB: usize = 2;
const LEVEL: usize = 3;
const SCAN: usize = 4;
const SUMS: usize = 5;
const RUNS: usize = 6;
const KEYS: usize = 7;
const VA: usize = 8;
const VB: usize = 9;
const COMPS: usize = 10;
const BOUNDS: usize = 11;
const KEPT: usize = 12;
const DST: usize = 13;
const STAGE: usize = 14;
const SLOTS: usize = 15;

const BOUNDS_BLOCKS: usize = 0;
const BOUNDS_TOTAL: usize = 1;
const CLASSIFY: usize = 2;
const PROPAGATE: usize = 3;
const JUMP: usize = 4;
const SCAN_BLOCKS: usize = 5;
const SCAN_SUMS: usize = 6;
const SCAN_ADD: usize = 7;
const EMIT_RUNS: usize = 8;
const SORT_INIT: usize = 9;
const SORT_STEP: usize = 10;
const REDUCE_INIT: usize = 11;
const REDUCE_STEP: usize = 12;
const WRITE_COMPS: usize = 13;
const LABEL_IMAGE: usize = 14;
const COMPACT: usize = 15;
const FILL: usize = 16;

const MODE_FOREGROUND: u32 = 0;
const MODE_HOLES: u32 = 1;
const MODE_NOISE: u32 = 2;

const SOURCE_PIXELS: u32 = 0;
const SOURCE_FILTER: u32 = 1;

/// Words per component (label, area, min x, min y, max x, max y).
const COMP_WORDS: usize = 6;
const PARAMS_LEN: u64 = 128;
/// Propagation tile side (the shader's `SIDE`).
const SIDE: usize = 16;
/// Propagation and jump steps per submission.
const STEPS: usize = 8;
/// The largest mask (exclusive) the kernels label: pixel indices and the
/// label NONE stay 32-bit, and every buffer within a binding.
pub const GPU_COMPONENTS_MAX_PIXELS: usize = 1 << 28;
/// The run-length CPU ops' largest side (16-bit run coordinates).
const RUN_LENGTH_MAX_SIDE: usize = u16::MAX as usize;

/// The uniform block (the shader's `Params`).
#[derive(Clone, Copy, Default)]
struct Params {
    size: [u32; 4],
    args: [u32; 4],
    prop: [u32; 4],
    scan: [u32; 4],
    sort: [u32; 4],
    f0: [u32; 4],
    f1: [u32; 4],
    f2: [u32; 4],
}

impl Params {
    fn bytes(&self) -> Vec<u8> {
        [
            self.size, self.args, self.prop, self.scan, self.sort, self.f0, self.f1, self.f2,
        ]
        .iter()
        .flatten()
        .flat_map(|v| v.to_le_bytes())
        .collect()
    }
}

/// What a call reads back after the components.
enum Output {
    Stats,
    Labels,
    Filtered(ComponentFilterConfig),
    Cleanup,
}

/// What a call returns.
#[derive(Default)]
struct Outcome {
    components: Vec<Component>,
    labels: Vec<u32>,
    mask: Vec<u8>,
}

/// [`eidos_mask::ConnectedComponents`] and the area cleanups on the GPU,
/// with their buffers kept across calls.
pub struct GpuComponents {
    kernel: ComputeKernel,
}

fn new_kernel(gpu: &GpuDevice) -> Result<ComputeKernel, String> {
    ComputeKernel::new(
        gpu,
        "eidos.mask.components",
        SOURCE,
        &[
            ("bounds_blocks", &[SRC, BOUNDS]),
            ("bounds_total", &[BOUNDS]),
            ("classify", &[SRC, LA, BOUNDS]),
            ("propagate_tile", &[LA, LB, LEVEL]),
            ("jump", &[LA, LB]),
            ("scan_blocks", &[LA, SCAN, SUMS, COMPS]),
            ("scan_sums", &[SUMS]),
            ("scan_add", &[SCAN, SUMS]),
            ("emit_runs", &[LA, SCAN, RUNS]),
            ("sort_init", &[RUNS, KEYS]),
            ("sort_step", &[KEYS]),
            ("reduce_init", &[RUNS, KEYS, VA]),
            ("reduce_step", &[KEYS, VA, VB]),
            ("write_comps", &[RUNS, KEYS, VA, VB, COMPS]),
            ("label_image", &[LA, LB, SCAN]),
            ("compact", &[SCAN, COMPS, KEPT]),
            ("fill", &[SRC, LA, SCAN, COMPS, BOUNDS, DST]),
        ],
        PARAMS_LEN,
        SLOTS,
    )
}

fn connectivity_code(connectivity: Connectivity) -> u32 {
    match connectivity {
        Connectivity::Four => 4,
        Connectivity::Eight => 8,
    }
}

/// The filter's bounds and the bits of the ones it has
/// (`component_stats_match_filter`).
fn filter_words(filter: ComponentFilterConfig) -> ([u32; 4], [u32; 4], [u32; 4]) {
    let bounds = [
        filter.min_area,
        filter.max_area,
        filter.min_width,
        filter.max_width,
        filter.min_height,
        filter.max_height,
        filter.min_extent_percent,
        filter.max_extent_percent,
        filter.min_aspect_x100,
        filter.max_aspect_x100,
    ];
    let present = bounds
        .iter()
        .enumerate()
        .filter(|(_, b)| b.is_some())
        .fold(0u32, |bits, (i, _)| bits | (1 << i));
    let v = |i: usize| bounds[i].unwrap_or(0);
    (
        [v(0), v(1), v(2), v(3)],
        [v(4), v(5), v(6), v(7)],
        [v(8), v(9), present, 0],
    )
}

fn components_of(words: &[u32]) -> Vec<Component> {
    words
        .as_chunks::<COMP_WORDS>()
        .0
        .iter()
        .map(|&[label, area, min_x, min_y, max_x, max_y]| Component {
            label,
            area,
            min_x,
            min_y,
            max_x,
            max_y,
        })
        .collect()
}

impl GpuComponents {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: new_kernel(gpu)?,
        })
    }

    /// `ConnectedComponents::release_retained_workspace`: drops every buffer
    /// the calls grew.
    pub fn release_retained_workspace(&mut self, gpu: &GpuDevice) -> Result<(), String> {
        self.kernel = new_kernel(gpu)?;
        Ok(())
    }

    /// `ConnectedComponents::apply` with `algorithm` on the `width` x
    /// `height` mask `mask`: the label image (`labels()`) and the
    /// components. Every algorithm labels alike; only the decision tree
    /// takes a side over 65535.
    pub fn label(
        &mut self,
        gpu: &GpuDevice,
        algorithm: ConnectedComponentsAlgorithm,
        connectivity: Connectivity,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<(Vec<u32>, Vec<Component>), String> {
        if algorithm != ConnectedComponentsAlgorithm::BlockDecisionTree {
            check_run_length(width, height)?;
        }
        let out = self.run(
            gpu,
            MODE_FOREGROUND,
            connectivity,
            0,
            Output::Labels,
            width,
            height,
            mask,
        )?;
        Ok((out.labels, out.components))
    }

    /// `ConnectedComponents::apply_without_label_image` (run length or
    /// block 2x2 run length): the components.
    pub fn stats(
        &mut self,
        gpu: &GpuDevice,
        connectivity: Connectivity,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<Component>, String> {
        check_run_length(width, height)?;
        let out = self.run(
            gpu,
            MODE_FOREGROUND,
            connectivity,
            0,
            Output::Stats,
            width,
            height,
            mask,
        )?;
        Ok(out.components)
    }

    /// `ConnectedComponents::apply_without_label_image_with_component_filter`
    /// (run length): the components `filter` keeps, in order, labelled from
    /// 1.
    pub fn stats_filtered(
        &mut self,
        gpu: &GpuDevice,
        connectivity: Connectivity,
        filter: ComponentFilterConfig,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<Component>, String> {
        check_run_length(width, height)?;
        let out = self.run(
            gpu,
            MODE_FOREGROUND,
            connectivity,
            0,
            Output::Filtered(filter),
            width,
            height,
            mask,
        )?;
        Ok(out.components)
    }

    /// `RemoveSmallNoise`: the 4-connected foreground components of at most
    /// `max_area` pixels cleared.
    pub fn remove_small_noise(
        &mut self,
        gpu: &GpuDevice,
        max_area: u32,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_run_length(width, height)?;
        let out = self.run(
            gpu,
            MODE_NOISE,
            Connectivity::Four,
            max_area,
            Output::Cleanup,
            width,
            height,
            mask,
        )?;
        Ok(out.mask)
    }

    /// `RemoveSmallHoles`: inside the box of the nonzero bytes, the
    /// 4-connected zero components of at most `max_area` pixels that touch
    /// no side of the box set to 255.
    pub fn remove_small_holes(
        &mut self,
        gpu: &GpuDevice,
        max_area: u32,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        let out = self.run(
            gpu,
            MODE_HOLES,
            Connectivity::Four,
            max_area,
            Output::Cleanup,
            width,
            height,
            mask,
        )?;
        Ok(out.mask)
    }

    #[allow(clippy::too_many_arguments)]
    fn run(
        &mut self,
        gpu: &GpuDevice,
        mode: u32,
        connectivity: Connectivity,
        max_area: u32,
        output: Output,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Outcome, String> {
        let n = width
            .checked_mul(height)
            .ok_or("components: mask size overflowed")?;
        if n == 0 {
            return Err("components: the mask is empty".into());
        }
        if mask.len() != n {
            return Err(format!(
                "components: mask holds {} bytes, not {width} x {height}",
                mask.len()
            ));
        }
        if n >= GPU_COMPONENTS_MAX_PIXELS {
            return Err("components: mask of 2^28 pixels or more".into());
        }
        let blocks = n.div_ceil(256);
        let tiles = width.div_ceil(SIDE) * height.div_ceil(SIDE);
        let words = n.div_ceil(4);
        let mut base = Params {
            size: [width as u32, height as u32, n as u32, mode],
            args: [connectivity_code(connectivity), max_area, 0, 0],
            prop: [0, 0, blocks as u32, 0],
            scan: [blocks as u32, n as u32, SOURCE_PIXELS, 0],
            ..Params::default()
        };
        if let Output::Filtered(filter) = output {
            (base.f0, base.f1, base.f2) = filter_words(filter);
        }

        let k = &mut self.kernel;
        k.write(gpu, SRC, mask)?;
        k.reserve(gpu, LA, 4 * n as u64)?;
        k.reserve(gpu, LB, 4 * n as u64)?;
        k.reserve(gpu, LEVEL, (4 * STEPS * tiles) as u64)?;
        k.reserve(gpu, SCAN, 8 * n as u64)?;
        k.reserve(gpu, SUMS, 8 * (blocks as u64 + 1))?;
        k.reserve(gpu, BOUNDS, 16 * (blocks as u64 + 1))?;
        k.reserve(gpu, COMPS, 4 * COMP_WORDS as u64)?;

        // Labels, to a fixed point.
        let mut batch = Batch::default();
        if mode == MODE_HOLES {
            batch.push(&base, BOUNDS_BLOCKS, blocks as u32);
            batch.push(&base, BOUNDS_TOTAL, 1);
        }
        batch.push(&base, CLASSIFY, groups(n, 64));
        loop {
            for step in 0..STEPS {
                let mut params = base;
                params.prop[0] = (step * tiles) as u32;
                batch.push(&params, PROPAGATE, tiles as u32);
                batch.push(&base, JUMP, groups(n, 64));
            }
            let read = batch.run(k, gpu, &[(LEVEL, 4 * STEPS * tiles)])?;
            // The last step changed nothing: every component holds one label.
            if bytes_u32(&read[0])
                .skip((STEPS - 1) * tiles)
                .all(|f| f == 0)
            {
                break;
            }
        }

        // Run indices and component ranks, and their totals.
        let read = k.run(
            gpu,
            &base.bytes(),
            &[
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
                    groups: groups(n, 256),
                },
            ],
            &[(SUMS, 8 * (blocks + 1))],
        )?;
        let totals: Vec<u32> = bytes_u32(&read[0]).skip(2 * blocks).collect();
        let (runs, count) = (totals[0] as usize, totals[1] as usize);
        if runs == 0 {
            return Ok(Outcome {
                components: Vec::new(),
                labels: if matches!(output, Output::Labels) {
                    vec![0; n]
                } else {
                    Vec::new()
                },
                mask: mask.to_vec(),
            });
        }
        if count == 0 || count > runs || runs > n {
            return Err("components: run and component counts disagree".into());
        }

        // Runs sorted by component, summed per component.
        let sorted = runs.next_power_of_two();
        k.reserve(gpu, RUNS, 16 * runs as u64)?;
        k.reserve(gpu, KEYS, 8 * sorted as u64)?;
        k.reserve(gpu, VA, 16 * runs as u64)?;
        k.reserve(gpu, VB, 16 * runs as u64)?;
        k.reserve(gpu, COMPS, (4 * COMP_WORDS * count) as u64)?;
        base.args[2] = runs as u32;
        base.args[3] = count as u32;
        base.sort[2] = sorted as u32;
        batch.push(&base, EMIT_RUNS, groups(n, 64));
        batch.push(&base, SORT_INIT, groups(sorted, 64));
        let mut size = 2;
        while size <= sorted {
            let mut j = size / 2;
            while j > 0 {
                let mut params = base;
                params.sort[0] = size as u32;
                params.sort[1] = j as u32;
                batch.push(&params, SORT_STEP, groups(sorted, 64));
                j /= 2;
            }
            size *= 2;
        }
        batch.push(&base, REDUCE_INIT, groups(runs, 64));
        let mut direction = 0u32;
        let mut d = 1;
        while d < runs {
            let mut params = base;
            params.sort[1] = d as u32;
            params.sort[3] = direction;
            batch.push(&params, REDUCE_STEP, groups(runs, 64));
            direction ^= 1;
            d *= 2;
        }
        let mut last = base;
        last.sort[3] = direction;
        batch.push(&last, WRITE_COMPS, groups(runs, 64));

        let mut reads = Vec::new();
        match output {
            Output::Stats => reads.push((COMPS, 4 * COMP_WORDS * count)),
            Output::Labels => {
                batch.push(&base, LABEL_IMAGE, groups(n, 64));
                reads.push((COMPS, 4 * COMP_WORDS * count));
                reads.push((LB, 4 * n));
            }
            Output::Filtered(_) => {
                k.reserve(gpu, KEPT, (4 * COMP_WORDS * count) as u64)?;
                let comp_blocks = count.div_ceil(256);
                let mut params = base;
                params.scan = [comp_blocks as u32, count as u32, SOURCE_FILTER, 0];
                batch.push(&params, SCAN_BLOCKS, comp_blocks as u32);
                batch.push(&params, SCAN_SUMS, 1);
                batch.push(&params, SCAN_ADD, groups(count, 256));
                batch.push(&params, COMPACT, groups(count, 64));
                reads.push((KEPT, 4 * COMP_WORDS * count));
                reads.push((SUMS, 8 * (comp_blocks + 1)));
            }
            Output::Cleanup => {
                k.reserve(gpu, DST, 4 * words as u64)?;
                batch.push(&base, FILL, groups(words, 64));
                reads.push((DST, 4 * words));
            }
        }
        let read = batch.run(k, gpu, &reads)?;
        let words_of = |i: usize| bytes_u32(&read[i]).collect::<Vec<u32>>();
        Ok(match output {
            Output::Stats => Outcome {
                components: components_of(&words_of(0)),
                ..Outcome::default()
            },
            Output::Labels => Outcome {
                components: components_of(&words_of(0)),
                labels: words_of(1),
                ..Outcome::default()
            },
            Output::Filtered(_) => {
                let kept = words_of(1)[2 * count.div_ceil(256)] as usize;
                let mut components = components_of(&words_of(0));
                components.truncate(kept);
                Outcome {
                    components,
                    ..Outcome::default()
                }
            }
            Output::Cleanup => {
                let mut mask = read[0].clone();
                mask.truncate(n);
                Outcome {
                    mask,
                    ..Outcome::default()
                }
            }
        })
    }
}

/// Dispatches with a uniform block each, run in one submission.
#[derive(Default)]
struct Batch {
    blocks: Vec<Vec<u8>>,
    dispatches: Vec<Dispatch>,
}

impl Batch {
    fn push(&mut self, params: &Params, entry: usize, groups: u32) {
        self.blocks.push(params.bytes());
        self.dispatches.push(Dispatch { entry, groups });
    }

    /// Runs and empties the batch, reading back `reads`.
    fn run(
        &mut self,
        kernel: &mut ComputeKernel,
        gpu: &GpuDevice,
        reads: &[(usize, usize)],
    ) -> Result<Vec<Vec<u8>>, String> {
        let read = kernel.run_blocks(gpu, STAGE, &self.blocks, &self.dispatches, reads);
        self.blocks.clear();
        self.dispatches.clear();
        read
    }
}

/// The run-length CPU ops' refusal: a side over 65535 (16-bit runs).
fn check_run_length(width: usize, height: usize) -> Result<(), String> {
    if width > RUN_LENGTH_MAX_SIDE || height > RUN_LENGTH_MAX_SIDE {
        return Err("components: a side over 65535 (16-bit run coordinates)".into());
    }
    Ok(())
}
