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
            scores: Vec::new(),
        }
    }

    pub fn config(&self) -> ContourRankConfig {
        self.config
    }

    /// Ranks contours by `self.config.metric`, evaluating each contour's metric
    /// once into reusable scratch before sorting (preserving the exact stable
    /// `partial_cmp().unwrap_or(Ordering::Equal)` tie and NaN order).
    pub fn apply(&mut self, contours: &Contours) -> &ContourRankings {
        let config = self.config;
        self.scores.clear();
        if self.scores.capacity() < contours.items.len() {
            self.scores.reserve(contours.items.len());
        }
        self.scores.extend(
            contours
                .items
                .iter()
                .map(|contour| metric_value(config.metric, contour)),
        );
        sort_indices_by_scores(
            &mut self.rankings.indices,
            &self.scores,
            config.order,
            config.limit,
        );
        &self.rankings
    }
}

/// Sorts `0..scores.len()` into `indices` using precomputed per-contour keys,
/// matching the exact stable `partial_cmp().unwrap_or(Ordering::Equal)` order
/// (with `Descending` reversing the comparison).
fn sort_indices_by_scores(
    indices: &mut Vec<usize>,
    scores: &[f32],
    order: ContourSortOrder,
    limit: Option<usize>,
) {
    indices.clear();
    if indices.capacity() < scores.len() {
        indices.reserve(scores.len());
    }
    indices.extend(0..scores.len());
    match order {
        ContourSortOrder::Ascending => {
            indices.sort_by(|&left, &right| {
                scores[left]
                    .partial_cmp(&scores[right])
                    .unwrap_or(Ordering::Equal)
            });
        }
        ContourSortOrder::Descending => {
            indices.sort_by(|&left, &right| {
                scores[right]
                    .partial_cmp(&scores[left])
                    .unwrap_or(Ordering::Equal)
            });
        }
    }
    if let Some(limit) = limit {
        indices.truncate(limit);
    }
}

fn rank_descending_into<F>(
    contours: &Contours,
    count: usize,
    mut score: F,
    rankings: &mut ContourRankings,
) where
    F: FnMut(&Contour) -> f32,
{
    const INLINE_SCORES: usize = 64;
    let n = contours.items.len();
    if n <= INLINE_SCORES {
        let mut buf = [0.0f32; INLINE_SCORES];
        for (slot, contour) in buf[..n].iter_mut().zip(&contours.items) {
            *slot = score(contour);
        }
        sort_indices_by_scores(
            &mut rankings.indices,
            &buf[..n],
            ContourSortOrder::Descending,
            Some(count),
        );
    } else {
        let mut buf = Vec::with_capacity(n);
        for contour in &contours.items {
            buf.push(score(contour));
        }
        sort_indices_by_scores(
            &mut rankings.indices,
            &buf,
            ContourSortOrder::Descending,
            Some(count),
        );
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
    rank_descending_into(
        contours,
        count,
        |contour| metric_value(metric, contour),
        rankings,
    );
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
    score: F,
    rankings: &mut ContourRankings,
) where
    F: FnMut(&Contour) -> f32,
{
    rank_descending_into(contours, count, score, rankings);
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

    fn uncached_sort_reference(
        values: &[f32],
        order: ContourSortOrder,
        limit: Option<usize>,
    ) -> Vec<usize> {
        let mut indices: Vec<usize> = (0..values.len()).collect();
        indices.sort_by(|left, right| {
            let ordering = values[*left]
                .partial_cmp(&values[*right])
                .unwrap_or(Ordering::Equal);
            match order {
                ContourSortOrder::Ascending => ordering,
                ContourSortOrder::Descending => ordering.reverse(),
            }
        });
        if let Some(limit) = limit {
            indices.truncate(limit);
        }
        indices
    }

    #[test]
    fn cached_rank_matches_uncached_comparator_with_ties_and_nans() {
        let nan = f32::NAN;
        let cases: &[&[f32]] = &[
            &[],
            &[1.0],
            &[2.0, 2.0, 1.0, 2.0],
            &[5.0, nan, 1.0, nan, 5.0, 0.0, -0.0],
            &[nan, nan, nan],
            &[f32::INFINITY, f32::NEG_INFINITY, nan, 3.0, 3.0, -1.0],
        ];
        let mut got = Vec::new();
        for values in cases {
            for order in [ContourSortOrder::Ascending, ContourSortOrder::Descending] {
                for limit in [None, Some(0), Some(2), Some(values.len() + 1)] {
                    sort_indices_by_scores(&mut got, values, order, limit);
                    assert_eq!(
                        got,
                        uncached_sort_reference(values, order, limit),
                        "values={values:?} order={order:?} limit={limit:?}"
                    );
                }
            }
        }
        // Exhaustive 5-element sequences over values with ties and NaN.
        let alphabet = [nan, -1.0, 0.0, 2.0, 2.0];
        for code in 0..alphabet.len().pow(5) {
            let mut c = code;
            let values: Vec<f32> = (0..5)
                .map(|_| {
                    let v = alphabet[c % alphabet.len()];
                    c /= alphabet.len();
                    v
                })
                .collect();
            for order in [ContourSortOrder::Ascending, ContourSortOrder::Descending] {
                sort_indices_by_scores(&mut got, &values, order, None);
                assert_eq!(
                    got,
                    uncached_sort_reference(&values, order, None),
                    "values={values:?} order={order:?}"
                );
            }
        }
    }

    #[test]
    fn ranker_and_select_top_n_evaluate_each_contour_once_across_sizes() {
        let make_contours = |n: usize| Contours {
            items: (0..n)
                .map(|i| {
                    let side = ((i * 7) % 13 + 2) as i32;
                    Contour {
                        points: vec![
                            PointI { x: i as i32, y: 0 },
                            PointI {
                                x: i as i32 + side,
                                y: 0,
                            },
                            PointI {
                                x: i as i32 + side,
                                y: side,
                            },
                            PointI {
                                x: i as i32,
                                y: side,
                            },
                        ],
                    }
                })
                .collect(),
        };
        for n in [0usize, 1, 16, 64, 80] {
            let contours = make_contours(n);
            let scores: Vec<f32> = contours
                .items
                .iter()
                .map(|c| metric_value(LargestContourMetric::Area, c))
                .collect();

            // `select_top_n_by_into` must evaluate `score` once per contour on
            // both the inline (<= 64) and heap (> 64) key-cache paths.
            let mut calls = 0usize;
            let mut out = ContourRankings::default();
            select_top_n_by_into(
                &contours,
                10,
                |c| {
                    calls += 1;
                    metric_value(LargestContourMetric::Area, c)
                },
                &mut out,
            );
            assert_eq!(calls, n, "n={n}");
            assert_eq!(
                out.indices,
                uncached_sort_reference(&scores, ContourSortOrder::Descending, Some(10)),
                "n={n}"
            );

            // `select_top_n_into` and `ContourRanker::apply` match the uncached order.
            let mut top = ContourRankings::default();
            select_top_n_into(&contours, LargestContourMetric::Area, 10, &mut top);
            assert_eq!(top.indices, out.indices, "n={n}");

            let mut ranker = ContourRanker::new(ContourRankConfig {
                metric: LargestContourMetric::Area,
                order: ContourSortOrder::Ascending,
                limit: Some(12),
            });
            let ranked = ranker.apply(&contours);
            assert_eq!(
                ranked.indices,
                uncached_sort_reference(&scores, ContourSortOrder::Ascending, Some(12)),
                "n={n}"
            );
            // Second call reuses the key-cache buffer without reallocation.
            let cap_before = ranker.scores.capacity();
            let _ = ranker.apply(&contours);
            assert_eq!(ranker.scores.capacity(), cap_before, "n={n}");
        }
    }
}
