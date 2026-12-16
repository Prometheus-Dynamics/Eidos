use crate::{
    EidosResult, MotionBounds, MotionEnergySummary, MotionRegionExtractor,
    MotionRegionLifecycleConfig, MotionRegionLifecycleReport, MotionRegionLifecycleWorkspace,
    MotionRegionTrack, MotionRegionTracks, MotionRegionWorkspace,
};
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind,
    CvRun, EidosError, FourCc, FrameLeaseCompat as _, MotionMask,
};
use eidos_mask::{Component, Components};

mod runs;

use crate::types::MotionRun;
use crate::validation::validate_motion_dst;

pub fn summarize_motion_energy(mask: &MotionMask) -> EidosResult<MotionEnergySummary> {
    validate_motion_dst(mask)?;
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let total_pixels = width.saturating_mul(height);
    let mut active_pixels = 0usize;
    let mut energy_sum = 0u64;
    let mut weighted_x = 0u64;
    let mut weighted_y = 0u64;
    let mut bounds: Option<MotionBounds> = None;

    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "motion energy row is outside mask data",
        })?;
        let mut row_energy = 0u64;
        for (x, &value) in row.data().iter().enumerate().take(width) {
            if value == 0 {
                continue;
            }
            let energy = u64::from(value);
            active_pixels += 1;
            row_energy += energy;
            weighted_x += x as u64 * energy;
            bounds = Some(match bounds {
                Some(bounds) => MotionBounds {
                    min_x: bounds.min_x.min(x),
                    min_y: bounds.min_y.min(y),
                    max_x: bounds.max_x.max(x),
                    max_y: bounds.max_y.max(y),
                },
                None => MotionBounds {
                    min_x: x,
                    min_y: y,
                    max_x: x,
                    max_y: y,
                },
            });
        }
        energy_sum += row_energy;
        weighted_y += y as u64 * row_energy;
    }

    let active_fraction = if total_pixels == 0 {
        0.0
    } else {
        active_pixels as f32 / total_pixels as f32
    };
    let mean_energy = if total_pixels == 0 {
        0.0
    } else {
        energy_sum as f32 / (total_pixels as f32 * 255.0)
    };
    let centroid = if energy_sum == 0 {
        None
    } else {
        Some((
            (weighted_x as f64 / energy_sum as f64) as f32,
            (weighted_y as f64 / energy_sum as f64) as f32,
        ))
    };

    Ok(MotionEnergySummary {
        width,
        height,
        total_pixels,
        active_pixels,
        energy_sum,
        active_fraction,
        mean_energy,
        centroid,
        bounds,
    })
}

pub fn motion_regions(mask: &MotionMask) -> EidosResult<Components> {
    let mut output = Components::default();
    MotionRegionExtractor::new().apply(mask, &mut output)?;
    Ok(output)
}

impl MotionRegionExtractor {
    pub fn new() -> Self {
        Self {
            workspace: MotionRegionWorkspace::new(),
            metrics: CvMetricsState::new(CvOperationId::MotionRegionTracks),
        }
    }

    pub fn workspace(&self) -> &MotionRegionWorkspace {
        &self.workspace
    }

    /// Replaces `output` with the mask's 4-connected motion regions.
    pub fn apply(&mut self, mask: &MotionMask, output: &mut Components) -> EidosResult<()> {
        let descriptor = mask.as_frame().descriptor();
        let workspace = &mut self.workspace;
        self.metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                motion_regions_into(mask, output, workspace)?;
                let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
                // A generic scalar run scan plus union-find over the runs.
                let run = CvRun::new(CvPathKind::Native, CvBackendKind::Scalar)
                    .with_pixels(pixels, 0)
                    .with_io_bytes(pixels, 0);
                Ok(((), run))
            },
        )
    }
}

impl Default for MotionRegionExtractor {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    MotionRegionExtractor,
    CvOperationId::MotionRegionTracks,
    paths = MOTION_REGION_PATHS
);

const MOTION_REGION_PATHS: &[CvPathDeclaration] = &CvPathDeclaration::native_for(
    CvOperationId::MotionRegionTracks,
    [FourCc::R8, FourCc::GREY],
    1,
    0,
);

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub fn motion_regions_into(
    mask: &MotionMask,
    output: &mut Components,
    workspace: &mut MotionRegionWorkspace,
) -> EidosResult<()> {
    validate_motion_dst(mask)?;
    // The read bracket stays open here, around the scan; the scan holds only
    // the rows' `Copy` view, so the bracket's guard (dropped on every return)
    // is not live in the scan's loops.
    let guard = mask.as_frame().visible_rows(0)?;
    motion_regions_rows(guard.slice(), output, workspace)
}

/// [`motion_regions_into`] over the mask's rows.
#[inline(never)]
#[allow(clippy::unnecessary_lazy_evaluations)]
fn motion_regions_rows(
    rows: eidos_core::RowSlice<'_>,
    output: &mut Components,
    workspace: &mut MotionRegionWorkspace,
) -> EidosResult<()> {
    let width = rows.row_bytes();
    let height = rows.len();
    output.items.clear();
    workspace.clear();
    workspace.parents.push(0);
    let mut next_label = 1usize;
    for y in 0..height {
        let row = rows
            .row(y)
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "motion region row is outside mask data",
            })?;
        workspace.current_row.clear();
        let data = &row.data()[..width];
        runs::for_each_run(data, |start_x, end_x| {
            let label = next_label;
            next_label = next_label.saturating_add(1);
            let run = MotionRun {
                y,
                start_x,
                end_x,
                label,
            };
            workspace.parents.push(label);
            for previous in workspace.prev_row.iter().copied() {
                if motion_runs_touch(run, previous) {
                    union_motion_labels(&mut workspace.parents, run.label, previous.label);
                }
            }
            workspace.current_row.push(run);
            workspace.runs.push(run);
        });
        core::mem::swap(&mut workspace.prev_row, &mut workspace.current_row);
    }

    workspace
        .root_to_component
        .resize(workspace.parents.len(), usize::MAX);
    for run in workspace.runs.iter().copied() {
        let root = find_motion_label(&mut workspace.parents, run.label);
        let component_index = if workspace.root_to_component[root] == usize::MAX {
            let index = output.items.len();
            let label = index.saturating_add(1) as u32;
            output.items.push(Component {
                label,
                area: 0,
                min_x: run.start_x as u32,
                min_y: run.y as u32,
                max_x: run.end_x as u32,
                max_y: run.y as u32,
            });
            workspace.root_to_component[root] = index;
            index
        } else {
            workspace.root_to_component[root]
        };
        let component = output.items.get_mut(component_index).ok_or_else(|| {
            EidosError::InvalidFrameDescriptor {
                reason: "motion region component index is outside component table",
            }
        })?;
        let run_area = run.end_x.saturating_sub(run.start_x).saturating_add(1) as u32;
        component.area = component.area.saturating_add(run_area);
        component.min_x = component.min_x.min(run.start_x as u32);
        component.min_y = component.min_y.min(run.y as u32);
        component.max_x = component.max_x.max(run.end_x as u32);
        component.max_y = component.max_y.max(run.y as u32);
    }
    Ok(())
}

fn motion_runs_touch(current: MotionRun, previous: MotionRun) -> bool {
    current.start_x <= previous.end_x && previous.start_x <= current.end_x
}

fn find_motion_label(parents: &mut [usize], label: usize) -> usize {
    if parents[label] != label {
        parents[label] = find_motion_label(parents, parents[label]);
    }
    parents[label]
}

fn union_motion_labels(parents: &mut [usize], left: usize, right: usize) {
    let left_root = find_motion_label(parents, left);
    let right_root = find_motion_label(parents, right);
    if left_root == right_root {
        return;
    }
    let root = left_root.min(right_root);
    let child = left_root.max(right_root);
    parents[child] = root;
}

pub fn motion_region_lifecycle_defaults() -> MotionRegionLifecycleConfig {
    MotionRegionLifecycleConfig::default()
}

pub fn merge_motion_regions(
    components: &Components,
    config: MotionRegionLifecycleConfig,
) -> Components {
    let mut merged = Components::default();
    merge_motion_regions_into(components, config, &mut merged);
    merged
}

pub fn merge_motion_regions_into(
    components: &Components,
    config: MotionRegionLifecycleConfig,
    output: &mut Components,
) {
    output.items.clear();
    'component: for component in &components.items {
        for target in &mut output.items {
            if component_distance(target, component) <= config.merge_distance {
                target.area = target.area.saturating_add(component.area);
                target.min_x = target.min_x.min(component.min_x);
                target.min_y = target.min_y.min(component.min_y);
                target.max_x = target.max_x.max(component.max_x);
                target.max_y = target.max_y.max(component.max_y);
                continue 'component;
            }
        }
        output.items.push(*component);
    }
}

pub fn update_motion_region_lifecycle(
    tracks: &mut MotionRegionTracks,
    components: &Components,
    config: MotionRegionLifecycleConfig,
    next_id: &mut u32,
) -> MotionRegionLifecycleReport {
    let mut workspace = MotionRegionLifecycleWorkspace::new();
    update_motion_region_lifecycle_with_workspace(
        tracks,
        components,
        config,
        next_id,
        &mut workspace,
    )
}

pub fn update_motion_region_lifecycle_with_workspace(
    tracks: &mut MotionRegionTracks,
    components: &Components,
    config: MotionRegionLifecycleConfig,
    next_id: &mut u32,
    workspace: &mut MotionRegionLifecycleWorkspace,
) -> MotionRegionLifecycleReport {
    let mut report = MotionRegionLifecycleReport::default();
    workspace.used_components.clear();
    workspace
        .used_components
        .resize(components.items.len(), false);
    for track in &mut tracks.items {
        let mut best = None;
        let mut best_distance = u32::MAX;
        for (index, component) in components.items.iter().enumerate() {
            if workspace.used_components[index] {
                continue;
            }
            let distance = bounds_component_distance(track.bounds, component);
            if distance <= config.merge_distance && distance < best_distance {
                best = Some(index);
                best_distance = distance;
            }
        }
        if let Some(index) = best {
            let component = components.items[index];
            workspace.used_components[index] = true;
            track.bounds = component_bounds(&component);
            track.age_frames = track.age_frames.saturating_add(1);
            track.missing_frames = 0;
            track.active = true;
            report.matched += 1;
        } else {
            track.missing_frames = track.missing_frames.saturating_add(1);
            track.active = false;
        }
    }
    let before_retain = tracks.items.len();
    tracks
        .items
        .retain(|track| track.missing_frames <= config.max_missing_frames);
    report.removed = before_retain.saturating_sub(tracks.items.len());

    for (index, component) in components.items.iter().enumerate() {
        if workspace.used_components[index] {
            continue;
        }
        let id = *next_id;
        *next_id = next_id.saturating_add(1);
        tracks.items.push(MotionRegionTrack {
            id,
            bounds: component_bounds(component),
            age_frames: 1,
            missing_frames: 0,
            active: true,
        });
        report.created += 1;
    }
    report
}

fn component_bounds(component: &Component) -> MotionBounds {
    MotionBounds {
        min_x: component.min_x as usize,
        min_y: component.min_y as usize,
        max_x: component.max_x as usize,
        max_y: component.max_y as usize,
    }
}

fn component_distance(left: &Component, right: &Component) -> u32 {
    bounds_distance(component_bounds(left), component_bounds(right))
}

fn bounds_component_distance(left: MotionBounds, right: &Component) -> u32 {
    bounds_distance(left, component_bounds(right))
}

fn bounds_distance(left: MotionBounds, right: MotionBounds) -> u32 {
    let dx = if left.max_x < right.min_x {
        right.min_x - left.max_x
    } else {
        left.min_x.saturating_sub(right.max_x)
    };
    let dy = if left.max_y < right.min_y {
        right.min_y - left.max_y
    } else {
        left.min_y.saturating_sub(right.max_y)
    };
    dx.max(dy) as u32
}
