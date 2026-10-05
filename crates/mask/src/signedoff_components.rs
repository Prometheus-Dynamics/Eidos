#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EidosError, EidosResult};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SignedOffComponentStats {
    pub(crate) left: u32,
    pub(crate) top: u32,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) area: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SignedOffComponentsScratch {
    pub(crate) labels: Vec<u32>,
    pub(crate) stats: Vec<SignedOffComponentStats>,
    stack: Vec<usize>,
}

pub(crate) fn connected_components_8(
    mask: &[u8],
    width: usize,
    height: usize,
    scratch: &mut SignedOffComponentsScratch,
) -> EidosResult<usize> {
    let pixels = validate_mask(mask, width, height, "signed-off component source")?;
    scratch.labels.clear();
    scratch.labels.resize(pixels, 0);
    scratch.stats.clear();
    scratch.stack.clear();

    let mut background = ComponentAccumulator::new(width, height);
    for index in 0..pixels {
        if mask[index] == 0 {
            background.update(index % width, index / width);
        }
    }
    scratch.stats.push(background.into_stats()?);

    for start in 0..pixels {
        if mask[start] == 0 || scratch.labels[start] != 0 {
            continue;
        }
        let label =
            u32::try_from(scratch.stats.len()).map_err(|_| EidosError::InvalidFrameDescriptor {
                reason: "signed-off component label count exceeds u32 capacity",
            })?;
        let stats = collect_component_8(start, label, width, height, mask, scratch)?;
        scratch.stats.push(stats);
    }

    Ok(scratch.stats.len())
}

pub(crate) fn remove_small_components(
    mask: &mut Vec<u8>,
    width: usize,
    height: usize,
    min_area: u32,
    scratch: &mut SignedOffComponentsScratch,
) -> EidosResult<()> {
    let pixels = validate_mask(mask, width, height, "signed-off remove-small source")?;
    mask.resize(pixels, 0);
    if min_area == 0 || pixels == 0 {
        return Ok(());
    }

    connected_components_8(mask, width, height, scratch)?;
    for (pixel, label) in mask.iter_mut().zip(scratch.labels.iter().copied()) {
        if label != 0 && scratch.stats[label as usize].area >= min_area {
            *pixel = 255;
        } else {
            *pixel = 0;
        }
    }

    Ok(())
}

pub(crate) fn row_run_count(mask: &[u8], width: usize, height: usize) -> EidosResult<usize> {
    let pixels = validate_mask(mask, width, height, "signed-off row-run source")?;
    if pixels == 0 {
        return Ok(0);
    }

    let mut runs = 0usize;
    for row in mask.chunks_exact(width).take(height) {
        let mut was_foreground = false;
        for value in row {
            let is_foreground = *value != 0;
            if is_foreground && !was_foreground {
                runs = runs.saturating_add(1);
            }
            was_foreground = is_foreground;
        }
    }
    Ok(runs)
}

pub(crate) fn fill_component_boxes(
    mask: &[u8],
    width: usize,
    height: usize,
    min_area: u32,
    max_area_ratio: f64,
    pad: usize,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    let pixels = validate_mask(mask, width, height, "signed-off component-box source")?;
    dst.clear();
    dst.resize(pixels, 0);
    if pixels == 0 {
        return Ok(());
    }

    connected_components_8(mask, width, height, scratch)?;
    let frame_area = pixels as f64;
    for stats in scratch.stats.iter().copied().skip(1) {
        let bbox_area = stats.width.max(1).saturating_mul(stats.height.max(1));
        if stats.area < min_area {
            continue;
        }
        if (bbox_area as f64) > frame_area * max_area_ratio {
            continue;
        }

        let aspect = stats.width as f64 / stats.height.max(1) as f64;
        if !(0.25..=4.0).contains(&aspect) {
            continue;
        }

        let left = stats.left as usize;
        let top = stats.top as usize;
        let box_width = stats.width as usize;
        let box_height = stats.height as usize;
        let x0 = left.saturating_sub(pad);
        let y0 = top.saturating_sub(pad);
        let x1 = left
            .saturating_add(box_width)
            .saturating_add(pad)
            .min(width);
        let y1 = top
            .saturating_add(box_height)
            .saturating_add(pad)
            .min(height);

        for y in y0..y1 {
            let row = y * width;
            dst[row + x0..row + x1].fill(255);
        }
    }

    Ok(())
}

pub(crate) fn fill_component_boxes_seed_partition_guarded(
    mask: &[u8],
    width: usize,
    height: usize,
    min_area: u32,
    max_area_ratio: f64,
    pad: usize,
    guard_bbox_ratio: f64,
    boundary_radius: usize,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    let pixels = validate_mask(mask, width, height, "signed-off seed-partition source")?;
    dst.clear();
    dst.resize(pixels, 0);
    if pixels == 0 {
        return Ok(());
    }

    connected_components_8(mask, width, height, scratch)?;
    let frame_area = pixels as f64;
    let mut boxes = Vec::<PartitionBox>::new();
    for (label, stats) in scratch.stats.iter().copied().enumerate().skip(1) {
        let bbox_area = stats.width.max(1).saturating_mul(stats.height.max(1));
        let aspect = stats.width as f64 / stats.height.max(1) as f64;
        if stats.area < min_area
            || (bbox_area as f64) > frame_area * max_area_ratio
            || !(0.25..=4.0).contains(&aspect)
        {
            continue;
        }
        let left = stats.left as usize;
        let top = stats.top as usize;
        boxes.push(PartitionBox {
            x0: left.saturating_sub(pad),
            y0: top.saturating_sub(pad),
            x1: left
                .saturating_add(stats.width as usize)
                .saturating_add(pad)
                .min(width),
            y1: top
                .saturating_add(stats.height as usize)
                .saturating_add(pad)
                .min(height),
            label: label as u32,
        });
    }
    if boxes.is_empty() {
        return Ok(());
    }

    let mut parent: Vec<usize> = (0..boxes.len()).collect();
    for i in 0..boxes.len() {
        for j in i + 1..boxes.len() {
            if boxes[i].x0 <= boxes[j].x1
                && boxes[j].x0 <= boxes[i].x1
                && boxes[i].y0 <= boxes[j].y1
                && boxes[j].y0 <= boxes[i].y1
            {
                union(&mut parent, i, j);
            }
        }
    }

    let mut groups: Vec<Vec<usize>> = Vec::new();
    for idx in 0..boxes.len() {
        let root = find(&mut parent, idx);
        if let Some(group) = groups
            .iter_mut()
            .find(|group| find(&mut parent, group[0]) == root)
        {
            group.push(idx);
        } else {
            groups.push(vec![idx]);
        }
    }

    let mut nearest = Vec::<u32>::new();
    let mut boundary = Vec::<u8>::new();
    for members in groups {
        let gx0 = members.iter().map(|idx| boxes[*idx].x0).min().unwrap_or(0);
        let gy0 = members.iter().map(|idx| boxes[*idx].y0).min().unwrap_or(0);
        let gx1 = members
            .iter()
            .map(|idx| boxes[*idx].x1)
            .max()
            .unwrap_or(gx0);
        let gy1 = members
            .iter()
            .map(|idx| boxes[*idx].y1)
            .max()
            .unwrap_or(gy0);
        let group_w = gx1.saturating_sub(gx0);
        let group_h = gy1.saturating_sub(gy0);
        let guarded = (group_w.saturating_mul(group_h) as f64) / frame_area >= guard_bbox_ratio;
        if !guarded || members.len() == 1 {
            for idx in members {
                fill_rect(
                    dst,
                    width,
                    boxes[idx].x0,
                    boxes[idx].y0,
                    boxes[idx].x1,
                    boxes[idx].y1,
                );
            }
            continue;
        }

        let group_pixels = group_w.saturating_mul(group_h);
        nearest.clear();
        nearest.resize(group_pixels, 0);
        boundary.clear();
        boundary.resize(group_pixels, 0);
        let mut seed_points = Vec::<(usize, usize, u32)>::new();
        for idx in members.iter().copied() {
            let wanted = boxes[idx].label;
            for yy in boxes[idx].y0..boxes[idx].y1 {
                let row = yy * width;
                for xx in boxes[idx].x0..boxes[idx].x1 {
                    if scratch.labels[row + xx] == wanted {
                        seed_points.push((xx - gx0, yy - gy0, wanted));
                    }
                }
            }
        }
        if seed_points.is_empty() {
            for idx in members {
                fill_rect(
                    dst,
                    width,
                    boxes[idx].x0,
                    boxes[idx].y0,
                    boxes[idx].x1,
                    boxes[idx].y1,
                );
            }
            continue;
        }

        for y in 0..group_h {
            for x in 0..group_w {
                if !point_in_any_box(gx0 + x, gy0 + y, &members, &boxes) {
                    continue;
                }
                let mut best_dist = usize::MAX;
                let mut best_label = 0u32;
                for (sx, sy, label) in seed_points.iter().copied() {
                    let dx = sx.abs_diff(x);
                    let dy = sy.abs_diff(y);
                    let dist = dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy));
                    if dist < best_dist || (dist == best_dist && label < best_label) {
                        best_dist = dist;
                        best_label = label;
                    }
                }
                nearest[y * group_w + x] = best_label;
            }
        }
        for y in 0..group_h {
            for x in 0..group_w {
                let label = nearest[y * group_w + x];
                if label == 0 {
                    continue;
                }
                if x + 1 < group_w {
                    let other = nearest[y * group_w + x + 1];
                    if other != 0 && other != label {
                        boundary[y * group_w + x] = 255;
                        boundary[y * group_w + x + 1] = 255;
                    }
                }
                if y + 1 < group_h {
                    let other = nearest[(y + 1) * group_w + x];
                    if other != 0 && other != label {
                        boundary[y * group_w + x] = 255;
                        boundary[(y + 1) * group_w + x] = 255;
                    }
                }
            }
        }
        if boundary_radius > 0 {
            let src = boundary.clone();
            dilate_local(&src, group_w, group_h, boundary_radius, &mut boundary);
        }
        for y in 0..group_h {
            let dst_row = (gy0 + y) * width;
            for x in 0..group_w {
                if nearest[y * group_w + x] != 0 && boundary[y * group_w + x] == 0 {
                    dst[dst_row + gx0 + x] = 255;
                }
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PartitionBox {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    label: u32,
}

fn fill_rect(dst: &mut [u8], width: usize, x0: usize, y0: usize, x1: usize, y1: usize) {
    for y in y0..y1 {
        dst[y * width + x0..y * width + x1].fill(255);
    }
}

fn point_in_any_box(x: usize, y: usize, members: &[usize], boxes: &[PartitionBox]) -> bool {
    members.iter().any(|idx| {
        let b = boxes[*idx];
        x >= b.x0 && x < b.x1 && y >= b.y0 && y < b.y1
    })
}

fn find(parent: &mut [usize], mut idx: usize) -> usize {
    while parent[idx] != idx {
        parent[idx] = parent[parent[idx]];
        idx = parent[idx];
    }
    idx
}

fn union(parent: &mut [usize], a: usize, b: usize) {
    let ra = find(parent, a);
    let rb = find(parent, b);
    if ra != rb {
        parent[rb] = ra;
    }
}

fn dilate_local(src: &[u8], width: usize, height: usize, radius: usize, dst: &mut [u8]) {
    let k = radius as isize;
    for y in 0..height {
        for x in 0..width {
            let mut keep = false;
            'outer: for dy in -k..=k {
                let yy = y as isize + dy;
                if yy < 0 || yy >= height as isize {
                    continue;
                }
                let row = yy as usize * width;
                for dx in -k..=k {
                    let xx = x as isize + dx;
                    if xx < 0 || xx >= width as isize {
                        continue;
                    }
                    if src[row + xx as usize] != 0 {
                        keep = true;
                        break 'outer;
                    }
                }
            }
            dst[y * width + x] = if keep { 255 } else { 0 };
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ComponentAccumulator {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
    area: usize,
}

impl ComponentAccumulator {
    fn new(width: usize, height: usize) -> Self {
        Self {
            left: width,
            top: height,
            right: 0,
            bottom: 0,
            area: 0,
        }
    }

    fn update(&mut self, x: usize, y: usize) {
        self.left = self.left.min(x);
        self.top = self.top.min(y);
        self.right = self.right.max(x.saturating_add(1));
        self.bottom = self.bottom.max(y.saturating_add(1));
        self.area = self.area.saturating_add(1);
    }

    fn into_stats(self) -> EidosResult<SignedOffComponentStats> {
        if self.area == 0 {
            return Ok(SignedOffComponentStats::default());
        }

        Ok(SignedOffComponentStats {
            left: to_u32(self.left, "signed-off component left exceeds u32 capacity")?,
            top: to_u32(self.top, "signed-off component top exceeds u32 capacity")?,
            width: to_u32(
                self.right.saturating_sub(self.left),
                "signed-off component width exceeds u32 capacity",
            )?,
            height: to_u32(
                self.bottom.saturating_sub(self.top),
                "signed-off component height exceeds u32 capacity",
            )?,
            area: to_u32(self.area, "signed-off component area exceeds u32 capacity")?,
        })
    }
}

fn collect_component_8(
    start: usize,
    label: u32,
    width: usize,
    height: usize,
    mask: &[u8],
    scratch: &mut SignedOffComponentsScratch,
) -> EidosResult<SignedOffComponentStats> {
    let mut component = ComponentAccumulator::new(width, height);
    scratch.labels[start] = label;
    scratch.stack.push(start);

    while let Some(index) = scratch.stack.pop() {
        let x = index % width;
        let y = index / width;
        component.update(x, y);

        let y0 = y.saturating_sub(1);
        let y1 = y.saturating_add(1).min(height - 1);
        let x0 = x.saturating_sub(1);
        let x1 = x.saturating_add(1).min(width - 1);
        for yy in y0..=y1 {
            let row = yy * width;
            for xx in x0..=x1 {
                let next = row + xx;
                if mask[next] != 0 && scratch.labels[next] == 0 {
                    scratch.labels[next] = label;
                    scratch.stack.push(next);
                }
            }
        }
    }

    component.into_stats()
}

fn validate_mask(
    mask: &[u8],
    width: usize,
    height: usize,
    context: &'static str,
) -> EidosResult<usize> {
    let pixels = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "signed-off component dimensions overflow",
        })?;
    if mask.len() < pixels {
        return Err(EidosError::InvalidFrameDescriptor { reason: context });
    }
    Ok(pixels)
}

fn to_u32(value: usize, reason: &'static str) -> EidosResult<u32> {
    u32::try_from(value).map_err(|_| EidosError::InvalidFrameDescriptor { reason })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connected_components_uses_eight_connectivity() {
        let mask = vec![255, 0, 0, 0, 255, 0, 0, 0, 255];
        let mut scratch = SignedOffComponentsScratch::default();

        let count = connected_components_8(&mask, 3, 3, &mut scratch).unwrap();

        assert_eq!(count, 2);
        assert_eq!(scratch.stats[1].left, 0);
        assert_eq!(scratch.stats[1].top, 0);
        assert_eq!(scratch.stats[1].width, 3);
        assert_eq!(scratch.stats[1].height, 3);
        assert_eq!(scratch.stats[1].area, 3);
        assert_eq!(scratch.labels, vec![1, 0, 0, 0, 1, 0, 0, 0, 1]);
    }

    #[test]
    fn remove_small_components_keeps_large_labels_only() {
        let mut mask = vec![255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255];
        let mut scratch = SignedOffComponentsScratch::default();

        remove_small_components(&mut mask, 4, 3, 2, &mut scratch).unwrap();

        assert_eq!(mask, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255]);
    }

    #[test]
    fn row_run_count_counts_foreground_starts_per_row() {
        let mask = vec![0, 255, 255, 0, 255, 0, 255, 0, 0, 0, 0, 255];

        assert_eq!(row_run_count(&mask, 4, 3).unwrap(), 4);
    }

    #[test]
    fn fill_component_boxes_applies_area_ratio_aspect_and_padding() {
        let mut mask = vec![0; 6 * 5];
        mask[6 + 2] = 255;
        mask[6 + 3] = 255;
        mask[12 + 2] = 255;
        mask[24] = 255;
        let mut scratch = SignedOffComponentsScratch::default();
        let mut out = Vec::new();

        fill_component_boxes(&mask, 6, 5, 3, 0.5, 1, &mut scratch, &mut out).unwrap();

        let mut expected = vec![0; 6 * 5];
        for y in 0..4 {
            let row = y * 6;
            expected[row + 1..row + 5].fill(255);
        }
        assert_eq!(out, expected);
    }
}
