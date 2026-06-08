use std::cmp::{max, min};
use std::env;
use std::fs;
use std::time::Instant;

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u64) -> i32;
    fn mlockall(flags: i32) -> i32;
}

const WIDTH: usize = 1280;
const HEIGHT: usize = 720;
const PIXELS: usize = WIDTH * HEIGHT;

#[derive(Clone)]
struct FrameSpec {
    label: String,
    path: String,
}

#[derive(Clone, Copy)]
enum Variant {
    BoxMean { kernel: usize, threshold: i32 },
    TileMax { tile: usize, radius: usize, threshold: i16 },
    TileMaxNeonEmit { tile: usize, radius: usize, threshold: u8 },
    TileMean { tile: usize, radius: usize, threshold: i16 },
    TileMeanNeonEmit { tile: usize, radius: usize, threshold: u8 },
    TileMeanNeonEmitFast { tile: usize, radius: usize, threshold: u8 },
    TileMeanNeonEmitFastRange {
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanNeonRowEmitFastRange {
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanNeonClearActiveFastRange {
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    TileMeanNeonBitpackFastRange {
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
    DownMaxBlackhat { scale: usize, kernel: usize, threshold: i16 },
    DownMaxBlackhatNeonEmit { scale: usize, kernel: usize, threshold: u8 },
    DownMeanBlackhat { scale: usize, kernel: usize, threshold: i16 },
    DownMeanBlackhatNeonEmit { scale: usize, kernel: usize, threshold: u8 },
    ShiftMax { distance: usize, threshold: i16 },
}

impl Variant {
    fn name(self) -> String {
        match self {
            Variant::BoxMean { kernel, threshold } => {
                format!("boxmean_k{kernel}_c{threshold}")
            }
            Variant::TileMax {
                tile,
                radius,
                threshold,
            } => format!("tilemax_t{tile}_r{radius}_thr{threshold}"),
            Variant::TileMaxNeonEmit {
                tile,
                radius,
                threshold,
            } => format!("tilemax_t{tile}_r{radius}_thr{threshold}_neon_emit"),
            Variant::TileMean {
                tile,
                radius,
                threshold,
            } => format!("tilemean_t{tile}_r{radius}_thr{threshold}"),
            Variant::TileMeanNeonEmit {
                tile,
                radius,
                threshold,
            } => format!("tilemean_t{tile}_r{radius}_thr{threshold}_neon_emit"),
            Variant::TileMeanNeonEmitFast {
                tile,
                radius,
                threshold,
            } => format!("tilemean_t{tile}_r{radius}_thr{threshold}_neon_emit_fast"),
            Variant::TileMeanNeonEmitFastRange {
                tile,
                radius,
                threshold,
                min_range,
            } => {
                format!("tilemean_t{tile}_r{radius}_thr{threshold}_range{min_range}_neon_emit_fast")
            }
            Variant::TileMeanNeonRowEmitFastRange {
                tile,
                radius,
                threshold,
                min_range,
            } => {
                format!("tilemean_t{tile}_r{radius}_thr{threshold}_range{min_range}_neon_rowemit_fast")
            }
            Variant::TileMeanNeonClearActiveFastRange {
                tile,
                radius,
                threshold,
                min_range,
            } => {
                format!("tilemean_t{tile}_r{radius}_thr{threshold}_range{min_range}_neon_clearactive_fast")
            }
            Variant::TileMeanNeonBitpackFastRange {
                tile,
                radius,
                threshold,
                min_range,
            } => {
                format!("tilemean_t{tile}_r{radius}_thr{threshold}_range{min_range}_neon_bitpack_fast")
            }
            Variant::DownMaxBlackhat {
                scale,
                kernel,
                threshold,
            } => format!("downmax_bh_s{scale}_k{kernel}_thr{threshold}"),
            Variant::DownMaxBlackhatNeonEmit {
                scale,
                kernel,
                threshold,
            } => format!("downmax_bh_s{scale}_k{kernel}_thr{threshold}_neon_emit"),
            Variant::DownMeanBlackhat {
                scale,
                kernel,
                threshold,
            } => format!("downmean_bh_s{scale}_k{kernel}_thr{threshold}"),
            Variant::DownMeanBlackhatNeonEmit {
                scale,
                kernel,
                threshold,
            } => format!("downmean_bh_s{scale}_k{kernel}_thr{threshold}_neon_emit"),
            Variant::ShiftMax {
                distance,
                threshold,
            } => format!("shiftmax_d{distance}_thr{threshold}"),
        }
    }
}

struct Scratch {
    u32_a: Vec<u32>,
    u32_b: Vec<u32>,
    u8_a: Vec<u8>,
    u8_b: Vec<u8>,
    u8_c: Vec<u8>,
    u8_d: Vec<u8>,
    u8_e: Vec<u8>,
    u8_f: Vec<u8>,
    deque: Vec<usize>,
}

#[derive(Clone, Copy)]
struct StageTiming {
    tile_stats_us: f64,
    background_us: f64,
    emit_us: f64,
    total_us: f64,
}

impl Scratch {
    fn new() -> Self {
        Self {
            u32_a: vec![0; PIXELS],
            u32_b: Vec::new(),
            u8_a: Vec::new(),
            u8_b: Vec::new(),
            u8_c: Vec::new(),
            u8_d: Vec::new(),
            u8_e: Vec::new(),
            u8_f: Vec::new(),
            deque: Vec::with_capacity(WIDTH + 128),
        }
    }
}

fn percentile(mut values: Vec<f64>, p: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let index = ((values.len() - 1) as f64 * p + 0.5).floor() as usize;
    values[index.min(values.len() - 1)]
}

fn pin_to_cpu(cpu: usize) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    unsafe {
        if cpu >= u64::BITS as usize {
            return Err(format!("cpu index {cpu} is too large for simple affinity mask").into());
        }
        let mask = 1u64 << cpu;
        let rc = sched_setaffinity(0, std::mem::size_of_val(&mask), &mask);
        if rc != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = cpu;
        Err("cpu affinity is only implemented on linux".into())
    }
}

fn lock_memory_pages() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    unsafe {
        const MCL_CURRENT: i32 = 1;
        const MCL_FUTURE: i32 = 2;
        let rc = mlockall(MCL_CURRENT | MCL_FUTURE);
        if rc != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        Err("mlockall is only implemented on linux".into())
    }
}

fn cap_g5_frames(root: &str) -> Vec<FrameSpec> {
    let mut frames = Vec::new();
    for i in 1..=22 {
        let label = format!("cap{i:03}");
        frames.push(FrameSpec {
            path: format!("{root}/{label}.gray.raw"),
            label,
        });
    }
    for i in 1..=9 {
        let label = format!("g5-cap{i:03}");
        frames.push(FrameSpec {
            path: format!("{root}/{label}.gray.raw"),
            label,
        });
    }
    frames
}

fn parse_variant(name: &str) -> Option<Variant> {
    match name {
        "boxmean_k61_c9" => Some(Variant::BoxMean {
            kernel: 61,
            threshold: 9,
        }),
        "boxmean_k61_c6" => Some(Variant::BoxMean {
            kernel: 61,
            threshold: 6,
        }),
        "boxmean_k41_c8" => Some(Variant::BoxMean {
            kernel: 41,
            threshold: 8,
        }),
        "boxmean_k31_c6" => Some(Variant::BoxMean {
            kernel: 31,
            threshold: 6,
        }),
        "tilemax_t16_r2_thr12" => Some(Variant::TileMax {
            tile: 16,
            radius: 2,
            threshold: 12,
        }),
        "tilemax_t16_r3_thr12" => Some(Variant::TileMax {
            tile: 16,
            radius: 3,
            threshold: 12,
        }),
        "tilemax_t32_r1_thr12" => Some(Variant::TileMax {
            tile: 32,
            radius: 1,
            threshold: 12,
        }),
        "tilemax_t32_r2_thr12" => Some(Variant::TileMax {
            tile: 32,
            radius: 2,
            threshold: 12,
        }),
        "tilemax_t16_r2_thr12_neon_emit" => Some(Variant::TileMaxNeonEmit {
            tile: 16,
            radius: 2,
            threshold: 12,
        }),
        "tilemax_t16_r3_thr12_neon_emit" => Some(Variant::TileMaxNeonEmit {
            tile: 16,
            radius: 3,
            threshold: 12,
        }),
        "tilemax_t32_r1_thr12_neon_emit" => Some(Variant::TileMaxNeonEmit {
            tile: 32,
            radius: 1,
            threshold: 12,
        }),
        "tilemax_t32_r2_thr12_neon_emit" => Some(Variant::TileMaxNeonEmit {
            tile: 32,
            radius: 2,
            threshold: 12,
        }),
        "tilemean_t16_r2_thr6" => Some(Variant::TileMean {
            tile: 16,
            radius: 2,
            threshold: 6,
        }),
        "tilemean_t16_r2_thr8" => Some(Variant::TileMean {
            tile: 16,
            radius: 2,
            threshold: 8,
        }),
        "tilemean_t16_r2_thr8_neon_emit" => Some(Variant::TileMeanNeonEmit {
            tile: 16,
            radius: 2,
            threshold: 8,
        }),
        "tilemean_t16_r2_thr8_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 16,
            radius: 2,
            threshold: 8,
        }),
        "tilemean_t16_r2_thr10_neon_emit" => Some(Variant::TileMeanNeonEmit {
            tile: 16,
            radius: 2,
            threshold: 10,
        }),
        "tilemean_t16_r2_thr10_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 16,
            radius: 2,
            threshold: 10,
        }),
        "tilemean_t16_r2_thr12_neon_emit" => Some(Variant::TileMeanNeonEmit {
            tile: 16,
            radius: 2,
            threshold: 12,
        }),
        "tilemean_t16_r2_thr12_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 16,
            radius: 2,
            threshold: 12,
        }),
        "tilemean_t8_r3_thr6_neon_emit" => Some(Variant::TileMeanNeonEmit {
            tile: 8,
            radius: 3,
            threshold: 6,
        }),
        "tilemean_t24_r1_thr8_neon_emit" => Some(Variant::TileMeanNeonEmit {
            tile: 24,
            radius: 1,
            threshold: 8,
        }),
        "tilemean_t24_r1_thr8_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 24,
            radius: 1,
            threshold: 8,
        }),
        "tilemean_t24_r1_thr10_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 24,
            radius: 1,
            threshold: 10,
        }),
        "tilemean_t24_r1_thr12_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 24,
            radius: 1,
            threshold: 12,
        }),
        "tilemean_t32_r1_thr8_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 32,
            radius: 1,
            threshold: 8,
        }),
        "tilemean_t32_r1_thr8_range8_neon_emit_fast" => {
            Some(Variant::TileMeanNeonEmitFastRange {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 8,
            })
        }
        "tilemean_t32_r1_thr8_range12_neon_emit_fast" => {
            Some(Variant::TileMeanNeonEmitFastRange {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 12,
            })
        }
        "tilemean_t32_r1_thr8_range12_neon_rowemit_fast" => {
            Some(Variant::TileMeanNeonRowEmitFastRange {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 12,
            })
        }
        "tilemean_t32_r1_thr8_range12_neon_clearactive_fast" => {
            Some(Variant::TileMeanNeonClearActiveFastRange {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 12,
            })
        }
        "tilemean_t32_r1_thr8_range12_neon_bitpack_fast" => {
            Some(Variant::TileMeanNeonBitpackFastRange {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 12,
            })
        }
        "tilemean_t32_r1_thr8_range16_neon_emit_fast" => {
            Some(Variant::TileMeanNeonEmitFastRange {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 16,
            })
        }
        "tilemean_t32_r1_thr10_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 32,
            radius: 1,
            threshold: 10,
        }),
        "tilemean_t32_r1_thr12_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 32,
            radius: 1,
            threshold: 12,
        }),
        "tilemean_t48_r1_thr8_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 48,
            radius: 1,
            threshold: 8,
        }),
        "tilemean_t48_r1_thr10_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 48,
            radius: 1,
            threshold: 10,
        }),
        "tilemean_t64_r1_thr8_neon_emit_fast" => Some(Variant::TileMeanNeonEmitFast {
            tile: 64,
            radius: 1,
            threshold: 8,
        }),
        "tilemean_t32_r1_thr6" => Some(Variant::TileMean {
            tile: 32,
            radius: 1,
            threshold: 6,
        }),
        "downmax_bh_s4_k11_thr12" => Some(Variant::DownMaxBlackhat {
            scale: 4,
            kernel: 11,
            threshold: 12,
        }),
        "downmax_bh_s4_k15_thr12" => Some(Variant::DownMaxBlackhat {
            scale: 4,
            kernel: 15,
            threshold: 12,
        }),
        "downmax_bh_s8_k5_thr8" => Some(Variant::DownMaxBlackhat {
            scale: 8,
            kernel: 5,
            threshold: 8,
        }),
        "downmax_bh_s8_k7_thr8" => Some(Variant::DownMaxBlackhat {
            scale: 8,
            kernel: 7,
            threshold: 8,
        }),
        "downmax_bh_s8_k5_thr8_neon_emit" => Some(Variant::DownMaxBlackhatNeonEmit {
            scale: 8,
            kernel: 5,
            threshold: 8,
        }),
        "downmax_bh_s8_k7_thr8_neon_emit" => Some(Variant::DownMaxBlackhatNeonEmit {
            scale: 8,
            kernel: 7,
            threshold: 8,
        }),
        "downmean_bh_s4_k11_thr8" => Some(Variant::DownMeanBlackhat {
            scale: 4,
            kernel: 11,
            threshold: 8,
        }),
        "downmean_bh_s8_k7_thr6" => Some(Variant::DownMeanBlackhat {
            scale: 8,
            kernel: 7,
            threshold: 6,
        }),
        "downmean_bh_s8_k7_thr6_neon_emit" => Some(Variant::DownMeanBlackhatNeonEmit {
            scale: 8,
            kernel: 7,
            threshold: 6,
        }),
        "downmean_bh_s8_k7_thr10_neon_emit" => Some(Variant::DownMeanBlackhatNeonEmit {
            scale: 8,
            kernel: 7,
            threshold: 10,
        }),
        "downmean_bh_s8_k7_thr12_neon_emit" => Some(Variant::DownMeanBlackhatNeonEmit {
            scale: 8,
            kernel: 7,
            threshold: 12,
        }),
        "downmean_bh_s8_k7_thr14_neon_emit" => Some(Variant::DownMeanBlackhatNeonEmit {
            scale: 8,
            kernel: 7,
            threshold: 14,
        }),
        "shiftmax_d20_thr12" => Some(Variant::ShiftMax {
            distance: 20,
            threshold: 12,
        }),
        "shiftmax_d32_thr12" => Some(Variant::ShiftMax {
            distance: 32,
            threshold: 12,
        }),
        _ => None,
    }
}

fn default_variants() -> Vec<Variant> {
    [
        "tilemax_t16_r2_thr12",
        "tilemax_t16_r3_thr12",
        "tilemax_t32_r1_thr12",
        "tilemax_t32_r2_thr12",
        "tilemax_t16_r2_thr12_neon_emit",
        "tilemax_t16_r3_thr12_neon_emit",
        "tilemax_t32_r1_thr12_neon_emit",
        "tilemax_t32_r2_thr12_neon_emit",
        "tilemean_t16_r2_thr6",
        "tilemean_t16_r2_thr8",
        "tilemean_t16_r2_thr8_neon_emit",
        "tilemean_t16_r2_thr10_neon_emit",
        "tilemean_t16_r2_thr12_neon_emit",
        "tilemean_t8_r3_thr6_neon_emit",
        "tilemean_t24_r1_thr8_neon_emit",
        "tilemean_t32_r1_thr6",
        "downmax_bh_s4_k11_thr12",
        "downmax_bh_s4_k15_thr12",
        "downmax_bh_s8_k5_thr8",
        "downmax_bh_s8_k7_thr8",
        "downmax_bh_s8_k5_thr8_neon_emit",
        "downmax_bh_s8_k7_thr8_neon_emit",
        "downmean_bh_s4_k11_thr8",
        "downmean_bh_s8_k7_thr6",
        "downmean_bh_s8_k7_thr6_neon_emit",
        "downmean_bh_s8_k7_thr10_neon_emit",
        "downmean_bh_s8_k7_thr12_neon_emit",
        "downmean_bh_s8_k7_thr14_neon_emit",
        "boxmean_k61_c9",
        "boxmean_k61_c6",
        "boxmean_k41_c8",
        "boxmean_k31_c6",
        "shiftmax_d20_thr12",
        "shiftmax_d32_thr12",
    ]
    .iter()
    .filter_map(|name| parse_variant(name))
    .collect()
}

fn box_mean_count(src: &[u8], kernel: usize, threshold: i32, scratch: &mut Scratch) -> u64 {
    let radius = kernel / 2;
    let area = (kernel * kernel) as i32;
    let tmp = &mut scratch.u32_a[..PIXELS];

    for y in 0..HEIGHT {
        let row = y * WIDTH;
        let mut sum = 0u32;
        for dx in 0..kernel {
            let x = min(dx.saturating_sub(radius), WIDTH - 1);
            sum += src[row + x] as u32;
        }
        for x in 0..WIDTH {
            tmp[row + x] = sum;
            let remove_x = x.saturating_sub(radius);
            let add_x = min(x + radius + 1, WIDTH - 1);
            sum = sum + src[row + add_x] as u32 - src[row + remove_x] as u32;
        }
    }

    let mut count = 0u64;
    for x in 0..WIDTH {
        let mut sum = 0u32;
        for dy in 0..kernel {
            let y = min(dy.saturating_sub(radius), HEIGHT - 1);
            sum += tmp[y * WIDTH + x];
        }
        for y in 0..HEIGHT {
            let mean_scaled = sum as i32;
            let src_scaled = src[y * WIDTH + x] as i32 * area;
            if mean_scaled - src_scaled >= threshold * area {
                count += 1;
            }
            let remove_y = y.saturating_sub(radius);
            let add_y = min(y + radius + 1, HEIGHT - 1);
            sum = sum + tmp[add_y * WIDTH + x] - tmp[remove_y * WIDTH + x];
        }
    }
    count
}

fn tile_background_count(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: i16,
    use_mean: bool,
    scratch: &mut Scratch,
) -> u64 {
    let tw = (WIDTH + tile - 1) / tile;
    let th = (HEIGHT + tile - 1) / tile;
    let tiles = tw * th;
    scratch.u32_a.resize(tiles, 0);
    scratch.u32_b.resize(tiles, 0);

    if use_mean {
        scratch.u32_a.fill(0);
        scratch.u32_b.fill(0);
        for ty in 0..th {
            let y0 = ty * tile;
            let y1 = min(y0 + tile, HEIGHT);
            for tx in 0..tw {
                let x0 = tx * tile;
                let x1 = min(x0 + tile, WIDTH);
                let idx = ty * tw + tx;
                let mut sum = 0u32;
                let mut n = 0u32;
                for y in y0..y1 {
                    let row = y * WIDTH;
                    for x in x0..x1 {
                        sum += src[row + x] as u32;
                        n += 1;
                    }
                }
                scratch.u32_a[idx] = sum;
                scratch.u32_b[idx] = n;
            }
        }
        for idx in 0..tiles {
            let denom = scratch.u32_b[idx].max(1);
            scratch.u32_a[idx] = (scratch.u32_a[idx] + denom / 2) / denom;
        }
    } else {
        scratch.u32_a.fill(0);
        for ty in 0..th {
            let y0 = ty * tile;
            let y1 = min(y0 + tile, HEIGHT);
            for tx in 0..tw {
                let x0 = tx * tile;
                let x1 = min(x0 + tile, WIDTH);
                let mut tile_max = 0u32;
                for y in y0..y1 {
                    let row = y * WIDTH;
                    for x in x0..x1 {
                        let v = src[row + x] as u32;
                        if v > tile_max {
                            tile_max = v;
                        }
                    }
                }
                scratch.u32_a[ty * tw + tx] = tile_max;
            }
        }
    }

    scratch.u32_b.fill(0);
    for ty in 0..th {
        let y0 = ty.saturating_sub(radius);
        let y1 = min(ty + radius, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(radius);
            let x1 = min(tx + radius, tw - 1);
            let mut bg = if use_mean { 0u32 } else { 0u32 };
            let mut n = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    let v = scratch.u32_a[yy * tw + xx];
                    if use_mean {
                        bg += v;
                        n += 1;
                    } else if v > bg {
                        bg = v;
                    }
                }
            }
            if use_mean {
                bg = (bg + n / 2) / n.max(1);
            }
            scratch.u32_b[ty * tw + tx] = bg;
        }
    }

    let mut count = 0u64;
    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let bg = scratch.u32_b[ty * tw + tx] as i16;
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            for y in y0..y1 {
                let row = y * WIDTH;
                for x in x0..x1 {
                    if bg - src[row + x] as i16 >= threshold {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

#[cfg(target_arch = "aarch64")]
unsafe fn neon_tile_sum_u8(src: &[u8], x0: usize, x1: usize, y0: usize, y1: usize) -> u32 {
    use std::arch::aarch64::*;

    let mut sum = 0u32;
    let mut x = x0;
    while x + 16 <= x1 {
        let mut acc = vdupq_n_u16(0);
        for y in y0..y1 {
            let row = y * WIDTH;
            let v = vld1q_u8(src.as_ptr().add(row + x));
            acc = vpadalq_u8(acc, v);
        }
        sum = sum.saturating_add(vaddlvq_u16(acc) as u32);
        x += 16;
    }
    while x + 8 <= x1 {
        let mut acc = vdup_n_u16(0);
        for y in y0..y1 {
            let row = y * WIDTH;
            let v = vld1_u8(src.as_ptr().add(row + x));
            acc = vpadal_u8(acc, v);
        }
        sum = sum.saturating_add(vaddlv_u16(acc) as u32);
        x += 8;
    }
    if x < x1 {
        for y in y0..y1 {
            let row = y * WIDTH;
            let mut tail_x = x;
            while tail_x < x1 {
                sum = sum.saturating_add(src[row + tail_x] as u32);
                tail_x += 1;
            }
        }
    }
    sum
}

#[cfg(target_arch = "aarch64")]
unsafe fn neon_tile_stats_u8(
    src: &[u8],
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> (u32, u8, u8) {
    use std::arch::aarch64::*;

    let mut sum = 0u32;
    let mut min_value = u8::MAX;
    let mut max_value = 0u8;
    let mut x = x0;
    while x + 16 <= x1 {
        let mut sum_acc = vdupq_n_u16(0);
        let mut min_acc = vdupq_n_u8(u8::MAX);
        let mut max_acc = vdupq_n_u8(0);
        for y in y0..y1 {
            let row = y * WIDTH;
            let v = vld1q_u8(src.as_ptr().add(row + x));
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
            let row = y * WIDTH;
            let v = vld1_u8(src.as_ptr().add(row + x));
            sum_acc = vpadal_u8(sum_acc, v);
            min_acc = vmin_u8(min_acc, v);
            max_acc = vmax_u8(max_acc, v);
        }
        sum = sum.saturating_add(vaddlv_u16(sum_acc) as u32);
        min_value = min_value.min(vminv_u8(min_acc));
        max_value = max_value.max(vmaxv_u8(max_acc));
        x += 8;
    }
    if x < x1 {
        for y in y0..y1 {
            let row = y * WIDTH;
            let mut tail_x = x;
            while tail_x < x1 {
                let v = src[row + tail_x];
                sum = sum.saturating_add(v as u32);
                min_value = min_value.min(v);
                max_value = max_value.max(v);
                tail_x += 1;
            }
        }
    }
    (sum, min_value, max_value)
}

#[cfg(target_arch = "aarch64")]
unsafe fn neon_store_zero_u8(dst: *mut u8, len: usize) {
    use std::arch::aarch64::*;

    let z = vdupq_n_u8(0);
    let mut offset = 0usize;
    while offset + 16 <= len {
        vst1q_u8(dst.add(offset), z);
        offset += 16;
    }
    while offset < len {
        *dst.add(offset) = 0;
        offset += 1;
    }
}

#[cfg(target_arch = "aarch64")]
unsafe fn tile_max_neon_emit_count(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    use std::arch::aarch64::*;

    let tw = (WIDTH + tile - 1) / tile;
    let th = (HEIGHT + tile - 1) / tile;
    let tiles = tw * th;
    scratch.u32_a.resize(tiles, 0);
    scratch.u32_b.resize(tiles, 0);
    scratch.u8_e.resize(PIXELS, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            let mut acc = vdupq_n_u8(0);
            let mut tail_max = 0u8;
            for y in y0..y1 {
                let row = y * WIDTH;
                let mut x = x0;
                while x + 16 <= x1 {
                    let v = vld1q_u8(src.as_ptr().add(row + x));
                    acc = vmaxq_u8(acc, v);
                    x += 16;
                }
                while x < x1 {
                    tail_max = tail_max.max(src[row + x]);
                    x += 1;
                }
            }
            let lane_max = vmaxvq_u8(acc).max(tail_max);
            scratch.u32_a[ty * tw + tx] = lane_max as u32;
        }
    }

    for ty in 0..th {
        let y0 = ty.saturating_sub(radius);
        let y1 = min(ty + radius, th - 1);
        for tx in 0..tw {
            let x0 = tx.saturating_sub(radius);
            let x1 = min(tx + radius, tw - 1);
            let mut bg = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    bg = bg.max(scratch.u32_a[yy * tw + xx]);
                }
            }
            scratch.u32_b[ty * tw + tx] = bg;
        }
    }

    let mut count = 0u64;
    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let bg = scratch.u32_b[ty * tw + tx];
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            if bg < threshold as u32 {
                for y in y0..y1 {
                    neon_store_zero_u8(scratch.u8_e.as_mut_ptr().add(y * WIDTH + x0), x1 - x0);
                }
                continue;
            }
            let cutoff = (bg - threshold as u32) as u8;
            let cutv = vdupq_n_u8(cutoff);
            for y in y0..y1 {
                let row = y * WIDTH;
                let mut x = x0;
                while x + 16 <= x1 {
                    let v = vld1q_u8(src.as_ptr().add(row + x));
                    let mask = vcleq_u8(v, cutv);
                    vst1q_u8(scratch.u8_e.as_mut_ptr().add(row + x), mask);
                    count += vaddvq_u8(vshrq_n_u8::<7>(mask)) as u64;
                    x += 16;
                }
                while x < x1 {
                    let on = src[row + x] <= cutoff;
                    scratch.u8_e[row + x] = if on { 255 } else { 0 };
                    count += on as u64;
                    x += 1;
                }
            }
        }
    }

    count
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_max_neon_emit_count(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    tile_background_count(src, tile, radius, threshold as i16, false, scratch)
}

#[cfg(target_arch = "aarch64")]
fn tile_max_neon_emit_count_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    unsafe { tile_max_neon_emit_count(src, tile, radius, threshold, scratch) }
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_max_neon_emit_count_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    tile_max_neon_emit_count(src, tile, radius, threshold, scratch)
}

#[cfg(target_arch = "aarch64")]
unsafe fn tile_mean_neon_emit_count(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    use std::arch::aarch64::*;

    let tw = (WIDTH + tile - 1) / tile;
    let th = (HEIGHT + tile - 1) / tile;
    let tiles = tw * th;
    scratch.u32_a.resize(tiles, 0);
    scratch.u32_b.resize(tiles, 0);
    scratch.u8_e.resize(PIXELS, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            let sum = neon_tile_sum_u8(src, x0, x1, y0, y1);
            let n = (y1 - y0).saturating_mul(x1 - x0) as u32;
            scratch.u32_a[ty * tw + tx] = (sum + n / 2) / n.max(1);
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
                    sum += scratch.u32_a[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.u32_b[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    let mut count = 0u64;
    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let bg = scratch.u32_b[ty * tw + tx];
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            if bg < threshold as u32 {
                for y in y0..y1 {
                    neon_store_zero_u8(scratch.u8_e.as_mut_ptr().add(y * WIDTH + x0), x1 - x0);
                }
                continue;
            }
            let cutoff = (bg - threshold as u32) as u8;
            let cutv = vdupq_n_u8(cutoff);
            for y in y0..y1 {
                let row = y * WIDTH;
                let mut x = x0;
                while x + 16 <= x1 {
                    let v = vld1q_u8(src.as_ptr().add(row + x));
                    let mask = vcleq_u8(v, cutv);
                    vst1q_u8(scratch.u8_e.as_mut_ptr().add(row + x), mask);
                    count += vaddvq_u8(vshrq_n_u8::<7>(mask)) as u64;
                    x += 16;
                }
                while x < x1 {
                    let on = src[row + x] <= cutoff;
                    scratch.u8_e[row + x] = if on { 255 } else { 0 };
                    count += on as u64;
                    x += 1;
                }
            }
        }
    }

    count
}

#[cfg(target_arch = "aarch64")]
unsafe fn tile_mean_neon_emit_fast(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    use std::arch::aarch64::*;

    let tw = (WIDTH + tile - 1) / tile;
    let th = (HEIGHT + tile - 1) / tile;
    let tiles = tw * th;
    scratch.u32_a.resize(tiles, 0);
    scratch.u32_b.resize(tiles, 0);
    scratch.u8_e.resize(PIXELS, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            let sum = neon_tile_sum_u8(src, x0, x1, y0, y1);
            let n = (y1 - y0).saturating_mul(x1 - x0) as u32;
            scratch.u32_a[ty * tw + tx] = (sum + n / 2) / n.max(1);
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
                    sum += scratch.u32_a[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.u32_b[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let bg = scratch.u32_b[ty * tw + tx];
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            if bg < threshold as u32 {
                for y in y0..y1 {
                    neon_store_zero_u8(scratch.u8_e.as_mut_ptr().add(y * WIDTH + x0), x1 - x0);
                }
                continue;
            }
            let cutoff = (bg - threshold as u32) as u8;
            let cutv = vdupq_n_u8(cutoff);
            for y in y0..y1 {
                let row = y * WIDTH;
                let mut x = x0;
                while x + 16 <= x1 {
                    let v = vld1q_u8(src.as_ptr().add(row + x));
                    let mask = vcleq_u8(v, cutv);
                    vst1q_u8(scratch.u8_e.as_mut_ptr().add(row + x), mask);
                    x += 16;
                }
                while x < x1 {
                    let on = src[row + x] <= cutoff;
                    scratch.u8_e[row + x] = if on { 255 } else { 0 };
                    x += 1;
                }
            }
        }
    }

    std::hint::black_box(&scratch.u8_e);
    let mut checksum = 0u64;
    let mut i = 0usize;
    while i < PIXELS {
        checksum = checksum.wrapping_add(scratch.u8_e[i] as u64);
        i += 4096;
    }
    checksum
}

#[cfg(target_arch = "aarch64")]
unsafe fn tile_mean_neon_emit_fast_range(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    use std::arch::aarch64::*;

    let tw = (WIDTH + tile - 1) / tile;
    let th = (HEIGHT + tile - 1) / tile;
    let tiles = tw * th;
    scratch.u32_a.resize(tiles, 0);
    scratch.u32_b.resize(tiles, 0);
    scratch.u8_a.resize(tiles, 0);
    scratch.u8_e.resize(PIXELS, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            let (sum, tile_min, tile_max) = neon_tile_stats_u8(src, x0, x1, y0, y1);
            let n = (y1 - y0).saturating_mul(x1 - x0) as u32;
            let index = ty * tw + tx;
            scratch.u32_a[index] = (sum + n / 2) / n.max(1);
            scratch.u8_a[index] = tile_max.saturating_sub(tile_min);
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
                    sum += scratch.u32_a[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.u32_b[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let tile_index = ty * tw + tx;
            let bg = scratch.u32_b[tile_index];
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            if scratch.u8_a[tile_index] < min_range || bg < threshold as u32 {
                for y in y0..y1 {
                    neon_store_zero_u8(scratch.u8_e.as_mut_ptr().add(y * WIDTH + x0), x1 - x0);
                }
                continue;
            }
            let cutoff = (bg - threshold as u32) as u8;
            let cutv = vdupq_n_u8(cutoff);
            for y in y0..y1 {
                let row = y * WIDTH;
                let mut x = x0;
                while x + 16 <= x1 {
                    let v = vld1q_u8(src.as_ptr().add(row + x));
                    let mask = vcleq_u8(v, cutv);
                    vst1q_u8(scratch.u8_e.as_mut_ptr().add(row + x), mask);
                    x += 16;
                }
                while x < x1 {
                    let on = src[row + x] <= cutoff;
                    scratch.u8_e[row + x] = if on { 255 } else { 0 };
                    x += 1;
                }
            }
        }
    }

    std::hint::black_box(&scratch.u8_e);
    let mut checksum = 0u64;
    let mut i = 0usize;
    while i < PIXELS {
        checksum = checksum.wrapping_add(scratch.u8_e[i] as u64);
        i += 4096;
    }
    checksum
}

#[cfg(target_arch = "aarch64")]
unsafe fn tile_mean_neon_row_emit_fast_range(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    use std::arch::aarch64::*;

    let tw = (WIDTH + tile - 1) / tile;
    let th = (HEIGHT + tile - 1) / tile;
    let tiles = tw * th;
    scratch.u32_a.resize(tiles, 0);
    scratch.u32_b.resize(tiles, 0);
    scratch.u8_a.resize(tiles, 0);
    scratch.u8_e.resize(PIXELS, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            let (sum, tile_min, tile_max) = neon_tile_stats_u8(src, x0, x1, y0, y1);
            let n = (y1 - y0).saturating_mul(x1 - x0) as u32;
            let index = ty * tw + tx;
            scratch.u32_a[index] = (sum + n / 2) / n.max(1);
            scratch.u8_a[index] = tile_max.saturating_sub(tile_min);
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
                    sum += scratch.u32_a[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.u32_b[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for y in y0..y1 {
            let row = y * WIDTH;
            for tx in 0..tw {
                let tile_index = ty * tw + tx;
                let bg = scratch.u32_b[tile_index];
                let x0 = tx * tile;
                let x1 = min(x0 + tile, WIDTH);
                if scratch.u8_a[tile_index] < min_range || bg < threshold as u32 {
                    neon_store_zero_u8(scratch.u8_e.as_mut_ptr().add(row + x0), x1 - x0);
                    continue;
                }
                let cutoff = (bg - threshold as u32) as u8;
                let cutv = vdupq_n_u8(cutoff);
                let mut x = x0;
                while x + 16 <= x1 {
                    let v = vld1q_u8(src.as_ptr().add(row + x));
                    let mask = vcleq_u8(v, cutv);
                    vst1q_u8(scratch.u8_e.as_mut_ptr().add(row + x), mask);
                    x += 16;
                }
                while x < x1 {
                    let on = src[row + x] <= cutoff;
                    scratch.u8_e[row + x] = if on { 255 } else { 0 };
                    x += 1;
                }
            }
        }
    }

    std::hint::black_box(&scratch.u8_e);
    let mut checksum = 0u64;
    let mut i = 0usize;
    while i < PIXELS {
        checksum = checksum.wrapping_add(scratch.u8_e[i] as u64);
        i += 4096;
    }
    checksum
}

#[cfg(target_arch = "aarch64")]
unsafe fn tile_mean_neon_clear_active_fast_range(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    use std::arch::aarch64::*;

    let tw = (WIDTH + tile - 1) / tile;
    let th = (HEIGHT + tile - 1) / tile;
    let tiles = tw * th;
    scratch.u32_a.resize(tiles, 0);
    scratch.u32_b.resize(tiles, 0);
    scratch.u8_a.resize(tiles, 0);
    scratch.u8_e.resize(PIXELS, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            let (sum, tile_min, tile_max) = neon_tile_stats_u8(src, x0, x1, y0, y1);
            let n = (y1 - y0).saturating_mul(x1 - x0) as u32;
            let index = ty * tw + tx;
            scratch.u32_a[index] = (sum + n / 2) / n.max(1);
            scratch.u8_a[index] = tile_max.saturating_sub(tile_min);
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
                    sum += scratch.u32_a[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.u32_b[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    std::ptr::write_bytes(scratch.u8_e.as_mut_ptr(), 0, PIXELS);
    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let tile_index = ty * tw + tx;
            let bg = scratch.u32_b[tile_index];
            if scratch.u8_a[tile_index] < min_range || bg < threshold as u32 {
                continue;
            }
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            let cutoff = (bg - threshold as u32) as u8;
            let cutv = vdupq_n_u8(cutoff);
            for y in y0..y1 {
                let row = y * WIDTH;
                let mut x = x0;
                while x + 16 <= x1 {
                    let v = vld1q_u8(src.as_ptr().add(row + x));
                    let mask = vcleq_u8(v, cutv);
                    vst1q_u8(scratch.u8_e.as_mut_ptr().add(row + x), mask);
                    x += 16;
                }
                while x < x1 {
                    let on = src[row + x] <= cutoff;
                    scratch.u8_e[row + x] = if on { 255 } else { 0 };
                    x += 1;
                }
            }
        }
    }

    std::hint::black_box(&scratch.u8_e);
    let mut checksum = 0u64;
    let mut i = 0usize;
    while i < PIXELS {
        checksum = checksum.wrapping_add(scratch.u8_e[i] as u64);
        i += 4096;
    }
    checksum
}

#[cfg(target_arch = "aarch64")]
unsafe fn tile_mean_neon_emit_fast_range_profile(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut Scratch,
) -> (u64, StageTiming) {
    use std::arch::aarch64::*;

    let total_start = Instant::now();
    let tw = (WIDTH + tile - 1) / tile;
    let th = (HEIGHT + tile - 1) / tile;
    let tiles = tw * th;
    scratch.u32_a.resize(tiles, 0);
    scratch.u32_b.resize(tiles, 0);
    scratch.u8_a.resize(tiles, 0);
    scratch.u8_e.resize(PIXELS, 0);

    let stage_start = Instant::now();
    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            let (sum, tile_min, tile_max) = neon_tile_stats_u8(src, x0, x1, y0, y1);
            let n = (y1 - y0).saturating_mul(x1 - x0) as u32;
            let index = ty * tw + tx;
            scratch.u32_a[index] = (sum + n / 2) / n.max(1);
            scratch.u8_a[index] = tile_max.saturating_sub(tile_min);
        }
    }
    let tile_stats_us = stage_start.elapsed().as_secs_f64() * 1_000_000.0;

    let stage_start = Instant::now();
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
                    sum += scratch.u32_a[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.u32_b[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }
    let background_us = stage_start.elapsed().as_secs_f64() * 1_000_000.0;

    let stage_start = Instant::now();
    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let tile_index = ty * tw + tx;
            let bg = scratch.u32_b[tile_index];
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            if scratch.u8_a[tile_index] < min_range || bg < threshold as u32 {
                for y in y0..y1 {
                    neon_store_zero_u8(scratch.u8_e.as_mut_ptr().add(y * WIDTH + x0), x1 - x0);
                }
                continue;
            }
            let cutoff = (bg - threshold as u32) as u8;
            let cutv = vdupq_n_u8(cutoff);
            for y in y0..y1 {
                let row = y * WIDTH;
                let mut x = x0;
                while x + 16 <= x1 {
                    let v = vld1q_u8(src.as_ptr().add(row + x));
                    let mask = vcleq_u8(v, cutv);
                    vst1q_u8(scratch.u8_e.as_mut_ptr().add(row + x), mask);
                    x += 16;
                }
                while x < x1 {
                    let on = src[row + x] <= cutoff;
                    scratch.u8_e[row + x] = if on { 255 } else { 0 };
                    x += 1;
                }
            }
        }
    }
    let emit_us = stage_start.elapsed().as_secs_f64() * 1_000_000.0;

    std::hint::black_box(&scratch.u8_e);
    let mut checksum = 0u64;
    let mut i = 0usize;
    while i < PIXELS {
        checksum = checksum.wrapping_add(scratch.u8_e[i] as u64);
        i += 4096;
    }
    let total_us = total_start.elapsed().as_secs_f64() * 1_000_000.0;
    (
        checksum,
        StageTiming {
            tile_stats_us,
            background_us,
            emit_us,
            total_us,
        },
    )
}

#[cfg(target_arch = "aarch64")]
unsafe fn tile_mean_neon_bitpack_fast_range(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    use std::arch::aarch64::*;

    let tw = (WIDTH + tile - 1) / tile;
    let th = (HEIGHT + tile - 1) / tile;
    let tiles = tw * th;
    let bit_stride = WIDTH.div_ceil(8);
    let bit_pixels = bit_stride * HEIGHT;
    scratch.u32_a.resize(tiles, 0);
    scratch.u32_b.resize(tiles, 0);
    scratch.u8_a.resize(tiles, 0);
    scratch.u8_e.resize(bit_pixels, 0);

    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            let (sum, tile_min, tile_max) = neon_tile_stats_u8(src, x0, x1, y0, y1);
            let n = (y1 - y0).saturating_mul(x1 - x0) as u32;
            let index = ty * tw + tx;
            scratch.u32_a[index] = (sum + n / 2) / n.max(1);
            scratch.u8_a[index] = tile_max.saturating_sub(tile_min);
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
                    sum += scratch.u32_a[yy * tw + xx];
                    n += 1;
                }
            }
            scratch.u32_b[ty * tw + tx] = (sum + n / 2) / n.max(1);
        }
    }

    let weights_arr = [1u8, 2, 4, 8, 16, 32, 64, 128];
    let weights = vld1_u8(weights_arr.as_ptr());
    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = min(y0 + tile, HEIGHT);
        for tx in 0..tw {
            let tile_index = ty * tw + tx;
            let bg = scratch.u32_b[tile_index];
            let x0 = tx * tile;
            let x1 = min(x0 + tile, WIDTH);
            if scratch.u8_a[tile_index] < min_range || bg < threshold as u32 {
                for y in y0..y1 {
                    let out = y * bit_stride + x0 / 8;
                    std::ptr::write_bytes(
                        scratch.u8_e.as_mut_ptr().add(out),
                        0,
                        (x1 - x0).div_ceil(8),
                    );
                }
                continue;
            }
            let cutoff = (bg - threshold as u32) as u8;
            let cutv = vdupq_n_u8(cutoff);
            for y in y0..y1 {
                let row = y * WIDTH;
                let out_row = y * bit_stride;
                let mut x = x0;
                while x + 16 <= x1 {
                    let v = vld1q_u8(src.as_ptr().add(row + x));
                    let mask = vshrq_n_u8::<7>(vcleq_u8(v, cutv));
                    let lo = vmul_u8(vget_low_u8(mask), weights);
                    let hi = vmul_u8(vget_high_u8(mask), weights);
                    scratch.u8_e[out_row + x / 8] = vaddv_u8(lo);
                    scratch.u8_e[out_row + x / 8 + 1] = vaddv_u8(hi);
                    x += 16;
                }
                while x < x1 {
                    let end = min(x + 8, x1);
                    let mut byte = 0u8;
                    let mut bit = 0u8;
                    while x < end {
                        if src[row + x] <= cutoff {
                            byte |= 1u8 << bit;
                        }
                        bit += 1;
                        x += 1;
                    }
                    scratch.u8_e[out_row + (end - usize::from(bit)) / 8] = byte;
                }
            }
        }
    }

    std::hint::black_box(&scratch.u8_e);
    let mut checksum = 0u64;
    let mut i = 0usize;
    while i < bit_pixels {
        checksum = checksum.wrapping_add(scratch.u8_e[i] as u64);
        i += 512;
    }
    checksum
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_mean_neon_emit_fast(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    tile_background_count(src, tile, radius, threshold as i16, true, scratch)
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_mean_neon_emit_count(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    tile_background_count(src, tile, radius, threshold as i16, true, scratch)
}

#[cfg(target_arch = "aarch64")]
fn tile_mean_neon_emit_count_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    unsafe { tile_mean_neon_emit_count(src, tile, radius, threshold, scratch) }
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_mean_neon_emit_count_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    tile_mean_neon_emit_count(src, tile, radius, threshold, scratch)
}

#[cfg(target_arch = "aarch64")]
fn tile_mean_neon_emit_fast_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    unsafe { tile_mean_neon_emit_fast(src, tile, radius, threshold, scratch) }
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_mean_neon_emit_fast_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    scratch: &mut Scratch,
) -> u64 {
    tile_mean_neon_emit_fast(src, tile, radius, threshold, scratch)
}

#[cfg(target_arch = "aarch64")]
fn tile_mean_neon_emit_fast_range_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    unsafe { tile_mean_neon_emit_fast_range(src, tile, radius, threshold, min_range, scratch) }
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_mean_neon_emit_fast_range_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    _min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    tile_background_count(src, tile, radius, threshold as i16, true, scratch)
}

#[cfg(target_arch = "aarch64")]
fn tile_mean_neon_row_emit_fast_range_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    unsafe { tile_mean_neon_row_emit_fast_range(src, tile, radius, threshold, min_range, scratch) }
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_mean_neon_row_emit_fast_range_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    _min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    tile_background_count(src, tile, radius, threshold as i16, true, scratch)
}

#[cfg(target_arch = "aarch64")]
fn tile_mean_neon_clear_active_fast_range_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    unsafe {
        tile_mean_neon_clear_active_fast_range(src, tile, radius, threshold, min_range, scratch)
    }
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_mean_neon_clear_active_fast_range_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    _min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    tile_background_count(src, tile, radius, threshold as i16, true, scratch)
}

#[cfg(target_arch = "aarch64")]
fn tile_mean_neon_emit_fast_range_profile_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut Scratch,
) -> Option<(u64, StageTiming)> {
    Some(unsafe {
        tile_mean_neon_emit_fast_range_profile(src, tile, radius, threshold, min_range, scratch)
    })
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_mean_neon_emit_fast_range_profile_safe(
    _src: &[u8],
    _tile: usize,
    _radius: usize,
    _threshold: u8,
    _min_range: u8,
    _scratch: &mut Scratch,
) -> Option<(u64, StageTiming)> {
    None
}

#[cfg(target_arch = "aarch64")]
fn tile_mean_neon_bitpack_fast_range_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    unsafe { tile_mean_neon_bitpack_fast_range(src, tile, radius, threshold, min_range, scratch) }
}

#[cfg(not(target_arch = "aarch64"))]
fn tile_mean_neon_bitpack_fast_range_safe(
    src: &[u8],
    tile: usize,
    radius: usize,
    threshold: u8,
    _min_range: u8,
    scratch: &mut Scratch,
) -> u64 {
    tile_background_count(src, tile, radius, threshold as i16, true, scratch)
}

fn filter_line(
    src: &[u8],
    n: usize,
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    radius: isize,
    want_max: bool,
    deque: &mut Vec<usize>,
) {
    deque.clear();
    let mut head = 0usize;
    let last = n.saturating_sub(1) as isize;
    for i in -radius..(n as isize + radius) {
        let sample = min(max(i, 0), last) as usize;
        let value = src[sample * src_stride];
        while deque.len() > head {
            let back = *deque.last().unwrap();
            let back_value = src[back * src_stride];
            let keep_back = if want_max {
                back_value > value
            } else {
                back_value < value
            };
            if keep_back {
                break;
            }
            deque.pop();
        }
        deque.push(sample);

        let expired_before = i - 2 * radius;
        while deque.len() > head && (deque[head] as isize) < expired_before {
            head += 1;
        }

        let out = i - radius;
        if out >= 0 && out < n as isize {
            dst[out as usize * dst_stride] = src[deque[head] * src_stride];
        }

        if head > 256 && head * 2 > deque.len() {
            deque.drain(0..head);
            head = 0;
        }
    }
}

fn horizontal_filter(
    src: &[u8],
    dst: &mut [u8],
    width: usize,
    height: usize,
    radius: isize,
    want_max: bool,
    deque: &mut Vec<usize>,
) {
    for y in 0..height {
        let row = y * width;
        filter_line(
            &src[row..row + width],
            width,
            1,
            &mut dst[row..row + width],
            1,
            radius,
            want_max,
            deque,
        );
    }
}

fn vertical_filter(
    src: &[u8],
    dst: &mut [u8],
    width: usize,
    height: usize,
    radius: isize,
    want_max: bool,
    deque: &mut Vec<usize>,
) {
    for x in 0..width {
        filter_line(
            &src[x..],
            height,
            width,
            &mut dst[x..],
            width,
            radius,
            want_max,
            deque,
        );
    }
}

fn downsample(src: &[u8], scale: usize, use_mean: bool, scratch: &mut Scratch) -> (usize, usize) {
    let lw = WIDTH / scale;
    let lh = HEIGHT / scale;
    let lp = lw * lh;
    scratch.u8_a.resize(lp, 0);
    scratch.u32_a.resize(lp, 0);
    scratch.u32_b.resize(lp, 0);
    scratch.u8_a.fill(0);
    scratch.u32_a.fill(0);
    scratch.u32_b.fill(0);
    for y in 0..HEIGHT {
        let ly = min(y / scale, lh - 1);
        let row = y * WIDTH;
        for x in 0..WIDTH {
            let idx = ly * lw + min(x / scale, lw - 1);
            let v = src[row + x];
            if use_mean {
                scratch.u32_a[idx] += v as u32;
                scratch.u32_b[idx] += 1;
            } else if v > scratch.u8_a[idx] {
                scratch.u8_a[idx] = v;
            }
        }
    }
    if use_mean {
        for idx in 0..lp {
            let denom = scratch.u32_b[idx].max(1);
            scratch.u8_a[idx] = ((scratch.u32_a[idx] + denom / 2) / denom) as u8;
        }
    }
    (lw, lh)
}

fn downsample_blackhat_count(
    src: &[u8],
    scale: usize,
    kernel: usize,
    threshold: i16,
    use_mean: bool,
    scratch: &mut Scratch,
) -> u64 {
    let (lw, lh) = downsample(src, scale, use_mean, scratch);
    let lp = lw * lh;
    scratch.u8_b.resize(lp, 0);
    scratch.u8_c.resize(lp, 0);
    scratch.u8_d.resize(lp, 0);
    scratch.u8_e.resize(lp, 0);
    let radius = (kernel / 2) as isize;

    horizontal_filter(
        &scratch.u8_a,
        &mut scratch.u8_b,
        lw,
        lh,
        radius,
        true,
        &mut scratch.deque,
    );
    vertical_filter(
        &scratch.u8_b,
        &mut scratch.u8_c,
        lw,
        lh,
        radius,
        true,
        &mut scratch.deque,
    );
    horizontal_filter(
        &scratch.u8_c,
        &mut scratch.u8_d,
        lw,
        lh,
        radius,
        false,
        &mut scratch.deque,
    );
    vertical_filter(
        &scratch.u8_d,
        &mut scratch.u8_e,
        lw,
        lh,
        radius,
        false,
        &mut scratch.deque,
    );

    let mut count = 0u64;
    for y in 0..HEIGHT {
        let ly = min(y / scale, lh - 1);
        let row = y * WIDTH;
        for x in 0..WIDTH {
            let bg = scratch.u8_e[ly * lw + min(x / scale, lw - 1)] as i16;
            if bg - src[row + x] as i16 >= threshold {
                count += 1;
            }
        }
    }
    count
}

#[cfg(target_arch = "aarch64")]
unsafe fn downsample8_blackhat_neon_emit_count(
    src: &[u8],
    kernel: usize,
    threshold: u8,
    use_mean: bool,
    scratch: &mut Scratch,
) -> u64 {
    use std::arch::aarch64::*;

    let scale = 8usize;
    let lw = WIDTH / scale;
    let lh = HEIGHT / scale;
    let lp = lw * lh;
    scratch.u8_a.resize(lp, 0);
    scratch.u8_b.resize(lp, 0);
    scratch.u8_c.resize(lp, 0);
    scratch.u8_d.resize(lp, 0);
    scratch.u8_e.resize(lp, 0);
    scratch.u8_f.resize(PIXELS, 0);

    for ly in 0..lh {
        let y0 = ly * scale;
        for lx in 0..lw {
            let x0 = lx * scale;
            let out = ly * lw + lx;
            if use_mean {
                let mut sum = 0u32;
                for yy in 0..scale {
                    let v = vld1_u8(src.as_ptr().add((y0 + yy) * WIDTH + x0));
                    sum += vaddlv_u8(v) as u32;
                }
                scratch.u8_a[out] = ((sum + 32) / 64) as u8;
            } else {
                let mut acc = vdup_n_u8(0);
                for yy in 0..scale {
                    let v = vld1_u8(src.as_ptr().add((y0 + yy) * WIDTH + x0));
                    acc = vmax_u8(acc, v);
                }
                scratch.u8_a[out] = vmaxv_u8(acc);
            }
        }
    }

    let radius = (kernel / 2) as isize;
    horizontal_filter(
        &scratch.u8_a,
        &mut scratch.u8_b,
        lw,
        lh,
        radius,
        true,
        &mut scratch.deque,
    );
    vertical_filter(
        &scratch.u8_b,
        &mut scratch.u8_c,
        lw,
        lh,
        radius,
        true,
        &mut scratch.deque,
    );
    horizontal_filter(
        &scratch.u8_c,
        &mut scratch.u8_d,
        lw,
        lh,
        radius,
        false,
        &mut scratch.deque,
    );
    vertical_filter(
        &scratch.u8_d,
        &mut scratch.u8_e,
        lw,
        lh,
        radius,
        false,
        &mut scratch.deque,
    );

    let mut count = 0u64;
    let out_ptr = scratch.u8_f.as_mut_ptr();
    for ly in 0..lh {
        let y0 = ly * scale;
        for lx in 0..lw {
            let bg = scratch.u8_e[ly * lw + lx] as u32;
            let x0 = lx * scale;
            if bg < threshold as u32 {
                for yy in 0..scale {
                    std::ptr::write_bytes(out_ptr.add((y0 + yy) * WIDTH + x0), 0, scale);
                }
                continue;
            }
            let cutoff = (bg - threshold as u32) as u8;
            let cutv = vdup_n_u8(cutoff);
            for yy in 0..scale {
                let row = (y0 + yy) * WIDTH + x0;
                let v = vld1_u8(src.as_ptr().add(row));
                let mask = vcle_u8(v, cutv);
                vst1_u8(out_ptr.add(row), mask);
                count += vaddv_u8(vshr_n_u8::<7>(mask)) as u64;
            }
        }
    }

    count
}

#[cfg(not(target_arch = "aarch64"))]
fn downsample8_blackhat_neon_emit_count(
    src: &[u8],
    kernel: usize,
    threshold: u8,
    use_mean: bool,
    scratch: &mut Scratch,
) -> u64 {
    downsample_blackhat_count(src, 8, kernel, threshold as i16, use_mean, scratch)
}

#[cfg(target_arch = "aarch64")]
fn downsample_blackhat_neon_emit_count_safe(
    src: &[u8],
    scale: usize,
    kernel: usize,
    threshold: u8,
    use_mean: bool,
    scratch: &mut Scratch,
) -> u64 {
    if scale == 8 {
        unsafe { downsample8_blackhat_neon_emit_count(src, kernel, threshold, use_mean, scratch) }
    } else {
        downsample_blackhat_count(src, scale, kernel, threshold as i16, use_mean, scratch)
    }
}

#[cfg(not(target_arch = "aarch64"))]
fn downsample_blackhat_neon_emit_count_safe(
    src: &[u8],
    scale: usize,
    kernel: usize,
    threshold: u8,
    use_mean: bool,
    scratch: &mut Scratch,
) -> u64 {
    if scale == 8 {
        downsample8_blackhat_neon_emit_count(src, kernel, threshold, use_mean, scratch)
    } else {
        downsample_blackhat_count(src, scale, kernel, threshold as i16, use_mean, scratch)
    }
}

fn shiftmax_count(src: &[u8], distance: usize, threshold: i16) -> u64 {
    let d = distance;
    let mut count = 0u64;
    for y in 0..HEIGHT {
        let yu = y.saturating_sub(d);
        let yd = min(y + d, HEIGHT - 1);
        let row = y * WIDTH;
        let row_u = yu * WIDTH;
        let row_d = yd * WIDTH;
        for x in 0..WIDTH {
            let xl = x.saturating_sub(d);
            let xr = min(x + d, WIDTH - 1);
            let mut bg = src[row + xl].max(src[row + xr]);
            bg = bg.max(src[row_u + x]);
            bg = bg.max(src[row_d + x]);
            bg = bg.max(src[row_u + xl]);
            bg = bg.max(src[row_u + xr]);
            bg = bg.max(src[row_d + xl]);
            bg = bg.max(src[row_d + xr]);
            if bg as i16 - src[row + x] as i16 >= threshold {
                count += 1;
            }
        }
    }
    count
}

fn run_variant(src: &[u8], variant: Variant, scratch: &mut Scratch) -> u64 {
    match variant {
        Variant::BoxMean { kernel, threshold } => box_mean_count(src, kernel, threshold, scratch),
        Variant::TileMax {
            tile,
            radius,
            threshold,
        } => tile_background_count(src, tile, radius, threshold, false, scratch),
        Variant::TileMaxNeonEmit {
            tile,
            radius,
            threshold,
        } => tile_max_neon_emit_count_safe(src, tile, radius, threshold, scratch),
        Variant::TileMean {
            tile,
            radius,
            threshold,
        } => tile_background_count(src, tile, radius, threshold, true, scratch),
        Variant::TileMeanNeonEmit {
            tile,
            radius,
            threshold,
        } => tile_mean_neon_emit_count_safe(src, tile, radius, threshold, scratch),
        Variant::TileMeanNeonEmitFast {
            tile,
            radius,
            threshold,
        } => tile_mean_neon_emit_fast_safe(src, tile, radius, threshold, scratch),
        Variant::TileMeanNeonEmitFastRange {
            tile,
            radius,
            threshold,
            min_range,
        } => tile_mean_neon_emit_fast_range_safe(
            src, tile, radius, threshold, min_range, scratch,
        ),
        Variant::TileMeanNeonRowEmitFastRange {
            tile,
            radius,
            threshold,
            min_range,
        } => tile_mean_neon_row_emit_fast_range_safe(
            src, tile, radius, threshold, min_range, scratch,
        ),
        Variant::TileMeanNeonClearActiveFastRange {
            tile,
            radius,
            threshold,
            min_range,
        } => tile_mean_neon_clear_active_fast_range_safe(
            src, tile, radius, threshold, min_range, scratch,
        ),
        Variant::TileMeanNeonBitpackFastRange {
            tile,
            radius,
            threshold,
            min_range,
        } => tile_mean_neon_bitpack_fast_range_safe(
            src, tile, radius, threshold, min_range, scratch,
        ),
        Variant::DownMaxBlackhat {
            scale,
            kernel,
            threshold,
        } => downsample_blackhat_count(src, scale, kernel, threshold, false, scratch),
        Variant::DownMaxBlackhatNeonEmit {
            scale,
            kernel,
            threshold,
        } => downsample_blackhat_neon_emit_count_safe(src, scale, kernel, threshold, false, scratch),
        Variant::DownMeanBlackhat {
            scale,
            kernel,
            threshold,
        } => downsample_blackhat_count(src, scale, kernel, threshold, true, scratch),
        Variant::DownMeanBlackhatNeonEmit {
            scale,
            kernel,
            threshold,
        } => downsample_blackhat_neon_emit_count_safe(src, scale, kernel, threshold, true, scratch),
        Variant::ShiftMax {
            distance,
            threshold,
        } => shiftmax_count(src, distance, threshold),
    }
}

fn run_variant_profile(
    src: &[u8],
    variant: Variant,
    scratch: &mut Scratch,
) -> Option<(u64, StageTiming)> {
    match variant {
        Variant::TileMeanNeonEmitFastRange {
            tile,
            radius,
            threshold,
            min_range,
        } => tile_mean_neon_emit_fast_range_profile_safe(
            src, tile, radius, threshold, min_range, scratch,
        ),
        _ => None,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut root = "/var/lib/helios/eidos-opencv-neon/eidos/stills/local78_20260605".to_string();
    let mut repeats = 50usize;
    let mut requested = Vec::<Variant>::new();
    let mut per_frame = false;
    let mut top_samples = 0usize;
    let mut profile_substages = false;
    let mut pin_cpu = None::<usize>;
    let mut lock_pages = false;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => root = args.next().ok_or("missing --root value")?,
            "--repeats" => repeats = args.next().ok_or("missing --repeats value")?.parse()?,
            "--per-frame" => per_frame = true,
            "--profile-substages" => profile_substages = true,
            "--pin-cpu" => {
                pin_cpu = Some(args.next().ok_or("missing --pin-cpu value")?.parse()?);
            }
            "--mlock" => lock_pages = true,
            "--top-samples" => {
                top_samples = args
                    .next()
                    .ok_or("missing --top-samples value")?
                    .parse()?
            }
            "--variant" => {
                let name = args.next().ok_or("missing --variant value")?;
                let variant = parse_variant(&name).ok_or_else(|| format!("unknown variant {name}"))?;
                requested.push(variant);
            }
            _ => return Err(format!("unknown arg {arg}").into()),
        }
    }
    if let Some(cpu) = pin_cpu {
        pin_to_cpu(cpu)?;
    }
    if lock_pages {
        lock_memory_pages()?;
    }
    let variants = if requested.is_empty() {
        default_variants()
    } else {
        requested
    };
    let frames = cap_g5_frames(&root);
    let frame_bytes: Vec<(FrameSpec, Vec<u8>)> = frames
        .into_iter()
        .map(|frame| {
            let bytes = fs::read(&frame.path)?;
            if bytes.len() != PIXELS {
                return Err(format!("{} size mismatch {}", frame.label, bytes.len()).into());
            }
            Ok((frame, bytes))
        })
        .collect::<Result<_, Box<dyn std::error::Error>>>()?;

    println!(
        "frames={} repeats={} pixels={} variants={}",
        frame_bytes.len(),
        repeats,
        PIXELS,
        variants.len()
    );
    println!("variant,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us,checksum");
    if per_frame {
        println!("per_frame_variant,label,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us,checksum");
    }
    if top_samples > 0 {
        println!("top_sample_variant,label,rank,us");
    }
    if profile_substages {
        println!("stage_variant,stage,samples,avg_us,p50_us,p90_us,p95_us,p99_us,max_us");
    }

    for variant in variants {
        let mut scratch = Scratch::new();
        let mut samples = Vec::<f64>::with_capacity(frame_bytes.len() * repeats);
        let mut stage_tile_stats = Vec::<f64>::with_capacity(frame_bytes.len() * repeats);
        let mut stage_background = Vec::<f64>::with_capacity(frame_bytes.len() * repeats);
        let mut stage_emit = Vec::<f64>::with_capacity(frame_bytes.len() * repeats);
        let mut tops = Vec::<(f64, String)>::new();
        let mut checksum = 0u64;
        for (frame, src) in &frame_bytes {
            let _ = run_variant(src, variant, &mut scratch);
            let mut frame_samples = Vec::<f64>::with_capacity(repeats);
            let mut frame_checksum = 0u64;
            for _ in 0..repeats {
                let profiled = if profile_substages {
                    run_variant_profile(src, variant, &mut scratch)
                } else {
                    None
                };
                let (count, us) = if let Some((count, timing)) = profiled {
                    stage_tile_stats.push(timing.tile_stats_us);
                    stage_background.push(timing.background_us);
                    stage_emit.push(timing.emit_us);
                    (count, timing.total_us)
                } else {
                    let start = Instant::now();
                    let count = run_variant(src, variant, &mut scratch);
                    let us = start.elapsed().as_secs_f64() * 1_000_000.0;
                    (count, us)
                };
                samples.push(us);
                frame_samples.push(us);
                checksum = checksum.wrapping_add(count);
                frame_checksum = frame_checksum.wrapping_add(count);
                if top_samples > 0 {
                    tops.push((us, frame.label.clone()));
                }
            }
            if per_frame {
                let avg = frame_samples.iter().sum::<f64>() / frame_samples.len().max(1) as f64;
                println!(
                    "per_frame_{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{}",
                    variant.name(),
                    frame.label,
                    frame_samples.len(),
                    avg,
                    percentile(frame_samples.clone(), 0.50),
                    percentile(frame_samples.clone(), 0.90),
                    percentile(frame_samples.clone(), 0.95),
                    percentile(frame_samples.clone(), 0.99),
                    percentile(frame_samples, 1.00),
                    frame_checksum
                );
            }
        }
        let avg = samples.iter().sum::<f64>() / samples.len().max(1) as f64;
        println!(
            "{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{}",
            variant.name(),
            samples.len(),
            avg,
            percentile(samples.clone(), 0.50),
            percentile(samples.clone(), 0.90),
            percentile(samples.clone(), 0.95),
            percentile(samples.clone(), 0.99),
            percentile(samples, 1.00),
            checksum
        );
        if top_samples > 0 {
            tops.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
            for (rank, (us, label)) in tops.into_iter().take(top_samples).enumerate() {
                println!("{},{},{},{:.3}", variant.name(), label, rank + 1, us);
            }
        }
        for (stage_name, stage_samples) in [
            ("tile_stats", stage_tile_stats),
            ("background", stage_background),
            ("emit", stage_emit),
        ] {
            if stage_samples.is_empty() {
                continue;
            }
            let avg = stage_samples.iter().sum::<f64>() / stage_samples.len().max(1) as f64;
            println!(
                "{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
                variant.name(),
                stage_name,
                stage_samples.len(),
                avg,
                percentile(stage_samples.clone(), 0.50),
                percentile(stage_samples.clone(), 0.90),
                percentile(stage_samples.clone(), 0.95),
                percentile(stage_samples.clone(), 0.99),
                percentile(stage_samples, 1.00),
            );
        }
    }

    Ok(())
}
