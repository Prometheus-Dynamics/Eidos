use super::baseline::*;
use super::*;
use core::cmp::Ordering;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl LargestContour {
    pub fn new(metric: LargestContourMetric) -> Self {
        Self { metric }
    }

    /// The contour with the largest metric value; on a tie (an unordered
    /// NaN comparison included) the later contour wins, as
    /// [`Iterator::max_by`] does. Each contour's metric is computed once.
    pub fn apply<'a>(&mut self, contours: &'a Contours) -> Option<&'a Contour> {
        let metric = self.metric;
        max_by_value(&contours.items, |contour| metric_value(metric, contour))
    }
}

/// The item whose `value` is largest, computing each item's value once.
///
/// It returns exactly what `items.iter().max_by(|a, b|
/// value(a).partial_cmp(&value(b)).unwrap_or(Equal))` returns: the running
/// best is replaced unless it compares `Greater` than the next value, so a
/// tie, or a comparison with a NaN on either side, goes to the later item.
pub(crate) fn max_by_value<T>(items: &[T], mut value: impl FnMut(&T) -> f32) -> Option<&T> {
    let (first, rest) = items.split_first()?;
    let mut best = first;
    let mut best_value = value(first);
    for item in rest {
        let next = value(item);
        if best_value.partial_cmp(&next).unwrap_or(Ordering::Equal) != Ordering::Greater {
            best = item;
            best_value = next;
        }
    }
    Some(best)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// `max_by` with the comparator `LargestContour::apply` used before the
    /// one-evaluation fold: the reference the fold must match.
    fn max_by_reference(values: &[f32]) -> Option<usize> {
        let indices: Vec<usize> = (0..values.len()).collect();
        indices
            .iter()
            .max_by(|a, b| {
                values[**a]
                    .partial_cmp(&values[**b])
                    .unwrap_or(Ordering::Equal)
            })
            .copied()
    }

    fn fold(values: &[f32]) -> Option<usize> {
        let indices: Vec<usize> = (0..values.len()).collect();
        max_by_value(&indices, |i| values[*i]).copied()
    }

    /// Pins the tie rule: equal values and NaN comparisons go to the later
    /// item, exactly as `max_by` does. A fold that keeps the first of equal
    /// values, or skips NaN, fails here.
    #[test]
    fn largest_by_value_keeps_max_by_tie_and_nan_rule() {
        let nan = f32::NAN;
        let cases: &[(&[f32], Option<usize>)] = &[
            (&[], None),
            (&[1.0], Some(0)),
            (&[2.0, 2.0], Some(1)),
            (&[3.0, 1.0, 3.0, 2.0], Some(2)),
            (&[5.0, nan], Some(1)),
            (&[nan, 5.0], Some(1)),
            (&[5.0, nan, 1.0], Some(2)),
            (&[nan, nan], Some(1)),
            (&[9.0, 1.0, nan, 4.0, 4.0], Some(4)),
            (&[0.0, -0.0], Some(1)),
            (&[f32::INFINITY, 1.0, f32::INFINITY], Some(2)),
        ];
        for (values, expected) in cases {
            assert_eq!(fold(values), *expected, "{values:?}");
            assert_eq!(max_by_reference(values), *expected, "{values:?}");
        }
        // Every 4-long sequence over a small alphabet with NaN: the fold and
        // `max_by` pick the same index.
        let alphabet = [nan, -1.0, 0.0, 2.0, 2.0];
        for code in 0..alphabet.len().pow(4) {
            let mut c = code;
            let values: Vec<f32> = (0..4)
                .map(|_| {
                    let v = alphabet[c % alphabet.len()];
                    c /= alphabet.len();
                    v
                })
                .collect();
            assert_eq!(fold(&values), max_by_reference(&values), "{values:?}");
        }
    }

    /// `LargestContour::apply` on contours with equal areas returns the later
    /// one, and evaluates the metric once per contour.
    #[test]
    fn largest_contour_tie_goes_to_the_later_contour() {
        let square = |x: i32| Contour {
            points: vec![
                PointI { x, y: 0 },
                PointI { x: x + 4, y: 0 },
                PointI { x: x + 4, y: 4 },
                PointI { x, y: 4 },
            ],
        };
        let contours = Contours {
            items: vec![square(0), square(10), square(20)],
        };
        for metric in [
            LargestContourMetric::Area,
            LargestContourMetric::BoundsArea,
            LargestContourMetric::PointCount,
            LargestContourMetric::Perimeter,
        ] {
            let largest = LargestContour::new(metric)
                .apply(&contours)
                .expect("largest");
            assert_eq!(largest.points[0].x, 20, "{metric:?}");
        }
        let mut calls = 0;
        let picked = max_by_value(&contours.items, |c| {
            calls += 1;
            metric_value(LargestContourMetric::Area, c)
        });
        assert_eq!(picked.map(|c| c.points[0].x), Some(20));
        assert_eq!(calls, contours.items.len());
    }
}
