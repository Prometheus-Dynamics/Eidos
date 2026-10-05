use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::components) enum CompactRunOverlap {
    Zero,
    Single,
    Multi { unions: usize },
}

#[derive(Default)]
pub(in crate::components) struct CclScanTimings {
    pub(in crate::components) overlap_resolve_ns: u128,
    pub(in crate::components) component_stat_update_ns: u128,
}

#[derive(Default)]
pub(in crate::components) struct CclScanCounters {
    pub(in crate::components) previous_index_advance_count: usize,
    pub(in crate::components) overlap_scan_iteration_count: usize,
    pub(in crate::components) root_find_count: usize,
    pub(in crate::components) root_canonical_hit_count: usize,
    pub(in crate::components) root_full_walk_count: usize,
    pub(in crate::components) union_attempt_count: usize,
    pub(in crate::components) parent_rewrite_count: usize,
}

pub(in crate::components) struct CclBandOutput {
    pub(in crate::components) component_offset: u32,
    pub(in crate::components) components: Vec<CclBandComponent>,
    pub(in crate::components) first_boundary_runs: Vec<CclBandBoundaryRun>,
    pub(in crate::components) last_boundary_runs: Vec<CclBandBoundaryRun>,
    pub(in crate::components) diagnostics: ConnectedComponentsDiagnostics,
}

pub(in crate::components) fn finalize_boundary_run_labels(
    runs: &mut Vec<CclBandBoundaryRun>,
    parent_labels: &mut [u16],
    final_labels: &[u32],
) {
    let mut write = 0usize;
    for read in 0..runs.len() {
        let root = find_label_u16(parent_labels, runs[read].local_label as u16) as usize;
        let local_label = final_labels.get(root).copied().unwrap_or(0);
        if local_label == 0 {
            continue;
        }
        runs[read].local_label = local_label;
        runs[write] = runs[read];
        write += 1;
    }
    runs.truncate(write);
}
