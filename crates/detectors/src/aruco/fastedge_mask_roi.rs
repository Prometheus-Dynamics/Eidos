use std::cmp::min;
use std::env;
use std::fs;
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Instant;

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u64) -> i32;
    fn mlockall(flags: i32) -> i32;
}

const MASK_TILE: usize = 32;
const TREE_TILE: usize = 8;

const CHEAP_TREE_FEATURE: [i16; 61] = [
    4, 4, 2, 4, 2, -2, -2, -2, 4, 1, -2, -2, 2, -2, -2, 2, 1, 2, -2, -2, 2, -2, -2, 1, 2, -2, -2,
    3, -2, -2, 4, 0, 2, 1, -2, -2, 3, -2, -2, 2, 0, -2, -2, 1, -2, -2, 2, 1, 2, -2, -2, 0, -2, -2,
    0, 4, -2, -2, 1, -2, -2,
];
const CHEAP_TREE_THRESHOLD: [f32; 61] = [
    6.5, 1.5, 3.92969, 0.5, 1.0, -2.0, -2.0, -2.0, 0.5, 11.5, -2.0, -2.0, 20.0391, -2.0, -2.0,
    17.9922, 1.5, 3.0, -2.0, -2.0, 15.9922, -2.0, -2.0, 63.5, 21.9922, -2.0, -2.0, 0.5, -2.0, -2.0,
    10.5, 2.5, 27.9922, 7.5, -2.0, -2.0, 0.5, -2.0, -2.0, 23.9922, 63.5, -2.0, -2.0, 20.5, -2.0,
    -2.0, 144.07, 74.5, 74.0078, -2.0, -2.0, 7.5, -2.0, -2.0, 38.5, 15.5, -2.0, -2.0, 74.5, -2.0,
    -2.0,
];
const CHEAP_TREE_THRESHOLD_INT: [i32; 61] = [
    6, 1, 251, 0, 64, -2, -2, -2, 0, 11, -2, -2, 1282, -2, -2, 1151, 1, 192, -2, -2, 1023, -2, -2,
    63, 1407, -2, -2, 0, -2, -2, 10, 2, 1791, 7, -2, -2, 0, -2, -2, 1535, 63, -2, -2, 20, -2, -2,
    9220, 74, 4736, -2, -2, 7, -2, -2, 38, 15, -2, -2, 74, -2, -2,
];
const CHEAP_TREE_LEFT: [i16; 61] = [
    1, 2, 3, 4, 5, -1, -1, -1, 9, 10, -1, -1, 13, -1, -1, 16, 17, 18, -1, -1, 21, -1, -1, 24, 25,
    -1, -1, 28, -1, -1, 31, 32, 33, 34, -1, -1, 37, -1, -1, 40, 41, -1, -1, 44, -1, -1, 47, 48, 49,
    -1, -1, 52, -1, -1, 55, 56, -1, -1, 59, -1, -1,
];
const CHEAP_TREE_RIGHT: [i16; 61] = [
    30, 15, 8, 7, 6, -1, -1, -1, 12, 11, -1, -1, 14, -1, -1, 23, 20, 19, -1, -1, 22, -1, -1, 27,
    26, -1, -1, 29, -1, -1, 46, 39, 36, 35, -1, -1, 38, -1, -1, 43, 42, -1, -1, 45, -1, -1, 54, 51,
    50, -1, -1, 53, -1, -1, 58, 57, -1, -1, 60, -1, -1,
];
const CHEAP_TREE_PROB_POS: [f32; 61] = [
    0.60219, 0.115795, 0.0345979, 0.296835, 0.258856, 0.0, 0.27045, 0.911765, 0.0258581, 0.0191767,
    0.0172185, 0.0749097, 0.115533, 0.427673, 0.0685839, 0.277454, 0.749604, 0.605485, 0.934638,
    0.267322, 0.852701, 0.89165, 0.667823, 0.210086, 0.179703, 0.428139, 0.167027, 0.679752,
    0.0283286, 0.731001, 0.826969, 0.622224, 0.442572, 0.677347, 0.568852, 0.807453, 0.391095,
    0.673768, 0.338309, 0.797223, 0.911008, 0.938935, 0.834887, 0.761552, 0.355042, 0.812026,
    0.877015, 0.884739, 0.870173, 0.883689, 0.820054, 0.931158, 0.813953, 0.933111, 0.777216,
    0.810815, 0.776898, 0.886564, 0.58691, 0.447861, 0.783989,
];

#[derive(Clone)]
struct Frame {
    label: String,
    group: String,
    width: usize,
    height: usize,
    gray: Arc<[u8]>,
}

struct ShiftedGridResult {
    backgrounds: Vec<u32>,
    ranges: Vec<u8>,
    mins: Vec<u8>,
}

struct CountRowsResult {
    tree_y_start: usize,
    counts: Vec<u8>,
    mask_pixels: usize,
    mask_y_start: usize,
    mask_rows: Vec<u8>,
}

#[derive(Default)]
struct Scratch {
    tile_means: Vec<u32>,
    tile_backgrounds: Vec<u32>,
    tile_ranges: Vec<u8>,
    tile_mins: Vec<u8>,
    shifted_means: Vec<u32>,
    shifted_backgrounds: Vec<u32>,
    shifted_ranges: Vec<u8>,
    shifted_mins: Vec<u8>,
    cell_sums: Vec<u32>,
    cell_mins: Vec<u8>,
    cell_maxs: Vec<u8>,
    mask: Vec<u8>,
    mask_ready: bool,
    mask_cc_runs_ready: bool,
    mask_cc_labels_ready: bool,
    mask_cc_run_labels_rooted: bool,
    mask_cc_bounds_ready: bool,
    trace_current_geom_ready: bool,
    trace_current_chains_ready: bool,
    trace_current_extrema_ready: bool,
    mask_pixels_cached: usize,
    mask_profile_cell_us: f64,
    mask_profile_grid_us: f64,
    mask_profile_emit_us: f64,
    tree_count: Vec<u8>,
    tree_mean: Vec<f32>,
    tree_range: Vec<f32>,
    tree_n3: Vec<f32>,
    tree_n5: Vec<f32>,
    tree_sum8: Vec<u16>,
    tree_range8: Vec<u8>,
    tree_n3_u8: Vec<u8>,
    tree_n5_u8: Vec<u8>,
    tree_col3: Vec<u8>,
    tree_col5: Vec<u8>,
    tree_stats_ready: Vec<u8>,
    tree_active: Vec<u8>,
    tree_seed: Vec<u8>,
    tree_tmp: Vec<u8>,
    direct_active_indices: Vec<usize>,
    direct_active_indices_b: Vec<usize>,
    direct_active_cells: Vec<DirectActiveCell>,
    direct_active_cells_b: Vec<DirectActiveCell>,
    direct_active_cells_c: Vec<DirectActiveCell>,
    direct_active_cells_d: Vec<DirectActiveCell>,
    direct_cached_masks: Vec<u16>,
    direct_cached_masks_b: Vec<u16>,
    direct_cached_masks_c: Vec<u16>,
    direct_cached_masks_d: Vec<u16>,
    morph_a: Vec<u8>,
    morph_b: Vec<u8>,
    split_active: Vec<u8>,
    split_seen: Vec<u8>,
    split_stack: Vec<usize>,
    cc_parent: Vec<usize>,
    cc_runs: Vec<CcRun>,
    cc_prev_runs: Vec<CcRowRun>,
    cc_curr_runs: Vec<CcRowRun>,
    cc_row_offsets: Vec<usize>,
    trace_runs: Vec<CcRun>,
    trace_binary_runs: Vec<TraceRun>,
    trace_row_offsets: Vec<usize>,
    direct_band_c_runs: Vec<CcRun>,
    direct_band_c_parent: Vec<usize>,
    direct_band_c_prev_runs: Vec<CcRowRun>,
    direct_band_c_curr_runs: Vec<CcRowRun>,
    direct_band_c_row_offsets: Vec<usize>,
    direct_band_d_runs: Vec<CcRun>,
    direct_band_d_parent: Vec<usize>,
    direct_band_d_prev_runs: Vec<CcRowRun>,
    direct_band_d_curr_runs: Vec<CcRowRun>,
    direct_band_d_row_offsets: Vec<usize>,
    cc_fg_runs: Vec<CcRun>,
    cc_fg_prev_runs: Vec<CcRowRun>,
    cc_fg_curr_runs: Vec<CcRowRun>,
    cc_x0: Vec<usize>,
    cc_y0: Vec<usize>,
    cc_x1: Vec<usize>,
    cc_y1: Vec<usize>,
    cc_pixels: Vec<usize>,
    cc_max_count: Vec<u8>,
    trace_min_sum: Vec<i32>,
    trace_max_sum: Vec<i32>,
    trace_min_diff: Vec<i32>,
    trace_max_diff: Vec<i32>,
    trace_min_sum_point: Vec<PointI>,
    trace_max_sum_point: Vec<PointI>,
    trace_min_diff_point: Vec<PointI>,
    trace_max_diff_point: Vec<PointI>,
    trace_points_seen: Vec<usize>,
    trace_touched_roots: Vec<usize>,
    trace_candidate_roots: Vec<usize>,
    trace_root_run_heads: Vec<usize>,
    trace_root_run_tails: Vec<usize>,
    trace_root_run_next: Vec<usize>,
    trace_hull_run_heads: Vec<usize>,
    trace_hull_run_tails: Vec<usize>,
    trace_hull_run_next: Vec<usize>,
    trace_hull_span_counts: Vec<usize>,
    trace_support_bits: Vec<u8>,
    trace_hull_row_spans: Vec<HullRowSpan>,
    trace_fused_runs: Vec<FusedRun>,
    seed_parent: Vec<usize>,
    seed_runs: Vec<CcRun>,
    seed_x0: Vec<usize>,
    seed_y0: Vec<usize>,
    seed_x1: Vec<usize>,
    seed_y1: Vec<usize>,
    seed_pixels: Vec<usize>,
    roi_boxes: Vec<RoiBox>,
    seed_boxes: Vec<RoiBox>,
    seed_seen_indices: Vec<usize>,
    seed_start_indices: Vec<usize>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct RoiBox {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

#[derive(Clone, Copy, Debug)]
struct CcRowRun {
    x0: usize,
    x1: usize,
    label: usize,
}

#[derive(Clone, Copy, Debug)]
struct CcRun {
    y: usize,
    x0: usize,
    x1: usize,
    label: usize,
}

#[derive(Clone, Copy, Debug)]
struct DirectActiveCell {
    index: u16,
    x0: u16,
    x1: u16,
    cutoff: u8,
    full_cell: bool,
    group_len: u8,
}

#[derive(Clone, Copy, Debug)]
struct HullRowSpan {
    y: usize,
    min_x: i32,
    max_x: i32,
}

#[derive(Clone, Copy, Debug)]
struct FusedRun {
    y: u16,
    x0: u16,
    x1: u16,
    label: u32,
}

#[derive(Clone, Copy, Debug)]
struct TraceRun {
    y: u32,
    x0: u32,
    x1: u32,
}

#[derive(Clone, Copy, Debug)]
struct Gap16Parts {
    roi_count: usize,
    counts_us: f64,
    pixel_us: f64,
    split_us: f64,
    post_us: f64,
}

#[derive(Clone, Copy, Debug)]
struct CountGridParts {
    roi_count: usize,
    counts_us: f64,
    split_us: f64,
    post_us: f64,
}

#[derive(Clone, Copy, Debug)]
struct RawCcParts {
    roi_count: usize,
    cc_us: f64,
}

enum GridWorkerJob {
    Shifted {
        gray: Arc<[u8]>,
        width: usize,
        height: usize,
        reply: mpsc::SyncSender<ShiftedGridResult>,
    },
    CountRows {
        gray: Arc<[u8]>,
        width: usize,
        height: usize,
        y_start: usize,
        y_end: usize,
        band_mod: usize,
        band_stride: usize,
        tile_backgrounds: Arc<[u32]>,
        tile_ranges: Arc<[u8]>,
        tile_mins: Arc<[u8]>,
        shifted_backgrounds: Arc<[u32]>,
        shifted_ranges: Arc<[u8]>,
        shifted_mins: Arc<[u8]>,
        emit_mask: bool,
        reply: mpsc::SyncSender<CountRowsResult>,
    },
    Stop,
}

struct GridWorker {
    sender: mpsc::SyncSender<GridWorkerJob>,
    handle: Option<thread::JoinHandle<()>>,
}

impl GridWorker {
    fn new() -> Self {
        let (sender, receiver) = mpsc::sync_channel::<GridWorkerJob>(1);
        let handle = thread::spawn(move || {
            if let Ok(cpu_text) = env::var("GRID_WORKER_CPU") {
                if let Ok(cpu) = cpu_text.parse::<usize>() {
                    if let Err(err) = pin_to_cpu(cpu) {
                        eprintln!("grid_worker_pin_cpu_failed={err}");
                    }
                }
            }
            let mut scratch = Scratch::default();
            while let Ok(job) = receiver.recv() {
                match job {
                    GridWorkerJob::Shifted {
                        gray,
                        width,
                        height,
                        reply,
                    } => {
                        let result = build_shifted_grid(&gray, width, height, &mut scratch);
                        let _ = reply.send(result);
                    }
                    GridWorkerJob::CountRows {
                        gray,
                        width,
                        height,
                        y_start,
                        y_end,
                        band_mod,
                        band_stride,
                        tile_backgrounds,
                        tile_ranges,
                        tile_mins,
                        shifted_backgrounds,
                        shifted_ranges,
                        shifted_mins,
                        emit_mask,
                        reply,
                    } => {
                        let tree_cols = width / TREE_TILE;
                        let result = if band_stride > 1 {
                            let tree_rows = height / TREE_TILE;
                            let len = tree_cols * tree_rows;
                            scratch.tree_count.resize(len, 0);
                            scratch.tree_count[..len].fill(0);
                            let mask_pixels = count_fastedge_bands_from_grids(
                                &gray,
                                width,
                                height,
                                band_mod,
                                band_stride,
                                &tile_backgrounds,
                                &tile_ranges,
                                &tile_mins,
                                &shifted_backgrounds,
                                &shifted_ranges,
                                &shifted_mins,
                                &mut scratch.tree_count[..len],
                            );
                            CountRowsResult {
                                tree_y_start: 0,
                                counts: scratch.tree_count[..len].to_vec(),
                                mask_pixels,
                                mask_y_start: 0,
                                mask_rows: Vec::new(),
                            }
                        } else {
                            let tree_y_start = y_start / TREE_TILE;
                            let tree_y_end = y_end.div_ceil(TREE_TILE);
                            let len = tree_cols * tree_y_end.saturating_sub(tree_y_start);
                            scratch.tree_count.resize(len, 0);
                            scratch.tree_count[..len].fill(0);
                            let mut mask_rows = Vec::new();
                            let mask_pixels = if emit_mask {
                                mask_rows.resize(y_end.saturating_sub(y_start) * width, 0);
                                count_fastedge_rows_from_grids_emit_mask(
                                    &gray,
                                    width,
                                    height,
                                    y_start,
                                    y_end,
                                    &tile_backgrounds,
                                    &tile_ranges,
                                    &tile_mins,
                                    &shifted_backgrounds,
                                    &shifted_ranges,
                                    &shifted_mins,
                                    &mut scratch.tree_count[..len],
                                    tree_y_start,
                                    &mut mask_rows,
                                    y_start,
                                )
                            } else {
                                count_fastedge_rows_from_grids(
                                    &gray,
                                    width,
                                    height,
                                    y_start,
                                    y_end,
                                    &tile_backgrounds,
                                    &tile_ranges,
                                    &tile_mins,
                                    &shifted_backgrounds,
                                    &shifted_ranges,
                                    &shifted_mins,
                                    &mut scratch.tree_count[..len],
                                    tree_y_start,
                                )
                            };
                            CountRowsResult {
                                tree_y_start,
                                counts: scratch.tree_count[..len].to_vec(),
                                mask_pixels,
                                mask_y_start: y_start,
                                mask_rows,
                            }
                        };
                        let _ = reply.send(result);
                    }
                    GridWorkerJob::Stop => break,
                }
            }
        });
        Self {
            sender,
            handle: Some(handle),
        }
    }

    fn start_shifted(&self, frame: &Frame) -> mpsc::Receiver<ShiftedGridResult> {
        let (reply, receiver) = mpsc::sync_channel(0);
        self.sender
            .send(GridWorkerJob::Shifted {
                gray: Arc::clone(&frame.gray),
                width: frame.width,
                height: frame.height,
                reply,
            })
            .expect("grid worker stopped");
        receiver
    }

    fn start_count_rows(
        &self,
        frame: &Frame,
        y_start: usize,
        y_end: usize,
        tile_backgrounds: Arc<[u32]>,
        tile_ranges: Arc<[u8]>,
        tile_mins: Arc<[u8]>,
        shifted_backgrounds: Arc<[u32]>,
        shifted_ranges: Arc<[u8]>,
        shifted_mins: Arc<[u8]>,
    ) -> mpsc::Receiver<CountRowsResult> {
        let (reply, receiver) = mpsc::sync_channel(0);
        self.sender
            .send(GridWorkerJob::CountRows {
                gray: Arc::clone(&frame.gray),
                width: frame.width,
                height: frame.height,
                y_start,
                y_end,
                band_mod: 0,
                band_stride: 1,
                tile_backgrounds,
                tile_ranges,
                tile_mins,
                shifted_backgrounds,
                shifted_ranges,
                shifted_mins,
                emit_mask: false,
                reply,
            })
            .expect("grid worker stopped");
        receiver
    }

    #[allow(clippy::too_many_arguments)]
    fn start_count_rows_emit_mask(
        &self,
        frame: &Frame,
        y_start: usize,
        y_end: usize,
        tile_backgrounds: Arc<[u32]>,
        tile_ranges: Arc<[u8]>,
        tile_mins: Arc<[u8]>,
        shifted_backgrounds: Arc<[u32]>,
        shifted_ranges: Arc<[u8]>,
        shifted_mins: Arc<[u8]>,
    ) -> mpsc::Receiver<CountRowsResult> {
        let (reply, receiver) = mpsc::sync_channel(0);
        self.sender
            .send(GridWorkerJob::CountRows {
                gray: Arc::clone(&frame.gray),
                width: frame.width,
                height: frame.height,
                y_start,
                y_end,
                band_mod: 0,
                band_stride: 1,
                tile_backgrounds,
                tile_ranges,
                tile_mins,
                shifted_backgrounds,
                shifted_ranges,
                shifted_mins,
                emit_mask: true,
                reply,
            })
            .expect("grid worker stopped");
        receiver
    }

    fn start_count_bands(
        &self,
        frame: &Frame,
        band_mod: usize,
        band_stride: usize,
        tile_backgrounds: Arc<[u32]>,
        tile_ranges: Arc<[u8]>,
        tile_mins: Arc<[u8]>,
        shifted_backgrounds: Arc<[u32]>,
        shifted_ranges: Arc<[u8]>,
        shifted_mins: Arc<[u8]>,
    ) -> mpsc::Receiver<CountRowsResult> {
        let (reply, receiver) = mpsc::sync_channel(0);
        self.sender
            .send(GridWorkerJob::CountRows {
                gray: Arc::clone(&frame.gray),
                width: frame.width,
                height: frame.height,
                y_start: 0,
                y_end: frame.height,
                band_mod,
                band_stride,
                tile_backgrounds,
                tile_ranges,
                tile_mins,
                shifted_backgrounds,
                shifted_ranges,
                shifted_mins,
                emit_mask: false,
                reply,
            })
            .expect("grid worker stopped");
        receiver
    }
}

impl Drop for GridWorker {
    fn drop(&mut self) {
        let _ = self.sender.send(GridWorkerJob::Stop);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

#[derive(Clone)]
struct FrameSamples {
    label: String,
    group: String,
    width: usize,
    height: usize,
    mask: Vec<f64>,
    roi: Vec<f64>,
    total: Vec<f64>,
    mask_pixels_sum: usize,
    roi_count_sum: usize,
}

#[derive(Clone)]
struct GapFrameSamples {
    label: String,
    group: String,
    width: usize,
    height: usize,
    mask: Vec<f64>,
    counts: Vec<f64>,
    pixel: Vec<f64>,
    split: Vec<f64>,
    post: Vec<f64>,
    total: Vec<f64>,
    mask_pixels_sum: usize,
    roi_count_sum: usize,
}

impl FrameSamples {
    fn new(frame: &Frame) -> Self {
        Self {
            label: frame.label.clone(),
            group: frame.group.clone(),
            width: frame.width,
            height: frame.height,
            mask: Vec::new(),
            roi: Vec::new(),
            total: Vec::new(),
            mask_pixels_sum: 0,
            roi_count_sum: 0,
        }
    }
}

impl GapFrameSamples {
    fn new(frame: &Frame) -> Self {
        Self {
            label: frame.label.clone(),
            group: frame.group.clone(),
            width: frame.width,
            height: frame.height,
            mask: Vec::new(),
            counts: Vec::new(),
            pixel: Vec::new(),
            split: Vec::new(),
            post: Vec::new(),
            total: Vec::new(),
            mask_pixels_sum: 0,
            roi_count_sum: 0,
        }
    }
}

fn percentile(mut values: Vec<f64>, p: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    let rank = (p * (values.len().saturating_sub(1)) as f64).ceil() as usize;
    values[rank.min(values.len() - 1)]
}

fn avg(values: &[f64]) -> f64 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

fn max_value(values: &[f64]) -> f64 {
    values.iter().copied().fold(0.0, f64::max)
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_tile_stats_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> (u32, u8, u8) {
    use std::arch::aarch64::*;

    if x1 - x0 == 32 {
        let mut sum_acc0 = vdupq_n_u16(0);
        let mut sum_acc1 = vdupq_n_u16(0);
        let mut min_acc0 = vdupq_n_u8(u8::MAX);
        let mut min_acc1 = vdupq_n_u8(u8::MAX);
        let mut max_acc0 = vdupq_n_u8(0);
        let mut max_acc1 = vdupq_n_u8(0);
        let mut y = y0;
        while y + 4 <= y1 {
            let base0 = src.as_ptr().add(y * stride + x0);
            let base1 = src.as_ptr().add((y + 1) * stride + x0);
            let base2 = src.as_ptr().add((y + 2) * stride + x0);
            let base3 = src.as_ptr().add((y + 3) * stride + x0);
            let v00 = vld1q_u8(base0);
            let v01 = vld1q_u8(base0.add(16));
            let v10 = vld1q_u8(base1);
            let v11 = vld1q_u8(base1.add(16));
            let v20 = vld1q_u8(base2);
            let v21 = vld1q_u8(base2.add(16));
            let v30 = vld1q_u8(base3);
            let v31 = vld1q_u8(base3.add(16));
            sum_acc0 = vpadalq_u8(sum_acc0, v00);
            sum_acc1 = vpadalq_u8(sum_acc1, v01);
            sum_acc0 = vpadalq_u8(sum_acc0, v10);
            sum_acc1 = vpadalq_u8(sum_acc1, v11);
            sum_acc0 = vpadalq_u8(sum_acc0, v20);
            sum_acc1 = vpadalq_u8(sum_acc1, v21);
            sum_acc0 = vpadalq_u8(sum_acc0, v30);
            sum_acc1 = vpadalq_u8(sum_acc1, v31);
            min_acc0 = vminq_u8(min_acc0, vminq_u8(vminq_u8(v00, v10), vminq_u8(v20, v30)));
            min_acc1 = vminq_u8(min_acc1, vminq_u8(vminq_u8(v01, v11), vminq_u8(v21, v31)));
            max_acc0 = vmaxq_u8(max_acc0, vmaxq_u8(vmaxq_u8(v00, v10), vmaxq_u8(v20, v30)));
            max_acc1 = vmaxq_u8(max_acc1, vmaxq_u8(vmaxq_u8(v01, v11), vmaxq_u8(v21, v31)));
            y += 4;
        }
        while y < y1 {
            let base = src.as_ptr().add(y * stride + x0);
            let v0 = vld1q_u8(base);
            let v1 = vld1q_u8(base.add(16));
            sum_acc0 = vpadalq_u8(sum_acc0, v0);
            sum_acc1 = vpadalq_u8(sum_acc1, v1);
            min_acc0 = vminq_u8(min_acc0, v0);
            min_acc1 = vminq_u8(min_acc1, v1);
            max_acc0 = vmaxq_u8(max_acc0, v0);
            max_acc1 = vmaxq_u8(max_acc1, v1);
            y += 1;
        }
        let sum = (vaddlvq_u16(sum_acc0) as u32).saturating_add(vaddlvq_u16(sum_acc1) as u32);
        let min_value = vminvq_u8(vminq_u8(min_acc0, min_acc1));
        let max_value = vmaxvq_u8(vmaxq_u8(max_acc0, max_acc1));
        return (sum, min_value, max_value);
    }

    if x1 - x0 == 16 {
        let mut sum_acc = vdupq_n_u16(0);
        let mut min_acc = vdupq_n_u8(u8::MAX);
        let mut max_acc = vdupq_n_u8(0);
        let mut y = y0;
        while y + 4 <= y1 {
            let base0 = src.as_ptr().add(y * stride + x0);
            let base1 = src.as_ptr().add((y + 1) * stride + x0);
            let base2 = src.as_ptr().add((y + 2) * stride + x0);
            let base3 = src.as_ptr().add((y + 3) * stride + x0);
            let v0 = vld1q_u8(base0);
            let v1 = vld1q_u8(base1);
            let v2 = vld1q_u8(base2);
            let v3 = vld1q_u8(base3);
            sum_acc = vpadalq_u8(sum_acc, v0);
            sum_acc = vpadalq_u8(sum_acc, v1);
            sum_acc = vpadalq_u8(sum_acc, v2);
            sum_acc = vpadalq_u8(sum_acc, v3);
            min_acc = vminq_u8(min_acc, vminq_u8(vminq_u8(v0, v1), vminq_u8(v2, v3)));
            max_acc = vmaxq_u8(max_acc, vmaxq_u8(vmaxq_u8(v0, v1), vmaxq_u8(v2, v3)));
            y += 4;
        }
        while y < y1 {
            let v = vld1q_u8(src.as_ptr().add(y * stride + x0));
            sum_acc = vpadalq_u8(sum_acc, v);
            min_acc = vminq_u8(min_acc, v);
            max_acc = vmaxq_u8(max_acc, v);
            y += 1;
        }
        let sum = vaddlvq_u16(sum_acc) as u32;
        let min_value = vminvq_u8(min_acc);
        let max_value = vmaxvq_u8(max_acc);
        return (sum, min_value, max_value);
    }

    let mut sum = 0u32;
    let mut min_value = u8::MAX;
    let mut max_value = 0u8;
    let mut x = x0;
    while x + 16 <= x1 {
        let mut sum_acc = vdupq_n_u16(0);
        let mut min_acc = vdupq_n_u8(u8::MAX);
        let mut max_acc = vdupq_n_u8(0);
        for y in y0..y1 {
            let v = vld1q_u8(src.as_ptr().add(y * stride + x));
            sum_acc = vpadalq_u8(sum_acc, v);
            min_acc = vminq_u8(min_acc, v);
            max_acc = vmaxq_u8(max_acc, v);
        }
        sum = sum.saturating_add(vaddlvq_u16(sum_acc) as u32);
        min_value = min_value.min(vminvq_u8(min_acc));
        max_value = max_value.max(vmaxvq_u8(max_acc));
        x += 16;
    }
    while x + 8 <= x1 {
        let mut sum_acc = vdup_n_u16(0);
        let mut min_acc = vdup_n_u8(u8::MAX);
        let mut max_acc = vdup_n_u8(0);
        for y in y0..y1 {
            let v = vld1_u8(src.as_ptr().add(y * stride + x));
            sum_acc = vpadal_u8(sum_acc, v);
            min_acc = vmin_u8(min_acc, v);
            max_acc = vmax_u8(max_acc, v);
        }
        sum = sum.saturating_add(vaddlv_u16(sum_acc) as u32);
        min_value = min_value.min(vminv_u8(min_acc));
        max_value = max_value.max(vmaxv_u8(max_acc));
        x += 8;
    }
    while x < x1 {
        for y in y0..y1 {
            let v = src[y * stride + x];
            sum = sum.saturating_add(v as u32);
            min_value = min_value.min(v);
            max_value = max_value.max(v);
        }
        x += 1;
    }
    (sum, min_value, max_value)
}

fn build_shifted_grid(
    gray: &[u8],
    width: usize,
    height: usize,
    scratch: &mut Scratch,
) -> ShiftedGridResult {
    const RADIUS: usize = 1;

    let shift = MASK_TILE / 2;
    let shifted_tw = (width + shift).div_ceil(MASK_TILE);
    let shifted_th = (height + shift).div_ceil(MASK_TILE);
    let shifted_tiles = shifted_tw * shifted_th;
    scratch.shifted_means.resize(shifted_tiles, 0);
    scratch.shifted_backgrounds.resize(shifted_tiles, 0);
    scratch.shifted_ranges.resize(shifted_tiles, 0);
    scratch.shifted_mins.resize(shifted_tiles, 0);

    for ty in 0..shifted_th {
        let padded_y0 = ty * MASK_TILE;
        let padded_y1 = min(padded_y0 + MASK_TILE, height + shift);
        let y0 = padded_y0
            .saturating_sub(shift)
            .min(height.saturating_sub(1));
        let y1 = padded_y1.saturating_sub(shift).max(y0 + 1).min(height);
        for tx in 0..shifted_tw {
            let padded_x0 = tx * MASK_TILE;
            let padded_x1 = min(padded_x0 + MASK_TILE, width + shift);
            let x0 = padded_x0.saturating_sub(shift).min(width.saturating_sub(1));
            let x1 = padded_x1.saturating_sub(shift).max(x0 + 1).min(width);
            #[cfg(target_arch = "aarch64")]
            let (sum, tile_min, tile_max) =
                unsafe { neon_tile_stats_u8(gray, width, x0, x1, y0, y1) };
            #[cfg(not(target_arch = "aarch64"))]
            let (sum, tile_min, tile_max) = {
                let mut sum = 0u32;
                let mut mn = u8::MAX;
                let mut mx = 0u8;
                for y in y0..y1 {
                    for x in x0..x1 {
                        let value = gray[y * width + x];
                        sum += value as u32;
                        mn = mn.min(value);
                        mx = mx.max(value);
                    }
                }
                (sum, mn, mx)
            };
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            let index = ty * shifted_tw + tx;
            scratch.shifted_means[index] = (sum + n / 2) / n.max(1);
            scratch.shifted_mins[index] = tile_min;
            scratch.shifted_ranges[index] = tile_max.saturating_sub(tile_min);
        }
    }

    for ty in 0..shifted_th {
        let y0 = ty.saturating_sub(RADIUS);
        let y1 = min(ty + RADIUS, shifted_th - 1);
        for tx in 0..shifted_tw {
            let x0 = tx.saturating_sub(RADIUS);
            let x1 = min(tx + RADIUS, shifted_tw - 1);
            let mut sum = 0u32;
            let mut n = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    sum += scratch.shifted_means[yy * shifted_tw + xx];
                    n += 1;
                }
            }
            scratch.shifted_backgrounds[ty * shifted_tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    ShiftedGridResult {
        backgrounds: scratch.shifted_backgrounds[..shifted_tiles].to_vec(),
        ranges: scratch.shifted_ranges[..shifted_tiles].to_vec(),
        mins: scratch.shifted_mins[..shifted_tiles].to_vec(),
    }
}

fn build_cell16_stats(frame: &Frame, scratch: &mut Scratch) -> (usize, usize) {
    const CELL: usize = 16;

    let width = frame.width;
    let height = frame.height;
    let cell_cols = width.div_ceil(CELL);
    let cell_rows = height.div_ceil(CELL);
    let cells = cell_cols * cell_rows;
    scratch.cell_sums.resize(cells, 0);
    scratch.cell_mins.resize(cells, 0);
    scratch.cell_maxs.resize(cells, 0);

    let parallel_cell16 = env::var("FASTEDGE_PAR_CELL16")
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    #[cfg(target_arch = "aarch64")]
    if !parallel_cell16
        && env::var("FASTEDGE_CELL16_STATS_HOT4")
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    {
        fill_cell16_stats_rows_hot4(
            frame,
            cell_cols,
            0,
            cell_rows,
            &mut scratch.cell_sums,
            &mut scratch.cell_mins,
            &mut scratch.cell_maxs,
        );
        return (cell_cols, cell_rows);
    }
    if parallel_cell16 && width.saturating_mul(height) >= 640 * 720 && cell_rows >= 4 {
        let split_cy = cell_rows / 2;
        let split_index = split_cy * cell_cols;
        let (sums_top, sums_bottom) = scratch.cell_sums.split_at_mut(split_index);
        let (mins_top, mins_bottom) = scratch.cell_mins.split_at_mut(split_index);
        let (maxs_top, maxs_bottom) = scratch.cell_maxs.split_at_mut(split_index);
        rayon::join(
            || fill_cell16_stats_rows(frame, cell_cols, 0, split_cy, sums_top, mins_top, maxs_top),
            || {
                fill_cell16_stats_rows(
                    frame,
                    cell_cols,
                    split_cy,
                    cell_rows,
                    sums_bottom,
                    mins_bottom,
                    maxs_bottom,
                )
            },
        );
    } else {
        fill_cell16_stats_rows(
            frame,
            cell_cols,
            0,
            cell_rows,
            &mut scratch.cell_sums,
            &mut scratch.cell_mins,
            &mut scratch.cell_maxs,
        );
    }

    (cell_cols, cell_rows)
}

#[inline(always)]
fn fill_cell16_stats_rows(
    frame: &Frame,
    cell_cols: usize,
    cy_start: usize,
    cy_end: usize,
    cell_sums: &mut [u32],
    cell_mins: &mut [u8],
    cell_maxs: &mut [u8],
) {
    const CELL: usize = 16;

    let width = frame.width;
    let height = frame.height;
    let pair_cell16 = env::var("FASTEDGE_PAIR_CELL16")
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let approx_cell16 = env::var("FASTEDGE_CELL16_APPROX_MEAN")
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let approx_bias_x256 = env::var("FASTEDGE_CELL16_APPROX_BIAS_X256")
        .ok()
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(128)
        .min(256);
    #[cfg(target_arch = "aarch64")]
    let quad_cell16 = pair_cell16
        && env::var("FASTEDGE_QUAD_CELL16")
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
    for cy in cy_start..cy_end {
        let y0 = cy * CELL;
        let y1 = min(y0 + CELL, height);
        let mut cx = 0usize;
        while cx < cell_cols {
            let x0 = cx * CELL;
            let x1 = min(x0 + CELL, width);
            #[cfg(target_arch = "aarch64")]
            if approx_cell16 && pair_cell16 && cx + 1 < cell_cols && x0 + CELL * 2 <= width {
                let ((min0, max0), (min1, max1)) =
                    unsafe { neon_two_cell16_minmax_u8(&frame.gray, width, x0, y0, y1) };
                let index0 = (cy - cy_start) * cell_cols + cx;
                let index1 = index0 + 1;
                let n = ((y1 - y0) * CELL) as u32;
                cell_sums[index0] =
                    estimate_cell16_sum_from_minmax(min0, max0, n, approx_bias_x256);
                cell_mins[index0] = min0;
                cell_maxs[index0] = max0;
                cell_sums[index1] =
                    estimate_cell16_sum_from_minmax(min1, max1, n, approx_bias_x256);
                cell_mins[index1] = min1;
                cell_maxs[index1] = max1;
                cx += 2;
                continue;
            }
            #[cfg(target_arch = "aarch64")]
            if quad_cell16 && cx + 3 < cell_cols && x0 + CELL * 4 <= width {
                let stats = unsafe { neon_four_cell16_stats_u8(&frame.gray, width, x0, y0, y1) };
                let index = (cy - cy_start) * cell_cols + cx;
                for (offset, (sum, cell_min, cell_max)) in stats.into_iter().enumerate() {
                    cell_sums[index + offset] = sum;
                    cell_mins[index + offset] = cell_min;
                    cell_maxs[index + offset] = cell_max;
                }
                cx += 4;
                continue;
            }
            #[cfg(target_arch = "aarch64")]
            if pair_cell16 && cx + 1 < cell_cols && x0 + CELL * 2 <= width {
                let ((sum0, min0, max0), (sum1, min1, max1)) =
                    unsafe { neon_two_cell16_stats_u8(&frame.gray, width, x0, y0, y1) };
                let index0 = (cy - cy_start) * cell_cols + cx;
                let index1 = index0 + 1;
                cell_sums[index0] = sum0;
                cell_mins[index0] = min0;
                cell_maxs[index0] = max0;
                cell_sums[index1] = sum1;
                cell_mins[index1] = min1;
                cell_maxs[index1] = max1;
                cx += 2;
                continue;
            }
            #[cfg(target_arch = "aarch64")]
            let (sum, cell_min, cell_max) =
                unsafe { neon_tile_stats_u8(&frame.gray, width, x0, x1, y0, y1) };
            #[cfg(not(target_arch = "aarch64"))]
            let (mut sum, cell_min, cell_max) = {
                let mut sum = 0u32;
                let mut mn = u8::MAX;
                let mut mx = 0u8;
                for y in y0..y1 {
                    let row = y * width;
                    for x in x0..x1 {
                        let v = frame.gray[row + x];
                        sum += v as u32;
                        mn = mn.min(v);
                        mx = mx.max(v);
                    }
                }
                (sum, mn, mx)
            };
            #[cfg(target_arch = "aarch64")]
            let mut sum = sum;
            if approx_cell16 {
                let n = ((y1 - y0) * (x1 - x0)) as u32;
                sum = estimate_cell16_sum_from_minmax(cell_min, cell_max, n, approx_bias_x256);
            }
            let index = (cy - cy_start) * cell_cols + cx;
            cell_sums[index] = sum;
            cell_mins[index] = cell_min;
            cell_maxs[index] = cell_max;
            cx += 1;
        }
    }
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
fn fill_cell16_stats_rows_hot4(
    frame: &Frame,
    cell_cols: usize,
    cy_start: usize,
    cy_end: usize,
    cell_sums: &mut [u32],
    cell_mins: &mut [u8],
    cell_maxs: &mut [u8],
) {
    const CELL: usize = 16;

    let width = frame.width;
    let height = frame.height;
    for cy in cy_start..cy_end {
        let y0 = cy * CELL;
        let y1 = min(y0 + CELL, height);
        let row_base = (cy - cy_start) * cell_cols;
        let mut cx = 0usize;
        while cx + 3 < cell_cols && cx * CELL + CELL * 4 <= width {
            let stats = unsafe { neon_four_cell16_stats_u8(&frame.gray, width, cx * CELL, y0, y1) };
            let index = row_base + cx;
            for (offset, (sum, cell_min, cell_max)) in stats.into_iter().enumerate() {
                cell_sums[index + offset] = sum;
                cell_mins[index + offset] = cell_min;
                cell_maxs[index + offset] = cell_max;
            }
            cx += 4;
        }
        if cx + 1 < cell_cols && cx * CELL + CELL * 2 <= width {
            let ((sum0, min0, max0), (sum1, min1, max1)) =
                unsafe { neon_two_cell16_stats_u8(&frame.gray, width, cx * CELL, y0, y1) };
            let index = row_base + cx;
            cell_sums[index] = sum0;
            cell_mins[index] = min0;
            cell_maxs[index] = max0;
            cell_sums[index + 1] = sum1;
            cell_mins[index + 1] = min1;
            cell_maxs[index + 1] = max1;
            cx += 2;
        }
        while cx < cell_cols {
            let x0 = cx * CELL;
            let x1 = min(x0 + CELL, width);
            let (sum, cell_min, cell_max) =
                unsafe { neon_tile_stats_u8(&frame.gray, width, x0, x1, y0, y1) };
            let index = row_base + cx;
            cell_sums[index] = sum;
            cell_mins[index] = cell_min;
            cell_maxs[index] = cell_max;
            cx += 1;
        }
    }
}

#[inline(always)]
fn merged_cell_stats(
    scratch: &Scratch,
    cell_cols: usize,
    width: usize,
    height: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> (u32, u8, u8, u32) {
    const CELL: usize = 16;

    if x1.saturating_sub(x0) == MASK_TILE
        && y1.saturating_sub(y0) == MASK_TILE
        && x0 % CELL == 0
        && y0 % CELL == 0
        && x1 <= width
        && y1 <= height
    {
        let cx = x0 / CELL;
        let cy = y0 / CELL;
        let i0 = cy * cell_cols + cx;
        let i1 = i0 + 1;
        let i2 = i0 + cell_cols;
        let i3 = i2 + 1;
        let sum = scratch.cell_sums[i0]
            .saturating_add(scratch.cell_sums[i1])
            .saturating_add(scratch.cell_sums[i2])
            .saturating_add(scratch.cell_sums[i3]);
        let mn = scratch.cell_mins[i0]
            .min(scratch.cell_mins[i1])
            .min(scratch.cell_mins[i2])
            .min(scratch.cell_mins[i3]);
        let mx = scratch.cell_maxs[i0]
            .max(scratch.cell_maxs[i1])
            .max(scratch.cell_maxs[i2])
            .max(scratch.cell_maxs[i3]);
        return (sum, mn, mx, (MASK_TILE * MASK_TILE) as u32);
    }

    let cx0 = x0 / CELL;
    let cx1 = x1.div_ceil(CELL);
    let cy0 = y0 / CELL;
    let cy1 = y1.div_ceil(CELL);
    let mut sum = 0u32;
    let mut mn = u8::MAX;
    let mut mx = 0u8;
    let mut n = 0u32;
    for cy in cy0..cy1 {
        let cell_y0 = cy * CELL;
        let cell_y1 = min(cell_y0 + CELL, height);
        for cx in cx0..cx1 {
            let cell_x0 = cx * CELL;
            let cell_x1 = min(cell_x0 + CELL, width);
            let index = cy * cell_cols + cx;
            sum += scratch.cell_sums[index];
            mn = mn.min(scratch.cell_mins[index]);
            mx = mx.max(scratch.cell_maxs[index]);
            n += ((cell_x1 - cell_x0) * (cell_y1 - cell_y0)) as u32;
        }
    }
    (sum, mn, mx, n)
}

fn fill_tile_backgrounds_radius1(means: &[u32], cols: usize, rows: usize, backgrounds: &mut [u32]) {
    if cols == 0 || rows == 0 {
        return;
    }
    if cols < 3 || rows < 3 {
        for ty in 0..rows {
            let y0 = ty.saturating_sub(1);
            let y1 = min(ty + 1, rows - 1);
            for tx in 0..cols {
                let x0 = tx.saturating_sub(1);
                let x1 = min(tx + 1, cols - 1);
                let mut sum = 0u32;
                let mut n = 0u32;
                for yy in y0..=y1 {
                    for xx in x0..=x1 {
                        sum += means[yy * cols + xx];
                        n += 1;
                    }
                }
                backgrounds[ty * cols + tx] = (sum + n / 2) / n.max(1);
            }
        }
        return;
    }

    for tx in 0..cols {
        let x0 = tx.saturating_sub(1);
        let x1 = min(tx + 1, cols - 1);
        let mut sum_top = 0u32;
        let mut sum_bottom = 0u32;
        let mut x_count = 0u32;
        for xx in x0..=x1 {
            sum_top += means[xx];
            sum_top += means[cols + xx];
            sum_bottom += means[(rows - 2) * cols + xx] + means[(rows - 1) * cols + xx];
            x_count += 1;
        }
        let n = x_count * 2;
        backgrounds[tx] = (sum_top + n / 2) / n.max(1);
        backgrounds[(rows - 1) * cols + tx] = (sum_bottom + n / 2) / n.max(1);
    }

    for ty in 1..rows - 1 {
        let prev = (ty - 1) * cols;
        let curr = ty * cols;
        let next = (ty + 1) * cols;
        let left_sum = means[prev]
            + means[prev + 1]
            + means[curr]
            + means[curr + 1]
            + means[next]
            + means[next + 1];
        backgrounds[curr] = (left_sum + 3) / 6;
        for tx in 1..cols - 1 {
            let sum = means[prev + tx - 1]
                + means[prev + tx]
                + means[prev + tx + 1]
                + means[curr + tx - 1]
                + means[curr + tx]
                + means[curr + tx + 1]
                + means[next + tx - 1]
                + means[next + tx]
                + means[next + tx + 1];
            backgrounds[curr + tx] = (sum + 4) / 9;
        }
        let right = cols - 1;
        let right_sum = means[prev + right - 1]
            + means[prev + right]
            + means[curr + right - 1]
            + means[curr + right]
            + means[next + right - 1]
            + means[next + right];
        backgrounds[curr + right] = (right_sum + 3) / 6;
    }
}

fn build_fastedge_grids_from_cell16(frame: &Frame, scratch: &mut Scratch) {
    let cell_start = Instant::now();
    let width = frame.width;
    let height = frame.height;
    let shift = MASK_TILE / 2;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let tiles = tw * th;
    let shifted_tw = (width + shift).div_ceil(MASK_TILE);
    let shifted_th = (height + shift).div_ceil(MASK_TILE);
    let shifted_tiles = shifted_tw * shifted_th;
    let (cell_cols, _) = build_cell16_stats(frame, scratch);
    scratch.mask_profile_cell_us = cell_start.elapsed().as_secs_f64() * 1_000_000.0;
    let grid_start = Instant::now();

    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    scratch.tile_mins.resize(tiles, 0);
    scratch.shifted_means.resize(shifted_tiles, 0);
    scratch.shifted_backgrounds.resize(shifted_tiles, 0);
    scratch.shifted_ranges.resize(shifted_tiles, 0);
    scratch.shifted_mins.resize(shifted_tiles, 0);

    for ty in 0..th {
        let y0 = ty * MASK_TILE;
        let y1 = min(y0 + MASK_TILE, height);
        for tx in 0..tw {
            let x0 = tx * MASK_TILE;
            let x1 = min(x0 + MASK_TILE, width);
            let (sum, tile_min, tile_max, n) =
                merged_cell_stats(scratch, cell_cols, width, height, x0, x1, y0, y1);
            let index = ty * tw + tx;
            scratch.tile_means[index] = (sum + n / 2) / n.max(1);
            scratch.tile_mins[index] = tile_min;
            scratch.tile_ranges[index] = tile_max.saturating_sub(tile_min);
        }
    }

    fill_tile_backgrounds_radius1(&scratch.tile_means, tw, th, &mut scratch.tile_backgrounds);

    for ty in 0..shifted_th {
        let padded_y0 = ty * MASK_TILE;
        let padded_y1 = min(padded_y0 + MASK_TILE, height + shift);
        let y0 = padded_y0
            .saturating_sub(shift)
            .min(height.saturating_sub(1));
        let y1 = padded_y1.saturating_sub(shift).max(y0 + 1).min(height);
        for tx in 0..shifted_tw {
            let padded_x0 = tx * MASK_TILE;
            let padded_x1 = min(padded_x0 + MASK_TILE, width + shift);
            let x0 = padded_x0.saturating_sub(shift).min(width.saturating_sub(1));
            let x1 = padded_x1.saturating_sub(shift).max(x0 + 1).min(width);
            let (sum, tile_min, tile_max, n) =
                merged_cell_stats(scratch, cell_cols, width, height, x0, x1, y0, y1);
            let index = ty * shifted_tw + tx;
            scratch.shifted_means[index] = (sum + n / 2) / n.max(1);
            scratch.shifted_mins[index] = tile_min;
            scratch.shifted_ranges[index] = tile_max.saturating_sub(tile_min);
        }
    }

    fill_tile_backgrounds_radius1(
        &scratch.shifted_means,
        shifted_tw,
        shifted_th,
        &mut scratch.shifted_backgrounds,
    );
    scratch.mask_profile_grid_us = grid_start.elapsed().as_secs_f64() * 1_000_000.0;
}

fn build_fastedge_regular_grid_from_cell16(frame: &Frame, scratch: &mut Scratch) {
    let cell_start = Instant::now();
    let width = frame.width;
    let height = frame.height;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let tiles = tw * th;
    let (cell_cols, _) = build_cell16_stats(frame, scratch);
    scratch.mask_profile_cell_us = cell_start.elapsed().as_secs_f64() * 1_000_000.0;
    let grid_start = Instant::now();

    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    scratch.tile_mins.resize(tiles, 0);
    scratch.shifted_means.clear();
    scratch.shifted_backgrounds.clear();
    scratch.shifted_ranges.clear();
    scratch.shifted_mins.clear();

    for ty in 0..th {
        let y0 = ty * MASK_TILE;
        let y1 = min(y0 + MASK_TILE, height);
        for tx in 0..tw {
            let x0 = tx * MASK_TILE;
            let x1 = min(x0 + MASK_TILE, width);
            let (sum, tile_min, tile_max, n) =
                merged_cell_stats(scratch, cell_cols, width, height, x0, x1, y0, y1);
            let index = ty * tw + tx;
            scratch.tile_means[index] = (sum + n / 2) / n.max(1);
            scratch.tile_mins[index] = tile_min;
            scratch.tile_ranges[index] = tile_max.saturating_sub(tile_min);
        }
    }

    fill_tile_backgrounds_radius1(&scratch.tile_means, tw, th, &mut scratch.tile_backgrounds);
    scratch.mask_profile_grid_us = grid_start.elapsed().as_secs_f64() * 1_000_000.0;
}

#[inline(always)]
fn estimate_cell16_sum_from_minmax(cell_min: u8, cell_max: u8, n: u32, bias_x256: u32) -> u32 {
    let min_value = u32::from(cell_min);
    let range = u32::from(cell_max.saturating_sub(cell_min));
    let estimate = min_value + ((range.saturating_mul(bias_x256) + 128) >> 8);
    estimate.saturating_mul(n)
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_two_cell16_minmax_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    y1: usize,
) -> ((u8, u8), (u8, u8)) {
    use std::arch::aarch64::*;

    let mut min_acc0 = vdupq_n_u8(u8::MAX);
    let mut min_acc1 = vdupq_n_u8(u8::MAX);
    let mut max_acc0 = vdupq_n_u8(0);
    let mut max_acc1 = vdupq_n_u8(0);
    let mut y = y0;
    while y + 4 <= y1 {
        let base0 = src.as_ptr().add(y * stride + x0);
        let base1 = src.as_ptr().add((y + 1) * stride + x0);
        let base2 = src.as_ptr().add((y + 2) * stride + x0);
        let base3 = src.as_ptr().add((y + 3) * stride + x0);
        let v00 = vld1q_u8(base0);
        let v01 = vld1q_u8(base0.add(16));
        let v10 = vld1q_u8(base1);
        let v11 = vld1q_u8(base1.add(16));
        let v20 = vld1q_u8(base2);
        let v21 = vld1q_u8(base2.add(16));
        let v30 = vld1q_u8(base3);
        let v31 = vld1q_u8(base3.add(16));
        min_acc0 = vminq_u8(min_acc0, vminq_u8(vminq_u8(v00, v10), vminq_u8(v20, v30)));
        min_acc1 = vminq_u8(min_acc1, vminq_u8(vminq_u8(v01, v11), vminq_u8(v21, v31)));
        max_acc0 = vmaxq_u8(max_acc0, vmaxq_u8(vmaxq_u8(v00, v10), vmaxq_u8(v20, v30)));
        max_acc1 = vmaxq_u8(max_acc1, vmaxq_u8(vmaxq_u8(v01, v11), vmaxq_u8(v21, v31)));
        y += 4;
    }
    while y < y1 {
        let base = src.as_ptr().add(y * stride + x0);
        let v0 = vld1q_u8(base);
        let v1 = vld1q_u8(base.add(16));
        min_acc0 = vminq_u8(min_acc0, v0);
        min_acc1 = vminq_u8(min_acc1, v1);
        max_acc0 = vmaxq_u8(max_acc0, v0);
        max_acc1 = vmaxq_u8(max_acc1, v1);
        y += 1;
    }
    (
        (vminvq_u8(min_acc0), vmaxvq_u8(max_acc0)),
        (vminvq_u8(min_acc1), vmaxvq_u8(max_acc1)),
    )
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_four_cell16_stats_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    y1: usize,
) -> [(u32, u8, u8); 4] {
    use std::arch::aarch64::*;

    let mut sum_acc0 = vdupq_n_u16(0);
    let mut sum_acc1 = vdupq_n_u16(0);
    let mut sum_acc2 = vdupq_n_u16(0);
    let mut sum_acc3 = vdupq_n_u16(0);
    let mut min_acc0 = vdupq_n_u8(u8::MAX);
    let mut min_acc1 = vdupq_n_u8(u8::MAX);
    let mut min_acc2 = vdupq_n_u8(u8::MAX);
    let mut min_acc3 = vdupq_n_u8(u8::MAX);
    let mut max_acc0 = vdupq_n_u8(0);
    let mut max_acc1 = vdupq_n_u8(0);
    let mut max_acc2 = vdupq_n_u8(0);
    let mut max_acc3 = vdupq_n_u8(0);
    let mut y = y0;
    while y + 2 <= y1 {
        let base0 = src.as_ptr().add(y * stride + x0);
        let base1 = src.as_ptr().add((y + 1) * stride + x0);
        let v00 = vld1q_u8(base0);
        let v01 = vld1q_u8(base0.add(16));
        let v02 = vld1q_u8(base0.add(32));
        let v03 = vld1q_u8(base0.add(48));
        let v10 = vld1q_u8(base1);
        let v11 = vld1q_u8(base1.add(16));
        let v12 = vld1q_u8(base1.add(32));
        let v13 = vld1q_u8(base1.add(48));
        sum_acc0 = vpadalq_u8(sum_acc0, v00);
        sum_acc0 = vpadalq_u8(sum_acc0, v10);
        sum_acc1 = vpadalq_u8(sum_acc1, v01);
        sum_acc1 = vpadalq_u8(sum_acc1, v11);
        sum_acc2 = vpadalq_u8(sum_acc2, v02);
        sum_acc2 = vpadalq_u8(sum_acc2, v12);
        sum_acc3 = vpadalq_u8(sum_acc3, v03);
        sum_acc3 = vpadalq_u8(sum_acc3, v13);
        min_acc0 = vminq_u8(min_acc0, vminq_u8(v00, v10));
        min_acc1 = vminq_u8(min_acc1, vminq_u8(v01, v11));
        min_acc2 = vminq_u8(min_acc2, vminq_u8(v02, v12));
        min_acc3 = vminq_u8(min_acc3, vminq_u8(v03, v13));
        max_acc0 = vmaxq_u8(max_acc0, vmaxq_u8(v00, v10));
        max_acc1 = vmaxq_u8(max_acc1, vmaxq_u8(v01, v11));
        max_acc2 = vmaxq_u8(max_acc2, vmaxq_u8(v02, v12));
        max_acc3 = vmaxq_u8(max_acc3, vmaxq_u8(v03, v13));
        y += 2;
    }
    while y < y1 {
        let base = src.as_ptr().add(y * stride + x0);
        let v0 = vld1q_u8(base);
        let v1 = vld1q_u8(base.add(16));
        let v2 = vld1q_u8(base.add(32));
        let v3 = vld1q_u8(base.add(48));
        sum_acc0 = vpadalq_u8(sum_acc0, v0);
        sum_acc1 = vpadalq_u8(sum_acc1, v1);
        sum_acc2 = vpadalq_u8(sum_acc2, v2);
        sum_acc3 = vpadalq_u8(sum_acc3, v3);
        min_acc0 = vminq_u8(min_acc0, v0);
        min_acc1 = vminq_u8(min_acc1, v1);
        min_acc2 = vminq_u8(min_acc2, v2);
        min_acc3 = vminq_u8(min_acc3, v3);
        max_acc0 = vmaxq_u8(max_acc0, v0);
        max_acc1 = vmaxq_u8(max_acc1, v1);
        max_acc2 = vmaxq_u8(max_acc2, v2);
        max_acc3 = vmaxq_u8(max_acc3, v3);
        y += 1;
    }
    [
        (
            vaddlvq_u16(sum_acc0) as u32,
            vminvq_u8(min_acc0),
            vmaxvq_u8(max_acc0),
        ),
        (
            vaddlvq_u16(sum_acc1) as u32,
            vminvq_u8(min_acc1),
            vmaxvq_u8(max_acc1),
        ),
        (
            vaddlvq_u16(sum_acc2) as u32,
            vminvq_u8(min_acc2),
            vmaxvq_u8(max_acc2),
        ),
        (
            vaddlvq_u16(sum_acc3) as u32,
            vminvq_u8(min_acc3),
            vmaxvq_u8(max_acc3),
        ),
    ]
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_two_cell16_stats_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    y1: usize,
) -> ((u32, u8, u8), (u32, u8, u8)) {
    use std::arch::aarch64::*;

    let mut sum_acc0 = vdupq_n_u16(0);
    let mut sum_acc1 = vdupq_n_u16(0);
    let mut min_acc0 = vdupq_n_u8(u8::MAX);
    let mut min_acc1 = vdupq_n_u8(u8::MAX);
    let mut max_acc0 = vdupq_n_u8(0);
    let mut max_acc1 = vdupq_n_u8(0);
    let mut y = y0;
    while y + 4 <= y1 {
        let base0 = src.as_ptr().add(y * stride + x0);
        let base1 = src.as_ptr().add((y + 1) * stride + x0);
        let base2 = src.as_ptr().add((y + 2) * stride + x0);
        let base3 = src.as_ptr().add((y + 3) * stride + x0);
        let v00 = vld1q_u8(base0);
        let v01 = vld1q_u8(base0.add(16));
        let v10 = vld1q_u8(base1);
        let v11 = vld1q_u8(base1.add(16));
        let v20 = vld1q_u8(base2);
        let v21 = vld1q_u8(base2.add(16));
        let v30 = vld1q_u8(base3);
        let v31 = vld1q_u8(base3.add(16));
        sum_acc0 = vpadalq_u8(sum_acc0, v00);
        sum_acc1 = vpadalq_u8(sum_acc1, v01);
        sum_acc0 = vpadalq_u8(sum_acc0, v10);
        sum_acc1 = vpadalq_u8(sum_acc1, v11);
        sum_acc0 = vpadalq_u8(sum_acc0, v20);
        sum_acc1 = vpadalq_u8(sum_acc1, v21);
        sum_acc0 = vpadalq_u8(sum_acc0, v30);
        sum_acc1 = vpadalq_u8(sum_acc1, v31);
        min_acc0 = vminq_u8(min_acc0, vminq_u8(vminq_u8(v00, v10), vminq_u8(v20, v30)));
        min_acc1 = vminq_u8(min_acc1, vminq_u8(vminq_u8(v01, v11), vminq_u8(v21, v31)));
        max_acc0 = vmaxq_u8(max_acc0, vmaxq_u8(vmaxq_u8(v00, v10), vmaxq_u8(v20, v30)));
        max_acc1 = vmaxq_u8(max_acc1, vmaxq_u8(vmaxq_u8(v01, v11), vmaxq_u8(v21, v31)));
        y += 4;
    }
    while y < y1 {
        let base = src.as_ptr().add(y * stride + x0);
        let v0 = vld1q_u8(base);
        let v1 = vld1q_u8(base.add(16));
        sum_acc0 = vpadalq_u8(sum_acc0, v0);
        sum_acc1 = vpadalq_u8(sum_acc1, v1);
        min_acc0 = vminq_u8(min_acc0, v0);
        min_acc1 = vminq_u8(min_acc1, v1);
        max_acc0 = vmaxq_u8(max_acc0, v0);
        max_acc1 = vmaxq_u8(max_acc1, v1);
        y += 1;
    }
    (
        (
            vaddlvq_u16(sum_acc0) as u32,
            vminvq_u8(min_acc0),
            vmaxvq_u8(max_acc0),
        ),
        (
            vaddlvq_u16(sum_acc1) as u32,
            vminvq_u8(min_acc1),
            vmaxvq_u8(max_acc1),
        ),
    )
}

#[cfg(target_arch = "aarch64")]
unsafe fn neon_count_le_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    cutoff: u8,
) -> u16 {
    use std::arch::aarch64::*;

    let cutv = vdupq_n_u8(cutoff);
    let mut count = 0usize;
    for y in y0..y1 {
        let row = y * stride;
        let mut x = x0;
        while x + 16 <= x1 {
            let v = vld1q_u8(src.as_ptr().add(row + x));
            let mask = vcleq_u8(v, cutv);
            count += (vaddlvq_u8(mask) as usize) / 255;
            x += 16;
        }
        while x + 8 <= x1 {
            let v = vld1_u8(src.as_ptr().add(row + x));
            let mask = vcle_u8(v, vget_low_u8(cutv));
            count += (vaddlv_u8(mask) as usize) / 255;
            x += 8;
        }
        while x < x1 {
            count += usize::from(src[row + x] <= cutoff);
            x += 1;
        }
    }
    count as u16
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_count8_le_u8(src: &[u8], stride: usize, x0: usize, y0: usize, cutoff: u8) -> u16 {
    use std::arch::aarch64::*;

    let cutv = vdup_n_u8(cutoff);
    let mut count_acc = vdup_n_u16(0);
    for y in 0..8 {
        let v = vld1_u8(src.as_ptr().add((y0 + y) * stride + x0));
        let mask = vcle_u8(v, cutv);
        count_acc = vpadal_u8(count_acc, mask);
    }
    (vaddlv_u16(count_acc) / 255) as u16
}

fn count_le_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    cutoff: u8,
) -> u16 {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        if x1 - x0 == 8 && y1 - y0 == 8 {
            return neon_count8_le_u8(src, stride, x0, y0, cutoff);
        }
        return neon_count_le_u8(src, stride, x0, x1, y0, y1, cutoff);
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut count = 0u16;
        for y in y0..y1 {
            let row = y * stride;
            for x in x0..x1 {
                count += u16::from(src[row + x] <= cutoff);
            }
        }
        count
    }
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_count16_quads_le_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    cutoff: u8,
) -> [u16; 4] {
    use std::arch::aarch64::*;

    let cutv = vdupq_n_u8(cutoff);
    let mut top_acc = vdupq_n_u16(0);
    let mut bottom_acc = vdupq_n_u16(0);
    for dy in 0..8 {
        let v = vld1q_u8(src.as_ptr().add((y0 + dy) * stride + x0));
        let mask = vcleq_u8(v, cutv);
        top_acc = vpadalq_u8(top_acc, mask);
    }
    for dy in 8..16 {
        let v = vld1q_u8(src.as_ptr().add((y0 + dy) * stride + x0));
        let mask = vcleq_u8(v, cutv);
        bottom_acc = vpadalq_u8(bottom_acc, mask);
    }
    [
        (vaddlv_u16(vget_low_u16(top_acc)) / 255) as u16,
        (vaddlv_u16(vget_high_u16(top_acc)) / 255) as u16,
        (vaddlv_u16(vget_low_u16(bottom_acc)) / 255) as u16,
        (vaddlv_u16(vget_high_u16(bottom_acc)) / 255) as u16,
    ]
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_count8_pair_stats_le_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    cutoff: u8,
) -> ([u16; 2], [u16; 2], [u8; 2], [u8; 2]) {
    use std::arch::aarch64::*;

    let cutv = vdup_n_u8(cutoff);
    let mut count_left = vdup_n_u16(0);
    let mut count_right = vdup_n_u16(0);
    let mut sum_left = vdup_n_u16(0);
    let mut sum_right = vdup_n_u16(0);
    let mut min_left = vdup_n_u8(u8::MAX);
    let mut min_right = vdup_n_u8(u8::MAX);
    let mut max_left = vdup_n_u8(0);
    let mut max_right = vdup_n_u8(0);
    for y in 0..8 {
        let v = vld1q_u8(src.as_ptr().add((y0 + y) * stride + x0));
        let left = vget_low_u8(v);
        let right = vget_high_u8(v);
        count_left = vpadal_u8(count_left, vcle_u8(left, cutv));
        count_right = vpadal_u8(count_right, vcle_u8(right, cutv));
        sum_left = vpadal_u8(sum_left, left);
        sum_right = vpadal_u8(sum_right, right);
        min_left = vmin_u8(min_left, left);
        min_right = vmin_u8(min_right, right);
        max_left = vmax_u8(max_left, left);
        max_right = vmax_u8(max_right, right);
    }
    (
        [
            (vaddlv_u16(count_left) / 255) as u16,
            (vaddlv_u16(count_right) / 255) as u16,
        ],
        [vaddlv_u16(sum_left) as u16, vaddlv_u16(sum_right) as u16],
        [vminv_u8(min_left), vminv_u8(min_right)],
        [vmaxv_u8(max_left), vmaxv_u8(max_right)],
    )
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_count16_quads_stats_le_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    cutoff: u8,
) -> ([u16; 4], [u16; 4], [u8; 4], [u8; 4]) {
    let top = neon_count8_pair_stats_le_u8(src, stride, x0, y0, cutoff);
    let bottom = neon_count8_pair_stats_le_u8(src, stride, x0, y0 + 8, cutoff);
    (
        [top.0[0], top.0[1], bottom.0[0], bottom.0[1]],
        [top.1[0], top.1[1], bottom.1[0], bottom.1[1]],
        [top.2[0], top.2[1], bottom.2[0], bottom.2[1]],
        [top.3[0], top.3[1], bottom.3[0], bottom.3[1]],
    )
}

#[inline(always)]
fn count16_quads_le_u8(src: &[u8], stride: usize, x0: usize, y0: usize, cutoff: u8) -> [u16; 4] {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        return neon_count16_quads_le_u8(src, stride, x0, y0, cutoff);
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut out = [0u16; 4];
        for dy in 0..16 {
            let row = (y0 + dy) * stride + x0;
            for dx in 0..16 {
                if src[row + dx] <= cutoff {
                    out[(usize::from(dy >= 8) * 2) + usize::from(dx >= 8)] += 1;
                }
            }
        }
        out
    }
}

#[inline(always)]
fn count16_quads_stats_le_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    cutoff: u8,
) -> ([u16; 4], [u16; 4], [u8; 4], [u8; 4]) {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        return neon_count16_quads_stats_le_u8(src, stride, x0, y0, cutoff);
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut counts = [0u16; 4];
        let mut sums = [0u16; 4];
        let mut mins = [u8::MAX; 4];
        let mut maxs = [0u8; 4];
        for dy in 0..16 {
            let row = (y0 + dy) * stride + x0;
            for dx in 0..16 {
                let quadrant = (usize::from(dy >= 8) * 2) + usize::from(dx >= 8);
                let value = src[row + dx];
                counts[quadrant] += u16::from(value <= cutoff);
                sums[quadrant] += value as u16;
                mins[quadrant] = mins[quadrant].min(value);
                maxs[quadrant] = maxs[quadrant].max(value);
            }
        }
        (counts, sums, mins, maxs)
    }
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_tile8_stats_u8(src: &[u8], stride: usize, x0: usize, y0: usize) -> (u32, u8, u8) {
    use std::arch::aarch64::*;

    let mut sum_acc = vdup_n_u16(0);
    let mut min_acc = vdup_n_u8(u8::MAX);
    let mut max_acc = vdup_n_u8(0);
    for y in 0..8 {
        let v = vld1_u8(src.as_ptr().add((y0 + y) * stride + x0));
        sum_acc = vpadal_u8(sum_acc, v);
        min_acc = vmin_u8(min_acc, v);
        max_acc = vmax_u8(max_acc, v);
    }
    (
        vaddlv_u16(sum_acc) as u32,
        vminv_u8(min_acc),
        vmaxv_u8(max_acc),
    )
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_tile8_pair_stats_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
) -> ([u16; 2], [u8; 2], [u8; 2]) {
    use std::arch::aarch64::*;

    let mut sum_acc = vdupq_n_u16(0);
    let mut min_acc = vdupq_n_u8(u8::MAX);
    let mut max_acc = vdupq_n_u8(0);
    for y in 0..8 {
        let v = vld1q_u8(src.as_ptr().add((y0 + y) * stride + x0));
        sum_acc = vpadalq_u8(sum_acc, v);
        min_acc = vminq_u8(min_acc, v);
        max_acc = vmaxq_u8(max_acc, v);
    }
    (
        [
            vaddlv_u16(vget_low_u16(sum_acc)) as u16,
            vaddlv_u16(vget_high_u16(sum_acc)) as u16,
        ],
        [
            vminv_u8(vget_low_u8(min_acc)),
            vminv_u8(vget_high_u8(min_acc)),
        ],
        [
            vmaxv_u8(vget_low_u8(max_acc)),
            vmaxv_u8(vget_high_u8(max_acc)),
        ],
    )
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_tile8_sum_u8(src: &[u8], stride: usize, x0: usize, y0: usize) -> u16 {
    use std::arch::aarch64::*;

    let mut sum_acc = vdup_n_u16(0);
    for y in 0..8 {
        let v = vld1_u8(src.as_ptr().add((y0 + y) * stride + x0));
        sum_acc = vpadal_u8(sum_acc, v);
    }
    vaddlv_u16(sum_acc) as u16
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_tile8_pair_sum_u8(src: &[u8], stride: usize, x0: usize, y0: usize) -> [u16; 2] {
    use std::arch::aarch64::*;

    let mut sum_acc = vdupq_n_u16(0);
    for y in 0..8 {
        let v = vld1q_u8(src.as_ptr().add((y0 + y) * stride + x0));
        sum_acc = vpadalq_u8(sum_acc, v);
    }
    [
        vaddlv_u16(vget_low_u16(sum_acc)) as u16,
        vaddlv_u16(vget_high_u16(sum_acc)) as u16,
    ]
}

fn run_fastedge_mask(frame: &Frame, scratch: &mut Scratch, worker: Option<&GridWorker>) -> usize {
    const RADIUS: usize = 1;
    const THRESHOLD: u8 = 6;
    const MIN_RANGE: u8 = 12;

    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let shift = MASK_TILE / 2;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let tiles = tw * th;
    let shifted_tw = (width + shift).div_ceil(MASK_TILE);
    let shifted_th = (height + shift).div_ceil(MASK_TILE);
    let shifted_tiles = shifted_tw * shifted_th;
    let shifted_rx = worker.map(|grid_worker| grid_worker.start_shifted(frame));
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    scratch.tile_mins.resize(tiles, 0);
    scratch.shifted_means.resize(shifted_tiles, 0);
    scratch.shifted_backgrounds.resize(shifted_tiles, 0);
    scratch.shifted_ranges.resize(shifted_tiles, 0);
    scratch.shifted_mins.resize(shifted_tiles, 0);
    scratch.mask.resize(pixels, 0);

    for ty in 0..th {
        let y0 = ty * MASK_TILE;
        let y1 = min(y0 + MASK_TILE, height);
        for tx in 0..tw {
            let x0 = tx * MASK_TILE;
            let x1 = min(x0 + MASK_TILE, width);
            #[cfg(target_arch = "aarch64")]
            let (sum, tile_min, tile_max) =
                unsafe { neon_tile_stats_u8(&frame.gray, width, x0, x1, y0, y1) };
            #[cfg(not(target_arch = "aarch64"))]
            let (sum, tile_min, tile_max) = {
                let mut sum = 0u32;
                let mut mn = u8::MAX;
                let mut mx = 0u8;
                for y in y0..y1 {
                    for x in x0..x1 {
                        let v = frame.gray[y * width + x];
                        sum += v as u32;
                        mn = mn.min(v);
                        mx = mx.max(v);
                    }
                }
                (sum, mn, mx)
            };
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            let index = ty * tw + tx;
            scratch.tile_means[index] = (sum + n / 2) / n.max(1);
            scratch.tile_mins[index] = tile_min;
            scratch.tile_ranges[index] = tile_max.saturating_sub(tile_min);
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(RADIUS);
        let y1 = min(ty + RADIUS, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(RADIUS);
            let x1 = min(tx + RADIUS, tw - 1);
            let mut sum = 0u32;
            let mut n = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    sum += scratch.tile_means[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.tile_backgrounds[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    let shifted = if let Some(receiver) = shifted_rx {
        Some(receiver.recv().expect("shifted grid worker stopped"))
    } else {
        for ty in 0..shifted_th {
            let padded_y0 = ty * MASK_TILE;
            let padded_y1 = min(padded_y0 + MASK_TILE, height + shift);
            let y0 = padded_y0
                .saturating_sub(shift)
                .min(height.saturating_sub(1));
            let y1 = padded_y1.saturating_sub(shift).max(y0 + 1).min(height);
            for tx in 0..shifted_tw {
                let padded_x0 = tx * MASK_TILE;
                let padded_x1 = min(padded_x0 + MASK_TILE, width + shift);
                let x0 = padded_x0.saturating_sub(shift).min(width.saturating_sub(1));
                let x1 = padded_x1.saturating_sub(shift).max(x0 + 1).min(width);
                #[cfg(target_arch = "aarch64")]
                let (sum, tile_min, tile_max) =
                    unsafe { neon_tile_stats_u8(&frame.gray, width, x0, x1, y0, y1) };
                #[cfg(not(target_arch = "aarch64"))]
                let (sum, tile_min, tile_max) = {
                    let mut sum = 0u32;
                    let mut mn = u8::MAX;
                    let mut mx = 0u8;
                    for y in y0..y1 {
                        for x in x0..x1 {
                            let v = frame.gray[y * width + x];
                            sum += v as u32;
                            mn = mn.min(v);
                            mx = mx.max(v);
                        }
                    }
                    (sum, mn, mx)
                };
                let n = ((y1 - y0) * (x1 - x0)) as u32;
                let index = ty * shifted_tw + tx;
                scratch.shifted_means[index] = (sum + n / 2) / n.max(1);
                scratch.shifted_mins[index] = tile_min;
                scratch.shifted_ranges[index] = tile_max.saturating_sub(tile_min);
            }
        }

        for ty in 0..shifted_th {
            let y0 = ty.saturating_sub(RADIUS);
            let y1 = min(ty + RADIUS, shifted_th - 1);
            for tx in 0..shifted_tw {
                let x0 = tx.saturating_sub(RADIUS);
                let x1 = min(tx + RADIUS, shifted_tw - 1);
                let mut sum = 0u32;
                let mut n = 0u32;
                for yy in y0..=y1 {
                    for xx in x0..=x1 {
                        sum += scratch.shifted_means[yy * shifted_tw + xx];
                        n += 1;
                    }
                }
                scratch.shifted_backgrounds[ty * shifted_tw + tx] = (sum + n / 2) / n.max(1);
            }
        }
        None
    };

    scratch.mask.fill(0);
    let mut mask_pixels = 0usize;
    let mut y0 = 0usize;
    while y0 < height {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / MASK_TILE, th - 1);
        let tyb = min((y0 + shift) / MASK_TILE, shifted_th - 1);
        let mut x0 = 0usize;
        while x0 < width {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / MASK_TILE, tw - 1);
            let txb = min((x0 + shift) / MASK_TILE, shifted_tw - 1);
            let a_index = tya * tw + txa;
            let b_index = tyb * shifted_tw + txb;
            let a_bg = scratch.tile_backgrounds[a_index];
            let b_bg = shifted
                .as_ref()
                .map_or(scratch.shifted_backgrounds[b_index], |grid| {
                    grid.backgrounds[b_index]
                });
            let b_range = shifted
                .as_ref()
                .map_or(scratch.shifted_ranges[b_index], |grid| grid.ranges[b_index]);
            let b_min = shifted
                .as_ref()
                .map_or(scratch.shifted_mins[b_index], |grid| grid.mins[b_index]);
            if scratch.tile_ranges[a_index] < MIN_RANGE
                || b_range < MIN_RANGE
                || a_bg < THRESHOLD as u32
                || b_bg < THRESHOLD as u32
            {
                x0 += shift;
                continue;
            }
            let cutoff = min(a_bg - THRESHOLD as u32, b_bg - THRESHOLD as u32).min(255) as u8;
            if scratch.tile_mins[a_index] > cutoff || b_min > cutoff {
                x0 += shift;
                continue;
            }
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use std::arch::aarch64::*;
                let cutv = vdupq_n_u8(cutoff);
                for y in y0..y1 {
                    let row = y * width;
                    let mut x = x0;
                    while x + 16 <= x1 {
                        let v = vld1q_u8(frame.gray.as_ptr().add(row + x));
                        let mask = vcleq_u8(v, cutv);
                        mask_pixels += (vaddlvq_u8(mask) as usize) / 255;
                        vst1q_u8(scratch.mask.as_mut_ptr().add(row + x), mask);
                        x += 16;
                    }
                    while x < x1 {
                        if frame.gray[row + x] <= cutoff {
                            scratch.mask[row + x] = 255;
                            mask_pixels += 1;
                        }
                        x += 1;
                    }
                }
            }
            #[cfg(not(target_arch = "aarch64"))]
            {
                for y in y0..y1 {
                    let row = y * width;
                    for x in x0..x1 {
                        if frame.gray[row + x] <= cutoff {
                            scratch.mask[row + x] = 255;
                            mask_pixels += 1;
                        }
                    }
                }
            }
            x0 += shift;
        }
        y0 += shift;
    }
    scratch.mask_ready = true;
    scratch.mask_pixels_cached = mask_pixels;
    mask_pixels
}

fn emit_fastedge_mask_from_cached_grids(frame: &Frame, scratch: &mut Scratch) -> Option<usize> {
    emit_fastedge_mask_from_cached_grids_with_params(frame, scratch, 6, 12)
}

fn emit_fastedge_mask_from_cached_grids_with_params(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
) -> Option<usize> {
    let width = frame.width;
    let height = frame.height;
    let pixels = width.checked_mul(height)?;
    let shift = MASK_TILE / 2;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let shifted_tw = (width + shift).div_ceil(MASK_TILE);
    let shifted_th = (height + shift).div_ceil(MASK_TILE);
    let tiles = tw.checked_mul(th)?;
    let shifted_tiles = shifted_tw.checked_mul(shifted_th)?;
    if scratch.tile_backgrounds.len() < tiles
        || scratch.tile_ranges.len() < tiles
        || scratch.tile_mins.len() < tiles
        || scratch.shifted_backgrounds.len() < shifted_tiles
        || scratch.shifted_ranges.len() < shifted_tiles
        || scratch.shifted_mins.len() < shifted_tiles
    {
        return None;
    }

    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);
    let threshold_u32 = u32::from(threshold);
    let mut mask_pixels = 0usize;
    let mut y0 = 0usize;
    while y0 < height {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / MASK_TILE, th - 1);
        let tyb = min((y0 + shift) / MASK_TILE, shifted_th - 1);
        let mut x0 = 0usize;
        while x0 < width {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / MASK_TILE, tw - 1);
            let txb = min((x0 + shift) / MASK_TILE, shifted_tw - 1);
            let a_index = tya * tw + txa;
            let b_index = tyb * shifted_tw + txb;
            let a_bg = scratch.tile_backgrounds[a_index];
            let b_bg = scratch.shifted_backgrounds[b_index];
            if scratch.tile_ranges[a_index] < min_range
                || scratch.shifted_ranges[b_index] < min_range
                || a_bg < threshold_u32
                || b_bg < threshold_u32
            {
                x0 += shift;
                continue;
            }
            let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
            if scratch.tile_mins[a_index] > cutoff || scratch.shifted_mins[b_index] > cutoff {
                x0 += shift;
                continue;
            }
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use std::arch::aarch64::*;
                let cutv = vdupq_n_u8(cutoff);
                for y in y0..y1 {
                    let row = y * width;
                    let mut x = x0;
                    while x + 16 <= x1 {
                        let v = vld1q_u8(frame.gray.as_ptr().add(row + x));
                        let mask = vcleq_u8(v, cutv);
                        mask_pixels += (vaddlvq_u8(mask) as usize) / 255;
                        vst1q_u8(scratch.mask.as_mut_ptr().add(row + x), mask);
                        x += 16;
                    }
                    while x < x1 {
                        if frame.gray[row + x] <= cutoff {
                            scratch.mask[row + x] = 255;
                            mask_pixels += 1;
                        }
                        x += 1;
                    }
                }
            }
            #[cfg(not(target_arch = "aarch64"))]
            {
                for y in y0..y1 {
                    let row = y * width;
                    for x in x0..x1 {
                        if frame.gray[row + x] <= cutoff {
                            scratch.mask[row + x] = 255;
                            mask_pixels += 1;
                        }
                    }
                }
            }
            x0 += shift;
        }
        y0 += shift;
    }
    scratch.mask_ready = true;
    scratch.mask_pixels_cached = mask_pixels;
    Some(mask_pixels)
}

fn run_fastedge_mask_counts(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: Option<&GridWorker>,
) -> usize {
    const RADIUS: usize = 1;
    const THRESHOLD: u8 = 6;
    const MIN_RANGE: u8 = 12;

    let width = frame.width;
    let height = frame.height;
    let shift = MASK_TILE / 2;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let tiles = tw * th;
    let shifted_tw = (width + shift).div_ceil(MASK_TILE);
    let shifted_th = (height + shift).div_ceil(MASK_TILE);
    let tree_cols = width / TREE_TILE;
    let tree_rows = height / TREE_TILE;
    let shifted_rx = worker.map(|grid_worker| grid_worker.start_shifted(frame));
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    scratch.tile_mins.resize(tiles, 0);
    scratch.tree_count.resize(tree_cols * tree_rows, 0);
    scratch.tree_count.fill(0);
    scratch.mask_ready = false;
    scratch.mask_pixels_cached = 0;

    for ty in 0..th {
        let y0 = ty * MASK_TILE;
        let y1 = min(y0 + MASK_TILE, height);
        for tx in 0..tw {
            let x0 = tx * MASK_TILE;
            let x1 = min(x0 + MASK_TILE, width);
            #[cfg(target_arch = "aarch64")]
            let (sum, tile_min, tile_max) =
                unsafe { neon_tile_stats_u8(&frame.gray, width, x0, x1, y0, y1) };
            #[cfg(not(target_arch = "aarch64"))]
            let (sum, tile_min, tile_max) = {
                let mut sum = 0u32;
                let mut mn = u8::MAX;
                let mut mx = 0u8;
                for y in y0..y1 {
                    for x in x0..x1 {
                        let v = frame.gray[y * width + x];
                        sum += v as u32;
                        mn = mn.min(v);
                        mx = mx.max(v);
                    }
                }
                (sum, mn, mx)
            };
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            let index = ty * tw + tx;
            scratch.tile_means[index] = (sum + n / 2) / n.max(1);
            scratch.tile_mins[index] = tile_min;
            scratch.tile_ranges[index] = tile_max.saturating_sub(tile_min);
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(RADIUS);
        let y1 = min(ty + RADIUS, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(RADIUS);
            let x1 = min(tx + RADIUS, tw - 1);
            let mut sum = 0u32;
            let mut n = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    sum += scratch.tile_means[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.tile_backgrounds[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    let shifted = if let Some(receiver) = shifted_rx {
        receiver.recv().expect("shifted grid worker stopped")
    } else {
        build_shifted_grid(&frame.gray, width, height, scratch)
    };

    let threshold_u32 = THRESHOLD as u32;
    let mut mask_pixels = 0usize;
    let mut y0 = 0usize;
    while y0 < height {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / MASK_TILE, th - 1);
        let tyb = min((y0 + shift) / MASK_TILE, shifted_th - 1);
        let mut x0 = 0usize;
        while x0 < width {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / MASK_TILE, tw - 1);
            let txb = min((x0 + shift) / MASK_TILE, shifted_tw - 1);
            let a_index = tya * tw + txa;
            let b_index = tyb * shifted_tw + txb;
            let a_bg = scratch.tile_backgrounds[a_index];
            let b_bg = shifted.backgrounds[b_index];
            if scratch.tile_ranges[a_index] < MIN_RANGE
                || shifted.ranges[b_index] < MIN_RANGE
                || a_bg < threshold_u32
                || b_bg < threshold_u32
            {
                x0 += shift;
                continue;
            }
            let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
            if scratch.tile_mins[a_index] > cutoff || shifted.mins[b_index] > cutoff {
                x0 += shift;
                continue;
            }
            if x1 - x0 == shift && y1 - y0 == shift {
                let counts = count16_quads_le_u8(&frame.gray, width, x0, y0, cutoff);
                let base = (y0 / TREE_TILE) * tree_cols + x0 / TREE_TILE;
                scratch.tree_count[base] = counts[0] as u8;
                scratch.tree_count[base + 1] = counts[1] as u8;
                scratch.tree_count[base + tree_cols] = counts[2] as u8;
                scratch.tree_count[base + tree_cols + 1] = counts[3] as u8;
                mask_pixels += counts[0] as usize
                    + counts[1] as usize
                    + counts[2] as usize
                    + counts[3] as usize;
            } else {
                let mut sy = y0;
                while sy < y1 {
                    let ey = min(sy + TREE_TILE, y1);
                    let tree_y = sy / TREE_TILE;
                    let mut sx = x0;
                    while sx < x1 {
                        let ex = min(sx + TREE_TILE, x1);
                        let count = count_le_u8(&frame.gray, width, sx, ex, sy, ey, cutoff);
                        let index = tree_y * tree_cols + sx / TREE_TILE;
                        scratch.tree_count[index] = count as u8;
                        mask_pixels += count as usize;
                        sx += TREE_TILE;
                    }
                    sy += TREE_TILE;
                }
            }
            x0 += shift;
        }
        y0 += shift;
    }
    mask_pixels
}

fn count_fastedge_rows_from_grids(
    gray: &[u8],
    width: usize,
    height: usize,
    y_start: usize,
    y_end: usize,
    tile_backgrounds: &[u32],
    tile_ranges: &[u8],
    tile_mins: &[u8],
    shifted_backgrounds: &[u32],
    shifted_ranges: &[u8],
    shifted_mins: &[u8],
    out_counts: &mut [u8],
    out_tree_y_start: usize,
) -> usize {
    const THRESHOLD: u8 = 6;
    const MIN_RANGE: u8 = 12;

    let shift = MASK_TILE / 2;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let shifted_tw = (width + shift).div_ceil(MASK_TILE);
    let shifted_th = (height + shift).div_ceil(MASK_TILE);
    let tree_cols = width / TREE_TILE;
    let threshold_u32 = THRESHOLD as u32;
    let mut mask_pixels = 0usize;
    let mut y0 = y_start;
    while y0 < y_end {
        let y1 = min(y0 + shift, height).min(y_end);
        let tya = min(y0 / MASK_TILE, th - 1);
        let tyb = min((y0 + shift) / MASK_TILE, shifted_th - 1);
        let mut x0 = 0usize;
        while x0 < width {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / MASK_TILE, tw - 1);
            let txb = min((x0 + shift) / MASK_TILE, shifted_tw - 1);
            let a_index = tya * tw + txa;
            let b_index = tyb * shifted_tw + txb;
            let a_bg = tile_backgrounds[a_index];
            let b_bg = shifted_backgrounds[b_index];
            if tile_ranges[a_index] < MIN_RANGE
                || shifted_ranges[b_index] < MIN_RANGE
                || a_bg < threshold_u32
                || b_bg < threshold_u32
            {
                x0 += shift;
                continue;
            }
            let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
            if tile_mins[a_index] > cutoff || shifted_mins[b_index] > cutoff {
                x0 += shift;
                continue;
            }
            if x1 - x0 == shift && y1 - y0 == shift {
                let counts = count16_quads_le_u8(gray, width, x0, y0, cutoff);
                let base = (y0 / TREE_TILE - out_tree_y_start) * tree_cols + x0 / TREE_TILE;
                out_counts[base] = counts[0] as u8;
                out_counts[base + 1] = counts[1] as u8;
                out_counts[base + tree_cols] = counts[2] as u8;
                out_counts[base + tree_cols + 1] = counts[3] as u8;
                mask_pixels += counts[0] as usize
                    + counts[1] as usize
                    + counts[2] as usize
                    + counts[3] as usize;
            } else {
                let mut sy = y0;
                while sy < y1 {
                    let ey = min(sy + TREE_TILE, y1);
                    let tree_y = sy / TREE_TILE - out_tree_y_start;
                    let mut sx = x0;
                    while sx < x1 {
                        let ex = min(sx + TREE_TILE, x1);
                        let count = count_le_u8(gray, width, sx, ex, sy, ey, cutoff);
                        let index = tree_y * tree_cols + sx / TREE_TILE;
                        out_counts[index] = count as u8;
                        mask_pixels += count as usize;
                        sx += TREE_TILE;
                    }
                    sy += TREE_TILE;
                }
            }
            x0 += shift;
        }
        y0 += shift;
    }
    mask_pixels
}

#[inline(always)]
fn emit_count_le_u8(
    src: &[u8],
    dst: &mut [u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    dst_y_start: usize,
    cutoff: u8,
) -> u16 {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        use std::arch::aarch64::*;

        let cutv = vdupq_n_u8(cutoff);
        let mut count = 0usize;
        for y in y0..y1 {
            let src_row = y * stride;
            let dst_row = (y - dst_y_start) * stride;
            let mut x = x0;
            while x + 16 <= x1 {
                let values = vld1q_u8(src.as_ptr().add(src_row + x));
                let mask = vcleq_u8(values, cutv);
                count += (vaddlvq_u8(mask) as usize) / 255;
                vst1q_u8(dst.as_mut_ptr().add(dst_row + x), mask);
                x += 16;
            }
            while x < x1 {
                if src[src_row + x] <= cutoff {
                    dst[dst_row + x] = 255;
                    count += 1;
                }
                x += 1;
            }
        }
        count as u16
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut count = 0u16;
        for y in y0..y1 {
            let src_row = y * stride;
            let dst_row = (y - dst_y_start) * stride;
            for x in x0..x1 {
                if src[src_row + x] <= cutoff {
                    dst[dst_row + x] = 255;
                    count += 1;
                }
            }
        }
        count
    }
}

#[inline(always)]
fn emit_count16_quads_le_u8(
    src: &[u8],
    dst: &mut [u8],
    stride: usize,
    x0: usize,
    y0: usize,
    dst_y_start: usize,
    cutoff: u8,
) -> [u16; 4] {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        use std::arch::aarch64::*;

        let cutv = vdupq_n_u8(cutoff);
        let mut counts = [0u16; 4];
        for dy in 0..16 {
            let src_row = (y0 + dy) * stride + x0;
            let dst_row = (y0 + dy - dst_y_start) * stride + x0;
            let values = vld1q_u8(src.as_ptr().add(src_row));
            let mask = vcleq_u8(values, cutv);
            vst1q_u8(dst.as_mut_ptr().add(dst_row), mask);
            let left = (vaddlv_u8(vget_low_u8(mask)) / 255) as u16;
            let right = (vaddlv_u8(vget_high_u8(mask)) / 255) as u16;
            let offset = if dy < 8 { 0 } else { 2 };
            counts[offset] += left;
            counts[offset + 1] += right;
        }
        counts
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut counts = [0u16; 4];
        for dy in 0..16 {
            let src_row = (y0 + dy) * stride;
            let dst_row = (y0 + dy - dst_y_start) * stride;
            for dx in 0..16 {
                if src[src_row + x0 + dx] <= cutoff {
                    dst[dst_row + x0 + dx] = 255;
                    let offset = if dy < 8 { 0 } else { 2 };
                    counts[offset + usize::from(dx >= 8)] += 1;
                }
            }
        }
        counts
    }
}

#[allow(clippy::too_many_arguments)]
fn count_fastedge_rows_from_grids_emit_mask(
    gray: &[u8],
    width: usize,
    height: usize,
    y_start: usize,
    y_end: usize,
    tile_backgrounds: &[u32],
    tile_ranges: &[u8],
    tile_mins: &[u8],
    shifted_backgrounds: &[u32],
    shifted_ranges: &[u8],
    shifted_mins: &[u8],
    out_counts: &mut [u8],
    out_tree_y_start: usize,
    out_mask: &mut [u8],
    out_mask_y_start: usize,
) -> usize {
    const THRESHOLD: u8 = 6;
    const MIN_RANGE: u8 = 12;

    let shift = MASK_TILE / 2;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let shifted_tw = (width + shift).div_ceil(MASK_TILE);
    let shifted_th = (height + shift).div_ceil(MASK_TILE);
    let tree_cols = width / TREE_TILE;
    let threshold_u32 = u32::from(THRESHOLD);
    let mut mask_pixels = 0usize;
    let mut y0 = y_start;
    while y0 < y_end {
        let y1 = min(y0 + shift, height).min(y_end);
        let tya = min(y0 / MASK_TILE, th - 1);
        let tyb = min((y0 + shift) / MASK_TILE, shifted_th - 1);
        let mut x0 = 0usize;
        while x0 < width {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / MASK_TILE, tw - 1);
            let txb = min((x0 + shift) / MASK_TILE, shifted_tw - 1);
            let a_index = tya * tw + txa;
            let b_index = tyb * shifted_tw + txb;
            let a_bg = tile_backgrounds[a_index];
            let b_bg = shifted_backgrounds[b_index];
            if tile_ranges[a_index] < MIN_RANGE
                || shifted_ranges[b_index] < MIN_RANGE
                || a_bg < threshold_u32
                || b_bg < threshold_u32
            {
                x0 += shift;
                continue;
            }
            let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
            if tile_mins[a_index] > cutoff || shifted_mins[b_index] > cutoff {
                x0 += shift;
                continue;
            }
            if x1 - x0 == shift && y1 - y0 == shift {
                let counts = emit_count16_quads_le_u8(
                    gray,
                    out_mask,
                    width,
                    x0,
                    y0,
                    out_mask_y_start,
                    cutoff,
                );
                let base = (y0 / TREE_TILE - out_tree_y_start) * tree_cols + x0 / TREE_TILE;
                out_counts[base] = counts[0] as u8;
                out_counts[base + 1] = counts[1] as u8;
                out_counts[base + tree_cols] = counts[2] as u8;
                out_counts[base + tree_cols + 1] = counts[3] as u8;
                mask_pixels += counts
                    .iter()
                    .map(|count| usize::from(*count))
                    .sum::<usize>();
            } else {
                let mut sy = y0;
                while sy < y1 {
                    let ey = min(sy + TREE_TILE, y1);
                    let tree_y = sy / TREE_TILE - out_tree_y_start;
                    let mut sx = x0;
                    while sx < x1 {
                        let ex = min(sx + TREE_TILE, x1);
                        let count = emit_count_le_u8(
                            gray,
                            out_mask,
                            width,
                            sx,
                            ex,
                            sy,
                            ey,
                            out_mask_y_start,
                            cutoff,
                        );
                        let index = tree_y * tree_cols + sx / TREE_TILE;
                        out_counts[index] = count as u8;
                        mask_pixels += usize::from(count);
                        sx += TREE_TILE;
                    }
                    sy += TREE_TILE;
                }
            }
            x0 += shift;
        }
        y0 += shift;
    }
    mask_pixels
}

fn count_fastedge_bands_from_grids(
    gray: &[u8],
    width: usize,
    height: usize,
    band_mod: usize,
    band_stride: usize,
    tile_backgrounds: &[u32],
    tile_ranges: &[u8],
    tile_mins: &[u8],
    shifted_backgrounds: &[u32],
    shifted_ranges: &[u8],
    shifted_mins: &[u8],
    out_counts: &mut [u8],
) -> usize {
    const THRESHOLD: u8 = 6;
    const MIN_RANGE: u8 = 12;

    let shift = MASK_TILE / 2;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let shifted_tw = (width + shift).div_ceil(MASK_TILE);
    let shifted_th = (height + shift).div_ceil(MASK_TILE);
    let tree_cols = width / TREE_TILE;
    let threshold_u32 = THRESHOLD as u32;
    let mut mask_pixels = 0usize;
    let mut y0 = band_mod.saturating_mul(shift);
    let step = band_stride.max(1) * shift;
    while y0 < height {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / MASK_TILE, th - 1);
        let tyb = min((y0 + shift) / MASK_TILE, shifted_th - 1);
        let mut x0 = 0usize;
        while x0 < width {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / MASK_TILE, tw - 1);
            let txb = min((x0 + shift) / MASK_TILE, shifted_tw - 1);
            let a_index = tya * tw + txa;
            let b_index = tyb * shifted_tw + txb;
            let a_bg = tile_backgrounds[a_index];
            let b_bg = shifted_backgrounds[b_index];
            if tile_ranges[a_index] < MIN_RANGE
                || shifted_ranges[b_index] < MIN_RANGE
                || a_bg < threshold_u32
                || b_bg < threshold_u32
            {
                x0 += shift;
                continue;
            }
            let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
            if tile_mins[a_index] > cutoff || shifted_mins[b_index] > cutoff {
                x0 += shift;
                continue;
            }
            if x1 - x0 == shift && y1 - y0 == shift {
                let counts = count16_quads_le_u8(gray, width, x0, y0, cutoff);
                let base = (y0 / TREE_TILE) * tree_cols + x0 / TREE_TILE;
                out_counts[base] = counts[0] as u8;
                out_counts[base + 1] = counts[1] as u8;
                out_counts[base + tree_cols] = counts[2] as u8;
                out_counts[base + tree_cols + 1] = counts[3] as u8;
                mask_pixels += counts[0] as usize
                    + counts[1] as usize
                    + counts[2] as usize
                    + counts[3] as usize;
            } else {
                let mut sy = y0;
                while sy < y1 {
                    let ey = min(sy + TREE_TILE, y1);
                    let tree_y = sy / TREE_TILE;
                    let mut sx = x0;
                    while sx < x1 {
                        let ex = min(sx + TREE_TILE, x1);
                        let count = count_le_u8(gray, width, sx, ex, sy, ey, cutoff);
                        let index = tree_y * tree_cols + sx / TREE_TILE;
                        out_counts[index] = count as u8;
                        mask_pixels += count as usize;
                        sx += TREE_TILE;
                    }
                    sy += TREE_TILE;
                }
            }
            x0 += shift;
        }
        y0 += step;
    }
    mask_pixels
}

fn estimate_balanced_count_split_y(
    width: usize,
    height: usize,
    tile_backgrounds: &[u32],
    tile_ranges: &[u8],
    tile_mins: &[u8],
    shifted_backgrounds: &[u32],
    shifted_ranges: &[u8],
    shifted_mins: &[u8],
) -> usize {
    const THRESHOLD: u8 = 6;
    const MIN_RANGE: u8 = 12;

    let shift = MASK_TILE / 2;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let shifted_tw = (width + shift).div_ceil(MASK_TILE);
    let shifted_th = (height + shift).div_ceil(MASK_TILE);
    let threshold_u32 = THRESHOLD as u32;

    let mut total = 0usize;
    let mut y0 = 0usize;
    while y0 < height {
        let y1 = min(y0 + shift, height);
        let row_pixels = y1 - y0;
        let tya = min(y0 / MASK_TILE, th - 1);
        let tyb = min((y0 + shift) / MASK_TILE, shifted_th - 1);
        let mut x0 = 0usize;
        while x0 < width {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / MASK_TILE, tw - 1);
            let txb = min((x0 + shift) / MASK_TILE, shifted_tw - 1);
            let a_index = tya * tw + txa;
            let b_index = tyb * shifted_tw + txb;
            let a_bg = tile_backgrounds[a_index];
            let b_bg = shifted_backgrounds[b_index];
            if tile_ranges[a_index] >= MIN_RANGE
                && shifted_ranges[b_index] >= MIN_RANGE
                && a_bg >= threshold_u32
                && b_bg >= threshold_u32
            {
                let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
                if tile_mins[a_index] <= cutoff && shifted_mins[b_index] <= cutoff {
                    total += (x1 - x0) * row_pixels;
                }
            }
            x0 += shift;
        }
        y0 += shift;
    }

    if total == 0 {
        return ((height / 2) / shift) * shift;
    }

    let half = total.div_ceil(2);
    let mut acc = 0usize;
    let mut y0 = 0usize;
    while y0 < height {
        let y1 = min(y0 + shift, height);
        let row_pixels = y1 - y0;
        let tya = min(y0 / MASK_TILE, th - 1);
        let tyb = min((y0 + shift) / MASK_TILE, shifted_th - 1);
        let mut row_weight = 0usize;
        let mut x0 = 0usize;
        while x0 < width {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / MASK_TILE, tw - 1);
            let txb = min((x0 + shift) / MASK_TILE, shifted_tw - 1);
            let a_index = tya * tw + txa;
            let b_index = tyb * shifted_tw + txb;
            let a_bg = tile_backgrounds[a_index];
            let b_bg = shifted_backgrounds[b_index];
            if tile_ranges[a_index] >= MIN_RANGE
                && shifted_ranges[b_index] >= MIN_RANGE
                && a_bg >= threshold_u32
                && b_bg >= threshold_u32
            {
                let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
                if tile_mins[a_index] <= cutoff && shifted_mins[b_index] <= cutoff {
                    row_weight += (x1 - x0) * row_pixels;
                }
            }
            x0 += shift;
        }
        acc += row_weight;
        if acc >= half {
            return y1.min(height);
        }
        y0 += shift;
    }
    ((height / 2) / shift) * shift
}

fn run_fastedge_mask_counts_split(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    balanced_split: bool,
    split_percent: usize,
    stripe_split: bool,
) -> usize {
    const RADIUS: usize = 1;

    let width = frame.width;
    let height = frame.height;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let tiles = tw * th;
    let tree_cols = width / TREE_TILE;
    let tree_rows = height / TREE_TILE;
    let shifted_rx = worker.start_shifted(frame);
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    scratch.tile_mins.resize(tiles, 0);
    scratch.tree_count.resize(tree_cols * tree_rows, 0);
    scratch.tree_count.fill(0);
    scratch.mask_ready = false;
    scratch.mask_pixels_cached = 0;

    for ty in 0..th {
        let y0 = ty * MASK_TILE;
        let y1 = min(y0 + MASK_TILE, height);
        for tx in 0..tw {
            let x0 = tx * MASK_TILE;
            let x1 = min(x0 + MASK_TILE, width);
            #[cfg(target_arch = "aarch64")]
            let (sum, tile_min, tile_max) =
                unsafe { neon_tile_stats_u8(&frame.gray, width, x0, x1, y0, y1) };
            #[cfg(not(target_arch = "aarch64"))]
            let (sum, tile_min, tile_max) = {
                let mut sum = 0u32;
                let mut mn = u8::MAX;
                let mut mx = 0u8;
                for y in y0..y1 {
                    for x in x0..x1 {
                        let v = frame.gray[y * width + x];
                        sum += v as u32;
                        mn = mn.min(v);
                        mx = mx.max(v);
                    }
                }
                (sum, mn, mx)
            };
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            let index = ty * tw + tx;
            scratch.tile_means[index] = (sum + n / 2) / n.max(1);
            scratch.tile_mins[index] = tile_min;
            scratch.tile_ranges[index] = tile_max.saturating_sub(tile_min);
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(RADIUS);
        let y1 = min(ty + RADIUS, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(RADIUS);
            let x1 = min(tx + RADIUS, tw - 1);
            let mut sum = 0u32;
            let mut n = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    sum += scratch.tile_means[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.tile_backgrounds[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    let shifted = shifted_rx.recv().expect("shifted grid worker stopped");
    scratch.shifted_backgrounds = shifted.backgrounds;
    scratch.shifted_ranges = shifted.ranges;
    scratch.shifted_mins = shifted.mins;
    let split_y = if balanced_split {
        estimate_balanced_count_split_y(
            width,
            height,
            &scratch.tile_backgrounds,
            &scratch.tile_ranges,
            &scratch.tile_mins,
            &scratch.shifted_backgrounds,
            &scratch.shifted_ranges,
            &scratch.shifted_mins,
        )
    } else {
        let percent = split_percent.clamp(10, 90);
        ((height * percent / 100) / (MASK_TILE / 2)) * (MASK_TILE / 2)
    };
    if split_y == 0 || split_y >= height {
        return count_fastedge_rows_from_grids(
            &frame.gray,
            width,
            height,
            0,
            height,
            &scratch.tile_backgrounds,
            &scratch.tile_ranges,
            &scratch.tile_mins,
            &scratch.shifted_backgrounds,
            &scratch.shifted_ranges,
            &scratch.shifted_mins,
            &mut scratch.tree_count,
            0,
        );
    }

    let tile_backgrounds: Arc<[u32]> = scratch.tile_backgrounds[..tiles].to_vec().into();
    let tile_ranges: Arc<[u8]> = scratch.tile_ranges[..tiles].to_vec().into();
    let tile_mins: Arc<[u8]> = scratch.tile_mins[..tiles].to_vec().into();
    let shifted_backgrounds: Arc<[u32]> = scratch.shifted_backgrounds.clone().into();
    let shifted_ranges: Arc<[u8]> = scratch.shifted_ranges.clone().into();
    let shifted_mins: Arc<[u8]> = scratch.shifted_mins.clone().into();
    if stripe_split {
        let count_rx = worker.start_count_bands(
            frame,
            1,
            2,
            Arc::clone(&tile_backgrounds),
            Arc::clone(&tile_ranges),
            Arc::clone(&tile_mins),
            Arc::clone(&shifted_backgrounds),
            Arc::clone(&shifted_ranges),
            Arc::clone(&shifted_mins),
        );
        let mut mask_pixels = count_fastedge_bands_from_grids(
            &frame.gray,
            width,
            height,
            0,
            2,
            &tile_backgrounds,
            &tile_ranges,
            &tile_mins,
            &shifted_backgrounds,
            &shifted_ranges,
            &shifted_mins,
            &mut scratch.tree_count,
        );
        let worker_counts = count_rx.recv().expect("count bands worker stopped");
        let mut y0 = MASK_TILE / 2;
        while y0 < height {
            let y1 = min(y0 + MASK_TILE / 2, height);
            let tree_y0 = y0 / TREE_TILE;
            let tree_y1 = y1.div_ceil(TREE_TILE).min(tree_rows);
            for tree_y in tree_y0..tree_y1 {
                let row = tree_y * tree_cols;
                scratch.tree_count[row..row + tree_cols]
                    .copy_from_slice(&worker_counts.counts[row..row + tree_cols]);
            }
            y0 += MASK_TILE;
        }
        mask_pixels += worker_counts.mask_pixels;
        return mask_pixels;
    }
    let count_rx = worker.start_count_rows(
        frame,
        split_y,
        height,
        Arc::clone(&tile_backgrounds),
        Arc::clone(&tile_ranges),
        Arc::clone(&tile_mins),
        Arc::clone(&shifted_backgrounds),
        Arc::clone(&shifted_ranges),
        Arc::clone(&shifted_mins),
    );

    let mut mask_pixels = count_fastedge_rows_from_grids(
        &frame.gray,
        width,
        height,
        0,
        split_y,
        &tile_backgrounds,
        &tile_ranges,
        &tile_mins,
        &shifted_backgrounds,
        &shifted_ranges,
        &shifted_mins,
        &mut scratch.tree_count,
        0,
    );
    let worker_counts = count_rx.recv().expect("count rows worker stopped");
    let start = worker_counts.tree_y_start * tree_cols;
    let end = start + worker_counts.counts.len();
    scratch.tree_count[start..end].copy_from_slice(&worker_counts.counts);
    mask_pixels += worker_counts.mask_pixels;
    mask_pixels
}

fn run_fastedge_mask_counts_mask_rows_split(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
) -> usize {
    const RADIUS: usize = 1;

    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let tiles = tw * th;
    let tree_cols = width / TREE_TILE;
    let tree_rows = height / TREE_TILE;
    let shifted_rx = worker.start_shifted(frame);
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    scratch.tile_mins.resize(tiles, 0);
    scratch.tree_count.resize(tree_cols * tree_rows, 0);
    scratch.tree_count.fill(0);
    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);
    scratch.mask_ready = false;
    scratch.mask_pixels_cached = 0;

    for ty in 0..th {
        let y0 = ty * MASK_TILE;
        let y1 = min(y0 + MASK_TILE, height);
        for tx in 0..tw {
            let x0 = tx * MASK_TILE;
            let x1 = min(x0 + MASK_TILE, width);
            #[cfg(target_arch = "aarch64")]
            let (sum, tile_min, tile_max) =
                unsafe { neon_tile_stats_u8(&frame.gray, width, x0, x1, y0, y1) };
            #[cfg(not(target_arch = "aarch64"))]
            let (sum, tile_min, tile_max) = {
                let mut sum = 0u32;
                let mut mn = u8::MAX;
                let mut mx = 0u8;
                for y in y0..y1 {
                    for x in x0..x1 {
                        let value = frame.gray[y * width + x];
                        sum += u32::from(value);
                        mn = mn.min(value);
                        mx = mx.max(value);
                    }
                }
                (sum, mn, mx)
            };
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            let index = ty * tw + tx;
            scratch.tile_means[index] = (sum + n / 2) / n.max(1);
            scratch.tile_mins[index] = tile_min;
            scratch.tile_ranges[index] = tile_max.saturating_sub(tile_min);
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(RADIUS);
        let y1 = min(ty + RADIUS, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(RADIUS);
            let x1 = min(tx + RADIUS, tw - 1);
            let mut sum = 0u32;
            let mut n = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    sum += scratch.tile_means[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.tile_backgrounds[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    let shifted = shifted_rx.recv().expect("shifted grid worker stopped");
    scratch.shifted_backgrounds = shifted.backgrounds;
    scratch.shifted_ranges = shifted.ranges;
    scratch.shifted_mins = shifted.mins;

    let split_y = ((height / 2) / (MASK_TILE / 2)) * (MASK_TILE / 2);
    if split_y == 0 || split_y >= height {
        let mask_pixels = count_fastedge_rows_from_grids_emit_mask(
            &frame.gray,
            width,
            height,
            0,
            height,
            &scratch.tile_backgrounds,
            &scratch.tile_ranges,
            &scratch.tile_mins,
            &scratch.shifted_backgrounds,
            &scratch.shifted_ranges,
            &scratch.shifted_mins,
            &mut scratch.tree_count,
            0,
            &mut scratch.mask,
            0,
        );
        scratch.mask_ready = true;
        scratch.mask_pixels_cached = mask_pixels;
        return mask_pixels;
    }

    let tile_backgrounds: Arc<[u32]> = scratch.tile_backgrounds[..tiles].to_vec().into();
    let tile_ranges: Arc<[u8]> = scratch.tile_ranges[..tiles].to_vec().into();
    let tile_mins: Arc<[u8]> = scratch.tile_mins[..tiles].to_vec().into();
    let shifted_backgrounds: Arc<[u32]> = scratch.shifted_backgrounds.clone().into();
    let shifted_ranges: Arc<[u8]> = scratch.shifted_ranges.clone().into();
    let shifted_mins: Arc<[u8]> = scratch.shifted_mins.clone().into();

    let count_rx = worker.start_count_rows_emit_mask(
        frame,
        split_y,
        height,
        Arc::clone(&tile_backgrounds),
        Arc::clone(&tile_ranges),
        Arc::clone(&tile_mins),
        Arc::clone(&shifted_backgrounds),
        Arc::clone(&shifted_ranges),
        Arc::clone(&shifted_mins),
    );
    let mut mask_pixels = count_fastedge_rows_from_grids_emit_mask(
        &frame.gray,
        width,
        height,
        0,
        split_y,
        &tile_backgrounds,
        &tile_ranges,
        &tile_mins,
        &shifted_backgrounds,
        &shifted_ranges,
        &shifted_mins,
        &mut scratch.tree_count,
        0,
        &mut scratch.mask,
        0,
    );
    let worker_counts = count_rx.recv().expect("count rows worker stopped");
    let start = worker_counts.tree_y_start * tree_cols;
    let end = start + worker_counts.counts.len();
    scratch.tree_count[start..end].copy_from_slice(&worker_counts.counts);
    if !worker_counts.mask_rows.is_empty() {
        let y0 = worker_counts.mask_y_start;
        let dst_start = y0 * width;
        let dst_end = dst_start + worker_counts.mask_rows.len();
        scratch.mask[dst_start..dst_end].copy_from_slice(&worker_counts.mask_rows);
    }
    mask_pixels += worker_counts.mask_pixels;
    scratch.mask_ready = true;
    scratch.mask_pixels_cached = mask_pixels;
    mask_pixels
}

fn run_fastedge_mask_counts_cellstats(frame: &Frame, scratch: &mut Scratch) -> usize {
    const THRESHOLD: u8 = 6;
    const MIN_RANGE: u8 = 12;

    let width = frame.width;
    let height = frame.height;
    let shift = MASK_TILE / 2;
    let tw = width.div_ceil(MASK_TILE);
    let th = height.div_ceil(MASK_TILE);
    let shifted_tw = (width + shift).div_ceil(MASK_TILE);
    let shifted_th = (height + shift).div_ceil(MASK_TILE);
    let tree_cols = width / TREE_TILE;
    let tree_rows = height / TREE_TILE;
    scratch.tree_count.resize(tree_cols * tree_rows, 0);
    scratch.tree_count.fill(0);

    build_fastedge_grids_from_cell16(frame, scratch);

    let threshold_u32 = THRESHOLD as u32;
    let mut mask_pixels = 0usize;
    let mut y0 = 0usize;
    while y0 < height {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / MASK_TILE, th - 1);
        let tyb = min((y0 + shift) / MASK_TILE, shifted_th - 1);
        let mut x0 = 0usize;
        while x0 < width {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / MASK_TILE, tw - 1);
            let txb = min((x0 + shift) / MASK_TILE, shifted_tw - 1);
            let a_index = tya * tw + txa;
            let b_index = tyb * shifted_tw + txb;
            let a_bg = scratch.tile_backgrounds[a_index];
            let b_bg = scratch.shifted_backgrounds[b_index];
            if scratch.tile_ranges[a_index] < MIN_RANGE
                || scratch.shifted_ranges[b_index] < MIN_RANGE
                || a_bg < threshold_u32
                || b_bg < threshold_u32
            {
                x0 += shift;
                continue;
            }
            let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
            if scratch.tile_mins[a_index] > cutoff || scratch.shifted_mins[b_index] > cutoff {
                x0 += shift;
                continue;
            }
            if x1 - x0 == shift && y1 - y0 == shift {
                let counts = count16_quads_le_u8(&frame.gray, width, x0, y0, cutoff);
                let base = (y0 / TREE_TILE) * tree_cols + x0 / TREE_TILE;
                scratch.tree_count[base] = counts[0] as u8;
                scratch.tree_count[base + 1] = counts[1] as u8;
                scratch.tree_count[base + tree_cols] = counts[2] as u8;
                scratch.tree_count[base + tree_cols + 1] = counts[3] as u8;
                mask_pixels += counts[0] as usize
                    + counts[1] as usize
                    + counts[2] as usize
                    + counts[3] as usize;
            } else {
                let mut sy = y0;
                while sy < y1 {
                    let ey = min(sy + TREE_TILE, y1);
                    let tree_y = sy / TREE_TILE;
                    let mut sx = x0;
                    while sx < x1 {
                        let ex = min(sx + TREE_TILE, x1);
                        let count = count_le_u8(&frame.gray, width, sx, ex, sy, ey, cutoff);
                        let index = tree_y * tree_cols + sx / TREE_TILE;
                        scratch.tree_count[index] = count as u8;
                        mask_pixels += count as usize;
                        sx += TREE_TILE;
                    }
                    sy += TREE_TILE;
                }
            }
            x0 += shift;
        }
        y0 += shift;
    }
    mask_pixels
}

#[inline(always)]
fn tile_tree_feature(feature: i16, index: usize, scratch: &Scratch) -> f32 {
    match feature {
        0 => scratch.tree_count[index] as f32,
        1 => scratch.tree_range[index],
        2 => scratch.tree_mean[index],
        3 => scratch.tree_n3[index],
        4 => scratch.tree_n5[index],
        _ => 0.0,
    }
}

#[inline(always)]
fn eval_tile_tree(index: usize, scratch: &Scratch) -> f32 {
    let mut node = 0usize;
    loop {
        let feature = CHEAP_TREE_FEATURE[node];
        if feature < 0 {
            return CHEAP_TREE_PROB_POS[node];
        }
        let value = tile_tree_feature(feature, index, scratch);
        node = if value <= CHEAP_TREE_THRESHOLD[node] {
            CHEAP_TREE_LEFT[node] as usize
        } else {
            CHEAP_TREE_RIGHT[node] as usize
        };
    }
}

#[inline(always)]
fn ensure_tree_gray_stats(index: usize, frame: &Frame, scratch: &mut Scratch, cols: usize) {
    if scratch.tree_stats_ready[index] != 0 {
        return;
    }
    let x0 = (index % cols) * TREE_TILE;
    let y0 = (index / cols) * TREE_TILE;
    #[cfg(target_arch = "aarch64")]
    let (sum, min_value, max_value) =
        unsafe { neon_tile8_stats_u8(&frame.gray, frame.width, x0, y0) };
    #[cfg(not(target_arch = "aarch64"))]
    let (sum, min_value, max_value) = {
        let mut sum = 0u32;
        let mut min_value = u8::MAX;
        let mut max_value = 0u8;
        for yy in 0..TREE_TILE {
            let row = (y0 + yy) * frame.width + x0;
            for xx in 0..TREE_TILE {
                let value = frame.gray[row + xx];
                sum += value as u32;
                min_value = min_value.min(value);
                max_value = max_value.max(value);
            }
        }
        (sum, min_value, max_value)
    };
    scratch.tree_mean[index] = sum as f32 / 64.0;
    scratch.tree_range[index] = max_value.saturating_sub(min_value) as f32;
    scratch.tree_stats_ready[index] = 1;
}

#[inline(always)]
fn tile_tree_feature_lazy(
    feature: i16,
    index: usize,
    frame: &Frame,
    scratch: &mut Scratch,
    cols: usize,
) -> f32 {
    match feature {
        0 => scratch.tree_count[index] as f32,
        1 => {
            ensure_tree_gray_stats(index, frame, scratch, cols);
            scratch.tree_range[index]
        }
        2 => {
            ensure_tree_gray_stats(index, frame, scratch, cols);
            scratch.tree_mean[index]
        }
        3 => scratch.tree_n3[index],
        4 => scratch.tree_n5[index],
        _ => 0.0,
    }
}

#[inline(always)]
fn eval_tile_tree_lazy(index: usize, frame: &Frame, scratch: &mut Scratch, cols: usize) -> f32 {
    let mut node = 0usize;
    loop {
        let feature = CHEAP_TREE_FEATURE[node];
        if feature < 0 {
            return CHEAP_TREE_PROB_POS[node];
        }
        let value = tile_tree_feature_lazy(feature, index, frame, scratch, cols);
        node = if value <= CHEAP_TREE_THRESHOLD[node] {
            CHEAP_TREE_LEFT[node] as usize
        } else {
            CHEAP_TREE_RIGHT[node] as usize
        };
    }
}

#[inline(always)]
fn tile_tree_feature_int(feature: i16, index: usize, scratch: &Scratch) -> i32 {
    match feature {
        0 => scratch.tree_count[index] as i32,
        1 => scratch.tree_range8[index] as i32,
        2 => scratch.tree_sum8[index] as i32,
        3 => scratch.tree_n3_u8[index] as i32,
        4 => scratch.tree_n5_u8[index] as i32,
        _ => 0,
    }
}

#[inline(always)]
fn eval_tile_tree_seed_int(index: usize, scratch: &Scratch) -> u8 {
    let count = scratch.tree_count[index];
    let range8 = scratch.tree_range8[index];
    let sum8 = scratch.tree_sum8[index];
    let n3 = scratch.tree_n3_u8[index];
    let n5 = scratch.tree_n5_u8[index];

    eval_tile_tree_seed_values(count, range8, sum8, n3, n5)
}

#[inline(always)]
fn eval_tile_tree_seed_values(count: u8, range8: u8, sum8: u16, n3: u8, n5: u8) -> u8 {
    if n5 == 0 {
        0
    } else if n5 == 1 {
        u8::from(sum8 <= 1282)
    } else if n5 <= 6 {
        if sum8 <= 1151 {
            u8::from(range8 > 1 || sum8 <= 192)
        } else if range8 <= 63 {
            u8::from(sum8 <= 1407)
        } else {
            u8::from(n3 > 0)
        }
    } else if n5 <= 10 {
        if count <= 2 {
            u8::from(sum8 <= 1791 || n3 == 0)
        } else {
            u8::from(sum8 <= 1535 || range8 > 20)
        }
    } else {
        1
    }
}

#[inline(always)]
fn advance_neighborhood(
    tx: usize,
    cols: usize,
    col3: &[u8],
    col5: &[u8],
    n3: &mut u8,
    n5: &mut u8,
) {
    if tx + 1 < cols {
        if tx >= 1 {
            *n3 -= col3[tx - 1];
        }
        if tx + 2 < cols {
            *n3 += col3[tx + 2];
        }
        if tx >= 2 {
            *n5 -= col5[tx - 2];
        }
        if tx + 3 < cols {
            *n5 += col5[tx + 3];
        }
    }
}

#[inline(always)]
fn seed_gray_kind(count: u8, n3: u8, n5: u8) -> u8 {
    if n5 == 0 || n5 > 10 || (n5 >= 7 && count <= 2 && n3 == 0) {
        0
    } else if n5 == 1 || (n5 >= 7 && count <= 2) {
        1
    } else {
        2
    }
}

#[inline(always)]
fn seed_without_gray(n5: u8) -> u8 {
    u8::from(n5 != 0)
}

#[inline(always)]
fn active_count_at(tree_count: &[u8], cols: usize, row: usize, col: usize) -> u8 {
    u8::from(tree_count[row * cols + col] >= 22)
}

#[inline(always)]
fn count_roi_runs_from_seed_ring(
    seed_ring: &[u8],
    tmp: &mut [u8],
    cols: usize,
    top_slot: Option<usize>,
    mid_slot: usize,
    bottom_slot: Option<usize>,
) -> usize {
    let mid_base = mid_slot * cols;
    let top_base = top_slot.map(|slot| slot * cols);
    let bottom_base = bottom_slot.map(|slot| slot * cols);
    for tx in 0..cols {
        let mut active = seed_ring[mid_base + tx];
        if let Some(base) = top_base {
            active |= seed_ring[base + tx];
        }
        if let Some(base) = bottom_base {
            active |= seed_ring[base + tx];
        }
        tmp[tx] = active;
    }

    let mut roi_count = 0usize;
    let mut in_run = false;
    for tx in 0..cols {
        let mut active = tmp[tx];
        if tx > 0 {
            active |= tmp[tx - 1];
        }
        if tx + 1 < cols {
            active |= tmp[tx + 1];
        }
        if active != 0 {
            if !in_run {
                roi_count += 1;
                in_run = true;
            }
        } else {
            in_run = false;
        }
    }
    roi_count
}

fn run_roi_tree(frame: &Frame, scratch: &mut Scratch) -> usize {
    let width = frame.width;
    let height = frame.height;
    let cols = width / TREE_TILE;
    let rows = height / TREE_TILE;
    let tiles = cols * rows;
    scratch.tree_count.resize(tiles, 0);
    scratch.tree_mean.resize(tiles, 0.0);
    scratch.tree_range.resize(tiles, 0.0);
    scratch.tree_n3.resize(tiles, 0.0);
    scratch.tree_n5.resize(tiles, 0.0);
    scratch.tree_col3.resize(cols, 0);
    scratch.tree_col5.resize(cols, 0);
    scratch.tree_active.resize(tiles, 0);
    scratch.tree_seed.resize(tiles, 0);
    scratch.tree_tmp.resize(tiles, 0);

    for ty in 0..rows {
        for tx in 0..cols {
            let x0 = tx * TREE_TILE;
            let y0 = ty * TREE_TILE;
            let mut sum = 0u32;
            let mut min_value = u8::MAX;
            let mut max_value = 0u8;
            let mut mask_count = 0u16;
            for yy in 0..TREE_TILE {
                let row = (y0 + yy) * width + x0;
                for xx in 0..TREE_TILE {
                    let value = frame.gray[row + xx];
                    sum += value as u32;
                    min_value = min_value.min(value);
                    max_value = max_value.max(value);
                    if scratch.mask[row + xx] != 0 {
                        mask_count += 1;
                    }
                }
            }
            let index = ty * cols + tx;
            scratch.tree_count[index] = mask_count as u8;
            scratch.tree_mean[index] = sum as f32 / 64.0;
            scratch.tree_range[index] = max_value.saturating_sub(min_value) as f32;
            scratch.tree_active[index] = u8::from(mask_count >= 22);
        }
    }

    for ty in 0..rows {
        for tx in 0..cols {
            let index = ty * cols + tx;
            let y3_0 = ty.saturating_sub(1);
            let y3_1 = min(ty + 1, rows - 1);
            let x3_0 = tx.saturating_sub(1);
            let x3_1 = min(tx + 1, cols - 1);
            let y5_0 = ty.saturating_sub(2);
            let y5_1 = min(ty + 2, rows - 1);
            let x5_0 = tx.saturating_sub(2);
            let x5_1 = min(tx + 2, cols - 1);
            let mut n3 = 0.0;
            for yy in y3_0..=y3_1 {
                for xx in x3_0..=x3_1 {
                    n3 += scratch.tree_active[yy * cols + xx] as f32;
                }
            }
            let mut n5 = 0.0;
            for yy in y5_0..=y5_1 {
                for xx in x5_0..=x5_1 {
                    n5 += scratch.tree_active[yy * cols + xx] as f32;
                }
            }
            scratch.tree_n3[index] = n3;
            scratch.tree_n5[index] = n5;
        }
    }

    for index in 0..tiles {
        scratch.tree_seed[index] = u8::from(eval_tile_tree(index, scratch) >= 0.4);
    }

    let mut roi_count = 0usize;
    for ty in 0..rows {
        for tx in 0..cols {
            let y0 = ty.saturating_sub(1);
            let y1 = min(ty + 1, rows - 1);
            let mut active = 0u8;
            for yy in y0..=y1 {
                active |= scratch.tree_seed[yy * cols + tx];
            }
            scratch.tree_col3[tx] = active;
        }

        let mut in_run = false;
        for tx in 0..cols {
            let mut active = scratch.tree_col3[tx];
            if tx > 0 {
                active |= scratch.tree_col3[tx - 1];
            }
            if tx + 1 < cols {
                active |= scratch.tree_col3[tx + 1];
            }
            if active != 0 {
                if !in_run {
                    roi_count += 1;
                    in_run = true;
                }
            } else {
                in_run = false;
            }
        }
    }
    roi_count
}

fn run_roi_tree_from_counts(frame: &Frame, scratch: &mut Scratch) -> usize {
    let width = frame.width;
    let height = frame.height;
    let cols = width / TREE_TILE;
    let rows = height / TREE_TILE;
    scratch.tree_col3.resize(cols, 0);
    scratch.tree_col5.resize(cols, 0);
    scratch.tree_seed.resize(cols * 3, 0);
    scratch.tree_tmp.resize(cols, 0);

    if cols == 0 || rows == 0 {
        return 0;
    }

    for tx in 0..cols {
        let mut c3 = active_count_at(&scratch.tree_count, cols, 0, tx);
        if rows > 1 {
            c3 += active_count_at(&scratch.tree_count, cols, 1, tx);
        }
        scratch.tree_col3[tx] = c3;

        let mut c5 = c3;
        if rows > 2 {
            c5 += active_count_at(&scratch.tree_count, cols, 2, tx);
        }
        scratch.tree_col5[tx] = c5;
    }

    let mut roi_count = 0usize;
    for ty in 0..rows {
        if ty > 0 {
            for tx in 0..cols {
                if ty >= 2 {
                    scratch.tree_col3[tx] -= active_count_at(&scratch.tree_count, cols, ty - 2, tx);
                }
                if ty + 1 < rows {
                    scratch.tree_col3[tx] += active_count_at(&scratch.tree_count, cols, ty + 1, tx);
                }
                if ty >= 3 {
                    scratch.tree_col5[tx] -= active_count_at(&scratch.tree_count, cols, ty - 3, tx);
                }
                if ty + 2 < rows {
                    scratch.tree_col5[tx] += active_count_at(&scratch.tree_count, cols, ty + 2, tx);
                }
            }
        }

        let row_base = ty * cols;
        let seed_base = (ty % 3) * cols;
        let mut n3 = scratch.tree_col3[0];
        if cols > 1 {
            n3 += scratch.tree_col3[1];
        }
        let mut n5 = scratch.tree_col5[0];
        if cols > 1 {
            n5 += scratch.tree_col5[1];
        }
        if cols > 2 {
            n5 += scratch.tree_col5[2];
        }

        #[cfg(target_arch = "aarch64")]
        unsafe {
            let y0 = ty * TREE_TILE;
            let mut tx = 0usize;
            while tx + 1 < cols {
                let index = row_base + tx;
                let left_count = scratch.tree_count[index];
                let right_count = scratch.tree_count[index + 1];
                let left_n3 = n3;
                let left_n5 = n5;
                advance_neighborhood(
                    tx,
                    cols,
                    &scratch.tree_col3,
                    &scratch.tree_col5,
                    &mut n3,
                    &mut n5,
                );
                let right_n3 = n3;
                let right_n5 = n5;
                let left_kind = seed_gray_kind(left_count, left_n3, left_n5);
                let right_kind = seed_gray_kind(right_count, right_n3, right_n5);
                let mut left_seed = seed_without_gray(left_n5);
                let mut right_seed = seed_without_gray(right_n5);

                if left_kind == 2 || right_kind == 2 {
                    let x0 = tx * TREE_TILE;
                    let (sums, mins, maxs) = neon_tile8_pair_stats_u8(&frame.gray, width, x0, y0);
                    if left_kind == 2 {
                        left_seed = eval_tile_tree_seed_values(
                            left_count,
                            maxs[0].saturating_sub(mins[0]),
                            sums[0],
                            left_n3,
                            left_n5,
                        );
                    } else if left_kind == 1 {
                        left_seed =
                            eval_tile_tree_seed_values(left_count, 0, sums[0], left_n3, left_n5);
                    }
                    if right_kind == 2 {
                        right_seed = eval_tile_tree_seed_values(
                            right_count,
                            maxs[1].saturating_sub(mins[1]),
                            sums[1],
                            right_n3,
                            right_n5,
                        );
                    } else if right_kind == 1 {
                        right_seed =
                            eval_tile_tree_seed_values(right_count, 0, sums[1], right_n3, right_n5);
                    }
                } else if left_kind == 1 || right_kind == 1 {
                    let x0 = tx * TREE_TILE;
                    let sums = neon_tile8_pair_sum_u8(&frame.gray, width, x0, y0);
                    if left_kind == 1 {
                        left_seed =
                            eval_tile_tree_seed_values(left_count, 0, sums[0], left_n3, left_n5);
                    }
                    if right_kind == 1 {
                        right_seed =
                            eval_tile_tree_seed_values(right_count, 0, sums[1], right_n3, right_n5);
                    }
                }
                scratch.tree_seed[seed_base + tx] = left_seed;
                scratch.tree_seed[seed_base + tx + 1] = right_seed;
                advance_neighborhood(
                    tx + 1,
                    cols,
                    &scratch.tree_col3,
                    &scratch.tree_col5,
                    &mut n3,
                    &mut n5,
                );
                tx += 2;
            }
            if tx < cols {
                let index = row_base + tx;
                let count = scratch.tree_count[index];
                let kind = seed_gray_kind(count, n3, n5);
                let seed = if kind == 0 {
                    seed_without_gray(n5)
                } else if kind == 1 {
                    let x0 = tx * TREE_TILE;
                    let sum = neon_tile8_sum_u8(&frame.gray, width, x0, y0);
                    eval_tile_tree_seed_values(count, 0, sum, n3, n5)
                } else {
                    let x0 = tx * TREE_TILE;
                    let (sum, min_value, max_value) =
                        neon_tile8_stats_u8(&frame.gray, width, x0, y0);
                    eval_tile_tree_seed_values(
                        count,
                        max_value.saturating_sub(min_value),
                        sum as u16,
                        n3,
                        n5,
                    )
                };
                scratch.tree_seed[seed_base + tx] = seed;
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            for tx in 0..cols {
                let index = row_base + tx;
                let count = scratch.tree_count[index];
                let kind = seed_gray_kind(count, n3, n5);
                let seed = if kind == 0 {
                    seed_without_gray(n5)
                } else if kind == 1 {
                    let x0 = tx * TREE_TILE;
                    let y0 = ty * TREE_TILE;
                    let mut sum = 0u32;
                    for yy in 0..TREE_TILE {
                        let row = (y0 + yy) * width + x0;
                        for xx in 0..TREE_TILE {
                            sum += frame.gray[row + xx] as u32;
                        }
                    }
                    eval_tile_tree_seed_values(count, 0, sum as u16, n3, n5)
                } else {
                    let x0 = tx * TREE_TILE;
                    let y0 = ty * TREE_TILE;
                    let mut sum = 0u32;
                    let mut min_value = u8::MAX;
                    let mut max_value = 0u8;
                    for yy in 0..TREE_TILE {
                        let row = (y0 + yy) * width + x0;
                        for xx in 0..TREE_TILE {
                            let value = frame.gray[row + xx];
                            sum += value as u32;
                            min_value = min_value.min(value);
                            max_value = max_value.max(value);
                        }
                    }
                    eval_tile_tree_seed_values(
                        count,
                        max_value.saturating_sub(min_value),
                        sum as u16,
                        n3,
                        n5,
                    )
                };
                scratch.tree_seed[seed_base + tx] = seed;
                advance_neighborhood(
                    tx,
                    cols,
                    &scratch.tree_col3,
                    &scratch.tree_col5,
                    &mut n3,
                    &mut n5,
                );
            }
        }

        if ty == 1 {
            roi_count += count_roi_runs_from_seed_ring(
                &scratch.tree_seed,
                &mut scratch.tree_tmp,
                cols,
                None,
                0,
                Some(1),
            );
        } else if ty >= 2 {
            roi_count += count_roi_runs_from_seed_ring(
                &scratch.tree_seed,
                &mut scratch.tree_tmp,
                cols,
                Some((ty - 2) % 3),
                (ty - 1) % 3,
                Some(ty % 3),
            );
        }
    }

    if rows == 1 {
        roi_count += count_roi_runs_from_seed_ring(
            &scratch.tree_seed,
            &mut scratch.tree_tmp,
            cols,
            None,
            0,
            None,
        );
    } else {
        roi_count += count_roi_runs_from_seed_ring(
            &scratch.tree_seed,
            &mut scratch.tree_tmp,
            cols,
            Some((rows - 2) % 3),
            (rows - 1) % 3,
            None,
        );
    }
    roi_count
}

fn roi_box_area(b: RoiBox) -> usize {
    b.x1.saturating_sub(b.x0) * b.y1.saturating_sub(b.y0)
}

fn roi_intersection_area(a: RoiBox, b: RoiBox) -> usize {
    let x0 = a.x0.max(b.x0);
    let y0 = a.y0.max(b.y0);
    let x1 = a.x1.min(b.x1);
    let y1 = a.y1.min(b.y1);
    x1.saturating_sub(x0) * y1.saturating_sub(y0)
}

fn roi_union(a: RoiBox, b: RoiBox) -> RoiBox {
    RoiBox {
        x0: a.x0.min(b.x0),
        y0: a.y0.min(b.y0),
        x1: a.x1.max(b.x1),
        y1: a.y1.max(b.y1),
    }
}

fn clamp_roi_box(
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    width: usize,
    height: usize,
    pad: usize,
) -> Option<RoiBox> {
    let b = RoiBox {
        x0: x0.saturating_sub(pad),
        y0: y0.saturating_sub(pad),
        x1: (x1 + pad).min(width),
        y1: (y1 + pad).min(height),
    };
    (b.x1 > b.x0 && b.y1 > b.y0).then_some(b)
}

fn build_counts_from_mask(frame: &Frame, scratch: &mut Scratch) -> usize {
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    scratch.tree_count.resize(cols * rows, 0);
    let mut mask_pixels = 0usize;
    for ty in 0..rows {
        for tx in 0..cols {
            let x0 = tx * TREE_TILE;
            let y0 = ty * TREE_TILE;
            let mut count = 0u8;
            for yy in 0..TREE_TILE {
                let row = (y0 + yy) * frame.width + x0;
                for xx in 0..TREE_TILE {
                    count += u8::from(scratch.mask[row + xx] != 0);
                }
            }
            scratch.tree_count[ty * cols + tx] = count;
            mask_pixels += count as usize;
        }
    }
    mask_pixels
}

fn morph_dilate3(src: &[u8], dst: &mut [u8], width: usize, height: usize) {
    dst.fill(0);
    for y in 0..height {
        let y0 = y.saturating_sub(1);
        let y1 = (y + 1).min(height - 1);
        for x in 0..width {
            let x0 = x.saturating_sub(1);
            let x1 = (x + 1).min(width - 1);
            let mut any = 0u8;
            'neighbors: for yy in y0..=y1 {
                let row = yy * width;
                for xx in x0..=x1 {
                    if src[row + xx] != 0 {
                        any = 255;
                        break 'neighbors;
                    }
                }
            }
            dst[y * width + x] = any;
        }
    }
}

fn morph_erode3(src: &[u8], dst: &mut [u8], width: usize, height: usize) {
    dst.fill(0);
    if width < 3 || height < 3 {
        return;
    }
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let mut all = true;
            'neighbors: for yy in y - 1..=y + 1 {
                let row = yy * width;
                for xx in x - 1..=x + 1 {
                    if src[row + xx] == 0 {
                        all = false;
                        break 'neighbors;
                    }
                }
            }
            dst[y * width + x] = if all { 255 } else { 0 };
        }
    }
}

#[derive(Clone, Copy)]
struct PixelRun {
    y: usize,
    x0: usize,
    x1: usize,
    label: usize,
}

fn uf_find(parent: &mut [usize], mut x: usize) -> usize {
    let mut root = x;
    while parent[root] != root {
        root = parent[root];
    }
    while parent[x] != x {
        let next = parent[x];
        parent[x] = root;
        x = next;
    }
    root
}

fn uf_union(parent: &mut [usize], a: usize, b: usize) {
    let ra = uf_find(parent, a);
    let rb = uf_find(parent, b);
    if ra != rb {
        parent[rb] = ra;
    }
}

fn pixel_component_boxes_from_prepared(mask: &[u8], width: usize, height: usize) -> Vec<RoiBox> {
    let mut parent: Vec<usize> = Vec::new();
    let mut runs: Vec<PixelRun> = Vec::new();
    let mut prev: Vec<PixelRun> = Vec::new();
    let mut cur: Vec<PixelRun> = Vec::new();

    for y in 0..height {
        cur.clear();
        let row = y * width;
        let mut x = 0usize;
        while x < width {
            while x < width && mask[row + x] == 0 {
                x += 1;
            }
            if x >= width {
                break;
            }
            let x0 = x;
            while x < width && mask[row + x] != 0 {
                x += 1;
            }
            let label = parent.len();
            parent.push(label);
            let run = PixelRun {
                y,
                x0,
                x1: x,
                label,
            };
            for p in &prev {
                if p.x1 >= x0.saturating_sub(1) && p.x0 <= x {
                    uf_union(&mut parent, label, p.label);
                }
            }
            cur.push(run);
            runs.push(run);
        }
        std::mem::swap(&mut prev, &mut cur);
    }

    let mut root_to_index = vec![usize::MAX; parent.len()];
    let mut boxes: Vec<RoiBox> = Vec::new();
    let mut areas: Vec<usize> = Vec::new();
    for run in runs {
        let root = uf_find(&mut parent, run.label);
        let index = if root_to_index[root] == usize::MAX {
            root_to_index[root] = boxes.len();
            boxes.push(RoiBox {
                x0: run.x0,
                y0: run.y,
                x1: run.x1,
                y1: run.y + 1,
            });
            areas.push(0);
            boxes.len() - 1
        } else {
            root_to_index[root]
        };
        let b = &mut boxes[index];
        b.x0 = b.x0.min(run.x0);
        b.x1 = b.x1.max(run.x1);
        b.y0 = b.y0.min(run.y);
        b.y1 = b.y1.max(run.y + 1);
        areas[index] += run.x1 - run.x0;
    }

    boxes
        .into_iter()
        .zip(areas)
        .filter_map(|(b, area)| {
            let side_ok = b.x1 - b.x0 >= 6 && b.y1 - b.y0 >= 6;
            if area >= 48 && side_ok {
                clamp_roi_box(b.x0, b.y0, b.x1, b.y1, width, height, 4)
            } else {
                None
            }
        })
        .collect()
}

fn pixel_component_boxes_gap16(frame: &Frame, scratch: &mut Scratch) -> Vec<RoiBox> {
    let pixels = frame.width * frame.height;
    scratch.morph_a.resize(pixels, 0);
    scratch.morph_b.resize(pixels, 0);
    for (dst, src) in scratch.morph_a.iter_mut().zip(&scratch.mask) {
        *dst = if *src != 0 { 255 } else { 0 };
    }
    for _ in 0..3 {
        morph_dilate3(
            &scratch.morph_a,
            &mut scratch.morph_b,
            frame.width,
            frame.height,
        );
        std::mem::swap(&mut scratch.morph_a, &mut scratch.morph_b);
    }
    for _ in 0..3 {
        morph_erode3(
            &scratch.morph_a,
            &mut scratch.morph_b,
            frame.width,
            frame.height,
        );
        std::mem::swap(&mut scratch.morph_a, &mut scratch.morph_b);
    }
    for _ in 0..3 {
        morph_dilate3(
            &scratch.morph_a,
            &mut scratch.morph_b,
            frame.width,
            frame.height,
        );
        std::mem::swap(&mut scratch.morph_a, &mut scratch.morph_b);
    }
    pixel_component_boxes_from_prepared(&scratch.morph_a, frame.width, frame.height)
}

fn active_count_in(
    active: &[u8],
    cols: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> usize {
    let mut n = 0usize;
    for y in y0..y1 {
        for x in x0..x1 {
            n += usize::from(active[y * cols + x] != 0);
        }
    }
    n
}

fn best_split(
    values: &[u32],
    min_part: usize,
    valley_frac_num: u32,
    valley_frac_den: u32,
) -> Option<usize> {
    if values.len() < min_part * 2 + 1 {
        return None;
    }
    let total: u32 = values.iter().sum();
    if total == 0 {
        return None;
    }
    let mut best_index = min_part;
    let mut best_value = values[min_part];
    for (index, value) in values
        .iter()
        .enumerate()
        .take(values.len() - min_part)
        .skip(min_part + 1)
    {
        if *value < best_value {
            best_value = *value;
            best_index = index;
        }
    }
    if best_value
        .saturating_mul(values.len() as u32)
        .saturating_mul(valley_frac_den)
        <= total.saturating_mul(valley_frac_num)
    {
        Some(best_index)
    } else {
        None
    }
}

fn forced_split(
    values: &[u32],
    min_part: usize,
    max_span: usize,
    valley_frac_num: u32,
    valley_frac_den: u32,
) -> Option<(usize, f64)> {
    if values.len() < min_part * 2 + 1 {
        return None;
    }
    let total: u32 = values.iter().sum();
    if total == 0 {
        return None;
    }
    let mut best_index = min_part;
    let mut best_value = values[min_part];
    for (index, value) in values
        .iter()
        .enumerate()
        .take(values.len() - min_part)
        .skip(min_part + 1)
    {
        if *value < best_value {
            best_value = *value;
            best_index = index;
        }
    }
    if best_value
        .saturating_mul(values.len() as u32)
        .saturating_mul(valley_frac_den)
        <= total.saturating_mul(valley_frac_num)
    {
        return Some((
            best_index,
            best_value as f64 * values.len() as f64 / total as f64,
        ));
    }
    if values.len() <= max_span {
        return None;
    }
    let center = values.len() / 2;
    let half = 2usize.max(max_span / 4);
    let lo = min_part.max(center.saturating_sub(half));
    let hi = (values.len() - min_part).min(center + half + 1);
    if lo >= hi {
        return None;
    }
    let mut forced_index = lo;
    let mut forced_value = values[lo];
    for (offset, value) in values[lo..hi].iter().enumerate().skip(1) {
        if *value < forced_value {
            forced_value = *value;
            forced_index = lo + offset;
        }
    }
    Some((
        forced_index,
        forced_value as f64 * values.len() as f64 / total as f64,
    ))
}

fn valley_split(
    values: &[u32],
    min_part: usize,
    valley_frac_num: u32,
    valley_frac_den: u32,
) -> Option<(usize, f64)> {
    if values.len() < min_part * 2 + 1 {
        return None;
    }
    let total: u32 = values.iter().sum();
    if total == 0 {
        return None;
    }
    let mut best_index = min_part;
    let mut best_value = values[min_part];
    for (index, value) in values
        .iter()
        .enumerate()
        .take(values.len() - min_part)
        .skip(min_part + 1)
    {
        if *value < best_value {
            best_value = *value;
            best_index = index;
        }
    }
    if best_value
        .saturating_mul(values.len() as u32)
        .saturating_mul(valley_frac_den)
        <= total.saturating_mul(valley_frac_num)
    {
        Some((
            best_index,
            best_value as f64 * values.len() as f64 / total as f64,
        ))
    } else {
        None
    }
}

struct SplitCtx<'a> {
    active: &'a [u8],
    counts: &'a [u8],
    cols: usize,
    width: usize,
    height: usize,
}

fn recurse_split_boxes(
    ctx: &SplitCtx<'_>,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    depth: usize,
    out: &mut Vec<RoiBox>,
) {
    if active_count_in(ctx.active, ctx.cols, x0, y0, x1, y1) == 0 {
        return;
    }
    let tw = x1 - x0;
    let th = y1 - y0;
    let too_big = tw > 20 || th > 20 || tw * th > 220;
    if !too_big || depth >= 8 {
        if let Some(b) = clamp_roi_box(
            x0 * TREE_TILE,
            y0 * TREE_TILE,
            x1 * TREE_TILE,
            y1 * TREE_TILE,
            ctx.width,
            ctx.height,
            4,
        ) {
            out.push(b);
        }
        return;
    }

    let mut col_values = vec![0u32; tw];
    let mut row_values = vec![0u32; th];
    for y in y0..y1 {
        for x in x0..x1 {
            let value = ctx.counts[y * ctx.cols + x] as u32;
            col_values[x - x0] += value;
            row_values[y - y0] += value;
        }
    }
    let col_min_part = 3usize.max(6usize.min(tw / 4));
    let row_min_part = 3usize.max(6usize.min(th / 4));
    let col_split = best_split(&col_values, col_min_part, 30, 100);
    let row_split = best_split(&row_values, row_min_part, 30, 100);

    match (col_split, row_split) {
        (Some(cx), Some(ry)) => {
            let col_total: u32 = col_values.iter().sum();
            let row_total: u32 = row_values.iter().sum();
            let col_scaled = col_values[cx]
                .saturating_mul(col_values.len() as u32)
                .saturating_mul(row_total.max(1));
            let row_scaled = row_values[ry]
                .saturating_mul(row_values.len() as u32)
                .saturating_mul(col_total.max(1));
            if col_scaled <= row_scaled {
                recurse_split_boxes(ctx, x0, y0, x0 + cx, y1, depth + 1, out);
                recurse_split_boxes(ctx, x0 + cx, y0, x1, y1, depth + 1, out);
            } else {
                recurse_split_boxes(ctx, x0, y0, x1, y0 + ry, depth + 1, out);
                recurse_split_boxes(ctx, x0, y0 + ry, x1, y1, depth + 1, out);
            }
        }
        (Some(cx), None) => {
            recurse_split_boxes(ctx, x0, y0, x0 + cx, y1, depth + 1, out);
            recurse_split_boxes(ctx, x0 + cx, y0, x1, y1, depth + 1, out);
        }
        (None, Some(ry)) => {
            recurse_split_boxes(ctx, x0, y0, x1, y0 + ry, depth + 1, out);
            recurse_split_boxes(ctx, x0, y0 + ry, x1, y1, depth + 1, out);
        }
        (None, None) => {
            if let Some(b) = clamp_roi_box(
                x0 * TREE_TILE,
                y0 * TREE_TILE,
                x1 * TREE_TILE,
                y1 * TREE_TILE,
                ctx.width,
                ctx.height,
                4,
            ) {
                out.push(b);
            }
        }
    }
}

fn split_projection_boxes_gap16(frame: &Frame, scratch: &mut Scratch) -> Vec<RoiBox> {
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    let tiles = cols * rows;
    scratch.split_active.resize(tiles, 0);
    scratch.split_seen.resize(tiles, 0);
    scratch.split_stack.clear();
    for index in 0..tiles {
        scratch.split_active[index] = u8::from(scratch.tree_count[index] >= 16);
        scratch.split_seen[index] = 0;
    }

    let mut out = Vec::new();
    for index in 0..tiles {
        if scratch.split_active[index] == 0 || scratch.split_seen[index] != 0 {
            continue;
        }
        scratch.split_seen[index] = 1;
        scratch.split_stack.push(index);
        let mut min_x = index % cols;
        let mut max_x = min_x;
        let mut min_y = index / cols;
        let mut max_y = min_y;
        while let Some(current) = scratch.split_stack.pop() {
            let x = current % cols;
            let y = current / cols;
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
            if x > 0 {
                let next = current - 1;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if x + 1 < cols {
                let next = current + 1;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if y > 0 {
                let next = current - cols;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if y + 1 < rows {
                let next = current + cols;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
        }
        let ctx = SplitCtx {
            active: &scratch.split_active,
            counts: &scratch.tree_count,
            cols,
            width: frame.width,
            height: frame.height,
        };
        recurse_split_boxes(&ctx, min_x, min_y, max_x + 1, max_y + 1, 0, &mut out);
    }
    out
}

fn recurse_countgrid_boxes(
    ctx: &SplitCtx<'_>,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    depth: usize,
    out: &mut Vec<RoiBox>,
) {
    if active_count_in(ctx.active, ctx.cols, x0, y0, x1, y1) == 0 {
        return;
    }
    let tw = x1 - x0;
    let th = y1 - y0;
    let too_big = tw > 16 || th > 16 || tw * th > 180;
    if !too_big || depth >= 10 {
        if let Some(b) = clamp_roi_box(
            x0 * TREE_TILE,
            y0 * TREE_TILE,
            x1 * TREE_TILE,
            y1 * TREE_TILE,
            ctx.width,
            ctx.height,
            8,
        ) {
            out.push(b);
        }
        return;
    }

    let mut col_values = vec![0u32; tw];
    let mut row_values = vec![0u32; th];
    for y in y0..y1 {
        for x in x0..x1 {
            let value = ctx.counts[y * ctx.cols + x] as u32;
            col_values[x - x0] += value;
            row_values[y - y0] += value;
        }
    }
    let col_min_part = 3usize.max(6usize.min(tw / 4));
    let row_min_part = 3usize.max(6usize.min(th / 4));
    let col_split = forced_split(&col_values, col_min_part, 16, 70, 100);
    let row_split = forced_split(&row_values, row_min_part, 16, 70, 100);

    match (col_split, row_split) {
        (Some((cx, col_ratio)), Some((ry, row_ratio))) => {
            let long_x = tw as f64 / 16.0;
            let long_y = th as f64 / 16.0;
            if col_ratio / long_x.max(1.0) <= row_ratio / long_y.max(1.0) {
                recurse_countgrid_boxes(ctx, x0, y0, x0 + cx, y1, depth + 1, out);
                recurse_countgrid_boxes(ctx, x0 + cx, y0, x1, y1, depth + 1, out);
            } else {
                recurse_countgrid_boxes(ctx, x0, y0, x1, y0 + ry, depth + 1, out);
                recurse_countgrid_boxes(ctx, x0, y0 + ry, x1, y1, depth + 1, out);
            }
        }
        (Some((cx, _)), None) => {
            recurse_countgrid_boxes(ctx, x0, y0, x0 + cx, y1, depth + 1, out);
            recurse_countgrid_boxes(ctx, x0 + cx, y0, x1, y1, depth + 1, out);
        }
        (None, Some((ry, _))) => {
            recurse_countgrid_boxes(ctx, x0, y0, x1, y0 + ry, depth + 1, out);
            recurse_countgrid_boxes(ctx, x0, y0 + ry, x1, y1, depth + 1, out);
        }
        (None, None) => {
            if let Some(b) = clamp_roi_box(
                x0 * TREE_TILE,
                y0 * TREE_TILE,
                x1 * TREE_TILE,
                y1 * TREE_TILE,
                ctx.width,
                ctx.height,
                8,
            ) {
                out.push(b);
            }
        }
    }
}

fn countgrid_projection_boxes(frame: &Frame, scratch: &mut Scratch) -> Vec<RoiBox> {
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    let tiles = cols * rows;
    scratch.split_active.resize(tiles, 0);
    scratch.split_seen.resize(tiles, 0);
    scratch.split_stack.clear();
    for index in 0..tiles {
        scratch.split_active[index] = u8::from(scratch.tree_count[index] >= 20);
        scratch.split_seen[index] = 0;
    }

    let mut out = Vec::new();
    for index in 0..tiles {
        if scratch.split_active[index] == 0 || scratch.split_seen[index] != 0 {
            continue;
        }
        scratch.split_seen[index] = 1;
        scratch.split_stack.push(index);
        let mut min_x = index % cols;
        let mut max_x = min_x;
        let mut min_y = index / cols;
        let mut max_y = min_y;
        while let Some(current) = scratch.split_stack.pop() {
            let x = current % cols;
            let y = current / cols;
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
            if x > 0 {
                let next = current - 1;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if x + 1 < cols {
                let next = current + 1;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if y > 0 {
                let next = current - cols;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if y + 1 < rows {
                let next = current + cols;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
        }
        let ctx = SplitCtx {
            active: &scratch.split_active,
            counts: &scratch.tree_count,
            cols,
            width: frame.width,
            height: frame.height,
        };
        recurse_countgrid_boxes(&ctx, min_x, min_y, max_x + 1, max_y + 1, 0, &mut out);
    }
    out
}

fn recurse_countgrid_hyst_boxes(
    ctx: &SplitCtx<'_>,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    depth: usize,
    out: &mut Vec<RoiBox>,
) {
    if active_count_in(ctx.active, ctx.cols, x0, y0, x1, y1) == 0 {
        return;
    }
    let tw = x1 - x0;
    let th = y1 - y0;
    let too_big = tw > 20 || th > 20 || tw * th > 260;
    if !too_big || depth >= 10 {
        if let Some(b) = clamp_roi_box(
            x0 * TREE_TILE,
            y0 * TREE_TILE,
            x1 * TREE_TILE,
            y1 * TREE_TILE,
            ctx.width,
            ctx.height,
            6,
        ) {
            out.push(b);
        }
        return;
    }

    let mut col_values = vec![0u32; tw];
    let mut row_values = vec![0u32; th];
    for y in y0..y1 {
        for x in x0..x1 {
            let value = ctx.counts[y * ctx.cols + x] as u32;
            col_values[x - x0] += value;
            row_values[y - y0] += value;
        }
    }
    let col_min_part = 3usize.max(6usize.min(tw / 4));
    let row_min_part = 3usize.max(6usize.min(th / 4));
    let col_split = forced_split(&col_values, col_min_part, 20, 75, 100);
    let row_split = forced_split(&row_values, row_min_part, 20, 75, 100);

    match (col_split, row_split) {
        (Some((cx, col_ratio)), Some((ry, row_ratio))) => {
            let long_x = tw as f64 / 20.0;
            let long_y = th as f64 / 20.0;
            if col_ratio / long_x.max(1.0) <= row_ratio / long_y.max(1.0) {
                recurse_countgrid_hyst_boxes(ctx, x0, y0, x0 + cx, y1, depth + 1, out);
                recurse_countgrid_hyst_boxes(ctx, x0 + cx, y0, x1, y1, depth + 1, out);
            } else {
                recurse_countgrid_hyst_boxes(ctx, x0, y0, x1, y0 + ry, depth + 1, out);
                recurse_countgrid_hyst_boxes(ctx, x0, y0 + ry, x1, y1, depth + 1, out);
            }
        }
        (Some((cx, _)), None) => {
            recurse_countgrid_hyst_boxes(ctx, x0, y0, x0 + cx, y1, depth + 1, out);
            recurse_countgrid_hyst_boxes(ctx, x0 + cx, y0, x1, y1, depth + 1, out);
        }
        (None, Some((ry, _))) => {
            recurse_countgrid_hyst_boxes(ctx, x0, y0, x1, y0 + ry, depth + 1, out);
            recurse_countgrid_hyst_boxes(ctx, x0, y0 + ry, x1, y1, depth + 1, out);
        }
        (None, None) => {
            if let Some(b) = clamp_roi_box(
                x0 * TREE_TILE,
                y0 * TREE_TILE,
                x1 * TREE_TILE,
                y1 * TREE_TILE,
                ctx.width,
                ctx.height,
                6,
            ) {
                out.push(b);
            }
        }
    }
}

fn countgrid_hyst_projection_boxes(frame: &Frame, scratch: &mut Scratch) -> Vec<RoiBox> {
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    let tiles = cols * rows;
    scratch.split_active.resize(tiles, 0);
    scratch.split_seen.resize(tiles, 0);
    scratch.split_stack.clear();
    for index in 0..tiles {
        scratch.split_active[index] = u8::from(scratch.tree_count[index] >= 16);
        scratch.split_seen[index] = 0;
    }

    let mut out = Vec::new();
    for index in 0..tiles {
        if scratch.split_active[index] == 0 || scratch.split_seen[index] != 0 {
            continue;
        }
        scratch.split_seen[index] = 1;
        scratch.split_stack.push(index);
        let mut min_x = index % cols;
        let mut max_x = min_x;
        let mut min_y = index / cols;
        let mut max_y = min_y;
        let mut has_seed = scratch.tree_count[index] >= 24;
        while let Some(current) = scratch.split_stack.pop() {
            let x = current % cols;
            let y = current / cols;
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
            has_seed |= scratch.tree_count[current] >= 24;
            if x > 0 {
                let next = current - 1;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if x + 1 < cols {
                let next = current + 1;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if y > 0 {
                let next = current - cols;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if y + 1 < rows {
                let next = current + cols;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
        }
        if !has_seed {
            continue;
        }
        let ctx = SplitCtx {
            active: &scratch.split_active,
            counts: &scratch.tree_count,
            cols,
            width: frame.width,
            height: frame.height,
        };
        recurse_countgrid_hyst_boxes(&ctx, min_x, min_y, max_x + 1, max_y + 1, 0, &mut out);
    }
    out
}

fn recurse_countgrid_hyst_noforce_boxes(
    ctx: &SplitCtx<'_>,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    depth: usize,
    out: &mut Vec<RoiBox>,
) {
    if active_count_in(ctx.active, ctx.cols, x0, y0, x1, y1) == 0 {
        return;
    }
    let tw = x1 - x0;
    let th = y1 - y0;
    let too_big = tw > 24 || th > 24 || tw * th > 360;
    if !too_big || depth >= 10 {
        if let Some(b) = clamp_roi_box(
            x0 * TREE_TILE,
            y0 * TREE_TILE,
            x1 * TREE_TILE,
            y1 * TREE_TILE,
            ctx.width,
            ctx.height,
            6,
        ) {
            out.push(b);
        }
        return;
    }

    let mut col_values = vec![0u32; tw];
    let mut row_values = vec![0u32; th];
    for y in y0..y1 {
        for x in x0..x1 {
            let value = ctx.counts[y * ctx.cols + x] as u32;
            col_values[x - x0] += value;
            row_values[y - y0] += value;
        }
    }
    let col_min_part = 3usize.max(6usize.min(tw / 4));
    let row_min_part = 3usize.max(6usize.min(th / 4));
    let col_split = valley_split(&col_values, col_min_part, 75, 100);
    let row_split = valley_split(&row_values, row_min_part, 75, 100);

    match (col_split, row_split) {
        (Some((cx, col_ratio)), Some((ry, row_ratio))) => {
            let long_x = tw as f64 / 24.0;
            let long_y = th as f64 / 24.0;
            if col_ratio / long_x.max(1.0) <= row_ratio / long_y.max(1.0) {
                recurse_countgrid_hyst_noforce_boxes(ctx, x0, y0, x0 + cx, y1, depth + 1, out);
                recurse_countgrid_hyst_noforce_boxes(ctx, x0 + cx, y0, x1, y1, depth + 1, out);
            } else {
                recurse_countgrid_hyst_noforce_boxes(ctx, x0, y0, x1, y0 + ry, depth + 1, out);
                recurse_countgrid_hyst_noforce_boxes(ctx, x0, y0 + ry, x1, y1, depth + 1, out);
            }
        }
        (Some((cx, _)), None) => {
            recurse_countgrid_hyst_noforce_boxes(ctx, x0, y0, x0 + cx, y1, depth + 1, out);
            recurse_countgrid_hyst_noforce_boxes(ctx, x0 + cx, y0, x1, y1, depth + 1, out);
        }
        (None, Some((ry, _))) => {
            recurse_countgrid_hyst_noforce_boxes(ctx, x0, y0, x1, y0 + ry, depth + 1, out);
            recurse_countgrid_hyst_noforce_boxes(ctx, x0, y0 + ry, x1, y1, depth + 1, out);
        }
        (None, None) => {
            if let Some(b) = clamp_roi_box(
                x0 * TREE_TILE,
                y0 * TREE_TILE,
                x1 * TREE_TILE,
                y1 * TREE_TILE,
                ctx.width,
                ctx.height,
                6,
            ) {
                out.push(b);
            }
        }
    }
}

fn countgrid_hyst_noforce_projection_boxes(frame: &Frame, scratch: &mut Scratch) -> Vec<RoiBox> {
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    let tiles = cols * rows;
    scratch.split_active.resize(tiles, 0);
    scratch.split_seen.resize(tiles, 0);
    scratch.split_stack.clear();
    for index in 0..tiles {
        scratch.split_active[index] = u8::from(scratch.tree_count[index] >= 16);
        scratch.split_seen[index] = 0;
    }

    let mut out = Vec::new();
    for index in 0..tiles {
        if scratch.split_active[index] == 0 || scratch.split_seen[index] != 0 {
            continue;
        }
        scratch.split_seen[index] = 1;
        scratch.split_stack.push(index);
        let mut min_x = index % cols;
        let mut max_x = min_x;
        let mut min_y = index / cols;
        let mut max_y = min_y;
        let mut has_seed = scratch.tree_count[index] >= 24;
        while let Some(current) = scratch.split_stack.pop() {
            let x = current % cols;
            let y = current / cols;
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
            has_seed |= scratch.tree_count[current] >= 24;
            if x > 0 {
                let next = current - 1;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if x + 1 < cols {
                let next = current + 1;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if y > 0 {
                let next = current - cols;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
            if y + 1 < rows {
                let next = current + cols;
                if scratch.split_active[next] != 0 && scratch.split_seen[next] == 0 {
                    scratch.split_seen[next] = 1;
                    scratch.split_stack.push(next);
                }
            }
        }
        if !has_seed {
            continue;
        }
        let ctx = SplitCtx {
            active: &scratch.split_active,
            counts: &scratch.tree_count,
            cols,
            width: frame.width,
            height: frame.height,
        };
        recurse_countgrid_hyst_noforce_boxes(&ctx, min_x, min_y, max_x + 1, max_y + 1, 0, &mut out);
    }
    out
}

fn dedupe_boxes(boxes: &mut Vec<RoiBox>) {
    let mut out = Vec::with_capacity(boxes.len());
    for &b in boxes.iter() {
        if !out.contains(&b) {
            out.push(b);
        }
    }
    *boxes = out;
}

fn drop_large_parent_boxes(boxes: Vec<RoiBox>, width: usize, height: usize) -> Vec<RoiBox> {
    let frame_area = width * height;
    let mut keep = vec![true; boxes.len()];
    for (i, parent) in boxes.iter().copied().enumerate() {
        if roi_box_area(parent) * 100 <= frame_area * 22 {
            continue;
        }
        let mut children = 0usize;
        for (j, child) in boxes.iter().copied().enumerate() {
            if i == j || roi_box_area(child) >= roi_box_area(parent) {
                continue;
            }
            if roi_intersection_area(parent, child) * 100 >= roi_box_area(child) * 85 {
                children += 1;
                if children >= 4 {
                    keep[i] = false;
                    break;
                }
            }
        }
    }
    boxes
        .into_iter()
        .zip(keep)
        .filter_map(|(b, should_keep)| should_keep.then_some(b))
        .collect()
}

fn remove_contained_child_boxes(boxes: Vec<RoiBox>, width: usize, height: usize) -> Vec<RoiBox> {
    if boxes.len() <= 1 {
        return boxes;
    }
    let frame_area = width * height;
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by_key(|&index| std::cmp::Reverse(roi_box_area(boxes[index])));
    let mut removed = vec![false; boxes.len()];
    for &child_index in order.iter().rev() {
        let child = boxes[child_index];
        let child_area = roi_box_area(child);
        if child_area == 0 {
            removed[child_index] = true;
            continue;
        }
        for &parent_index in &order {
            if parent_index == child_index || removed[parent_index] {
                continue;
            }
            let parent = boxes[parent_index];
            let parent_area = roi_box_area(parent);
            if parent_area <= child_area || parent_area * 100 > frame_area * 25 {
                continue;
            }
            if roi_intersection_area(child, parent) * 100 >= child_area * 85 {
                removed[child_index] = true;
                break;
            }
        }
    }
    boxes
        .into_iter()
        .enumerate()
        .filter_map(|(index, b)| (!removed[index]).then_some(b))
        .collect()
}

fn remove_contained_child_boxes_with_limit(
    boxes: Vec<RoiBox>,
    width: usize,
    height: usize,
    parent_max_frame_percent: usize,
) -> Vec<RoiBox> {
    if boxes.len() <= 1 {
        return boxes;
    }
    let frame_area = width * height;
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by_key(|&index| std::cmp::Reverse(roi_box_area(boxes[index])));
    let mut removed = vec![false; boxes.len()];
    for &child_index in order.iter().rev() {
        let child = boxes[child_index];
        let child_area = roi_box_area(child);
        if child_area == 0 {
            removed[child_index] = true;
            continue;
        }
        for &parent_index in &order {
            if parent_index == child_index || removed[parent_index] {
                continue;
            }
            let parent = boxes[parent_index];
            let parent_area = roi_box_area(parent);
            if parent_area <= child_area
                || parent_area * 100 > frame_area * parent_max_frame_percent
            {
                continue;
            }
            if roi_intersection_area(child, parent) * 100 >= child_area * 85 {
                removed[child_index] = true;
                break;
            }
        }
    }
    boxes
        .into_iter()
        .enumerate()
        .filter_map(|(index, b)| (!removed[index]).then_some(b))
        .collect()
}

fn expand_boxes(boxes: Vec<RoiBox>, width: usize, height: usize, pad: usize) -> Vec<RoiBox> {
    boxes
        .into_iter()
        .filter_map(|b| clamp_roi_box(b.x0, b.y0, b.x1, b.y1, width, height, pad))
        .collect()
}

fn merge_boxes_by_gap(
    mut boxes: Vec<RoiBox>,
    width: usize,
    height: usize,
    gap: usize,
) -> Vec<RoiBox> {
    if gap == 0 || boxes.len() <= 1 {
        return boxes;
    }
    let frame_area = width * height;
    let mut changed = true;
    while changed {
        changed = false;
        let mut out = Vec::with_capacity(boxes.len());
        let mut used = vec![false; boxes.len()];
        for i in 0..boxes.len() {
            if used[i] {
                continue;
            }
            let mut current = boxes[i];
            used[i] = true;
            for j in i + 1..boxes.len() {
                if used[j] {
                    continue;
                }
                let other = boxes[j];
                let close = current.x2_with_gap(gap) >= other.x0
                    && other.x2_with_gap(gap) >= current.x0
                    && current.y2_with_gap(gap) >= other.y0
                    && other.y2_with_gap(gap) >= current.y0;
                if !close {
                    continue;
                }
                let merged = roi_union(current, other);
                if roi_box_area(merged) * 100 > frame_area * 12 {
                    continue;
                }
                current = merged;
                used[j] = true;
                changed = true;
            }
            out.push(current);
        }
        boxes = out;
    }
    boxes
}

fn strict_merge_countgrid_boxes(
    mut boxes: Vec<RoiBox>,
    width: usize,
    height: usize,
) -> Vec<RoiBox> {
    if boxes.len() <= 1 {
        return boxes;
    }
    let frame_area = width * height;
    let mut changed = true;
    while changed {
        changed = false;
        let mut out = Vec::with_capacity(boxes.len());
        let mut used = vec![false; boxes.len()];
        for i in 0..boxes.len() {
            if used[i] {
                continue;
            }
            let mut current = boxes[i];
            used[i] = true;
            for j in i + 1..boxes.len() {
                if used[j] {
                    continue;
                }
                let other = boxes[j];
                let close = current.x2_with_gap(16) >= other.x0
                    && other.x2_with_gap(16) >= current.x0
                    && current.y2_with_gap(16) >= other.y0
                    && other.y2_with_gap(16) >= current.y0;
                if !close {
                    continue;
                }
                let merged = roi_union(current, other);
                let merged_area = roi_box_area(merged);
                if merged_area * 100 > frame_area * 10 {
                    continue;
                }
                let width = merged.x1.saturating_sub(merged.x0);
                let height = merged.y1.saturating_sub(merged.y0);
                let min_side = width.min(height).max(1);
                let max_side = width.max(height);
                if max_side * 10 > min_side * 28 {
                    continue;
                }
                let before = roi_box_area(current)
                    .saturating_add(roi_box_area(other))
                    .saturating_sub(roi_intersection_area(current, other));
                if merged_area * 10 > before.max(1) * 27 {
                    continue;
                }
                current = merged;
                used[j] = true;
                changed = true;
            }
            out.push(current);
        }
        boxes = out;
    }
    boxes
}

fn strict_merge_countgrid_hyst_boxes(
    mut boxes: Vec<RoiBox>,
    width: usize,
    height: usize,
) -> Vec<RoiBox> {
    if boxes.len() <= 1 {
        return boxes;
    }
    let frame_area = width * height;
    let mut changed = true;
    while changed {
        changed = false;
        let mut out = Vec::with_capacity(boxes.len());
        let mut used = vec![false; boxes.len()];
        for i in 0..boxes.len() {
            if used[i] {
                continue;
            }
            let mut current = boxes[i];
            used[i] = true;
            for j in i + 1..boxes.len() {
                if used[j] {
                    continue;
                }
                let other = boxes[j];
                let close = current.x2_with_gap(8) >= other.x0
                    && other.x2_with_gap(8) >= current.x0
                    && current.y2_with_gap(8) >= other.y0
                    && other.y2_with_gap(8) >= current.y0;
                if !close {
                    continue;
                }
                let merged = roi_union(current, other);
                let merged_area = roi_box_area(merged);
                if merged_area * 100 > frame_area * 12 {
                    continue;
                }
                let width = merged.x1.saturating_sub(merged.x0);
                let height = merged.y1.saturating_sub(merged.y0);
                let min_side = width.min(height).max(1);
                let max_side = width.max(height);
                if max_side * 10 > min_side * 32 {
                    continue;
                }
                let before = roi_box_area(current)
                    .saturating_add(roi_box_area(other))
                    .saturating_sub(roi_intersection_area(current, other));
                if merged_area * 10 > before.max(1) * 34 {
                    continue;
                }
                current = merged;
                used[j] = true;
                changed = true;
            }
            out.push(current);
        }
        boxes = out;
    }
    boxes
}

fn interval_overlap(a0: usize, a1: usize, b0: usize, b1: usize) -> usize {
    a1.min(b1).saturating_sub(a0.max(b0))
}

fn interval_gap(a0: usize, a1: usize, b0: usize, b1: usize) -> usize {
    if a1 < b0 {
        b0 - a1
    } else if b1 < a0 {
        a0 - b1
    } else {
        0
    }
}

fn aligned_bridge_countgrid_hyst_axis24(
    mut boxes: Vec<RoiBox>,
    width: usize,
    height: usize,
) -> Vec<RoiBox> {
    if boxes.len() <= 1 {
        return boxes;
    }
    let frame_area = width * height;
    let mut changed = true;
    while changed {
        changed = false;
        let mut out = Vec::with_capacity(boxes.len());
        let mut used = vec![false; boxes.len()];
        for i in 0..boxes.len() {
            if used[i] {
                continue;
            }
            let mut current = boxes[i];
            used[i] = true;
            for j in i + 1..boxes.len() {
                if used[j] {
                    continue;
                }
                let other = boxes[j];
                let current_w = current.x1.saturating_sub(current.x0).max(1);
                let current_h = current.y1.saturating_sub(current.y0).max(1);
                let other_w = other.x1.saturating_sub(other.x0).max(1);
                let other_h = other.y1.saturating_sub(other.y0).max(1);
                let x_gap = interval_gap(current.x0, current.x1, other.x0, other.x1);
                let y_gap = interval_gap(current.y0, current.y1, other.y0, other.y1);
                let x_overlap = interval_overlap(current.x0, current.x1, other.x0, other.x1);
                let y_overlap = interval_overlap(current.y0, current.y1, other.y0, other.y1);
                let horizontal_bridge =
                    x_gap <= 24 && y_overlap * 100 >= current_h.min(other_h) * 60;
                let vertical_bridge = y_gap <= 24 && x_overlap * 100 >= current_w.min(other_w) * 60;
                if !horizontal_bridge && !vertical_bridge {
                    continue;
                }
                let merged = roi_union(current, other);
                let merged_area = roi_box_area(merged);
                if merged_area * 100 > frame_area * 12 {
                    continue;
                }
                let width = merged.x1.saturating_sub(merged.x0);
                let height = merged.y1.saturating_sub(merged.y0);
                let min_side = width.min(height).max(1);
                let max_side = width.max(height);
                if max_side * 10 > min_side * 32 {
                    continue;
                }
                let before = roi_box_area(current)
                    .saturating_add(roi_box_area(other))
                    .saturating_sub(roi_intersection_area(current, other));
                if merged_area * 10 > before.max(1) * 42 {
                    continue;
                }
                current = merged;
                used[j] = true;
                changed = true;
            }
            out.push(current);
        }
        boxes = out;
    }
    boxes
}

fn filter_countgrid_density6(boxes: Vec<RoiBox>, frame: &Frame, scratch: &Scratch) -> Vec<RoiBox> {
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    boxes
        .into_iter()
        .filter(|b| {
            let tx0 = (b.x0 / TREE_TILE).min(cols);
            let ty0 = (b.y0 / TREE_TILE).min(rows);
            let tx1 = ((b.x1 + TREE_TILE - 1) / TREE_TILE).min(cols);
            let ty1 = ((b.y1 + TREE_TILE - 1) / TREE_TILE).min(rows);
            let area = (tx1.saturating_sub(tx0) * ty1.saturating_sub(ty0)).max(1);
            let mut sum = 0usize;
            for ty in ty0..ty1 {
                let row = ty * cols;
                for tx in tx0..tx1 {
                    sum += scratch.tree_count[row + tx] as usize;
                }
            }
            sum >= area * 6
        })
        .collect()
}

fn countgrid_bridge_density(
    frame: &Frame,
    scratch: &Scratch,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> (usize, usize, usize) {
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    let tx0 = (x0 / TREE_TILE).min(cols);
    let ty0 = (y0 / TREE_TILE).min(rows);
    let tx1 = ((x1 + TREE_TILE - 1) / TREE_TILE).min(cols);
    let ty1 = ((y1 + TREE_TILE - 1) / TREE_TILE).min(rows);
    let area = (tx1.saturating_sub(tx0) * ty1.saturating_sub(ty0)).max(1);
    let mut sum = 0usize;
    let mut active = 0usize;
    for ty in ty0..ty1 {
        let row = ty * cols;
        for tx in tx0..tx1 {
            sum += scratch.tree_count[row + tx] as usize;
            active += usize::from(scratch.split_active[row + tx] != 0);
        }
    }
    (sum, active, area)
}

fn countgrid_bridge_supported(frame: &Frame, scratch: &Scratch, a: RoiBox, b: RoiBox) -> bool {
    let x_gap = interval_gap(a.x0, a.x1, b.x0, b.x1);
    let y_gap = interval_gap(a.y0, a.y1, b.y0, b.y1);
    let x_overlap = interval_overlap(a.x0, a.x1, b.x0, b.x1);
    let y_overlap = interval_overlap(a.y0, a.y1, b.y0, b.y1);

    if x_gap <= 24 && y_overlap > 0 {
        let (x0, x1) = if a.x1 <= b.x0 {
            (a.x1, b.x0)
        } else if b.x1 <= a.x0 {
            (b.x1, a.x0)
        } else {
            (a.x0.max(b.x0), a.x1.min(b.x1))
        };
        if x1 > x0 {
            let (sum, active, area) =
                countgrid_bridge_density(frame, scratch, x0, a.y0.max(b.y0), x1, a.y1.min(b.y1));
            if sum >= area * 4 && active * 100 >= area * 4 {
                return true;
            }
        }
    }

    if y_gap <= 24 && x_overlap > 0 {
        let (y0, y1) = if a.y1 <= b.y0 {
            (a.y1, b.y0)
        } else if b.y1 <= a.y0 {
            (b.y1, a.y0)
        } else {
            (a.y0.max(b.y0), a.y1.min(b.y1))
        };
        if y1 > y0 {
            let (sum, active, area) =
                countgrid_bridge_density(frame, scratch, a.x0.max(b.x0), y0, a.x1.min(b.x1), y1);
            if sum >= area * 4 && active * 100 >= area * 4 {
                return true;
            }
        }
    }

    false
}

fn supported_merge_countgrid_hyst_boxes(
    mut boxes: Vec<RoiBox>,
    frame: &Frame,
    scratch: &Scratch,
) -> Vec<RoiBox> {
    if boxes.len() <= 1 {
        return boxes;
    }
    let frame_area = frame.width * frame.height;
    let mut changed = true;
    while changed {
        changed = false;
        let mut out = Vec::with_capacity(boxes.len());
        let mut used = vec![false; boxes.len()];
        for i in 0..boxes.len() {
            if used[i] {
                continue;
            }
            let mut current = boxes[i];
            used[i] = true;
            for j in i + 1..boxes.len() {
                if used[j] {
                    continue;
                }
                let other = boxes[j];
                let merged = roi_union(current, other);
                let merged_area = roi_box_area(merged);
                if merged_area * 100 > frame_area * 25 {
                    continue;
                }
                let width = merged.x1.saturating_sub(merged.x0);
                let height = merged.y1.saturating_sub(merged.y0);
                let min_side = width.min(height).max(1);
                let max_side = width.max(height);
                if max_side * 10 > min_side * 32 {
                    continue;
                }
                let before = roi_box_area(current)
                    .saturating_add(roi_box_area(other))
                    .saturating_sub(roi_intersection_area(current, other));
                if merged_area * 10 > before.max(1) * 42 {
                    continue;
                }
                if !countgrid_bridge_supported(frame, scratch, current, other) {
                    continue;
                }
                current = merged;
                used[j] = true;
                changed = true;
            }
            out.push(current);
        }
        boxes = out;
    }
    boxes
}

fn small_union_merge_countgrid_hyst_boxes(
    mut boxes: Vec<RoiBox>,
    width: usize,
    height: usize,
) -> Vec<RoiBox> {
    if boxes.len() <= 1 {
        return boxes;
    }
    let frame_area = width * height;
    let mut changed = true;
    while changed {
        changed = false;
        let mut out = Vec::with_capacity(boxes.len());
        let mut used = vec![false; boxes.len()];
        for i in 0..boxes.len() {
            if used[i] {
                continue;
            }
            let mut current = boxes[i];
            used[i] = true;
            for j in i + 1..boxes.len() {
                if used[j] {
                    continue;
                }
                let other = boxes[j];
                let close = current.x2_with_gap(32) >= other.x0
                    && other.x2_with_gap(32) >= current.x0
                    && current.y2_with_gap(32) >= other.y0
                    && other.y2_with_gap(32) >= current.y0;
                if !close {
                    continue;
                }
                let merged = roi_union(current, other);
                let merged_area = roi_box_area(merged);
                if merged_area * 100 > frame_area * 3 {
                    continue;
                }
                let width = merged.x1.saturating_sub(merged.x0);
                let height = merged.y1.saturating_sub(merged.y0);
                let min_side = width.min(height).max(1);
                let max_side = width.max(height);
                if max_side * 10 > min_side * 32 {
                    continue;
                }
                let before = roi_box_area(current)
                    .saturating_add(roi_box_area(other))
                    .saturating_sub(roi_intersection_area(current, other));
                if merged_area * 10 > before.max(1) * 34 {
                    continue;
                }
                current = merged;
                used[j] = true;
                changed = true;
            }
            out.push(current);
        }
        boxes = out;
    }
    boxes
}

fn overlap_merge_countgrid_hyst_boxes(
    mut boxes: Vec<RoiBox>,
    width: usize,
    height: usize,
) -> Vec<RoiBox> {
    if boxes.len() <= 1 {
        return boxes;
    }
    let frame_area = width * height;
    let mut changed = true;
    while changed {
        changed = false;
        let mut out = Vec::with_capacity(boxes.len());
        let mut used = vec![false; boxes.len()];
        for i in 0..boxes.len() {
            if used[i] {
                continue;
            }
            let mut current = boxes[i];
            used[i] = true;
            for j in i + 1..boxes.len() {
                if used[j] {
                    continue;
                }
                let other = boxes[j];
                let overlap = roi_intersection_area(current, other);
                if overlap == 0 {
                    continue;
                }
                let min_area = roi_box_area(current).min(roi_box_area(other)).max(1);
                if overlap * 100 < min_area * 65 {
                    continue;
                }
                let merged = roi_union(current, other);
                let merged_area = roi_box_area(merged);
                if merged_area * 100 > frame_area * 30 {
                    continue;
                }
                let width = merged.x1.saturating_sub(merged.x0);
                let height = merged.y1.saturating_sub(merged.y0);
                let min_side = width.min(height).max(1);
                let max_side = width.max(height);
                if max_side * 10 > min_side * 32 {
                    continue;
                }
                let before = roi_box_area(current)
                    .saturating_add(roi_box_area(other))
                    .saturating_sub(overlap);
                if merged_area * 10 > before.max(1) * 34 {
                    continue;
                }
                current = merged;
                used[j] = true;
                changed = true;
            }
            out.push(current);
        }
        boxes = out;
    }
    boxes
}

trait RoiGapExt {
    fn x2_with_gap(self, gap: usize) -> usize;
    fn y2_with_gap(self, gap: usize) -> usize;
}

impl RoiGapExt for RoiBox {
    fn x2_with_gap(self, gap: usize) -> usize {
        self.x1.saturating_add(gap)
    }

    fn y2_with_gap(self, gap: usize) -> usize {
        self.y1.saturating_add(gap)
    }
}

fn post_filter_gap16(mut boxes: Vec<RoiBox>, width: usize, height: usize) -> Vec<RoiBox> {
    boxes = drop_large_parent_boxes(boxes, width, height);
    boxes = remove_contained_child_boxes(boxes, width, height);
    boxes.retain(|b| roi_box_area(*b) >= 512);
    boxes = expand_boxes(boxes, width, height, 2);
    boxes = merge_boxes_by_gap(boxes, width, height, 16);
    boxes = remove_contained_child_boxes(boxes, width, height);
    dedupe_boxes(&mut boxes);
    boxes
}

fn post_filter_countgrid(mut boxes: Vec<RoiBox>, width: usize, height: usize) -> Vec<RoiBox> {
    dedupe_boxes(&mut boxes);
    boxes = remove_contained_child_boxes_with_limit(boxes, width, height, 50);
    boxes = strict_merge_countgrid_boxes(boxes, width, height);
    boxes = remove_contained_child_boxes_with_limit(boxes, width, height, 50);
    dedupe_boxes(&mut boxes);
    boxes
}

fn post_filter_countgrid_hyst(mut boxes: Vec<RoiBox>, width: usize, height: usize) -> Vec<RoiBox> {
    dedupe_boxes(&mut boxes);
    boxes = remove_contained_child_boxes_with_limit(boxes, width, height, 50);
    boxes = strict_merge_countgrid_hyst_boxes(boxes, width, height);
    boxes = remove_contained_child_boxes_with_limit(boxes, width, height, 50);
    dedupe_boxes(&mut boxes);
    boxes
}

fn post_filter_countgrid_hyst_axis_d6(
    mut boxes: Vec<RoiBox>,
    frame: &Frame,
    scratch: &Scratch,
) -> Vec<RoiBox> {
    dedupe_boxes(&mut boxes);
    boxes = remove_contained_child_boxes_with_limit(boxes, frame.width, frame.height, 50);
    boxes = strict_merge_countgrid_hyst_boxes(boxes, frame.width, frame.height);
    boxes = aligned_bridge_countgrid_hyst_axis24(boxes, frame.width, frame.height);
    boxes = remove_contained_child_boxes_with_limit(boxes, frame.width, frame.height, 50);
    boxes = filter_countgrid_density6(boxes, frame, scratch);
    dedupe_boxes(&mut boxes);
    boxes
}

fn post_filter_countgrid_hyst_support_sm(
    mut boxes: Vec<RoiBox>,
    frame: &Frame,
    scratch: &Scratch,
) -> Vec<RoiBox> {
    dedupe_boxes(&mut boxes);
    boxes = remove_contained_child_boxes_with_limit(boxes, frame.width, frame.height, 50);
    boxes = supported_merge_countgrid_hyst_boxes(boxes, frame, scratch);
    boxes = small_union_merge_countgrid_hyst_boxes(boxes, frame.width, frame.height);
    boxes = remove_contained_child_boxes_with_limit(boxes, frame.width, frame.height, 50);
    dedupe_boxes(&mut boxes);
    boxes
}

fn post_filter_countgrid_hyst_support_sm_overlap(
    mut boxes: Vec<RoiBox>,
    frame: &Frame,
    scratch: &Scratch,
) -> Vec<RoiBox> {
    dedupe_boxes(&mut boxes);
    boxes = remove_contained_child_boxes_with_limit(boxes, frame.width, frame.height, 50);
    boxes = supported_merge_countgrid_hyst_boxes(boxes, frame, scratch);
    boxes = small_union_merge_countgrid_hyst_boxes(boxes, frame.width, frame.height);
    boxes = overlap_merge_countgrid_hyst_boxes(boxes, frame.width, frame.height);
    boxes = remove_contained_child_boxes_with_limit(boxes, frame.width, frame.height, 50);
    dedupe_boxes(&mut boxes);
    boxes
}

fn run_gap16_roi_parts(frame: &Frame, scratch: &mut Scratch) -> Gap16Parts {
    let counts_start = Instant::now();
    let _ = build_counts_from_mask(frame, scratch);
    let counts_us = counts_start.elapsed().as_secs_f64() * 1_000_000.0;

    let pixel_start = Instant::now();
    let mut boxes = pixel_component_boxes_gap16(frame, scratch);
    let pixel_us = pixel_start.elapsed().as_secs_f64() * 1_000_000.0;

    let split_start = Instant::now();
    boxes.extend(split_projection_boxes_gap16(frame, scratch));
    let split_us = split_start.elapsed().as_secs_f64() * 1_000_000.0;

    let post_start = Instant::now();
    let boxes = post_filter_gap16(boxes, frame.width, frame.height);
    let post_us = post_start.elapsed().as_secs_f64() * 1_000_000.0;

    Gap16Parts {
        roi_count: boxes.len(),
        counts_us,
        pixel_us,
        split_us,
        post_us,
    }
}

fn run_countgrid_roi_parts(frame: &Frame, scratch: &mut Scratch) -> CountGridParts {
    let counts_start = Instant::now();
    let _ = build_counts_from_mask(frame, scratch);
    let counts_us = counts_start.elapsed().as_secs_f64() * 1_000_000.0;

    let split_start = Instant::now();
    let boxes = countgrid_projection_boxes(frame, scratch);
    let split_us = split_start.elapsed().as_secs_f64() * 1_000_000.0;

    let post_start = Instant::now();
    let boxes = post_filter_countgrid(boxes, frame.width, frame.height);
    let post_us = post_start.elapsed().as_secs_f64() * 1_000_000.0;

    CountGridParts {
        roi_count: boxes.len(),
        counts_us,
        split_us,
        post_us,
    }
}

fn run_countgrid_roi_parts_from_counts(frame: &Frame, scratch: &mut Scratch) -> CountGridParts {
    let split_start = Instant::now();
    let boxes = countgrid_projection_boxes(frame, scratch);
    let split_us = split_start.elapsed().as_secs_f64() * 1_000_000.0;

    let post_start = Instant::now();
    let boxes = post_filter_countgrid(boxes, frame.width, frame.height);
    let post_us = post_start.elapsed().as_secs_f64() * 1_000_000.0;

    CountGridParts {
        roi_count: boxes.len(),
        counts_us: 0.0,
        split_us,
        post_us,
    }
}

fn run_countgrid_hyst_roi_parts_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> CountGridParts {
    let split_start = Instant::now();
    let boxes = countgrid_hyst_projection_boxes(frame, scratch);
    let split_us = split_start.elapsed().as_secs_f64() * 1_000_000.0;

    let post_start = Instant::now();
    let boxes = post_filter_countgrid_hyst(boxes, frame.width, frame.height);
    let post_us = post_start.elapsed().as_secs_f64() * 1_000_000.0;

    CountGridParts {
        roi_count: boxes.len(),
        counts_us: 0.0,
        split_us,
        post_us,
    }
}

fn run_countgrid_hyst_axis_d6_roi_parts_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> CountGridParts {
    let split_start = Instant::now();
    let boxes = countgrid_hyst_projection_boxes(frame, scratch);
    let split_us = split_start.elapsed().as_secs_f64() * 1_000_000.0;

    let post_start = Instant::now();
    let boxes = post_filter_countgrid_hyst_axis_d6(boxes, frame, scratch);
    let post_us = post_start.elapsed().as_secs_f64() * 1_000_000.0;

    CountGridParts {
        roi_count: boxes.len(),
        counts_us: 0.0,
        split_us,
        post_us,
    }
}

fn run_countgrid_hyst_support_sm_roi_parts_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> CountGridParts {
    let split_start = Instant::now();
    let boxes = countgrid_hyst_projection_boxes(frame, scratch);
    let split_us = split_start.elapsed().as_secs_f64() * 1_000_000.0;

    let post_start = Instant::now();
    let boxes = post_filter_countgrid_hyst_support_sm(boxes, frame, scratch);
    let post_us = post_start.elapsed().as_secs_f64() * 1_000_000.0;

    CountGridParts {
        roi_count: boxes.len(),
        counts_us: 0.0,
        split_us,
        post_us,
    }
}

fn run_countgrid_hyst_noforce_support_sm_roi_parts_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> CountGridParts {
    let split_start = Instant::now();
    let boxes = countgrid_hyst_noforce_projection_boxes(frame, scratch);
    let split_us = split_start.elapsed().as_secs_f64() * 1_000_000.0;

    let post_start = Instant::now();
    let boxes = post_filter_countgrid_hyst_support_sm(boxes, frame, scratch);
    let post_us = post_start.elapsed().as_secs_f64() * 1_000_000.0;

    CountGridParts {
        roi_count: boxes.len(),
        counts_us: 0.0,
        split_us,
        post_us,
    }
}

fn run_countgrid_hyst_noforce_support_sm_overlap_roi_parts_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> CountGridParts {
    let split_start = Instant::now();
    let boxes = countgrid_hyst_noforce_projection_boxes(frame, scratch);
    let split_us = split_start.elapsed().as_secs_f64() * 1_000_000.0;

    let post_start = Instant::now();
    let boxes = post_filter_countgrid_hyst_support_sm_overlap(boxes, frame, scratch);
    let post_us = post_start.elapsed().as_secs_f64() * 1_000_000.0;

    CountGridParts {
        roi_count: boxes.len(),
        counts_us: 0.0,
        split_us,
        post_us,
    }
}

#[inline(always)]
fn cc_find(parent: &mut [usize], mut index: usize) -> usize {
    let mut root = index;
    while parent[root] != root {
        root = parent[root];
    }
    while parent[index] != index {
        let next = parent[index];
        parent[index] = root;
        index = next;
    }
    root
}

fn cc_union(parent: &mut [usize], a: usize, b: usize) {
    let root_a = cc_find(parent, a);
    let root_b = cc_find(parent, b);
    if root_a != root_b {
        parent[root_b] = root_a;
    }
}

fn rawcc_p128_a6_pad12_boxes_from_mask(frame: &Frame, scratch: &mut Scratch) -> Vec<RoiBox> {
    const MIN_PIXELS: usize = 128;
    const MAX_ASPECT_NUM: usize = 6;
    const PAD: usize = 12;
    const MAX_FRAME_AREA_NUM: usize = 2;
    const MAX_FRAME_AREA_DEN: usize = 5;

    let width = frame.width;
    let height = frame.height;
    scratch.cc_parent.clear();
    scratch.cc_runs.clear();
    scratch.cc_prev_runs.clear();
    scratch.cc_curr_runs.clear();

    for y in 0..height {
        scratch.cc_curr_runs.clear();
        let row = y * width;
        let mut x = 0usize;
        while x < width {
            while x < width && scratch.mask[row + x] == 0 {
                x += 1;
            }
            if x >= width {
                break;
            }
            let x0 = x;
            while x < width && scratch.mask[row + x] != 0 {
                x += 1;
            }
            let x1 = x;
            let label = scratch.cc_parent.len();
            scratch.cc_parent.push(label);
            for prev in scratch.cc_prev_runs.iter() {
                if prev.x1 >= x0.saturating_sub(1) && x1 >= prev.x0.saturating_sub(1) {
                    cc_union(&mut scratch.cc_parent, label, prev.label);
                }
            }
            scratch.cc_curr_runs.push(CcRowRun { x0, x1, label });
            scratch.cc_runs.push(CcRun { y, x0, x1, label });
        }
        scratch.cc_prev_runs.clear();
        std::mem::swap(&mut scratch.cc_prev_runs, &mut scratch.cc_curr_runs);
    }

    let labels = scratch.cc_parent.len();
    scratch.cc_x0.resize(labels, width);
    scratch.cc_y0.resize(labels, height);
    scratch.cc_x1.resize(labels, 0);
    scratch.cc_y1.resize(labels, 0);
    scratch.cc_pixels.resize(labels, 0);
    scratch.cc_x0[..labels].fill(width);
    scratch.cc_y0[..labels].fill(height);
    scratch.cc_x1[..labels].fill(0);
    scratch.cc_y1[..labels].fill(0);
    scratch.cc_pixels[..labels].fill(0);

    for run in scratch.cc_runs.iter() {
        let root = cc_find(&mut scratch.cc_parent, run.label);
        scratch.cc_x0[root] = scratch.cc_x0[root].min(run.x0);
        scratch.cc_y0[root] = scratch.cc_y0[root].min(run.y);
        scratch.cc_x1[root] = scratch.cc_x1[root].max(run.x1);
        scratch.cc_y1[root] = scratch.cc_y1[root].max(run.y + 1);
        scratch.cc_pixels[root] += run.x1 - run.x0;
    }

    let frame_area = width * height;
    let mut boxes = Vec::new();
    for root in 0..labels {
        let pixels = scratch.cc_pixels[root];
        if pixels < MIN_PIXELS {
            continue;
        }
        let x0 = scratch.cc_x0[root];
        let y0 = scratch.cc_y0[root];
        let x1 = scratch.cc_x1[root];
        let y1 = scratch.cc_y1[root];
        if x1 <= x0 || y1 <= y0 {
            continue;
        }
        let component_w = x1 - x0;
        let component_h = y1 - y0;
        if component_w > component_h.saturating_mul(MAX_ASPECT_NUM)
            || component_h > component_w.saturating_mul(MAX_ASPECT_NUM)
        {
            continue;
        }
        let box_x0 = x0.saturating_sub(PAD);
        let box_y0 = y0.saturating_sub(PAD);
        let box_x1 = (x1 + PAD).min(width);
        let box_y1 = (y1 + PAD).min(height);
        let box_area = (box_x1 - box_x0) * (box_y1 - box_y0);
        if box_area.saturating_mul(MAX_FRAME_AREA_DEN)
            > frame_area.saturating_mul(MAX_FRAME_AREA_NUM)
        {
            continue;
        }
        boxes.push(RoiBox {
            x0: box_x0,
            y0: box_y0,
            x1: box_x1,
            y1: box_y1,
        });
    }
    boxes
}

fn run_rawcc_p128_a6_pad12_parts_from_mask(frame: &Frame, scratch: &mut Scratch) -> RawCcParts {
    let cc_start = Instant::now();
    let boxes = rawcc_p128_a6_pad12_boxes_from_mask(frame, scratch);
    let cc_us = cc_start.elapsed().as_secs_f64() * 1_000_000.0;
    RawCcParts {
        roi_count: boxes.len(),
        cc_us,
    }
}

fn run_tilecc_t24_s256_a4_p8_from_counts(frame: &Frame, scratch: &mut Scratch) -> RawCcParts {
    const TILE_THRESHOLD: u8 = 24;
    const SUPPORT_MIN: usize = 256;
    const MAX_ASPECT_NUM: usize = 4;
    const PAD: usize = 8;
    const MAX_FRAME_AREA_NUM: usize = 2;
    const MAX_FRAME_AREA_DEN: usize = 5;

    let cc_start = Instant::now();
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    let len = cols * rows;
    scratch.split_seen.resize(len, 0);
    scratch.split_seen[..len].fill(0);
    scratch.split_stack.clear();

    let mut roi_count = 0usize;
    let frame_area = frame.width * frame.height;
    for index in 0..len {
        if scratch.split_seen[index] != 0 || scratch.tree_count[index] < TILE_THRESHOLD {
            continue;
        }
        scratch.split_seen[index] = 1;
        scratch.split_stack.push(index);
        let mut min_x = index % cols;
        let mut max_x = min_x;
        let mut min_y = index / cols;
        let mut max_y = min_y;
        let mut support = 0usize;

        while let Some(current) = scratch.split_stack.pop() {
            let x = current % cols;
            let y = current / cols;
            support += scratch.tree_count[current] as usize;
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);

            let y0 = y.saturating_sub(1);
            let y1 = (y + 1).min(rows - 1);
            let x0 = x.saturating_sub(1);
            let x1 = (x + 1).min(cols - 1);
            for ny in y0..=y1 {
                let row = ny * cols;
                for nx in x0..=x1 {
                    let next = row + nx;
                    if scratch.split_seen[next] == 0 && scratch.tree_count[next] >= TILE_THRESHOLD {
                        scratch.split_seen[next] = 1;
                        scratch.split_stack.push(next);
                    }
                }
            }
        }

        if support < SUPPORT_MIN {
            continue;
        }
        let tile_w = max_x - min_x + 1;
        let tile_h = max_y - min_y + 1;
        if tile_w > tile_h.saturating_mul(MAX_ASPECT_NUM)
            || tile_h > tile_w.saturating_mul(MAX_ASPECT_NUM)
        {
            continue;
        }
        let x0 = (min_x * TREE_TILE).saturating_sub(PAD);
        let y0 = (min_y * TREE_TILE).saturating_sub(PAD);
        let x1 = ((max_x + 1) * TREE_TILE + PAD).min(frame.width);
        let y1 = ((max_y + 1) * TREE_TILE + PAD).min(frame.height);
        let box_area = (x1 - x0) * (y1 - y0);
        if box_area.saturating_mul(MAX_FRAME_AREA_DEN)
            > frame_area.saturating_mul(MAX_FRAME_AREA_NUM)
        {
            continue;
        }
        roi_count += 1;
    }

    RawCcParts {
        roi_count,
        cc_us: cc_start.elapsed().as_secs_f64() * 1_000_000.0,
    }
}

#[inline(always)]
fn tile_roi_box(
    min_x: usize,
    min_y: usize,
    max_x: usize,
    max_y: usize,
    width: usize,
    height: usize,
    pad: usize,
) -> RoiBox {
    RoiBox {
        x0: (min_x * TREE_TILE).saturating_sub(pad),
        y0: (min_y * TREE_TILE).saturating_sub(pad),
        x1: ((max_x + 1) * TREE_TILE + pad).min(width),
        y1: ((max_y + 1) * TREE_TILE + pad).min(height),
    }
}

fn build_tile_count_runs(frame: &Frame, scratch: &mut Scratch, threshold: u8) -> usize {
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    scratch.cc_parent.clear();
    scratch.cc_runs.clear();
    scratch.cc_prev_runs.clear();
    scratch.cc_curr_runs.clear();

    for y in 0..rows {
        scratch.cc_curr_runs.clear();
        let row = y * cols;
        let mut x = 0usize;
        while x < cols {
            while x < cols && scratch.tree_count[row + x] < threshold {
                x += 1;
            }
            if x >= cols {
                break;
            }
            let x0 = x;
            let mut max_count = 0u8;
            while x < cols && scratch.tree_count[row + x] >= threshold {
                let count = scratch.tree_count[row + x];
                max_count = max_count.max(count);
                x += 1;
            }
            let x1 = x;
            let label = scratch.cc_parent.len();
            scratch.cc_parent.push(label);
            for prev in scratch.cc_prev_runs.iter() {
                if prev.x1 >= x0 && x1 >= prev.x0 {
                    cc_union(&mut scratch.cc_parent, label, prev.label);
                }
            }
            scratch.cc_curr_runs.push(CcRowRun { x0, x1, label });
            scratch.cc_runs.push(CcRun { y, x0, x1, label });
        }
        scratch.cc_prev_runs.clear();
        std::mem::swap(&mut scratch.cc_prev_runs, &mut scratch.cc_curr_runs);
    }

    let labels = scratch.cc_parent.len();
    scratch.cc_x0.resize(labels, cols);
    scratch.cc_y0.resize(labels, rows);
    scratch.cc_x1.resize(labels, 0);
    scratch.cc_y1.resize(labels, 0);
    scratch.cc_pixels.resize(labels, 0);
    scratch.cc_max_count.resize(labels, 0);
    scratch.cc_x0[..labels].fill(cols);
    scratch.cc_y0[..labels].fill(rows);
    scratch.cc_x1[..labels].fill(0);
    scratch.cc_y1[..labels].fill(0);
    scratch.cc_pixels[..labels].fill(0);
    scratch.cc_max_count[..labels].fill(0);

    for run_index in 0..scratch.cc_runs.len() {
        let run = scratch.cc_runs[run_index];
        let root = cc_find(&mut scratch.cc_parent, run.label);
        scratch.cc_runs[run_index].label = root;
        scratch.cc_x0[root] = scratch.cc_x0[root].min(run.x0);
        scratch.cc_y0[root] = scratch.cc_y0[root].min(run.y);
        scratch.cc_x1[root] = scratch.cc_x1[root].max(run.x1);
        scratch.cc_y1[root] = scratch.cc_y1[root].max(run.y + 1);
        scratch.cc_pixels[root] += run.x1.saturating_sub(run.x0);
    }
    labels
}

fn push_dedup_seed_box(boxes: &mut Vec<RoiBox>, b: RoiBox) {
    let area_b = roi_box_area(b);
    if area_b == 0 {
        return;
    }
    for existing in boxes.iter() {
        let min_area = area_b.min(roi_box_area(*existing)).max(1);
        if roi_intersection_area(b, *existing) * 100 >= min_area * 88 {
            return;
        }
    }
    boxes.push(b);
}

fn build_seed_count_runs_for_root(
    root: usize,
    scratch: &mut Scratch,
    cols: usize,
    rows: usize,
    threshold: u8,
) -> usize {
    scratch.seed_parent.clear();
    scratch.seed_runs.clear();
    scratch.cc_prev_runs.clear();
    scratch.cc_curr_runs.clear();

    let mut current_y = rows;
    for run_index in 0..scratch.cc_runs.len() {
        let run = scratch.cc_runs[run_index];
        if run.label != root {
            continue;
        }

        if current_y != run.y {
            if current_y != rows && run.y == current_y + 1 {
                scratch.cc_prev_runs.clear();
                std::mem::swap(&mut scratch.cc_prev_runs, &mut scratch.cc_curr_runs);
                scratch.cc_curr_runs.clear();
            } else {
                scratch.cc_prev_runs.clear();
                scratch.cc_curr_runs.clear();
            }
            current_y = run.y;
        }

        let row = run.y * cols;
        let mut x = run.x0;
        while x < run.x1 {
            while x < run.x1 && scratch.tree_count[row + x] < threshold {
                x += 1;
            }
            if x >= run.x1 {
                break;
            }
            let x0 = x;
            let mut support = 0usize;
            let mut max_count = 0u8;
            while x < run.x1 && scratch.tree_count[row + x] >= threshold {
                let count = scratch.tree_count[row + x];
                support += count as usize;
                max_count = max_count.max(count);
                x += 1;
            }
            let x1 = x;
            let label = scratch.seed_parent.len();
            scratch.seed_parent.push(label);
            for prev_index in 0..scratch.cc_prev_runs.len() {
                let prev = scratch.cc_prev_runs[prev_index];
                if prev.x1 >= x0 && x1 >= prev.x0 {
                    cc_union(&mut scratch.seed_parent, label, prev.label);
                }
            }
            scratch.cc_curr_runs.push(CcRowRun { x0, x1, label });
            scratch.seed_runs.push(CcRun {
                y: run.y,
                x0,
                x1,
                label,
            });
        }
    }

    let labels = scratch.seed_parent.len();
    scratch.seed_x0.resize(labels, cols);
    scratch.seed_y0.resize(labels, rows);
    scratch.seed_x1.resize(labels, 0);
    scratch.seed_y1.resize(labels, 0);
    scratch.seed_pixels.resize(labels, 0);
    scratch.seed_x0[..labels].fill(cols);
    scratch.seed_y0[..labels].fill(rows);
    scratch.seed_x1[..labels].fill(0);
    scratch.seed_y1[..labels].fill(0);
    scratch.seed_pixels[..labels].fill(0);

    for run_index in 0..scratch.seed_runs.len() {
        let run = scratch.seed_runs[run_index];
        let seed_root = cc_find(&mut scratch.seed_parent, run.label);
        scratch.seed_x0[seed_root] = scratch.seed_x0[seed_root].min(run.x0);
        scratch.seed_y0[seed_root] = scratch.seed_y0[seed_root].min(run.y);
        scratch.seed_x1[seed_root] = scratch.seed_x1[seed_root].max(run.x1);
        scratch.seed_y1[seed_root] = scratch.seed_y1[seed_root].max(run.y + 1);
        scratch.seed_pixels[seed_root] += run.x1.saturating_sub(run.x0);
    }

    labels
}

fn run_tilecc_t24_s256_a4_p8_rowrun_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> RawCcParts {
    const TILE_THRESHOLD: u8 = 24;
    const SUPPORT_MIN: usize = 256;
    const MAX_ASPECT_NUM: usize = 4;
    const PAD: usize = 8;
    const MAX_FRAME_AREA_NUM: usize = 2;
    const MAX_FRAME_AREA_DEN: usize = 5;

    let cc_start = Instant::now();
    let labels = build_tile_count_runs(frame, scratch, TILE_THRESHOLD);
    let frame_area = frame.width * frame.height;
    let mut roi_count = 0usize;
    for root in 0..labels {
        let support = scratch.cc_pixels[root];
        if support < SUPPORT_MIN {
            continue;
        }
        let min_x = scratch.cc_x0[root];
        let min_y = scratch.cc_y0[root];
        let max_x = scratch.cc_x1[root];
        let max_y = scratch.cc_y1[root];
        if max_x <= min_x || max_y <= min_y {
            continue;
        }
        let tile_w = max_x - min_x;
        let tile_h = max_y - min_y;
        if tile_w > tile_h.saturating_mul(MAX_ASPECT_NUM)
            || tile_h > tile_w.saturating_mul(MAX_ASPECT_NUM)
        {
            continue;
        }
        let b = tile_roi_box(
            min_x,
            min_y,
            max_x - 1,
            max_y - 1,
            frame.width,
            frame.height,
            PAD,
        );
        let box_area = roi_box_area(b);
        if box_area.saturating_mul(MAX_FRAME_AREA_DEN)
            > frame_area.saturating_mul(MAX_FRAME_AREA_NUM)
        {
            continue;
        }
        roi_count += 1;
    }

    RawCcParts {
        roi_count,
        cc_us: cc_start.elapsed().as_secs_f64() * 1_000_000.0,
    }
}

fn run_tilecc_hybrid_cap20_h56_g3_p16_w128p112c08_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> RawCcParts {
    const TILE_THRESHOLD: u8 = 24;
    const SUPPORT_MIN: usize = 256;
    const MAX_ASPECT_NUM: usize = 4;
    const BASE_PAD: usize = 8;
    const SEED_THRESHOLD: u8 = 56;
    const SEED_SUPPORT_MIN: usize = 96;
    const SEED_GROW_TILES: usize = 3;
    const SEED_PAD: usize = 16;
    const WEAK_SUPPORT_MIN: usize = 128;
    const WEAK_PAD: usize = 112;
    const WEAK_CAP_NUM: usize = 2;
    const WEAK_CAP_DEN: usize = 25;
    const SPLIT_CAP_NUM: usize = 1;
    const SPLIT_CAP_DEN: usize = 5;
    const MAX_FRAME_AREA_NUM: usize = 2;
    const MAX_FRAME_AREA_DEN: usize = 5;

    let cc_start = Instant::now();
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    let len = cols * rows;
    scratch.split_seen.resize(len, 0);
    scratch.split_active.resize(len, 0);
    scratch.tree_tmp.resize(len, 0);
    scratch.split_seen[..len].fill(0);
    scratch.split_stack.clear();
    scratch.roi_boxes.clear();
    scratch.seed_boxes.clear();
    scratch.seed_seen_indices.clear();

    let frame_area = frame.width * frame.height;
    for index in 0..len {
        if scratch.split_seen[index] != 0 || scratch.tree_count[index] < TILE_THRESHOLD {
            continue;
        }

        scratch.cc_parent.clear();
        scratch.split_seen[index] = 1;
        scratch.split_active[index] = 1;
        scratch.split_stack.push(index);
        scratch.cc_parent.push(index);
        let mut min_x = index % cols;
        let mut max_x = min_x;
        let mut min_y = index / cols;
        let mut max_y = min_y;
        let mut support = 0usize;
        let mut has_seed = scratch.tree_count[index] >= SEED_THRESHOLD;

        while let Some(current) = scratch.split_stack.pop() {
            let x = current % cols;
            let y = current / cols;
            let count = scratch.tree_count[current];
            support += count as usize;
            has_seed |= count >= SEED_THRESHOLD;
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);

            let y0 = y.saturating_sub(1);
            let y1 = (y + 1).min(rows - 1);
            let x0 = x.saturating_sub(1);
            let x1 = (x + 1).min(cols - 1);
            for ny in y0..=y1 {
                let row = ny * cols;
                for nx in x0..=x1 {
                    let next = row + nx;
                    if scratch.split_seen[next] == 0 && scratch.tree_count[next] >= TILE_THRESHOLD {
                        scratch.split_seen[next] = 1;
                        scratch.split_active[next] = 1;
                        scratch.split_stack.push(next);
                        scratch.cc_parent.push(next);
                    }
                }
            }
        }

        let tile_w = max_x - min_x + 1;
        let tile_h = max_y - min_y + 1;
        if tile_w > tile_h.saturating_mul(MAX_ASPECT_NUM)
            || tile_h > tile_w.saturating_mul(MAX_ASPECT_NUM)
        {
            for current in scratch.cc_parent.iter().copied() {
                scratch.split_active[current] = 0;
            }
            continue;
        }

        if support < SUPPORT_MIN {
            if support >= WEAK_SUPPORT_MIN && has_seed {
                let weak_box = tile_roi_box(
                    min_x,
                    min_y,
                    max_x,
                    max_y,
                    frame.width,
                    frame.height,
                    WEAK_PAD,
                );
                if roi_box_area(weak_box).saturating_mul(WEAK_CAP_DEN)
                    <= frame_area.saturating_mul(WEAK_CAP_NUM)
                {
                    scratch.roi_boxes.push(weak_box);
                }
            }
            for current in scratch.cc_parent.iter().copied() {
                scratch.split_active[current] = 0;
            }
            continue;
        }

        let base_box = tile_roi_box(
            min_x,
            min_y,
            max_x,
            max_y,
            frame.width,
            frame.height,
            BASE_PAD,
        );
        let base_area = roi_box_area(base_box);
        if base_area.saturating_mul(SPLIT_CAP_DEN) <= frame_area.saturating_mul(SPLIT_CAP_NUM) {
            scratch.roi_boxes.push(base_box);
            for current in scratch.cc_parent.iter().copied() {
                scratch.split_active[current] = 0;
            }
            continue;
        }

        scratch.seed_boxes.clear();
        scratch.seed_seen_indices.clear();
        for seed_start in scratch.cc_parent.iter().copied() {
            if scratch.tree_count[seed_start] < SEED_THRESHOLD || scratch.tree_tmp[seed_start] != 0
            {
                continue;
            }
            scratch.tree_tmp[seed_start] = 1;
            scratch.seed_seen_indices.push(seed_start);
            scratch.split_stack.push(seed_start);
            let mut seed_min_x = seed_start % cols;
            let mut seed_max_x = seed_min_x;
            let mut seed_min_y = seed_start / cols;
            let mut seed_max_y = seed_min_y;
            let mut seed_support = 0usize;

            while let Some(current) = scratch.split_stack.pop() {
                let x = current % cols;
                let y = current / cols;
                seed_support += scratch.tree_count[current] as usize;
                seed_min_x = seed_min_x.min(x);
                seed_max_x = seed_max_x.max(x);
                seed_min_y = seed_min_y.min(y);
                seed_max_y = seed_max_y.max(y);

                let y0 = y.saturating_sub(1);
                let y1 = (y + 1).min(rows - 1);
                let x0 = x.saturating_sub(1);
                let x1 = (x + 1).min(cols - 1);
                for ny in y0..=y1 {
                    let row = ny * cols;
                    for nx in x0..=x1 {
                        let next = row + nx;
                        if scratch.split_active[next] != 0
                            && scratch.tree_tmp[next] == 0
                            && scratch.tree_count[next] >= SEED_THRESHOLD
                        {
                            scratch.tree_tmp[next] = 1;
                            scratch.seed_seen_indices.push(next);
                            scratch.split_stack.push(next);
                        }
                    }
                }
            }

            if seed_support < SEED_SUPPORT_MIN {
                continue;
            }

            let grow_x0 = seed_min_x.saturating_sub(SEED_GROW_TILES).max(min_x);
            let grow_y0 = seed_min_y.saturating_sub(SEED_GROW_TILES).max(min_y);
            let grow_x1 = (seed_max_x + SEED_GROW_TILES).min(max_x);
            let grow_y1 = (seed_max_y + SEED_GROW_TILES).min(max_y);
            let mut found = false;
            let mut box_min_x = grow_x1;
            let mut box_min_y = grow_y1;
            let mut box_max_x = grow_x0;
            let mut box_max_y = grow_y0;
            for y in grow_y0..=grow_y1 {
                let row = y * cols;
                for x in grow_x0..=grow_x1 {
                    let current = row + x;
                    if scratch.split_active[current] != 0
                        && scratch.tree_count[current] >= TILE_THRESHOLD
                    {
                        found = true;
                        box_min_x = box_min_x.min(x);
                        box_max_x = box_max_x.max(x);
                        box_min_y = box_min_y.min(y);
                        box_max_y = box_max_y.max(y);
                    }
                }
            }
            if !found {
                continue;
            }
            let seed_box = tile_roi_box(
                box_min_x,
                box_min_y,
                box_max_x,
                box_max_y,
                frame.width,
                frame.height,
                SEED_PAD,
            );
            if roi_box_area(seed_box).saturating_mul(SPLIT_CAP_DEN)
                <= frame_area.saturating_mul(SPLIT_CAP_NUM)
            {
                push_dedup_seed_box(&mut scratch.seed_boxes, seed_box);
            }
        }

        for current in scratch.seed_seen_indices.iter().copied() {
            scratch.tree_tmp[current] = 0;
        }

        if scratch.seed_boxes.len() >= 2 {
            scratch.roi_boxes.extend_from_slice(&scratch.seed_boxes);
        } else if base_area.saturating_mul(MAX_FRAME_AREA_DEN)
            <= frame_area.saturating_mul(MAX_FRAME_AREA_NUM)
        {
            scratch.roi_boxes.push(base_box);
        }

        for current in scratch.cc_parent.iter().copied() {
            scratch.split_active[current] = 0;
        }
    }

    RawCcParts {
        roi_count: scratch.roi_boxes.len(),
        cc_us: cc_start.elapsed().as_secs_f64() * 1_000_000.0,
    }
}

fn run_tilecc_hybrid_rowrun_cap20_h56_g3_p16_w128p112c08_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> RawCcParts {
    const TILE_THRESHOLD: u8 = 24;
    const SUPPORT_MIN: usize = 256;
    const MAX_ASPECT_NUM: usize = 4;
    const BASE_PAD: usize = 8;
    const SEED_THRESHOLD: u8 = 56;
    const SEED_SUPPORT_MIN: usize = 96;
    const SEED_GROW_TILES: usize = 3;
    const SEED_PAD: usize = 16;
    const WEAK_SUPPORT_MIN: usize = 128;
    const WEAK_PAD: usize = 112;
    const WEAK_CAP_NUM: usize = 2;
    const WEAK_CAP_DEN: usize = 25;
    const SPLIT_CAP_NUM: usize = 1;
    const SPLIT_CAP_DEN: usize = 5;
    const MAX_FRAME_AREA_NUM: usize = 2;
    const MAX_FRAME_AREA_DEN: usize = 5;

    let cc_start = Instant::now();
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    let len = cols * rows;
    let labels = build_tile_count_runs(frame, scratch, TILE_THRESHOLD);
    scratch.split_active.resize(len, 0);
    scratch.tree_tmp.resize(len, 0);
    scratch.split_stack.clear();
    scratch.roi_boxes.clear();
    scratch.seed_boxes.clear();
    scratch.seed_seen_indices.clear();
    scratch.seed_start_indices.clear();

    let frame_area = frame.width * frame.height;
    for root in 0..labels {
        let support = scratch.cc_pixels[root];
        let min_x = scratch.cc_x0[root];
        let min_y = scratch.cc_y0[root];
        let max_x = scratch.cc_x1[root];
        let max_y = scratch.cc_y1[root];
        if max_x <= min_x || max_y <= min_y {
            continue;
        }
        let tile_w = max_x - min_x;
        let tile_h = max_y - min_y;
        if tile_w > tile_h.saturating_mul(MAX_ASPECT_NUM)
            || tile_h > tile_w.saturating_mul(MAX_ASPECT_NUM)
        {
            continue;
        }

        if support < SUPPORT_MIN {
            if support >= WEAK_SUPPORT_MIN && scratch.cc_max_count[root] >= SEED_THRESHOLD {
                let weak_box = tile_roi_box(
                    min_x,
                    min_y,
                    max_x - 1,
                    max_y - 1,
                    frame.width,
                    frame.height,
                    WEAK_PAD,
                );
                if roi_box_area(weak_box).saturating_mul(WEAK_CAP_DEN)
                    <= frame_area.saturating_mul(WEAK_CAP_NUM)
                {
                    scratch.roi_boxes.push(weak_box);
                }
            }
            continue;
        }

        let base_box = tile_roi_box(
            min_x,
            min_y,
            max_x - 1,
            max_y - 1,
            frame.width,
            frame.height,
            BASE_PAD,
        );
        let base_area = roi_box_area(base_box);
        if base_area.saturating_mul(SPLIT_CAP_DEN) <= frame_area.saturating_mul(SPLIT_CAP_NUM) {
            scratch.roi_boxes.push(base_box);
            continue;
        }

        scratch.seed_boxes.clear();
        scratch.seed_seen_indices.clear();
        scratch.seed_start_indices.clear();
        for run_index in 0..scratch.cc_runs.len() {
            let run = scratch.cc_runs[run_index];
            if run.label != root {
                continue;
            }
            let row = run.y * cols;
            for x in run.x0..run.x1 {
                let index = row + x;
                scratch.split_active[index] = 1;
                if scratch.tree_count[index] >= SEED_THRESHOLD {
                    scratch.seed_start_indices.push(index);
                }
            }
        }

        for seed_start in scratch.seed_start_indices.iter().copied() {
            if scratch.tree_tmp[seed_start] != 0 {
                continue;
            }
            scratch.tree_tmp[seed_start] = 1;
            scratch.seed_seen_indices.push(seed_start);
            scratch.split_stack.push(seed_start);
            let mut seed_min_x = seed_start % cols;
            let mut seed_max_x = seed_min_x;
            let mut seed_min_y = seed_start / cols;
            let mut seed_max_y = seed_min_y;
            let mut seed_support = 0usize;

            while let Some(current) = scratch.split_stack.pop() {
                let x = current % cols;
                let y = current / cols;
                seed_support += scratch.tree_count[current] as usize;
                seed_min_x = seed_min_x.min(x);
                seed_max_x = seed_max_x.max(x);
                seed_min_y = seed_min_y.min(y);
                seed_max_y = seed_max_y.max(y);

                let y0 = y.saturating_sub(1);
                let y1 = (y + 1).min(rows - 1);
                let x0 = x.saturating_sub(1);
                let x1 = (x + 1).min(cols - 1);
                for ny in y0..=y1 {
                    let row = ny * cols;
                    for nx in x0..=x1 {
                        let next = row + nx;
                        if scratch.split_active[next] != 0
                            && scratch.tree_tmp[next] == 0
                            && scratch.tree_count[next] >= SEED_THRESHOLD
                        {
                            scratch.tree_tmp[next] = 1;
                            scratch.seed_seen_indices.push(next);
                            scratch.split_stack.push(next);
                        }
                    }
                }
            }

            if seed_support < SEED_SUPPORT_MIN {
                continue;
            }

            let grow_x0 = seed_min_x.saturating_sub(SEED_GROW_TILES).max(min_x);
            let grow_y0 = seed_min_y.saturating_sub(SEED_GROW_TILES).max(min_y);
            let grow_x1 = (seed_max_x + SEED_GROW_TILES).min(max_x - 1);
            let grow_y1 = (seed_max_y + SEED_GROW_TILES).min(max_y - 1);
            let mut found = false;
            let mut box_min_x = grow_x1;
            let mut box_min_y = grow_y1;
            let mut box_max_x = grow_x0;
            let mut box_max_y = grow_y0;
            for y in grow_y0..=grow_y1 {
                let row = y * cols;
                for x in grow_x0..=grow_x1 {
                    let current = row + x;
                    if scratch.split_active[current] != 0
                        && scratch.tree_count[current] >= TILE_THRESHOLD
                    {
                        found = true;
                        box_min_x = box_min_x.min(x);
                        box_max_x = box_max_x.max(x);
                        box_min_y = box_min_y.min(y);
                        box_max_y = box_max_y.max(y);
                    }
                }
            }
            if !found {
                continue;
            }
            let seed_box = tile_roi_box(
                box_min_x,
                box_min_y,
                box_max_x,
                box_max_y,
                frame.width,
                frame.height,
                SEED_PAD,
            );
            if roi_box_area(seed_box).saturating_mul(SPLIT_CAP_DEN)
                <= frame_area.saturating_mul(SPLIT_CAP_NUM)
            {
                push_dedup_seed_box(&mut scratch.seed_boxes, seed_box);
            }
        }

        for current in scratch.seed_seen_indices.iter().copied() {
            scratch.tree_tmp[current] = 0;
        }

        if scratch.seed_boxes.len() >= 2 {
            scratch.roi_boxes.extend_from_slice(&scratch.seed_boxes);
        } else if base_area.saturating_mul(MAX_FRAME_AREA_DEN)
            <= frame_area.saturating_mul(MAX_FRAME_AREA_NUM)
        {
            scratch.roi_boxes.push(base_box);
        }

        for run_index in 0..scratch.cc_runs.len() {
            let run = scratch.cc_runs[run_index];
            if run.label != root {
                continue;
            }
            let row = run.y * cols;
            for x in run.x0..run.x1 {
                scratch.split_active[row + x] = 0;
            }
        }
    }

    RawCcParts {
        roi_count: scratch.roi_boxes.len(),
        cc_us: cc_start.elapsed().as_secs_f64() * 1_000_000.0,
    }
}

fn run_tilecc_hybrid_seedrun_cap20_h56_g3_p16_w128p112c08_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> RawCcParts {
    const TILE_THRESHOLD: u8 = 24;
    const SUPPORT_MIN: usize = 256;
    const MAX_ASPECT_NUM: usize = 4;
    const BASE_PAD: usize = 8;
    const SEED_THRESHOLD: u8 = 56;
    const SEED_SUPPORT_MIN: usize = 160;
    const SEED_GROW_TILES: usize = 3;
    const SEED_PAD: usize = 16;
    const WEAK_SUPPORT_MIN: usize = 128;
    const WEAK_PAD: usize = 112;
    const WEAK_CAP_NUM: usize = 2;
    const WEAK_CAP_DEN: usize = 25;
    const SPLIT_CAP_NUM: usize = 1;
    const SPLIT_CAP_DEN: usize = 5;
    const MAX_FRAME_AREA_NUM: usize = 2;
    const MAX_FRAME_AREA_DEN: usize = 5;

    let cc_start = Instant::now();
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    let labels = build_tile_count_runs(frame, scratch, TILE_THRESHOLD);
    scratch.roi_boxes.clear();
    scratch.seed_boxes.clear();

    let frame_area = frame.width * frame.height;
    for root in 0..labels {
        let support = scratch.cc_pixels[root];
        let min_x = scratch.cc_x0[root];
        let min_y = scratch.cc_y0[root];
        let max_x = scratch.cc_x1[root];
        let max_y = scratch.cc_y1[root];
        if max_x <= min_x || max_y <= min_y {
            continue;
        }
        let tile_w = max_x - min_x;
        let tile_h = max_y - min_y;
        if tile_w > tile_h.saturating_mul(MAX_ASPECT_NUM)
            || tile_h > tile_w.saturating_mul(MAX_ASPECT_NUM)
        {
            continue;
        }

        if support < SUPPORT_MIN {
            if support >= WEAK_SUPPORT_MIN && scratch.cc_max_count[root] >= SEED_THRESHOLD {
                let weak_box = tile_roi_box(
                    min_x,
                    min_y,
                    max_x - 1,
                    max_y - 1,
                    frame.width,
                    frame.height,
                    WEAK_PAD,
                );
                if roi_box_area(weak_box).saturating_mul(WEAK_CAP_DEN)
                    <= frame_area.saturating_mul(WEAK_CAP_NUM)
                {
                    scratch.roi_boxes.push(weak_box);
                }
            }
            continue;
        }

        let base_box = tile_roi_box(
            min_x,
            min_y,
            max_x - 1,
            max_y - 1,
            frame.width,
            frame.height,
            BASE_PAD,
        );
        let base_area = roi_box_area(base_box);
        if base_area.saturating_mul(SPLIT_CAP_DEN) <= frame_area.saturating_mul(SPLIT_CAP_NUM) {
            scratch.roi_boxes.push(base_box);
            continue;
        }

        scratch.seed_boxes.clear();
        let seed_labels = build_seed_count_runs_for_root(root, scratch, cols, rows, SEED_THRESHOLD);
        for seed_root in 0..seed_labels {
            let seed_support = scratch.seed_pixels[seed_root];
            if seed_support < SEED_SUPPORT_MIN {
                continue;
            }
            let seed_min_x = scratch.seed_x0[seed_root];
            let seed_min_y = scratch.seed_y0[seed_root];
            let seed_max_x = scratch.seed_x1[seed_root];
            let seed_max_y = scratch.seed_y1[seed_root];
            if seed_max_x <= seed_min_x || seed_max_y <= seed_min_y {
                continue;
            }

            let grow_x0 = seed_min_x.saturating_sub(SEED_GROW_TILES).max(min_x);
            let grow_y0 = seed_min_y.saturating_sub(SEED_GROW_TILES).max(min_y);
            let grow_x1 = (seed_max_x + SEED_GROW_TILES).min(max_x);
            let grow_y1 = (seed_max_y + SEED_GROW_TILES).min(max_y);
            if grow_x1 <= grow_x0 || grow_y1 <= grow_y0 {
                continue;
            }

            let seed_box = tile_roi_box(
                grow_x0,
                grow_y0,
                grow_x1 - 1,
                grow_y1 - 1,
                frame.width,
                frame.height,
                SEED_PAD,
            );
            if roi_box_area(seed_box).saturating_mul(SPLIT_CAP_DEN)
                <= frame_area.saturating_mul(SPLIT_CAP_NUM)
            {
                push_dedup_seed_box(&mut scratch.seed_boxes, seed_box);
            }
        }

        if scratch.seed_boxes.len() >= 2 {
            scratch.roi_boxes.extend_from_slice(&scratch.seed_boxes);
        } else if base_area.saturating_mul(MAX_FRAME_AREA_DEN)
            <= frame_area.saturating_mul(MAX_FRAME_AREA_NUM)
        {
            scratch.roi_boxes.push(base_box);
        }
    }

    RawCcParts {
        roi_count: scratch.roi_boxes.len(),
        cc_us: cc_start.elapsed().as_secs_f64() * 1_000_000.0,
    }
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut field = String::new();
    let mut chars = line.chars().peekable();
    let mut quoted = false;
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                let _ = chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => {
                out.push(std::mem::take(&mut field));
            }
            _ => field.push(ch),
        }
    }
    out.push(field);
    out
}

fn read_frames(
    manifest: &str,
    stills_root: &str,
) -> Result<Vec<Frame>, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(manifest)?;
    let mut frames = Vec::new();
    let mut new_manifest = false;
    for (line_index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let parts = split_csv_line(line);
        if line_index == 0 {
            new_manifest = parts.first().map(String::as_str) == Some("id");
            continue;
        }
        let (label, group, width, height, raw) = if new_manifest {
            if parts.len() < 7 {
                return Err(format!("bad manifest line: {line}").into());
            }
            let label = parts[0].clone();
            let group = label
                .chars()
                .take_while(|ch| !ch.is_ascii_digit())
                .collect::<String>();
            let (width, height) = parts[3]
                .split_once('x')
                .ok_or_else(|| format!("bad resolution in manifest line: {line}"))?;
            (
                label,
                if group.is_empty() {
                    "stills".to_string()
                } else {
                    group
                },
                width.parse()?,
                height.parse()?,
                parts[6].as_str(),
            )
        } else {
            if parts.len() < 7 {
                return Err(format!("bad manifest line: {line}").into());
            }
            (
                parts[0].clone(),
                parts[1].clone(),
                parts[2].parse()?,
                parts[3].parse()?,
                parts[6].as_str(),
            )
        };
        let path = format!("{stills_root}/{raw}");
        let gray_bytes = fs::read(&path)?;
        let gray: Arc<[u8]> = gray_bytes.into();
        if gray.len() != width * height {
            return Err(format!(
                "{path} has {} bytes, expected {}",
                gray.len(),
                width * height
            )
            .into());
        }
        if width % TREE_TILE != 0 || height % TREE_TILE != 0 {
            return Err(
                format!("{label} size {width}x{height} is not divisible by {TREE_TILE}").into(),
            );
        }
        frames.push(Frame {
            label,
            group,
            width,
            height,
            gray,
        });
    }
    Ok(frames)
}

fn print_timing(scope: &str, stage: &str, values: &[f64]) {
    println!(
        "timing,{scope},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
        values.len(),
        avg(values),
        percentile(values.to_vec(), 0.50),
        percentile(values.to_vec(), 0.90),
        percentile(values.to_vec(), 0.95),
        percentile(values.to_vec(), 0.99),
        max_value(values),
    );
}

fn print_frame_samples(frame: &FrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.roi.len().max(1) as f64;
    for (stage, values) in [
        ("mask_neon_fastedge_counts", frame.mask.as_slice()),
        ("roi_tile_tree_from_counts", frame.roi.as_slice()),
        ("total_mask_plus_roi", frame.total.as_slice()),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_gap_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_full_fastedge", frame.mask.as_slice()),
        ("counts_from_mask", frame.counts.as_slice()),
        ("roi_pixel_components", frame.pixel.as_slice()),
        ("roi_split_projection", frame.split.as_slice()),
        ("roi_gap16_post", frame.post.as_slice()),
        ("total_gap16_exact", frame.total.as_slice()),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_rawcc_full_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_full_fastedge", frame.mask.as_slice()),
        ("roi_rawcc_p128_a6_pad12", frame.pixel.as_slice()),
        ("total_rawcc_p128_full", frame.total.as_slice()),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_tilecc_counts_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_fused", frame.mask.as_slice()),
        ("roi_tilecc_t24_s256_a4_p8", frame.pixel.as_slice()),
        ("total_tilecc_t24_s256_a4_p8_fused", frame.total.as_slice()),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_tilecc_rowrun_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_fused", frame.mask.as_slice()),
        ("roi_tilecc_t24_s256_a4_p8_rowrun", frame.pixel.as_slice()),
        (
            "total_tilecc_t24_s256_a4_p8_rowrun_fused",
            frame.total.as_slice(),
        ),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_tilecc_hybrid_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_fused", frame.mask.as_slice()),
        (
            "roi_tilecc_hybrid_cap20_h56_g3_p16_w128p112c08",
            frame.pixel.as_slice(),
        ),
        (
            "total_tilecc_hybrid_cap20_h56_g3_p16_w128p112c08_fused",
            frame.total.as_slice(),
        ),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_tilecc_hybrid_rowrun_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_fused", frame.mask.as_slice()),
        (
            "roi_tilecc_hybrid_rowrun_cap20_h56_g3_p16_w128p112c08",
            frame.pixel.as_slice(),
        ),
        (
            "total_tilecc_hybrid_rowrun_cap20_h56_g3_p16_w128p112c08_fused",
            frame.total.as_slice(),
        ),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_tilecc_hybrid_seedrun_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_fused", frame.mask.as_slice()),
        (
            "roi_tilecc_hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08",
            frame.pixel.as_slice(),
        ),
        (
            "total_tilecc_hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08_fused",
            frame.total.as_slice(),
        ),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_tilecc_hybrid_seedrun_cellstats_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_cell16_fused", frame.mask.as_slice()),
        (
            "roi_tilecc_hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08",
            frame.pixel.as_slice(),
        ),
        (
            "total_tilecc_hybrid_seedrun_s160_cellstats_cap20_h56_g3_p16_w128p112c08_fused",
            frame.total.as_slice(),
        ),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_tilecc_hybrid_seedrun_splitcount_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_split2_fused", frame.mask.as_slice()),
        (
            "roi_tilecc_hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08",
            frame.pixel.as_slice(),
        ),
        (
            "total_tilecc_hybrid_seedrun_s160_split2_cap20_h56_g3_p16_w128p112c08_fused",
            frame.total.as_slice(),
        ),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_tilecc_hybrid_seedrun_splitcount_balanced_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_split2_balanced_fused", frame.mask.as_slice()),
        (
            "roi_tilecc_hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08",
            frame.pixel.as_slice(),
        ),
        (
            "total_tilecc_hybrid_seedrun_s160_split2_balanced_cap20_h56_g3_p16_w128p112c08_fused",
            frame.total.as_slice(),
        ),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_tilecc_hybrid_seedrun_splitcount_named_frame_samples(
    frame: &GapFrameSamples,
    mask_stage: &str,
    total_stage: &str,
) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        (mask_stage, frame.mask.as_slice()),
        (
            "roi_tilecc_hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08",
            frame.pixel.as_slice(),
        ),
        (total_stage, frame.total.as_slice()),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_countgrid_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_full_fastedge", frame.mask.as_slice()),
        ("counts_from_mask", frame.counts.as_slice()),
        ("roi_countgrid_split", frame.split.as_slice()),
        ("roi_countgrid_post", frame.post.as_slice()),
        ("total_countgrid_exact", frame.total.as_slice()),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_countgrid_fused_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_fused", frame.mask.as_slice()),
        ("roi_countgrid_split", frame.split.as_slice()),
        ("roi_countgrid_post", frame.post.as_slice()),
        ("total_countgrid_fused", frame.total.as_slice()),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_countgrid_hyst_fused_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_fused", frame.mask.as_slice()),
        ("roi_countgrid_hyst_split", frame.split.as_slice()),
        ("roi_countgrid_hyst_post", frame.post.as_slice()),
        ("total_countgrid_hyst_fused", frame.total.as_slice()),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_countgrid_hyst_axis_d6_fused_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_fused", frame.mask.as_slice()),
        ("roi_countgrid_hyst_axis_d6_split", frame.split.as_slice()),
        ("roi_countgrid_hyst_axis_d6_post", frame.post.as_slice()),
        ("total_countgrid_hyst_axis_d6_fused", frame.total.as_slice()),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_countgrid_hyst_support_sm_fused_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_fused", frame.mask.as_slice()),
        (
            "roi_countgrid_hyst_support_sm_split",
            frame.split.as_slice(),
        ),
        ("roi_countgrid_hyst_support_sm_post", frame.post.as_slice()),
        (
            "total_countgrid_hyst_support_sm_fused",
            frame.total.as_slice(),
        ),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_countgrid_hyst_noforce_support_sm_fused_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_fused", frame.mask.as_slice()),
        (
            "roi_countgrid_hyst_noforce_support_sm_split",
            frame.split.as_slice(),
        ),
        (
            "roi_countgrid_hyst_noforce_support_sm_post",
            frame.post.as_slice(),
        ),
        (
            "total_countgrid_hyst_noforce_support_sm_fused",
            frame.total.as_slice(),
        ),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn print_countgrid_hyst_noforce_support_sm_overlap_fused_frame_samples(frame: &GapFrameSamples) {
    let mask_pixels_avg = frame.mask_pixels_sum as f64 / frame.mask.len().max(1) as f64;
    let roi_count_avg = frame.roi_count_sum as f64 / frame.total.len().max(1) as f64;
    for (stage, values) in [
        ("mask_counts_fused", frame.mask.as_slice()),
        (
            "roi_countgrid_hyst_noforce_support_sm_overlap_split",
            frame.split.as_slice(),
        ),
        (
            "roi_countgrid_hyst_noforce_support_sm_overlap_post",
            frame.post.as_slice(),
        ),
        (
            "total_countgrid_hyst_noforce_support_sm_overlap_fused",
            frame.total.as_slice(),
        ),
    ] {
        println!(
            "frame_timing,{},{},{},{},{stage},{},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1}",
            frame.label,
            frame.group,
            frame.width,
            frame.height,
            values.len(),
            avg(values),
            percentile(values.to_vec(), 0.50),
            percentile(values.to_vec(), 0.95),
            max_value(values),
            mask_pixels_avg,
            roi_count_avg,
        );
    }
}

fn pin_to_cpu(cpu: usize) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    unsafe {
        let mut mask = 0u64;
        if cpu >= 64 {
            return Err("cpu index >= 64 is unsupported".into());
        }
        mask |= 1u64 << cpu;
        let rc = sched_setaffinity(0, std::mem::size_of::<u64>(), &mask as *const u64);
        if rc != 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
    }
    Ok(())
}

fn lock_memory_pages() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    unsafe {
        const MCL_CURRENT: i32 = 1;
        const MCL_FUTURE: i32 = 2;
        let rc = mlockall(MCL_CURRENT | MCL_FUTURE);
        if rc != 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut manifest = "/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest.csv".to_string();
    let mut stills_root = "/var/lib/helios/eidos-opencv-neon/eidos/stills".to_string();
    let mut repeats = 100usize;
    let mut warmup = 5usize;
    let mut pin_cpu = None;
    let mut mlock = false;
    let mut roi_mode = "tree_counts".to_string();

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--manifest" => manifest = args.next().ok_or("missing --manifest value")?,
            "--stills-root" => stills_root = args.next().ok_or("missing --stills-root value")?,
            "--repeats" => repeats = args.next().ok_or("missing --repeats value")?.parse()?,
            "--warmup" => warmup = args.next().ok_or("missing --warmup value")?.parse()?,
            "--pin-cpu" => pin_cpu = Some(args.next().ok_or("missing --pin-cpu value")?.parse()?),
            "--mlock" => mlock = true,
            "--roi-mode" => roi_mode = args.next().ok_or("missing --roi-mode value")?,
            other => return Err(format!("unknown arg {other}").into()),
        }
    }

    if let Some(cpu) = pin_cpu {
        if let Err(err) = pin_to_cpu(cpu) {
            eprintln!("pin_cpu_failed={err}");
        }
    }
    if mlock {
        if let Err(err) = lock_memory_pages() {
            eprintln!("mlock_failed={err}");
        }
    }

    let frames = read_frames(&manifest, &stills_root)?;
    let mut scratch = Scratch::default();
    let grid_worker = GridWorker::new();

    if roi_mode == "rawcc_p128_full" {
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_full,roi=rawcc_p128_a6_pad12_cap40,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask(frame, &mut scratch, Some(&grid_worker));
                let parts = run_rawcc_p128_a6_pad12_parts_from_mask(frame, &mut scratch);
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_rawcc = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts = run_rawcc_p128_a6_pad12_parts_from_mask(frame, &mut scratch);
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_rawcc.push(parts.cc_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.pixel.push(parts.cc_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_full_fastedge", &all_mask);
        print_timing("all_stills", "roi_rawcc_p128_a6_pad12", &all_rawcc);
        print_timing("all_stills", "total_rawcc_p128_full", &all_total);
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            print_rawcc_full_frame_samples(frame);
        }
        return Ok(());
    } else if roi_mode == "tilecc_t24_s256_a4_p8_fused" {
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_counts_fused,roi=tilecc_t24_s256_a4_p8,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let parts = run_tilecc_t24_s256_a4_p8_from_counts(frame, &mut scratch);
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_tilecc = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts = run_tilecc_t24_s256_a4_p8_from_counts(frame, &mut scratch);
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_tilecc.push(parts.cc_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.pixel.push(parts.cc_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_counts_fused", &all_mask);
        print_timing("all_stills", "roi_tilecc_t24_s256_a4_p8", &all_tilecc);
        print_timing(
            "all_stills",
            "total_tilecc_t24_s256_a4_p8_fused",
            &all_total,
        );
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            print_tilecc_counts_frame_samples(frame);
        }
        return Ok(());
    } else if roi_mode == "tilecc_t24_s256_a4_p8_rowrun_fused" {
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_counts_fused,roi=tilecc_t24_s256_a4_p8_rowrun,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let parts = run_tilecc_t24_s256_a4_p8_rowrun_from_counts(frame, &mut scratch);
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_tilecc = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts = run_tilecc_t24_s256_a4_p8_rowrun_from_counts(frame, &mut scratch);
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_tilecc.push(parts.cc_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.pixel.push(parts.cc_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_counts_fused", &all_mask);
        print_timing(
            "all_stills",
            "roi_tilecc_t24_s256_a4_p8_rowrun",
            &all_tilecc,
        );
        print_timing(
            "all_stills",
            "total_tilecc_t24_s256_a4_p8_rowrun_fused",
            &all_total,
        );
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            print_tilecc_rowrun_frame_samples(frame);
        }
        return Ok(());
    } else if roi_mode == "tilecc_hybrid_cap20_h56_g3_p16_w128p112c08_fused" {
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_counts_fused,roi=tilecc_hybrid_cap20_h56_g3_p16_w128p112c08,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let parts =
                    run_tilecc_hybrid_cap20_h56_g3_p16_w128p112c08_from_counts(frame, &mut scratch);
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_tilecc = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts =
                    run_tilecc_hybrid_cap20_h56_g3_p16_w128p112c08_from_counts(frame, &mut scratch);
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_tilecc.push(parts.cc_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.pixel.push(parts.cc_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_counts_fused", &all_mask);
        print_timing(
            "all_stills",
            "roi_tilecc_hybrid_cap20_h56_g3_p16_w128p112c08",
            &all_tilecc,
        );
        print_timing(
            "all_stills",
            "total_tilecc_hybrid_cap20_h56_g3_p16_w128p112c08_fused",
            &all_total,
        );
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            print_tilecc_hybrid_frame_samples(frame);
        }
        return Ok(());
    } else if roi_mode == "tilecc_hybrid_rowrun_cap20_h56_g3_p16_w128p112c08_fused" {
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_counts_fused,roi=tilecc_hybrid_rowrun_cap20_h56_g3_p16_w128p112c08,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let parts = run_tilecc_hybrid_rowrun_cap20_h56_g3_p16_w128p112c08_from_counts(
                    frame,
                    &mut scratch,
                );
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_tilecc = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts = run_tilecc_hybrid_rowrun_cap20_h56_g3_p16_w128p112c08_from_counts(
                    frame,
                    &mut scratch,
                );
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_tilecc.push(parts.cc_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.pixel.push(parts.cc_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_counts_fused", &all_mask);
        print_timing(
            "all_stills",
            "roi_tilecc_hybrid_rowrun_cap20_h56_g3_p16_w128p112c08",
            &all_tilecc,
        );
        print_timing(
            "all_stills",
            "total_tilecc_hybrid_rowrun_cap20_h56_g3_p16_w128p112c08_fused",
            &all_total,
        );
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            print_tilecc_hybrid_rowrun_frame_samples(frame);
        }
        return Ok(());
    } else if roi_mode == "tilecc_hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode == "tilecc_hybrid_seedrun_s160_cellstats_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode == "tilecc_hybrid_seedrun_s160_split2_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode == "tilecc_hybrid_seedrun_s160_split2p40_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode == "tilecc_hybrid_seedrun_s160_split2p45_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode == "tilecc_hybrid_seedrun_s160_split2p55_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode == "tilecc_hybrid_seedrun_s160_split2p60_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode == "tilecc_hybrid_seedrun_s160_split2p65_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode == "tilecc_hybrid_seedrun_s160_split2p70_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode == "tilecc_hybrid_seedrun_s160_split2p75_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode == "tilecc_hybrid_seedrun_s160_split2stripe_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode
            == "tilecc_hybrid_seedrun_s160_split2_balanced_cap20_h56_g3_p16_w128p112c08_fused"
        || roi_mode == "tilecc_hybrid_seedrun_cap20_h56_g3_p16_w128p112c08_fused"
    {
        let use_cellstats =
            roi_mode == "tilecc_hybrid_seedrun_s160_cellstats_cap20_h56_g3_p16_w128p112c08_fused";
        let use_split_counts = roi_mode
            == "tilecc_hybrid_seedrun_s160_split2_cap20_h56_g3_p16_w128p112c08_fused"
            || roi_mode
                == "tilecc_hybrid_seedrun_s160_split2p40_cap20_h56_g3_p16_w128p112c08_fused"
            || roi_mode
                == "tilecc_hybrid_seedrun_s160_split2p45_cap20_h56_g3_p16_w128p112c08_fused"
            || roi_mode
                == "tilecc_hybrid_seedrun_s160_split2p55_cap20_h56_g3_p16_w128p112c08_fused"
            || roi_mode
                == "tilecc_hybrid_seedrun_s160_split2p60_cap20_h56_g3_p16_w128p112c08_fused"
            || roi_mode
                == "tilecc_hybrid_seedrun_s160_split2p65_cap20_h56_g3_p16_w128p112c08_fused"
            || roi_mode
                == "tilecc_hybrid_seedrun_s160_split2p70_cap20_h56_g3_p16_w128p112c08_fused"
            || roi_mode
                == "tilecc_hybrid_seedrun_s160_split2p75_cap20_h56_g3_p16_w128p112c08_fused"
            || roi_mode
                == "tilecc_hybrid_seedrun_s160_split2stripe_cap20_h56_g3_p16_w128p112c08_fused"
            || roi_mode
                == "tilecc_hybrid_seedrun_s160_split2_balanced_cap20_h56_g3_p16_w128p112c08_fused";
        let use_balanced_split = roi_mode
            == "tilecc_hybrid_seedrun_s160_split2_balanced_cap20_h56_g3_p16_w128p112c08_fused";
        let use_stripe_split = roi_mode
            == "tilecc_hybrid_seedrun_s160_split2stripe_cap20_h56_g3_p16_w128p112c08_fused";
        let split_percent = if roi_mode
            == "tilecc_hybrid_seedrun_s160_split2p40_cap20_h56_g3_p16_w128p112c08_fused"
        {
            40
        } else if roi_mode
            == "tilecc_hybrid_seedrun_s160_split2p45_cap20_h56_g3_p16_w128p112c08_fused"
        {
            45
        } else if roi_mode
            == "tilecc_hybrid_seedrun_s160_split2p55_cap20_h56_g3_p16_w128p112c08_fused"
        {
            55
        } else if roi_mode
            == "tilecc_hybrid_seedrun_s160_split2p60_cap20_h56_g3_p16_w128p112c08_fused"
        {
            60
        } else if roi_mode
            == "tilecc_hybrid_seedrun_s160_split2p65_cap20_h56_g3_p16_w128p112c08_fused"
        {
            65
        } else if roi_mode
            == "tilecc_hybrid_seedrun_s160_split2p70_cap20_h56_g3_p16_w128p112c08_fused"
        {
            70
        } else if roi_mode
            == "tilecc_hybrid_seedrun_s160_split2p75_cap20_h56_g3_p16_w128p112c08_fused"
        {
            75
        } else {
            50
        };
        let split_suffix = if use_balanced_split {
            "split2_balanced".to_string()
        } else if use_stripe_split {
            "split2stripe".to_string()
        } else if use_split_counts {
            format!("split2p{split_percent}")
        } else {
            String::new()
        };
        let mask_stage = if use_cellstats {
            "mask_counts_cell16_fused".to_string()
        } else if use_split_counts {
            format!("mask_counts_{split_suffix}_fused")
        } else {
            "mask_counts_fused".to_string()
        };
        let total_stage = if use_cellstats {
            "total_tilecc_hybrid_seedrun_s160_cellstats_cap20_h56_g3_p16_w128p112c08_fused"
                .to_string()
        } else if use_split_counts {
            format!(
                "total_tilecc_hybrid_seedrun_s160_{split_suffix}_cap20_h56_g3_p16_w128p112c08_fused"
            )
        } else {
            "total_tilecc_hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08_fused".to_string()
        };
        println!(
            "target_arch={},frames={},repeats={},mask={},roi=tilecc_hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            if use_cellstats {
                "fastedge_t32_r1_thr6_rng12_counts_cell16_fused".to_string()
            } else if use_split_counts {
                format!("fastedge_t32_r1_thr6_rng12_counts_{split_suffix}_fused")
            } else {
                "fastedge_t32_r1_thr6_rng12_counts_fused".to_string()
            },
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = if use_cellstats {
                    run_fastedge_mask_counts_cellstats(frame, &mut scratch)
                } else if use_split_counts {
                    run_fastedge_mask_counts_split(
                        frame,
                        &mut scratch,
                        &grid_worker,
                        use_balanced_split,
                        split_percent,
                        use_stripe_split,
                    )
                } else {
                    run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker))
                };
                let parts = run_tilecc_hybrid_seedrun_cap20_h56_g3_p16_w128p112c08_from_counts(
                    frame,
                    &mut scratch,
                );
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_tilecc = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = if use_cellstats {
                    run_fastedge_mask_counts_cellstats(frame, &mut scratch)
                } else if use_split_counts {
                    run_fastedge_mask_counts_split(
                        frame,
                        &mut scratch,
                        &grid_worker,
                        use_balanced_split,
                        split_percent,
                        use_stripe_split,
                    )
                } else {
                    run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker))
                };
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts = run_tilecc_hybrid_seedrun_cap20_h56_g3_p16_w128p112c08_from_counts(
                    frame,
                    &mut scratch,
                );
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_tilecc.push(parts.cc_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.pixel.push(parts.cc_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", &mask_stage, &all_mask);
        print_timing(
            "all_stills",
            "roi_tilecc_hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08",
            &all_tilecc,
        );
        print_timing("all_stills", &total_stage, &all_total);
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            if use_cellstats {
                print_tilecc_hybrid_seedrun_cellstats_frame_samples(frame);
            } else if use_split_counts {
                print_tilecc_hybrid_seedrun_splitcount_named_frame_samples(
                    frame,
                    &mask_stage,
                    &total_stage,
                );
            } else {
                print_tilecc_hybrid_seedrun_frame_samples(frame);
            }
        }
        return Ok(());
    } else if roi_mode == "gap16" {
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_full,roi=hybrid_pixel_split16_drop22c4_gap16_prune512_contain85_p25_expand2,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask(frame, &mut scratch, Some(&grid_worker));
                let parts = run_gap16_roi_parts(frame, &mut scratch);
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_counts = Vec::with_capacity(frames.len() * repeats);
        let mut all_pixel = Vec::with_capacity(frames.len() * repeats);
        let mut all_split = Vec::with_capacity(frames.len() * repeats);
        let mut all_post = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts = run_gap16_roi_parts(frame, &mut scratch);
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_counts.push(parts.counts_us);
                all_pixel.push(parts.pixel_us);
                all_split.push(parts.split_us);
                all_post.push(parts.post_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.counts.push(parts.counts_us);
                samples.pixel.push(parts.pixel_us);
                samples.split.push(parts.split_us);
                samples.post.push(parts.post_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_full_fastedge", &all_mask);
        print_timing("all_stills", "counts_from_mask", &all_counts);
        print_timing("all_stills", "roi_pixel_components", &all_pixel);
        print_timing("all_stills", "roi_split_projection", &all_split);
        print_timing("all_stills", "roi_gap16_post", &all_post);
        print_timing("all_stills", "total_gap16_exact", &all_total);
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            print_gap_frame_samples(frame);
        }
        return Ok(());
    } else if roi_mode == "countgrid_hyst_noforce_support_sm_fused"
        || roi_mode == "countgrid_hyst_noforce_support_sm_overlap_fused"
    {
        let overlap_mode = roi_mode == "countgrid_hyst_noforce_support_sm_overlap_fused";
        let roi_label = if overlap_mode {
            "cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_overlap65"
        } else {
            "cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03"
        };
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_counts_fused,roi={},manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            roi_label,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let parts = if overlap_mode {
                    run_countgrid_hyst_noforce_support_sm_overlap_roi_parts_from_counts(
                        frame,
                        &mut scratch,
                    )
                } else {
                    run_countgrid_hyst_noforce_support_sm_roi_parts_from_counts(frame, &mut scratch)
                };
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_split = Vec::with_capacity(frames.len() * repeats);
        let mut all_post = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts = if overlap_mode {
                    run_countgrid_hyst_noforce_support_sm_overlap_roi_parts_from_counts(
                        frame,
                        &mut scratch,
                    )
                } else {
                    run_countgrid_hyst_noforce_support_sm_roi_parts_from_counts(frame, &mut scratch)
                };
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_split.push(parts.split_us);
                all_post.push(parts.post_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.split.push(parts.split_us);
                samples.post.push(parts.post_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_counts_fused", &all_mask);
        if overlap_mode {
            print_timing(
                "all_stills",
                "roi_countgrid_hyst_noforce_support_sm_overlap_split",
                &all_split,
            );
            print_timing(
                "all_stills",
                "roi_countgrid_hyst_noforce_support_sm_overlap_post",
                &all_post,
            );
            print_timing(
                "all_stills",
                "total_countgrid_hyst_noforce_support_sm_overlap_fused",
                &all_total,
            );
        } else {
            print_timing(
                "all_stills",
                "roi_countgrid_hyst_noforce_support_sm_split",
                &all_split,
            );
            print_timing(
                "all_stills",
                "roi_countgrid_hyst_noforce_support_sm_post",
                &all_post,
            );
            print_timing(
                "all_stills",
                "total_countgrid_hyst_noforce_support_sm_fused",
                &all_total,
            );
        }
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            if overlap_mode {
                print_countgrid_hyst_noforce_support_sm_overlap_fused_frame_samples(frame);
            } else {
                print_countgrid_hyst_noforce_support_sm_fused_frame_samples(frame);
            }
        }
        return Ok(());
    } else if roi_mode == "countgrid_hyst_support_sm_fused" {
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_counts_fused,roi=cg_hyst_s24g16_span20_area260_v75_p6_support24_d04_a25_sm32_f03,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let parts =
                    run_countgrid_hyst_support_sm_roi_parts_from_counts(frame, &mut scratch);
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_split = Vec::with_capacity(frames.len() * repeats);
        let mut all_post = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts =
                    run_countgrid_hyst_support_sm_roi_parts_from_counts(frame, &mut scratch);
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_split.push(parts.split_us);
                all_post.push(parts.post_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.split.push(parts.split_us);
                samples.post.push(parts.post_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_counts_fused", &all_mask);
        print_timing(
            "all_stills",
            "roi_countgrid_hyst_support_sm_split",
            &all_split,
        );
        print_timing(
            "all_stills",
            "roi_countgrid_hyst_support_sm_post",
            &all_post,
        );
        print_timing(
            "all_stills",
            "total_countgrid_hyst_support_sm_fused",
            &all_total,
        );
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            print_countgrid_hyst_support_sm_fused_frame_samples(frame);
        }
        return Ok(());
    } else if roi_mode == "countgrid_hyst_axis_d6_fused" {
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_counts_fused,roi=cg_hyst_s24g16_span20_area260_v75_p6_g8_a12_axis24_o60_d6,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let parts = run_countgrid_hyst_axis_d6_roi_parts_from_counts(frame, &mut scratch);
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_split = Vec::with_capacity(frames.len() * repeats);
        let mut all_post = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts = run_countgrid_hyst_axis_d6_roi_parts_from_counts(frame, &mut scratch);
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_split.push(parts.split_us);
                all_post.push(parts.post_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.split.push(parts.split_us);
                samples.post.push(parts.post_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_counts_fused", &all_mask);
        print_timing("all_stills", "roi_countgrid_hyst_axis_d6_split", &all_split);
        print_timing("all_stills", "roi_countgrid_hyst_axis_d6_post", &all_post);
        print_timing(
            "all_stills",
            "total_countgrid_hyst_axis_d6_fused",
            &all_total,
        );
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            print_countgrid_hyst_axis_d6_fused_frame_samples(frame);
        }
        return Ok(());
    } else if roi_mode == "countgrid_hyst_fused" {
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_counts_fused,roi=cg_hyst_s24g16_span20_area260_v75_p6_g8_a12,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let parts = run_countgrid_hyst_roi_parts_from_counts(frame, &mut scratch);
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_split = Vec::with_capacity(frames.len() * repeats);
        let mut all_post = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts = run_countgrid_hyst_roi_parts_from_counts(frame, &mut scratch);
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_split.push(parts.split_us);
                all_post.push(parts.post_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.split.push(parts.split_us);
                samples.post.push(parts.post_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_counts_fused", &all_mask);
        print_timing("all_stills", "roi_countgrid_hyst_split", &all_split);
        print_timing("all_stills", "roi_countgrid_hyst_post", &all_post);
        print_timing("all_stills", "total_countgrid_hyst_fused", &all_total);
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            print_countgrid_hyst_fused_frame_samples(frame);
        }
        return Ok(());
    } else if roi_mode == "countgrid_fused" {
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_counts_fused,roi=cg_s20_span16_area180_v70_g16_a10,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let parts = run_countgrid_roi_parts_from_counts(frame, &mut scratch);
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_split = Vec::with_capacity(frames.len() * repeats);
        let mut all_post = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts = run_countgrid_roi_parts_from_counts(frame, &mut scratch);
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_split.push(parts.split_us);
                all_post.push(parts.post_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.split.push(parts.split_us);
                samples.post.push(parts.post_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_counts_fused", &all_mask);
        print_timing("all_stills", "roi_countgrid_split", &all_split);
        print_timing("all_stills", "roi_countgrid_post", &all_post);
        print_timing("all_stills", "total_countgrid_fused", &all_total);
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            print_countgrid_fused_frame_samples(frame);
        }
        return Ok(());
    } else if roi_mode == "countgrid" {
        println!(
            "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_full,roi=cg_s20_span16_area180_v70_g16_a10,manifest={}",
            std::env::consts::ARCH,
            frames.len(),
            repeats,
            manifest
        );
        println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
        println!(
            "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
        );

        for _ in 0..warmup {
            for frame in &frames {
                let _ = run_fastedge_mask(frame, &mut scratch, Some(&grid_worker));
                let parts = run_countgrid_roi_parts(frame, &mut scratch);
                std::hint::black_box(parts.roi_count);
            }
        }

        let mut all_mask = Vec::with_capacity(frames.len() * repeats);
        let mut all_counts = Vec::with_capacity(frames.len() * repeats);
        let mut all_split = Vec::with_capacity(frames.len() * repeats);
        let mut all_post = Vec::with_capacity(frames.len() * repeats);
        let mut all_total = Vec::with_capacity(frames.len() * repeats);
        let mut frame_samples: Vec<GapFrameSamples> =
            frames.iter().map(GapFrameSamples::new).collect();

        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let total_start = Instant::now();
                let mask_start = Instant::now();
                let mask_pixels = run_fastedge_mask(frame, &mut scratch, Some(&grid_worker));
                let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
                let parts = run_countgrid_roi_parts(frame, &mut scratch);
                let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;

                all_mask.push(mask_us);
                all_counts.push(parts.counts_us);
                all_split.push(parts.split_us);
                all_post.push(parts.post_us);
                all_total.push(total_us);

                let samples = &mut frame_samples[index];
                samples.mask.push(mask_us);
                samples.counts.push(parts.counts_us);
                samples.split.push(parts.split_us);
                samples.post.push(parts.post_us);
                samples.total.push(total_us);
                samples.mask_pixels_sum += mask_pixels;
                samples.roi_count_sum += parts.roi_count;
                std::hint::black_box(mask_pixels + parts.roi_count);
            }
        }

        print_timing("all_stills", "mask_full_fastedge", &all_mask);
        print_timing("all_stills", "counts_from_mask", &all_counts);
        print_timing("all_stills", "roi_countgrid_split", &all_split);
        print_timing("all_stills", "roi_countgrid_post", &all_post);
        print_timing("all_stills", "total_countgrid_exact", &all_total);
        frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
        for frame in &frame_samples {
            print_countgrid_frame_samples(frame);
        }
        return Ok(());
    } else if roi_mode != "tree_counts" {
        return Err(format!("unknown --roi-mode {roi_mode}").into());
    }

    println!(
        "target_arch={},frames={},repeats={},mask=fastedge_t32_r1_thr6_rng12_counts,roi=cheap_tree5_thr04_d1_rows8_from_counts,manifest={}",
        std::env::consts::ARCH,
        frames.len(),
        repeats,
        manifest
    );
    println!("kind,scope,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
    println!(
        "kind,label,group,width,height,stage,samples,avg_us,p50_us,p95_us,max_us,mask_pixels_avg,roi_count_avg"
    );

    for _ in 0..warmup {
        for frame in &frames {
            let _ = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
            let roi_count = run_roi_tree_from_counts(frame, &mut scratch);
            std::hint::black_box(roi_count);
        }
    }

    let mut all_mask = Vec::with_capacity(frames.len() * repeats);
    let mut all_roi = Vec::with_capacity(frames.len() * repeats);
    let mut all_total = Vec::with_capacity(frames.len() * repeats);
    let mut frame_samples: Vec<FrameSamples> = frames.iter().map(FrameSamples::new).collect();

    for _ in 0..repeats {
        for (index, frame) in frames.iter().enumerate() {
            let total_start = Instant::now();
            let mask_start = Instant::now();
            let mask_pixels = run_fastedge_mask_counts(frame, &mut scratch, Some(&grid_worker));
            let mask_us = mask_start.elapsed().as_secs_f64() * 1_000_000.0;
            let roi_start = Instant::now();
            let roi_count = run_roi_tree_from_counts(frame, &mut scratch);
            let roi_us = roi_start.elapsed().as_secs_f64() * 1_000_000.0;
            let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;
            all_mask.push(mask_us);
            all_roi.push(roi_us);
            all_total.push(total_us);
            let samples = &mut frame_samples[index];
            samples.mask.push(mask_us);
            samples.roi.push(roi_us);
            samples.total.push(total_us);
            samples.mask_pixels_sum += mask_pixels;
            samples.roi_count_sum += roi_count;
            std::hint::black_box(mask_pixels + roi_count);
        }
    }

    print_timing("all_stills", "mask_neon_fastedge_counts", &all_mask);
    print_timing("all_stills", "roi_tile_tree_from_counts", &all_roi);
    print_timing("all_stills", "total_mask_plus_roi", &all_total);
    frame_samples.sort_by(|a, b| avg(&b.total).total_cmp(&avg(&a.total)));
    for frame in &frame_samples {
        print_frame_samples(frame);
    }
    Ok(())
}
