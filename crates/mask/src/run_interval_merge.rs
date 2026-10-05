#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunInterval {
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunIntervalMergeArgs {
    pub last: Option<RunInterval>,
    pub next: RunInterval,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunIntervalMergeConfig {
    pub merge_gap: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunIntervalMergeAction {
    Skip,
    Append,
    Merge { x1: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunIntervalMergeReport {
    pub action: RunIntervalMergeAction,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunIntervalMergeScratch;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunIntervalMerger {
    config: RunIntervalMergeConfig,
}

pub trait MergeableLabeledRunSpan: Copy {
    fn new_labeled_run(y: usize, x0: usize, x1: usize, label: usize) -> Self;
    fn interval(self) -> RunInterval;
    fn set_x1(&mut self, x1: usize);
}

#[derive(Debug)]
pub struct MergeableLabeledRunAppendArgs<'a, R> {
    pub runs: &'a mut Vec<R>,
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MergeableLabeledRunAppendConfig {
    pub merge_gap: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MergeableLabeledRunAppendReport {
    pub action: RunIntervalMergeAction,
    pub label: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergeableLabeledRunAppendScratch {
    interval: RunIntervalMergeScratch,
}

pub struct MergeableLabeledRunAppender {
    config: MergeableLabeledRunAppendConfig,
}

impl RunIntervalMerger {
    pub fn new(config: RunIntervalMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> RunIntervalMergeConfig {
        self.config
    }

    pub fn merge(
        &self,
        args: RunIntervalMergeArgs,
        _scratch: &mut RunIntervalMergeScratch,
    ) -> RunIntervalMergeReport {
        if args.next.x0 >= args.next.x1 {
            return RunIntervalMergeReport {
                action: RunIntervalMergeAction::Skip,
            };
        }
        if let Some(last) = args.last
            && last.y == args.next.y
            && last.x1.saturating_add(self.config.merge_gap) >= args.next.x0
        {
            return RunIntervalMergeReport {
                action: RunIntervalMergeAction::Merge {
                    x1: last.x1.max(args.next.x1),
                },
            };
        }
        RunIntervalMergeReport {
            action: RunIntervalMergeAction::Append,
        }
    }
}

impl MergeableLabeledRunAppender {
    pub fn new(config: MergeableLabeledRunAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> MergeableLabeledRunAppendConfig {
        self.config
    }

    pub fn append<R: MergeableLabeledRunSpan>(
        &self,
        args: MergeableLabeledRunAppendArgs<'_, R>,
        scratch: &mut MergeableLabeledRunAppendScratch,
    ) -> MergeableLabeledRunAppendReport {
        let merger = RunIntervalMerger::new(RunIntervalMergeConfig {
            merge_gap: self.config.merge_gap,
        });
        let report = merger.merge(
            RunIntervalMergeArgs {
                last: args.runs.last().copied().map(R::interval),
                next: RunInterval {
                    y: args.y,
                    x0: args.x0,
                    x1: args.x1,
                },
            },
            &mut scratch.interval,
        );
        match report.action {
            RunIntervalMergeAction::Skip => MergeableLabeledRunAppendReport {
                action: report.action,
                label: None,
            },
            RunIntervalMergeAction::Append => {
                let label = args.runs.len();
                args.runs
                    .push(R::new_labeled_run(args.y, args.x0, args.x1, label));
                MergeableLabeledRunAppendReport {
                    action: report.action,
                    label: Some(label),
                }
            }
            RunIntervalMergeAction::Merge { x1 } => {
                if let Some(last) = args.runs.last_mut() {
                    last.set_x1(x1);
                }
                MergeableLabeledRunAppendReport {
                    action: report.action,
                    label: args.runs.len().checked_sub(1),
                }
            }
        }
    }
}

impl Default for MergeableLabeledRunAppender {
    fn default() -> Self {
        Self::new(MergeableLabeledRunAppendConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct TestLabeledRun {
        y: usize,
        x0: usize,
        x1: usize,
        label: usize,
    }

    impl MergeableLabeledRunSpan for TestLabeledRun {
        fn new_labeled_run(y: usize, x0: usize, x1: usize, label: usize) -> Self {
            Self { y, x0, x1, label }
        }

        fn interval(self) -> RunInterval {
            RunInterval {
                y: self.y,
                x0: self.x0,
                x1: self.x1,
            }
        }

        fn set_x1(&mut self, x1: usize) {
            self.x1 = x1;
        }
    }

    #[test]
    fn skips_empty_interval() {
        let merger = RunIntervalMerger::default();
        let mut scratch = RunIntervalMergeScratch;

        let report = merger.merge(
            RunIntervalMergeArgs {
                last: None,
                next: RunInterval { y: 2, x0: 4, x1: 4 },
            },
            &mut scratch,
        );

        assert_eq!(report.action, RunIntervalMergeAction::Skip);
    }

    #[test]
    fn merges_same_row_overlapping_interval() {
        let merger = RunIntervalMerger::default();
        let mut scratch = RunIntervalMergeScratch;

        let report = merger.merge(
            RunIntervalMergeArgs {
                last: Some(RunInterval { y: 3, x0: 2, x1: 8 }),
                next: RunInterval {
                    y: 3,
                    x0: 7,
                    x1: 12,
                },
            },
            &mut scratch,
        );

        assert_eq!(report.action, RunIntervalMergeAction::Merge { x1: 12 });
    }

    #[test]
    fn merges_same_row_interval_with_configured_gap() {
        let merger = RunIntervalMerger::new(RunIntervalMergeConfig { merge_gap: 2 });
        let mut scratch = RunIntervalMergeScratch;

        let report = merger.merge(
            RunIntervalMergeArgs {
                last: Some(RunInterval { y: 3, x0: 2, x1: 8 }),
                next: RunInterval {
                    y: 3,
                    x0: 10,
                    x1: 12,
                },
            },
            &mut scratch,
        );

        assert_eq!(report.action, RunIntervalMergeAction::Merge { x1: 12 });
    }

    #[test]
    fn appends_different_row_or_large_gap() {
        let merger = RunIntervalMerger::new(RunIntervalMergeConfig { merge_gap: 1 });
        let mut scratch = RunIntervalMergeScratch;

        let different_row = merger.merge(
            RunIntervalMergeArgs {
                last: Some(RunInterval { y: 2, x0: 2, x1: 8 }),
                next: RunInterval {
                    y: 3,
                    x0: 7,
                    x1: 12,
                },
            },
            &mut scratch,
        );
        let large_gap = merger.merge(
            RunIntervalMergeArgs {
                last: Some(RunInterval { y: 3, x0: 2, x1: 8 }),
                next: RunInterval {
                    y: 3,
                    x0: 10,
                    x1: 12,
                },
            },
            &mut scratch,
        );

        assert_eq!(different_row.action, RunIntervalMergeAction::Append);
        assert_eq!(large_gap.action, RunIntervalMergeAction::Append);
    }

    #[test]
    fn appends_or_extends_labeled_runs() {
        let appender =
            MergeableLabeledRunAppender::new(MergeableLabeledRunAppendConfig { merge_gap: 1 });
        let mut scratch = MergeableLabeledRunAppendScratch::default();
        let mut runs: Vec<TestLabeledRun> = Vec::new();

        let first = appender.append(
            MergeableLabeledRunAppendArgs {
                runs: &mut runs,
                y: 2,
                x0: 4,
                x1: 8,
            },
            &mut scratch,
        );
        let merged = appender.append(
            MergeableLabeledRunAppendArgs {
                runs: &mut runs,
                y: 2,
                x0: 9,
                x1: 12,
            },
            &mut scratch,
        );
        let second = appender.append(
            MergeableLabeledRunAppendArgs {
                runs: &mut runs,
                y: 3,
                x0: 1,
                x1: 3,
            },
            &mut scratch,
        );

        assert_eq!(first.action, RunIntervalMergeAction::Append);
        assert_eq!(first.label, Some(0));
        assert_eq!(merged.action, RunIntervalMergeAction::Merge { x1: 12 });
        assert_eq!(merged.label, Some(0));
        assert_eq!(second.action, RunIntervalMergeAction::Append);
        assert_eq!(second.label, Some(1));
        assert_eq!(
            runs,
            vec![
                TestLabeledRun {
                    y: 2,
                    x0: 4,
                    x1: 12,
                    label: 0,
                },
                TestLabeledRun {
                    y: 3,
                    x0: 1,
                    x1: 3,
                    label: 1,
                },
            ]
        );
    }
}
