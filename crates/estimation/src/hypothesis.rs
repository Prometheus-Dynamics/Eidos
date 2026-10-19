//! A small set of competing hypotheses, each with a log-weight: the way an
//! estimator carries several candidate states through an ambiguous moment
//! until the evidence picks one.
//!
//! The set is generic over what a hypothesis holds (a pose, its residuals,
//! its source). The caller re-weights it each step with the likelihood of
//! the new evidence, merges near-duplicates, prunes the weak ones and
//! commits once one hypothesis is clearly ahead:
//!
//! - [`HypothesisSet::normalise`] makes the best log-weight zero and drops
//!   every hypothesis less likely than `1/prune_ratio` of the best, keeping at
//!   most `capacity` of the rest.
//! - [`HypothesisSet::committed`] names the best hypothesis once it is
//!   `commit_ratio` times more likely than the next one.
//!
//! Weights are kept in log space, so a hypothesis far behind costs nothing
//! and nothing overflows.

use alloc::vec::Vec;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// One hypothesis: its payload, its log-weight and where it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct Hypothesis<T> {
    pub value: T,
    /// Log of the (unnormalised) weight.
    pub log_weight: f64,
    /// Where the hypothesis was proposed from (a fixed label, for output).
    pub source: &'static str,
}

/// Up to a fixed number of hypotheses, in the order they were pushed (merging
/// and pruning keep that order).
#[derive(Clone, Debug, PartialEq)]
pub struct HypothesisSet<T> {
    items: Vec<Hypothesis<T>>,
    capacity: usize,
}

impl<T> HypothesisSet<T> {
    /// An empty set that keeps at most `capacity` hypotheses.
    pub fn new(capacity: usize) -> Self {
        Self {
            items: Vec::with_capacity(capacity),
            capacity: capacity.max(1),
        }
    }

    pub fn items(&self) -> &[Hypothesis<T>] {
        &self.items
    }

    pub fn items_mut(&mut self) -> &mut [Hypothesis<T>] {
        &mut self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Adds a hypothesis. Once the set is full the lighter of the new one and
    /// the lightest held one is dropped.
    pub fn push(&mut self, value: T, source: &'static str, log_weight: f64) {
        let next = Hypothesis {
            value,
            log_weight,
            source,
        };
        if self.items.len() < self.capacity {
            self.items.push(next);
            return;
        }
        if let Some(lightest) = (0..self.items.len()).min_by(|&a, &b| {
            self.items[a]
                .log_weight
                .total_cmp(&self.items[b].log_weight)
        }) && self.items[lightest].log_weight < next.log_weight
        {
            self.items[lightest] = next;
        }
    }

    /// Re-weights every hypothesis by `likelihood(value)` (added to its
    /// log-weight) after decaying the old weight by `keep` (`0` forgets the
    /// past, `1` keeps it fully).
    pub fn reweight(&mut self, keep: f64, mut likelihood: impl FnMut(&T) -> f64) {
        for h in &mut self.items {
            h.log_weight = keep * h.log_weight + likelihood(&h.value);
        }
    }

    /// Merges near-duplicates: where `same(a, b)` holds, the lighter of the
    /// two goes. The heavier is kept with its own weight.
    pub fn merge_duplicates(&mut self, same: impl Fn(&T, &T) -> bool) {
        let mut heaviest_first: Vec<usize> = (0..self.items.len()).collect();
        heaviest_first.sort_by(|&a, &b| {
            self.items[b]
                .log_weight
                .total_cmp(&self.items[a].log_weight)
        });
        let mut keep = alloc::vec![false; self.items.len()];
        let mut kept_so_far: Vec<usize> = Vec::new();
        for i in heaviest_first {
            if !kept_so_far
                .iter()
                .any(|&k| same(&self.items[k].value, &self.items[i].value))
            {
                kept_so_far.push(i);
                keep[i] = true;
            }
        }
        let mut flags = keep.into_iter();
        self.items.retain(|_| flags.next().unwrap_or(false));
    }

    /// Makes the best log-weight zero, and prunes: drops every hypothesis
    /// below `-ln(prune_ratio)`, then the lightest while more than `capacity`
    /// are left.
    pub fn normalise(&mut self, prune_ratio: f64) {
        let Some(best) = self.items.iter().map(|h| h.log_weight).reduce(f64::max) else {
            return;
        };
        let floor = -prune_ratio.max(1.0).ln();
        for h in &mut self.items {
            h.log_weight -= best;
        }
        self.items.retain(|h| h.log_weight >= floor);
        while self.items.len() > self.capacity {
            let lightest = (0..self.items.len())
                .min_by(|&a, &b| {
                    self.items[a]
                        .log_weight
                        .total_cmp(&self.items[b].log_weight)
                })
                .unwrap_or(0);
            self.items.remove(lightest);
        }
    }

    /// The index of the heaviest hypothesis (the first of equal weights).
    pub fn best(&self) -> Option<usize> {
        (0..self.items.len()).max_by(|&a, &b| {
            self.items[a]
                .log_weight
                .total_cmp(&self.items[b].log_weight)
                .then(b.cmp(&a))
        })
    }

    /// Normalised weights (summing to one), in the set's order.
    pub fn weights(&self) -> Vec<f64> {
        let total: f64 = self.items.iter().map(|h| h.log_weight.exp()).sum();
        self.items
            .iter()
            .map(|h| h.log_weight.exp() / total)
            .collect()
    }

    /// How many times more likely the best hypothesis is than the next
    /// (infinite with one hypothesis).
    pub fn ratio_to_next(&self) -> f64 {
        let Some(best) = self.best() else {
            return f64::NAN;
        };
        let lead = self.items[best].log_weight;
        let rest_max = self
            .items
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != best)
            .map(|(_, h)| h.log_weight)
            .fold(f64::NEG_INFINITY, f64::max);
        (lead - rest_max).exp()
    }

    /// The index of the best hypothesis if it is at least `commit_ratio`
    /// times more likely than all the others, else `None`.
    pub fn committed(&self, commit_ratio: f64) -> Option<usize> {
        let best = self.best()?;
        (self.ratio_to_next() >= commit_ratio.max(1.0)).then_some(best)
    }

    /// Keeps only the hypothesis at `index`.
    pub fn collapse_to(&mut self, index: usize) {
        if index < self.items.len() {
            let kept = self.items.swap_remove(index);
            self.items.clear();
            self.items.push(kept);
        }
    }
}
