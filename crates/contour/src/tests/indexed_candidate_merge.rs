use super::*;

#[test]
fn indexed_candidate_merge_sorts_by_source_index() {
    let a = [(3usize, 'd'), (1, 'b')];
    let b = [(2usize, 'c'), (0, 'a')];
    let sources: [&[(usize, char)]; 2] = [&a, &b];
    let mut scratch = IndexedCandidateMergeCleanScratch::default();
    let mut dst = Vec::new();

    let report = IndexedCandidateMergeCleaner::new(IndexedCandidateMergeCleanConfig {
        mode: IndexedCandidateMergeMode::SortByIndex,
    })
    .merge(
        IndexedCandidateMergeCleanArgs {
            sources: &sources,
            dst: &mut dst,
        },
        &mut scratch,
    );

    assert_eq!(dst, vec!['a', 'b', 'c', 'd']);
    assert_eq!(report.candidates, 4);
    assert_eq!(report.emitted, 4);
}

#[test]
fn indexed_candidate_merge_preserves_unsorted_source_order() {
    let a = [(3usize, 'd'), (1, 'b')];
    let b = [(2usize, 'c'), (0, 'a')];
    let sources: [&[(usize, char)]; 2] = [&a, &b];
    let mut scratch = IndexedCandidateMergeCleanScratch::default();
    let mut dst = Vec::new();

    IndexedCandidateMergeCleaner::new(IndexedCandidateMergeCleanConfig {
        mode: IndexedCandidateMergeMode::AppendUnsorted,
    })
    .merge(
        IndexedCandidateMergeCleanArgs {
            sources: &sources,
            dst: &mut dst,
        },
        &mut scratch,
    );

    assert_eq!(dst, vec!['d', 'b', 'c', 'a']);
}

#[test]
fn indexed_candidate_merge_merges_sorted_sources() {
    let a = [(0usize, 'a'), (3, 'd')];
    let b = [(1usize, 'b'), (2, 'c')];
    let sources: [&[(usize, char)]; 2] = [&a, &b];
    let mut scratch = IndexedCandidateMergeCleanScratch::default();
    let mut dst = Vec::new();

    IndexedCandidateMergeCleaner::new(IndexedCandidateMergeCleanConfig {
        mode: IndexedCandidateMergeMode::MergeSorted,
    })
    .merge(
        IndexedCandidateMergeCleanArgs {
            sources: &sources,
            dst: &mut dst,
        },
        &mut scratch,
    );

    assert_eq!(dst, vec!['a', 'b', 'c', 'd']);
}
