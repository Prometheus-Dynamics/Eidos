use super::HalfOpenBoxU;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProjectionSplitMode {
    BestValley {
        valley_frac_num: u32,
        valley_frac_den: u32,
    },
    ForcedValley {
        search_radius: usize,
        max_ratio_num: u32,
        max_ratio_den: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectionSplitBoxConfig {
    pub active_threshold: u8,
    pub seed_threshold: Option<u8>,
    pub cell_size: usize,
    pub max_cells_wide: usize,
    pub max_cells_high: usize,
    pub max_cell_area: usize,
    pub max_depth: usize,
    pub pad: usize,
    pub split_mode: ProjectionSplitMode,
}

#[derive(Debug)]
pub struct ProjectionSplitBoxArgs<'a> {
    pub counts: &'a [u8],
    pub cols: usize,
    pub rows: usize,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProjectionSplitBoxReport {
    pub components: usize,
    pub boxes: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectionSplitBoxScratch {
    active: Vec<u8>,
    seen: Vec<u8>,
    stack: Vec<usize>,
}

pub struct ProjectionSplitBoxer {
    config: ProjectionSplitBoxConfig,
}

struct SplitCtx<'a> {
    active: &'a [u8],
    counts: &'a [u8],
    cols: usize,
    width: usize,
    height: usize,
    config: ProjectionSplitBoxConfig,
}

impl ProjectionSplitBoxer {
    pub fn new(config: ProjectionSplitBoxConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ProjectionSplitBoxConfig {
        self.config
    }

    pub fn split(
        &self,
        args: ProjectionSplitBoxArgs<'_>,
        scratch: &mut ProjectionSplitBoxScratch,
        out: &mut Vec<HalfOpenBoxU>,
    ) -> ProjectionSplitBoxReport {
        out.clear();
        scratch.stack.clear();

        let tiles = args.cols.saturating_mul(args.rows);
        if args.cols == 0 || args.rows == 0 || args.counts.len() < tiles {
            scratch.active.clear();
            scratch.seen.clear();
            return ProjectionSplitBoxReport::default();
        }

        scratch.active.resize(tiles, 0);
        scratch.seen.resize(tiles, 0);
        for index in 0..tiles {
            scratch.active[index] = u8::from(args.counts[index] >= self.config.active_threshold);
            scratch.seen[index] = 0;
        }

        let mut report = ProjectionSplitBoxReport::default();
        for index in 0..tiles {
            if scratch.active[index] == 0 || scratch.seen[index] != 0 {
                continue;
            }

            scratch.seen[index] = 1;
            scratch.stack.push(index);
            let mut min_x = index % args.cols;
            let mut max_x = min_x;
            let mut min_y = index / args.cols;
            let mut max_y = min_y;
            let mut has_seed = self
                .config
                .seed_threshold
                .is_none_or(|threshold| args.counts[index] >= threshold);

            while let Some(current) = scratch.stack.pop() {
                let x = current % args.cols;
                let y = current / args.cols;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                if let Some(threshold) = self.config.seed_threshold {
                    has_seed |= args.counts[current] >= threshold;
                }

                if x > 0 {
                    push_neighbor(current - 1, scratch);
                }
                if x + 1 < args.cols {
                    push_neighbor(current + 1, scratch);
                }
                if y > 0 {
                    push_neighbor(current - args.cols, scratch);
                }
                if y + 1 < args.rows {
                    push_neighbor(current + args.cols, scratch);
                }
            }

            if !has_seed {
                continue;
            }

            report.components += 1;
            let ctx = SplitCtx {
                active: &scratch.active,
                counts: args.counts,
                cols: args.cols,
                width: args.width,
                height: args.height,
                config: self.config,
            };
            recurse_boxes(&ctx, min_x, min_y, max_x + 1, max_y + 1, 0, out);
        }

        report.boxes = out.len();
        report
    }
}

fn push_neighbor(index: usize, scratch: &mut ProjectionSplitBoxScratch) {
    if scratch.active[index] != 0 && scratch.seen[index] == 0 {
        scratch.seen[index] = 1;
        scratch.stack.push(index);
    }
}

#[allow(clippy::too_many_arguments)]
fn recurse_boxes(
    ctx: &SplitCtx<'_>,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    depth: usize,
    out: &mut Vec<HalfOpenBoxU>,
) {
    if active_count_in(ctx.active, ctx.cols, x0, y0, x1, y1) == 0 {
        return;
    }

    let tw = x1 - x0;
    let th = y1 - y0;
    let too_big = tw > ctx.config.max_cells_wide
        || th > ctx.config.max_cells_high
        || tw * th > ctx.config.max_cell_area;
    if !too_big || depth >= ctx.config.max_depth {
        push_box(ctx, x0, y0, x1, y1, out);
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
    let col_split = split_projection(&col_values, col_min_part, ctx.config.split_mode);
    let row_split = split_projection(&row_values, row_min_part, ctx.config.split_mode);

    match (col_split, row_split) {
        (Some((cx, col_ratio)), Some((ry, row_ratio))) => {
            let long_x = tw as f64 / ctx.config.max_cells_wide.max(1) as f64;
            let long_y = th as f64 / ctx.config.max_cells_high.max(1) as f64;
            if col_ratio / long_x.max(1.0) <= row_ratio / long_y.max(1.0) {
                recurse_boxes(ctx, x0, y0, x0 + cx, y1, depth + 1, out);
                recurse_boxes(ctx, x0 + cx, y0, x1, y1, depth + 1, out);
            } else {
                recurse_boxes(ctx, x0, y0, x1, y0 + ry, depth + 1, out);
                recurse_boxes(ctx, x0, y0 + ry, x1, y1, depth + 1, out);
            }
        }
        (Some((cx, _)), None) => {
            recurse_boxes(ctx, x0, y0, x0 + cx, y1, depth + 1, out);
            recurse_boxes(ctx, x0 + cx, y0, x1, y1, depth + 1, out);
        }
        (None, Some((ry, _))) => {
            recurse_boxes(ctx, x0, y0, x1, y0 + ry, depth + 1, out);
            recurse_boxes(ctx, x0, y0 + ry, x1, y1, depth + 1, out);
        }
        (None, None) => push_box(ctx, x0, y0, x1, y1, out),
    }
}

fn push_box(
    ctx: &SplitCtx<'_>,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    out: &mut Vec<HalfOpenBoxU>,
) {
    if let Some(b) = HalfOpenBoxU::clamp_with_pad(
        x0.saturating_mul(ctx.config.cell_size),
        y0.saturating_mul(ctx.config.cell_size),
        x1.saturating_mul(ctx.config.cell_size),
        y1.saturating_mul(ctx.config.cell_size),
        ctx.width,
        ctx.height,
        ctx.config.pad,
    ) {
        out.push(b);
    }
}

fn active_count_in(
    active: &[u8],
    cols: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> usize {
    let mut count = 0usize;
    for y in y0..y1 {
        let row = y * cols;
        for x in x0..x1 {
            count += usize::from(active[row + x] != 0);
        }
    }
    count
}

fn split_projection(
    values: &[u32],
    min_part: usize,
    mode: ProjectionSplitMode,
) -> Option<(usize, f64)> {
    match mode {
        ProjectionSplitMode::BestValley {
            valley_frac_num,
            valley_frac_den,
        } => valley_split(values, min_part, valley_frac_num, valley_frac_den),
        ProjectionSplitMode::ForcedValley {
            search_radius,
            max_ratio_num,
            max_ratio_den,
        } => forced_split(
            values,
            min_part,
            search_radius,
            max_ratio_num,
            max_ratio_den,
        ),
    }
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

fn forced_split(
    values: &[u32],
    min_part: usize,
    max_span: usize,
    max_ratio_num: u32,
    max_ratio_den: u32,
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
        .saturating_mul(max_ratio_den)
        <= total.saturating_mul(max_ratio_num)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_connected_count_grid_on_projection_valley() {
        let counts = [
            8, 8, 0, 8, 8, //
            8, 8, 0, 8, 8, //
            8, 8, 0, 8, 8, //
        ];
        let boxer = ProjectionSplitBoxer::new(ProjectionSplitBoxConfig {
            active_threshold: 1,
            seed_threshold: None,
            cell_size: 4,
            max_cells_wide: 2,
            max_cells_high: 8,
            max_cell_area: 64,
            max_depth: 4,
            pad: 0,
            split_mode: ProjectionSplitMode::BestValley {
                valley_frac_num: 30,
                valley_frac_den: 100,
            },
        });
        let mut scratch = ProjectionSplitBoxScratch::default();
        let mut out = Vec::new();

        let report = boxer.split(
            ProjectionSplitBoxArgs {
                counts: &counts,
                cols: 5,
                rows: 3,
                width: 20,
                height: 12,
            },
            &mut scratch,
            &mut out,
        );

        assert_eq!(report.components, 2);
        assert_eq!(report.boxes, 2);
        assert_eq!(
            out,
            vec![
                HalfOpenBoxU {
                    x0: 0,
                    y0: 0,
                    x1: 8,
                    y1: 12,
                },
                HalfOpenBoxU {
                    x0: 12,
                    y0: 0,
                    x1: 20,
                    y1: 12,
                },
            ]
        );
    }

    #[test]
    fn drops_components_without_seed() {
        let counts = [16, 16, 16, 16];
        let boxer = ProjectionSplitBoxer::new(ProjectionSplitBoxConfig {
            active_threshold: 16,
            seed_threshold: Some(24),
            cell_size: 8,
            max_cells_wide: 4,
            max_cells_high: 4,
            max_cell_area: 16,
            max_depth: 2,
            pad: 0,
            split_mode: ProjectionSplitMode::ForcedValley {
                search_radius: 16,
                max_ratio_num: 75,
                max_ratio_den: 100,
            },
        });
        let mut scratch = ProjectionSplitBoxScratch::default();
        let mut out = Vec::new();

        let report = boxer.split(
            ProjectionSplitBoxArgs {
                counts: &counts,
                cols: 2,
                rows: 2,
                width: 16,
                height: 16,
            },
            &mut scratch,
            &mut out,
        );

        assert_eq!(report.components, 0);
        assert!(out.is_empty());
    }
}
