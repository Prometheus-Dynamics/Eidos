#![allow(clippy::print_stdout)]

use std::{
    collections::VecDeque,
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use image::{GrayImage, ImageBuffer, Luma, imageops::FilterType};

#[derive(Clone)]
struct Case {
    label: String,
    width: usize,
    height: usize,
    luma: Vec<u8>,
}

impl Case {
    fn pixels(&self) -> usize {
        self.width.saturating_mul(self.height)
    }
}

#[derive(Clone, Copy)]
struct Candidate {
    name: &'static str,
    config: VariantConfig,
}

#[derive(Clone, Copy)]
struct VariantConfig {
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    grid: GridMode,
    adaptive: Option<AdaptiveThreshold>,
    cleanup: Option<CleanupConfig>,
}

#[derive(Clone, Copy)]
enum GridMode {
    Single,
    DualShiftedOr,
}

#[derive(Clone, Copy)]
struct AdaptiveThreshold {
    min_threshold: u8,
    max_threshold: u8,
    range_step: u8,
}

#[derive(Clone, Copy)]
struct CleanupConfig {
    max_area: usize,
    min_evidence_ratio: f32,
    evidence_range: u8,
}

#[derive(Clone, Debug)]
struct Args {
    manifest: PathBuf,
    input_dir: PathBuf,
    out_dir: PathBuf,
    cell_width: u32,
}

#[derive(Default)]
struct ProbeScratch {
    base_grid: TileGrid,
    shifted_grid: TileGrid,
    shifted_mask: Vec<u8>,
    cleanup: CleanupScratch,
}

#[derive(Default)]
struct TileGrid {
    x_ranges: Vec<(usize, usize)>,
    y_ranges: Vec<(usize, usize)>,
    means: Vec<u32>,
    backgrounds: Vec<u32>,
    ranges: Vec<u8>,
}

#[derive(Default)]
struct CleanupScratch {
    queue: VecDeque<usize>,
    seen: Vec<u32>,
    component: Vec<usize>,
    stamp: u32,
}

#[derive(Clone, Copy, Debug)]
struct RunStats {
    white_pixels: u64,
    total_pixels: u64,
    elapsed_ms: f64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    fs::create_dir_all(&args.out_dir)?;
    let cases = load_cases(&args)?;
    let candidates = candidates();

    write_candidate_manifest(&args, &candidates)?;
    write_ratios_csv(&args, &cases, &candidates)?;
    render_sheet(&args, &cases, &candidates)?;

    println!("out_dir={}", args.out_dir.display());
    println!(
        "sheet={}",
        args.out_dir.join("tilemean_variant_sheet.png").display()
    );
    println!("ratios={}", args.out_dir.join("ratios.csv").display());
    Ok(())
}

fn candidates() -> Vec<Candidate> {
    vec![
        Candidate {
            name: "prod_like_t32_r1_thr8_min12",
            config: VariantConfig {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 12,
                grid: GridMode::Single,
                adaptive: None,
                cleanup: None,
            },
        },
        Candidate {
            name: "min_range8_t32_r1_thr8",
            config: VariantConfig {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 8,
                grid: GridMode::Single,
                adaptive: None,
                cleanup: None,
            },
        },
        Candidate {
            name: "min_range16_t32_r1_thr8",
            config: VariantConfig {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 16,
                grid: GridMode::Single,
                adaptive: None,
                cleanup: None,
            },
        },
        Candidate {
            name: "adaptive_range_t32_r1_min8_thr5_14",
            config: VariantConfig {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 8,
                grid: GridMode::Single,
                adaptive: Some(AdaptiveThreshold {
                    min_threshold: 5,
                    max_threshold: 14,
                    range_step: 10,
                }),
                cleanup: None,
            },
        },
        Candidate {
            name: "adaptive_range_t32_r1_min12_thr5_14",
            config: VariantConfig {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 12,
                grid: GridMode::Single,
                adaptive: Some(AdaptiveThreshold {
                    min_threshold: 5,
                    max_threshold: 14,
                    range_step: 10,
                }),
                cleanup: None,
            },
        },
        Candidate {
            name: "dual_shifted_or_t32_r1_thr8_min12",
            config: VariantConfig {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 12,
                grid: GridMode::DualShiftedOr,
                adaptive: None,
                cleanup: None,
            },
        },
        Candidate {
            name: "dual_shifted_or_adaptive_t32_min8",
            config: VariantConfig {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 8,
                grid: GridMode::DualShiftedOr,
                adaptive: Some(AdaptiveThreshold {
                    min_threshold: 5,
                    max_threshold: 14,
                    range_step: 10,
                }),
                cleanup: None,
            },
        },
        Candidate {
            name: "dual_shifted_or_adaptive_cleanup_t32_min8_c64",
            config: VariantConfig {
                tile: 32,
                radius: 1,
                threshold: 8,
                min_range: 8,
                grid: GridMode::DualShiftedOr,
                adaptive: Some(AdaptiveThreshold {
                    min_threshold: 5,
                    max_threshold: 14,
                    range_step: 10,
                }),
                cleanup: Some(CleanupConfig {
                    max_area: 64,
                    min_evidence_ratio: 0.25,
                    evidence_range: 18,
                }),
            },
        },
    ]
}

fn run_candidate(
    case: &Case,
    candidate: Candidate,
    scratch: &mut ProbeScratch,
    dst: &mut [u8],
) -> Result<RunStats, Box<dyn Error>> {
    let start = Instant::now();
    let config = candidate.config;
    let pixels = case.pixels();
    if dst.len() < pixels {
        return Err("destination mask is smaller than case dimensions".into());
    }

    compute_grid(
        &case.luma,
        case.width,
        case.height,
        config.tile,
        config.radius,
        0,
        0,
        &mut scratch.base_grid,
    );
    emit_grid_mask(
        &case.luma,
        case.width,
        config.threshold,
        config.min_range,
        config.adaptive,
        &scratch.base_grid,
        &mut dst[..pixels],
    );

    if matches!(config.grid, GridMode::DualShiftedOr) {
        scratch.shifted_mask.resize(pixels, 0);
        let shift = config.tile / 2;
        compute_grid(
            &case.luma,
            case.width,
            case.height,
            config.tile,
            config.radius,
            shift,
            shift,
            &mut scratch.shifted_grid,
        );
        emit_grid_mask(
            &case.luma,
            case.width,
            config.threshold,
            config.min_range,
            config.adaptive,
            &scratch.shifted_grid,
            &mut scratch.shifted_mask[..pixels],
        );
        for (out, shifted) in dst[..pixels]
            .iter_mut()
            .zip(&scratch.shifted_mask[..pixels])
        {
            if *shifted != 0 {
                *out = 255;
            }
        }
    }

    if let Some(cleanup) = config.cleanup {
        cleanup_tiny_low_evidence_components(
            case.width,
            case.height,
            &scratch.base_grid,
            cleanup,
            &mut scratch.cleanup,
            &mut dst[..pixels],
        );
    }

    let white_pixels = count_white(&dst[..pixels]);
    Ok(RunStats {
        white_pixels,
        total_pixels: pixels as u64,
        elapsed_ms: start.elapsed().as_secs_f64() * 1000.0,
    })
}

#[allow(clippy::too_many_arguments)]
fn compute_grid(
    raw: &[u8],
    width: usize,
    height: usize,
    tile: usize,
    radius: usize,
    shift_x: usize,
    shift_y: usize,
    grid: &mut TileGrid,
) {
    grid.x_ranges = shifted_ranges(width, tile, shift_x);
    grid.y_ranges = shifted_ranges(height, tile, shift_y);
    let grid_width = grid.x_ranges.len();
    let grid_height = grid.y_ranges.len();
    let cells = grid_width.saturating_mul(grid_height);
    grid.means.resize(cells, 0);
    grid.backgrounds.resize(cells, 0);
    grid.ranges.resize(cells, 0);

    for (ty, &(y0, y1)) in grid.y_ranges.iter().enumerate() {
        for (tx, &(x0, x1)) in grid.x_ranges.iter().enumerate() {
            let mut sum = 0u32;
            let mut count = 0u32;
            let mut min_value = u8::MAX;
            let mut max_value = 0u8;
            for y in y0..y1 {
                let row = y * width;
                for x in x0..x1 {
                    let value = raw[row + x];
                    sum = sum.saturating_add(u32::from(value));
                    count += 1;
                    min_value = min_value.min(value);
                    max_value = max_value.max(value);
                }
            }
            let index = ty * grid_width + tx;
            grid.means[index] = (sum + count / 2) / count.max(1);
            grid.ranges[index] = max_value.saturating_sub(min_value);
        }
    }

    for ty in 0..grid_height {
        let y0 = ty.saturating_sub(radius);
        let y1 = (ty + radius).min(grid_height.saturating_sub(1));
        for tx in 0..grid_width {
            let x0 = tx.saturating_sub(radius);
            let x1 = (tx + radius).min(grid_width.saturating_sub(1));
            let mut sum = 0u32;
            let mut count = 0u32;
            for yy in y0..=y1 {
                let row = yy * grid_width;
                for xx in x0..=x1 {
                    sum = sum.saturating_add(grid.means[row + xx]);
                    count += 1;
                }
            }
            grid.backgrounds[ty * grid_width + tx] = (sum + count / 2) / count.max(1);
        }
    }
}

fn shifted_ranges(dim: usize, tile: usize, shift: usize) -> Vec<(usize, usize)> {
    let tile = tile.max(1);
    let mut edges = Vec::new();
    edges.push(0);
    let shift = shift.min(tile.saturating_sub(1)).min(dim);
    if shift > 0 {
        edges.push(shift);
    }
    let mut edge = shift.saturating_add(tile);
    while edge < dim {
        edges.push(edge);
        edge = edge.saturating_add(tile);
    }
    if *edges.last().unwrap_or(&0) != dim {
        edges.push(dim);
    }
    edges
        .windows(2)
        .filter_map(|pair| {
            let start = pair[0];
            let end = pair[1];
            (start < end).then_some((start, end))
        })
        .collect()
}

fn emit_grid_mask(
    raw: &[u8],
    width: usize,
    base_threshold: u8,
    min_range: u8,
    adaptive: Option<AdaptiveThreshold>,
    grid: &TileGrid,
    dst: &mut [u8],
) {
    dst.fill(0);
    let grid_width = grid.x_ranges.len();
    for (ty, &(y0, y1)) in grid.y_ranges.iter().enumerate() {
        for (tx, &(x0, x1)) in grid.x_ranges.iter().enumerate() {
            let index = ty * grid_width + tx;
            let tile_range = grid.ranges[index];
            if tile_range < min_range {
                continue;
            }
            let threshold = threshold_for_range(base_threshold, tile_range, adaptive);
            let bg = grid.backgrounds[index];
            if bg < u32::from(threshold) {
                continue;
            }
            let cutoff = (bg - u32::from(threshold)) as u8;
            for y in y0..y1 {
                let row = y * width;
                for x in x0..x1 {
                    dst[row + x] = if raw[row + x] <= cutoff { 255 } else { 0 };
                }
            }
        }
    }
}

fn threshold_for_range(base: u8, tile_range: u8, adaptive: Option<AdaptiveThreshold>) -> u8 {
    match adaptive {
        Some(adaptive) => adaptive
            .min_threshold
            .saturating_add(tile_range / adaptive.range_step.max(1))
            .clamp(adaptive.min_threshold, adaptive.max_threshold),
        None => base,
    }
}

fn cleanup_tiny_low_evidence_components(
    width: usize,
    height: usize,
    evidence_grid: &TileGrid,
    cleanup: CleanupConfig,
    scratch: &mut CleanupScratch,
    mask: &mut [u8],
) {
    let pixels = width.saturating_mul(height);
    scratch.seen.resize(pixels, 0);
    scratch.stamp = scratch.stamp.wrapping_add(1).max(1);
    let stamp = scratch.stamp;

    for start in 0..pixels {
        if mask[start] == 0 || scratch.seen[start] == stamp {
            continue;
        }
        scratch.queue.clear();
        scratch.component.clear();
        scratch.queue.push_back(start);
        scratch.seen[start] = stamp;

        let mut evidence_hits = 0usize;
        while let Some(index) = scratch.queue.pop_front() {
            scratch.component.push(index);
            let x = index % width;
            let y = index / width;
            if tile_range_at(evidence_grid, x, y) >= cleanup.evidence_range {
                evidence_hits += 1;
            }
            if x > 0 {
                push_neighbor(index - 1, stamp, scratch, mask);
            }
            if x + 1 < width {
                push_neighbor(index + 1, stamp, scratch, mask);
            }
            if y > 0 {
                push_neighbor(index - width, stamp, scratch, mask);
            }
            if y + 1 < height {
                push_neighbor(index + width, stamp, scratch, mask);
            }
        }

        let area = scratch.component.len();
        let evidence_ratio = evidence_hits as f32 / area.max(1) as f32;
        if area <= cleanup.max_area && evidence_ratio < cleanup.min_evidence_ratio {
            for &index in &scratch.component {
                mask[index] = 0;
            }
        }
    }
}

fn push_neighbor(neighbor: usize, stamp: u32, scratch: &mut CleanupScratch, mask: &[u8]) {
    if mask[neighbor] != 0 && scratch.seen[neighbor] != stamp {
        scratch.seen[neighbor] = stamp;
        scratch.queue.push_back(neighbor);
    }
}

fn tile_range_at(grid: &TileGrid, x: usize, y: usize) -> u8 {
    let tx = range_index(&grid.x_ranges, x);
    let ty = range_index(&grid.y_ranges, y);
    grid.ranges[ty * grid.x_ranges.len() + tx]
}

fn range_index(ranges: &[(usize, usize)], value: usize) -> usize {
    let mut lo = 0usize;
    let mut hi = ranges.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if value < ranges[mid].1 {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo.min(ranges.len().saturating_sub(1))
}

fn count_white(mask: &[u8]) -> u64 {
    mask.iter().filter(|value| **value != 0).count() as u64
}

fn write_candidate_manifest(args: &Args, candidates: &[Candidate]) -> Result<(), Box<dyn Error>> {
    let mut rows =
        String::from("column,candidate,tile,radius,threshold,min_range,grid,adaptive,cleanup\n");
    rows.push_str("0,input,,,,,raw,,\n");
    for (idx, candidate) in candidates.iter().enumerate() {
        let config = candidate.config;
        rows.push_str(&format!(
            "{},{},{},{},{},{},{},{},{}\n",
            idx + 1,
            candidate.name,
            config.tile,
            config.radius,
            config.threshold,
            config.min_range,
            grid_mode_name(config.grid),
            adaptive_name(config.adaptive),
            cleanup_name(config.cleanup),
        ));
    }
    fs::write(args.out_dir.join("candidates.csv"), rows)?;
    Ok(())
}

fn write_ratios_csv(
    args: &Args,
    cases: &[Case],
    candidates: &[Candidate],
) -> Result<(), Box<dyn Error>> {
    let max_pixels = cases.iter().map(Case::pixels).max().unwrap_or(0);
    let mut mask = vec![0u8; max_pixels];
    let mut scratch = ProbeScratch::default();
    let mut totals = vec![(0u64, 0u64, 0.0f64); candidates.len()];
    let mut rows = String::from(
        "scope,case,candidate,white_pixels,black_pixels,total_pixels,white_ratio,black_ratio,elapsed_ms\n",
    );

    for case in cases {
        for (idx, &candidate) in candidates.iter().enumerate() {
            let stats = run_candidate(case, candidate, &mut scratch, &mut mask[..case.pixels()])?;
            let black_pixels = stats.total_pixels.saturating_sub(stats.white_pixels);
            totals[idx].0 = totals[idx].0.saturating_add(stats.white_pixels);
            totals[idx].1 = totals[idx].1.saturating_add(stats.total_pixels);
            totals[idx].2 += stats.elapsed_ms;
            rows.push_str(&format!(
                "case,{},{},{},{},{},{:.6},{:.6},{:.3}\n",
                case.label,
                candidate.name,
                stats.white_pixels,
                black_pixels,
                stats.total_pixels,
                ratio(stats.white_pixels, stats.total_pixels),
                ratio(black_pixels, stats.total_pixels),
                stats.elapsed_ms,
            ));
        }
    }

    for (idx, &candidate) in candidates.iter().enumerate() {
        let (white_pixels, total_pixels, elapsed_ms) = totals[idx];
        let black_pixels = total_pixels.saturating_sub(white_pixels);
        rows.push_str(&format!(
            "all,ALL,{},{},{},{},{:.6},{:.6},{:.3}\n",
            candidate.name,
            white_pixels,
            black_pixels,
            total_pixels,
            ratio(white_pixels, total_pixels),
            ratio(black_pixels, total_pixels),
            elapsed_ms,
        ));
    }

    fs::write(args.out_dir.join("ratios.csv"), rows)?;
    Ok(())
}

fn ratio(num: u64, den: u64) -> f64 {
    if den == 0 {
        0.0
    } else {
        num as f64 / den as f64
    }
}

fn render_sheet(
    args: &Args,
    cases: &[Case],
    candidates: &[Candidate],
) -> Result<(), Box<dyn Error>> {
    let columns = candidates.len() + 1;
    let header_height: u32 = if args.cell_width >= 180 { 64 } else { 46 };
    let row_heights: Vec<u32> = cases
        .iter()
        .map(|case| scaled_height(case.width as u32, case.height as u32, args.cell_width))
        .collect();
    let sheet_width = args.cell_width.saturating_mul(columns as u32);
    let sheet_height = header_height.saturating_add(row_heights.iter().copied().sum::<u32>());
    let mut sheet = GrayImage::from_pixel(sheet_width, sheet_height, Luma([0u8]));

    draw_headers(&mut sheet, args.cell_width, header_height, candidates);

    let max_pixels = cases.iter().map(Case::pixels).max().unwrap_or(0);
    let mut mask = vec![0u8; max_pixels];
    let mut scratch = ProbeScratch::default();
    let mut y_offset = header_height;
    for (case, row_height) in cases.iter().zip(row_heights.iter().copied()) {
        let input = GrayImage::from_raw(case.width as u32, case.height as u32, case.luma.clone())
            .ok_or("invalid input image dimensions")?;
        paste_scaled(&mut sheet, &input, 0, y_offset, args.cell_width, row_height);
        draw_text(
            &mut sheet,
            4,
            y_offset + 4,
            &case.label.to_uppercase(),
            1,
            255,
        );

        for (idx, &candidate) in candidates.iter().enumerate() {
            run_candidate(case, candidate, &mut scratch, &mut mask[..case.pixels()])?;
            let mask_image: GrayImage = ImageBuffer::from_raw(
                case.width as u32,
                case.height as u32,
                mask[..case.pixels()].to_vec(),
            )
            .ok_or("invalid mask image dimensions")?;
            paste_scaled(
                &mut sheet,
                &mask_image,
                args.cell_width.saturating_mul((idx + 1) as u32),
                y_offset,
                args.cell_width,
                row_height,
            );
        }
        y_offset += row_height;
    }

    sheet.save(args.out_dir.join("tilemean_variant_sheet.png"))?;
    Ok(())
}

fn draw_headers(
    sheet: &mut GrayImage,
    cell_width: u32,
    header_height: u32,
    candidates: &[Candidate],
) {
    for column_idx in 0..=candidates.len() {
        let x_offset = cell_width.saturating_mul(column_idx as u32);
        for y in 0..header_height {
            for x in 0..cell_width {
                sheet.put_pixel(x_offset + x, y, Luma([28]));
            }
        }
        let lines = if column_idx == 0 {
            vec!["00 INPUT".to_string(), "RAW LUMA".to_string()]
        } else {
            let candidate = candidates[column_idx - 1];
            vec![
                format!("{column_idx:02} TILEMEAN"),
                compact_label(candidate.name),
                grid_mode_name(candidate.config.grid).to_uppercase(),
            ]
        };
        draw_label_lines(sheet, x_offset, cell_width, &lines);
    }
}

fn compact_label(name: &str) -> String {
    name.replace("prod_like_", "PROD ")
        .replace("dual_shifted_or_", "DUAL ")
        .replace("adaptive_range_", "ADAPT ")
        .replace("_t32_r1_", " ")
        .replace("_t32_", " ")
        .replace("_thr", " THR")
        .replace("_min", " MIN")
        .replace("_cleanup", " CLEAN")
        .replace('_', " ")
        .to_uppercase()
}

fn draw_label_lines(sheet: &mut GrayImage, x_offset: u32, cell_width: u32, lines: &[String]) {
    let scale = if cell_width >= 180 { 2 } else { 1 };
    let char_width = 6 * scale;
    let max_chars = ((cell_width.saturating_sub(8)) / char_width).max(1) as usize;
    let mut y = 6u32;
    for line in lines {
        let text = truncate_chars(line, max_chars);
        draw_text(sheet, x_offset + 5, y, &text, scale, 235);
        y += 9 * scale;
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    text.chars().take(max_chars).collect()
}

fn draw_text(sheet: &mut GrayImage, x: u32, y: u32, text: &str, scale: u32, value: u8) {
    let mut cursor = x;
    for ch in text.chars() {
        draw_char(sheet, cursor, y, ch, scale, value);
        cursor += 6 * scale;
    }
}

fn draw_char(sheet: &mut GrayImage, x: u32, y: u32, ch: char, scale: u32, value: u8) {
    let glyph = glyph_5x7(ch);
    for (row_idx, row) in glyph.iter().enumerate() {
        for col_idx in 0..5 {
            if (row >> (4 - col_idx)) & 1 == 0 {
                continue;
            }
            let px = x + col_idx * scale;
            let py = y + row_idx as u32 * scale;
            for sy in 0..scale {
                for sx in 0..scale {
                    if px + sx < sheet.width() && py + sy < sheet.height() {
                        sheet.put_pixel(px + sx, py + sy, Luma([value]));
                    }
                }
            }
        }
    }
}

fn glyph_5x7(ch: char) -> [u32; 7] {
    match ch {
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b00001, 0b00001, 0b11110,
        ],
        '6' => [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'J' => [
            0b00001, 0b00001, 0b00001, 0b00001, 0b10001, 0b10001, 0b01110,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        '_' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111,
        ],
        ' ' => [0; 7],
        _ => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100,
        ],
    }
}

fn paste_scaled(
    sheet: &mut GrayImage,
    image: &GrayImage,
    x_offset: u32,
    y_offset: u32,
    width: u32,
    height: u32,
) {
    let scaled = image::imageops::resize(image, width, height, FilterType::Nearest);
    for y in 0..height {
        for x in 0..width {
            sheet.put_pixel(x_offset + x, y_offset + y, *scaled.get_pixel(x, y));
        }
    }
}

fn scaled_height(width: u32, height: u32, cell_width: u32) -> u32 {
    (((height as u64) * (cell_width as u64) + (width as u64 / 2)) / width as u64)
        .max(1)
        .min(u32::MAX as u64) as u32
}

fn grid_mode_name(grid: GridMode) -> &'static str {
    match grid {
        GridMode::Single => "single",
        GridMode::DualShiftedOr => "dual_shifted_or",
    }
}

fn adaptive_name(adaptive: Option<AdaptiveThreshold>) -> String {
    match adaptive {
        Some(adaptive) => format!(
            "range_scaled_{}_{}_step{}",
            adaptive.min_threshold, adaptive.max_threshold, adaptive.range_step
        ),
        None => "none".to_string(),
    }
}

fn cleanup_name(cleanup: Option<CleanupConfig>) -> String {
    match cleanup {
        Some(cleanup) => format!(
            "tiny_low_evidence_area{}_ratio{:.2}_range{}",
            cleanup.max_area, cleanup.min_evidence_ratio, cleanup.evidence_range
        ),
        None => "none".to_string(),
    }
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut manifest = None;
        let mut input_dir = None;
        let mut out_dir = PathBuf::from("target/tilemean_variant_probe");
        let mut cell_width = 220u32;
        let mut iter = std::env::args_os().skip(1);
        while let Some(arg) = iter.next() {
            match arg.to_string_lossy().as_ref() {
                "--manifest" => manifest = Some(PathBuf::from(required(&mut iter, "--manifest")?)),
                "--input-dir" => {
                    input_dir = Some(PathBuf::from(required(&mut iter, "--input-dir")?))
                }
                "--out-dir" => out_dir = PathBuf::from(required(&mut iter, "--out-dir")?),
                "--cell-width" => {
                    cell_width = required(&mut iter, "--cell-width")?
                        .to_string_lossy()
                        .parse()?
                }
                "-h" | "--help" => {
                    println!(
                        "usage: tilemean_variant_probe --manifest manifest.csv --input-dir stills [--out-dir target/tilemean_variant_probe] [--cell-width PX]"
                    );
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument: {other}").into()),
            }
        }
        Ok(Self {
            manifest: manifest.ok_or("--manifest is required")?,
            input_dir: input_dir.ok_or("--input-dir is required")?,
            out_dir,
            cell_width,
        })
    }
}

fn required(
    iter: &mut impl Iterator<Item = std::ffi::OsString>,
    name: &str,
) -> Result<std::ffi::OsString, Box<dyn Error>> {
    iter.next()
        .ok_or_else(|| format!("{name} requires a value").into())
}

fn load_cases(args: &Args) -> Result<Vec<Case>, Box<dyn Error>> {
    let mut reader = csv::Reader::from_path(&args.manifest)?;
    let headers = reader.headers()?.clone();
    let id_idx = index_of(&headers, "id")?;
    let resolution_idx = index_of(&headers, "resolution")?;
    let raw_gray_idx = headers.iter().position(|header| header == "raw_gray");
    let image_idx = headers.iter().position(|header| header == "image");
    let mut cases = Vec::new();

    for row in reader.records() {
        let row = row?;
        let label = row.get(id_idx).ok_or("missing id")?.to_string();
        let (width, height) =
            parse_resolution(row.get(resolution_idx).ok_or("missing resolution")?)?;
        let luma = if let Some(raw_gray_idx) = raw_gray_idx {
            let rel = row.get(raw_gray_idx).ok_or("missing raw_gray")?;
            read_raw_luma(&args.input_dir.join(rel), width, height)?
        } else if let Some(image_idx) = image_idx {
            let rel = row.get(image_idx).ok_or("missing image")?;
            read_image_luma(&args.input_dir.join(rel), width, height)?
        } else {
            return Err("manifest needs raw_gray or image column".into());
        };
        cases.push(Case {
            label,
            width,
            height,
            luma,
        });
    }
    Ok(cases)
}

fn index_of(headers: &csv::StringRecord, name: &str) -> Result<usize, Box<dyn Error>> {
    headers
        .iter()
        .position(|header| header == name)
        .ok_or_else(|| format!("missing column {name}").into())
}

fn parse_resolution(value: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let (width, height) = value
        .split_once('x')
        .ok_or_else(|| format!("invalid resolution: {value}"))?;
    Ok((width.parse()?, height.parse()?))
}

fn read_raw_luma(path: &Path, width: usize, height: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let bytes = fs::read(path)?;
    let pixels = width
        .checked_mul(height)
        .ok_or_else(|| format!("image dimensions overflow for {}", path.display()))?;
    if bytes.len() != pixels {
        return Err(format!(
            "raw image {} has {} bytes, expected {} for {}x{}",
            path.display(),
            bytes.len(),
            pixels,
            width,
            height
        )
        .into());
    }
    Ok(bytes)
}

fn read_image_luma(path: &Path, width: usize, height: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let image = image::ImageReader::open(path)?.decode()?.to_luma8();
    if image.width() as usize != width || image.height() as usize != height {
        return Err(format!(
            "image {} metadata {}x{} does not match expected {}x{}",
            path.display(),
            image.width(),
            image.height(),
            width,
            height
        )
        .into());
    }
    Ok(image.into_raw())
}
