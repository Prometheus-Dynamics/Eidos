use std::{env, fs::File, io::Read, time::Instant};

fn percentile(sorted: &[u128], pct: usize) -> u128 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((sorted.len() * pct).div_ceil(100)).saturating_sub(1);
    sorted[idx.min(sorted.len() - 1)]
}

struct ProbeState {
    words: usize,
    strong: Vec<u64>,
    medium: Vec<u64>,
    weak: Vec<u64>,
    edges: Vec<u64>,
    sum: Vec<u32>,
    sq: Vec<u64>,
    small: Vec<u8>,
    labels: Vec<usize>,
    parent: Vec<usize>,
    area: Vec<usize>,
    tile_counts: Vec<u16>,
    tile_bits: Vec<u64>,
    tile_labels: Vec<usize>,
    tile_parent: Vec<usize>,
    tile_area: Vec<usize>,
    tile_bounds: Vec<(usize, usize, usize, usize)>,
}

impl ProbeState {
    fn new(w: usize, h: usize) -> Self {
        let words = w.div_ceil(64);
        let coarse_n = (w / 4) * (h / 4);
        let tile_cols = w.div_ceil(16);
        let tile_rows = h.div_ceil(16);
        let tile_n = tile_cols * tile_rows;
        Self {
            words,
            strong: vec![0; words * h],
            medium: vec![0; words * h],
            weak: vec![0; words * h],
            edges: vec![0; words * h],
            sum: vec![0; (w + 1) * (h + 1)],
            sq: vec![0; (w + 1) * (h + 1)],
            small: vec![0; coarse_n],
            labels: vec![0; coarse_n],
            parent: vec![0; coarse_n / 2 + 16],
            area: vec![0; coarse_n / 2 + 16],
            tile_counts: vec![0; tile_n],
            tile_bits: vec![0; tile_rows * tile_cols.div_ceil(64)],
            tile_labels: vec![0; tile_n],
            tile_parent: vec![0; tile_n + 1],
            tile_area: vec![0; tile_n + 1],
            tile_bounds: vec![(0, 0, 0, 0); tile_n + 1],
        }
    }
}

fn multithreshold_bitpack(src: &[u8], w: usize, h: usize, state: &mut ProbeState) -> (u128, u64) {
    let words = w.div_ceil(64);
    debug_assert_eq!(words, state.words);
    state.strong.fill(0);
    state.medium.fill(0);
    state.weak.fill(0);
    let start = Instant::now();
    let mut count = 0u64;
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        for (x, &v) in row.iter().enumerate() {
            let bit = 1u64 << (x & 63);
            let idx = y * words + (x >> 6);
            if v < 48 {
                state.strong[idx] |= bit;
                count += 1;
            }
            if v < 64 {
                state.medium[idx] |= bit;
            }
            if v < 88 {
                state.weak[idx] |= bit;
            }
        }
    }
    (
        start.elapsed().as_nanos(),
        count ^ state.strong[0] ^ state.medium[0] ^ state.weak[0],
    )
}

fn gradient_bitpack(src: &[u8], w: usize, h: usize, state: &mut ProbeState) -> (u128, u64) {
    let words = w.div_ceil(64);
    debug_assert_eq!(words, state.words);
    state.edges.fill(0);
    let start = Instant::now();
    let mut count = 0u64;
    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            let idx = y * w + x;
            let gx = src[idx + 1].abs_diff(src[idx - 1]) as u16;
            let gy = src[idx + w].abs_diff(src[idx - w]) as u16;
            if gx + gy >= 24 {
                state.edges[y * words + (x >> 6)] |= 1u64 << (x & 63);
                count += 1;
            }
        }
    }
    (start.elapsed().as_nanos(), count ^ state.edges[0])
}

fn integral_stats(src: &[u8], w: usize, h: usize, state: &mut ProbeState) -> (u128, u64) {
    let iw = w + 1;
    let ih = h + 1;
    state.sum.fill(0);
    state.sq.fill(0);
    let start = Instant::now();
    for y in 1..=h {
        let mut row_sum = 0u32;
        let mut row_sq = 0u64;
        for x in 1..=w {
            let v = src[(y - 1) * w + (x - 1)] as u32;
            row_sum = row_sum.wrapping_add(v);
            row_sq = row_sq.wrapping_add((v * v) as u64);
            let idx = y * iw + x;
            state.sum[idx] = state.sum[idx - iw].wrapping_add(row_sum);
            state.sq[idx] = state.sq[idx - iw].wrapping_add(row_sq);
        }
    }
    let aux = state.sum[iw * ih - 1] as u64 ^ state.sq[iw * ih - 1];
    (start.elapsed().as_nanos(), aux)
}

fn coarse4_weak_ccl(src: &[u8], w: usize, h: usize, state: &mut ProbeState) -> (u128, u64) {
    let ds = 4usize;
    let cw = w / ds;
    let ch = h / ds;
    let n = cw * ch;
    let mut hist = [0usize; 256];
    state.labels[..n].fill(0);
    state.parent.fill(0);
    state.area.fill(0);
    let start = Instant::now();
    let mut sum = 0u64;
    let mut sumsq = 0u64;
    for y in 0..ch {
        for x in 0..cw {
            let mut s = 0u32;
            for yy in 0..ds {
                let off = (y * ds + yy) * w + x * ds;
                for xx in 0..ds {
                    s += src[off + xx] as u32;
                }
            }
            let v = ((s + 8) >> 4) as u8;
            state.small[y * cw + x] = v;
            hist[v as usize] += 1;
            sum += v as u64;
            sumsq += (v as u64) * (v as u64);
        }
    }
    let mean = sum as f64 / n as f64;
    let var = (sumsq as f64 / n as f64 - mean * mean).max(0.0);
    let mut cutoff = (mean - 0.45 * var.sqrt()).round() as i32;
    let mut acc = 0usize;
    let target = n * 35 / 100;
    let mut p35 = 0i32;
    for (i, &count) in hist.iter().enumerate() {
        acc += count;
        if acc >= target {
            p35 = i as i32;
            break;
        }
    }
    cutoff = cutoff.min(p35).clamp(0, 255);
    let mut next = 1usize;
    for y in 0..ch {
        for x in 0..cw {
            let idx = y * cw + x;
            if state.small[idx] as i32 >= cutoff {
                continue;
            }
            let left = if x > 0 { state.labels[idx - 1] } else { 0 };
            let up = if y > 0 { state.labels[idx - cw] } else { 0 };
            let label = if left != 0 { left } else { up };
            let label = if label == 0 {
                let label = next;
                next += 1;
                state.parent[label] = label;
                label
            } else {
                label
            };
            state.labels[idx] = label;
            if left != 0 && up != 0 && left != up {
                let mut a = left;
                let mut b = up;
                while state.parent[a] != a {
                    a = state.parent[a];
                }
                while state.parent[b] != b {
                    b = state.parent[b];
                }
                if a != b {
                    state.parent[b] = a;
                }
            }
        }
    }
    for mut label in state.labels[..n].iter().copied() {
        if label == 0 {
            continue;
        }
        while state.parent[label] != label {
            label = state.parent[label];
        }
        state.area[label] += 1;
    }
    let kept = state.area[..=next].iter().filter(|&&a| a >= 20).count() as u64;
    (start.elapsed().as_nanos(), kept)
}

fn tile16_weak_summary(src: &[u8], w: usize, h: usize, state: &mut ProbeState) -> (u128, u64) {
    let tile = 16usize;
    let tile_cols = w.div_ceil(tile);
    let tile_rows = h.div_ceil(tile);
    let words = tile_cols.div_ceil(64);
    let tile_n = tile_cols * tile_rows;
    state.tile_counts[..tile_n].fill(0);
    state.tile_bits[..tile_rows * words].fill(0);
    state.tile_labels[..tile_n].fill(0);
    state.tile_parent[..=tile_n].fill(0);
    state.tile_area[..=tile_n].fill(0);
    state.tile_bounds[..=tile_n].fill((usize::MAX, usize::MAX, 0, 0));
    let start = Instant::now();
    let mut hist = [0usize; 256];
    let mut sum = 0u64;
    let mut sumsq = 0u64;
    for &v in src {
        hist[v as usize] += 1;
        sum += v as u64;
        sumsq += (v as u64) * (v as u64);
    }
    let n = w * h;
    let mean = sum as f64 / n as f64;
    let var = (sumsq as f64 / n as f64 - mean * mean).max(0.0);
    let mut acc = 0usize;
    let target = n * 35 / 100;
    let mut p35 = 0i32;
    for (i, &count) in hist.iter().enumerate() {
        acc += count;
        if acc >= target {
            p35 = i as i32;
            break;
        }
    }
    let cutoff = ((mean - 0.45 * var.sqrt()).round() as i32)
        .min(p35)
        .clamp(0, 255) as u8;
    for y in 0..h {
        let tile_y = y / tile;
        let row = &src[y * w..(y + 1) * w];
        for (x, &v) in row.iter().enumerate() {
            if v < cutoff {
                let tile_x = x / tile;
                state.tile_counts[tile_y * tile_cols + tile_x] += 1;
            }
        }
    }
    let min_count = 6u16;
    for ty in 0..tile_rows {
        for tx in 0..tile_cols {
            let idx = ty * tile_cols + tx;
            if state.tile_counts[idx] >= min_count {
                state.tile_bits[ty * words + (tx >> 6)] |= 1u64 << (tx & 63);
            }
        }
    }
    let mut next = 1usize;
    for ty in 0..tile_rows {
        for tx in 0..tile_cols {
            let idx = ty * tile_cols + tx;
            if (state.tile_bits[ty * words + (tx >> 6)] & (1u64 << (tx & 63))) == 0 {
                continue;
            }
            let left = if tx > 0 { state.tile_labels[idx - 1] } else { 0 };
            let up = if ty > 0 { state.tile_labels[idx - tile_cols] } else { 0 };
            let label = if left != 0 { left } else { up };
            let label = if label == 0 {
                let label = next;
                next += 1;
                state.tile_parent[label] = label;
                label
            } else {
                label
            };
            state.tile_labels[idx] = label;
            if left != 0 && up != 0 && left != up {
                let mut a = left;
                let mut b = up;
                while state.tile_parent[a] != a {
                    a = state.tile_parent[a];
                }
                while state.tile_parent[b] != b {
                    b = state.tile_parent[b];
                }
                if a != b {
                    state.tile_parent[b] = a;
                }
            }
        }
    }
    for ty in 0..tile_rows {
        for tx in 0..tile_cols {
            let mut label = state.tile_labels[ty * tile_cols + tx];
            if label == 0 {
                continue;
            }
            while state.tile_parent[label] != label {
                label = state.tile_parent[label];
            }
            state.tile_area[label] += 1;
            let b = &mut state.tile_bounds[label];
            b.0 = b.0.min(tx);
            b.1 = b.1.min(ty);
            b.2 = b.2.max(tx + 1);
            b.3 = b.3.max(ty + 1);
        }
    }
    let mut kept = 0u64;
    for label in 1..next {
        if state.tile_parent[label] != label || state.tile_area[label] < 2 {
            continue;
        }
        let b = state.tile_bounds[label];
        let bw = b.2.saturating_sub(b.0).max(1);
        let bh = b.3.saturating_sub(b.1).max(1);
        let aspect_x100 = bw.max(bh) * 100 / bw.min(bh);
        if aspect_x100 <= 350 {
            kept += 1;
        }
    }
    (start.elapsed().as_nanos(), kept)
}

fn tile16_fixed_weak_summary(
    src: &[u8],
    w: usize,
    h: usize,
    state: &mut ProbeState,
) -> (u128, u64) {
    let tile = 16usize;
    let tile_cols = w.div_ceil(tile);
    let tile_rows = h.div_ceil(tile);
    let words = tile_cols.div_ceil(64);
    let tile_n = tile_cols * tile_rows;
    state.tile_counts[..tile_n].fill(0);
    state.tile_bits[..tile_rows * words].fill(0);
    state.tile_labels[..tile_n].fill(0);
    state.tile_parent[..=tile_n].fill(0);
    state.tile_area[..=tile_n].fill(0);
    state.tile_bounds[..=tile_n].fill((usize::MAX, usize::MAX, 0, 0));
    let start = Instant::now();
    let cutoff = 88u8;
    for y in 0..h {
        let tile_y = y >> 4;
        let row = &src[y * w..(y + 1) * w];
        for (x, &v) in row.iter().enumerate() {
            if v < cutoff {
                let tile_x = x >> 4;
                state.tile_counts[tile_y * tile_cols + tile_x] += 1;
            }
        }
    }
    let min_count = 6u16;
    for ty in 0..tile_rows {
        for tx in 0..tile_cols {
            let idx = ty * tile_cols + tx;
            if state.tile_counts[idx] >= min_count {
                state.tile_bits[ty * words + (tx >> 6)] |= 1u64 << (tx & 63);
            }
        }
    }
    let mut next = 1usize;
    for ty in 0..tile_rows {
        for tx in 0..tile_cols {
            let idx = ty * tile_cols + tx;
            if (state.tile_bits[ty * words + (tx >> 6)] & (1u64 << (tx & 63))) == 0 {
                continue;
            }
            let left = if tx > 0 { state.tile_labels[idx - 1] } else { 0 };
            let up = if ty > 0 { state.tile_labels[idx - tile_cols] } else { 0 };
            let label = if left != 0 { left } else { up };
            let label = if label == 0 {
                let label = next;
                next += 1;
                state.tile_parent[label] = label;
                label
            } else {
                label
            };
            state.tile_labels[idx] = label;
            if left != 0 && up != 0 && left != up {
                let mut a = left;
                let mut b = up;
                while state.tile_parent[a] != a {
                    a = state.tile_parent[a];
                }
                while state.tile_parent[b] != b {
                    b = state.tile_parent[b];
                }
                if a != b {
                    state.tile_parent[b] = a;
                }
            }
        }
    }
    for ty in 0..tile_rows {
        for tx in 0..tile_cols {
            let mut label = state.tile_labels[ty * tile_cols + tx];
            if label == 0 {
                continue;
            }
            while state.tile_parent[label] != label {
                label = state.tile_parent[label];
            }
            state.tile_area[label] += 1;
            let b = &mut state.tile_bounds[label];
            b.0 = b.0.min(tx);
            b.1 = b.1.min(ty);
            b.2 = b.2.max(tx + 1);
            b.3 = b.3.max(ty + 1);
        }
    }
    let mut kept = 0u64;
    for label in 1..next {
        if state.tile_parent[label] != label || state.tile_area[label] < 2 {
            continue;
        }
        let b = state.tile_bounds[label];
        let bw = b.2.saturating_sub(b.0).max(1);
        let bh = b.3.saturating_sub(b.1).max(1);
        let aspect_x100 = bw.max(bh) * 100 / bw.min(bh);
        if aspect_x100 <= 350 {
            kept += 1;
        }
    }
    (start.elapsed().as_nanos(), kept)
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    if args.len() < 4 {
        eprintln!("usage: {} RAW WIDTH HEIGHT [iters]", args[0]);
        std::process::exit(2);
    }
    let raw = &args[1];
    let w = args[2].parse::<usize>().unwrap();
    let h = args[3].parse::<usize>().unwrap();
    let iters = args.get(4).and_then(|v| v.parse().ok()).unwrap_or(5usize);
    let mut file = File::open(raw).unwrap();
    let file_len = file.metadata().unwrap().len() as usize;
    let frame_bytes = w * h;
    let frames = file_len / frame_bytes;
    let probes: [(&str, fn(&[u8], usize, usize, &mut ProbeState) -> (u128, u64)); 6] = [
        ("multithreshold_bitpack", multithreshold_bitpack),
        ("gradient_bitpack", gradient_bitpack),
        ("integral_stats", integral_stats),
        ("coarse4_weak_ccl", coarse4_weak_ccl),
        ("tile16_weak_summary", tile16_weak_summary),
        ("tile16_fixed_weak_summary", tile16_fixed_weak_summary),
    ];
    println!("probe,frames,iters,avg_us,p50_us,p95_us,max_us,aux_sum");
    for (name, probe) in probes {
        let mut state = ProbeState::new(w, h);
        let mut times = Vec::with_capacity(frames * iters);
        let mut aux_sum = 0u64;
        for _ in 0..iters {
            file = File::open(raw).unwrap();
            let mut frame_buf = vec![0u8; frame_bytes];
            for _frame in 0..frames {
                file.read_exact(&mut frame_buf).unwrap();
                let (ns, aux) = probe(&frame_buf, w, h, &mut state);
                times.push(ns);
                aux_sum = aux_sum.wrapping_add(aux);
            }
        }
        times.sort_unstable();
        let total = times.iter().sum::<u128>();
        let avg = total as f64 / times.len() as f64 / 1000.0;
        println!(
            "{},{},{},{:.3},{:.3},{:.3},{:.3},{}",
            name,
            frames,
            iters,
            avg,
            percentile(&times, 50) as f64 / 1000.0,
            percentile(&times, 95) as f64 / 1000.0,
            times.last().copied().unwrap_or(0) as f64 / 1000.0,
            aux_sum
        );
    }
}
