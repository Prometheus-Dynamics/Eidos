use crate::{
    ByteMaskRoi, ComponentRunSpan, ComponentRunSpanFromEntry, CountGridShapeGate,
    CountGridShapeGateArgs, CountGridShapeGateConfig, CountGridShapeGateScratch, Tile8StatsArgs,
    Tile8StatsCollector, Tile8StatsScratch, Tile8SumArgs, Tile8SumCollector, Tile8SumScratch,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct CountGridActiveNeighborhoodArgs<'a> {
    pub counts: &'a [u8],
    pub cols: usize,
    pub rows: usize,
    pub row: usize,
    pub col3: &'a mut [u8],
    pub col5: &'a mut [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountGridActiveNeighborhoodConfig {
    pub active_threshold: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridActiveNeighborhoodReport {
    pub columns: usize,
    pub initial_n3: u8,
    pub initial_n5: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridActiveNeighborhoodScratch;

pub struct CountGridActiveNeighborhoodBuilder {
    config: CountGridActiveNeighborhoodConfig,
}

#[derive(Debug)]
pub struct CountGridNeighborhoodAdvanceArgs<'a> {
    pub tx: usize,
    pub cols: usize,
    pub col3: &'a [u8],
    pub col5: &'a [u8],
    pub n3: &'a mut u8,
    pub n5: &'a mut u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridNeighborhoodAdvanceConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridNeighborhoodAdvanceReport {
    pub advanced: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridNeighborhoodAdvanceScratch;

pub struct CountGridNeighborhoodAdvancer {
    config: CountGridNeighborhoodAdvanceConfig,
}

#[derive(Debug)]
pub struct SeedGridRunCountArgs<'a> {
    pub seed_ring: &'a [u8],
    pub tmp: &'a mut [u8],
    pub cols: usize,
    pub top_slot: Option<usize>,
    pub mid_slot: usize,
    pub bottom_slot: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeedGridRunCountConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeedGridRunCountReport {
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeedGridRunCountScratch;

pub struct SeedGridRunCounter {
    config: SeedGridRunCountConfig,
}

#[derive(Debug)]
pub struct CountGridSeedRoiRunCountArgs<'a> {
    pub counts: &'a [u8],
    pub gray: &'a [u8],
    pub stride: usize,
    pub cols: usize,
    pub rows: usize,
    pub tile_size: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountGridSeedRoiRunCountConfig {
    pub active_threshold: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridSeedRoiRunCountReport {
    pub roi_runs: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridSeedRoiRunCountScratch {
    pub col3: Vec<u8>,
    pub col5: Vec<u8>,
    pub seed_ring: Vec<u8>,
    pub tmp: Vec<u8>,
    neighborhood: CountGridActiveNeighborhoodScratch,
    neighborhood_advance: CountGridNeighborhoodAdvanceScratch,
    seed_run: SeedGridRunCountScratch,
    tile_stats: Tile8StatsScratch,
    tile_sum: Tile8SumScratch,
}

pub struct CountGridSeedRoiRunCounter {
    config: CountGridSeedRoiRunCountConfig,
}

pub type CountGridSeedRoiRunCountCleanArgs<'a> = CountGridSeedRoiRunCountArgs<'a>;
pub type CountGridSeedRoiRunCountCleanConfig = CountGridSeedRoiRunCountConfig;
pub type CountGridSeedRoiRunCountCleanReport = CountGridSeedRoiRunCountReport;
pub type CountGridSeedRoiRunCountCleanScratch = CountGridSeedRoiRunCountScratch;

pub struct CountGridSeedRoiRunCountCleaner {
    counter: CountGridSeedRoiRunCounter,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridComponent {
    pub min_col: usize,
    pub min_row: usize,
    pub max_col: usize,
    pub max_row: usize,
    pub active_tiles: usize,
    pub evidence: usize,
}

#[derive(Debug)]
pub struct CountGridComponentCollectArgs<'a> {
    pub counts: &'a [u8],
    pub active_mask: Option<&'a [u8]>,
    pub cols: usize,
    pub rows: usize,
    pub col0: usize,
    pub row0: usize,
    pub col1: usize,
    pub row1: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridComponentCollectConfig {
    pub threshold: u8,
    pub bridge_one_inactive_tile: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridComponentCollectReport {
    pub component_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridComponentCollectScratch {
    pub seen: Vec<u8>,
    pub stack: Vec<usize>,
}

pub struct CountGridComponentCollector {
    config: CountGridComponentCollectConfig,
}

#[derive(Debug)]
pub struct CountGridComponentRoiArgs<'a> {
    pub counts: &'a [u8],
    pub cols: usize,
    pub rows: usize,
    pub frame_width: usize,
    pub frame_height: usize,
    pub tile_size: usize,
}

#[derive(Debug)]
pub struct CountGridComponentRoiGateArgs<R> {
    pub source_roi: R,
    pub component: CountGridComponent,
    pub frame_width: usize,
    pub frame_height: usize,
    pub tile_size: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountGridComponentRoiConfig {
    pub threshold: u8,
    pub bridge_one_inactive_tile: bool,
    pub min_evidence: usize,
    pub max_aspect_num: usize,
    pub pad: usize,
    pub max_frame_area_num: usize,
    pub max_frame_area_den: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridComponentRoiGateConfig {
    pub pad: usize,
    pub min_tiles: usize,
    pub min_evidence: usize,
    pub min_density_x1000: usize,
    pub max_density_x1000: usize,
    pub max_aspect_x100: usize,
    pub shape: CountGridShapeGateConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridComponentRoiReport {
    pub component_count: usize,
    pub kept_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridComponentRoiGateReport {
    pub roi: Option<ByteMaskRoi>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridComponentRoiScratch {
    pub collect: CountGridComponentCollectScratch,
    pub components: Vec<CountGridComponent>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridComponentRoiGateScratch {
    shape: CountGridShapeGateScratch,
}

pub struct CountGridComponentRoiExtractor {
    config: CountGridComponentRoiConfig,
}

pub struct CountGridComponentRoiGate {
    config: CountGridComponentRoiGateConfig,
}

#[derive(Debug)]
pub struct CountGridHybridRoiArgs<'a> {
    pub counts: &'a [u8],
    pub cols: usize,
    pub rows: usize,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountGridHybridRoiConfig {
    pub tile_size: usize,
    pub tile_threshold: u8,
    pub support_mode: CountGridHybridSupportMode,
    pub support_min: usize,
    pub max_aspect_num: usize,
    pub base_pad: usize,
    pub seed_threshold: u8,
    pub seed_support_min: usize,
    pub seed_grow_tiles: usize,
    pub seed_pad: usize,
    pub weak_support_min: usize,
    pub weak_pad: usize,
    pub weak_cap_num: usize,
    pub weak_cap_den: usize,
    pub split_cap_num: usize,
    pub split_cap_den: usize,
    pub max_frame_area_num: usize,
    pub max_frame_area_den: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CountGridHybridSupportMode {
    #[default]
    ActiveTiles,
    Evidence,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridHybridRoiReport {
    pub label_count: usize,
    pub roi_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridHybridRoiScratch {
    pub run_label: CountGridRunLabelScratch,
    pub split_active: Vec<u8>,
    pub seed_components: Vec<CountGridComponent>,
    pub seed_boxes: Vec<ByteMaskRoi>,
    seed_component_collect: CountGridComponentCollectScratch,
}

pub struct CountGridHybridRoiExtractor {
    config: CountGridHybridRoiConfig,
}

pub type CountGridHybridRoiCleanArgs<'a> = CountGridHybridRoiArgs<'a>;
pub type CountGridHybridRoiCleanConfig = CountGridHybridRoiConfig;
pub type CountGridHybridRoiCleanReport = CountGridHybridRoiReport;
pub type CountGridHybridRoiCleanScratch = CountGridHybridRoiScratch;

pub struct CountGridHybridRoiCleaner {
    extractor: CountGridHybridRoiExtractor,
}

#[derive(Debug)]
pub struct CountGridTileRoiBoxArgs {
    pub min_col: usize,
    pub min_row: usize,
    pub max_col: usize,
    pub max_row: usize,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridTileRoiBoxConfig {
    pub tile_size: usize,
    pub pad: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridTileRoiBoxReport {
    pub roi: Option<ByteMaskRoi>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridTileRoiBoxScratch;

pub struct CountGridTileRoiBoxer {
    config: CountGridTileRoiBoxConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridLabeledRun {
    pub row: usize,
    pub col0: usize,
    pub col1: usize,
    pub label: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRunComponent {
    pub min_col: usize,
    pub min_row: usize,
    pub max_col_exclusive: usize,
    pub max_row_exclusive: usize,
    pub active_tiles: usize,
    pub evidence: usize,
    pub max_count: u8,
}

#[derive(Debug)]
pub struct CountGridRunLabelArgs<'a> {
    pub counts: &'a [u8],
    pub cols: usize,
    pub rows: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRunLabelConfig {
    pub threshold: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRunLabelReport {
    pub label_count: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridRunLabelScratch {
    pub parent: Vec<usize>,
    pub prev_runs: Vec<CountGridLabeledRun>,
    pub curr_runs: Vec<CountGridLabeledRun>,
    pub runs: Vec<CountGridLabeledRun>,
    pub components: Vec<CountGridRunComponent>,
}

pub type CountGridEntryRunLabelArgs<'a> = CountGridRunLabelArgs<'a>;
pub type CountGridEntryRunLabelConfig = CountGridRunLabelConfig;
pub type CountGridEntryRunLabelReport = CountGridRunLabelReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CountGridEntryRunLabelScratch<R> {
    pub parent: Vec<usize>,
    pub runs: Vec<R>,
    pub components: Vec<CountGridRunComponent>,
    label: CountGridRunLabelScratch,
}

impl<R> Default for CountGridEntryRunLabelScratch<R> {
    fn default() -> Self {
        Self {
            parent: Vec::new(),
            runs: Vec::new(),
            components: Vec::new(),
            label: CountGridRunLabelScratch::default(),
        }
    }
}

pub struct CountGridRunLabeler {
    config: CountGridRunLabelConfig,
}

pub struct CountGridEntryRunLabeler {
    config: CountGridEntryRunLabelConfig,
}

impl CountGridActiveNeighborhoodBuilder {
    pub fn new(config: CountGridActiveNeighborhoodConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridActiveNeighborhoodConfig {
        self.config
    }

    pub fn build(
        &self,
        args: CountGridActiveNeighborhoodArgs<'_>,
        _scratch: &mut CountGridActiveNeighborhoodScratch,
    ) -> CountGridActiveNeighborhoodReport {
        let cols = args.cols.min(args.col3.len()).min(args.col5.len());
        if cols == 0 || args.rows == 0 || args.row >= args.rows {
            return CountGridActiveNeighborhoodReport::default();
        }

        for tx in 0..cols {
            args.col3[tx] = self.count_column(args.counts, args.cols, args.rows, args.row, tx, 1);
            args.col5[tx] = self.count_column(args.counts, args.cols, args.rows, args.row, tx, 2);
        }

        let initial_n3 = args.col3[0].saturating_add(if cols > 1 { args.col3[1] } else { 0 });
        let initial_n5 = args.col5[0]
            .saturating_add(if cols > 1 { args.col5[1] } else { 0 })
            .saturating_add(if cols > 2 { args.col5[2] } else { 0 });

        CountGridActiveNeighborhoodReport {
            columns: cols,
            initial_n3,
            initial_n5,
        }
    }

    fn count_column(
        &self,
        counts: &[u8],
        cols: usize,
        rows: usize,
        row: usize,
        col: usize,
        radius: usize,
    ) -> u8 {
        if cols == 0 || col >= cols {
            return 0;
        }
        let y0 = row.saturating_sub(radius);
        let y1 = row.saturating_add(radius).min(rows - 1);
        let mut count = 0u8;
        for y in y0..=y1 {
            let index = y.saturating_mul(cols).saturating_add(col);
            if index < counts.len() && counts[index] >= self.config.active_threshold {
                count = count.saturating_add(1);
            }
        }
        count
    }
}

impl Default for CountGridActiveNeighborhoodBuilder {
    fn default() -> Self {
        Self::new(CountGridActiveNeighborhoodConfig {
            active_threshold: 22,
        })
    }
}

impl CountGridNeighborhoodAdvancer {
    pub fn new(config: CountGridNeighborhoodAdvanceConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridNeighborhoodAdvanceConfig {
        self.config
    }

    pub fn advance(
        &self,
        args: CountGridNeighborhoodAdvanceArgs<'_>,
        _scratch: &mut CountGridNeighborhoodAdvanceScratch,
    ) -> CountGridNeighborhoodAdvanceReport {
        let _ = self.config;
        let cols = args.cols.min(args.col3.len()).min(args.col5.len());
        if args.tx + 1 >= cols {
            return CountGridNeighborhoodAdvanceReport { advanced: false };
        }
        if args.tx >= 1 {
            *args.n3 = args.n3.saturating_sub(args.col3[args.tx - 1]);
        }
        if args.tx + 2 < cols {
            *args.n3 = args.n3.saturating_add(args.col3[args.tx + 2]);
        }
        if args.tx >= 2 {
            *args.n5 = args.n5.saturating_sub(args.col5[args.tx - 2]);
        }
        if args.tx + 3 < cols {
            *args.n5 = args.n5.saturating_add(args.col5[args.tx + 3]);
        }
        CountGridNeighborhoodAdvanceReport { advanced: true }
    }
}

impl Default for CountGridNeighborhoodAdvancer {
    fn default() -> Self {
        Self::new(CountGridNeighborhoodAdvanceConfig)
    }
}

impl SeedGridRunCounter {
    pub fn new(config: SeedGridRunCountConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> SeedGridRunCountConfig {
        self.config
    }

    pub fn count(
        &self,
        args: SeedGridRunCountArgs<'_>,
        _scratch: &mut SeedGridRunCountScratch,
    ) -> SeedGridRunCountReport {
        let _ = self.config;
        if args.cols == 0 || args.tmp.len() < args.cols {
            return SeedGridRunCountReport::default();
        }
        let Some(mid_base) = args.mid_slot.checked_mul(args.cols) else {
            return SeedGridRunCountReport::default();
        };
        if mid_base.saturating_add(args.cols) > args.seed_ring.len() {
            return SeedGridRunCountReport::default();
        }
        let top_base = args
            .top_slot
            .and_then(|slot| slot.checked_mul(args.cols))
            .filter(|base| base.saturating_add(args.cols) <= args.seed_ring.len());
        let bottom_base = args
            .bottom_slot
            .and_then(|slot| slot.checked_mul(args.cols))
            .filter(|base| base.saturating_add(args.cols) <= args.seed_ring.len());

        for tx in 0..args.cols {
            let mut active = args.seed_ring[mid_base + tx];
            if let Some(base) = top_base {
                active |= args.seed_ring[base + tx];
            }
            if let Some(base) = bottom_base {
                active |= args.seed_ring[base + tx];
            }
            args.tmp[tx] = active;
        }

        let mut run_count = 0usize;
        let mut in_run = false;
        for tx in 0..args.cols {
            let mut active = args.tmp[tx];
            if tx > 0 {
                active |= args.tmp[tx - 1];
            }
            if tx + 1 < args.cols {
                active |= args.tmp[tx + 1];
            }
            if active != 0 {
                if !in_run {
                    run_count = run_count.saturating_add(1);
                    in_run = true;
                }
            } else {
                in_run = false;
            }
        }

        SeedGridRunCountReport { run_count }
    }
}

impl Default for SeedGridRunCounter {
    fn default() -> Self {
        Self::new(SeedGridRunCountConfig)
    }
}

impl CountGridSeedRoiRunCounter {
    pub fn new(config: CountGridSeedRoiRunCountConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridSeedRoiRunCountConfig {
        self.config
    }

    pub fn count(
        &self,
        args: CountGridSeedRoiRunCountArgs<'_>,
        scratch: &mut CountGridSeedRoiRunCountScratch,
    ) -> CountGridSeedRoiRunCountReport {
        if args.cols == 0 || args.rows == 0 || args.tile_size != 8 {
            return CountGridSeedRoiRunCountReport::default();
        }
        let tiles = args.cols.saturating_mul(args.rows);
        if args.counts.len() < tiles {
            return CountGridSeedRoiRunCountReport::default();
        }
        let Some(required_rows) = args.rows.checked_mul(args.tile_size) else {
            return CountGridSeedRoiRunCountReport::default();
        };
        let Some(required_cols) = args.cols.checked_mul(args.tile_size) else {
            return CountGridSeedRoiRunCountReport::default();
        };
        if args.stride < required_cols
            || required_rows == 0
            || args.gray.len()
                < required_rows
                    .saturating_sub(1)
                    .saturating_mul(args.stride)
                    .saturating_add(required_cols)
        {
            return CountGridSeedRoiRunCountReport::default();
        }

        scratch.col3.resize(args.cols, 0);
        scratch.col5.resize(args.cols, 0);
        scratch.seed_ring.resize(args.cols.saturating_mul(3), 0);
        scratch.tmp.resize(args.cols, 0);
        scratch.seed_ring.fill(0);

        let neighborhood_builder =
            CountGridActiveNeighborhoodBuilder::new(CountGridActiveNeighborhoodConfig {
                active_threshold: self.config.active_threshold,
            });
        let advancer = CountGridNeighborhoodAdvancer::default();
        let run_counter = SeedGridRunCounter::default();
        let mut roi_runs = 0usize;

        for row in 0..args.rows {
            let neighborhood = neighborhood_builder.build(
                CountGridActiveNeighborhoodArgs {
                    counts: args.counts,
                    cols: args.cols,
                    rows: args.rows,
                    row,
                    col3: &mut scratch.col3,
                    col5: &mut scratch.col5,
                },
                &mut scratch.neighborhood,
            );

            let row_base = row * args.cols;
            let seed_base = (row % 3) * args.cols;
            let mut n3 = neighborhood.initial_n3;
            let mut n5 = neighborhood.initial_n5;
            for col in 0..args.cols {
                let index = row_base + col;
                scratch.seed_ring[seed_base + col] =
                    self.seed_for_tile(&args, scratch, col, row, args.counts[index], n3, n5);
                let _ = advancer.advance(
                    CountGridNeighborhoodAdvanceArgs {
                        tx: col,
                        cols: args.cols,
                        col3: &scratch.col3,
                        col5: &scratch.col5,
                        n3: &mut n3,
                        n5: &mut n5,
                    },
                    &mut scratch.neighborhood_advance,
                );
            }

            if row == 1 {
                roi_runs = roi_runs.saturating_add(
                    run_counter
                        .count(
                            SeedGridRunCountArgs {
                                seed_ring: &scratch.seed_ring,
                                tmp: &mut scratch.tmp,
                                cols: args.cols,
                                top_slot: None,
                                mid_slot: 0,
                                bottom_slot: Some(1),
                            },
                            &mut scratch.seed_run,
                        )
                        .run_count,
                );
            } else if row >= 2 {
                roi_runs = roi_runs.saturating_add(
                    run_counter
                        .count(
                            SeedGridRunCountArgs {
                                seed_ring: &scratch.seed_ring,
                                tmp: &mut scratch.tmp,
                                cols: args.cols,
                                top_slot: Some((row - 2) % 3),
                                mid_slot: (row - 1) % 3,
                                bottom_slot: Some(row % 3),
                            },
                            &mut scratch.seed_run,
                        )
                        .run_count,
                );
            }
        }

        let tail = if args.rows == 1 {
            SeedGridRunCountArgs {
                seed_ring: &scratch.seed_ring,
                tmp: &mut scratch.tmp,
                cols: args.cols,
                top_slot: None,
                mid_slot: 0,
                bottom_slot: None,
            }
        } else {
            SeedGridRunCountArgs {
                seed_ring: &scratch.seed_ring,
                tmp: &mut scratch.tmp,
                cols: args.cols,
                top_slot: Some((args.rows - 2) % 3),
                mid_slot: (args.rows - 1) % 3,
                bottom_slot: None,
            }
        };
        roi_runs =
            roi_runs.saturating_add(run_counter.count(tail, &mut scratch.seed_run).run_count);

        CountGridSeedRoiRunCountReport { roi_runs }
    }

    fn seed_for_tile(
        &self,
        args: &CountGridSeedRoiRunCountArgs<'_>,
        scratch: &mut CountGridSeedRoiRunCountScratch,
        col: usize,
        row: usize,
        count: u8,
        n3: u8,
        n5: u8,
    ) -> u8 {
        match seed_gray_kind(count, n3, n5) {
            0 => seed_without_gray(n5),
            1 => {
                let sum = Tile8SumCollector::default()
                    .sum(
                        Tile8SumArgs {
                            src: args.gray,
                            stride: args.stride,
                            x0: col * args.tile_size,
                            y0: row * args.tile_size,
                        },
                        &mut scratch.tile_sum,
                    )
                    .sum;
                eval_tile_tree_seed_values(count, 0, sum, n3, n5)
            }
            _ => {
                let stats = Tile8StatsCollector::default().collect(
                    Tile8StatsArgs {
                        src: args.gray,
                        stride: args.stride,
                        x0: col * args.tile_size,
                        y0: row * args.tile_size,
                    },
                    &mut scratch.tile_stats,
                );
                eval_tile_tree_seed_values(
                    count,
                    stats.max.saturating_sub(stats.min),
                    stats.sum as u16,
                    n3,
                    n5,
                )
            }
        }
    }
}

impl CountGridSeedRoiRunCountCleaner {
    pub fn new(config: CountGridSeedRoiRunCountCleanConfig) -> Self {
        Self {
            counter: CountGridSeedRoiRunCounter::new(config),
        }
    }

    pub fn config(&self) -> CountGridSeedRoiRunCountCleanConfig {
        self.counter.config()
    }

    pub fn count(
        &self,
        args: CountGridSeedRoiRunCountCleanArgs<'_>,
        scratch: &mut CountGridSeedRoiRunCountCleanScratch,
    ) -> CountGridSeedRoiRunCountCleanReport {
        self.counter.count(args, scratch)
    }
}

impl Default for CountGridSeedRoiRunCounter {
    fn default() -> Self {
        Self::new(CountGridSeedRoiRunCountConfig {
            active_threshold: 22,
        })
    }
}

impl Default for CountGridSeedRoiRunCountCleaner {
    fn default() -> Self {
        Self::new(CountGridSeedRoiRunCountCleanConfig {
            active_threshold: 22,
        })
    }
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

impl CountGridComponentCollector {
    pub fn new(config: CountGridComponentCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridComponentCollectConfig {
        self.config
    }

    pub fn collect_into(
        &self,
        args: CountGridComponentCollectArgs<'_>,
        scratch: &mut CountGridComponentCollectScratch,
        dst: &mut Vec<CountGridComponent>,
    ) -> CountGridComponentCollectReport {
        let cols = args.cols;
        let rows = args.rows;
        let tile_count = cols.saturating_mul(rows);
        if cols == 0 || rows == 0 || args.counts.len() < tile_count {
            return CountGridComponentCollectReport::default();
        }
        let col0 = args.col0.min(cols);
        let row0 = args.row0.min(rows);
        let col1 = args.col1.min(cols);
        let row1 = args.row1.min(rows);
        if col0 >= col1 || row0 >= row1 {
            return CountGridComponentCollectReport::default();
        }

        scratch.seen.resize(tile_count, 0);
        for row in row0..row1 {
            let start = row * cols + col0;
            scratch.seen[start..start + (col1 - col0)].fill(0);
        }
        scratch.stack.clear();

        let start_count = dst.len();
        for row in row0..row1 {
            for col in col0..col1 {
                let index = row * cols + col;
                if scratch.seen[index] != 0 || !self.active_at(&args, index) {
                    continue;
                }
                scratch.seen[index] = 1;
                scratch.stack.clear();
                scratch.stack.push(index);

                let mut component = CountGridComponent {
                    min_col: col1,
                    min_row: row1,
                    max_col: col0,
                    max_row: row0,
                    active_tiles: 0,
                    evidence: 0,
                };

                while let Some(current) = scratch.stack.pop() {
                    let current_col = current % cols;
                    let current_row = current / cols;
                    let current_active = self.active_at(&args, current);
                    if current_active {
                        component.min_col = component.min_col.min(current_col);
                        component.max_col = component.max_col.max(current_col);
                        component.min_row = component.min_row.min(current_row);
                        component.max_row = component.max_row.max(current_row);
                        component.active_tiles = component.active_tiles.saturating_add(1);
                        component.evidence = component
                            .evidence
                            .saturating_add(usize::from(args.counts[current]));
                    }

                    let y_start = current_row.saturating_sub(1).max(row0);
                    let y_end = current_row.saturating_add(1).min(row1 - 1);
                    let x_start = current_col.saturating_sub(1).max(col0);
                    let x_end = current_col.saturating_add(1).min(col1 - 1);
                    for next_row in y_start..=y_end {
                        let row_base = next_row * cols;
                        for next_col in x_start..=x_end {
                            if next_col == current_col && next_row == current_row {
                                continue;
                            }
                            let next = row_base + next_col;
                            if scratch.seen[next] != 0 {
                                continue;
                            }
                            let next_active = self.active_at(&args, next);
                            let bridge_next = self.config.bridge_one_inactive_tile
                                && current_active
                                && !next_active
                                && self.tile_has_active_neighbor(
                                    args.counts,
                                    args.active_mask,
                                    cols,
                                    col0,
                                    row0,
                                    col1,
                                    row1,
                                    next_col,
                                    next_row,
                                );
                            if next_active || bridge_next {
                                scratch.seen[next] = 1;
                                scratch.stack.push(next);
                            }
                        }
                    }
                }

                if component.active_tiles != 0
                    && component.min_col <= component.max_col
                    && component.min_row <= component.max_row
                {
                    dst.push(component);
                }
            }
        }

        CountGridComponentCollectReport {
            component_count: dst.len().saturating_sub(start_count),
        }
    }

    #[inline(always)]
    fn active(&self, value: u8) -> bool {
        value >= self.config.threshold
    }

    #[inline(always)]
    fn active_at(&self, args: &CountGridComponentCollectArgs<'_>, index: usize) -> bool {
        self.active(args.counts[index])
            && args
                .active_mask
                .map(|active| active.get(index).copied().unwrap_or(0) != 0)
                .unwrap_or(true)
    }

    #[allow(clippy::too_many_arguments)]
    fn tile_has_active_neighbor(
        &self,
        counts: &[u8],
        active_mask: Option<&[u8]>,
        cols: usize,
        col0: usize,
        row0: usize,
        col1: usize,
        row1: usize,
        col: usize,
        row: usize,
    ) -> bool {
        let y_start = row.saturating_sub(1).max(row0);
        let y_end = row.saturating_add(1).min(row1 - 1);
        let x_start = col.saturating_sub(1).max(col0);
        let x_end = col.saturating_add(1).min(col1 - 1);
        for next_row in y_start..=y_end {
            let row_base = next_row * cols;
            for next_col in x_start..=x_end {
                if next_col == col && next_row == row {
                    continue;
                }
                let index = row_base + next_col;
                if self.active(counts[index])
                    && active_mask
                        .map(|active| active.get(index).copied().unwrap_or(0) != 0)
                        .unwrap_or(true)
                {
                    return true;
                }
            }
        }
        false
    }
}

impl CountGridComponentRoiExtractor {
    pub fn new(config: CountGridComponentRoiConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridComponentRoiConfig {
        self.config
    }

    pub fn extract_into(
        &self,
        args: CountGridComponentRoiArgs<'_>,
        scratch: &mut CountGridComponentRoiScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> CountGridComponentRoiReport {
        dst.clear();
        scratch.components.clear();
        if args.tile_size == 0 || args.cols == 0 || args.rows == 0 {
            return CountGridComponentRoiReport::default();
        }

        let report = CountGridComponentCollector::new(CountGridComponentCollectConfig {
            threshold: self.config.threshold,
            bridge_one_inactive_tile: self.config.bridge_one_inactive_tile,
        })
        .collect_into(
            CountGridComponentCollectArgs {
                counts: args.counts,
                active_mask: None,
                cols: args.cols,
                rows: args.rows,
                col0: 0,
                row0: 0,
                col1: args.cols,
                row1: args.rows,
            },
            &mut scratch.collect,
            &mut scratch.components,
        );

        let frame_area = args.frame_width.saturating_mul(args.frame_height);
        for component in scratch.components.iter().copied() {
            if component.evidence < self.config.min_evidence {
                continue;
            }
            let tile_w = component
                .max_col
                .saturating_sub(component.min_col)
                .saturating_add(1);
            let tile_h = component
                .max_row
                .saturating_sub(component.min_row)
                .saturating_add(1);
            if self.config.max_aspect_num > 0
                && (tile_w > tile_h.saturating_mul(self.config.max_aspect_num)
                    || tile_h > tile_w.saturating_mul(self.config.max_aspect_num))
            {
                continue;
            }
            let Some(roi) = CountGridTileRoiBoxer::new(CountGridTileRoiBoxConfig {
                tile_size: args.tile_size,
                pad: self.config.pad,
            })
            .box_roi(CountGridTileRoiBoxArgs {
                min_col: component.min_col,
                min_row: component.min_row,
                max_col: component.max_col,
                max_row: component.max_row,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            })
            .roi
            else {
                continue;
            };
            let box_area = roi.x1.saturating_sub(roi.x0) * roi.y1.saturating_sub(roi.y0);
            if self.config.max_frame_area_den > 0
                && box_area.saturating_mul(self.config.max_frame_area_den)
                    > frame_area.saturating_mul(self.config.max_frame_area_num)
            {
                continue;
            }
            dst.push(roi);
        }

        CountGridComponentRoiReport {
            component_count: report.component_count,
            kept_count: dst.len(),
        }
    }
}

impl CountGridComponentRoiGate {
    pub fn new(config: CountGridComponentRoiGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridComponentRoiGateConfig {
        self.config
    }

    pub fn evaluate<R: crate::ByteMaskRoiBounds>(
        &self,
        args: CountGridComponentRoiGateArgs<R>,
        scratch: &mut CountGridComponentRoiGateScratch,
    ) -> CountGridComponentRoiGateReport {
        let component = args.component;
        let tile_w = component.max_col.saturating_sub(component.min_col) + 1;
        let tile_h = component.max_row.saturating_sub(component.min_row) + 1;
        if tile_w == 0
            || tile_h == 0
            || component.active_tiles < self.config.min_tiles
            || component.evidence < self.config.min_evidence
        {
            return CountGridComponentRoiGateReport::default();
        }
        if self.config.max_aspect_x100 > 0
            && (tile_w.saturating_mul(100) > tile_h.saturating_mul(self.config.max_aspect_x100)
                || tile_h.saturating_mul(100) > tile_w.saturating_mul(self.config.max_aspect_x100))
        {
            return CountGridComponentRoiGateReport::default();
        }
        let tile_area_pixels = tile_w
            .saturating_mul(tile_h)
            .saturating_mul(args.tile_size.saturating_mul(args.tile_size));
        if self.config.min_density_x1000 > 0
            && component.evidence.saturating_mul(1000)
                < tile_area_pixels.saturating_mul(self.config.min_density_x1000)
        {
            return CountGridComponentRoiGateReport::default();
        }
        if self.config.max_density_x1000 > 0
            && component.evidence.saturating_mul(1000)
                > tile_area_pixels.saturating_mul(self.config.max_density_x1000)
        {
            return CountGridComponentRoiGateReport::default();
        }
        if !CountGridShapeGate::new(self.config.shape)
            .evaluate(
                CountGridShapeGateArgs {
                    counts: &[],
                    cols: 0,
                    min_col: component.min_col,
                    min_row: component.min_row,
                    max_col: component.max_col,
                    max_row: component.max_row,
                    row_col_counts: None,
                },
                &mut scratch.shape,
            )
            .passes
        {
            return CountGridComponentRoiGateReport::default();
        }

        let Some(roi) = CountGridTileRoiBoxer::new(CountGridTileRoiBoxConfig {
            tile_size: args.tile_size,
            pad: self.config.pad,
        })
        .box_roi(CountGridTileRoiBoxArgs {
            min_col: component.min_col,
            min_row: component.min_row,
            max_col: component.max_col,
            max_row: component.max_row,
            frame_width: args.frame_width,
            frame_height: args.frame_height,
        })
        .roi
        .and_then(|roi| roi.intersection(byte_roi_from_bounds(&args.source_roi))) else {
            return CountGridComponentRoiGateReport::default();
        };

        CountGridComponentRoiGateReport {
            roi: (roi.x1 > roi.x0 && roi.y1 > roi.y0).then_some(roi),
        }
    }
}

impl Default for CountGridComponentRoiGate {
    fn default() -> Self {
        Self::new(CountGridComponentRoiGateConfig::default())
    }
}

impl CountGridHybridRoiExtractor {
    pub fn new(config: CountGridHybridRoiConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridHybridRoiConfig {
        self.config
    }

    pub fn extract_into(
        &self,
        args: CountGridHybridRoiArgs<'_>,
        scratch: &mut CountGridHybridRoiScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> CountGridHybridRoiReport {
        dst.clear();
        if self.config.tile_size == 0 || args.cols == 0 || args.rows == 0 {
            return CountGridHybridRoiReport::default();
        }
        let len = args.cols.saturating_mul(args.rows);
        if args.counts.len() < len {
            return CountGridHybridRoiReport::default();
        }

        let run_report = CountGridRunLabeler::new(CountGridRunLabelConfig {
            threshold: self.config.tile_threshold,
        })
        .label_into(
            CountGridRunLabelArgs {
                counts: args.counts,
                cols: args.cols,
                rows: args.rows,
            },
            &mut scratch.run_label,
        );

        scratch.split_active.resize(len, 0);
        scratch.split_active[..len].fill(0);
        scratch.seed_boxes.clear();
        scratch.seed_components.clear();

        let frame_area = args.frame_width.saturating_mul(args.frame_height);
        for root in 0..run_report.label_count {
            let Some(component) = scratch.run_label.components.get(root).copied() else {
                continue;
            };
            let support = match self.config.support_mode {
                CountGridHybridSupportMode::ActiveTiles => component.active_tiles,
                CountGridHybridSupportMode::Evidence => component.evidence,
            };
            let min_x = component.min_col;
            let min_y = component.min_row;
            let max_x = component.max_col_exclusive;
            let max_y = component.max_row_exclusive;
            if max_x <= min_x || max_y <= min_y {
                continue;
            }
            let tile_w = max_x - min_x;
            let tile_h = max_y - min_y;
            if self.config.max_aspect_num > 0
                && (tile_w > tile_h.saturating_mul(self.config.max_aspect_num)
                    || tile_h > tile_w.saturating_mul(self.config.max_aspect_num))
            {
                continue;
            }

            if support < self.config.support_min {
                if support >= self.config.weak_support_min
                    && component.max_count >= self.config.seed_threshold
                    && let Some(weak_box) = self.tile_roi_box(
                        min_x,
                        min_y,
                        max_x - 1,
                        max_y - 1,
                        args.frame_width,
                        args.frame_height,
                        self.config.weak_pad,
                    )
                    && self.area_within_cap(
                        weak_box,
                        frame_area,
                        self.config.weak_cap_num,
                        self.config.weak_cap_den,
                    )
                {
                    dst.push(weak_box);
                }
                continue;
            }

            let Some(base_box) = self.tile_roi_box(
                min_x,
                min_y,
                max_x - 1,
                max_y - 1,
                args.frame_width,
                args.frame_height,
                self.config.base_pad,
            ) else {
                continue;
            };
            let base_area = roi_area(base_box);
            if self.config.split_cap_den == 0
                || base_area.saturating_mul(self.config.split_cap_den)
                    <= frame_area.saturating_mul(self.config.split_cap_num)
            {
                dst.push(base_box);
                continue;
            }

            scratch.seed_boxes.clear();
            Self::mark_component_active(
                root,
                args.cols,
                scratch.run_label.runs.as_slice(),
                scratch.split_active.as_mut_slice(),
            );

            scratch.seed_components.clear();
            CountGridComponentCollector::new(CountGridComponentCollectConfig {
                threshold: self.config.seed_threshold,
                bridge_one_inactive_tile: false,
            })
            .collect_into(
                CountGridComponentCollectArgs {
                    counts: args.counts,
                    active_mask: Some(&scratch.split_active),
                    cols: args.cols,
                    rows: args.rows,
                    col0: min_x,
                    row0: min_y,
                    col1: max_x,
                    row1: max_y,
                },
                &mut scratch.seed_component_collect,
                &mut scratch.seed_components,
            );

            for seed_component in scratch.seed_components.iter().copied() {
                if seed_component.evidence < self.config.seed_support_min {
                    continue;
                }
                let seed_max_x_exclusive = seed_component.max_col.saturating_add(1);
                let seed_max_y_exclusive = seed_component.max_row.saturating_add(1);
                let grow_x0 = seed_component
                    .min_col
                    .saturating_sub(self.config.seed_grow_tiles)
                    .max(min_x);
                let grow_y0 = seed_component
                    .min_row
                    .saturating_sub(self.config.seed_grow_tiles)
                    .max(min_y);
                let grow_x1 = seed_max_x_exclusive
                    .saturating_add(self.config.seed_grow_tiles)
                    .min(max_x);
                let grow_y1 = seed_max_y_exclusive
                    .saturating_add(self.config.seed_grow_tiles)
                    .min(max_y);
                if grow_x1 <= grow_x0 || grow_y1 <= grow_y0 {
                    continue;
                }

                let mut found = false;
                let mut box_min_x = grow_x1 - 1;
                let mut box_min_y = grow_y1 - 1;
                let mut box_max_x = grow_x0;
                let mut box_max_y = grow_y0;
                for row in grow_y0..grow_y1 {
                    let row_base = row * args.cols;
                    for col in grow_x0..grow_x1 {
                        let index = row_base + col;
                        if scratch.split_active.get(index).copied().unwrap_or(0) != 0
                            && args.counts[index] >= self.config.tile_threshold
                        {
                            found = true;
                            box_min_x = box_min_x.min(col);
                            box_min_y = box_min_y.min(row);
                            box_max_x = box_max_x.max(col);
                            box_max_y = box_max_y.max(row);
                        }
                    }
                }
                if !found {
                    continue;
                }

                let Some(seed_box) = self.tile_roi_box(
                    box_min_x,
                    box_min_y,
                    box_max_x,
                    box_max_y,
                    args.frame_width,
                    args.frame_height,
                    self.config.seed_pad,
                ) else {
                    continue;
                };
                if self.area_within_cap(
                    seed_box,
                    frame_area,
                    self.config.split_cap_num,
                    self.config.split_cap_den,
                ) {
                    push_dedup_roi(&mut scratch.seed_boxes, seed_box);
                }
            }

            Self::unmark_component_active(
                root,
                args.cols,
                scratch.run_label.runs.as_slice(),
                scratch.split_active.as_mut_slice(),
            );

            if scratch.seed_boxes.len() >= 2 {
                dst.extend_from_slice(&scratch.seed_boxes);
            } else if self.area_within_cap(
                base_box,
                frame_area,
                self.config.max_frame_area_num,
                self.config.max_frame_area_den,
            ) {
                dst.push(base_box);
            }
        }

        CountGridHybridRoiReport {
            label_count: run_report.label_count,
            roi_count: dst.len(),
        }
    }

    fn mark_component_active(
        root: usize,
        cols: usize,
        runs: &[CountGridLabeledRun],
        split_active: &mut [u8],
    ) {
        for run in runs.iter().copied().filter(|run| run.label == root) {
            let row = run.row.saturating_mul(cols);
            for col in run.col0..run.col1 {
                if let Some(active) = split_active.get_mut(row + col) {
                    *active = 1;
                }
            }
        }
    }

    fn unmark_component_active(
        root: usize,
        cols: usize,
        runs: &[CountGridLabeledRun],
        split_active: &mut [u8],
    ) {
        for run in runs.iter().copied().filter(|run| run.label == root) {
            let row = run.row.saturating_mul(cols);
            for col in run.col0..run.col1 {
                if let Some(active) = split_active.get_mut(row + col) {
                    *active = 0;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tile_roi_box(
        &self,
        min_col: usize,
        min_row: usize,
        max_col: usize,
        max_row: usize,
        frame_width: usize,
        frame_height: usize,
        pad: usize,
    ) -> Option<ByteMaskRoi> {
        CountGridTileRoiBoxer::new(CountGridTileRoiBoxConfig {
            tile_size: self.config.tile_size,
            pad,
        })
        .box_roi(CountGridTileRoiBoxArgs {
            min_col,
            min_row,
            max_col,
            max_row,
            frame_width,
            frame_height,
        })
        .roi
    }

    fn area_within_cap(
        &self,
        roi: ByteMaskRoi,
        frame_area: usize,
        cap_num: usize,
        cap_den: usize,
    ) -> bool {
        cap_den == 0 || roi_area(roi).saturating_mul(cap_den) <= frame_area.saturating_mul(cap_num)
    }
}

impl CountGridHybridRoiCleaner {
    pub fn new(config: CountGridHybridRoiCleanConfig) -> Self {
        Self {
            extractor: CountGridHybridRoiExtractor::new(config),
        }
    }

    pub fn config(&self) -> CountGridHybridRoiCleanConfig {
        self.extractor.config()
    }

    pub fn extract_into(
        &self,
        args: CountGridHybridRoiCleanArgs<'_>,
        scratch: &mut CountGridHybridRoiCleanScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> CountGridHybridRoiCleanReport {
        self.extractor.extract_into(args, scratch, dst)
    }
}

impl Default for CountGridHybridRoiExtractor {
    fn default() -> Self {
        Self::new(CountGridHybridRoiConfig {
            tile_size: 8,
            tile_threshold: 24,
            support_mode: CountGridHybridSupportMode::ActiveTiles,
            support_min: 256,
            max_aspect_num: 4,
            base_pad: 8,
            seed_threshold: 56,
            seed_support_min: 160,
            seed_grow_tiles: 3,
            seed_pad: 16,
            weak_support_min: 128,
            weak_pad: 112,
            weak_cap_num: 2,
            weak_cap_den: 25,
            split_cap_num: 1,
            split_cap_den: 5,
            max_frame_area_num: 2,
            max_frame_area_den: 5,
        })
    }
}

impl Default for CountGridHybridRoiCleaner {
    fn default() -> Self {
        Self::new(CountGridHybridRoiCleanConfig {
            tile_size: 8,
            tile_threshold: 24,
            support_mode: CountGridHybridSupportMode::ActiveTiles,
            support_min: 256,
            max_aspect_num: 4,
            base_pad: 8,
            seed_threshold: 56,
            seed_support_min: 160,
            seed_grow_tiles: 3,
            seed_pad: 16,
            weak_support_min: 128,
            weak_pad: 10,
            weak_cap_num: 1,
            weak_cap_den: 8,
            split_cap_num: 1,
            split_cap_den: 5,
            max_frame_area_num: 2,
            max_frame_area_den: 5,
        })
    }
}

impl CountGridTileRoiBoxer {
    pub fn new(config: CountGridTileRoiBoxConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridTileRoiBoxConfig {
        self.config
    }

    pub fn box_roi(&self, args: CountGridTileRoiBoxArgs) -> CountGridTileRoiBoxReport {
        if self.config.tile_size == 0
            || args.frame_width == 0
            || args.frame_height == 0
            || args.max_col < args.min_col
            || args.max_row < args.min_row
        {
            return CountGridTileRoiBoxReport { roi: None };
        }

        let x0 = args
            .min_col
            .saturating_mul(self.config.tile_size)
            .saturating_sub(self.config.pad);
        let y0 = args
            .min_row
            .saturating_mul(self.config.tile_size)
            .saturating_sub(self.config.pad);
        let x1 = args
            .max_col
            .saturating_add(1)
            .saturating_mul(self.config.tile_size)
            .saturating_add(self.config.pad)
            .min(args.frame_width);
        let y1 = args
            .max_row
            .saturating_add(1)
            .saturating_mul(self.config.tile_size)
            .saturating_add(self.config.pad)
            .min(args.frame_height);

        CountGridTileRoiBoxReport {
            roi: ByteMaskRoi::new(x0, y0, x1, y1),
        }
    }
}

impl Default for CountGridTileRoiBoxer {
    fn default() -> Self {
        Self::new(CountGridTileRoiBoxConfig {
            tile_size: 1,
            pad: 0,
        })
    }
}

impl CountGridRunLabeler {
    pub fn new(config: CountGridRunLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRunLabelConfig {
        self.config
    }

    pub fn label_into(
        &self,
        args: CountGridRunLabelArgs<'_>,
        scratch: &mut CountGridRunLabelScratch,
    ) -> CountGridRunLabelReport {
        let cols = args.cols;
        let rows = args.rows;
        let tile_count = cols.saturating_mul(rows);
        scratch.parent.clear();
        scratch.prev_runs.clear();
        scratch.curr_runs.clear();
        scratch.runs.clear();
        scratch.components.clear();

        if cols == 0 || rows == 0 || args.counts.len() < tile_count {
            return CountGridRunLabelReport::default();
        }

        for row in 0..rows {
            scratch.curr_runs.clear();
            let row_base = row * cols;
            let mut col = 0usize;
            while col < cols {
                while col < cols && args.counts[row_base + col] < self.config.threshold {
                    col += 1;
                }
                if col >= cols {
                    break;
                }

                let col0 = col;
                while col < cols && args.counts[row_base + col] >= self.config.threshold {
                    col += 1;
                }
                let col1 = col;
                let label = scratch.parent.len();
                scratch.parent.push(label);

                for previous in scratch.prev_runs.iter().copied() {
                    if previous.col1 >= col0 && col1 >= previous.col0 {
                        count_grid_union(&mut scratch.parent, label, previous.label);
                    }
                }

                let run = CountGridLabeledRun {
                    row,
                    col0,
                    col1,
                    label,
                };
                scratch.curr_runs.push(run);
                scratch.runs.push(run);
            }

            scratch.prev_runs.clear();
            core::mem::swap(&mut scratch.prev_runs, &mut scratch.curr_runs);
        }

        let labels = scratch.parent.len();
        scratch.components.resize(
            labels,
            CountGridRunComponent {
                min_col: cols,
                min_row: rows,
                max_col_exclusive: 0,
                max_row_exclusive: 0,
                active_tiles: 0,
                evidence: 0,
                max_count: 0,
            },
        );
        for component in scratch.components.iter_mut() {
            *component = CountGridRunComponent {
                min_col: cols,
                min_row: rows,
                max_col_exclusive: 0,
                max_row_exclusive: 0,
                active_tiles: 0,
                evidence: 0,
                max_count: 0,
            };
        }

        for run_index in 0..scratch.runs.len() {
            let run = scratch.runs[run_index];
            let root = count_grid_find(&mut scratch.parent, run.label);
            scratch.runs[run_index].label = root;
            let component = &mut scratch.components[root];
            component.min_col = component.min_col.min(run.col0);
            component.min_row = component.min_row.min(run.row);
            component.max_col_exclusive = component.max_col_exclusive.max(run.col1);
            component.max_row_exclusive = component.max_row_exclusive.max(run.row + 1);
            component.active_tiles = component
                .active_tiles
                .saturating_add(run.col1.saturating_sub(run.col0));
            let row_base = run.row * cols;
            for col in run.col0..run.col1 {
                component.evidence = component
                    .evidence
                    .saturating_add(usize::from(args.counts[row_base + col]));
                component.max_count = component.max_count.max(args.counts[row_base + col]);
            }
        }

        CountGridRunLabelReport {
            label_count: labels,
            run_count: scratch.runs.len(),
        }
    }
}

impl Default for CountGridRunLabeler {
    fn default() -> Self {
        Self::new(CountGridRunLabelConfig { threshold: 1 })
    }
}

impl CountGridEntryRunLabeler {
    pub fn new(config: CountGridEntryRunLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridEntryRunLabelConfig {
        self.config
    }

    pub fn label_into<R: ComponentRunSpanFromEntry>(
        &self,
        args: CountGridEntryRunLabelArgs<'_>,
        scratch: &mut CountGridEntryRunLabelScratch<R>,
    ) -> CountGridEntryRunLabelReport {
        let report = CountGridRunLabeler::new(self.config).label_into(args, &mut scratch.label);

        scratch.parent.clear();
        scratch
            .parent
            .extend_from_slice(scratch.label.parent.as_slice());
        scratch.runs.clear();
        scratch
            .runs
            .extend(scratch.label.runs.iter().copied().map(|run| {
                R::from_component_run_span(ComponentRunSpan {
                    y: run.row as u32,
                    start_x: run.col0 as u32,
                    end_x: run.col1 as u32,
                    label: run.label as u32,
                })
            }));
        scratch.components.clear();
        scratch
            .components
            .extend_from_slice(scratch.label.components.as_slice());

        report
    }
}

impl Default for CountGridEntryRunLabeler {
    fn default() -> Self {
        Self::new(CountGridEntryRunLabelConfig { threshold: 1 })
    }
}

#[inline(always)]
fn count_grid_find(parent: &mut [usize], mut index: usize) -> usize {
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

#[inline(always)]
fn count_grid_union(parent: &mut [usize], a: usize, b: usize) {
    let root_a = count_grid_find(parent, a);
    let root_b = count_grid_find(parent, b);
    if root_a != root_b {
        parent[root_b] = root_a;
    }
}

fn byte_roi_from_bounds<R: crate::ByteMaskRoiBounds>(roi: &R) -> ByteMaskRoi {
    ByteMaskRoi {
        x0: roi.x0(),
        y0: roi.y0(),
        x1: roi.x1(),
        y1: roi.y1(),
    }
}

fn roi_area(roi: ByteMaskRoi) -> usize {
    roi.x1
        .saturating_sub(roi.x0)
        .saturating_mul(roi.y1.saturating_sub(roi.y0))
}

fn push_dedup_roi(rois: &mut Vec<ByteMaskRoi>, roi: ByteMaskRoi) {
    let mut scratch = eidos_geometry::HalfOpenBoxOverlapDedupScratch::default();
    eidos_geometry::HalfOpenBoxOverlapDeduper::default().insert_in_place(rois, roi, &mut scratch);
}

impl Default for CountGridComponentRoiExtractor {
    fn default() -> Self {
        Self::new(CountGridComponentRoiConfig {
            threshold: 1,
            bridge_one_inactive_tile: false,
            min_evidence: 1,
            max_aspect_num: 0,
            pad: 0,
            max_frame_area_num: 1,
            max_frame_area_den: 0,
        })
    }
}

impl Default for CountGridComponentCollector {
    fn default() -> Self {
        Self::new(CountGridComponentCollectConfig {
            threshold: 1,
            bridge_one_inactive_tile: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_active_neighborhood_columns_and_initial_windows() {
        let counts = [
            0, 22, 30, 0, //
            22, 0, 22, 0, //
            1, 22, 0, 22, //
            22, 22, 22, 22,
        ];
        let mut col3 = [0u8; 4];
        let mut col5 = [0u8; 4];
        let mut scratch = CountGridActiveNeighborhoodScratch;

        let report = CountGridActiveNeighborhoodBuilder::default().build(
            CountGridActiveNeighborhoodArgs {
                counts: &counts,
                cols: 4,
                rows: 4,
                row: 1,
                col3: &mut col3,
                col5: &mut col5,
            },
            &mut scratch,
        );

        assert_eq!(col3, [1, 2, 2, 1]);
        assert_eq!(col5, [2, 3, 3, 2]);
        assert_eq!(report.initial_n3, 3);
        assert_eq!(report.initial_n5, 8);
        assert_eq!(report.columns, 4);
    }

    #[test]
    fn advances_horizontal_neighborhood_windows() {
        let col3 = [1, 2, 2, 1];
        let col5 = [2, 3, 3, 1];
        let mut n3 = 3;
        let mut n5 = 8;
        let mut scratch = CountGridNeighborhoodAdvanceScratch;

        let report = CountGridNeighborhoodAdvancer::default().advance(
            CountGridNeighborhoodAdvanceArgs {
                tx: 0,
                cols: 4,
                col3: &col3,
                col5: &col5,
                n3: &mut n3,
                n5: &mut n5,
            },
            &mut scratch,
        );

        assert!(report.advanced);
        assert_eq!(n3, 5);
        assert_eq!(n5, 9);
    }

    #[test]
    fn counts_seed_grid_runs_after_vertical_and_horizontal_expansion() {
        let seed_ring = [
            0, 1, 0, 0, 0, 1, //
            0, 0, 0, 1, 0, 0, //
            1, 0, 0, 0, 0, 0,
        ];
        let mut tmp = [0u8; 6];
        let mut scratch = SeedGridRunCountScratch;

        let report = SeedGridRunCounter::default().count(
            SeedGridRunCountArgs {
                seed_ring: &seed_ring,
                tmp: &mut tmp,
                cols: 6,
                top_slot: Some(0),
                mid_slot: 1,
                bottom_slot: Some(2),
            },
            &mut scratch,
        );

        assert_eq!(tmp, [1, 1, 0, 1, 0, 1]);
        assert_eq!(report.run_count, 1);
    }

    #[test]
    fn counts_separate_seed_grid_runs_when_expansion_does_not_bridge() {
        let seed_ring = [1, 0, 0, 0, 1, 0];
        let mut tmp = [0u8; 6];
        let mut scratch = SeedGridRunCountScratch;

        let report = SeedGridRunCounter::default().count(
            SeedGridRunCountArgs {
                seed_ring: &seed_ring,
                tmp: &mut tmp,
                cols: 6,
                top_slot: None,
                mid_slot: 0,
                bottom_slot: None,
            },
            &mut scratch,
        );

        assert_eq!(tmp, [1, 0, 0, 0, 1, 0]);
        assert_eq!(report.run_count, 2);
    }

    #[test]
    fn counts_seed_roi_runs_from_count_grid_and_gray_tiles() {
        let counts = [
            24, 24, 0, //
            0, 24, 0,
        ];
        let gray = vec![0u8; 24 * 16];
        let mut scratch = CountGridSeedRoiRunCountScratch::default();

        let report = CountGridSeedRoiRunCounter::default().count(
            CountGridSeedRoiRunCountArgs {
                counts: &counts,
                gray: &gray,
                stride: 24,
                cols: 3,
                rows: 2,
                tile_size: 8,
            },
            &mut scratch,
        );

        assert_eq!(report.roi_runs, 2);
    }

    #[test]
    fn collects_count_grid_components_inside_tile_roi() {
        let counts = [
            2, 0, 0, 0, //
            0, 2, 0, 0, //
            0, 0, 0, 3, //
            0, 0, 0, 3,
        ];
        let mut scratch = CountGridComponentCollectScratch::default();
        let mut components = Vec::new();

        let report = CountGridComponentCollector::new(CountGridComponentCollectConfig {
            threshold: 2,
            bridge_one_inactive_tile: false,
        })
        .collect_into(
            CountGridComponentCollectArgs {
                counts: &counts,
                active_mask: None,
                cols: 4,
                rows: 4,
                col0: 0,
                row0: 0,
                col1: 4,
                row1: 4,
            },
            &mut scratch,
            &mut components,
        );

        assert_eq!(report.component_count, 2);
        assert_eq!(
            components,
            vec![
                CountGridComponent {
                    min_col: 0,
                    min_row: 0,
                    max_col: 1,
                    max_row: 1,
                    active_tiles: 2,
                    evidence: 4,
                },
                CountGridComponent {
                    min_col: 3,
                    min_row: 2,
                    max_col: 3,
                    max_row: 3,
                    active_tiles: 2,
                    evidence: 6,
                },
            ]
        );
    }

    #[test]
    fn bridges_one_inactive_count_grid_tile_between_active_neighbors() {
        let counts = [
            2, 0, 2, //
            0, 0, 0, //
            0, 0, 0,
        ];
        let mut scratch = CountGridComponentCollectScratch::default();
        let mut components = Vec::new();

        CountGridComponentCollector::new(CountGridComponentCollectConfig {
            threshold: 2,
            bridge_one_inactive_tile: true,
        })
        .collect_into(
            CountGridComponentCollectArgs {
                counts: &counts,
                active_mask: None,
                cols: 3,
                rows: 3,
                col0: 0,
                row0: 0,
                col1: 3,
                row1: 3,
            },
            &mut scratch,
            &mut components,
        );

        assert_eq!(components.len(), 1);
        assert_eq!(components[0].min_col, 0);
        assert_eq!(components[0].max_col, 2);
        assert_eq!(components[0].active_tiles, 2);
        assert_eq!(components[0].evidence, 4);
    }

    #[test]
    fn extracts_count_grid_component_rois_with_padding_and_filters() {
        let counts = [
            24, 24, 0, 0, //
            24, 24, 0, 0, //
            0, 0, 1, 1, //
            0, 0, 1, 1,
        ];
        let mut scratch = CountGridComponentRoiScratch::default();
        let mut rois = Vec::new();

        let report = CountGridComponentRoiExtractor::new(CountGridComponentRoiConfig {
            threshold: 24,
            bridge_one_inactive_tile: false,
            min_evidence: 96,
            max_aspect_num: 4,
            pad: 2,
            max_frame_area_num: 1,
            max_frame_area_den: 1,
        })
        .extract_into(
            CountGridComponentRoiArgs {
                counts: &counts,
                cols: 4,
                rows: 4,
                frame_width: 32,
                frame_height: 32,
                tile_size: 8,
            },
            &mut scratch,
            &mut rois,
        );

        assert_eq!(report.component_count, 1);
        assert_eq!(report.kept_count, 1);
        assert_eq!(
            rois,
            vec![ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 18,
                y1: 18,
            }]
        );
    }

    #[test]
    fn gates_count_grid_component_roi_with_source_intersection() {
        let mut scratch = CountGridComponentRoiGateScratch::default();
        let report = CountGridComponentRoiGate::new(CountGridComponentRoiGateConfig {
            pad: 2,
            min_tiles: 2,
            min_evidence: 64,
            min_density_x1000: 100,
            max_density_x1000: 1000,
            max_aspect_x100: 300,
            shape: CountGridShapeGateConfig::default(),
        })
        .evaluate(
            CountGridComponentRoiGateArgs {
                source_roi: ByteMaskRoi {
                    x0: 8,
                    y0: 0,
                    x1: 30,
                    y1: 30,
                },
                component: CountGridComponent {
                    min_col: 0,
                    min_row: 0,
                    max_col: 2,
                    max_row: 1,
                    active_tiles: 6,
                    evidence: 96,
                },
                frame_width: 64,
                frame_height: 64,
                tile_size: 8,
            },
            &mut scratch,
        );

        assert_eq!(
            report.roi,
            Some(ByteMaskRoi {
                x0: 8,
                y0: 0,
                x1: 26,
                y1: 18,
            })
        );
    }

    #[test]
    fn rejects_count_grid_component_roi_by_density_gate() {
        let mut scratch = CountGridComponentRoiGateScratch::default();
        let report = CountGridComponentRoiGate::new(CountGridComponentRoiGateConfig {
            pad: 0,
            min_tiles: 1,
            min_evidence: 1,
            min_density_x1000: 900,
            ..CountGridComponentRoiGateConfig::default()
        })
        .evaluate(
            CountGridComponentRoiGateArgs {
                source_roi: ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 64,
                    y1: 64,
                },
                component: CountGridComponent {
                    min_col: 0,
                    min_row: 0,
                    max_col: 1,
                    max_row: 1,
                    active_tiles: 4,
                    evidence: 32,
                },
                frame_width: 64,
                frame_height: 64,
                tile_size: 8,
            },
            &mut scratch,
        );

        assert_eq!(report.roi, None);
    }

    #[test]
    fn labels_count_grid_runs_with_component_bounds_and_max_count() {
        let counts = [
            24, 24, 0, 0, //
            0, 30, 30, 0, //
            0, 0, 0, 40, //
            24, 0, 0, 40,
        ];
        let mut scratch = CountGridRunLabelScratch::default();

        let report = CountGridRunLabeler::new(CountGridRunLabelConfig { threshold: 24 })
            .label_into(
                CountGridRunLabelArgs {
                    counts: &counts,
                    cols: 4,
                    rows: 4,
                },
                &mut scratch,
            );

        assert_eq!(report.run_count, 5);
        assert_eq!(report.label_count, 5);
        assert_eq!(
            scratch.runs,
            vec![
                CountGridLabeledRun {
                    row: 0,
                    col0: 0,
                    col1: 2,
                    label: 4,
                },
                CountGridLabeledRun {
                    row: 1,
                    col0: 1,
                    col1: 3,
                    label: 4,
                },
                CountGridLabeledRun {
                    row: 2,
                    col0: 3,
                    col1: 4,
                    label: 4,
                },
                CountGridLabeledRun {
                    row: 3,
                    col0: 0,
                    col1: 1,
                    label: 3,
                },
                CountGridLabeledRun {
                    row: 3,
                    col0: 3,
                    col1: 4,
                    label: 4,
                },
            ]
        );
        assert_eq!(
            scratch.components[4],
            CountGridRunComponent {
                min_col: 0,
                min_row: 0,
                max_col_exclusive: 4,
                max_row_exclusive: 4,
                active_tiles: 6,
                evidence: 188,
                max_count: 40,
            }
        );
        assert_eq!(
            scratch.components[3],
            CountGridRunComponent {
                min_col: 0,
                min_row: 3,
                max_col_exclusive: 1,
                max_row_exclusive: 4,
                active_tiles: 1,
                evidence: 24,
                max_count: 24,
            }
        );
    }

    #[test]
    fn labels_count_grid_entry_runs_with_component_bounds_and_max_count() {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        struct ExternalRun {
            y: usize,
            x0: usize,
            x1: usize,
            label: usize,
        }

        impl ComponentRunSpanFromEntry for ExternalRun {
            fn from_component_run_span(run: ComponentRunSpan) -> Self {
                Self {
                    y: run.y as usize,
                    x0: run.start_x as usize,
                    x1: run.end_x as usize,
                    label: run.label as usize,
                }
            }
        }

        let counts = [
            24, 24, 0, 0, //
            0, 30, 30, 0, //
            0, 0, 0, 40, //
            24, 0, 0, 40,
        ];
        let mut scratch = CountGridEntryRunLabelScratch::<ExternalRun>::default();

        let report = CountGridEntryRunLabeler::new(CountGridEntryRunLabelConfig { threshold: 24 })
            .label_into(
                CountGridEntryRunLabelArgs {
                    counts: &counts,
                    cols: 4,
                    rows: 4,
                },
                &mut scratch,
            );

        assert_eq!(report.run_count, 5);
        assert_eq!(report.label_count, 5);
        assert_eq!(
            scratch.runs,
            vec![
                ExternalRun {
                    y: 0,
                    x0: 0,
                    x1: 2,
                    label: 4,
                },
                ExternalRun {
                    y: 1,
                    x0: 1,
                    x1: 3,
                    label: 4,
                },
                ExternalRun {
                    y: 2,
                    x0: 3,
                    x1: 4,
                    label: 4,
                },
                ExternalRun {
                    y: 3,
                    x0: 0,
                    x1: 1,
                    label: 3,
                },
                ExternalRun {
                    y: 3,
                    x0: 3,
                    x1: 4,
                    label: 4,
                },
            ]
        );
        assert_eq!(
            scratch.components[4],
            CountGridRunComponent {
                min_col: 0,
                min_row: 0,
                max_col_exclusive: 4,
                max_row_exclusive: 4,
                active_tiles: 6,
                evidence: 188,
                max_count: 40,
            }
        );
        assert_eq!(
            scratch.components[3],
            CountGridRunComponent {
                min_col: 0,
                min_row: 3,
                max_col_exclusive: 1,
                max_row_exclusive: 4,
                active_tiles: 1,
                evidence: 24,
                max_count: 24,
            }
        );
    }

    #[test]
    fn extracts_count_grid_hybrid_base_roi() {
        let counts = [
            0, 0, 0, 0, //
            0, 24, 24, 0, //
            0, 0, 0, 0,
        ];
        let mut scratch = CountGridHybridRoiScratch::default();
        let mut rois = Vec::new();

        let report = CountGridHybridRoiExtractor::new(CountGridHybridRoiConfig {
            tile_size: 8,
            tile_threshold: 24,
            support_mode: CountGridHybridSupportMode::ActiveTiles,
            support_min: 1,
            max_aspect_num: 4,
            base_pad: 2,
            seed_threshold: 56,
            seed_support_min: 160,
            seed_grow_tiles: 3,
            seed_pad: 16,
            weak_support_min: 128,
            weak_pad: 112,
            weak_cap_num: 2,
            weak_cap_den: 25,
            split_cap_num: 1,
            split_cap_den: 0,
            max_frame_area_num: 2,
            max_frame_area_den: 5,
        })
        .extract_into(
            CountGridHybridRoiArgs {
                counts: &counts,
                cols: 4,
                rows: 3,
                frame_width: 32,
                frame_height: 24,
            },
            &mut scratch,
            &mut rois,
        );

        assert_eq!(report.roi_count, 1);
        assert_eq!(
            rois,
            vec![ByteMaskRoi {
                x0: 6,
                y0: 6,
                x1: 26,
                y1: 18,
            }]
        );
    }

    #[test]
    fn extracts_count_grid_hybrid_seed_split_rois() {
        let counts = [24, 56, 24, 24, 24, 24, 56, 24];
        let mut scratch = CountGridHybridRoiScratch::default();
        let mut rois = Vec::new();

        let report = CountGridHybridRoiExtractor::new(CountGridHybridRoiConfig {
            tile_size: 8,
            tile_threshold: 24,
            support_mode: CountGridHybridSupportMode::ActiveTiles,
            support_min: 1,
            max_aspect_num: 16,
            base_pad: 0,
            seed_threshold: 56,
            seed_support_min: 56,
            seed_grow_tiles: 0,
            seed_pad: 0,
            weak_support_min: 128,
            weak_pad: 112,
            weak_cap_num: 2,
            weak_cap_den: 25,
            split_cap_num: 1,
            split_cap_den: 5,
            max_frame_area_num: 1,
            max_frame_area_den: 1,
        })
        .extract_into(
            CountGridHybridRoiArgs {
                counts: &counts,
                cols: 8,
                rows: 1,
                frame_width: 64,
                frame_height: 8,
            },
            &mut scratch,
            &mut rois,
        );

        assert_eq!(report.roi_count, 2);
        assert_eq!(
            rois,
            vec![
                ByteMaskRoi {
                    x0: 8,
                    y0: 0,
                    x1: 16,
                    y1: 8,
                },
                ByteMaskRoi {
                    x0: 48,
                    y0: 0,
                    x1: 56,
                    y1: 8,
                },
            ]
        );
    }

    #[test]
    fn extracts_count_grid_hybrid_with_evidence_support() {
        let counts = [
            24, 24, //
            24, 24,
        ];
        let mut scratch = CountGridHybridRoiScratch::default();
        let mut rois = Vec::new();

        let report = CountGridHybridRoiExtractor::new(CountGridHybridRoiConfig {
            tile_size: 8,
            tile_threshold: 24,
            support_mode: CountGridHybridSupportMode::Evidence,
            support_min: 80,
            max_aspect_num: 4,
            base_pad: 0,
            seed_threshold: 56,
            seed_support_min: 160,
            seed_grow_tiles: 3,
            seed_pad: 16,
            weak_support_min: 128,
            weak_pad: 112,
            weak_cap_num: 2,
            weak_cap_den: 25,
            split_cap_num: 1,
            split_cap_den: 0,
            max_frame_area_num: 2,
            max_frame_area_den: 5,
        })
        .extract_into(
            CountGridHybridRoiArgs {
                counts: &counts,
                cols: 2,
                rows: 2,
                frame_width: 16,
                frame_height: 16,
            },
            &mut scratch,
            &mut rois,
        );

        assert_eq!(report.roi_count, 1);
        assert_eq!(
            rois,
            vec![ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 16,
                y1: 16,
            }]
        );
    }

    #[test]
    fn builds_padded_tile_roi_box_clamped_to_frame() {
        let report = CountGridTileRoiBoxer::new(CountGridTileRoiBoxConfig {
            tile_size: 8,
            pad: 3,
        })
        .box_roi(CountGridTileRoiBoxArgs {
            min_col: 0,
            min_row: 1,
            max_col: 3,
            max_row: 4,
            frame_width: 30,
            frame_height: 34,
        });

        assert_eq!(
            report.roi,
            Some(ByteMaskRoi {
                x0: 0,
                y0: 5,
                x1: 30,
                y1: 34,
            })
        );
    }

    #[test]
    fn rejects_empty_tile_roi_boxes() {
        let report = CountGridTileRoiBoxer::new(CountGridTileRoiBoxConfig {
            tile_size: 8,
            pad: 0,
        })
        .box_roi(CountGridTileRoiBoxArgs {
            min_col: 4,
            min_row: 0,
            max_col: 3,
            max_row: 0,
            frame_width: 32,
            frame_height: 32,
        });

        assert_eq!(report.roi, None);
    }
}
