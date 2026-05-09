use crate::{
    EidosResult, MotionBounds, MotionEnergySummary, MotionRegionLifecycleConfig,
    MotionRegionLifecycleReport, MotionRegionTrack, MotionRegionTracks,
};
use eidos_core::{EidosError, MotionMask};
use eidos_mask::{Component, Components};

use crate::validation::validate_motion_dst;

pub fn summarize_motion_energy(mask: &MotionMask) -> EidosResult<MotionEnergySummary> {
    validate_motion_dst(mask)?;
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let total_pixels = width.saturating_mul(height);
    let mut active_pixels = 0usize;
    let mut energy_sum = 0u64;
    let mut weighted_x = 0f64;
    let mut weighted_y = 0f64;
    let mut bounds: Option<MotionBounds> = None;

    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "motion energy row is outside mask data",
        })?;
        for (x, &value) in row.data().iter().enumerate().take(width) {
            if value == 0 {
                continue;
            }
            let energy = u64::from(value);
            active_pixels += 1;
            energy_sum += energy;
            weighted_x += x as f64 * energy as f64;
            weighted_y += y as f64 * energy as f64;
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
            (weighted_x / energy_sum as f64) as f32,
            (weighted_y / energy_sum as f64) as f32,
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
    validate_motion_dst(mask)?;
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let mut labels = vec![0u32; width.saturating_mul(height)];
    let mut queue = Vec::new();
    let mut items = Vec::new();
    let mut next_label = 1u32;
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "motion region row is outside mask data",
        })?;
        for x in 0..width {
            let index = y * width + x;
            if row.data()[x] == 0 || labels[index] != 0 {
                continue;
            }
            let component = flood_motion_component(
                rows,
                width,
                height,
                x,
                y,
                next_label,
                &mut labels,
                &mut queue,
            )?;
            items.push(component);
            next_label = next_label.saturating_add(1);
        }
    }
    Ok(Components { items })
}

pub fn motion_region_lifecycle_defaults() -> MotionRegionLifecycleConfig {
    MotionRegionLifecycleConfig::default()
}

pub fn merge_motion_regions(
    components: &Components,
    config: MotionRegionLifecycleConfig,
) -> Components {
    let mut merged = Vec::<Component>::new();
    'component: for component in &components.items {
        for target in &mut merged {
            if component_distance(target, component) <= config.merge_distance {
                target.area = target.area.saturating_add(component.area);
                target.min_x = target.min_x.min(component.min_x);
                target.min_y = target.min_y.min(component.min_y);
                target.max_x = target.max_x.max(component.max_x);
                target.max_y = target.max_y.max(component.max_y);
                continue 'component;
            }
        }
        merged.push(*component);
    }
    Components { items: merged }
}

pub fn update_motion_region_lifecycle(
    tracks: &mut MotionRegionTracks,
    components: &Components,
    config: MotionRegionLifecycleConfig,
    next_id: &mut u32,
) -> MotionRegionLifecycleReport {
    let mut report = MotionRegionLifecycleReport::default();
    let mut used = vec![false; components.items.len()];
    for track in &mut tracks.items {
        let mut best = None;
        let mut best_distance = u32::MAX;
        for (index, component) in components.items.iter().enumerate() {
            if used[index] {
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
            used[index] = true;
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
        if used[index] {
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

fn flood_motion_component(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    start_x: usize,
    start_y: usize,
    label: u32,
    labels: &mut [u32],
    queue: &mut Vec<usize>,
) -> EidosResult<Component> {
    queue.clear();
    let start = start_y * width + start_x;
    labels[start] = label;
    queue.push(start);
    let mut head = 0usize;
    let mut area = 0u32;
    let mut min_x = start_x as u32;
    let mut min_y = start_y as u32;
    let mut max_x = start_x as u32;
    let mut max_y = start_y as u32;
    while head < queue.len() {
        let index = queue[head];
        head += 1;
        let x = index % width;
        let y = index / width;
        area = area.saturating_add(1);
        min_x = min_x.min(x as u32);
        min_y = min_y.min(y as u32);
        max_x = max_x.max(x as u32);
        max_y = max_y.max(y as u32);
        for (nx, ny) in neighbors4(width, height, x, y) {
            let next = ny * width + nx;
            if labels[next] != 0 || !motion_on(rows, nx, ny)? {
                continue;
            }
            labels[next] = label;
            queue.push(next);
        }
    }
    Ok(Component {
        label,
        area,
        min_x,
        min_y,
        max_x,
        max_y,
    })
}

fn motion_on(rows: eidos_core::VisibleRows<'_>, x: usize, y: usize) -> EidosResult<bool> {
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "motion region row is outside mask data",
    })?;
    Ok(row.data().get(x).copied().unwrap_or(0) != 0)
}

fn neighbors4(
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> impl Iterator<Item = (usize, usize)> {
    [
        (x.checked_sub(1), Some(y)),
        ((x + 1 < width).then_some(x + 1), Some(y)),
        (Some(x), y.checked_sub(1)),
        (Some(x), (y + 1 < height).then_some(y + 1)),
    ]
    .into_iter()
    .filter_map(|(x, y)| Some((x?, y?)))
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
    } else if right.max_x < left.min_x {
        left.min_x - right.max_x
    } else {
        0
    };
    let dy = if left.max_y < right.min_y {
        right.min_y - left.max_y
    } else if right.max_y < left.min_y {
        left.min_y - right.max_y
    } else {
        0
    };
    dx.max(dy) as u32
}
