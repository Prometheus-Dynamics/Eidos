use std::cmp::min;
use std::env;
use std::fs;
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Instant;

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u64) -> i32;
    fn mlockall(flags: i32) -> i32;
}

#[derive(Clone)]
struct Frame {
    label: String,
    group: String,
    width: usize,
    height: usize,
    gray: Arc<[u8]>,
}

#[derive(Clone, Copy)]
enum MaskVariant {
    TileMean {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanBitpack {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanInterp {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanSubtile {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
        step: usize,
    },
    TileMeanShift2And {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndFused {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndMicro16 {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndMicro16Bitpack {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndThreadedFused {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndWorkerFused {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndWorkerEmitNoCount {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndWorkerBitpack {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndWorkerBitpackSplit {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndWorkerRowsplitBitpack {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndWorkerCompactBitpackSplit {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndWorkerCompactFastEdge {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndWorkerSumCompactSplit {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
    },
    TileMeanShift2AndWorkerBlockBits {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndWorkerGridOnly {
        name: &'static str,
        tile: usize,
        radius: usize,
    },
    TileMeanShift2AndWorkerCountOnly {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanShift2AndSumOnly {
        name: &'static str,
        tile: usize,
        radius: usize,
        threshold: u8,
    },
    BoxDiff {
        name: &'static str,
        kernel: usize,
        threshold: u8,
    },
}

impl MaskVariant {
    fn name(self) -> &'static str {
        match self {
            Self::TileMean { name, .. }
            | Self::TileMeanBitpack { name, .. }
            | Self::TileMeanInterp { name, .. }
            | Self::TileMeanSubtile { name, .. }
            | Self::TileMeanShift2And { name, .. }
            | Self::TileMeanShift2AndFused { name, .. }
            | Self::TileMeanShift2AndMicro16 { name, .. }
            | Self::TileMeanShift2AndMicro16Bitpack { name, .. }
            | Self::TileMeanShift2AndThreadedFused { name, .. }
            | Self::TileMeanShift2AndWorkerFused { name, .. }
            | Self::TileMeanShift2AndWorkerEmitNoCount { name, .. }
            | Self::TileMeanShift2AndWorkerBitpack { name, .. }
            | Self::TileMeanShift2AndWorkerBitpackSplit { name, .. }
            | Self::TileMeanShift2AndWorkerRowsplitBitpack { name, .. }
            | Self::TileMeanShift2AndWorkerCompactBitpackSplit { name, .. }
            | Self::TileMeanShift2AndWorkerCompactFastEdge { name, .. }
            | Self::TileMeanShift2AndWorkerSumCompactSplit { name, .. }
            | Self::TileMeanShift2AndWorkerBlockBits { name, .. }
            | Self::TileMeanShift2AndWorkerGridOnly { name, .. }
            | Self::TileMeanShift2AndWorkerCountOnly { name, .. }
            | Self::TileMeanShift2AndSumOnly { name, .. }
            | Self::BoxDiff { name, .. } => name,
        }
    }
}

#[derive(Default)]
struct Scratch {
    tile_means: Vec<u32>,
    tile_means2: Vec<u32>,
    tile_backgrounds: Vec<u32>,
    tile_backgrounds2: Vec<u32>,
    tile_ranges: Vec<u8>,
    tile_ranges2: Vec<u8>,
    tile_mins: Vec<u8>,
    tile_mins2: Vec<u8>,
    micro_sums: Vec<u32>,
    micro_counts: Vec<u32>,
    micro_mins: Vec<u8>,
    micro_maxs: Vec<u8>,
    micro_sums2: Vec<u32>,
    micro_counts2: Vec<u32>,
    micro_mins2: Vec<u8>,
    micro_maxs2: Vec<u8>,
    mask: Vec<u8>,
    mask2: Vec<u8>,
    bitmask: Vec<u8>,
    integral: Vec<u32>,
}

struct Samples {
    variant: &'static str,
    label: String,
    group: String,
    width: usize,
    height: usize,
    times: Vec<f64>,
    mask_pixels_sum: usize,
}

impl Samples {
    fn new(variant: &'static str, frame: &Frame) -> Self {
        Self {
            variant,
            label: frame.label.clone(),
            group: frame.group.clone(),
            width: frame.width,
            height: frame.height,
            times: Vec::new(),
            mask_pixels_sum: 0,
        }
    }
}

#[derive(Clone)]
struct GridResult {
    tw: usize,
    th: usize,
    backgrounds: Vec<u32>,
    ranges: Vec<u8>,
    mins: Vec<u8>,
}

struct GridJob {
    gray: Arc<[u8]>,
    width: usize,
    height: usize,
    tile: usize,
    radius: usize,
    shift_x: usize,
    shift_y: usize,
    reply: mpsc::SyncSender<GridResult>,
}

struct BitpackEmitJob {
    gray: Arc<[u8]>,
    width: usize,
    height: usize,
    tile: usize,
    threshold: u8,
    min_range: u8,
    y_start: usize,
    y_end: usize,
    tw_a: usize,
    th_a: usize,
    backgrounds_a: Vec<u32>,
    ranges_a: Vec<u8>,
    mins_a: Vec<u8>,
    shifted: GridResult,
    compact: bool,
    reply: mpsc::SyncSender<usize>,
}

struct RowsplitBitpackJob {
    gray: Arc<[u8]>,
    width: usize,
    height: usize,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    y_start: usize,
    y_end: usize,
    reply: mpsc::SyncSender<usize>,
}

enum WorkerJob {
    Shifted(GridJob),
    ShiftedSum(GridJob),
    ShiftedFastEdge(GridJob),
    BitpackEmit(BitpackEmitJob),
    RowsplitBitpack(RowsplitBitpackJob),
    Stop,
}

struct GridWorker {
    sender: mpsc::SyncSender<WorkerJob>,
    handle: Option<thread::JoinHandle<()>>,
}

impl GridWorker {
    fn new() -> Self {
        let (sender, receiver) = mpsc::sync_channel::<WorkerJob>(1);
        let handle = thread::spawn(move || {
            if let Ok(cpu_text) = env::var("GRID_WORKER_CPU") {
                if let Ok(cpu) = cpu_text.parse::<usize>() {
                    if let Err(err) = pin_to_cpu(cpu) {
                        eprintln!("grid_worker_pin_cpu_failed={err}");
                    }
                }
            }
            let mut scratch = Scratch::default();
            while let Ok(message) = receiver.recv() {
                match message {
                    WorkerJob::Shifted(job) => {
                        let frame = Frame {
                            label: String::new(),
                            group: String::new(),
                            width: job.width,
                            height: job.height,
                            gray: job.gray,
                        };
                        let (tw, th) = build_tile_backgrounds_shifted(
                            &frame,
                            &mut scratch,
                            job.tile,
                            job.radius,
                            job.shift_x,
                            job.shift_y,
                        );
                        let count = tw * th;
                        let result = GridResult {
                            tw,
                            th,
                            backgrounds: scratch.tile_backgrounds[..count].to_vec(),
                            ranges: scratch.tile_ranges[..count].to_vec(),
                            mins: scratch.tile_mins[..count].to_vec(),
                        };
                        let _ = job.reply.send(result);
                    }
                    WorkerJob::ShiftedSum(job) => {
                        let frame = Frame {
                            label: String::new(),
                            group: String::new(),
                            width: job.width,
                            height: job.height,
                            gray: job.gray,
                        };
                        let (tw, th) = build_tile_backgrounds_shifted_sum(
                            &frame,
                            &mut scratch,
                            job.tile,
                            job.radius,
                            job.shift_x,
                            job.shift_y,
                        );
                        let count = tw * th;
                        let result = GridResult {
                            tw,
                            th,
                            backgrounds: scratch.tile_backgrounds[..count].to_vec(),
                            ranges: vec![u8::MAX; count],
                            mins: vec![0; count],
                        };
                        let _ = job.reply.send(result);
                    }
                    WorkerJob::ShiftedFastEdge(job) => {
                        let frame = Frame {
                            label: String::new(),
                            group: String::new(),
                            width: job.width,
                            height: job.height,
                            gray: job.gray,
                        };
                        let (tw, th) = build_tile_backgrounds_shifted_fastedge(
                            &frame,
                            &mut scratch,
                            job.tile,
                            job.radius,
                            job.shift_x,
                            job.shift_y,
                        );
                        let count = tw * th;
                        let result = GridResult {
                            tw,
                            th,
                            backgrounds: scratch.tile_backgrounds[..count].to_vec(),
                            ranges: scratch.tile_ranges[..count].to_vec(),
                            mins: scratch.tile_mins[..count].to_vec(),
                        };
                        let _ = job.reply.send(result);
                    }
                    WorkerJob::BitpackEmit(job) => {
                        let frame = Frame {
                            label: String::new(),
                            group: String::new(),
                            width: job.width,
                            height: job.height,
                            gray: job.gray,
                        };
                        let emitted = if job.compact {
                            emit_shifted_and_compact_bitpack_range(
                                &frame,
                                &mut scratch.bitmask,
                                job.tile,
                                job.threshold,
                                job.min_range,
                                job.y_start,
                                job.y_end,
                                job.tw_a,
                                job.th_a,
                                &job.backgrounds_a,
                                &job.ranges_a,
                                &job.mins_a,
                                job.shifted.tw,
                                job.shifted.th,
                                &job.shifted.backgrounds,
                                &job.shifted.ranges,
                                &job.shifted.mins,
                            )
                        } else {
                            emit_shifted_and_bitpack_range(
                                &frame,
                                &mut scratch.bitmask,
                                job.tile,
                                job.threshold,
                                job.min_range,
                                job.y_start,
                                job.y_end,
                                job.tw_a,
                                job.th_a,
                                &job.backgrounds_a,
                                &job.ranges_a,
                                &job.mins_a,
                                job.shifted.tw,
                                job.shifted.th,
                                &job.shifted.backgrounds,
                                &job.shifted.ranges,
                                &job.shifted.mins,
                            )
                        };
                        let _ = job.reply.send(emitted);
                    }
                    WorkerJob::RowsplitBitpack(job) => {
                        let frame = Frame {
                            label: String::new(),
                            group: String::new(),
                            width: job.width,
                            height: job.height,
                            gray: job.gray,
                        };
                        let emitted = run_tilemean_shift2_and_rowsplit_bitpack_range(
                            &frame,
                            &mut scratch,
                            job.tile,
                            job.radius,
                            job.threshold,
                            job.min_range,
                            job.y_start,
                            job.y_end,
                        );
                        let _ = job.reply.send(emitted);
                    }
                    WorkerJob::Stop => break,
                }
            }
        });
        Self {
            sender,
            handle: Some(handle),
        }
    }

    fn start_shifted(
        &self,
        frame: &Frame,
        tile: usize,
        radius: usize,
        shift_x: usize,
        shift_y: usize,
    ) -> mpsc::Receiver<GridResult> {
        let (reply, receiver) = mpsc::sync_channel(0);
        let job = GridJob {
            gray: Arc::clone(&frame.gray),
            width: frame.width,
            height: frame.height,
            tile,
            radius,
            shift_x,
            shift_y,
            reply,
        };
        self.sender
            .send(WorkerJob::Shifted(job))
            .expect("grid worker stopped");
        receiver
    }

    fn start_shifted_sum(
        &self,
        frame: &Frame,
        tile: usize,
        radius: usize,
        shift_x: usize,
        shift_y: usize,
    ) -> mpsc::Receiver<GridResult> {
        let (reply, receiver) = mpsc::sync_channel(0);
        let job = GridJob {
            gray: Arc::clone(&frame.gray),
            width: frame.width,
            height: frame.height,
            tile,
            radius,
            shift_x,
            shift_y,
            reply,
        };
        self.sender
            .send(WorkerJob::ShiftedSum(job))
            .expect("grid worker stopped");
        receiver
    }

    fn start_shifted_fastedge(
        &self,
        frame: &Frame,
        tile: usize,
        radius: usize,
        shift_x: usize,
        shift_y: usize,
    ) -> mpsc::Receiver<GridResult> {
        let (reply, receiver) = mpsc::sync_channel(0);
        let job = GridJob {
            gray: Arc::clone(&frame.gray),
            width: frame.width,
            height: frame.height,
            tile,
            radius,
            shift_x,
            shift_y,
            reply,
        };
        self.sender
            .send(WorkerJob::ShiftedFastEdge(job))
            .expect("grid worker stopped");
        receiver
    }

    #[allow(clippy::too_many_arguments)]
    fn start_bitpack_emit(
        &self,
        frame: &Frame,
        tile: usize,
        threshold: u8,
        min_range: u8,
        y_start: usize,
        y_end: usize,
        tw_a: usize,
        th_a: usize,
        backgrounds_a: Vec<u32>,
        ranges_a: Vec<u8>,
        mins_a: Vec<u8>,
        shifted: GridResult,
        compact: bool,
    ) -> mpsc::Receiver<usize> {
        let (reply, receiver) = mpsc::sync_channel(0);
        let job = BitpackEmitJob {
            gray: Arc::clone(&frame.gray),
            width: frame.width,
            height: frame.height,
            tile,
            threshold,
            min_range,
            y_start,
            y_end,
            tw_a,
            th_a,
            backgrounds_a,
            ranges_a,
            mins_a,
            shifted,
            compact,
            reply,
        };
        self.sender
            .send(WorkerJob::BitpackEmit(job))
            .expect("grid worker stopped");
        receiver
    }

    #[allow(clippy::too_many_arguments)]
    fn start_rowsplit_bitpack(
        &self,
        frame: &Frame,
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
        y_start: usize,
        y_end: usize,
    ) -> mpsc::Receiver<usize> {
        let (reply, receiver) = mpsc::sync_channel(0);
        let job = RowsplitBitpackJob {
            gray: Arc::clone(&frame.gray),
            width: frame.width,
            height: frame.height,
            tile,
            radius,
            threshold,
            min_range,
            y_start,
            y_end,
            reply,
        };
        self.sender
            .send(WorkerJob::RowsplitBitpack(job))
            .expect("grid worker stopped");
        receiver
    }
}

impl Drop for GridWorker {
    fn drop(&mut self) {
        let _ = self.sender.send(WorkerJob::Stop);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn variants() -> Vec<MaskVariant> {
    let all = vec![
        MaskVariant::TileMean {
            name: "current_tilemean_t32_r1_thr8_rng12",
            tile: 32,
            radius: 1,
            threshold: 8,
            min_range: 12,
        },
        MaskVariant::TileMean {
            name: "tilemean_t32_r1_thr6_rng12",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMean {
            name: "tilemean_t32_r1_thr8_rng8",
            tile: 32,
            radius: 1,
            threshold: 8,
            min_range: 8,
        },
        MaskVariant::TileMean {
            name: "tilemean_t32_r1_thr8_rng16",
            tile: 32,
            radius: 1,
            threshold: 8,
            min_range: 16,
        },
        MaskVariant::TileMeanBitpack {
            name: "bitpack_tilemean_t32_r1_thr8_rng12",
            tile: 32,
            radius: 1,
            threshold: 8,
            min_range: 12,
        },
        MaskVariant::TileMeanBitpack {
            name: "bitpack_tilemean_t32_r1_thr8_rng16",
            tile: 32,
            radius: 1,
            threshold: 8,
            min_range: 16,
        },
        MaskVariant::TileMeanBitpack {
            name: "bitpack_tilemean_t32_r1_thr6_rng12",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanInterp {
            name: "interp_tilemean_t32_r1_thr6_rng12",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanSubtile {
            name: "sub8_tilemean_t32_r1_thr6_rng12",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
            step: 8,
        },
        MaskVariant::TileMeanSubtile {
            name: "sub4_tilemean_t32_r1_thr6_rng12",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
            step: 4,
        },
        MaskVariant::TileMeanShift2And {
            name: "tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndFused {
            name: "fused_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndMicro16 {
            name: "micro16_fused_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndMicro16Bitpack {
            name: "micro16_bitpack_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndThreadedFused {
            name: "thread2_fused_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerFused {
            name: "worker2_fused_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerEmitNoCount {
            name: "worker2_emitnocount_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpack {
            name: "worker2_bitpack_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpackSplit {
            name: "worker2_splitbitpack_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerRowsplitBitpack {
            name: "worker2_rowsplit_bitpack_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerCompactBitpackSplit {
            name: "worker2_compactbitpack_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerCompactFastEdge {
            name: "worker2_compactfastedge_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerSumCompactSplit {
            name: "worker2_sumcompact_tilemean_t32_r1_thr6_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
        },
        MaskVariant::TileMeanShift2AndWorkerSumCompactSplit {
            name: "worker2_sumcompact_tilemean_t32_r1_thr8_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 8,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpack {
            name: "worker2_bitpack_tilemean_t32_r1_thr7_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 7,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpackSplit {
            name: "worker2_splitbitpack_tilemean_t32_r1_thr7_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 7,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpack {
            name: "worker2_bitpack_tilemean_t32_r1_thr8_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 8,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpackSplit {
            name: "worker2_splitbitpack_tilemean_t32_r1_thr8_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 8,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpack {
            name: "worker2_bitpack_tilemean_t48_r1_thr6_rng16_shift2_and",
            tile: 48,
            radius: 1,
            threshold: 6,
            min_range: 16,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpackSplit {
            name: "worker2_splitbitpack_tilemean_t48_r1_thr6_rng16_shift2_and",
            tile: 48,
            radius: 1,
            threshold: 6,
            min_range: 16,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpack {
            name: "worker2_bitpack_tilemean_t40_r1_thr6_rng16_shift2_and",
            tile: 40,
            radius: 1,
            threshold: 6,
            min_range: 16,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpackSplit {
            name: "worker2_splitbitpack_tilemean_t40_r1_thr6_rng16_shift2_and",
            tile: 40,
            radius: 1,
            threshold: 6,
            min_range: 16,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpackSplit {
            name: "worker2_splitbitpack_tilemean_t64_r1_thr6_rng12_shift2_and",
            tile: 64,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpackSplit {
            name: "worker2_splitbitpack_tilemean_t64_r1_thr6_rng16_shift2_and",
            tile: 64,
            radius: 1,
            threshold: 6,
            min_range: 16,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpackSplit {
            name: "worker2_splitbitpack_tilemean_t64_r1_thr6_rng20_shift2_and",
            tile: 64,
            radius: 1,
            threshold: 6,
            min_range: 20,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpackSplit {
            name: "worker2_splitbitpack_tilemean_t80_r1_thr6_rng16_shift2_and",
            tile: 80,
            radius: 1,
            threshold: 6,
            min_range: 16,
        },
        MaskVariant::TileMeanShift2AndWorkerBitpackSplit {
            name: "worker2_splitbitpack_tilemean_t80_r1_thr6_rng20_shift2_and",
            tile: 80,
            radius: 1,
            threshold: 6,
            min_range: 20,
        },
        MaskVariant::TileMeanShift2AndWorkerBlockBits {
            name: "worker2_blockbits_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndWorkerBlockBits {
            name: "worker2_blockbits_tilemean_t32_r1_thr8_rng8_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 8,
            min_range: 8,
        },
        MaskVariant::TileMeanShift2AndWorkerGridOnly {
            name: "worker2_gridonly_tilemean_t32_r1_shift2",
            tile: 32,
            radius: 1,
        },
        MaskVariant::TileMeanShift2AndWorkerCountOnly {
            name: "worker2_countonly_tilemean_t32_r1_thr6_rng12_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMeanShift2AndSumOnly {
            name: "sumonly_fused_tilemean_t32_r1_thr6_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 6,
        },
        MaskVariant::TileMeanShift2AndSumOnly {
            name: "sumonly_fused_tilemean_t32_r1_thr8_shift2_and",
            tile: 32,
            radius: 1,
            threshold: 8,
        },
        MaskVariant::TileMean {
            name: "tilemean_t24_r1_thr6_rng12",
            tile: 24,
            radius: 1,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::TileMean {
            name: "tilemean_t16_r2_thr6_rng12",
            tile: 16,
            radius: 2,
            threshold: 6,
            min_range: 12,
        },
        MaskVariant::BoxDiff {
            name: "boxdiff_k61_thr6_adapt_mean_equiv",
            kernel: 61,
            threshold: 6,
        },
        MaskVariant::BoxDiff {
            name: "boxdiff_k61_thr8",
            kernel: 61,
            threshold: 8,
        },
        MaskVariant::BoxDiff {
            name: "boxdiff_k61_thr12",
            kernel: 61,
            threshold: 12,
        },
    ];
    if let Ok(filter) = env::var("MASK_VARIANTS") {
        let wanted: Vec<&str> = filter
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .collect();
        if !wanted.is_empty() {
            return all
                .into_iter()
                .filter(|variant| wanted.iter().any(|name| *name == variant.name()))
                .collect();
        }
    }
    all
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

    if x1 - x0 == 48 {
        let mut sum_acc0 = vdupq_n_u16(0);
        let mut sum_acc1 = vdupq_n_u16(0);
        let mut sum_acc2 = vdupq_n_u16(0);
        let mut min_acc0 = vdupq_n_u8(u8::MAX);
        let mut min_acc1 = vdupq_n_u8(u8::MAX);
        let mut min_acc2 = vdupq_n_u8(u8::MAX);
        let mut max_acc0 = vdupq_n_u8(0);
        let mut max_acc1 = vdupq_n_u8(0);
        let mut max_acc2 = vdupq_n_u8(0);
        for y in y0..y1 {
            let base = src.as_ptr().add(y * stride + x0);
            let v0 = vld1q_u8(base);
            let v1 = vld1q_u8(base.add(16));
            let v2 = vld1q_u8(base.add(32));
            sum_acc0 = vpadalq_u8(sum_acc0, v0);
            sum_acc1 = vpadalq_u8(sum_acc1, v1);
            sum_acc2 = vpadalq_u8(sum_acc2, v2);
            min_acc0 = vminq_u8(min_acc0, v0);
            min_acc1 = vminq_u8(min_acc1, v1);
            min_acc2 = vminq_u8(min_acc2, v2);
            max_acc0 = vmaxq_u8(max_acc0, v0);
            max_acc1 = vmaxq_u8(max_acc1, v1);
            max_acc2 = vmaxq_u8(max_acc2, v2);
        }
        let sum = (vaddlvq_u16(sum_acc0) as u32)
            .saturating_add(vaddlvq_u16(sum_acc1) as u32)
            .saturating_add(vaddlvq_u16(sum_acc2) as u32);
        let min_value = vminvq_u8(vminq_u8(vminq_u8(min_acc0, min_acc1), min_acc2));
        let max_value = vmaxvq_u8(vmaxq_u8(vmaxq_u8(max_acc0, max_acc1), max_acc2));
        return (sum, min_value, max_value);
    }

    if x1 - x0 == 64 {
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
        for y in y0..y1 {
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
        }
        let sum = (vaddlvq_u16(sum_acc0) as u32)
            .saturating_add(vaddlvq_u16(sum_acc1) as u32)
            .saturating_add(vaddlvq_u16(sum_acc2) as u32)
            .saturating_add(vaddlvq_u16(sum_acc3) as u32);
        let min_value = vminvq_u8(vminq_u8(
            vminq_u8(min_acc0, min_acc1),
            vminq_u8(min_acc2, min_acc3),
        ));
        let max_value = vmaxvq_u8(vmaxq_u8(
            vmaxq_u8(max_acc0, max_acc1),
            vmaxq_u8(max_acc2, max_acc3),
        ));
        return (sum, min_value, max_value);
    }

    if x1 - x0 == 80 {
        let mut sum_acc0 = vdupq_n_u16(0);
        let mut sum_acc1 = vdupq_n_u16(0);
        let mut sum_acc2 = vdupq_n_u16(0);
        let mut sum_acc3 = vdupq_n_u16(0);
        let mut sum_acc4 = vdupq_n_u16(0);
        let mut min_acc0 = vdupq_n_u8(u8::MAX);
        let mut min_acc1 = vdupq_n_u8(u8::MAX);
        let mut min_acc2 = vdupq_n_u8(u8::MAX);
        let mut min_acc3 = vdupq_n_u8(u8::MAX);
        let mut min_acc4 = vdupq_n_u8(u8::MAX);
        let mut max_acc0 = vdupq_n_u8(0);
        let mut max_acc1 = vdupq_n_u8(0);
        let mut max_acc2 = vdupq_n_u8(0);
        let mut max_acc3 = vdupq_n_u8(0);
        let mut max_acc4 = vdupq_n_u8(0);
        for y in y0..y1 {
            let base = src.as_ptr().add(y * stride + x0);
            let v0 = vld1q_u8(base);
            let v1 = vld1q_u8(base.add(16));
            let v2 = vld1q_u8(base.add(32));
            let v3 = vld1q_u8(base.add(48));
            let v4 = vld1q_u8(base.add(64));
            sum_acc0 = vpadalq_u8(sum_acc0, v0);
            sum_acc1 = vpadalq_u8(sum_acc1, v1);
            sum_acc2 = vpadalq_u8(sum_acc2, v2);
            sum_acc3 = vpadalq_u8(sum_acc3, v3);
            sum_acc4 = vpadalq_u8(sum_acc4, v4);
            min_acc0 = vminq_u8(min_acc0, v0);
            min_acc1 = vminq_u8(min_acc1, v1);
            min_acc2 = vminq_u8(min_acc2, v2);
            min_acc3 = vminq_u8(min_acc3, v3);
            min_acc4 = vminq_u8(min_acc4, v4);
            max_acc0 = vmaxq_u8(max_acc0, v0);
            max_acc1 = vmaxq_u8(max_acc1, v1);
            max_acc2 = vmaxq_u8(max_acc2, v2);
            max_acc3 = vmaxq_u8(max_acc3, v3);
            max_acc4 = vmaxq_u8(max_acc4, v4);
        }
        let sum = (vaddlvq_u16(sum_acc0) as u32)
            .saturating_add(vaddlvq_u16(sum_acc1) as u32)
            .saturating_add(vaddlvq_u16(sum_acc2) as u32)
            .saturating_add(vaddlvq_u16(sum_acc3) as u32)
            .saturating_add(vaddlvq_u16(sum_acc4) as u32);
        let min_value = vminvq_u8(vminq_u8(
            vminq_u8(vminq_u8(min_acc0, min_acc1), vminq_u8(min_acc2, min_acc3)),
            min_acc4,
        ));
        let max_value = vmaxvq_u8(vmaxq_u8(
            vmaxq_u8(vmaxq_u8(max_acc0, max_acc1), vmaxq_u8(max_acc2, max_acc3)),
            max_acc4,
        ));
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

#[cfg(target_arch = "aarch64")]
unsafe fn neon_tile_sum_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> u32 {
    use std::arch::aarch64::*;

    if x1 - x0 == 32 {
        let mut sum_acc0 = vdupq_n_u16(0);
        let mut sum_acc1 = vdupq_n_u16(0);
        for y in y0..y1 {
            let base = src.as_ptr().add(y * stride + x0);
            let v0 = vld1q_u8(base);
            let v1 = vld1q_u8(base.add(16));
            sum_acc0 = vpadalq_u8(sum_acc0, v0);
            sum_acc1 = vpadalq_u8(sum_acc1, v1);
        }
        return (vaddlvq_u16(sum_acc0) as u32).saturating_add(vaddlvq_u16(sum_acc1) as u32);
    }

    let mut sum = 0u32;
    let mut x = x0;
    while x + 16 <= x1 {
        let mut sum_acc = vdupq_n_u16(0);
        for y in y0..y1 {
            let v = vld1q_u8(src.as_ptr().add(y * stride + x));
            sum_acc = vpadalq_u8(sum_acc, v);
        }
        sum = sum.saturating_add(vaddlvq_u16(sum_acc) as u32);
        x += 16;
    }
    while x + 8 <= x1 {
        let mut sum_acc = vdup_n_u16(0);
        for y in y0..y1 {
            let v = vld1_u8(src.as_ptr().add(y * stride + x));
            sum_acc = vpadal_u8(sum_acc, v);
        }
        sum = sum.saturating_add(vaddlv_u16(sum_acc) as u32);
        x += 8;
    }
    while x < x1 {
        for y in y0..y1 {
            sum = sum.saturating_add(src[y * stride + x] as u32);
        }
        x += 1;
    }
    sum
}

fn build_tile_backgrounds(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
) -> (usize, usize) {
    let width = frame.width;
    let height = frame.height;
    let tw = width.div_ceil(tile);
    let th = height.div_ceil(tile);
    let tiles = tw * th;
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    scratch.tile_mins.resize(tiles, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, height);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, width);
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
            scratch.tile_ranges[index] = tile_max.saturating_sub(tile_min);
            scratch.tile_mins[index] = tile_min;
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(radius);
        let y1 = min(ty + radius, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(radius);
            let x1 = min(tx + radius, tw - 1);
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

    (tw, th)
}

fn build_tile_backgrounds_sum(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
) -> (usize, usize) {
    let width = frame.width;
    let height = frame.height;
    let tw = width.div_ceil(tile);
    let th = height.div_ceil(tile);
    let tiles = tw * th;
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, height);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, width);
            #[cfg(target_arch = "aarch64")]
            let sum = unsafe { neon_tile_sum_u8(&frame.gray, width, x0, x1, y0, y1) };
            #[cfg(not(target_arch = "aarch64"))]
            let sum = {
                let mut sum = 0u32;
                for y in y0..y1 {
                    for x in x0..x1 {
                        sum += frame.gray[y * width + x] as u32;
                    }
                }
                sum
            };
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            scratch.tile_means[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(radius);
        let y1 = min(ty + radius, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(radius);
            let x1 = min(tx + radius, tw - 1);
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

    (tw, th)
}

fn shifted_tile_stats_u8(
    frame: &Frame,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    shift_x: usize,
    shift_y: usize,
) -> (u32, u8, u8) {
    if x0 >= shift_x && y0 >= shift_y {
        let sx0 = x0 - shift_x;
        let sx1 = x1 - shift_x;
        let sy0 = y0 - shift_y;
        let sy1 = y1 - shift_y;
        #[cfg(target_arch = "aarch64")]
        unsafe {
            return neon_tile_stats_u8(&frame.gray, frame.width, sx0, sx1, sy0, sy1);
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            let mut sum = 0u32;
            let mut mn = u8::MAX;
            let mut mx = 0u8;
            for y in sy0..sy1 {
                for x in sx0..sx1 {
                    let v = frame.gray[y * frame.width + x];
                    sum += v as u32;
                    mn = mn.min(v);
                    mx = mx.max(v);
                }
            }
            return (sum, mn, mx);
        }
    }

    let mut sum = 0u32;
    let mut mn = u8::MAX;
    let mut mx = 0u8;
    for y in y0..y1 {
        let sy = y.saturating_sub(shift_y).min(frame.height - 1);
        for x in x0..x1 {
            let sx = x.saturating_sub(shift_x).min(frame.width - 1);
            let v = frame.gray[sy * frame.width + sx];
            sum += v as u32;
            mn = mn.min(v);
            mx = mx.max(v);
        }
    }
    (sum, mn, mx)
}

fn shifted_tile_sum_u8(
    frame: &Frame,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    shift_x: usize,
    shift_y: usize,
) -> u32 {
    if x0 >= shift_x && y0 >= shift_y {
        let sx0 = x0 - shift_x;
        let sx1 = x1 - shift_x;
        let sy0 = y0 - shift_y;
        let sy1 = y1 - shift_y;
        #[cfg(target_arch = "aarch64")]
        unsafe {
            return neon_tile_sum_u8(&frame.gray, frame.width, sx0, sx1, sy0, sy1);
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            let mut sum = 0u32;
            for y in sy0..sy1 {
                for x in sx0..sx1 {
                    sum += frame.gray[y * frame.width + x] as u32;
                }
            }
            return sum;
        }
    }

    let mut sum = 0u32;
    for y in y0..y1 {
        let sy = y.saturating_sub(shift_y).min(frame.height - 1);
        for x in x0..x1 {
            let sx = x.saturating_sub(shift_x).min(frame.width - 1);
            sum += frame.gray[sy * frame.width + sx] as u32;
        }
    }
    sum
}

fn build_tile_backgrounds_shifted(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    shift_x: usize,
    shift_y: usize,
) -> (usize, usize) {
    let padded_width = frame.width + shift_x;
    let padded_height = frame.height + shift_y;
    let tw = padded_width.div_ceil(tile);
    let th = padded_height.div_ceil(tile);
    let tiles = tw * th;
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    scratch.tile_mins.resize(tiles, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, padded_height);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, padded_width);
            let (sum, tile_min, tile_max) =
                shifted_tile_stats_u8(frame, x0, x1, y0, y1, shift_x, shift_y);
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            let index = ty * tw + tx;
            scratch.tile_means[index] = (sum + n / 2) / n.max(1);
            scratch.tile_ranges[index] = tile_max.saturating_sub(tile_min);
            scratch.tile_mins[index] = tile_min;
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(radius);
        let y1 = min(ty + radius, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(radius);
            let x1 = min(tx + radius, tw - 1);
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

    (tw, th)
}

fn shifted_tile_stats_count_fastedge(
    frame: &Frame,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    shift_x: usize,
    shift_y: usize,
) -> (u32, u8, u8, u32) {
    if x0 >= shift_x && y0 >= shift_y {
        let sx0 = x0 - shift_x;
        let sx1 = x1 - shift_x;
        let sy0 = y0 - shift_y;
        let sy1 = y1 - shift_y;
        #[cfg(target_arch = "aarch64")]
        let (sum, mn, mx) =
            unsafe { neon_tile_stats_u8(&frame.gray, frame.width, sx0, sx1, sy0, sy1) };
        #[cfg(not(target_arch = "aarch64"))]
        let (sum, mn, mx) = {
            let mut sum = 0u32;
            let mut mn = u8::MAX;
            let mut mx = 0u8;
            for y in sy0..sy1 {
                for x in sx0..sx1 {
                    let v = frame.gray[y * frame.width + x];
                    sum += v as u32;
                    mn = mn.min(v);
                    mx = mx.max(v);
                }
            }
            (sum, mn, mx)
        };
        let count = ((sx1 - sx0) * (sy1 - sy0)) as u32;
        return (sum, mn, mx, count);
    }

    let sx0 = x0.saturating_sub(shift_x).min(frame.width - 1);
    let sx1 = x1.saturating_sub(shift_x).min(frame.width).max(sx0 + 1);
    let sy0 = y0.saturating_sub(shift_y).min(frame.height - 1);
    let sy1 = y1.saturating_sub(shift_y).min(frame.height).max(sy0 + 1);
    #[cfg(target_arch = "aarch64")]
    let (sum, mn, mx) = unsafe { neon_tile_stats_u8(&frame.gray, frame.width, sx0, sx1, sy0, sy1) };
    #[cfg(not(target_arch = "aarch64"))]
    let (sum, mn, mx) = {
        let mut sum = 0u32;
        let mut mn = u8::MAX;
        let mut mx = 0u8;
        for y in sy0..sy1 {
            for x in sx0..sx1 {
                let v = frame.gray[y * frame.width + x];
                sum += v as u32;
                mn = mn.min(v);
                mx = mx.max(v);
            }
        }
        (sum, mn, mx)
    };
    let count = ((sx1 - sx0) * (sy1 - sy0)) as u32;
    (sum, mn, mx, count)
}

fn build_tile_backgrounds_shifted_fastedge(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    shift_x: usize,
    shift_y: usize,
) -> (usize, usize) {
    let padded_width = frame.width + shift_x;
    let padded_height = frame.height + shift_y;
    let tw = padded_width.div_ceil(tile);
    let th = padded_height.div_ceil(tile);
    let tiles = tw * th;
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    scratch.tile_mins.resize(tiles, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, padded_height);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, padded_width);
            let (sum, tile_min, tile_max, n) =
                shifted_tile_stats_count_fastedge(frame, x0, x1, y0, y1, shift_x, shift_y);
            let index = ty * tw + tx;
            scratch.tile_means[index] = (sum + n / 2) / n.max(1);
            scratch.tile_ranges[index] = tile_max.saturating_sub(tile_min);
            scratch.tile_mins[index] = tile_min;
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(radius);
        let y1 = min(ty + radius, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(radius);
            let x1 = min(tx + radius, tw - 1);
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

    (tw, th)
}

fn build_tile_backgrounds_shifted_sum(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    shift_x: usize,
    shift_y: usize,
) -> (usize, usize) {
    let padded_width = frame.width + shift_x;
    let padded_height = frame.height + shift_y;
    let tw = padded_width.div_ceil(tile);
    let th = padded_height.div_ceil(tile);
    let tiles = tw * th;
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, padded_height);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, padded_width);
            let sum = shifted_tile_sum_u8(frame, x0, x1, y0, y1, shift_x, shift_y);
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            scratch.tile_means[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(radius);
        let y1 = min(ty + radius, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(radius);
            let x1 = min(tx + radius, tw - 1);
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

    (tw, th)
}

fn run_tilemean_shifted(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    shift_x: usize,
    shift_y: usize,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let padded_width = width + shift_x;
    let padded_height = height + shift_y;
    let pixels = width * height;
    let (tw, th) = build_tile_backgrounds_shifted(frame, scratch, tile, radius, shift_x, shift_y);
    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);

    let mut mask_pixels = 0usize;
    for ty in 0..th {
        let y0p = ty * tile;
        let y1p = min(y0p + tile, padded_height);
        let out_y0p = y0p.max(shift_y);
        let out_y1p = y1p.min(shift_y + height);
        if out_y0p >= out_y1p {
            continue;
        }
        let y0 = out_y0p - shift_y;
        let y1 = out_y1p - shift_y;
        for tx in 0..tw {
            let tile_index = ty * tw + tx;
            let bg = scratch.tile_backgrounds[tile_index];
            if scratch.tile_ranges[tile_index] < min_range || bg < threshold as u32 {
                continue;
            }
            let x0p = tx * tile;
            let x1p = min(x0p + tile, padded_width);
            let out_x0p = x0p.max(shift_x);
            let out_x1p = x1p.min(shift_x + width);
            if out_x0p >= out_x1p {
                continue;
            }
            let x0 = out_x0p - shift_x;
            let x1 = out_x1p - shift_x;
            let cutoff = (bg - threshold as u32) as u8;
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
        }
    }
    mask_pixels
}

fn run_tilemean(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let (tw, th) = build_tile_backgrounds(frame, scratch, tile, radius);
    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);
    let mut mask_pixels = 0usize;
    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, height);
        for tx in 0..tw {
            let tile_index = ty * tw + tx;
            let bg = scratch.tile_backgrounds[tile_index];
            if scratch.tile_ranges[tile_index] < min_range || bg < threshold as u32 {
                continue;
            }
            let cutoff = (bg - threshold as u32) as u8;
            let x0 = tx * tile;
            let x1 = min(x0 + tile, width);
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
        }
    }
    mask_pixels
}

fn run_tilemean_bitpack(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let row_bytes = width.div_ceil(8);
    let (tw, th) = build_tile_backgrounds(frame, scratch, tile, radius);
    scratch.bitmask.resize(row_bytes * height, 0);
    scratch.bitmask.fill(0);

    let threshold_u32 = threshold as u32;
    let mut emitted_tiles = 0usize;
    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, height);
        for tx in 0..tw {
            let tile_index = ty * tw + tx;
            let bg = scratch.tile_backgrounds[tile_index];
            if scratch.tile_ranges[tile_index] < min_range || bg < threshold_u32 {
                continue;
            }
            let cutoff = (bg - threshold_u32).min(255) as u8;
            if scratch.tile_mins[tile_index] > cutoff {
                continue;
            }
            emitted_tiles += 1;
            let x0 = tx * tile;
            let x1 = min(x0 + tile, width);
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use std::arch::aarch64::*;
                let cutv = vdupq_n_u8(cutoff);
                let weights = vld1q_u8(BIT_WEIGHTS_LE16.as_ptr());
                for y in y0..y1 {
                    let row = y * width;
                    let bit_row = y * row_bytes;
                    let mut x = x0;
                    while x + 16 <= x1 && x % 8 == 0 {
                        let packed =
                            neon_pack_le16_u8(frame.gray.as_ptr().add(row + x), cutv, weights);
                        let out = bit_row + x / 8;
                        scratch.bitmask[out] = packed as u8;
                        scratch.bitmask[out + 1] = (packed >> 8) as u8;
                        x += 16;
                    }
                    while x < x1 {
                        if frame.gray[row + x] <= cutoff {
                            let bit = bit_row * 8 + x;
                            scratch.bitmask[bit / 8] |= 1u8 << (bit % 8);
                        }
                        x += 1;
                    }
                }
            }
            #[cfg(not(target_arch = "aarch64"))]
            {
                for y in y0..y1 {
                    let row = y * width;
                    let bit_row = y * row_bytes;
                    for x in x0..x1 {
                        if frame.gray[row + x] <= cutoff {
                            let bit = bit_row * 8 + x;
                            scratch.bitmask[bit / 8] |= 1u8 << (bit % 8);
                        }
                    }
                }
            }
        }
    }
    std::hint::black_box(&scratch.bitmask);
    emitted_tiles
}

fn run_tilemean_shift2_and(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let pixels = frame.width * frame.height;
    let _ = run_tilemean(frame, scratch, tile, radius, threshold, min_range);
    scratch.mask2.resize(pixels, 0);
    scratch.mask2.copy_from_slice(&scratch.mask);
    let shift = tile / 2;
    let _ = run_tilemean_shifted(
        frame, scratch, tile, radius, threshold, min_range, shift, shift,
    );

    let mut mask_pixels = 0usize;
    #[cfg(target_arch = "aarch64")]
    unsafe {
        use std::arch::aarch64::*;
        let mut i = 0usize;
        while i + 16 <= pixels {
            let a = vld1q_u8(scratch.mask2.as_ptr().add(i));
            let b = vld1q_u8(scratch.mask.as_ptr().add(i));
            let both = vandq_u8(a, b);
            mask_pixels += (vaddlvq_u8(both) as usize) / 255;
            vst1q_u8(scratch.mask.as_mut_ptr().add(i), both);
            i += 16;
        }
        while i < pixels {
            let both = scratch.mask2[i] & scratch.mask[i];
            scratch.mask[i] = both;
            if both != 0 {
                mask_pixels += 1;
            }
            i += 1;
        }
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        for i in 0..pixels {
            let both = scratch.mask2[i] & scratch.mask[i];
            scratch.mask[i] = both;
            if both != 0 {
                mask_pixels += 1;
            }
        }
    }
    mask_pixels
}

fn run_tilemean_shift2_and_fused(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let shift = tile / 2;

    let (tw_a, th_a) = build_tile_backgrounds(frame, scratch, tile, radius);
    let normal_tiles = tw_a * th_a;
    scratch.tile_backgrounds2.resize(normal_tiles, 0);
    scratch.tile_ranges2.resize(normal_tiles, 0);
    scratch.tile_mins2.resize(normal_tiles, 0);
    scratch
        .tile_backgrounds2
        .copy_from_slice(&scratch.tile_backgrounds[..normal_tiles]);
    scratch
        .tile_ranges2
        .copy_from_slice(&scratch.tile_ranges[..normal_tiles]);
    scratch
        .tile_mins2
        .copy_from_slice(&scratch.tile_mins[..normal_tiles]);

    let (tw_b, th_b) = build_tile_backgrounds_shifted(frame, scratch, tile, radius, shift, shift);
    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);

    let threshold_u32 = threshold as u32;
    let min_range_u8 = min_range;
    let mut mask_pixels = 0usize;
    for y0 in (0..height).step_by(shift.max(1)) {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / tile, th_a - 1);
        let tyb = min((y0 + shift) / tile, th_b - 1);
        for x0 in (0..width).step_by(shift.max(1)) {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / tile, tw_a - 1);
            let txb = min((x0 + shift) / tile, tw_b - 1);
            let ia = tya * tw_a + txa;
            let ib = tyb * tw_b + txb;
            let bg_a = scratch.tile_backgrounds2[ia];
            let bg_b = scratch.tile_backgrounds[ib];
            if scratch.tile_ranges2[ia] < min_range_u8
                || scratch.tile_ranges[ib] < min_range_u8
                || bg_a < threshold_u32
                || bg_b < threshold_u32
            {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
            if scratch.tile_mins2[ia] > cutoff || scratch.tile_mins[ib] > cutoff {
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
        }
    }
    mask_pixels
}

fn build_microtiles(frame: &Frame, scratch: &mut Scratch, micro: usize) -> (usize, usize) {
    let width = frame.width;
    let height = frame.height;
    let mw = width.div_ceil(micro);
    let mh = height.div_ceil(micro);
    let len = mw * mh;
    scratch.micro_sums.resize(len, 0);
    scratch.micro_counts.resize(len, 0);
    scratch.micro_mins.resize(len, 0);
    scratch.micro_maxs.resize(len, 0);

    for my in 0..mh {
        let y0 = my * micro;
        let y1 = min(y0 + micro, height);
        for mx in 0..mw {
            let x0 = mx * micro;
            let x1 = min(x0 + micro, width);
            #[cfg(target_arch = "aarch64")]
            let (sum, mn, mxv) = unsafe { neon_tile_stats_u8(&frame.gray, width, x0, x1, y0, y1) };
            #[cfg(not(target_arch = "aarch64"))]
            let (sum, mn, mxv) = {
                let mut sum = 0u32;
                let mut mn = u8::MAX;
                let mut mxv = 0u8;
                for y in y0..y1 {
                    for x in x0..x1 {
                        let v = frame.gray[y * width + x];
                        sum += v as u32;
                        mn = mn.min(v);
                        mxv = mxv.max(v);
                    }
                }
                (sum, mn, mxv)
            };
            let index = my * mw + mx;
            scratch.micro_sums[index] = sum;
            scratch.micro_counts[index] = ((x1 - x0) * (y1 - y0)) as u32;
            scratch.micro_mins[index] = mn;
            scratch.micro_maxs[index] = mxv;
        }
    }

    (mw, mh)
}

fn build_padded_microtiles_from_original(
    frame: &Frame,
    scratch: &mut Scratch,
    micro: usize,
    mw: usize,
    mh: usize,
    shift_x: usize,
    shift_y: usize,
) -> (usize, usize) {
    let padded_width = frame.width + shift_x;
    let padded_height = frame.height + shift_y;
    let pmw = padded_width.div_ceil(micro);
    let pmh = padded_height.div_ceil(micro);
    let len = pmw * pmh;
    scratch.micro_sums2.resize(len, 0);
    scratch.micro_counts2.resize(len, 0);
    scratch.micro_mins2.resize(len, 0);
    scratch.micro_maxs2.resize(len, 0);

    for pmy in 0..pmh {
        let py0 = pmy * micro;
        let py1 = min(py0 + micro, padded_height);
        for pmx in 0..pmw {
            let px0 = pmx * micro;
            let px1 = min(px0 + micro, padded_width);
            let index = pmy * pmw + pmx;
            if pmx > 0 && pmy > 0 && pmx - 1 < mw && pmy - 1 < mh {
                let src = (pmy - 1) * mw + (pmx - 1);
                scratch.micro_sums2[index] = scratch.micro_sums[src];
                scratch.micro_counts2[index] = scratch.micro_counts[src];
                scratch.micro_mins2[index] = scratch.micro_mins[src];
                scratch.micro_maxs2[index] = scratch.micro_maxs[src];
                continue;
            }

            let mut sum = 0u32;
            let mut mn = u8::MAX;
            let mut mxv = 0u8;
            for py in py0..py1 {
                let sy = py.saturating_sub(shift_y).min(frame.height - 1);
                for px in px0..px1 {
                    let sx = px.saturating_sub(shift_x).min(frame.width - 1);
                    let v = frame.gray[sy * frame.width + sx];
                    sum += v as u32;
                    mn = mn.min(v);
                    mxv = mxv.max(v);
                }
            }
            scratch.micro_sums2[index] = sum;
            scratch.micro_counts2[index] = ((px1 - px0) * (py1 - py0)) as u32;
            scratch.micro_mins2[index] = mn;
            scratch.micro_maxs2[index] = mxv;
        }
    }

    (pmw, pmh)
}

fn build_tile_backgrounds_from_micro(
    scratch: &mut Scratch,
    micro_sums: &[u32],
    micro_counts: &[u32],
    micro_mins: &[u8],
    micro_maxs: &[u8],
    mw: usize,
    mh: usize,
    width: usize,
    height: usize,
    tile: usize,
    micro: usize,
    radius: usize,
) -> (usize, usize) {
    let tw = width.div_ceil(tile);
    let th = height.div_ceil(tile);
    let tiles = tw * th;
    scratch.tile_means.resize(tiles, 0);
    scratch.tile_backgrounds.resize(tiles, 0);
    scratch.tile_ranges.resize(tiles, 0);
    let per_tile = tile.div_ceil(micro);

    for ty in 0..th {
        let my0 = ty * per_tile;
        let my1 = min(my0 + per_tile, mh);
        for tx in 0..tw {
            let mx0 = tx * per_tile;
            let mx1 = min(mx0 + per_tile, mw);
            let mut sum = 0u32;
            let mut count = 0u32;
            let mut mn = u8::MAX;
            let mut mxv = 0u8;
            for my in my0..my1 {
                for mx in mx0..mx1 {
                    let index = my * mw + mx;
                    if micro_counts[index] == 0 {
                        continue;
                    }
                    sum = sum.saturating_add(micro_sums[index]);
                    count = count.saturating_add(micro_counts[index]);
                    mn = mn.min(micro_mins[index]);
                    mxv = mxv.max(micro_maxs[index]);
                }
            }
            let index = ty * tw + tx;
            scratch.tile_means[index] = (sum + count / 2) / count.max(1);
            scratch.tile_ranges[index] = mxv.saturating_sub(mn);
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(radius);
        let y1 = min(ty + radius, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(radius);
            let x1 = min(tx + radius, tw - 1);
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

    (tw, th)
}

#[allow(clippy::too_many_arguments)]
fn build_tile_grid_from_micro_into(
    micro_sums: &[u32],
    micro_counts: &[u32],
    micro_mins: &[u8],
    micro_maxs: &[u8],
    mw: usize,
    mh: usize,
    width: usize,
    height: usize,
    tile: usize,
    micro: usize,
    radius: usize,
    tile_means: &mut Vec<u32>,
    backgrounds: &mut Vec<u32>,
    ranges: &mut Vec<u8>,
    mins: &mut Vec<u8>,
) -> (usize, usize) {
    let tw = width.div_ceil(tile);
    let th = height.div_ceil(tile);
    let tiles = tw * th;
    tile_means.resize(tiles, 0);
    backgrounds.resize(tiles, 0);
    ranges.resize(tiles, 0);
    mins.resize(tiles, 0);
    let per_tile = tile.div_ceil(micro);

    for ty in 0..th {
        let my0 = ty * per_tile;
        let my1 = min(my0 + per_tile, mh);
        for tx in 0..tw {
            let mx0 = tx * per_tile;
            let mx1 = min(mx0 + per_tile, mw);
            let mut sum = 0u32;
            let mut count = 0u32;
            let mut mn = u8::MAX;
            let mut mxv = 0u8;
            for my in my0..my1 {
                for mx in mx0..mx1 {
                    let index = my * mw + mx;
                    if micro_counts[index] == 0 {
                        continue;
                    }
                    sum = sum.saturating_add(micro_sums[index]);
                    count = count.saturating_add(micro_counts[index]);
                    mn = mn.min(micro_mins[index]);
                    mxv = mxv.max(micro_maxs[index]);
                }
            }
            let index = ty * tw + tx;
            tile_means[index] = (sum + count / 2) / count.max(1);
            ranges[index] = mxv.saturating_sub(mn);
            mins[index] = mn;
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(radius);
        let y1 = min(ty + radius, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(radius);
            let x1 = min(tx + radius, tw - 1);
            let mut sum = 0u32;
            let mut n = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    sum += tile_means[yy * tw + xx];
                    n += 1;
                }
            }
            backgrounds[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    (tw, th)
}

fn run_tilemean_shift2_and_micro16(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let micro = tile / 2;
    let shift = micro;
    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let (mw, mh) = build_microtiles(frame, scratch, micro);

    let micro_sums = scratch.micro_sums.clone();
    let micro_counts = scratch.micro_counts.clone();
    let micro_mins = scratch.micro_mins.clone();
    let micro_maxs = scratch.micro_maxs.clone();
    let (tw_a, th_a) = build_tile_backgrounds_from_micro(
        scratch,
        &micro_sums,
        &micro_counts,
        &micro_mins,
        &micro_maxs,
        mw,
        mh,
        width,
        height,
        tile,
        micro,
        radius,
    );
    let normal_tiles = tw_a * th_a;
    scratch.tile_backgrounds2.resize(normal_tiles, 0);
    scratch.tile_ranges2.resize(normal_tiles, 0);
    scratch
        .tile_backgrounds2
        .copy_from_slice(&scratch.tile_backgrounds[..normal_tiles]);
    scratch
        .tile_ranges2
        .copy_from_slice(&scratch.tile_ranges[..normal_tiles]);

    let (pmw, pmh) =
        build_padded_microtiles_from_original(frame, scratch, micro, mw, mh, shift, shift);
    let micro_sums2 = scratch.micro_sums2.clone();
    let micro_counts2 = scratch.micro_counts2.clone();
    let micro_mins2 = scratch.micro_mins2.clone();
    let micro_maxs2 = scratch.micro_maxs2.clone();
    let (tw_b, th_b) = build_tile_backgrounds_from_micro(
        scratch,
        &micro_sums2,
        &micro_counts2,
        &micro_mins2,
        &micro_maxs2,
        pmw,
        pmh,
        width + shift,
        height + shift,
        tile,
        micro,
        radius,
    );

    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);
    let threshold_u32 = threshold as u32;
    let mut mask_pixels = 0usize;
    for y0 in (0..height).step_by(shift.max(1)) {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / tile, th_a - 1);
        let tyb = min((y0 + shift) / tile, th_b - 1);
        for x0 in (0..width).step_by(shift.max(1)) {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / tile, tw_a - 1);
            let txb = min((x0 + shift) / tile, tw_b - 1);
            let ia = tya * tw_a + txa;
            let ib = tyb * tw_b + txb;
            let bg_a = scratch.tile_backgrounds2[ia];
            let bg_b = scratch.tile_backgrounds[ib];
            if scratch.tile_ranges2[ia] < min_range
                || scratch.tile_ranges[ib] < min_range
                || bg_a < threshold_u32
                || bg_b < threshold_u32
            {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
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
        }
    }

    mask_pixels
}

fn run_tilemean_shift2_and_micro16_bitpack(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let micro = tile / 2;
    let shift = micro;
    let width = frame.width;
    let height = frame.height;
    let (mw, mh) = build_microtiles(frame, scratch, micro);

    let (tw_a, th_a) = build_tile_grid_from_micro_into(
        &scratch.micro_sums,
        &scratch.micro_counts,
        &scratch.micro_mins,
        &scratch.micro_maxs,
        mw,
        mh,
        width,
        height,
        tile,
        micro,
        radius,
        &mut scratch.tile_means2,
        &mut scratch.tile_backgrounds2,
        &mut scratch.tile_ranges2,
        &mut scratch.tile_mins2,
    );

    let (pmw, pmh) =
        build_padded_microtiles_from_original(frame, scratch, micro, mw, mh, shift, shift);
    let (tw_b, th_b) = build_tile_grid_from_micro_into(
        &scratch.micro_sums2,
        &scratch.micro_counts2,
        &scratch.micro_mins2,
        &scratch.micro_maxs2,
        pmw,
        pmh,
        width + shift,
        height + shift,
        tile,
        micro,
        radius,
        &mut scratch.tile_means,
        &mut scratch.tile_backgrounds,
        &mut scratch.tile_ranges,
        &mut scratch.tile_mins,
    );

    let normal_tiles = tw_a * th_a;
    let shifted_tiles = tw_b * th_b;
    emit_shifted_and_bitpack_range(
        frame,
        &mut scratch.bitmask,
        tile,
        threshold,
        min_range,
        0,
        height,
        tw_a,
        th_a,
        &scratch.tile_backgrounds2[..normal_tiles],
        &scratch.tile_ranges2[..normal_tiles],
        &scratch.tile_mins2[..normal_tiles],
        tw_b,
        th_b,
        &scratch.tile_backgrounds[..shifted_tiles],
        &scratch.tile_ranges[..shifted_tiles],
        &scratch.tile_mins[..shifted_tiles],
    )
}

fn run_tilemean_shift2_and_threaded_fused(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let shift = tile / 2;

    let (normal, shifted) = std::thread::scope(|scope| {
        let normal_handle = scope.spawn(|| {
            let mut local = Scratch::default();
            let (tw, th) = build_tile_backgrounds(frame, &mut local, tile, radius);
            (
                tw,
                th,
                local.tile_backgrounds[..tw * th].to_vec(),
                local.tile_ranges[..tw * th].to_vec(),
            )
        });
        let shifted_handle = scope.spawn(|| {
            let mut local = Scratch::default();
            let (tw, th) =
                build_tile_backgrounds_shifted(frame, &mut local, tile, radius, shift, shift);
            (
                tw,
                th,
                local.tile_backgrounds[..tw * th].to_vec(),
                local.tile_ranges[..tw * th].to_vec(),
            )
        });
        (
            normal_handle.join().unwrap(),
            shifted_handle.join().unwrap(),
        )
    });

    let (tw_a, th_a, backgrounds_a, ranges_a) = normal;
    let (tw_b, th_b, backgrounds_b, ranges_b) = shifted;
    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);

    let threshold_u32 = threshold as u32;
    let mut mask_pixels = 0usize;
    for y0 in (0..height).step_by(shift.max(1)) {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / tile, th_a - 1);
        let tyb = min((y0 + shift) / tile, th_b - 1);
        for x0 in (0..width).step_by(shift.max(1)) {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / tile, tw_a - 1);
            let txb = min((x0 + shift) / tile, tw_b - 1);
            let ia = tya * tw_a + txa;
            let ib = tyb * tw_b + txb;
            let bg_a = backgrounds_a[ia];
            let bg_b = backgrounds_b[ib];
            if ranges_a[ia] < min_range
                || ranges_b[ib] < min_range
                || bg_a < threshold_u32
                || bg_b < threshold_u32
            {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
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
        }
    }

    mask_pixels
}

fn run_tilemean_shift2_and_worker_fused(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let shift = tile / 2;

    let shifted_receiver = worker.start_shifted(frame, tile, radius, shift, shift);
    let (tw_a, th_a) = build_tile_backgrounds(frame, scratch, tile, radius);
    let shifted = shifted_receiver.recv().expect("grid worker did not reply");
    let normal_tiles = tw_a * th_a;
    scratch.tile_backgrounds2.resize(normal_tiles, 0);
    scratch.tile_ranges2.resize(normal_tiles, 0);
    scratch.tile_mins2.resize(normal_tiles, 0);
    scratch
        .tile_backgrounds2
        .copy_from_slice(&scratch.tile_backgrounds[..normal_tiles]);
    scratch
        .tile_ranges2
        .copy_from_slice(&scratch.tile_ranges[..normal_tiles]);
    scratch
        .tile_mins2
        .copy_from_slice(&scratch.tile_mins[..normal_tiles]);

    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);

    let threshold_u32 = threshold as u32;
    let mut mask_pixels = 0usize;
    for y0 in (0..height).step_by(shift.max(1)) {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / tile, th_a - 1);
        let tyb = min((y0 + shift) / tile, shifted.th - 1);
        for x0 in (0..width).step_by(shift.max(1)) {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / tile, tw_a - 1);
            let txb = min((x0 + shift) / tile, shifted.tw - 1);
            let ia = tya * tw_a + txa;
            let ib = tyb * shifted.tw + txb;
            let bg_a = scratch.tile_backgrounds2[ia];
            let bg_b = shifted.backgrounds[ib];
            if scratch.tile_ranges2[ia] < min_range
                || shifted.ranges[ib] < min_range
                || bg_a < threshold_u32
                || bg_b < threshold_u32
            {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
            if scratch.tile_mins2[ia] > cutoff || shifted.mins[ib] > cutoff {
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
        }
    }

    mask_pixels
}

fn run_tilemean_shift2_and_worker_emitnocount(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let shift = tile / 2;

    let (tw_a, th_a, shifted) = worker_shifted_and_grids(frame, scratch, worker, tile, radius);
    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);

    let threshold_u32 = threshold as u32;
    let mut emitted_blocks = 0usize;
    for y0 in (0..height).step_by(shift.max(1)) {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / tile, th_a - 1);
        let tyb = min((y0 + shift) / tile, shifted.th - 1);
        for x0 in (0..width).step_by(shift.max(1)) {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / tile, tw_a - 1);
            let txb = min((x0 + shift) / tile, shifted.tw - 1);
            let ia = tya * tw_a + txa;
            let ib = tyb * shifted.tw + txb;
            let bg_a = scratch.tile_backgrounds2[ia];
            let bg_b = shifted.backgrounds[ib];
            if scratch.tile_ranges2[ia] < min_range
                || shifted.ranges[ib] < min_range
                || bg_a < threshold_u32
                || bg_b < threshold_u32
            {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
            if scratch.tile_mins2[ia] > cutoff || shifted.mins[ib] > cutoff {
                continue;
            }
            emitted_blocks += 1;
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use std::arch::aarch64::*;
                let cutv = vdupq_n_u8(cutoff);
                for y in y0..y1 {
                    let row = y * width;
                    let mut x = x0;
                    while x + 64 <= x1 {
                        let base = frame.gray.as_ptr().add(row + x);
                        let v0 = vld1q_u8(base);
                        let v1 = vld1q_u8(base.add(16));
                        let v2 = vld1q_u8(base.add(32));
                        let v3 = vld1q_u8(base.add(48));
                        let out = scratch.mask.as_mut_ptr().add(row + x);
                        vst1q_u8(out, vcleq_u8(v0, cutv));
                        vst1q_u8(out.add(16), vcleq_u8(v1, cutv));
                        vst1q_u8(out.add(32), vcleq_u8(v2, cutv));
                        vst1q_u8(out.add(48), vcleq_u8(v3, cutv));
                        x += 64;
                    }
                    while x + 16 <= x1 {
                        let v = vld1q_u8(frame.gray.as_ptr().add(row + x));
                        let mask = vcleq_u8(v, cutv);
                        vst1q_u8(scratch.mask.as_mut_ptr().add(row + x), mask);
                        x += 16;
                    }
                    while x < x1 {
                        if frame.gray[row + x] <= cutoff {
                            scratch.mask[row + x] = 255;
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
                        }
                    }
                }
            }
        }
    }
    std::hint::black_box(&scratch.mask);
    emitted_blocks
}

#[cfg(target_arch = "aarch64")]
const BIT_WEIGHTS_LE16: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn neon_pack_le16_u8(
    ptr: *const u8,
    cutv: std::arch::aarch64::uint8x16_t,
    weights: std::arch::aarch64::uint8x16_t,
) -> u16 {
    use std::arch::aarch64::*;
    let v = vld1q_u8(ptr);
    let mask = vcleq_u8(v, cutv);
    let bits = vandq_u8(mask, weights);
    let lo = vaddlv_u8(vget_low_u8(bits)) as u16;
    let hi = vaddlv_u8(vget_high_u8(bits)) as u16;
    lo | (hi << 8)
}

#[derive(Clone, Copy)]
struct PartialGridMeta {
    tw: usize,
    th: usize,
    row_start: usize,
    row_count: usize,
}

#[allow(clippy::too_many_arguments)]
fn build_tile_grid_row_range_into(
    frame: &Frame,
    tile: usize,
    radius: usize,
    shift_x: usize,
    shift_y: usize,
    used_row_start: usize,
    used_row_end: usize,
    tile_means: &mut Vec<u32>,
    backgrounds: &mut Vec<u32>,
    ranges: &mut Vec<u8>,
    mins: &mut Vec<u8>,
) -> PartialGridMeta {
    let padded_width = frame.width + shift_x;
    let padded_height = frame.height + shift_y;
    let tw = padded_width.div_ceil(tile);
    let th = padded_height.div_ceil(tile);
    let used_row_start = used_row_start.min(th.saturating_sub(1));
    let used_row_end = used_row_end.min(th.saturating_sub(1)).max(used_row_start);
    let mean_row_start = used_row_start.saturating_sub(radius);
    let mean_row_end = min(used_row_end + radius, th.saturating_sub(1));
    let mean_rows = mean_row_end - mean_row_start + 1;
    let used_rows = used_row_end - used_row_start + 1;

    tile_means.resize(mean_rows * tw, 0);
    backgrounds.resize(used_rows * tw, 0);
    ranges.resize(used_rows * tw, 0);
    mins.resize(used_rows * tw, 0);

    for ty in mean_row_start..=mean_row_end {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, padded_height);
        let mean_row = (ty - mean_row_start) * tw;
        let used_row = ty
            .checked_sub(used_row_start)
            .filter(|row| *row < used_rows);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, padded_width);
            let (sum, tile_min, tile_max) = if shift_x == 0 && shift_y == 0 {
                #[cfg(target_arch = "aarch64")]
                unsafe {
                    neon_tile_stats_u8(&frame.gray, frame.width, x0, x1, y0, y1)
                }
                #[cfg(not(target_arch = "aarch64"))]
                {
                    let mut sum = 0u32;
                    let mut mn = u8::MAX;
                    let mut mx = 0u8;
                    for y in y0..y1 {
                        for x in x0..x1 {
                            let v = frame.gray[y * frame.width + x];
                            sum += v as u32;
                            mn = mn.min(v);
                            mx = mx.max(v);
                        }
                    }
                    (sum, mn, mx)
                }
            } else {
                shifted_tile_stats_u8(frame, x0, x1, y0, y1, shift_x, shift_y)
            };
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            tile_means[mean_row + tx] = (sum + n / 2) / n.max(1);
            if let Some(row) = used_row {
                let index = row * tw + tx;
                ranges[index] = tile_max.saturating_sub(tile_min);
                mins[index] = tile_min;
            }
        }
    }

    for ty in used_row_start..=used_row_end {
        let y0 = ty.saturating_sub(radius);
        let y1 = min(ty + radius, th - 1);
        let out_row = (ty - used_row_start) * tw;
        for tx in 0..tw {
            let x0 = tx.saturating_sub(radius);
            let x1 = min(tx + radius, tw - 1);
            let mut sum = 0u32;
            let mut n = 0u32;
            for yy in y0..=y1 {
                let mean_row = (yy - mean_row_start) * tw;
                for xx in x0..=x1 {
                    sum += tile_means[mean_row + xx];
                    n += 1;
                }
            }
            backgrounds[out_row + tx] = (sum + n / 2) / n.max(1);
        }
    }

    PartialGridMeta {
        tw,
        th,
        row_start: used_row_start,
        row_count: used_rows,
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_shifted_and_bitpack_range(
    frame: &Frame,
    bitmask: &mut Vec<u8>,
    tile: usize,
    threshold: u8,
    min_range: u8,
    y_start: usize,
    y_end: usize,
    tw_a: usize,
    th_a: usize,
    backgrounds_a: &[u32],
    ranges_a: &[u8],
    mins_a: &[u8],
    shifted_tw: usize,
    shifted_th: usize,
    shifted_backgrounds: &[u32],
    shifted_ranges: &[u8],
    shifted_mins: &[u8],
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let row_bytes = width.div_ceil(8);
    let shift = tile / 2;
    let y_start = y_start.min(height);
    let y_end = y_end.min(height).max(y_start);
    bitmask.resize(row_bytes * (y_end - y_start), 0);
    bitmask.fill(0);

    let threshold_u32 = threshold as u32;
    let mut emitted_blocks = 0usize;
    let mut y0 = y_start;
    while y0 < y_end {
        let y1 = min(y0 + shift, y_end);
        let tya = min(y0 / tile, th_a - 1);
        let tyb = min((y0 + shift) / tile, shifted_th - 1);
        for x0 in (0..width).step_by(shift.max(1)) {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / tile, tw_a - 1);
            let txb = min((x0 + shift) / tile, shifted_tw - 1);
            let ia = tya * tw_a + txa;
            let ib = tyb * shifted_tw + txb;
            let bg_a = backgrounds_a[ia];
            let bg_b = shifted_backgrounds[ib];
            if ranges_a[ia] < min_range
                || shifted_ranges[ib] < min_range
                || bg_a < threshold_u32
                || bg_b < threshold_u32
            {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
            if mins_a[ia] > cutoff || shifted_mins[ib] > cutoff {
                continue;
            }
            emitted_blocks += 1;
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use std::arch::aarch64::*;
                let cutv = vdupq_n_u8(cutoff);
                let weights = vld1q_u8(BIT_WEIGHTS_LE16.as_ptr());
                for y in y0..y1 {
                    let row = y * width;
                    let bit_row = (y - y_start) * row_bytes;
                    let mut x = x0;
                    while x + 16 <= x1 && x % 8 == 0 {
                        let packed =
                            neon_pack_le16_u8(frame.gray.as_ptr().add(row + x), cutv, weights);
                        let out = bit_row + x / 8;
                        bitmask[out] = packed as u8;
                        bitmask[out + 1] = (packed >> 8) as u8;
                        x += 16;
                    }
                    while x < x1 {
                        if frame.gray[row + x] <= cutoff {
                            let bit = bit_row * 8 + x;
                            bitmask[bit / 8] |= 1u8 << (bit % 8);
                        }
                        x += 1;
                    }
                }
            }
            #[cfg(not(target_arch = "aarch64"))]
            {
                for y in y0..y1 {
                    let row = y * width;
                    let bit_row = (y - y_start) * row_bytes;
                    for x in x0..x1 {
                        if frame.gray[row + x] <= cutoff {
                            let bit = bit_row * 8 + x;
                            bitmask[bit / 8] |= 1u8 << (bit % 8);
                        }
                    }
                }
            }
        }
        y0 += shift.max(1);
    }
    std::hint::black_box(bitmask);
    emitted_blocks
}

#[allow(clippy::too_many_arguments)]
fn emit_shifted_and_compact_bitpack_range(
    frame: &Frame,
    bitmask: &mut Vec<u8>,
    tile: usize,
    threshold: u8,
    min_range: u8,
    y_start: usize,
    y_end: usize,
    tw_a: usize,
    th_a: usize,
    backgrounds_a: &[u32],
    ranges_a: &[u8],
    mins_a: &[u8],
    shifted_tw: usize,
    shifted_th: usize,
    shifted_backgrounds: &[u32],
    shifted_ranges: &[u8],
    shifted_mins: &[u8],
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let shift = tile / 2;
    let y_start = y_start.min(height);
    let y_end = y_end.min(height).max(y_start);
    let block_w = width.div_ceil(shift.max(1));
    let block_h = (y_end - y_start).div_ceil(shift.max(1));
    let record_bytes = 4 + shift.max(1) * 2;
    let wanted_capacity = block_w * block_h * record_bytes;
    bitmask.clear();
    if bitmask.capacity() < wanted_capacity {
        bitmask.reserve_exact(wanted_capacity - bitmask.capacity());
    }
    let out_ptr = bitmask.as_mut_ptr();
    let mut out_len = 0usize;

    let threshold_u32 = threshold as u32;
    let mut emitted_blocks = 0usize;
    let mut y0 = y_start;
    while y0 < y_end {
        let y1 = min(y0 + shift, y_end);
        let tya = min(y0 / tile, th_a - 1);
        let tyb = min((y0 + shift) / tile, shifted_th - 1);
        for x0 in (0..width).step_by(shift.max(1)) {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / tile, tw_a - 1);
            let txb = min((x0 + shift) / tile, shifted_tw - 1);
            let ia = tya * tw_a + txa;
            let ib = tyb * shifted_tw + txb;
            let bg_a = backgrounds_a[ia];
            let bg_b = shifted_backgrounds[ib];
            if ranges_a[ia] < min_range
                || shifted_ranges[ib] < min_range
                || bg_a < threshold_u32
                || bg_b < threshold_u32
            {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
            if mins_a[ia] > cutoff || shifted_mins[ib] > cutoff {
                continue;
            }
            emitted_blocks += 1;
            let bx = (x0 / shift.max(1)) as u16;
            let by = (y0 / shift.max(1)) as u16;
            unsafe {
                *out_ptr.add(out_len) = bx as u8;
                *out_ptr.add(out_len + 1) = (bx >> 8) as u8;
                *out_ptr.add(out_len + 2) = by as u8;
                *out_ptr.add(out_len + 3) = (by >> 8) as u8;
            }
            out_len += 4;
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use std::arch::aarch64::*;
                let cutv = vdupq_n_u8(cutoff);
                let weights = vld1q_u8(BIT_WEIGHTS_LE16.as_ptr());
                for y in y0..y1 {
                    let row = y * width;
                    if x1 - x0 == 16 {
                        let packed =
                            neon_pack_le16_u8(frame.gray.as_ptr().add(row + x0), cutv, weights);
                        *out_ptr.add(out_len) = packed as u8;
                        *out_ptr.add(out_len + 1) = (packed >> 8) as u8;
                        out_len += 2;
                    } else {
                        let mut byte = 0u8;
                        let mut bit = 0usize;
                        for x in x0..x1 {
                            if frame.gray[row + x] <= cutoff {
                                byte |= 1u8 << bit;
                            }
                            bit += 1;
                            if bit == 8 {
                                *out_ptr.add(out_len) = byte;
                                out_len += 1;
                                byte = 0;
                                bit = 0;
                            }
                        }
                        if bit != 0 {
                            *out_ptr.add(out_len) = byte;
                            out_len += 1;
                        }
                    }
                }
            }
            #[cfg(not(target_arch = "aarch64"))]
            {
                for y in y0..y1 {
                    let row = y * width;
                    let mut byte = 0u8;
                    let mut bit = 0usize;
                    for x in x0..x1 {
                        if frame.gray[row + x] <= cutoff {
                            byte |= 1u8 << bit;
                        }
                        bit += 1;
                        if bit == 8 {
                            unsafe {
                                *out_ptr.add(out_len) = byte;
                            }
                            out_len += 1;
                            byte = 0;
                            bit = 0;
                        }
                    }
                    if bit != 0 {
                        unsafe {
                            *out_ptr.add(out_len) = byte;
                        }
                        out_len += 1;
                    }
                }
            }
        }
        y0 += shift.max(1);
    }
    unsafe {
        bitmask.set_len(out_len);
    }
    std::hint::black_box(bitmask);
    emitted_blocks
}

#[allow(clippy::too_many_arguments)]
fn emit_shifted_and_bitpack_partial_range(
    frame: &Frame,
    bitmask: &mut Vec<u8>,
    tile: usize,
    threshold: u8,
    min_range: u8,
    y_start: usize,
    y_end: usize,
    normal: PartialGridMeta,
    backgrounds_a: &[u32],
    ranges_a: &[u8],
    mins_a: &[u8],
    shifted: PartialGridMeta,
    shifted_backgrounds: &[u32],
    shifted_ranges: &[u8],
    shifted_mins: &[u8],
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let row_bytes = width.div_ceil(8);
    let shift = tile / 2;
    let y_start = y_start.min(height);
    let y_end = y_end.min(height).max(y_start);
    bitmask.resize(row_bytes * (y_end - y_start), 0);
    bitmask.fill(0);

    let threshold_u32 = threshold as u32;
    let mut emitted_blocks = 0usize;
    let mut y0 = y_start;
    while y0 < y_end {
        let y1 = min(y0 + shift, y_end);
        let tya = min(y0 / tile, normal.th - 1);
        let tyb = min((y0 + shift) / tile, shifted.th - 1);
        let normal_row = tya - normal.row_start;
        let shifted_row = tyb - shifted.row_start;
        debug_assert!(normal_row < normal.row_count);
        debug_assert!(shifted_row < shifted.row_count);
        for x0 in (0..width).step_by(shift.max(1)) {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / tile, normal.tw - 1);
            let txb = min((x0 + shift) / tile, shifted.tw - 1);
            let ia = normal_row * normal.tw + txa;
            let ib = shifted_row * shifted.tw + txb;
            let bg_a = backgrounds_a[ia];
            let bg_b = shifted_backgrounds[ib];
            if ranges_a[ia] < min_range
                || shifted_ranges[ib] < min_range
                || bg_a < threshold_u32
                || bg_b < threshold_u32
            {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
            if mins_a[ia] > cutoff || shifted_mins[ib] > cutoff {
                continue;
            }
            emitted_blocks += 1;
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use std::arch::aarch64::*;
                let cutv = vdupq_n_u8(cutoff);
                let weights = vld1q_u8(BIT_WEIGHTS_LE16.as_ptr());
                for y in y0..y1 {
                    let row = y * width;
                    let bit_row = (y - y_start) * row_bytes;
                    let mut x = x0;
                    while x + 16 <= x1 && x % 8 == 0 {
                        let packed =
                            neon_pack_le16_u8(frame.gray.as_ptr().add(row + x), cutv, weights);
                        let out = bit_row + x / 8;
                        bitmask[out] = packed as u8;
                        bitmask[out + 1] = (packed >> 8) as u8;
                        x += 16;
                    }
                    while x < x1 {
                        if frame.gray[row + x] <= cutoff {
                            let bit = bit_row * 8 + x;
                            bitmask[bit / 8] |= 1u8 << (bit % 8);
                        }
                        x += 1;
                    }
                }
            }
            #[cfg(not(target_arch = "aarch64"))]
            {
                for y in y0..y1 {
                    let row = y * width;
                    let bit_row = (y - y_start) * row_bytes;
                    for x in x0..x1 {
                        if frame.gray[row + x] <= cutoff {
                            let bit = bit_row * 8 + x;
                            bitmask[bit / 8] |= 1u8 << (bit % 8);
                        }
                    }
                }
            }
        }
        y0 += shift.max(1);
    }
    std::hint::black_box(bitmask);
    emitted_blocks
}

fn run_tilemean_shift2_and_rowsplit_bitpack_range(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    y_start: usize,
    y_end: usize,
) -> usize {
    let height = frame.height;
    let shift = tile / 2;
    let y_start = y_start.min(height);
    let y_end = y_end.min(height).max(y_start);
    if y_start == y_end {
        return 0;
    }

    let step = shift.max(1);
    let first_y = y_start;
    let last_y = y_start + ((y_end - 1 - y_start) / step) * step;
    let normal_row_start = first_y / tile;
    let normal_row_end = last_y / tile;
    let shifted_row_start = (first_y + shift) / tile;
    let shifted_row_end = (last_y + shift) / tile;

    let normal = build_tile_grid_row_range_into(
        frame,
        tile,
        radius,
        0,
        0,
        normal_row_start,
        normal_row_end,
        &mut scratch.tile_means2,
        &mut scratch.tile_backgrounds2,
        &mut scratch.tile_ranges2,
        &mut scratch.tile_mins2,
    );
    let shifted = build_tile_grid_row_range_into(
        frame,
        tile,
        radius,
        shift,
        shift,
        shifted_row_start,
        shifted_row_end,
        &mut scratch.tile_means,
        &mut scratch.tile_backgrounds,
        &mut scratch.tile_ranges,
        &mut scratch.tile_mins,
    );

    let normal_len = normal.row_count * normal.tw;
    let shifted_len = shifted.row_count * shifted.tw;
    emit_shifted_and_bitpack_partial_range(
        frame,
        &mut scratch.bitmask,
        tile,
        threshold,
        min_range,
        y_start,
        y_end,
        normal,
        &scratch.tile_backgrounds2[..normal_len],
        &scratch.tile_ranges2[..normal_len],
        &scratch.tile_mins2[..normal_len],
        shifted,
        &scratch.tile_backgrounds[..shifted_len],
        &scratch.tile_ranges[..shifted_len],
        &scratch.tile_mins[..shifted_len],
    )
}

fn run_tilemean_shift2_and_worker_rowsplit_bitpack(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let height = frame.height;
    let shift = tile / 2;
    let split = ((height / 2) / shift.max(1)) * shift.max(1);
    if split == 0 || split >= height {
        return run_tilemean_shift2_and_rowsplit_bitpack_range(
            frame, scratch, tile, radius, threshold, min_range, 0, height,
        );
    }
    let worker_receiver =
        worker.start_rowsplit_bitpack(frame, tile, radius, threshold, min_range, split, height);
    let main_emitted = run_tilemean_shift2_and_rowsplit_bitpack_range(
        frame, scratch, tile, radius, threshold, min_range, 0, split,
    );
    main_emitted
        + worker_receiver
            .recv()
            .expect("rowsplit bitpack worker did not reply")
}

fn run_tilemean_shift2_and_worker_bitpack(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let row_bytes = width.div_ceil(8);
    let shift = tile / 2;
    let shifted_receiver = worker.start_shifted(frame, tile, radius, shift, shift);
    let (tw_a, th_a) = build_tile_backgrounds(frame, scratch, tile, radius);
    let shifted = shifted_receiver.recv().expect("grid worker did not reply");
    scratch.bitmask.resize(row_bytes * height, 0);
    scratch.bitmask.fill(0);

    let threshold_u32 = threshold as u32;
    let mut emitted_blocks = 0usize;
    for y0 in (0..height).step_by(shift.max(1)) {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / tile, th_a - 1);
        let tyb = min((y0 + shift) / tile, shifted.th - 1);
        for x0 in (0..width).step_by(shift.max(1)) {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / tile, tw_a - 1);
            let txb = min((x0 + shift) / tile, shifted.tw - 1);
            let ia = tya * tw_a + txa;
            let ib = tyb * shifted.tw + txb;
            let bg_a = scratch.tile_backgrounds[ia];
            let bg_b = shifted.backgrounds[ib];
            if scratch.tile_ranges[ia] < min_range
                || shifted.ranges[ib] < min_range
                || bg_a < threshold_u32
                || bg_b < threshold_u32
            {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
            if scratch.tile_mins[ia] > cutoff || shifted.mins[ib] > cutoff {
                continue;
            }
            emitted_blocks += 1;
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use std::arch::aarch64::*;
                let cutv = vdupq_n_u8(cutoff);
                let weights = vld1q_u8(BIT_WEIGHTS_LE16.as_ptr());
                for y in y0..y1 {
                    let row = y * width;
                    let bit_row = y * row_bytes;
                    let mut x = x0;
                    while x + 16 <= x1 && x % 8 == 0 {
                        let packed =
                            neon_pack_le16_u8(frame.gray.as_ptr().add(row + x), cutv, weights);
                        let out = bit_row + x / 8;
                        scratch.bitmask[out] = packed as u8;
                        scratch.bitmask[out + 1] = (packed >> 8) as u8;
                        x += 16;
                    }
                    while x < x1 {
                        if frame.gray[row + x] <= cutoff {
                            let bit = bit_row * 8 + x;
                            scratch.bitmask[bit / 8] |= 1u8 << (bit % 8);
                        }
                        x += 1;
                    }
                }
            }
            #[cfg(not(target_arch = "aarch64"))]
            {
                for y in y0..y1 {
                    let row = y * width;
                    let bit_row = y * row_bytes;
                    for x in x0..x1 {
                        if frame.gray[row + x] <= cutoff {
                            let bit = bit_row * 8 + x;
                            scratch.bitmask[bit / 8] |= 1u8 << (bit % 8);
                        }
                    }
                }
            }
        }
    }
    std::hint::black_box(&scratch.bitmask);
    std::hint::black_box(pixels);
    emitted_blocks
}

fn run_tilemean_shift2_and_worker_bitpack_split(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let height = frame.height;
    let shift = tile / 2;
    let shifted_receiver = worker.start_shifted(frame, tile, radius, shift, shift);
    let (tw_a, th_a) = build_tile_backgrounds(frame, scratch, tile, radius);
    let shifted = shifted_receiver.recv().expect("grid worker did not reply");
    let normal_tiles = tw_a * th_a;

    let split = ((height / 2) / shift.max(1)) * shift.max(1);
    if split == 0 || split >= height {
        return emit_shifted_and_bitpack_range(
            frame,
            &mut scratch.bitmask,
            tile,
            threshold,
            min_range,
            0,
            height,
            tw_a,
            th_a,
            &scratch.tile_backgrounds[..normal_tiles],
            &scratch.tile_ranges[..normal_tiles],
            &scratch.tile_mins[..normal_tiles],
            shifted.tw,
            shifted.th,
            &shifted.backgrounds,
            &shifted.ranges,
            &shifted.mins,
        );
    }

    let worker_receiver = worker.start_bitpack_emit(
        frame,
        tile,
        threshold,
        min_range,
        split,
        height,
        tw_a,
        th_a,
        scratch.tile_backgrounds[..normal_tiles].to_vec(),
        scratch.tile_ranges[..normal_tiles].to_vec(),
        scratch.tile_mins[..normal_tiles].to_vec(),
        shifted.clone(),
        false,
    );
    let main_emitted = emit_shifted_and_bitpack_range(
        frame,
        &mut scratch.bitmask,
        tile,
        threshold,
        min_range,
        0,
        split,
        tw_a,
        th_a,
        &scratch.tile_backgrounds[..normal_tiles],
        &scratch.tile_ranges[..normal_tiles],
        &scratch.tile_mins[..normal_tiles],
        shifted.tw,
        shifted.th,
        &shifted.backgrounds,
        &shifted.ranges,
        &shifted.mins,
    );
    main_emitted
        + worker_receiver
            .recv()
            .expect("bitpack worker did not reply")
}

fn run_tilemean_shift2_and_worker_compact_bitpack_split(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let height = frame.height;
    let shift = tile / 2;
    let shifted_receiver = worker.start_shifted(frame, tile, radius, shift, shift);
    let (tw_a, th_a) = build_tile_backgrounds(frame, scratch, tile, radius);
    let shifted = shifted_receiver.recv().expect("grid worker did not reply");
    let normal_tiles = tw_a * th_a;

    let split = ((height / 2) / shift.max(1)) * shift.max(1);
    if split == 0 || split >= height {
        return emit_shifted_and_compact_bitpack_range(
            frame,
            &mut scratch.bitmask,
            tile,
            threshold,
            min_range,
            0,
            height,
            tw_a,
            th_a,
            &scratch.tile_backgrounds[..normal_tiles],
            &scratch.tile_ranges[..normal_tiles],
            &scratch.tile_mins[..normal_tiles],
            shifted.tw,
            shifted.th,
            &shifted.backgrounds,
            &shifted.ranges,
            &shifted.mins,
        );
    }

    let worker_receiver = worker.start_bitpack_emit(
        frame,
        tile,
        threshold,
        min_range,
        split,
        height,
        tw_a,
        th_a,
        scratch.tile_backgrounds[..normal_tiles].to_vec(),
        scratch.tile_ranges[..normal_tiles].to_vec(),
        scratch.tile_mins[..normal_tiles].to_vec(),
        shifted.clone(),
        true,
    );
    let main_emitted = emit_shifted_and_compact_bitpack_range(
        frame,
        &mut scratch.bitmask,
        tile,
        threshold,
        min_range,
        0,
        split,
        tw_a,
        th_a,
        &scratch.tile_backgrounds[..normal_tiles],
        &scratch.tile_ranges[..normal_tiles],
        &scratch.tile_mins[..normal_tiles],
        shifted.tw,
        shifted.th,
        &shifted.backgrounds,
        &shifted.ranges,
        &shifted.mins,
    );
    main_emitted
        + worker_receiver
            .recv()
            .expect("compact bitpack worker did not reply")
}

fn run_tilemean_shift2_and_worker_sum_compact_split(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
    threshold: u8,
) -> usize {
    let height = frame.height;
    let shift = tile / 2;
    let shifted_receiver = worker.start_shifted_sum(frame, tile, radius, shift, shift);
    let (tw_a, th_a) = build_tile_backgrounds_sum(frame, scratch, tile, radius);
    let shifted = shifted_receiver.recv().expect("grid worker did not reply");
    let normal_tiles = tw_a * th_a;
    scratch.tile_ranges.resize(normal_tiles, u8::MAX);
    scratch.tile_ranges[..normal_tiles].fill(u8::MAX);
    scratch.tile_mins.resize(normal_tiles, 0);
    scratch.tile_mins[..normal_tiles].fill(0);

    let split = ((height / 2) / shift.max(1)) * shift.max(1);
    if split == 0 || split >= height {
        return emit_shifted_and_compact_bitpack_range(
            frame,
            &mut scratch.bitmask,
            tile,
            threshold,
            0,
            0,
            height,
            tw_a,
            th_a,
            &scratch.tile_backgrounds[..normal_tiles],
            &scratch.tile_ranges[..normal_tiles],
            &scratch.tile_mins[..normal_tiles],
            shifted.tw,
            shifted.th,
            &shifted.backgrounds,
            &shifted.ranges,
            &shifted.mins,
        );
    }

    let worker_receiver = worker.start_bitpack_emit(
        frame,
        tile,
        threshold,
        0,
        split,
        height,
        tw_a,
        th_a,
        scratch.tile_backgrounds[..normal_tiles].to_vec(),
        scratch.tile_ranges[..normal_tiles].to_vec(),
        scratch.tile_mins[..normal_tiles].to_vec(),
        shifted.clone(),
        true,
    );
    let main_emitted = emit_shifted_and_compact_bitpack_range(
        frame,
        &mut scratch.bitmask,
        tile,
        threshold,
        0,
        0,
        split,
        tw_a,
        th_a,
        &scratch.tile_backgrounds[..normal_tiles],
        &scratch.tile_ranges[..normal_tiles],
        &scratch.tile_mins[..normal_tiles],
        shifted.tw,
        shifted.th,
        &shifted.backgrounds,
        &shifted.ranges,
        &shifted.mins,
    );
    main_emitted
        + worker_receiver
            .recv()
            .expect("sum compact worker did not reply")
}

fn run_tilemean_shift2_and_worker_compact_fastedge(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let height = frame.height;
    let shift = tile / 2;
    let shifted_receiver = worker.start_shifted_fastedge(frame, tile, radius, shift, shift);
    let (tw_a, th_a) = build_tile_backgrounds(frame, scratch, tile, radius);
    let shifted = shifted_receiver.recv().expect("grid worker did not reply");
    let normal_tiles = tw_a * th_a;

    let split = ((height / 2) / shift.max(1)) * shift.max(1);
    if split == 0 || split >= height {
        return emit_shifted_and_compact_bitpack_range(
            frame,
            &mut scratch.bitmask,
            tile,
            threshold,
            min_range,
            0,
            height,
            tw_a,
            th_a,
            &scratch.tile_backgrounds[..normal_tiles],
            &scratch.tile_ranges[..normal_tiles],
            &scratch.tile_mins[..normal_tiles],
            shifted.tw,
            shifted.th,
            &shifted.backgrounds,
            &shifted.ranges,
            &shifted.mins,
        );
    }

    let worker_receiver = worker.start_bitpack_emit(
        frame,
        tile,
        threshold,
        min_range,
        split,
        height,
        tw_a,
        th_a,
        scratch.tile_backgrounds[..normal_tiles].to_vec(),
        scratch.tile_ranges[..normal_tiles].to_vec(),
        scratch.tile_mins[..normal_tiles].to_vec(),
        shifted.clone(),
        true,
    );
    let main_emitted = emit_shifted_and_compact_bitpack_range(
        frame,
        &mut scratch.bitmask,
        tile,
        threshold,
        min_range,
        0,
        split,
        tw_a,
        th_a,
        &scratch.tile_backgrounds[..normal_tiles],
        &scratch.tile_ranges[..normal_tiles],
        &scratch.tile_mins[..normal_tiles],
        shifted.tw,
        shifted.th,
        &shifted.backgrounds,
        &shifted.ranges,
        &shifted.mins,
    );
    main_emitted
        + worker_receiver
            .recv()
            .expect("compact fastedge worker did not reply")
}

fn run_tilemean_shift2_and_worker_blockbits(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let shift = tile / 2;
    let block_w = width.div_ceil(shift);
    let block_h = height.div_ceil(shift);
    let block_count = block_w * block_h;
    let (tw_a, th_a, shifted) = worker_shifted_and_grids(frame, scratch, worker, tile, radius);
    scratch.bitmask.resize(block_count.div_ceil(8), 0);
    scratch.bitmask.fill(0);

    let threshold_u32 = threshold as u32;
    let mut active_blocks = 0usize;
    for by in 0..block_h {
        let y0 = by * shift;
        let tya = min(y0 / tile, th_a - 1);
        let tyb = min((y0 + shift) / tile, shifted.th - 1);
        for bx in 0..block_w {
            let x0 = bx * shift;
            let txa = min(x0 / tile, tw_a - 1);
            let txb = min((x0 + shift) / tile, shifted.tw - 1);
            let ia = tya * tw_a + txa;
            let ib = tyb * shifted.tw + txb;
            let bg_a = scratch.tile_backgrounds2[ia];
            let bg_b = shifted.backgrounds[ib];
            if scratch.tile_ranges2[ia] < min_range
                || shifted.ranges[ib] < min_range
                || bg_a < threshold_u32
                || bg_b < threshold_u32
            {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
            if scratch.tile_mins2[ia] > cutoff || shifted.mins[ib] > cutoff {
                continue;
            }
            let bit = by * block_w + bx;
            scratch.bitmask[bit / 8] |= 1u8 << (bit % 8);
            active_blocks += 1;
        }
    }

    std::hint::black_box(&scratch.bitmask);
    active_blocks
}

fn worker_shifted_and_grids(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
) -> (usize, usize, GridResult) {
    let shift = tile / 2;
    let shifted_receiver = worker.start_shifted(frame, tile, radius, shift, shift);
    let (tw_a, th_a) = build_tile_backgrounds(frame, scratch, tile, radius);
    let shifted = shifted_receiver.recv().expect("grid worker did not reply");
    let normal_tiles = tw_a * th_a;
    scratch.tile_backgrounds2.resize(normal_tiles, 0);
    scratch.tile_ranges2.resize(normal_tiles, 0);
    scratch.tile_mins2.resize(normal_tiles, 0);
    scratch
        .tile_backgrounds2
        .copy_from_slice(&scratch.tile_backgrounds[..normal_tiles]);
    scratch
        .tile_ranges2
        .copy_from_slice(&scratch.tile_ranges[..normal_tiles]);
    scratch
        .tile_mins2
        .copy_from_slice(&scratch.tile_mins[..normal_tiles]);
    (tw_a, th_a, shifted)
}

fn run_tilemean_shift2_and_worker_gridonly(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
) -> usize {
    let (tw_a, th_a, shifted) = worker_shifted_and_grids(frame, scratch, worker, tile, radius);
    std::hint::black_box(tw_a + th_a + shifted.tw + shifted.th)
}

fn run_tilemean_shift2_and_worker_countonly(
    frame: &Frame,
    scratch: &mut Scratch,
    worker: &GridWorker,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let shift = tile / 2;
    let (tw_a, th_a, shifted) = worker_shifted_and_grids(frame, scratch, worker, tile, radius);
    let threshold_u32 = threshold as u32;
    let mut mask_pixels = 0usize;
    for y0 in (0..height).step_by(shift.max(1)) {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / tile, th_a - 1);
        let tyb = min((y0 + shift) / tile, shifted.th - 1);
        for x0 in (0..width).step_by(shift.max(1)) {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / tile, tw_a - 1);
            let txb = min((x0 + shift) / tile, shifted.tw - 1);
            let ia = tya * tw_a + txa;
            let ib = tyb * shifted.tw + txb;
            let bg_a = scratch.tile_backgrounds2[ia];
            let bg_b = shifted.backgrounds[ib];
            if scratch.tile_ranges2[ia] < min_range
                || shifted.ranges[ib] < min_range
                || bg_a < threshold_u32
                || bg_b < threshold_u32
            {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
            if scratch.tile_mins2[ia] > cutoff || shifted.mins[ib] > cutoff {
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
                        x += 16;
                    }
                    while x < x1 {
                        if frame.gray[row + x] <= cutoff {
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
                            mask_pixels += 1;
                        }
                    }
                }
            }
        }
    }
    mask_pixels
}

fn run_tilemean_shift2_and_sumonly(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let shift = tile / 2;

    let (tw_a, th_a) = build_tile_backgrounds_sum(frame, scratch, tile, radius);
    let normal_tiles = tw_a * th_a;
    scratch.tile_backgrounds2.resize(normal_tiles, 0);
    scratch
        .tile_backgrounds2
        .copy_from_slice(&scratch.tile_backgrounds[..normal_tiles]);

    let (tw_b, th_b) =
        build_tile_backgrounds_shifted_sum(frame, scratch, tile, radius, shift, shift);
    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);

    let threshold_u32 = threshold as u32;
    let mut mask_pixels = 0usize;
    for y0 in (0..height).step_by(shift.max(1)) {
        let y1 = min(y0 + shift, height);
        let tya = min(y0 / tile, th_a - 1);
        let tyb = min((y0 + shift) / tile, th_b - 1);
        for x0 in (0..width).step_by(shift.max(1)) {
            let x1 = min(x0 + shift, width);
            let txa = min(x0 / tile, tw_a - 1);
            let txb = min((x0 + shift) / tile, tw_b - 1);
            let ia = tya * tw_a + txa;
            let ib = tyb * tw_b + txb;
            let bg_a = scratch.tile_backgrounds2[ia];
            let bg_b = scratch.tile_backgrounds[ib];
            if bg_a < threshold_u32 || bg_b < threshold_u32 {
                continue;
            }
            let cutoff = min(bg_a - threshold_u32, bg_b - threshold_u32).min(255) as u8;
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
        }
    }

    mask_pixels
}

#[inline(always)]
fn lerp_u32(a: u32, b: u32, pos: usize, den: usize) -> u32 {
    if den <= 1 {
        return a;
    }
    let pos = pos.min(den);
    let inv = den - pos;
    let value = a
        .saturating_mul(inv as u32)
        .saturating_add(b.saturating_mul(pos as u32))
        .saturating_add((den / 2) as u32);
    if den.is_power_of_two() {
        value >> den.trailing_zeros()
    } else {
        value / den as u32
    }
}

fn run_tilemean_interp(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let (tw, th) = build_tile_backgrounds(frame, scratch, tile, radius);
    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);

    let threshold = threshold as u32;
    let min_range = min_range as u32;
    let mut mask_pixels = 0usize;
    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, height);
        let ty1 = min(ty + 1, th - 1);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, width);
            let tx1 = min(tx + 1, tw - 1);
            let i00 = ty * tw + tx;
            let i01 = ty * tw + tx1;
            let i10 = ty1 * tw + tx;
            let i11 = ty1 * tw + tx1;
            let bg00 = scratch.tile_backgrounds[i00];
            let bg01 = scratch.tile_backgrounds[i01];
            let bg10 = scratch.tile_backgrounds[i10];
            let bg11 = scratch.tile_backgrounds[i11];
            let rg00 = scratch.tile_ranges[i00] as u32;
            let rg01 = scratch.tile_ranges[i01] as u32;
            let rg10 = scratch.tile_ranges[i10] as u32;
            let rg11 = scratch.tile_ranges[i11] as u32;

            for y in y0..y1 {
                let dy = y - y0;
                let bg_left = lerp_u32(bg00, bg10, dy, tile);
                let bg_right = lerp_u32(bg01, bg11, dy, tile);
                let rg_left = lerp_u32(rg00, rg10, dy, tile);
                let rg_right = lerp_u32(rg01, rg11, dy, tile);
                let row = y * width;
                for x in x0..x1 {
                    let dx = x - x0;
                    let rg = lerp_u32(rg_left, rg_right, dx, tile);
                    if rg < min_range {
                        continue;
                    }
                    let bg = lerp_u32(bg_left, bg_right, dx, tile);
                    if bg < threshold {
                        continue;
                    }
                    if frame.gray[row + x] as u32 <= bg - threshold {
                        scratch.mask[row + x] = 255;
                        mask_pixels += 1;
                    }
                }
            }
        }
    }
    mask_pixels
}

fn sample_grid_u32(grid: &[u32], tw: usize, th: usize, tile: usize, x: usize, y: usize) -> u32 {
    let tx = (x / tile).min(tw - 1);
    let ty = (y / tile).min(th - 1);
    let tx1 = min(tx + 1, tw - 1);
    let ty1 = min(ty + 1, th - 1);
    let dx = x - tx * tile;
    let dy = y - ty * tile;
    let top = lerp_u32(grid[ty * tw + tx], grid[ty * tw + tx1], dx, tile);
    let bot = lerp_u32(grid[ty1 * tw + tx], grid[ty1 * tw + tx1], dx, tile);
    lerp_u32(top, bot, dy, tile)
}

fn sample_grid_u8(grid: &[u8], tw: usize, th: usize, tile: usize, x: usize, y: usize) -> u32 {
    let tx = (x / tile).min(tw - 1);
    let ty = (y / tile).min(th - 1);
    let tx1 = min(tx + 1, tw - 1);
    let ty1 = min(ty + 1, th - 1);
    let dx = x - tx * tile;
    let dy = y - ty * tile;
    let top = lerp_u32(
        grid[ty * tw + tx] as u32,
        grid[ty * tw + tx1] as u32,
        dx,
        tile,
    );
    let bot = lerp_u32(
        grid[ty1 * tw + tx] as u32,
        grid[ty1 * tw + tx1] as u32,
        dx,
        tile,
    );
    lerp_u32(top, bot, dy, tile)
}

fn run_tilemean_subtile(
    frame: &Frame,
    scratch: &mut Scratch,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    step: usize,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let pixels = width * height;
    let (tw, th) = build_tile_backgrounds(frame, scratch, tile, radius);
    scratch.mask.resize(pixels, 0);
    scratch.mask.fill(0);

    let step = step.max(1);
    let threshold_u32 = threshold as u32;
    let min_range_u32 = min_range as u32;
    let mut mask_pixels = 0usize;
    for y0 in (0..height).step_by(step) {
        let y1 = min(y0 + step, height);
        let cy = min(y0 + step / 2, height - 1);
        for x0 in (0..width).step_by(step) {
            let x1 = min(x0 + step, width);
            let cx = min(x0 + step / 2, width - 1);
            let range = sample_grid_u8(&scratch.tile_ranges, tw, th, tile, cx, cy);
            if range < min_range_u32 {
                continue;
            }
            let bg = sample_grid_u32(&scratch.tile_backgrounds, tw, th, tile, cx, cy);
            if bg < threshold_u32 {
                continue;
            }
            let cutoff = (bg - threshold_u32).min(255) as u8;
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use std::arch::aarch64::*;
                let cutv16 = vdupq_n_u8(cutoff);
                let cutv8 = vdup_n_u8(cutoff);
                for y in y0..y1 {
                    let row = y * width;
                    let mut x = x0;
                    while x + 16 <= x1 {
                        let v = vld1q_u8(frame.gray.as_ptr().add(row + x));
                        let mask = vcleq_u8(v, cutv16);
                        mask_pixels += (vaddlvq_u8(mask) as usize) / 255;
                        vst1q_u8(scratch.mask.as_mut_ptr().add(row + x), mask);
                        x += 16;
                    }
                    while x + 8 <= x1 {
                        let v = vld1_u8(frame.gray.as_ptr().add(row + x));
                        let mask = vcle_u8(v, cutv8);
                        mask_pixels += (vaddlv_u8(mask) as usize) / 255;
                        vst1_u8(scratch.mask.as_mut_ptr().add(row + x), mask);
                        x += 8;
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
        }
    }
    mask_pixels
}

fn run_boxdiff(frame: &Frame, scratch: &mut Scratch, kernel: usize, threshold: u8) -> usize {
    let width = frame.width;
    let height = frame.height;
    let stride = width + 1;
    scratch.integral.resize((width + 1) * (height + 1), 0);
    scratch.mask.resize(width * height, 0);
    scratch.integral.fill(0);

    for y in 0..height {
        let mut row_sum = 0u32;
        for x in 0..width {
            row_sum += frame.gray[y * width + x] as u32;
            scratch.integral[(y + 1) * stride + x + 1] =
                scratch.integral[y * stride + x + 1] + row_sum;
        }
    }

    let radius = kernel / 2;
    scratch.mask.fill(0);
    let mut mask_pixels = 0usize;
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = min(y + radius + 1, height);
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = min(x + radius + 1, width);
            let sum = scratch.integral[y1 * stride + x1]
                - scratch.integral[y0 * stride + x1]
                - scratch.integral[y1 * stride + x0]
                + scratch.integral[y0 * stride + x0];
            let area = ((x1 - x0) * (y1 - y0)) as u32;
            let mean = (sum + area / 2) / area.max(1);
            if mean >= frame.gray[y * width + x] as u32 + threshold as u32 {
                scratch.mask[y * width + x] = 255;
                mask_pixels += 1;
            }
        }
    }
    mask_pixels
}

fn run_variant(
    frame: &Frame,
    scratch: &mut Scratch,
    variant: MaskVariant,
    worker: Option<&GridWorker>,
) -> usize {
    match variant {
        MaskVariant::TileMean {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean(frame, scratch, tile, radius, threshold, min_range),
        MaskVariant::TileMeanBitpack {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_bitpack(frame, scratch, tile, radius, threshold, min_range),
        MaskVariant::TileMeanInterp {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_interp(frame, scratch, tile, radius, threshold, min_range),
        MaskVariant::TileMeanSubtile {
            tile,
            radius,
            threshold,
            min_range,
            step,
            ..
        } => run_tilemean_subtile(frame, scratch, tile, radius, threshold, min_range, step),
        MaskVariant::TileMeanShift2And {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and(frame, scratch, tile, radius, threshold, min_range),
        MaskVariant::TileMeanShift2AndFused {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_fused(frame, scratch, tile, radius, threshold, min_range),
        MaskVariant::TileMeanShift2AndMicro16 {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_micro16(frame, scratch, tile, radius, threshold, min_range),
        MaskVariant::TileMeanShift2AndMicro16Bitpack {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_micro16_bitpack(
            frame, scratch, tile, radius, threshold, min_range,
        ),
        MaskVariant::TileMeanShift2AndThreadedFused {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_threaded_fused(
            frame, scratch, tile, radius, threshold, min_range,
        ),
        MaskVariant::TileMeanShift2AndWorkerFused {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_worker_fused(
            frame,
            scratch,
            worker.expect("worker2 variant requires GridWorker"),
            tile,
            radius,
            threshold,
            min_range,
        ),
        MaskVariant::TileMeanShift2AndWorkerEmitNoCount {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_worker_emitnocount(
            frame,
            scratch,
            worker.expect("worker2 variant requires GridWorker"),
            tile,
            radius,
            threshold,
            min_range,
        ),
        MaskVariant::TileMeanShift2AndWorkerBitpack {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_worker_bitpack(
            frame,
            scratch,
            worker.expect("worker2 variant requires GridWorker"),
            tile,
            radius,
            threshold,
            min_range,
        ),
        MaskVariant::TileMeanShift2AndWorkerBitpackSplit {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_worker_bitpack_split(
            frame,
            scratch,
            worker.expect("worker2 variant requires GridWorker"),
            tile,
            radius,
            threshold,
            min_range,
        ),
        MaskVariant::TileMeanShift2AndWorkerRowsplitBitpack {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_worker_rowsplit_bitpack(
            frame,
            scratch,
            worker.expect("worker2 variant requires GridWorker"),
            tile,
            radius,
            threshold,
            min_range,
        ),
        MaskVariant::TileMeanShift2AndWorkerCompactBitpackSplit {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_worker_compact_bitpack_split(
            frame,
            scratch,
            worker.expect("worker2 variant requires GridWorker"),
            tile,
            radius,
            threshold,
            min_range,
        ),
        MaskVariant::TileMeanShift2AndWorkerCompactFastEdge {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_worker_compact_fastedge(
            frame,
            scratch,
            worker.expect("worker2 variant requires GridWorker"),
            tile,
            radius,
            threshold,
            min_range,
        ),
        MaskVariant::TileMeanShift2AndWorkerSumCompactSplit {
            tile,
            radius,
            threshold,
            ..
        } => run_tilemean_shift2_and_worker_sum_compact_split(
            frame,
            scratch,
            worker.expect("worker2 variant requires GridWorker"),
            tile,
            radius,
            threshold,
        ),
        MaskVariant::TileMeanShift2AndWorkerBlockBits {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_worker_blockbits(
            frame,
            scratch,
            worker.expect("worker2 variant requires GridWorker"),
            tile,
            radius,
            threshold,
            min_range,
        ),
        MaskVariant::TileMeanShift2AndWorkerGridOnly { tile, radius, .. } => {
            run_tilemean_shift2_and_worker_gridonly(
                frame,
                scratch,
                worker.expect("worker2 variant requires GridWorker"),
                tile,
                radius,
            )
        }
        MaskVariant::TileMeanShift2AndWorkerCountOnly {
            tile,
            radius,
            threshold,
            min_range,
            ..
        } => run_tilemean_shift2_and_worker_countonly(
            frame,
            scratch,
            worker.expect("worker2 variant requires GridWorker"),
            tile,
            radius,
            threshold,
            min_range,
        ),
        MaskVariant::TileMeanShift2AndSumOnly {
            tile,
            radius,
            threshold,
            ..
        } => run_tilemean_shift2_and_sumonly(frame, scratch, tile, radius, threshold),
        MaskVariant::BoxDiff {
            kernel, threshold, ..
        } => run_boxdiff(frame, scratch, kernel, threshold),
    }
}

fn read_frames(
    manifest: &str,
    stills_root: &str,
) -> Result<Vec<Frame>, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(manifest)?;
    let mut frames = Vec::new();
    for (line_index, line) in text.lines().enumerate() {
        if line_index == 0 || line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() < 7 {
            return Err(format!("bad manifest line: {line}").into());
        }
        let label = parts[0].to_string();
        let group = parts[1].to_string();
        let width: usize = parts[2].parse()?;
        let height: usize = parts[3].parse()?;
        let raw = parts[6];
        let path = format!("{stills_root}/{raw}");
        let gray = fs::read(&path)?;
        if gray.len() != width * height {
            return Err(format!(
                "{path} has {} bytes, expected {}",
                gray.len(),
                width * height
            )
            .into());
        }
        frames.push(Frame {
            label,
            group,
            width,
            height,
            gray: gray.into(),
        });
    }
    Ok(frames)
}

fn pin_to_cpu(cpu: usize) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    unsafe {
        if cpu >= 64 {
            return Err("cpu index >= 64 is unsupported".into());
        }
        let mask = 1u64 << cpu;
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

fn print_timing(variant: &str, scope: &str, values: &[f64], mask_pixels_avg: f64) {
    println!(
        "timing,{variant},{scope},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.1}",
        values.len(),
        avg(values),
        percentile(values.to_vec(), 0.50),
        percentile(values.to_vec(), 0.90),
        percentile(values.to_vec(), 0.95),
        percentile(values.to_vec(), 0.99),
        max_value(values),
        mask_pixels_avg,
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut manifest = "/tmp/local78_mask_roi_manifest.csv".to_string();
    let mut stills_root =
        "/var/lib/helios/eidos-opencv-neon/eidos/stills/local78_20260605".to_string();
    let mut repeats = 100usize;
    let mut warmup = 5usize;
    let mut pin_cpu = None;
    let mut mlock = false;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--manifest" => manifest = args.next().ok_or("missing --manifest value")?,
            "--stills-root" => stills_root = args.next().ok_or("missing --stills-root value")?,
            "--repeats" => repeats = args.next().ok_or("missing --repeats value")?.parse()?,
            "--warmup" => warmup = args.next().ok_or("missing --warmup value")?.parse()?,
            "--pin-cpu" => pin_cpu = Some(args.next().ok_or("missing --pin-cpu value")?.parse()?),
            "--mlock" => mlock = true,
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
    let variants = variants();
    println!(
        "target_arch={},frames={},repeats={},manifest={}",
        std::env::consts::ARCH,
        frames.len(),
        repeats,
        manifest
    );
    println!(
        "kind,variant,scope,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us,mask_pixels_avg"
    );

    let mut scratch = Scratch::default();
    let worker = GridWorker::new();
    for variant in variants {
        for _ in 0..warmup {
            for frame in &frames {
                let pixels = run_variant(frame, &mut scratch, variant, Some(&worker));
                std::hint::black_box(pixels);
            }
        }

        let mut all_times = Vec::with_capacity(frames.len() * repeats);
        let mut all_pixels = 0usize;
        let mut frame_samples: Vec<Samples> = frames
            .iter()
            .map(|frame| Samples::new(variant.name(), frame))
            .collect();
        for _ in 0..repeats {
            for (index, frame) in frames.iter().enumerate() {
                let start = Instant::now();
                let pixels = run_variant(frame, &mut scratch, variant, Some(&worker));
                let us = start.elapsed().as_secs_f64() * 1_000_000.0;
                all_times.push(us);
                all_pixels += pixels;
                frame_samples[index].times.push(us);
                frame_samples[index].mask_pixels_sum += pixels;
                std::hint::black_box(pixels);
            }
        }
        print_timing(
            variant.name(),
            "all_stills",
            &all_times,
            all_pixels as f64 / all_times.len().max(1) as f64,
        );
        frame_samples.sort_by(|a, b| avg(&b.times).total_cmp(&avg(&a.times)));
        for sample in frame_samples.iter().take(12) {
            print_timing(
                sample.variant,
                &format!(
                    "{}:{}:{}x{}",
                    sample.group, sample.label, sample.width, sample.height
                ),
                &sample.times,
                sample.mask_pixels_sum as f64 / sample.times.len().max(1) as f64,
            );
        }
    }
    Ok(())
}
