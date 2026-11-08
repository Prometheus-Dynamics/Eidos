#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileRectStatsConfig;

pub struct TileRectStatsCollector {
    config: TileRectStatsConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8StatsConfig;

pub struct Tile8StatsCollector {
    config: Tile8StatsConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8PairStatsConfig;

pub struct Tile8PairStatsCollector {
    config: Tile8PairStatsConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8SumConfig;

pub struct Tile8SumCollector {
    config: Tile8SumConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8PairSumConfig;

pub struct Tile8PairSumCollector {
    config: Tile8PairSumConfig,
}

impl TileRectStatsCollector {
    pub fn new(config: TileRectStatsConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> TileRectStatsConfig {
        self.config
    }
}

impl Default for TileRectStatsCollector {
    fn default() -> Self {
        Self::new(TileRectStatsConfig)
    }
}

impl Tile8StatsCollector {
    pub fn new(config: Tile8StatsConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8StatsConfig {
        self.config
    }
}

impl Default for Tile8StatsCollector {
    fn default() -> Self {
        Self::new(Tile8StatsConfig)
    }
}

impl Tile8PairStatsCollector {
    pub fn new(config: Tile8PairStatsConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8PairStatsConfig {
        self.config
    }
}

impl Default for Tile8PairStatsCollector {
    fn default() -> Self {
        Self::new(Tile8PairStatsConfig)
    }
}

impl Tile8SumCollector {
    pub fn new(config: Tile8SumConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8SumConfig {
        self.config
    }
}

impl Default for Tile8SumCollector {
    fn default() -> Self {
        Self::new(Tile8SumConfig)
    }
}

impl Tile8PairSumCollector {
    pub fn new(config: Tile8PairSumConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8PairSumConfig {
        self.config
    }
}

impl Default for Tile8PairSumCollector {
    fn default() -> Self {
        Self::new(Tile8PairSumConfig)
    }
}

#[cfg(test)]
mod tests {}
