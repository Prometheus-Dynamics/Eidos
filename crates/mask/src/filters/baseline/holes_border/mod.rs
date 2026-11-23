pub(crate) use super::*;
use crate::luma_vector::{block_starts, nonzero};
pub(crate) use crate::types::BorderClearState;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::row_execution::ExecutionSummary;
use eidos_frame::vector::{Lane1, U8Kernel, U8x, dispatch};

pub(crate) fn neighborhood_mask(
    mask: &mut MaskFrame,
    config: NeighborhoodConfig,
    majority: bool,
    integral: &mut Vec<u32>,
    output: &mut Vec<u8>,
    copy: &mut eidos_frame::derived_luma::DerivedLumaPlane,
) -> EidosResult<ExecutionSummary> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let radius = config.radius as usize;
    if radius == 0 {
        return Ok(ExecutionSummary::serial());
    }
    let shape = mask.as_frame().plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    if radius == 1 {
        integral.clear();
        if let Some(executor) = neighborhood_mask_radius1_parallel(mask, config, majority, copy)? {
            return Ok(executor);
        }
        return neighborhood_mask_radius1_in_place(mask, width, height, config, majority, output)
            .map(|()| ExecutionSummary::serial());
    }
    let rows = mask.as_frame().visible_rows(0)?;
    build_integral(&rows, width, height, integral)?;
    output.clear();
    output.resize(width.saturating_mul(height), 0);
    for y in 0..height {
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let y0 = y.saturating_sub(radius);
            let x1 = x.saturating_add(radius).min(width.saturating_sub(1));
            let y1 = y.saturating_add(radius).min(height.saturating_sub(1));
            let sum = integral_sum(integral, width + 1, x0, y0, x1 + 1, y1 + 1);
            let current = rows.row(y).map(|row| row.data()[x]).unwrap_or(0);
            output[y * width + x] = if majority {
                let threshold = if config.threshold == 0 {
                    (((x1 - x0 + 1) * (y1 - y0 + 1)) / 2 + 1) as u32
                } else {
                    config.threshold
                };
                if sum >= threshold { 255 } else { 0 }
            } else if current != 0 && sum <= config.threshold.max(1) {
                0
            } else {
                current
            };
        }
    }
    drop(rows);
    let mut rows = mask.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        row.data()[..width].copy_from_slice(&output[y * width..(y + 1) * width]);
    });
    Ok(ExecutionSummary::serial())
}

/// The radius-1 filter on the row executor, or `None` when the scheduler
/// would stay serial: the mask is first copied into `copy`, which every
/// output row then reads, so rows no longer wait on their neighbors.
fn neighborhood_mask_radius1_parallel(
    mask: &mut MaskFrame,
    config: NeighborhoodConfig,
    majority: bool,
    copy: &mut eidos_frame::derived_luma::DerivedLumaPlane,
) -> EidosResult<Option<ExecutionSummary>> {
    let src =
        eidos_frame::luma_source(mask.as_frame(), eidos_frame::LumaPolicy::PreferNative)?.rows()?;
    let (width, height) = (src.width(), src.len());
    if width == 0
        || !eidos_frame::row_execution::auto_prefers_rayon(height, width.saturating_mul(height))
    {
        return Ok(None);
    }
    let mut executor = copy.copy(&src)?;
    drop(src);
    let Some(rows) = copy.rows()? else {
        return Ok(None);
    };
    let row = |y: usize| -> EidosResult<&[u8]> { Ok(&rows.row(y)?.data()[..width]) };
    executor.merge(eidos_frame::row_execution::for_each_visible_row_mut(
        mask.as_frame_mut(),
        0,
        |y, out| {
            let prev = if y > 0 { Some(row(y - 1)?) } else { None };
            let next = if y + 1 < height {
                Some(row(y + 1)?)
            } else {
                None
            };
            write_neighborhood_radius1_row(
                prev,
                row(y)?,
                next,
                &mut out[..width],
                majority,
                config,
            );
            Ok(())
        },
    )?);
    Ok(Some(executor))
}

fn neighborhood_mask_radius1_in_place(
    mask: &mut MaskFrame,
    width: usize,
    height: usize,
    config: NeighborhoodConfig,
    majority: bool,
    output: &mut Vec<u8>,
) -> EidosResult<()> {
    output.clear();
    if width == 0 || height == 0 {
        return Ok(());
    }
    let row_buffers = height.min(2);
    output.resize(width.saturating_mul(row_buffers), 0);
    let mutability = mask.as_frame().mutability();
    let mut write = mask
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let plane = write.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "radius-1 neighborhood mask has no writable plane",
    })?;
    let stride = plane.stride;
    let data = plane.data;
    for y in 0..height {
        let slot = y % row_buffers;
        let out_start = slot * width;
        {
            let data_ref: &[u8] = data;
            let prev = (y > 0).then(|| {
                let start = (y - 1) * stride;
                &data_ref[start..start + width]
            });
            let current_start = y * stride;
            let current = &data_ref[current_start..current_start + width];
            let next = (y + 1 < height).then(|| {
                let start = (y + 1) * stride;
                &data_ref[start..start + width]
            });
            let out = &mut output[out_start..out_start + width];
            write_neighborhood_radius1_row(prev, current, next, out, majority, config);
        }
        if y > 0 {
            let finished_slot = (y - 1) % row_buffers;
            let src_start = finished_slot * width;
            let dst_start = (y - 1) * stride;
            data[dst_start..dst_start + width]
                .copy_from_slice(&output[src_start..src_start + width]);
        }
    }
    let finished_slot = (height - 1) % row_buffers;
    let src_start = finished_slot * width;
    let dst_start = (height - 1) * stride;
    data[dst_start..dst_start + width].copy_from_slice(&output[src_start..src_start + width]);
    Ok(())
}

fn write_neighborhood_radius1_row(
    prev: Option<&[u8]>,
    current: &[u8],
    next: Option<&[u8]>,
    out: &mut [u8],
    majority: bool,
    config: NeighborhoodConfig,
) {
    let width = current.len();
    if width == 0 {
        return;
    }
    let threshold = config.threshold.max(1);
    let interior = width.saturating_sub(2);
    if interior > 0 {
        // Interior columns: every window is a full three columns wide.
        let area = neighborhood_radius1_area(prev.is_some(), next.is_some(), 1, width);
        let level = if !majority {
            threshold
        } else if config.threshold == 0 {
            (area / 2 + 1) as u32
        } else {
            config.threshold
        };
        let row = NeighborhoodRow {
            rows: [prev, Some(current), next],
            out: &mut out[1..width - 1],
            level: level.min(255) as u8,
        };
        let backend = if majority {
            dispatch(Neighborhood::<true>(row)).1
        } else {
            dispatch(Neighborhood::<false>(row)).1
        };
        eidos_frame::backend_tally::note(backend, interior);
    }
    for x in [0, width - 1] {
        let sum = neighborhood_radius1_edge_sum(prev, current, next, x);
        out[x] = if majority {
            let threshold = if config.threshold == 0 {
                (neighborhood_radius1_area(prev.is_some(), next.is_some(), x, width) / 2 + 1) as u32
            } else {
                config.threshold
            };
            if sum >= threshold { 255 } else { 0 }
        } else if current[x] != 0 && sum <= threshold {
            0
        } else {
            current[x]
        };
    }
}

/// Interior columns `1..width - 1` of one radius-1 neighborhood row: `out[i]`
/// belongs to column `i + 1`, whose window starts at column `i` of each
/// present row. Missing rows (frame edges) contribute nothing.
struct NeighborhoodRow<'a> {
    rows: [Option<&'a [u8]>; 3],
    out: &'a mut [u8],
    /// Majority: the minimum count; pruning: the largest count that clears.
    level: u8,
}

/// [`NeighborhoodRow`] as a majority vote (`MAJORITY`) or a sparse prune.
struct Neighborhood<'a, const MAJORITY: bool>(NeighborhoodRow<'a>);

impl<const MAJORITY: bool> Neighborhood<'_, MAJORITY> {
    #[inline(always)]
    fn block<V: U8x>(&mut self, i: usize) {
        let one = V::splat(1);
        let mut count = V::splat(0);
        for row in self.0.rows.into_iter().flatten() {
            for dx in 0..3 {
                count = count.saturating_add(nonzero(V::load(&row[i + dx..])).and(one));
            }
        }
        let level = V::splat(self.0.level);
        let value = if MAJORITY {
            crate::luma_vector::at_least(count, self.0.level)
        } else {
            let current = V::load(&self.0.rows[1].expect("current row")[i + 1..]);
            let clear = nonzero(current).and(count.gt_mask(level).not());
            current.and(clear.not())
        };
        value.store(&mut self.0.out[i..]);
    }
}

impl<const MAJORITY: bool> U8Kernel for Neighborhood<'_, MAJORITY> {
    type Output = ();
    #[inline(always)]
    fn run<V: U8x>(mut self) {
        let (blocks, tail) = block_starts(self.0.out.len(), V::LANES);
        for i in blocks {
            self.block::<V>(i);
        }
        for i in tail {
            self.block::<Lane1>(i);
        }
    }
}

fn neighborhood_radius1_edge_sum(
    prev: Option<&[u8]>,
    current: &[u8],
    next: Option<&[u8]>,
    x: usize,
) -> u32 {
    let x0 = x.saturating_sub(1);
    let x1 = x.saturating_add(1).min(current.len().saturating_sub(1));
    row_span_sum(current, x0, x1)
        + prev.map(|row| row_span_sum(row, x0, x1)).unwrap_or(0)
        + next.map(|row| row_span_sum(row, x0, x1)).unwrap_or(0)
}

fn row_span_sum(row: &[u8], x0: usize, x1: usize) -> u32 {
    let mut sum = 0u32;
    for value in &row[x0..=x1] {
        sum += u32::from(*value != 0);
    }
    sum
}

#[inline]
fn neighborhood_radius1_area(has_prev: bool, has_next: bool, x: usize, width: usize) -> usize {
    let horizontal = if width == 1 || x == 0 || x + 1 == width {
        width.min(2)
    } else {
        3
    };
    horizontal * (1 + usize::from(has_prev) + usize::from(has_next))
}

pub(crate) fn fill_mask_holes(mask: &mut MaskFrame, scratch: &mut Scratch) -> EidosResult<()> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let pixels = width.saturating_mul(height);
    validate_u32_queue_capacity(pixels, "hole fill queue exceeds u32 pixel index capacity")?;

    if !mask_has_border_background(&rows, width, height)? {
        drop(rows);
        let mut rows_mut = mask.as_frame_mut().visible_rows_mut(0)?;
        rows_mut.for_each_row_mut(|_, mut row| {
            for value in row.data()[..width].iter_mut() {
                if *value == 0 {
                    *value = 255;
                }
            }
        });
        return Ok(());
    }

    // One byte per pixel marks background reachable from the border, so the
    // span fill can mark whole runs and the final pass is a byte select.
    let (visited, queue) = scratch.named_bytes_and_u32_stack_buffer("hole-fill-visited", pixels);
    visited.fill(0);
    let last_x = width - 1;
    let last_y = height - 1;
    let border = (0..width)
        .flat_map(|x| [(x, 0), (x, last_y)])
        .chain((0..height).flat_map(|y| [(0, y), (last_x, y)]));
    span_fill_marks(&rows, width, height, visited, width, queue, border, false)?;
    drop(rows);

    let mut rows_mut = mask.as_frame_mut().visible_rows_mut(0)?;
    rows_mut.for_each_row_mut(|y, mut row| {
        let reached = &visited[y * width..(y + 1) * width];
        let ((), backend) = dispatch(FillUnreached {
            row: &mut row.data()[..width],
            reached,
        });
        eidos_frame::backend_tally::note(backend, width);
    });
    Ok(())
}

/// Sets the unreached background of `row` (a hole: `0` where `reached` is
/// `0`) to `255` and keeps every other byte. Rewriting a byte twice gives
/// the same result, so the row's last block may overlap the one before.
struct FillUnreached<'a> {
    row: &'a mut [u8],
    reached: &'a [u8],
}

impl FillUnreached<'_> {
    #[inline(always)]
    fn block<V: U8x>(&mut self, x: usize) {
        let value = V::load(&self.row[x..]);
        let hole = value
            .eq_mask(V::splat(0))
            .and(V::load(&self.reached[x..]).not());
        value.or(hole).store(&mut self.row[x..]);
    }
}

impl U8Kernel for FillUnreached<'_> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(mut self) {
        let (blocks, tail) = block_starts(self.row.len(), V::LANES);
        for x in blocks {
            self.block::<V>(x);
        }
        for x in tail {
            self.block::<Lane1>(x);
        }
    }
}

pub(crate) fn mask_has_border_background(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
) -> EidosResult<bool> {
    if width == 0 || height == 0 {
        return Ok(false);
    }
    let top = rows.row(0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "hole fill top row is outside mask data",
    })?;
    if top.data()[..width].contains(&0) {
        return Ok(true);
    }
    if height > 1 {
        let bottom = rows
            .row(height - 1)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "hole fill bottom row is outside mask data",
            })?;
        if bottom.data()[..width].contains(&0) {
            return Ok(true);
        }
    }
    if height > 2 {
        for y in 1..height - 1 {
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "hole fill border row is outside mask data",
            })?;
            if row.data()[0] == 0 || row.data()[width - 1] == 0 {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub(crate) fn clear_border_components(
    mask: &mut MaskFrame,
    scratch: &mut Scratch,
    _state: &mut BorderClearState,
) -> EidosResult<()> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    drop(rows);
    validate_u32_queue_capacity(
        width.saturating_mul(height),
        "border clear queue exceeds u32 pixel index capacity",
    )?;
    if width == 0 || height == 0 {
        return Ok(());
    }
    let (_, queue) = scratch.named_bytes_and_u32_stack_buffer("border-clear-in-place", 0);
    let mutability = mask.as_frame().mutability();
    let mut write = mask
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let plane = write.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "border clear mask has no writable plane",
    })?;
    let stride = plane.stride;
    // Clearing in place needs no visited plane: a cleared pixel is background
    // and can no longer be reached.
    let last_x = width - 1;
    let last_y = height - 1;
    let border = (0..width)
        .flat_map(|x| [(x, 0), (x, last_y)])
        .chain((0..height).flat_map(|y| [(0, y), (last_x, y)]));
    span_fill_in_place(plane.data, stride, width, height, queue, border, true, 0);
    Ok(())
}

#[cfg(test)]
mod vector_tests {
    use super::*;

    /// The radius-1 rule pixel by pixel over the clipped window.
    fn reference(rows: [Option<&[u8]>; 3], majority: bool, config: NeighborhoodConfig) -> Vec<u8> {
        let current = rows[1].expect("current");
        let width = current.len();
        (0..width)
            .map(|x| {
                let (x0, x1) = (x.saturating_sub(1), (x + 1).min(width - 1));
                let present = rows.iter().flatten().count();
                let sum: u32 = rows
                    .iter()
                    .flatten()
                    .map(|row| row[x0..=x1].iter().filter(|&&v| v != 0).count() as u32)
                    .sum();
                if majority {
                    let area = (x1 - x0 + 1) * present;
                    let level = if config.threshold == 0 {
                        (area / 2 + 1) as u32
                    } else {
                        config.threshold
                    };
                    if sum >= level { 255 } else { 0 }
                } else if current[x] != 0 && sum <= config.threshold.max(1) {
                    0
                } else {
                    current[x]
                }
            })
            .collect()
    }

    #[test]
    fn radius1_rows_match_the_window_rule_for_every_edge_threshold_and_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.mask.filter_majority",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.mask.filter_majority", daedalus_accel::Backend::Rvv),
                (
                    "eidos.mask.filter_majority",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.filter_majority",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.filter_majority",
                    daedalus_accel::Backend::X86Sse2,
                ),
                ("eidos.mask.prune_sparse", daedalus_accel::Backend::Neon32),
                ("eidos.mask.prune_sparse", daedalus_accel::Backend::Rvv),
                ("eidos.mask.prune_sparse", daedalus_accel::Backend::Neon64),
                ("eidos.mask.prune_sparse", daedalus_accel::Backend::X86Avx2),
                ("eidos.mask.prune_sparse", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                for width in (1..72).chain([259]) {
                    let row = |seed: usize| -> Vec<u8> {
                        (0..width)
                            .map(|x| [0u8, 255, 1, 0, 128, 255][(x * 7 + seed + x / 4) % 6])
                            .collect()
                    };
                    let (prev, current, next) = (row(1), row(2), row(3));
                    for (has_prev, has_next) in
                        [(true, true), (false, true), (true, false), (false, false)]
                    {
                        let rows = [
                            has_prev.then_some(&prev[..]),
                            Some(&current[..]),
                            has_next.then_some(&next[..]),
                        ];
                        for threshold in [0u32, 1, 2, 4, 5, 9, 10, 300] {
                            let config = NeighborhoodConfig {
                                radius: 1,
                                threshold,
                            };
                            for majority in [false, true] {
                                let mut out = vec![7u8; width];
                                write_neighborhood_radius1_row(
                                    rows[0], &current, rows[2], &mut out, majority, config,
                                );
                                assert_eq!(
                                    out,
                                    reference(rows, majority, config),
                                    "width={width} prev={has_prev} next={has_next} \
                                 threshold={threshold} majority={majority}"
                                );
                            }
                        }
                    }
                }
            },
        );
    }
}
