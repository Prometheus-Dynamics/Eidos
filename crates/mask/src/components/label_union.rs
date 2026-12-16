use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(in crate::components) fn union_touching_previous_runs(
    connectivity: Connectivity,
    current: ComponentRun,
    previous_runs: &[ComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut [u32],
) {
    let current_start = match connectivity {
        Connectivity::Four => current.start_x,
        Connectivity::Eight => current.start_x.saturating_sub(1),
    };
    let current_end = match connectivity {
        Connectivity::Four => current.end_x,
        Connectivity::Eight => current.end_x.saturating_add(1),
    };

    while previous_runs
        .get(*previous_index)
        .is_some_and(|previous| previous.end_x < current_start)
    {
        *previous_index += 1;
    }

    let mut scan = *previous_index;
    while let Some(previous) = previous_runs.get(scan).copied() {
        if previous.start_x > current_end {
            break;
        }
        union_labels(parent_labels, current.label, previous.label);
        scan += 1;
    }
}

pub(in crate::components) fn block_decision_tree_label(
    connectivity: Connectivity,
    parents: &mut Vec<u32>,
    labels: &[u32],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    block_y: usize,
    block_dy: usize,
    next_label: &mut u32,
) -> u32 {
    let mut label = 0u32;
    if x > 0 {
        merge_neighbor_label(&mut label, parents, labels[y * width + x - 1]);
    }
    if y > 0 {
        if connectivity == Connectivity::Eight && x > 0 {
            merge_neighbor_label(&mut label, parents, labels[(y - 1) * width + x - 1]);
        }
        merge_neighbor_label(&mut label, parents, labels[(y - 1) * width + x]);
        if connectivity == Connectivity::Eight && x + 1 < width {
            merge_neighbor_label(&mut label, parents, labels[(y - 1) * width + x + 1]);
        }
    }
    if connectivity == Connectivity::Eight && block_dy == 0 && block_y + 1 < height && x > 0 {
        merge_neighbor_label(&mut label, parents, labels[(y + 1) * width + x - 1]);
    }
    if label != 0 {
        return find_label(parents, label);
    }

    let new_label = *next_label;
    *next_label = (*next_label).saturating_add(1);
    parents.push(new_label);
    new_label
}

pub(in crate::components) fn merge_neighbor_label(
    label: &mut u32,
    parents: &mut [u32],
    neighbor: u32,
) {
    if neighbor == 0 {
        return;
    }
    if *label == 0 {
        *label = find_label(parents, neighbor);
    } else {
        union_labels(parents, *label, neighbor);
        *label = find_label(parents, *label);
    }
}

#[inline(always)]
pub(in crate::components) fn union_root_with_components(
    parents: &mut [u16],
    left_root: u16,
    right: u16,
    components: &mut [ProvisionalComponent],
    counters: &mut CclScanCounters,
) -> (u16, bool) {
    let right_root = find_label_u16_counted(parents, right, counters);
    union_component_roots(parents, left_root, right_root, components)
}

#[allow(unsafe_code)]
pub(in crate::components) fn union_component_roots(
    parents: &mut [u16],
    left_root: u16,
    right_root: u16,
    components: &mut [ProvisionalComponent],
) -> (u16, bool) {
    if left_root == right_root {
        return (left_root, false);
    }
    let root = left_root.min(right_root);
    let child = left_root.max(right_root);
    debug_assert!((root as usize) < parents.len());
    debug_assert!((child as usize) < parents.len());
    debug_assert!((root as usize) < components.len());
    debug_assert!((child as usize) < components.len());
    // SAFETY: roots are labels allocated by this CCL instance and are checked in
    // debug builds. root != child due the early return above, so the mutable
    // component access does not alias.
    unsafe {
        *parents.get_unchecked_mut(child as usize) = root;
        let child_component = *components.get_unchecked(child as usize);
        let root_component = components.get_unchecked_mut(root as usize);
        root_component.area = root_component.area.saturating_add(child_component.area);
        root_component.min_x = root_component.min_x.min(child_component.min_x);
        root_component.min_y = root_component.min_y.min(child_component.min_y);
        root_component.max_x = root_component.max_x.max(child_component.max_x);
        root_component.max_y = root_component.max_y.max(child_component.max_y);
        components.get_unchecked_mut(child as usize).area = 0;
    }
    (root, true)
}

#[allow(unsafe_code)]
#[inline(always)]
pub(in crate::components) fn union_component_roots_fast(
    parents: &mut [u16],
    left_root: u16,
    right_root: u16,
    components: &mut [ProvisionalComponent],
) -> (u16, bool) {
    if left_root == right_root {
        return (left_root, false);
    }
    let root = left_root.min(right_root);
    let child = left_root.max(right_root);
    debug_assert!((root as usize) < parents.len());
    debug_assert!((child as usize) < parents.len());
    debug_assert!((root as usize) < components.len());
    debug_assert!((child as usize) < components.len());
    unsafe {
        *parents.get_unchecked_mut(child as usize) = root;
        let child_component = *components.get_unchecked(child as usize);
        let root_component = components.get_unchecked_mut(root as usize);
        root_component.area += child_component.area;
        root_component.min_x = root_component.min_x.min(child_component.min_x);
        root_component.min_y = root_component.min_y.min(child_component.min_y);
        root_component.max_x = root_component.max_x.max(child_component.max_x);
        root_component.max_y = root_component.max_y.max(child_component.max_y);
        components.get_unchecked_mut(child as usize).area = 0;
    }
    (root, true)
}

#[allow(unsafe_code)]
pub(in crate::components) fn find_label_u16(parents: &mut [u16], label: u16) -> u16 {
    debug_assert!((label as usize) < parents.len());
    // SAFETY: labels are allocated by this CCL instance and parent links always
    // point at allocated labels. Debug assertions catch invariant violations.
    unsafe {
        let parent_ptr = parents.as_mut_ptr();
        let parent_len = parents.len();
        let mut root = label as usize;
        while *parent_ptr.add(root) as usize != root {
            root = *parent_ptr.add(root) as usize;
            debug_assert!(root < parent_len);
        }
        let root_label = root as u16;
        let mut current = label as usize;
        while *parent_ptr.add(current) as usize != current {
            let next = *parent_ptr.add(current) as usize;
            debug_assert!(next < parent_len);
            *parent_ptr.add(current) = root_label;
            current = next;
        }
        root_label
    }
}

#[inline(always)]
pub(in crate::components) fn find_label_u16_counted(
    parents: &mut [u16],
    label: u16,
    counters: &mut CclScanCounters,
) -> u16 {
    #[cfg(not(feature = "ccl-root-hit-diagnostics"))]
    let _ = &mut *counters;
    let parent = parents[label as usize];
    if parent == label {
        record_root_canonical_hit(counters);
        label
    } else {
        record_root_full_walk(counters);
        find_label_u16_from_parent(parents, label, parent)
    }
}

#[inline(always)]
pub(in crate::components) fn record_root_canonical_hit(counters: &mut CclScanCounters) {
    #[cfg(feature = "ccl-root-hit-diagnostics")]
    {
        counters.root_canonical_hit_count = counters.root_canonical_hit_count.saturating_add(1);
    }
    #[cfg(not(feature = "ccl-root-hit-diagnostics"))]
    let _ = counters;
}

#[inline(always)]
pub(in crate::components) fn record_root_full_walk(counters: &mut CclScanCounters) {
    #[cfg(feature = "ccl-root-hit-diagnostics")]
    {
        counters.root_full_walk_count = counters.root_full_walk_count.saturating_add(1);
    }
    #[cfg(not(feature = "ccl-root-hit-diagnostics"))]
    let _ = counters;
}

#[inline(always)]
pub(in crate::components) fn find_label_u16_from_parent(
    parents: &mut [u16],
    label: u16,
    parent: u16,
) -> u16 {
    let mut root = parent;
    while parents[root as usize] != root {
        root = parents[root as usize];
    }
    parents[label as usize] = root;
    let mut current = parent;
    while parents[current as usize] != current {
        let next = parents[current as usize];
        parents[current as usize] = root;
        current = next;
    }
    root
}

/// The root of `label`, with every label on the way to it linked to it.
#[inline]
pub(in crate::components) fn find_label(parents: &mut [u32], label: u32) -> u32 {
    // Nearly every label is a root or links straight to one.
    let parent = parents[label as usize];
    if parents[parent as usize] == parent {
        return parent;
    }
    find_label_far(parents, label)
}

#[inline(never)]
fn find_label_far(parents: &mut [u32], label: u32) -> u32 {
    let mut root = label;
    while parents[root as usize] != root {
        root = parents[root as usize];
    }
    let mut current = label;
    while parents[current as usize] != current {
        current = core::mem::replace(&mut parents[current as usize], root);
    }
    root
}

pub(in crate::components) fn union_labels(parents: &mut [u32], left: u32, right: u32) {
    let left_root = find_label(parents, left);
    let right_root = find_label(parents, right);
    if left_root == right_root {
        return;
    }
    let root = left_root.min(right_root);
    let child = left_root.max(right_root);
    parents[child as usize] = root;
}
