//! The hypothesis set: weights, pruning, merging and the commit rule.

use crate::HypothesisSet;

#[test]
fn a_hypothesis_commits_only_when_twenty_times_likelier_than_the_next() {
    let mut set = HypothesisSet::new(8);
    set.push('a', "tag_a", 0.0);
    set.push('b', "tag_b", (5.0f64).ln());
    set.normalise(50.0);
    // 5x: the best, but not committed.
    assert_eq!(set.items()[set.best().unwrap()].value, 'b');
    assert_eq!(set.committed(20.0), None);
    assert!((set.ratio_to_next() - 5.0).abs() < 1e-9);
    let mut set = HypothesisSet::new(8);
    set.push('a', "tag_a", 0.0);
    set.push('b', "tag_b", (25.0f64).ln());
    set.normalise(50.0);
    assert_eq!(set.committed(20.0), Some(1));
    assert_eq!(set.items()[1].source, "tag_b");
}

#[test]
fn weak_hypotheses_are_pruned_and_the_set_is_capped() {
    let mut set = HypothesisSet::new(3);
    for (i, lw) in [0.0, -1.0, -2.0, -3.0, -10.0].into_iter().enumerate() {
        set.push(i, "prediction", lw);
    }
    // Capacity 3 keeps the three heaviest; a 1/50 floor (-3.9 nats) prunes none
    // of them.
    set.normalise(50.0);
    assert_eq!(set.len(), 3);
    // A tight floor (1/2) drops everything below -ln 2.
    let mut tight = HypothesisSet::new(8);
    tight.push(0, "last", 0.0);
    tight.push(1, "last", -0.5);
    tight.push(2, "last", -2.0);
    tight.normalise(2.0);
    assert_eq!(tight.len(), 2);
    let weights = tight.weights();
    assert!((weights.iter().sum::<f64>() - 1.0).abs() < 1e-12);
}

#[test]
fn near_duplicates_merge_into_the_heavier() {
    let mut set = HypothesisSet::new(8);
    set.push(1.0f64, "tag_a", -1.0);
    set.push(1.001, "prediction", 0.0);
    set.push(4.0, "tag_b", -0.5);
    set.merge_duplicates(|a, b| (a - b).abs() < 0.01);
    assert_eq!(set.len(), 2);
    assert_eq!(set.items()[0].source, "prediction");
    assert_eq!(set.items()[1].source, "tag_b");
}
