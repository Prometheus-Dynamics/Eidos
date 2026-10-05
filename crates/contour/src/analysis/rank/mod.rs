use super::baseline::*;
use super::*;
use core::cmp::Ordering;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl LargestContour {
    pub fn new(metric: LargestContourMetric) -> Self {
        Self { metric }
    }

    pub fn apply<'a>(&mut self, contours: &'a Contours) -> Option<&'a Contour> {
        contours.items.iter().max_by(|left, right| {
            metric_value(self.metric, left)
                .partial_cmp(&metric_value(self.metric, right))
                .unwrap_or(Ordering::Equal)
        })
    }
}

impl ContourRanker {
    pub fn new(config: ContourRankConfig) -> Self {
        Self {
            config,
            rankings: ContourRankings::default(),
        }
    }

    pub fn config(&self) -> ContourRankConfig {
        self.config
    }

    pub fn apply(&mut self, contours: &Contours) -> &ContourRankings {
        let config = self.config;
        self.rankings.indices.clear();
        if self.rankings.indices.capacity() < contours.items.len() {
            self.rankings.indices.reserve(contours.items.len());
        }
        self.rankings.indices.extend(0..contours.items.len());
        self.rankings.indices.sort_by(|left, right| {
            let ordering = metric_value(config.metric, &contours.items[*left])
                .partial_cmp(&metric_value(config.metric, &contours.items[*right]))
                .unwrap_or(Ordering::Equal);
            match config.order {
                ContourSortOrder::Ascending => ordering,
                ContourSortOrder::Descending => ordering.reverse(),
            }
        });
        if let Some(limit) = config.limit {
            self.rankings.indices.truncate(limit);
        }
        &self.rankings
    }
}

pub fn select_top_n(
    contours: &Contours,
    metric: LargestContourMetric,
    count: usize,
) -> ContourRankings {
    let mut ranker = ContourRanker::new(ContourRankConfig {
        metric,
        order: ContourSortOrder::Descending,
        limit: Some(count),
    });
    ranker.apply(contours).clone()
}

pub fn select_top_n_into(
    contours: &Contours,
    metric: LargestContourMetric,
    count: usize,
    rankings: &mut ContourRankings,
) {
    rankings.indices.clear();
    if rankings.indices.capacity() < contours.items.len() {
        rankings.indices.reserve(contours.items.len());
    }
    rankings.indices.extend(0..contours.items.len());
    rankings.indices.sort_by(|left, right| {
        metric_value(metric, &contours.items[*right])
            .partial_cmp(&metric_value(metric, &contours.items[*left]))
            .unwrap_or(Ordering::Equal)
    });
    rankings.indices.truncate(count);
}

pub fn select_top_n_by<F>(contours: &Contours, count: usize, mut score: F) -> ContourRankings
where
    F: FnMut(&Contour) -> f32,
{
    let mut rankings = ContourRankings {
        indices: Vec::with_capacity(contours.items.len()),
    };
    select_top_n_by_into(contours, count, &mut score, &mut rankings);
    rankings
}

pub fn select_top_n_by_into<F>(
    contours: &Contours,
    count: usize,
    mut score: F,
    rankings: &mut ContourRankings,
) where
    F: FnMut(&Contour) -> f32,
{
    rankings.indices.clear();
    if rankings.indices.capacity() < contours.items.len() {
        rankings.indices.reserve(contours.items.len());
    }
    rankings.indices.extend(0..contours.items.len());
    rankings.indices.sort_by(|left, right| {
        score(&contours.items[*right])
            .partial_cmp(&score(&contours.items[*left]))
            .unwrap_or(Ordering::Equal)
    });
    rankings.indices.truncate(count);
}
