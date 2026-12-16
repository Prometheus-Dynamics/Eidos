use crate::{ByteMaskRoi, ByteMaskRoiBounds, CompactRunImage};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct CompactRunRoiStatsArgs<'a, R> {
    pub runs: &'a CompactRunImage,
    pub frame_width: usize,
    pub frame_height: usize,
    pub roi: R,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiStatsConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiStatsReport {
    pub bounds: Option<ByteMaskRoi>,
    pub pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiStatsScratch;

pub struct CompactRunRoiStatsCollector {
    config: CompactRunRoiStatsConfig,
}

#[derive(Debug)]
pub struct CompactRunForegroundRoiArgs<'a> {
    pub runs: &'a CompactRunImage,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunForegroundRoiConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunForegroundRoiReport {
    pub bounds: Option<ByteMaskRoi>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunForegroundRoiScratch;

pub struct CompactRunForegroundRoiFinder {
    config: CompactRunForegroundRoiConfig,
}

#[derive(Debug)]
pub struct CompactRunRoiTraceSelectArgs<'a, R> {
    pub runs: &'a CompactRunImage,
    pub frame_width: usize,
    pub frame_height: usize,
    pub roi: R,
    pub min_pixels: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactRunRoiTraceSelectConfig {
    pub crop_foreground: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiTraceSelectReport {
    pub roi: Option<ByteMaskRoi>,
    pub pixels: usize,
    pub accepted: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiTraceSelectScratch {
    stats: CompactRunRoiStatsScratch,
    min_pixels: CompactRunRoiMinPixelsScratch,
}

pub struct CompactRunRoiTraceSelector {
    config: CompactRunRoiTraceSelectConfig,
}

impl CompactRunRoiStatsCollector {
    pub fn config(&self) -> CompactRunRoiStatsConfig {
        self.config
    }

    pub fn new(config: CompactRunRoiStatsConfig) -> Self {
        Self { config }
    }

    pub fn collect<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiStatsArgs<'_, R>,
        _scratch: &mut CompactRunRoiStatsScratch,
    ) -> CompactRunRoiStatsReport {
        let x0 = args.roi.x0().min(args.frame_width);
        let x1 = args.roi.x1().min(args.frame_width);
        let y0 = args.roi.y0().min(args.frame_height);
        let y1 = args
            .roi
            .y1()
            .min(args.frame_height)
            .min(args.runs.height() as usize);
        if x0 >= x1 || y0 >= y1 {
            return CompactRunRoiStatsReport::default();
        }

        let row_offsets = args.runs.row_offsets();
        let all_runs = args.runs.runs();
        let mut min_x = x1;
        let mut max_x = x0;
        let mut min_y = y1;
        let mut max_y = y0;
        let mut pixels = 0usize;
        let mut run_count = 0usize;

        for y in y0..y1 {
            let row_runs = &all_runs[row_offsets[y]..row_offsets[y + 1]];
            let first = row_runs.partition_point(|run| run.end_x as usize <= x0);
            for run in &row_runs[first..] {
                let run_x0 = run.start_x as usize;
                if run_x0 >= x1 {
                    break;
                }
                let clipped_x0 = run_x0.max(x0);
                let clipped_x1 = (run.end_x as usize).min(x1);
                if clipped_x0 >= clipped_x1 {
                    continue;
                }
                min_x = min_x.min(clipped_x0);
                max_x = max_x.max(clipped_x1);
                min_y = min_y.min(y);
                max_y = max_y.max(y.saturating_add(1));
                pixels = pixels.saturating_add(clipped_x1 - clipped_x0);
                run_count = run_count.saturating_add(1);
            }
        }

        CompactRunRoiStatsReport {
            bounds: (pixels > 0 && min_x < max_x && min_y < max_y).then_some(ByteMaskRoi {
                x0: min_x,
                y0: min_y,
                x1: max_x,
                y1: max_y,
            }),
            pixels,
            run_count,
        }
    }
}

impl Default for CompactRunRoiStatsCollector {
    fn default() -> Self {
        Self::new(CompactRunRoiStatsConfig)
    }
}

impl CompactRunForegroundRoiFinder {
    pub fn new(config: CompactRunForegroundRoiConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunForegroundRoiConfig {
        self.config
    }

    pub fn find(
        &self,
        args: CompactRunForegroundRoiArgs<'_>,
        _scratch: &mut CompactRunForegroundRoiScratch,
    ) -> CompactRunForegroundRoiReport {
        let row_offsets = args.runs.row_offsets();
        let all_runs = args.runs.runs();
        let max_rows = args.frame_height.min(args.runs.height() as usize);
        let mut x0 = args.frame_width;
        let mut y0 = args.frame_height;
        let mut x1 = 0usize;
        let mut y1 = 0usize;
        for y in 0..max_rows {
            let start = row_offsets[y];
            let end = row_offsets[y + 1];
            if start == end {
                continue;
            }
            y0 = y0.min(y);
            y1 = y.saturating_add(1);
            for run in &all_runs[start..end] {
                x0 = x0.min(run.start_x as usize);
                x1 = x1.max(run.end_x as usize);
            }
        }

        CompactRunForegroundRoiReport {
            bounds: (x0 < x1 && y0 < y1).then_some(ByteMaskRoi {
                x0: x0.min(args.frame_width),
                y0: y0.min(args.frame_height),
                x1: x1.min(args.frame_width),
                y1: y1.min(args.frame_height),
            }),
        }
    }
}

impl Default for CompactRunForegroundRoiFinder {
    fn default() -> Self {
        Self::new(CompactRunForegroundRoiConfig)
    }
}

impl CompactRunRoiTraceSelector {
    pub fn new(config: CompactRunRoiTraceSelectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunRoiTraceSelectConfig {
        self.config
    }

    pub fn select<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiTraceSelectArgs<'_, R>,
        scratch: &mut CompactRunRoiTraceSelectScratch,
    ) -> CompactRunRoiTraceSelectReport {
        let roi = ByteMaskRoi {
            x0: args.roi.x0(),
            y0: args.roi.y0(),
            x1: args.roi.x1(),
            y1: args.roi.y1(),
        };
        if self.config.crop_foreground {
            let stats = CompactRunRoiStatsCollector::default().collect(
                CompactRunRoiStatsArgs {
                    runs: args.runs,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    roi,
                },
                &mut scratch.stats,
            );
            if stats.pixels < args.min_pixels {
                return CompactRunRoiTraceSelectReport {
                    roi: stats.bounds,
                    pixels: stats.pixels,
                    accepted: false,
                };
            }
            return CompactRunRoiTraceSelectReport {
                roi: stats.bounds,
                pixels: stats.pixels,
                accepted: stats.bounds.is_some(),
            };
        }

        if args.min_pixels > 0 {
            let report = CompactRunRoiMinPixelsChecker::default().check(
                CompactRunRoiMinPixelsArgs {
                    runs: args.runs,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    roi,
                    min_pixels: args.min_pixels,
                },
                &mut scratch.min_pixels,
            );
            if !report.reaches_min_pixels {
                return CompactRunRoiTraceSelectReport {
                    roi: Some(roi),
                    pixels: report.pixels,
                    accepted: false,
                };
            }
            return CompactRunRoiTraceSelectReport {
                roi: Some(roi),
                pixels: report.pixels,
                accepted: true,
            };
        }

        CompactRunRoiTraceSelectReport {
            roi: Some(roi),
            pixels: 0,
            accepted: true,
        }
    }
}

impl Default for CompactRunRoiTraceSelector {
    fn default() -> Self {
        Self::new(CompactRunRoiTraceSelectConfig {
            crop_foreground: false,
        })
    }
}

#[derive(Debug)]
pub struct CompactRunRoiMinPixelsArgs<'a, R> {
    pub runs: &'a CompactRunImage,
    pub frame_width: usize,
    pub frame_height: usize,
    pub roi: R,
    pub min_pixels: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiMinPixelsConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiMinPixelsReport {
    pub reaches_min_pixels: bool,
    pub pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiMinPixelsScratch;

pub struct CompactRunRoiMinPixelsChecker {
    config: CompactRunRoiMinPixelsConfig,
}

impl CompactRunRoiMinPixelsChecker {
    pub fn config(&self) -> CompactRunRoiMinPixelsConfig {
        self.config
    }

    pub fn new(config: CompactRunRoiMinPixelsConfig) -> Self {
        Self { config }
    }

    pub fn check<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiMinPixelsArgs<'_, R>,
        _scratch: &mut CompactRunRoiMinPixelsScratch,
    ) -> CompactRunRoiMinPixelsReport {
        let x0 = args.roi.x0().min(args.frame_width);
        let x1 = args.roi.x1().min(args.frame_width);
        let y0 = args.roi.y0().min(args.frame_height);
        let y1 = args
            .roi
            .y1()
            .min(args.frame_height)
            .min(args.runs.height() as usize);
        if x0 >= x1 || y0 >= y1 {
            return CompactRunRoiMinPixelsReport::default();
        }

        let row_offsets = args.runs.row_offsets();
        let all_runs = args.runs.runs();
        let mut pixels = 0usize;
        for y in y0..y1 {
            let row_runs = &all_runs[row_offsets[y]..row_offsets[y + 1]];
            let first = row_runs.partition_point(|run| run.end_x as usize <= x0);
            for run in &row_runs[first..] {
                let run_x0 = run.start_x as usize;
                if run_x0 >= x1 {
                    break;
                }
                let clipped_x0 = run_x0.max(x0);
                let clipped_x1 = (run.end_x as usize).min(x1);
                pixels = pixels.saturating_add(clipped_x1.saturating_sub(clipped_x0));
                if pixels >= args.min_pixels {
                    return CompactRunRoiMinPixelsReport {
                        reaches_min_pixels: true,
                        pixels,
                    };
                }
            }
        }

        CompactRunRoiMinPixelsReport {
            reaches_min_pixels: false,
            pixels,
        }
    }
}

impl Default for CompactRunRoiMinPixelsChecker {
    fn default() -> Self {
        Self::new(CompactRunRoiMinPixelsConfig)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RowRun;

    #[test]
    fn collects_bounds_pixels_and_run_count_for_clipped_roi() {
        let mut runs = CompactRunImage::new(12, 4);
        runs.begin_row(0);
        runs.push_run_reserved(RowRun {
            start_x: 1,
            end_x: 4,
        });
        runs.begin_row(1);
        runs.push_run_reserved(RowRun {
            start_x: 2,
            end_x: 8,
        });
        runs.begin_row(2);
        runs.push_run_reserved(RowRun {
            start_x: 7,
            end_x: 10,
        });
        runs.begin_row(3);
        runs.finish_rows();
        let mut scratch = CompactRunRoiStatsScratch;

        let report = CompactRunRoiStatsCollector::default().collect(
            CompactRunRoiStatsArgs {
                runs: &runs,
                frame_width: 12,
                frame_height: 4,
                roi: ByteMaskRoi {
                    x0: 3,
                    y0: 0,
                    x1: 9,
                    y1: 3,
                },
            },
            &mut scratch,
        );

        assert_eq!(
            report.bounds,
            Some(ByteMaskRoi {
                x0: 3,
                y0: 0,
                x1: 9,
                y1: 3,
            })
        );
        assert_eq!(report.pixels, 8);
        assert_eq!(report.run_count, 3);
    }

    #[test]
    fn checks_min_pixels_with_early_success() {
        let mut runs = CompactRunImage::new(8, 2);
        runs.begin_row(0);
        runs.push_run_reserved(RowRun {
            start_x: 1,
            end_x: 4,
        });
        runs.begin_row(1);
        runs.push_run_reserved(RowRun {
            start_x: 0,
            end_x: 2,
        });
        runs.finish_rows();
        let mut scratch = CompactRunRoiMinPixelsScratch;

        let report = CompactRunRoiMinPixelsChecker::default().check(
            CompactRunRoiMinPixelsArgs {
                runs: &runs,
                frame_width: 8,
                frame_height: 2,
                roi: ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 8,
                    y1: 2,
                },
                min_pixels: 4,
            },
            &mut scratch,
        );

        assert!(report.reaches_min_pixels);
        assert!(report.pixels >= 4);
    }

    #[test]
    fn trace_selector_crops_to_foreground_and_enforces_min_pixels() {
        let mut runs = CompactRunImage::new(12, 4);
        runs.begin_row(0);
        runs.push_run_reserved(RowRun {
            start_x: 1,
            end_x: 3,
        });
        runs.begin_row(1);
        runs.push_run_reserved(RowRun {
            start_x: 4,
            end_x: 8,
        });
        runs.begin_row(2);
        runs.begin_row(3);
        runs.finish_rows();
        let mut scratch = CompactRunRoiTraceSelectScratch::default();

        let report = CompactRunRoiTraceSelector::new(CompactRunRoiTraceSelectConfig {
            crop_foreground: true,
        })
        .select(
            CompactRunRoiTraceSelectArgs {
                runs: &runs,
                frame_width: 12,
                frame_height: 4,
                roi: ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 10,
                    y1: 3,
                },
                min_pixels: 5,
            },
            &mut scratch,
        );

        assert!(report.accepted);
        assert_eq!(report.pixels, 6);
        assert_eq!(
            report.roi,
            Some(ByteMaskRoi {
                x0: 1,
                y0: 0,
                x1: 8,
                y1: 2,
            })
        );
    }

    #[test]
    fn trace_selector_rejects_uncropped_roi_below_min_pixels() {
        let mut runs = CompactRunImage::new(8, 2);
        runs.begin_row(0);
        runs.push_run_reserved(RowRun {
            start_x: 0,
            end_x: 2,
        });
        runs.begin_row(1);
        runs.finish_rows();
        let mut scratch = CompactRunRoiTraceSelectScratch::default();

        let report = CompactRunRoiTraceSelector::new(CompactRunRoiTraceSelectConfig {
            crop_foreground: false,
        })
        .select(
            CompactRunRoiTraceSelectArgs {
                runs: &runs,
                frame_width: 8,
                frame_height: 2,
                roi: ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 8,
                    y1: 2,
                },
                min_pixels: 3,
            },
            &mut scratch,
        );

        assert!(!report.accepted);
        assert_eq!(report.pixels, 2);
        assert_eq!(
            report.roi,
            Some(ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 8,
                y1: 2,
            })
        );
    }

    #[test]
    fn finds_foreground_bounds_for_compact_runs() {
        let mut runs = CompactRunImage::new(12, 5);
        runs.begin_row(0);
        runs.begin_row(1);
        runs.push_run_reserved(RowRun {
            start_x: 4,
            end_x: 7,
        });
        runs.begin_row(2);
        runs.push_run_reserved(RowRun {
            start_x: 2,
            end_x: 9,
        });
        runs.begin_row(3);
        runs.begin_row(4);
        runs.push_run_reserved(RowRun {
            start_x: 5,
            end_x: 11,
        });
        runs.finish_rows();
        let mut scratch = CompactRunForegroundRoiScratch;

        let report = CompactRunForegroundRoiFinder::default().find(
            CompactRunForegroundRoiArgs {
                runs: &runs,
                frame_width: 10,
                frame_height: 4,
            },
            &mut scratch,
        );

        assert_eq!(
            report.bounds,
            Some(ByteMaskRoi {
                x0: 2,
                y0: 1,
                x1: 9,
                y1: 3,
            })
        );
    }

    #[test]
    fn foreground_bounds_returns_none_for_empty_runs() {
        let mut runs = CompactRunImage::new(8, 2);
        runs.finish_rows();
        let mut scratch = CompactRunForegroundRoiScratch;

        let report = CompactRunForegroundRoiFinder::default().find(
            CompactRunForegroundRoiArgs {
                runs: &runs,
                frame_width: 8,
                frame_height: 2,
            },
            &mut scratch,
        );

        assert_eq!(report.bounds, None);
    }
}
