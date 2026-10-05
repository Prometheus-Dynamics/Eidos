use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

// These two overlap scanners intentionally stay duplicated. A shared helper and
// forced inlining were both measured slower on the component-prefilter fixture.
pub(in crate::components) fn assign_compact_run_label_with_components(
    connectivity: Connectivity,
    current: &mut CompactComponentRun,
    y: u16,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
    timings: &mut CclScanTimings,
    counters: &mut CclScanCounters,
) -> CompactRunOverlap {
    #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
    let _ = timings;
    let current_start = match connectivity {
        Connectivity::Four => current.start_x,
        Connectivity::Eight => current.start_x.saturating_sub(1),
    };
    let current_end = match connectivity {
        Connectivity::Four => current.end_x,
        Connectivity::Eight => current.end_x.saturating_add(1),
    };

    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    let overlap_start = Instant::now();
    let previous_len = previous_runs.len();
    while *previous_index < previous_len && previous_runs[*previous_index].end_x < current_start {
        *previous_index += 1;
        increment_ccl_counter!(counters.previous_index_advance_count);
    }

    let mut scan = *previous_index;
    let mut first_label = 0u16;
    let mut overlap_count = 0usize;
    while scan < previous_len {
        let previous = previous_runs[scan];
        if previous.start_x > current_end {
            break;
        }
        increment_ccl_counter!(counters.overlap_scan_iteration_count);
        overlap_count = overlap_count.saturating_add(1);
        if first_label == 0 {
            first_label = previous.label;
        }
        scan += 1;
    }
    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    {
        timings.overlap_resolve_ns = timings
            .overlap_resolve_ns
            .saturating_add(overlap_start.elapsed().as_nanos());
    }

    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    let stat_start = Instant::now();
    let overlap = match overlap_count {
        0 => {
            current.label = allocate_compact_component_label(
                current.start_x,
                current.end_x,
                y,
                parent_labels,
                components,
                next_label,
            );
            CompactRunOverlap::Zero
        }
        1 => {
            increment_ccl_counter!(counters.root_find_count);
            let root = find_label_u16_counted(parent_labels, first_label, counters);
            current.label = root;
            merge_compact_run_into_component(current, y, root, components);
            CompactRunOverlap::Single
        }
        _ => {
            increment_ccl_counter!(counters.root_find_count);
            let mut root = find_label_u16_counted(parent_labels, first_label, counters);
            current.label = root;
            merge_compact_run_into_component(current, y, root, components);
            let mut unions = 0usize;
            let mut merge_scan = previous_index.saturating_add(1);
            while merge_scan < previous_len {
                let previous = previous_runs[merge_scan];
                if previous.start_x > current_end {
                    break;
                }
                increment_ccl_counter!(counters.union_attempt_count);
                increment_ccl_counter!(counters.root_find_count);
                let (new_root, rewrote_parent) = union_root_with_components(
                    parent_labels,
                    root,
                    previous.label,
                    components,
                    counters,
                );
                root = new_root;
                if rewrote_parent {
                    increment_ccl_counter!(counters.parent_rewrite_count);
                }
                unions = unions.saturating_add(1);
                merge_scan += 1;
            }
            current.label = root;
            CompactRunOverlap::Multi { unions }
        }
    };
    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    {
        timings.component_stat_update_ns = timings
            .component_stat_update_ns
            .saturating_add(stat_start.elapsed().as_nanos());
    };
    overlap
}

#[inline(always)]
#[cfg(not(any(
    feature = "ccl-run-counters",
    feature = "ccl-root-hit-diagnostics",
    all(feature = "metrics", feature = "ccl-substage-timing")
)))]
pub(in crate::components) fn assign_compact_run_label_four_with_components_fast(
    current: &mut CompactComponentRun,
    y: u16,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
) -> CompactRunOverlap {
    let current_start = current.start_x;
    let current_end = current.end_x;
    let previous_len = previous_runs.len();
    while *previous_index < previous_len
        && compact_run_unchecked(previous_runs, *previous_index).end_x < current_start
    {
        *previous_index += 1;
    }

    let mut scan = *previous_index;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        current.label = allocate_compact_component_label_fast(
            current.start_x,
            current.end_x,
            y,
            parent_labels,
            components,
            next_label,
        );
        return CompactRunOverlap::Zero;
    }

    let first_label = compact_run_unchecked(previous_runs, scan).label;
    let mut root = find_label_u16_fast_canonical(parent_labels, first_label);
    current.label = root;
    merge_compact_run_into_component_fast(current, y, root, components);
    scan += 1;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return CompactRunOverlap::Single;
    }

    let mut unions = 0usize;
    while scan < previous_len {
        let previous = compact_run_unchecked(previous_runs, scan);
        if previous.start_x > current_end {
            break;
        }
        let right_root = find_label_u16_fast_canonical(parent_labels, previous.label);
        let (new_root, _) = union_component_roots_fast(parent_labels, root, right_root, components);
        root = new_root;
        unions = unions.saturating_add(1);
        scan += 1;
    }
    current.label = root;
    CompactRunOverlap::Multi { unions }
}

#[inline(always)]
#[cfg(not(any(
    feature = "ccl-run-counters",
    feature = "ccl-root-hit-diagnostics",
    all(feature = "metrics", feature = "ccl-substage-timing")
)))]
pub(in crate::components) fn assign_compact_run_label_eight_with_components_fast(
    current: &mut CompactComponentRun,
    y: u16,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
) -> CompactRunOverlap {
    let current_start = current.start_x.saturating_sub(1);
    let current_end = current.end_x.saturating_add(1);
    let previous_len = previous_runs.len();
    while *previous_index < previous_len
        && compact_run_unchecked(previous_runs, *previous_index).end_x < current_start
    {
        *previous_index += 1;
    }

    let mut scan = *previous_index;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        current.label = allocate_compact_component_label_fast(
            current.start_x,
            current.end_x,
            y,
            parent_labels,
            components,
            next_label,
        );
        return CompactRunOverlap::Zero;
    }

    let first_label = compact_run_unchecked(previous_runs, scan).label;
    let mut root = find_label_u16_fast_canonical(parent_labels, first_label);
    current.label = root;
    merge_compact_run_into_component_fast(current, y, root, components);
    scan += 1;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return CompactRunOverlap::Single;
    }

    let mut unions = 0usize;
    while scan < previous_len {
        let previous = compact_run_unchecked(previous_runs, scan);
        if previous.start_x > current_end {
            break;
        }
        let right_root = find_label_u16_fast_canonical(parent_labels, previous.label);
        let (new_root, _) = union_component_roots_fast(parent_labels, root, right_root, components);
        root = new_root;
        unions = unions.saturating_add(1);
        scan += 1;
    }
    current.label = root;
    CompactRunOverlap::Multi { unions }
}

#[inline(always)]
#[cfg(not(feature = "ccl-run-counters"))]
pub(in crate::components) fn assign_compact_run_label_eight_fast_no_components(
    current: &mut CompactComponentRun,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    next_label: &mut u32,
) -> CompactRunOverlap {
    let current_start = current.start_x.saturating_sub(1);
    let current_end = current.end_x.saturating_add(1);
    let previous_len = previous_runs.len();
    while *previous_index < previous_len
        && compact_run_unchecked(previous_runs, *previous_index).end_x < current_start
    {
        *previous_index += 1;
    }

    let mut scan = *previous_index;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        let label = *next_label as u16;
        *next_label += 1;
        push_u16_reserved(parent_labels, label);
        current.label = label;
        return CompactRunOverlap::Zero;
    }

    let first_label = compact_run_unchecked(previous_runs, scan).label;
    let mut root = find_label_u16_fast_canonical(parent_labels, first_label);
    current.label = root;
    scan += 1;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return CompactRunOverlap::Single;
    }

    let mut unions = 0usize;
    while scan < previous_len {
        let previous = compact_run_unchecked(previous_runs, scan);
        if previous.start_x > current_end {
            break;
        }
        let right_root = find_label_u16_fast_canonical(parent_labels, previous.label);
        if root != right_root {
            let keep = root.min(right_root);
            let drop = root.max(right_root);
            parent_labels[drop as usize] = keep;
            root = keep;
        }
        unions = unions.saturating_add(1);
        scan += 1;
    }
    current.label = root;
    CompactRunOverlap::Multi { unions }
}

#[cfg(feature = "ccl-run-counters")]
#[inline(always)]
pub(in crate::components) fn assign_compact_run_label_eight_fast_no_components_counted(
    current: &mut CompactComponentRun,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    next_label: &mut u32,
    counters: &mut CclScanCounters,
) -> CompactRunOverlap {
    let current_start = current.start_x.saturating_sub(1);
    let current_end = current.end_x.saturating_add(1);
    let previous_len = previous_runs.len();
    while *previous_index < previous_len
        && compact_run_unchecked(previous_runs, *previous_index).end_x < current_start
    {
        *previous_index += 1;
        counters.previous_index_advance_count += 1;
    }

    let mut scan = *previous_index;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        let label = *next_label as u16;
        *next_label += 1;
        push_u16_reserved(parent_labels, label);
        current.label = label;
        return CompactRunOverlap::Zero;
    }

    counters.overlap_scan_iteration_count += 1;
    counters.root_find_count += 1;
    let first_label = compact_run_unchecked(previous_runs, scan).label;
    let mut root = find_label_u16_counted(parent_labels, first_label, counters);
    current.label = root;
    scan += 1;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return CompactRunOverlap::Single;
    }

    let mut unions = 0usize;
    while scan < previous_len {
        let previous = compact_run_unchecked(previous_runs, scan);
        if previous.start_x > current_end {
            break;
        }
        counters.overlap_scan_iteration_count += 1;
        counters.root_find_count += 1;
        counters.union_attempt_count += 1;
        let right_root = find_label_u16_counted(parent_labels, previous.label, counters);
        if root != right_root {
            let keep = root.min(right_root);
            let drop = root.max(right_root);
            parent_labels[drop as usize] = keep;
            counters.parent_rewrite_count += 1;
            root = keep;
        }
        unions += 1;
        scan += 1;
    }
    current.label = root;
    CompactRunOverlap::Multi { unions }
}

#[inline(always)]
pub(in crate::components) fn assign_compact_run_label_eight_fast_with_root_areas(
    current: &mut CompactComponentRun,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    root_areas: &mut Vec<usize>,
    next_label: &mut u32,
) -> CompactRunOverlap {
    let current_start = current.start_x.saturating_sub(1);
    let current_end = current.end_x.saturating_add(1);
    let previous_len = previous_runs.len();
    while *previous_index < previous_len
        && compact_run_unchecked(previous_runs, *previous_index).end_x < current_start
    {
        *previous_index += 1;
    }

    let mut scan = *previous_index;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        let label = *next_label as u16;
        *next_label += 1;
        push_u16_reserved(parent_labels, label);
        root_areas.push(0);
        current.label = label;
        return CompactRunOverlap::Zero;
    }

    let first_label = compact_run_unchecked(previous_runs, scan).label;
    let mut root = find_label_u16_fast_canonical(parent_labels, first_label);
    current.label = root;
    scan += 1;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return CompactRunOverlap::Single;
    }

    let mut unions = 0usize;
    while scan < previous_len {
        let previous = compact_run_unchecked(previous_runs, scan);
        if previous.start_x > current_end {
            break;
        }
        let right_root = find_label_u16_fast_canonical(parent_labels, previous.label);
        if root != right_root {
            let keep = root.min(right_root);
            let drop = root.max(right_root);
            parent_labels[drop as usize] = keep;
            let dropped_area = core::mem::take(&mut root_areas[drop as usize - 1]);
            root_areas[keep as usize - 1] =
                root_areas[keep as usize - 1].saturating_add(dropped_area);
            root = keep;
        }
        unions = unions.saturating_add(1);
        scan += 1;
    }
    current.label = root;
    CompactRunOverlap::Multi { unions }
}

#[inline(always)]
pub(in crate::components) fn assign_compact_run_label_four_with_components_fast_no_count(
    current: &mut CompactComponentRun,
    y: u16,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
) {
    let current_start = current.start_x;
    let current_end = current.end_x;
    let previous_len = previous_runs.len();
    while *previous_index < previous_len
        && compact_run_unchecked(previous_runs, *previous_index).end_x < current_start
    {
        *previous_index += 1;
    }

    let mut scan = *previous_index;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        current.label = allocate_compact_component_label_fast(
            current.start_x,
            current.end_x,
            y,
            parent_labels,
            components,
            next_label,
        );
        return;
    }

    let first_label = compact_run_unchecked(previous_runs, scan).label;
    let mut root = find_label_u16_fast_canonical(parent_labels, first_label);
    current.label = root;
    merge_compact_run_into_component_fast(current, y, root, components);
    scan += 1;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return;
    }

    while scan < previous_len {
        let previous = compact_run_unchecked(previous_runs, scan);
        if previous.start_x > current_end {
            break;
        }
        let right_root = find_label_u16_fast_canonical(parent_labels, previous.label);
        let (new_root, _) = union_component_roots_fast(parent_labels, root, right_root, components);
        root = new_root;
        scan += 1;
    }
    current.label = root;
}

#[inline(always)]
#[cfg(not(any(
    feature = "ccl-run-counters",
    feature = "ccl-root-hit-diagnostics",
    all(feature = "metrics", feature = "ccl-substage-timing")
)))]
pub(in crate::components) fn assign_compact_run_bounds_four_with_components_fast_no_count(
    current_start: u16,
    current_end: u16,
    y: u16,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
) -> u16 {
    let previous_len = previous_runs.len();
    while *previous_index < previous_len
        && compact_run_unchecked(previous_runs, *previous_index).end_x < current_start
    {
        *previous_index += 1;
    }

    let mut scan = *previous_index;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return allocate_compact_component_label_fast(
            current_start,
            current_end,
            y,
            parent_labels,
            components,
            next_label,
        );
    }

    let first_label = compact_run_unchecked(previous_runs, scan).label;
    let mut root = find_label_u16_fast_canonical(parent_labels, first_label);
    merge_compact_bounds_into_component_fast(current_start, current_end, y, root, components);
    scan += 1;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return root;
    }

    while scan < previous_len {
        let previous = compact_run_unchecked(previous_runs, scan);
        if previous.start_x > current_end {
            break;
        }
        let right_root = find_label_u16_fast_canonical(parent_labels, previous.label);
        let (new_root, _) = union_component_roots_fast(parent_labels, root, right_root, components);
        root = new_root;
        scan += 1;
    }
    root
}

#[allow(unsafe_code)]
#[inline(always)]
pub(in crate::components) fn compact_run_unchecked(
    runs: &[CompactComponentRun],
    index: usize,
) -> CompactComponentRun {
    debug_assert!(index < runs.len());
    // SAFETY: all call sites guard the index against the cached slice length
    // immediately before loading, and CompactComponentRun is Copy.
    unsafe { *runs.get_unchecked(index) }
}

#[allow(unsafe_code)]
#[inline(always)]
pub(in crate::components) fn push_compact_component_run_reserved(
    runs: &mut Vec<CompactComponentRun>,
    run: CompactComponentRun,
) {
    if runs.len() < runs.capacity() {
        unsafe {
            let len = runs.len();
            runs.as_mut_ptr().add(len).write(run);
            runs.set_len(len + 1);
        }
    } else {
        runs.push(run);
    }
}

#[allow(unsafe_code)]
#[inline(always)]
pub(in crate::components) fn push_compact_component_run_unchecked(
    runs: &mut Vec<CompactComponentRun>,
    run: CompactComponentRun,
) {
    debug_assert!(runs.len() < runs.capacity());
    unsafe {
        let len = runs.len();
        runs.as_mut_ptr().add(len).write(run);
        runs.set_len(len + 1);
    }
}

#[allow(unsafe_code)]
#[inline(always)]
pub(in crate::components) fn find_label_u16_fast_canonical(parents: &mut [u16], label: u16) -> u16 {
    debug_assert!((label as usize) < parents.len());
    // SAFETY: label is allocated by this CCL instance. The common case is a
    // canonical root, so avoid the full path-compression routine when possible.
    unsafe {
        let parent = *parents.get_unchecked(label as usize);
        if parent == label {
            label
        } else {
            find_label_u16_from_parent(parents, label, parent)
        }
    }
}

#[inline(always)]
pub(in crate::components) fn assign_compact_run_label_four_with_components(
    current: &mut CompactComponentRun,
    y: u16,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
    timings: &mut CclScanTimings,
    counters: &mut CclScanCounters,
) -> CompactRunOverlap {
    #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
    let _ = timings;
    let current_start = current.start_x;
    let current_end = current.end_x;

    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    let overlap_start = Instant::now();
    let previous_len = previous_runs.len();
    while *previous_index < previous_len && previous_runs[*previous_index].end_x < current_start {
        *previous_index += 1;
        increment_ccl_counter!(counters.previous_index_advance_count);
    }

    let mut scan = *previous_index;
    let mut first_label = 0u16;
    let mut overlap_count = 0usize;
    while scan < previous_len {
        let previous = previous_runs[scan];
        if previous.start_x > current_end {
            break;
        }
        increment_ccl_counter!(counters.overlap_scan_iteration_count);
        overlap_count = overlap_count.saturating_add(1);
        if first_label == 0 {
            first_label = previous.label;
        }
        scan += 1;
    }
    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    {
        timings.overlap_resolve_ns = timings
            .overlap_resolve_ns
            .saturating_add(overlap_start.elapsed().as_nanos());
    }

    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    let stat_start = Instant::now();
    let overlap = match overlap_count {
        0 => {
            current.label = allocate_compact_component_label(
                current.start_x,
                current.end_x,
                y,
                parent_labels,
                components,
                next_label,
            );
            CompactRunOverlap::Zero
        }
        1 => {
            increment_ccl_counter!(counters.root_find_count);
            let root = find_label_u16_counted(parent_labels, first_label, counters);
            current.label = root;
            merge_compact_run_into_component(current, y, root, components);
            CompactRunOverlap::Single
        }
        _ => {
            increment_ccl_counter!(counters.root_find_count);
            let mut root = find_label_u16_counted(parent_labels, first_label, counters);
            current.label = root;
            merge_compact_run_into_component(current, y, root, components);
            let mut merge_scan = previous_index.saturating_add(1);
            let mut unions = 0usize;
            while merge_scan < previous_len {
                let previous = previous_runs[merge_scan];
                if previous.start_x > current_end {
                    break;
                }
                increment_ccl_counter!(counters.union_attempt_count);
                let (new_root, rewrote_parent) = union_root_with_components(
                    parent_labels,
                    root,
                    previous.label,
                    components,
                    counters,
                );
                root = new_root;
                if rewrote_parent {
                    increment_ccl_counter!(counters.parent_rewrite_count);
                }
                unions = unions.saturating_add(1);
                merge_scan += 1;
            }
            current.label = root;
            CompactRunOverlap::Multi { unions }
        }
    };
    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    {
        timings.component_stat_update_ns = timings
            .component_stat_update_ns
            .saturating_add(stat_start.elapsed().as_nanos());
    }
    overlap
}

#[inline(always)]
pub(in crate::components) fn allocate_compact_component_label(
    start_x: u16,
    end_x: u16,
    y: u16,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
) -> u16 {
    let label = *next_label as u16;
    *next_label = (*next_label).saturating_add(1);
    parent_labels.push(label);
    components.push(ProvisionalComponent {
        area: (end_x as u32)
            .saturating_sub(start_x as u32)
            .saturating_add(1),
        min_x: start_x,
        min_y: y,
        max_x: end_x,
        max_y: y,
    });
    label
}

#[inline(always)]
pub(in crate::components) fn allocate_compact_component_label_fast(
    start_x: u16,
    end_x: u16,
    y: u16,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
) -> u16 {
    let label = *next_label as u16;
    *next_label += 1;
    push_u16_reserved(parent_labels, label);
    push_provisional_component_reserved(
        components,
        ProvisionalComponent {
            area: u32::from(end_x) - u32::from(start_x) + 1,
            min_x: start_x,
            min_y: y,
            max_x: end_x,
            max_y: y,
        },
    );
    label
}

#[allow(unsafe_code)]
#[inline(always)]
pub(in crate::components) fn push_u16_reserved(values: &mut Vec<u16>, value: u16) {
    if values.len() < values.capacity() {
        unsafe {
            let len = values.len();
            values.as_mut_ptr().add(len).write(value);
            values.set_len(len + 1);
        }
    } else {
        values.push(value);
    }
}

#[allow(unsafe_code)]
#[inline(always)]
pub(in crate::components) fn push_provisional_component_reserved(
    values: &mut Vec<ProvisionalComponent>,
    value: ProvisionalComponent,
) {
    if values.len() < values.capacity() {
        unsafe {
            let len = values.len();
            values.as_mut_ptr().add(len).write(value);
            values.set_len(len + 1);
        }
    } else {
        values.push(value);
    }
}

#[allow(unsafe_code)]
#[inline(always)]
pub(in crate::components) fn merge_compact_run_into_component(
    run: &CompactComponentRun,
    y: u16,
    label: u16,
    components: &mut [ProvisionalComponent],
) {
    debug_assert!((label as usize) < components.len());
    // SAFETY: label is allocated by this CCL instance and remains within the
    // provisional component table for the whole pass.
    unsafe {
        let component = components.get_unchecked_mut(label as usize);
        component.area = component.area.saturating_add(
            (run.end_x as u32)
                .saturating_sub(run.start_x as u32)
                .saturating_add(1),
        );
        component.min_x = component.min_x.min(run.start_x);
        component.max_x = component.max_x.max(run.end_x);
        component.max_y = y;
    }
}

#[allow(unsafe_code)]
#[inline(always)]
pub(in crate::components) fn merge_compact_run_into_component_fast(
    run: &CompactComponentRun,
    y: u16,
    label: u16,
    components: &mut [ProvisionalComponent],
) {
    debug_assert!((label as usize) < components.len());
    debug_assert!(run.end_x >= run.start_x);
    unsafe {
        let component = components.get_unchecked_mut(label as usize);
        component.area += u32::from(run.end_x) - u32::from(run.start_x) + 1;
        component.min_x = component.min_x.min(run.start_x);
        component.max_x = component.max_x.max(run.end_x);
        component.max_y = y;
    }
}

#[allow(unsafe_code)]
#[inline(always)]
#[cfg(not(any(
    feature = "ccl-run-counters",
    feature = "ccl-root-hit-diagnostics",
    all(feature = "metrics", feature = "ccl-substage-timing")
)))]
pub(in crate::components) fn merge_compact_bounds_into_component_fast(
    start_x: u16,
    end_x: u16,
    y: u16,
    label: u16,
    components: &mut [ProvisionalComponent],
) {
    debug_assert!((label as usize) < components.len());
    debug_assert!(end_x >= start_x);
    unsafe {
        let component = components.get_unchecked_mut(label as usize);
        component.area += u32::from(end_x) - u32::from(start_x) + 1;
        component.min_x = component.min_x.min(start_x);
        component.max_x = component.max_x.max(end_x);
        component.max_y = y;
    }
}
