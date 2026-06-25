use crate::ByteMaskRoiBounds;

#[derive(Debug)]
pub struct CountGridRoiScoreArgs<'a, R> {
    pub counts: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
    pub roi: R,
}

#[derive(Debug)]
pub struct CountGridRoiStatsArgs<'a, R> {
    pub counts: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
    pub roi: R,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiScoreConfig {
    pub tile_size: usize,
    pub threshold: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiStatsConfig {
    pub tile_size: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiScoreReport {
    pub score: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiStatsReport {
    pub valid: bool,
    pub sum: usize,
    pub active: usize,
    pub max_count: usize,
    pub tile_area: usize,
    pub pixel_area: usize,
    pub aspect_x100: usize,
    pub edge_touches: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiScoreScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiStatsScratch;

pub struct CountGridRoiSignatureScorer {
    config: CountGridRoiScoreConfig,
}

pub struct CountGridRoiProbeScorer {
    config: CountGridRoiScoreConfig,
}

pub struct CountGridRoiStatsCollector {
    config: CountGridRoiStatsConfig,
}

pub type TraceCountGridRoiScoreArgs<'a, R> = CountGridRoiScoreArgs<'a, R>;
pub type TraceCountGridRoiScoreConfig = CountGridRoiScoreConfig;
pub type TraceCountGridRoiScoreReport = CountGridRoiScoreReport;
pub type TraceCountGridRoiStatsArgs<'a, R> = CountGridRoiStatsArgs<'a, R>;
pub type TraceCountGridRoiStatsConfig = CountGridRoiStatsConfig;
pub type TraceCountGridRoiStatsReport = CountGridRoiStatsReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceCountGridRoiScoreScratch {
    score: CountGridRoiScoreScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceCountGridRoiStatsScratch {
    stats: CountGridRoiStatsScratch,
}

pub struct TraceCountGridRoiSignatureScorer {
    config: TraceCountGridRoiScoreConfig,
}

pub struct TraceCountGridRoiProbeScorer {
    config: TraceCountGridRoiScoreConfig,
}

pub struct TraceCountGridRoiStatsCollector {
    config: TraceCountGridRoiStatsConfig,
}

pub type TraceCountGridRoiScoreCleanArgs<'a, R> = TraceCountGridRoiScoreArgs<'a, R>;
pub type TraceCountGridRoiScoreCleanConfig = TraceCountGridRoiScoreConfig;
pub type TraceCountGridRoiScoreCleanReport = TraceCountGridRoiScoreReport;
pub type TraceCountGridRoiScoreCleanScratch = TraceCountGridRoiScoreScratch;
pub type TraceCountGridRoiStatsCleanArgs<'a, R> = TraceCountGridRoiStatsArgs<'a, R>;
pub type TraceCountGridRoiStatsCleanConfig = TraceCountGridRoiStatsConfig;
pub type TraceCountGridRoiStatsCleanReport = TraceCountGridRoiStatsReport;
pub type TraceCountGridRoiStatsCleanScratch = TraceCountGridRoiStatsScratch;

pub struct TraceCountGridRoiSignatureScoreCleaner {
    scorer: TraceCountGridRoiSignatureScorer,
}

pub struct TraceCountGridRoiProbeScoreCleaner {
    scorer: TraceCountGridRoiProbeScorer,
}

pub struct TraceCountGridRoiStatsCleaner {
    collector: TraceCountGridRoiStatsCollector,
}

impl CountGridRoiStatsCollector {
    pub fn new(config: CountGridRoiStatsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRoiStatsConfig {
        self.config
    }

    pub fn collect<R: ByteMaskRoiBounds>(
        &self,
        args: CountGridRoiStatsArgs<'_, R>,
        _scratch: &mut CountGridRoiStatsScratch,
    ) -> CountGridRoiStatsReport {
        count_grid_roi_stats(args, self.config)
    }
}

impl TraceCountGridRoiStatsCollector {
    pub fn new(config: TraceCountGridRoiStatsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCountGridRoiStatsConfig {
        self.config
    }

    pub fn collect<R: ByteMaskRoiBounds>(
        &self,
        args: TraceCountGridRoiStatsArgs<'_, R>,
        scratch: &mut TraceCountGridRoiStatsScratch,
    ) -> TraceCountGridRoiStatsReport {
        CountGridRoiStatsCollector::new(self.config).collect(args, &mut scratch.stats)
    }
}

impl CountGridRoiSignatureScorer {
    pub fn new(config: CountGridRoiScoreConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRoiScoreConfig {
        self.config
    }

    pub fn score<R: ByteMaskRoiBounds>(
        &self,
        args: CountGridRoiScoreArgs<'_, R>,
        _scratch: &mut CountGridRoiScoreScratch,
    ) -> CountGridRoiScoreReport {
        CountGridRoiScoreReport {
            score: count_grid_roi_signature_score(args, self.config),
        }
    }
}

impl TraceCountGridRoiSignatureScorer {
    pub fn new(config: TraceCountGridRoiScoreConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCountGridRoiScoreConfig {
        self.config
    }

    pub fn score<R: ByteMaskRoiBounds>(
        &self,
        args: TraceCountGridRoiScoreArgs<'_, R>,
        scratch: &mut TraceCountGridRoiScoreScratch,
    ) -> TraceCountGridRoiScoreReport {
        CountGridRoiSignatureScorer::new(self.config).score(args, &mut scratch.score)
    }
}

impl CountGridRoiProbeScorer {
    pub fn new(config: CountGridRoiScoreConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRoiScoreConfig {
        self.config
    }

    pub fn score<R: ByteMaskRoiBounds>(
        &self,
        args: CountGridRoiScoreArgs<'_, R>,
        _scratch: &mut CountGridRoiScoreScratch,
    ) -> CountGridRoiScoreReport {
        CountGridRoiScoreReport {
            score: count_grid_roi_probe_score(args, self.config),
        }
    }
}

impl TraceCountGridRoiProbeScorer {
    pub fn new(config: TraceCountGridRoiScoreConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCountGridRoiScoreConfig {
        self.config
    }

    pub fn score<R: ByteMaskRoiBounds>(
        &self,
        args: TraceCountGridRoiScoreArgs<'_, R>,
        scratch: &mut TraceCountGridRoiScoreScratch,
    ) -> TraceCountGridRoiScoreReport {
        CountGridRoiProbeScorer::new(self.config).score(args, &mut scratch.score)
    }
}

impl TraceCountGridRoiSignatureScoreCleaner {
    pub fn new(config: TraceCountGridRoiScoreCleanConfig) -> Self {
        Self {
            scorer: TraceCountGridRoiSignatureScorer::new(config),
        }
    }

    pub fn config(&self) -> TraceCountGridRoiScoreCleanConfig {
        self.scorer.config()
    }

    pub fn score<R: ByteMaskRoiBounds>(
        &self,
        args: TraceCountGridRoiScoreCleanArgs<'_, R>,
        scratch: &mut TraceCountGridRoiScoreCleanScratch,
    ) -> TraceCountGridRoiScoreCleanReport {
        self.scorer.score(args, scratch)
    }
}

impl TraceCountGridRoiProbeScoreCleaner {
    pub fn new(config: TraceCountGridRoiScoreCleanConfig) -> Self {
        Self {
            scorer: TraceCountGridRoiProbeScorer::new(config),
        }
    }

    pub fn config(&self) -> TraceCountGridRoiScoreCleanConfig {
        self.scorer.config()
    }

    pub fn score<R: ByteMaskRoiBounds>(
        &self,
        args: TraceCountGridRoiScoreCleanArgs<'_, R>,
        scratch: &mut TraceCountGridRoiScoreCleanScratch,
    ) -> TraceCountGridRoiScoreCleanReport {
        self.scorer.score(args, scratch)
    }
}

impl TraceCountGridRoiStatsCleaner {
    pub fn new(config: TraceCountGridRoiStatsCleanConfig) -> Self {
        Self {
            collector: TraceCountGridRoiStatsCollector::new(config),
        }
    }

    pub fn config(&self) -> TraceCountGridRoiStatsCleanConfig {
        self.collector.config()
    }

    pub fn collect<R: ByteMaskRoiBounds>(
        &self,
        args: TraceCountGridRoiStatsCleanArgs<'_, R>,
        scratch: &mut TraceCountGridRoiStatsCleanScratch,
    ) -> TraceCountGridRoiStatsCleanReport {
        self.collector.collect(args, scratch)
    }
}

fn count_grid_roi_stats<R: ByteMaskRoiBounds>(
    args: CountGridRoiStatsArgs<'_, R>,
    config: CountGridRoiStatsConfig,
) -> CountGridRoiStatsReport {
    let Some((cols, rows)) =
        count_grid_shape(args.frame_width, args.frame_height, config.tile_size)
    else {
        return CountGridRoiStatsReport::default();
    };
    if args.counts.len() < cols.saturating_mul(rows) {
        return CountGridRoiStatsReport::default();
    }

    let x0 = args.roi.x0().min(args.frame_width);
    let y0 = args.roi.y0().min(args.frame_height);
    let x1 = args.roi.x1().min(args.frame_width);
    let y1 = args.roi.y1().min(args.frame_height);
    let width = x1.saturating_sub(x0);
    let height = y1.saturating_sub(y0);
    let pixel_area = width.saturating_mul(height);
    if pixel_area == 0 {
        return CountGridRoiStatsReport::default();
    }

    let Some((tx0, ty0, tx1, ty1)) = roi_tile_bounds(
        args.roi,
        args.frame_width,
        args.frame_height,
        config.tile_size,
        cols,
        rows,
    ) else {
        return CountGridRoiStatsReport::default();
    };

    let mut sum = 0usize;
    let mut active = 0usize;
    let mut max_count = 0usize;
    for ty in ty0..ty1 {
        let row = ty * cols;
        for tx in tx0..tx1 {
            let count = args.counts[row + tx] as usize;
            sum += count;
            active += usize::from(count != 0);
            max_count = max_count.max(count);
        }
    }

    let tile_area = tx1
        .saturating_sub(tx0)
        .saturating_mul(ty1.saturating_sub(ty0))
        .max(1);
    let min_side = width.min(height).max(1);
    let max_side = width.max(height);
    let aspect_x100 = max_side.saturating_mul(100) / min_side;
    let edge_touches = usize::from(x0 == 0)
        + usize::from(y0 == 0)
        + usize::from(x1 >= args.frame_width)
        + usize::from(y1 >= args.frame_height);

    CountGridRoiStatsReport {
        valid: true,
        sum,
        active,
        max_count,
        tile_area,
        pixel_area,
        aspect_x100,
        edge_touches,
    }
}

fn count_grid_roi_signature_score<R: ByteMaskRoiBounds>(
    args: CountGridRoiScoreArgs<'_, R>,
    config: CountGridRoiScoreConfig,
) -> i64 {
    let Some((cols, rows)) =
        count_grid_shape(args.frame_width, args.frame_height, config.tile_size)
    else {
        return i64::MIN;
    };
    if args.counts.len() < cols.saturating_mul(rows) {
        return i64::MIN;
    }

    let Some((tx0, ty0, tx1, ty1)) = roi_tile_bounds(
        args.roi,
        args.frame_width,
        args.frame_height,
        config.tile_size,
        cols,
        rows,
    ) else {
        return i64::MIN;
    };
    let tile_w = tx1.saturating_sub(tx0);
    let tile_h = ty1.saturating_sub(ty0);

    let mut active_tiles = 0usize;
    let mut evidence = 0usize;
    let mut min_tx = tx1;
    let mut max_tx = tx0;
    let mut min_ty = ty1;
    let mut max_ty = ty0;
    let mut max_row_active = 0usize;
    let mut active_rows = 0usize;
    for ty in ty0..ty1 {
        let row = ty * cols;
        let mut row_active = 0usize;
        for tx in tx0..tx1 {
            let count = args.counts[row + tx] as usize;
            if count < config.threshold as usize {
                continue;
            }
            row_active += 1;
            active_tiles += 1;
            evidence += count;
            min_tx = min_tx.min(tx);
            max_tx = max_tx.max(tx);
            min_ty = min_ty.min(ty);
            max_ty = max_ty.max(ty);
        }
        if row_active > 0 {
            active_rows += 1;
            max_row_active = max_row_active.max(row_active);
        }
    }
    if active_tiles < 2 || min_tx > max_tx || min_ty > max_ty {
        return i64::MIN;
    }

    let mut max_col_active = 0usize;
    let mut active_cols = 0usize;
    for tx in tx0..tx1 {
        let mut col_active = 0usize;
        for ty in ty0..ty1 {
            if args.counts[ty * cols + tx] >= config.threshold {
                col_active += 1;
            }
        }
        if col_active > 0 {
            active_cols += 1;
            max_col_active = max_col_active.max(col_active);
        }
    }

    let active_w = max_tx.saturating_sub(min_tx) + 1;
    let active_h = max_ty.saturating_sub(min_ty) + 1;
    if active_w < 2 || active_h < 2 || active_rows < 2 || active_cols < 2 {
        return i64::MIN;
    }

    let span_area = active_w.saturating_mul(active_h).max(1);
    let tile_area = tile_w.saturating_mul(tile_h).max(1);
    let density_x1000 = active_tiles.saturating_mul(1000) / span_area;
    let row_support_x100 = max_row_active.saturating_mul(100) / active_w.max(1);
    let col_support_x100 = max_col_active.saturating_mul(100) / active_h.max(1);
    let axis_support_x100 = row_support_x100.min(col_support_x100);
    let min_side = active_w.min(active_h).max(1);
    let max_side = active_w.max(active_h);
    let aspect_x100 = max_side.saturating_mul(100) / min_side;
    let aspect_penalty = aspect_x100.saturating_sub(220) as i64;

    (evidence as i64 / 4)
        .saturating_add((active_tiles as i64).saturating_mul(16))
        .saturating_add(density_x1000 as i64)
        .saturating_add((axis_support_x100 as i64).saturating_mul(4))
        .saturating_sub((tile_area as i64).saturating_mul(5))
        .saturating_sub(aspect_penalty.saturating_mul(4))
}

fn count_grid_roi_probe_score<R: ByteMaskRoiBounds>(
    args: CountGridRoiScoreArgs<'_, R>,
    config: CountGridRoiScoreConfig,
) -> i64 {
    let Some((cols, rows)) =
        count_grid_shape(args.frame_width, args.frame_height, config.tile_size)
    else {
        return i64::MIN;
    };
    if args.counts.len() < cols.saturating_mul(rows) {
        return i64::MIN;
    }

    let Some((tx0, ty0, tx1, ty1)) = roi_tile_bounds(
        args.roi,
        args.frame_width,
        args.frame_height,
        config.tile_size,
        cols,
        rows,
    ) else {
        return i64::MIN;
    };
    let tile_w = tx1.saturating_sub(tx0);
    let tile_h = ty1.saturating_sub(ty0);

    let mut sample_sum = 0usize;
    let mut active_samples = 0usize;
    let mut row_hits = 0usize;
    let mut col_hits = [0u8; 5];
    for row_index in 0..5 {
        let ty = ty0 + tile_h.saturating_mul(row_index * 2 + 1) / 10;
        let mut row_active = 0usize;
        for (col_index, col_hit) in col_hits.iter_mut().enumerate() {
            let tx = tx0 + tile_w.saturating_mul(col_index * 2 + 1) / 10;
            let count = args.counts[ty.min(rows - 1) * cols + tx.min(cols - 1)] as usize;
            sample_sum += count;
            if count >= config.threshold as usize {
                active_samples += 1;
                row_active += 1;
                *col_hit = 1;
            }
        }
        row_hits += usize::from(row_active > 0);
    }

    let col_hits = col_hits.iter().filter(|&&hit| hit != 0).count();
    if active_samples < 2 || row_hits < 2 || col_hits < 2 {
        return i64::MIN;
    }

    let min_side = tile_w.min(tile_h).max(1);
    let max_side = tile_w.max(tile_h);
    let aspect_x100 = max_side.saturating_mul(100) / min_side;
    let aspect_penalty = aspect_x100.saturating_sub(240) as i64;
    let tile_area = tile_w.saturating_mul(tile_h);

    (sample_sum as i64)
        .saturating_mul(6)
        .saturating_add((active_samples as i64).saturating_mul(96))
        .saturating_add((row_hits as i64).saturating_mul(80))
        .saturating_add((col_hits as i64).saturating_mul(80))
        .saturating_sub((tile_area as i64).saturating_mul(4))
        .saturating_sub(aspect_penalty.saturating_mul(4))
}

fn count_grid_shape(
    frame_width: usize,
    frame_height: usize,
    tile_size: usize,
) -> Option<(usize, usize)> {
    if tile_size == 0 {
        return None;
    }
    let cols = frame_width.div_ceil(tile_size);
    let rows = frame_height.div_ceil(tile_size);
    (cols != 0 && rows != 0).then_some((cols, rows))
}

fn roi_tile_bounds<R: ByteMaskRoiBounds>(
    roi: R,
    frame_width: usize,
    frame_height: usize,
    tile_size: usize,
    cols: usize,
    rows: usize,
) -> Option<(usize, usize, usize, usize)> {
    let x0 = roi.x0().min(frame_width);
    let y0 = roi.y0().min(frame_height);
    let x1 = roi.x1().min(frame_width);
    let y1 = roi.y1().min(frame_height);
    let tx0 = (x0 / tile_size).min(cols);
    let ty0 = (y0 / tile_size).min(rows);
    let tx1 = x1.div_ceil(tile_size).min(cols);
    let ty1 = y1.div_ceil(tile_size).min(rows);
    (tx0 < tx1 && ty0 < ty1).then_some((tx0, ty0, tx1, ty1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ByteMaskRoi;

    #[test]
    fn scores_count_grid_roi_signature() {
        let counts = vec![0, 0, 0, 0, 0, 20, 22, 0, 0, 24, 18, 0, 0, 0, 0, 0];
        let scorer = CountGridRoiSignatureScorer::new(CountGridRoiScoreConfig {
            tile_size: 8,
            threshold: 16,
        });
        let mut scratch = CountGridRoiScoreScratch;

        let report = scorer.score(
            CountGridRoiScoreArgs {
                counts: &counts,
                frame_width: 32,
                frame_height: 32,
                roi: ByteMaskRoi {
                    x0: 8,
                    y0: 8,
                    x1: 24,
                    y1: 24,
                },
            },
            &mut scratch,
        );

        assert!(report.score > 0);
    }

    #[test]
    fn collects_count_grid_roi_stats() {
        let counts = vec![0, 1, 2, 0, 3, 4, 0, 0, 0, 0, 5, 6, 0, 0, 0, 0];
        let collector = CountGridRoiStatsCollector::new(CountGridRoiStatsConfig { tile_size: 8 });
        let mut scratch = CountGridRoiStatsScratch;

        let report = collector.collect(
            CountGridRoiStatsArgs {
                counts: &counts,
                frame_width: 32,
                frame_height: 32,
                roi: ByteMaskRoi {
                    x0: 8,
                    y0: 0,
                    x1: 32,
                    y1: 24,
                },
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            CountGridRoiStatsReport {
                valid: true,
                sum: 18,
                active: 5,
                max_count: 6,
                tile_area: 9,
                pixel_area: 24 * 24,
                aspect_x100: 100,
                edge_touches: 2,
            }
        );
    }

    #[test]
    fn rejects_sparse_count_grid_roi_signature() {
        let counts = vec![0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let scorer = CountGridRoiSignatureScorer::new(CountGridRoiScoreConfig {
            tile_size: 8,
            threshold: 16,
        });
        let mut scratch = CountGridRoiScoreScratch;

        let report = scorer.score(
            CountGridRoiScoreArgs {
                counts: &counts,
                frame_width: 32,
                frame_height: 32,
                roi: ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 32,
                    y1: 32,
                },
            },
            &mut scratch,
        );

        assert_eq!(report.score, i64::MIN);
    }

    #[test]
    fn scores_count_grid_roi_probe() {
        let counts = vec![
            20, 0, 20, 0, 20, 0, 20, 0, 20, 0, 20, 0, 20, 0, 20, 0, 20, 0, 20, 0, 20, 0, 20, 0, 20,
        ];
        let scorer = CountGridRoiProbeScorer::new(CountGridRoiScoreConfig {
            tile_size: 8,
            threshold: 16,
        });
        let mut scratch = CountGridRoiScoreScratch;

        let report = scorer.score(
            CountGridRoiScoreArgs {
                counts: &counts,
                frame_width: 40,
                frame_height: 40,
                roi: ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 40,
                    y1: 40,
                },
            },
            &mut scratch,
        );

        assert!(report.score > 0);
    }

    #[test]
    fn trace_scores_count_grid_roi_signature_and_probe() {
        let counts = vec![0, 0, 0, 0, 0, 20, 22, 0, 0, 24, 18, 0, 0, 0, 0, 0];
        let config = TraceCountGridRoiScoreConfig {
            tile_size: 8,
            threshold: 16,
        };
        let roi = ByteMaskRoi {
            x0: 8,
            y0: 8,
            x1: 24,
            y1: 24,
        };
        let mut scratch = TraceCountGridRoiScoreScratch::default();

        let signature = TraceCountGridRoiSignatureScorer::new(config).score(
            TraceCountGridRoiScoreArgs {
                counts: &counts,
                frame_width: 32,
                frame_height: 32,
                roi,
            },
            &mut scratch,
        );
        let probe = TraceCountGridRoiProbeScorer::new(config).score(
            TraceCountGridRoiScoreArgs {
                counts: &counts,
                frame_width: 32,
                frame_height: 32,
                roi,
            },
            &mut scratch,
        );

        assert!(signature.score > 0);
        assert!(probe.score > 0);
    }

    #[test]
    fn trace_collects_count_grid_roi_stats() {
        let counts = vec![0, 1, 2, 0, 3, 4, 0, 0, 0, 0, 5, 6, 0, 0, 0, 0];
        let collector =
            TraceCountGridRoiStatsCollector::new(TraceCountGridRoiStatsConfig { tile_size: 8 });
        let mut scratch = TraceCountGridRoiStatsScratch::default();

        let report = collector.collect(
            TraceCountGridRoiStatsArgs {
                counts: &counts,
                frame_width: 32,
                frame_height: 32,
                roi: ByteMaskRoi {
                    x0: 8,
                    y0: 0,
                    x1: 32,
                    y1: 24,
                },
            },
            &mut scratch,
        );

        assert_eq!(report.sum, 18);
        assert_eq!(report.active, 5);
        assert!(report.valid);
    }
}
