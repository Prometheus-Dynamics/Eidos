#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexedCandidateMergeMode {
    AppendUnsorted,
    SortByIndex,
    MergeSorted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexedCandidateMergeCleanConfig {
    pub mode: IndexedCandidateMergeMode,
}

impl Default for IndexedCandidateMergeCleanConfig {
    fn default() -> Self {
        Self {
            mode: IndexedCandidateMergeMode::SortByIndex,
        }
    }
}

pub struct IndexedCandidateMergeCleanArgs<'a, T> {
    pub sources: &'a [&'a [(usize, T)]],
    pub dst: &'a mut Vec<T>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexedCandidateMergeCleanReport {
    pub sources: usize,
    pub candidates: usize,
    pub emitted: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexedCandidateMergeCleanScratch<T> {
    indexed: Vec<(usize, T)>,
    positions: Vec<usize>,
}

impl<T> Default for IndexedCandidateMergeCleanScratch<T> {
    fn default() -> Self {
        Self {
            indexed: Vec::new(),
            positions: Vec::new(),
        }
    }
}

pub struct IndexedCandidateMergeCleaner {
    config: IndexedCandidateMergeCleanConfig,
}

impl IndexedCandidateMergeCleaner {
    pub fn new(config: IndexedCandidateMergeCleanConfig) -> Self {
        Self { config }
    }

    pub fn merge<T: Copy>(
        &self,
        args: IndexedCandidateMergeCleanArgs<'_, T>,
        scratch: &mut IndexedCandidateMergeCleanScratch<T>,
    ) -> IndexedCandidateMergeCleanReport {
        let candidates = args
            .sources
            .iter()
            .map(|source| source.len())
            .sum::<usize>();
        let start_len = args.dst.len();
        match self.config.mode {
            IndexedCandidateMergeMode::AppendUnsorted => {
                args.dst.reserve(candidates);
                for source in args.sources {
                    args.dst
                        .extend(source.iter().map(|(_, candidate)| *candidate));
                }
            }
            IndexedCandidateMergeMode::SortByIndex => {
                scratch.indexed.clear();
                scratch.indexed.reserve(candidates);
                for source in args.sources {
                    scratch.indexed.extend(source.iter().copied());
                }
                scratch.indexed.sort_by_key(|entry| entry.0);
                args.dst
                    .extend(scratch.indexed.iter().map(|(_, candidate)| *candidate));
            }
            IndexedCandidateMergeMode::MergeSorted => {
                scratch.positions.clear();
                scratch.positions.resize(args.sources.len(), 0);
                loop {
                    let mut best_source = usize::MAX;
                    let mut best_index = usize::MAX;
                    for (source_index, source) in args.sources.iter().enumerate() {
                        let position = scratch.positions[source_index];
                        let Some((candidate_index, _)) = source.get(position).copied() else {
                            continue;
                        };
                        if candidate_index < best_index {
                            best_index = candidate_index;
                            best_source = source_index;
                        }
                    }
                    if best_source == usize::MAX {
                        break;
                    }
                    let position = scratch.positions[best_source];
                    args.dst.push(args.sources[best_source][position].1);
                    scratch.positions[best_source] = position + 1;
                }
            }
        }
        IndexedCandidateMergeCleanReport {
            sources: args.sources.len(),
            candidates,
            emitted: args.dst.len().saturating_sub(start_len),
        }
    }
}

impl Default for IndexedCandidateMergeCleaner {
    fn default() -> Self {
        Self::new(IndexedCandidateMergeCleanConfig::default())
    }
}
