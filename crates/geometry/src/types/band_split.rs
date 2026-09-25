#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlignedEqualBandSplitArgs {
    pub length: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlignedEqualBandSplitConfig {
    pub alignment: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlignedEqualBandSplitReport<const N: usize> {
    pub splits: Option<[usize; N]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AlignedEqualBandSplitScratch;

pub struct AlignedEqualBandSplitter<const N: usize> {
    config: AlignedEqualBandSplitConfig,
}

pub type AlignedEqualBandSplitCleanArgs = AlignedEqualBandSplitArgs;
pub type AlignedEqualBandSplitCleanConfig = AlignedEqualBandSplitConfig;
pub type AlignedEqualBandSplitCleanReport<const N: usize> = AlignedEqualBandSplitReport<N>;
pub type AlignedEqualBandSplitCleanScratch = AlignedEqualBandSplitScratch;

pub struct AlignedEqualBandSplitCleaner<const N: usize> {
    splitter: AlignedEqualBandSplitter<N>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeightedAlignedBandSplitArgs<'a> {
    pub row_costs: &'a [usize],
    pub length: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeightedAlignedBandSplitConfig {
    pub alignment: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeightedAlignedBandSplitReport<const N: usize> {
    pub splits: Option<[usize; N]>,
    pub total_cost: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WeightedAlignedBandSplitScratch;

pub struct WeightedAlignedBandSplitter<const N: usize> {
    config: WeightedAlignedBandSplitConfig,
}

pub type WeightedAlignedBandSplitCleanArgs<'a> = WeightedAlignedBandSplitArgs<'a>;
pub type WeightedAlignedBandSplitCleanConfig = WeightedAlignedBandSplitConfig;
pub type WeightedAlignedBandSplitCleanReport<const N: usize> = WeightedAlignedBandSplitReport<N>;
pub type WeightedAlignedBandSplitCleanScratch = WeightedAlignedBandSplitScratch;

pub struct WeightedAlignedBandSplitCleaner<const N: usize> {
    splitter: WeightedAlignedBandSplitter<N>,
}

impl<const N: usize> AlignedEqualBandSplitter<N> {
    pub fn new(config: AlignedEqualBandSplitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> AlignedEqualBandSplitConfig {
        self.config
    }

    pub fn split(
        &self,
        args: AlignedEqualBandSplitArgs,
        _scratch: &mut AlignedEqualBandSplitScratch,
    ) -> AlignedEqualBandSplitReport<N> {
        let alignment = self.config.alignment;
        let bands = N + 1;
        if N == 0 || alignment == 0 || args.length < alignment.saturating_mul(bands) {
            return AlignedEqualBandSplitReport { splits: None };
        }

        let mut splits = [0usize; N];
        for index in 0..N {
            let numerator = index + 1;
            let mut split = (args.length.saturating_mul(numerator) / bands / alignment)
                .saturating_mul(alignment);
            if split == 0 {
                split = alignment;
            }
            if split >= args.length {
                split = args.length.saturating_sub(alignment);
            }
            if index > 0 && split <= splits[index - 1] {
                split = splits[index - 1].saturating_add(alignment);
            }
            splits[index] = split;
        }

        if splits.windows(2).all(|pair| pair[0] < pair[1]) && splits[N - 1] < args.length {
            AlignedEqualBandSplitReport {
                splits: Some(splits),
            }
        } else {
            AlignedEqualBandSplitReport { splits: None }
        }
    }
}

impl<const N: usize> AlignedEqualBandSplitCleaner<N> {
    pub fn new(config: AlignedEqualBandSplitCleanConfig) -> Self {
        Self {
            splitter: AlignedEqualBandSplitter::new(config),
        }
    }

    pub fn config(&self) -> AlignedEqualBandSplitCleanConfig {
        self.splitter.config()
    }

    pub fn split(
        &self,
        args: AlignedEqualBandSplitCleanArgs,
        scratch: &mut AlignedEqualBandSplitCleanScratch,
    ) -> AlignedEqualBandSplitCleanReport<N> {
        self.splitter.split(args, scratch)
    }
}

impl<const N: usize> Default for AlignedEqualBandSplitter<N> {
    fn default() -> Self {
        Self::new(AlignedEqualBandSplitConfig { alignment: 1 })
    }
}

impl<const N: usize> Default for AlignedEqualBandSplitCleaner<N> {
    fn default() -> Self {
        Self::new(AlignedEqualBandSplitCleanConfig { alignment: 1 })
    }
}

impl<const N: usize> WeightedAlignedBandSplitter<N> {
    pub fn new(config: WeightedAlignedBandSplitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> WeightedAlignedBandSplitConfig {
        self.config
    }

    pub fn split(
        &self,
        args: WeightedAlignedBandSplitArgs<'_>,
        _scratch: &mut WeightedAlignedBandSplitScratch,
    ) -> WeightedAlignedBandSplitReport<N> {
        let alignment = self.config.alignment;
        let cells = args.row_costs.len();
        if N == 0 || alignment == 0 || cells < N + 1 || args.length == 0 {
            return WeightedAlignedBandSplitReport {
                splits: None,
                total_cost: 0,
            };
        }

        let total_cost = args
            .row_costs
            .iter()
            .copied()
            .fold(0usize, usize::saturating_add);
        if total_cost == 0 {
            return WeightedAlignedBandSplitReport {
                splits: None,
                total_cost,
            };
        }

        let mut splits_cy = [0usize; N];
        let mut previous_cy = 0usize;
        for (target_index, split_cy_out) in splits_cy.iter_mut().enumerate() {
            let target = total_cost.saturating_mul(target_index + 1) / (N + 1);
            let remaining_splits = (N - 1).saturating_sub(target_index);
            let min_cy = previous_cy.saturating_add(1);
            let max_cy = cells.saturating_sub(remaining_splits + 1);
            if min_cy > max_cy {
                return WeightedAlignedBandSplitReport {
                    splits: None,
                    total_cost,
                };
            }

            let mut accum = 0usize;
            let mut best_cy = min_cy;
            let mut best_delta = usize::MAX;
            for (cy, cost) in args.row_costs.iter().copied().enumerate() {
                accum = accum.saturating_add(cost);
                let split_cy = (cy + 1).min(cells - 1);
                if split_cy < min_cy || split_cy > max_cy {
                    continue;
                }
                let delta = accum.abs_diff(target);
                if delta < best_delta {
                    best_delta = delta;
                    best_cy = split_cy;
                }
            }
            *split_cy_out = best_cy;
            previous_cy = best_cy;
        }

        let mut splits = [0usize; N];
        for index in 0..N {
            splits[index] = splits_cy[index].saturating_mul(alignment);
        }
        if splits.windows(2).all(|pair| pair[0] < pair[1]) && splits[N - 1] < args.length {
            WeightedAlignedBandSplitReport {
                splits: Some(splits),
                total_cost,
            }
        } else {
            WeightedAlignedBandSplitReport {
                splits: None,
                total_cost,
            }
        }
    }
}

impl<const N: usize> WeightedAlignedBandSplitCleaner<N> {
    pub fn new(config: WeightedAlignedBandSplitCleanConfig) -> Self {
        Self {
            splitter: WeightedAlignedBandSplitter::new(config),
        }
    }

    pub fn config(&self) -> WeightedAlignedBandSplitCleanConfig {
        self.splitter.config()
    }

    pub fn split(
        &self,
        args: WeightedAlignedBandSplitCleanArgs<'_>,
        scratch: &mut WeightedAlignedBandSplitCleanScratch,
    ) -> WeightedAlignedBandSplitCleanReport<N> {
        self.splitter.split(args, scratch)
    }
}

impl<const N: usize> Default for WeightedAlignedBandSplitter<N> {
    fn default() -> Self {
        Self::new(WeightedAlignedBandSplitConfig { alignment: 1 })
    }
}

impl<const N: usize> Default for WeightedAlignedBandSplitCleaner<N> {
    fn default() -> Self {
        Self::new(WeightedAlignedBandSplitCleanConfig { alignment: 1 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_splitter_aligns_four_bands() {
        let report =
            AlignedEqualBandSplitter::<3>::new(AlignedEqualBandSplitConfig { alignment: 16 })
                .split(
                    AlignedEqualBandSplitArgs { length: 100 },
                    &mut AlignedEqualBandSplitScratch,
                );

        assert_eq!(report.splits, Some([16, 48, 64]));
    }

    #[test]
    fn equal_splitter_aligns_eight_bands() {
        let report =
            AlignedEqualBandSplitter::<7>::new(AlignedEqualBandSplitConfig { alignment: 16 })
                .split(
                    AlignedEqualBandSplitArgs { length: 160 },
                    &mut AlignedEqualBandSplitScratch,
                );

        assert_eq!(report.splits, Some([16, 32, 48, 80, 96, 112, 128]));
    }

    #[test]
    fn weighted_splitter_balances_row_costs() {
        let costs = [1usize, 1, 10, 1, 1, 10, 1, 1];
        let report =
            WeightedAlignedBandSplitter::<3>::new(WeightedAlignedBandSplitConfig { alignment: 16 })
                .split(
                    WeightedAlignedBandSplitArgs {
                        row_costs: &costs,
                        length: 128,
                    },
                    &mut WeightedAlignedBandSplitScratch,
                );

        assert_eq!(report.total_cost, 26);
        assert_eq!(report.splits, Some([32, 64, 80]));
    }
}
