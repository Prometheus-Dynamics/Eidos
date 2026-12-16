pub(crate) use super::*;
use eidos_core::FrameLease;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::sync::{AtomicBool, Ordering};
use eidos_frame::row_execution::{self, ExecutionSummary};
use eidos_frame::vector::{TileRows, U8Kernel, U8x, dispatch};
use eidos_frame::worker_scratch::WorkerScratchPool;
mod helpers;
mod lanes;
pub(crate) use helpers::*;
use lanes::{LaneStacks, l2_lane_columns, lane_pass_available};

pub(crate) fn distance_transform_l1(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;

    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    if fill_constant_distance_output_if_trivial(&rows, dst, width)? {
        return Ok(());
    }
    if distance_transform_l1_contiguous_u8(&rows, dst, width, height)? {
        return Ok(());
    }
    let distances = scratch.named_bytes("distance-transform-l1-u8", width.saturating_mul(height));
    initialize_distance_buffer_u8(&rows, width, height, distances)?;
    l1_forward_pass_u8(distances, width, height);
    l1_backward_pass_u8(distances, width, height);
    write_distance_buffer_u8(dst, width, distances)
}

pub(crate) fn distance_transform_l1_contiguous_u8(
    rows: &eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    height: usize,
) -> EidosResult<bool> {
    let mutability = dst.as_frame().mutability();
    let mut dst_write = dst
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let Some(dst_plane) = dst_write.plane(0) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "distance transform destination has no mask plane",
        });
    };
    if dst_plane.stride != width {
        return Ok(false);
    }
    let distances = dst_plane.data;
    initialize_distance_buffer_u8(rows, width, height, distances)?;
    l1_forward_pass_u8(distances, width, height);
    l1_backward_pass_u8(distances, width, height);
    Ok(true)
}

pub(crate) fn distance_transform_chessboard(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    const INF: u32 = 255;
    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;

    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    if fill_constant_distance_output_if_trivial(&rows, dst, width)? {
        return Ok(());
    }
    if distance_transform_chessboard_contiguous_u8(&rows, dst, width, height)? {
        return Ok(());
    }
    let distances = scratch.named_u32s(
        "distance-transform-chessboard",
        width.saturating_mul(height),
    );
    initialize_distance_buffer(&rows, width, height, distances, INF)?;

    chessboard_forward_pass(distances, width, height);
    chessboard_backward_pass(distances, width, height);
    write_distance_buffer(dst, width, distances)
}

pub(crate) fn distance_transform_chessboard_contiguous_u8(
    rows: &eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    height: usize,
) -> EidosResult<bool> {
    let mutability = dst.as_frame().mutability();
    let mut dst_write = dst
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let Some(dst_plane) = dst_write.plane(0) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "distance transform destination has no mask plane",
        });
    };
    if dst_plane.stride != width {
        return Ok(false);
    }
    let distances = dst_plane.data;
    initialize_distance_buffer_u8(rows, width, height, distances)?;
    chessboard_forward_pass_u8(distances, width, height);
    chessboard_backward_pass_u8(distances, width, height);
    Ok(true)
}

pub(crate) fn distance_transform_l2(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    columns: &mut L2Columns,
) -> EidosResult<ExecutionSummary> {
    const OUTPUT_CAP: u16 = 255 * 255;

    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;

    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    if fill_constant_distance_output_if_trivial(&rows, dst, width)? {
        return Ok(ExecutionSummary::serial());
    }
    if let Some(executor) = distance_transform_l2_parallel(src, dst, columns)? {
        return Ok(executor);
    }
    let mut has_background = false;
    // The column buffers come from the op-owned pool the Rayon route uses,
    // so steady-state serial calls allocate nothing either.
    let mut buffers = columns.work.take();
    let mutability = dst.as_frame().mutability();
    let mut dst_write = dst
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let Some(dst_plane) = dst_write.plane(0) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "distance transform destination has no mask plane",
        });
    };
    let dst_stride = dst_plane.stride;
    let dst_data = dst_plane.data;

    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "distance transform source row is outside mask data",
        })?;
        let horizontal_row = &mut dst_data[y * dst_stride..y * dst_stride + width];
        has_background |= horizontal_binary_distance_row_u8(row.data(), width, horizontal_row);
    }

    if !has_background {
        return Ok(ExecutionSummary::serial());
    }

    let lanes = lane_pass_available();
    let stacks = &mut columns.lane_stacks;
    l2_serial_strips(
        &mut columns.strip,
        dst_data,
        dst_stride,
        width,
        height,
        |strip, count, strip_stride| {
            let done = if lanes {
                l2_lane_columns(strip, strip_stride, count, height, stacks, OUTPUT_CAP)
            } else {
                0
            };
            for first in done..count {
                squared_distance_transform_strided_u8_to_u8(
                    strip,
                    strip_stride,
                    first,
                    height,
                    buffers.work(height),
                    OUTPUT_CAP,
                );
            }
        },
    );
    Ok(ExecutionSummary::serial())
}

// The first EDT dimension sees only binary costs, so nearest-seed distance is
// equivalent to the capped 1D lower-envelope result without building envelopes.
pub(crate) fn horizontal_binary_distance_row_u8(src: &[u8], width: usize, out: &mut [u8]) -> bool {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let Some(background) = crate::filters::neon::binary_distance_row(src, width, out) {
        return background;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(background) = crate::filters::rvv::binary_distance_row(src, width, out) {
        return background;
    }
    let src = &src[..width];
    if src.iter().all(|&pixel| pixel != 0) {
        out.fill(255);
        return false;
    }
    if src.iter().all(|&pixel| pixel == 0) {
        out.fill(0);
        return true;
    }

    let mut has_background = false;
    let mut distance = 255u16;
    for x in 0..width {
        if src[x] == 0 {
            distance = 0;
            has_background = true;
        } else if distance < 255 {
            distance += 1;
        }
        out[x] = distance as u8;
    }

    distance = 255;
    for x in (0..width).rev() {
        if src[x] == 0 {
            distance = 0;
        } else if distance < 255 {
            distance += 1;
        }
        out[x] = out[x].min(distance as u8);
    }
    has_background
}

pub(crate) fn chessboard_forward_pass(distances: &mut [u32], width: usize, height: usize) {
    if width == 0 || height == 0 {
        return;
    }
    for x in 1..width {
        let best = distances[x].min(capped_distance_increment(distances[x - 1]));
        distances[x] = best;
    }
    for y in 1..height {
        let row = y * width;
        let (before, row_and_after) = distances.split_at_mut(row);
        let prev = &before[row - width..row];
        let row = &mut row_and_after[..width];
        let neighbor = prev[0].min(prev[1.min(width - 1)]);
        row[0] = row[0].min(capped_distance_increment(neighbor));
        for x in 1..width.saturating_sub(1) {
            let neighbor = row[x - 1].min(prev[x - 1]).min(prev[x]).min(prev[x + 1]);
            row[x] = row[x].min(capped_distance_increment(neighbor));
        }
        if width > 1 {
            let x = width - 1;
            let neighbor = row[x - 1].min(prev[x - 1]).min(prev[x]);
            row[x] = row[x].min(capped_distance_increment(neighbor));
        }
    }
}

pub(crate) fn chessboard_backward_pass(distances: &mut [u32], width: usize, height: usize) {
    if width == 0 || height == 0 {
        return;
    }
    let bottom = (height - 1) * width;
    for x in (0..width.saturating_sub(1)).rev() {
        let index = bottom + x;
        distances[index] = distances[index].min(capped_distance_increment(distances[index + 1]));
    }
    for y in (0..height.saturating_sub(1)).rev() {
        let row = y * width;
        let (_, row_and_after) = distances.split_at_mut(row);
        let (row, after) = row_and_after.split_at_mut(width);
        let next = &after[..width];
        if width > 1 {
            let x = width - 1;
            let neighbor = next[x].min(next[x - 1]);
            row[x] = row[x].min(capped_distance_increment(neighbor));
        }
        for x in (1..width.saturating_sub(1)).rev() {
            let neighbor = row[x + 1].min(next[x - 1]).min(next[x]).min(next[x + 1]);
            row[x] = row[x].min(capped_distance_increment(neighbor));
        }
        let neighbor = row[1.min(width - 1)]
            .min(next[0])
            .min(next[1.min(width - 1)]);
        row[0] = row[0].min(capped_distance_increment(neighbor));
    }
}

// Each raster pass is split into a vertical step, which only reads the
// already-final neighbor row and so vectorizes, and a horizontal scan. The
// scan `row[x] = min(row[x], row[x - 1] + 1)` equals
// `x + min_{k <= x}(row[k] - k)`, so its loop-carried chain is a single `min`.
// Saturation never applies in the scan because every input is at most 255;
// the vertical step saturates exactly like the original combined pass.

pub(crate) fn l1_forward_pass_u8(distances: &mut [u8], width: usize, height: usize) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if crate::filters::neon::l1_pass(distances, width, height, true) {
        return;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::filters::rvv::l1_pass(distances, width, height, true) {
        return;
    }
    if width == 0 || height == 0 {
        return;
    }
    scan_left_to_right_u8(&mut distances[..width]);
    for y in 1..height {
        let (before, row_and_after) = distances.split_at_mut(y * width);
        let prev = &before[(y - 1) * width..];
        let row = &mut row_and_after[..width];
        for (value, &above) in row.iter_mut().zip(prev) {
            *value = (*value).min(above.saturating_add(1));
        }
        scan_left_to_right_u8(row);
    }
}

pub(crate) fn l1_backward_pass_u8(distances: &mut [u8], width: usize, height: usize) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if crate::filters::neon::l1_pass(distances, width, height, false) {
        return;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::filters::rvv::l1_pass(distances, width, height, false) {
        return;
    }
    if width == 0 || height == 0 {
        return;
    }
    let bottom = (height - 1) * width;
    scan_right_to_left_u8(&mut distances[bottom..bottom + width]);
    for y in (0..height - 1).rev() {
        let (row, after) = distances[y * width..].split_at_mut(width);
        let next = &after[..width];
        for (value, &below) in row.iter_mut().zip(next) {
            *value = (*value).min(below.saturating_add(1));
        }
        scan_right_to_left_u8(row);
    }
}

pub(crate) fn chessboard_forward_pass_u8(distances: &mut [u8], width: usize, height: usize) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if crate::filters::neon::chessboard_pass(distances, width, height, true) {
        return;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::filters::rvv::chessboard_pass(distances, width, height, true) {
        return;
    }
    if width == 0 || height == 0 {
        return;
    }
    scan_left_to_right_u8(&mut distances[..width]);
    for y in 1..height {
        let (before, row_and_after) = distances.split_at_mut(y * width);
        let prev = &before[(y - 1) * width..y * width];
        let row = &mut row_and_after[..width];
        min_with_three_neighbor_row_u8(row, prev);
        scan_left_to_right_u8(row);
    }
}

pub(crate) fn chessboard_backward_pass_u8(distances: &mut [u8], width: usize, height: usize) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if crate::filters::neon::chessboard_pass(distances, width, height, false) {
        return;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::filters::rvv::chessboard_pass(distances, width, height, false) {
        return;
    }
    if width == 0 || height == 0 {
        return;
    }
    let bottom = (height - 1) * width;
    scan_right_to_left_u8(&mut distances[bottom..bottom + width]);
    for y in (0..height - 1).rev() {
        let (row, after) = distances[y * width..].split_at_mut(width);
        min_with_three_neighbor_row_u8(row, &after[..width]);
        scan_right_to_left_u8(row);
    }
}

/// `row[x] = min(row[x], min(other[x - 1..=x + 1]) + 1)`, clamped at the edges.
#[inline]
fn min_with_three_neighbor_row_u8(row: &mut [u8], other: &[u8]) {
    let width = row.len();
    if width == 1 {
        row[0] = row[0].min(other[0].saturating_add(1));
        return;
    }
    row[0] = row[0].min(other[0].min(other[1]).saturating_add(1));
    let interior = width - 2;
    for (((value, &left), &center), &right) in row[1..width - 1]
        .iter_mut()
        .zip(&other[..interior])
        .zip(&other[1..interior + 1])
        .zip(&other[2..])
    {
        *value = (*value).min(left.min(center).min(right).saturating_add(1));
    }
    let last = width - 1;
    row[last] = row[last].min(other[last - 1].min(other[last]).saturating_add(1));
}

/// Left-to-right `row[x] = min(row[x], row[x - 1] + 1)`.
///
/// The running minimum of `row[k] - k` keeps the loop-carried chain to one
/// compare-and-select; a plain `i32` offset (rather than `enumerate` indices)
/// keeps the loop body to a handful of 32-bit instructions.
#[inline]
fn scan_left_to_right_u8(row: &mut [u8]) {
    assert!(
        row.len() <= i32::MAX as usize / 2,
        "distance rows fit i32 offsets"
    );
    let mut best = i32::MAX / 2;
    let mut offset = 0i32;
    for value in row.iter_mut() {
        let candidate = i32::from(*value) + offset;
        best = if candidate < best { candidate } else { best };
        *value = (best - offset) as u8;
        offset -= 1;
    }
}

/// Right-to-left `row[x] = min(row[x], row[x + 1] + 1)`.
#[inline]
fn scan_right_to_left_u8(row: &mut [u8]) {
    assert!(
        row.len() <= i32::MAX as usize / 2,
        "distance rows fit i32 offsets"
    );
    let mut best = i32::MAX / 2;
    let mut offset = row.len() as i32;
    for value in row.iter_mut().rev() {
        offset -= 1;
        let candidate = i32::from(*value) + offset;
        best = if candidate < best { candidate } else { best };
        *value = (best - offset) as u8;
    }
}

pub(crate) fn l2_distance_threshold_seeds(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    min_seed_distance: u8,
    scratch: &mut Scratch,
    columns: &mut L2Columns,
) -> EidosResult<ExecutionSummary> {
    const INF: u32 = 1_000_000_000;

    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;

    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    if fill_constant_l2_seed_output_if_trivial(&rows, dst, width, min_seed_distance)? {
        return Ok(ExecutionSummary::serial());
    }
    if let Some(executor) =
        l2_distance_threshold_seeds_parallel(src, dst, min_seed_distance, columns)?
    {
        return Ok(executor);
    }
    let work_len = width.max(height);
    let mut has_background = false;
    let (row_output, row_input, envelope, starts) =
        scratch.l2_row_work_buffers("watershed-l2-threshold-capped", work_len);
    let min_distance = min_seed_distance as u32;
    let squared_cutoff = min_distance
        .saturating_mul(min_distance)
        .saturating_sub(min_distance)
        .saturating_add(1)
        .min(u16::MAX as u32) as u16;
    let mutability = dst.as_frame().mutability();
    let mut dst_write = dst
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let Some(dst_plane) = dst_write.plane(0) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "watershed seed destination has no mask plane",
        });
    };
    let dst_stride = dst_plane.stride;
    let dst_data = dst_plane.data;

    if squared_cutoff <= u8::MAX as u16 {
        let capped_cutoff = squared_cutoff as u8;
        for y in 0..height {
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "distance transform source row is outside mask data",
            })?;
            has_background |= horizontal_binary_squared_distance_row_capped_u8(
                row.data(),
                width,
                &mut dst_data[y * dst_stride..y * dst_stride + width],
                capped_cutoff,
            );
        }
    } else {
        for y in 0..height {
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "distance transform source row is outside mask data",
            })?;
            for (cost, &pixel) in row_input.iter_mut().zip(row.data().iter()).take(width) {
                *cost = if pixel == 0 {
                    has_background = true;
                    0
                } else {
                    INF
                };
            }
            squared_distance_transform_1d_capped_u16(
                &row_input[..width],
                &mut row_output[..width],
                &mut envelope[..width],
                &mut starts[..width.saturating_add(1)],
                squared_cutoff,
            );
            for (dst, value) in dst_data[y * dst_stride..y * dst_stride + width]
                .iter_mut()
                .zip(row_output.iter().copied())
                .take(width)
            {
                *dst = value.min(u8::MAX as u16) as u8;
            }
        }
    }

    if !has_background || min_seed_distance == 0 {
        for y in 0..height {
            dst_data[y * dst_stride..y * dst_stride + width].fill(255);
        }
        return Ok(ExecutionSummary::serial());
    }

    l2_serial_strips(
        &mut columns.strip,
        dst_data,
        dst_stride,
        width,
        height,
        |strip, count, strip_stride| {
            for first in 0..count {
                squared_distance_transform_strided_u8_to_threshold_mask(
                    strip,
                    strip_stride,
                    first,
                    height,
                    SquaredDistanceColumnWork {
                        envelope: &mut envelope[..height],
                        starts: &mut starts[..height.saturating_add(1)],
                        costs: &mut row_input[..height],
                    },
                    squared_cutoff,
                );
            }
        },
    );

    Ok(ExecutionSummary::serial())
}

pub(crate) fn squared_distance_transform_1d_capped_u16(
    input: &[u32],
    output: &mut [u16],
    envelope: &mut [usize],
    starts: &mut [i64],
    cap: u16,
) {
    if input.is_empty() {
        return;
    }
    let cap_u32 = cap as u32;
    let mut k = 0usize;
    let mut has_candidate = false;

    for q in 0..input.len() {
        if input[q] >= cap_u32 {
            continue;
        }
        if !has_candidate {
            envelope[0] = q;
            starts[0] = i64::MIN;
            starts[1] = i64::MAX;
            has_candidate = true;
            continue;
        }
        let mut s = distance_start(input, q, envelope[k]);
        while k > 0 && s <= starts[k] {
            k -= 1;
            s = distance_start(input, q, envelope[k]);
        }
        if s <= starts[k] {
            envelope[0] = q;
            starts[0] = i64::MIN;
            starts[1] = i64::MAX;
            k = 0;
        } else {
            k += 1;
            envelope[k] = q;
            starts[k] = s;
            starts[k + 1] = i64::MAX;
        }
    }

    if !has_candidate {
        output[..input.len()].fill(cap);
        return;
    }

    k = 0;
    for (q, dst) in output.iter_mut().enumerate().take(input.len()) {
        while starts[k + 1] <= q as i64 {
            k += 1;
        }
        let source = envelope[k];
        let delta = q.abs_diff(source) as u32;
        let distance = input[source].saturating_add(delta.saturating_mul(delta));
        *dst = distance.min(cap_u32) as u16;
    }
}

pub(crate) struct SquaredDistanceColumnWork<'a> {
    envelope: &'a mut [usize],
    starts: &'a mut [i64],
    costs: &'a mut [u32],
}

/// The squared distance down column `x` of `data` (rows `stride` apart):
/// the lower envelope of the column's parabolas, then its rounded L2
/// distance capped at `cap`.
///
/// The envelope reads and the column reads and writes are unchecked, on
/// invariants the function establishes itself: the column's last index and
/// the work buffers' lengths are checked once up front; the envelope count
/// `k` grows by at most one per row after the first candidate, so at row
/// `q` it is at most `q` (below `height`) and `starts[k + 1]` at most
/// `starts[height]`; every change of `k` writes `starts[k + 1] = i64::MAX`,
/// so the output pass, whose rows stay below `i64::MAX`, never steps past
/// the final `k`.
// Unchecked for speed: L2 distance transforms -25% aarch64 instructions
// (op-metrics head-to-head, Cortex-A76 qemu, 1280x800). Out of line: inlined
// into the strip pass, the envelope loop spilled (+6% instructions).
#[inline(never)]
#[allow(unsafe_code)]
pub(crate) fn squared_distance_transform_strided_u8_to_u8(
    data: &mut [u8],
    stride: usize,
    x: usize,
    height: usize,
    work: SquaredDistanceColumnWork<'_>,
    cap: u16,
) {
    if height == 0 {
        return;
    }
    assert!(
        (height - 1)
            .checked_mul(stride)
            .and_then(|offset| offset.checked_add(x))
            .is_some_and(|last| last < data.len()),
        "distance column runs past its plane"
    );
    let envelope = &mut work.envelope[..height];
    let costs = &mut work.costs[..height];
    let starts = &mut work.starts[..height + 1];
    let cap_u32 = cap as u32;
    let mut k = 0usize;
    let mut has_candidate = false;

    let mut index = x;
    for q in 0..height {
        debug_assert!(index < data.len());
        // SAFETY: `index = x + q * stride` with `q < height`, at most the
        // last index, which the assert above put inside `data`.
        let cost = SQUARED_U8[unsafe { *data.get_unchecked(index) } as usize];
        index += stride;
        if cost >= cap_u32 {
            continue;
        }
        if !has_candidate {
            envelope[0] = q;
            costs[0] = cost;
            starts[0] = i64::MIN;
            starts[1] = i64::MAX;
            has_candidate = true;
            continue;
        }
        // `k` counts this row's earlier candidates less one, so `k < q`.
        debug_assert!(k < q);
        // SAFETY: `k < q < height`, the length of `envelope` and `costs`,
        // and `starts` holds `height + 1`.
        unsafe {
            let mut s =
                distance_start_values(cost, q, *costs.get_unchecked(k), *envelope.get_unchecked(k));
            while k > 0 && s <= *starts.get_unchecked(k) {
                k -= 1;
                s = distance_start_values(
                    cost,
                    q,
                    *costs.get_unchecked(k),
                    *envelope.get_unchecked(k),
                );
            }
            if s <= *starts.get_unchecked(k) {
                envelope[0] = q;
                costs[0] = cost;
                starts[0] = i64::MIN;
                starts[1] = i64::MAX;
                k = 0;
            } else {
                // `k < q` before the step, so `k <= q < height` after it and
                // `k + 1 <= height`.
                k += 1;
                debug_assert!(k < height);
                *envelope.get_unchecked_mut(k) = q;
                *costs.get_unchecked_mut(k) = cost;
                *starts.get_unchecked_mut(k) = s;
                *starts.get_unchecked_mut(k + 1) = i64::MAX;
            }
        }
    }

    if !has_candidate {
        for y in 0..height {
            data[y * stride + x] = 255;
        }
        return;
    }

    let last = k;
    k = 0;
    let distance_table = rounded_l2_distance_table();
    let mut index = x;
    for q in 0..height {
        // SAFETY: `starts[last + 1]` is `i64::MAX`, above every row, so `k`
        // stops at `last` at most, and `last + 1 <= height`.
        unsafe {
            while *starts.get_unchecked(k + 1) <= q as i64 {
                k += 1;
            }
        }
        debug_assert!(k <= last && index < data.len());
        // SAFETY: `k <= last < height`.
        let (source, cost) = unsafe { (*envelope.get_unchecked(k), *costs.get_unchecked(k)) };
        let delta = q.abs_diff(source) as u32;
        let distance = cost
            .saturating_add(delta.saturating_mul(delta))
            .min(cap_u32);
        let value = if distance >= MAX_U8_DISTANCE_SQUARED {
            255
        } else {
            distance_table[distance as usize]
        };
        // SAFETY: as in the first pass, `index` is at most the column's
        // last index, checked against `data` up front.
        unsafe { *data.get_unchecked_mut(index) = value };
        index += stride;
    }
}

pub(crate) fn squared_distance_transform_strided_u8_to_threshold_mask(
    data: &mut [u8],
    stride: usize,
    x: usize,
    height: usize,
    work: SquaredDistanceColumnWork<'_>,
    cutoff: u16,
) {
    if height == 0 {
        return;
    }
    let cutoff_u32 = cutoff as u32;
    let mut k = 0usize;
    let mut has_candidate = false;

    let mut index = x;
    for q in 0..height {
        let cost = data[index] as u32;
        index += stride;
        if cost >= cutoff_u32 {
            continue;
        }
        if !has_candidate {
            work.envelope[0] = q;
            work.costs[0] = cost;
            work.starts[0] = i64::MIN;
            work.starts[1] = i64::MAX;
            has_candidate = true;
            continue;
        }
        let mut s = distance_start_values(cost, q, work.costs[k], work.envelope[k]);
        while k > 0 && s <= work.starts[k] {
            k -= 1;
            s = distance_start_values(cost, q, work.costs[k], work.envelope[k]);
        }
        if s <= work.starts[k] {
            work.envelope[0] = q;
            work.costs[0] = cost;
            work.starts[0] = i64::MIN;
            work.starts[1] = i64::MAX;
            k = 0;
        } else {
            k += 1;
            work.envelope[k] = q;
            work.costs[k] = cost;
            work.starts[k] = s;
            work.starts[k + 1] = i64::MAX;
        }
    }

    if !has_candidate {
        let mut index = x;
        for _ in 0..height {
            data[index] = 255;
            index += stride;
        }
        return;
    }

    k = 0;
    let mut index = x;
    for q in 0..height {
        while work.starts[k + 1] <= q as i64 {
            k += 1;
        }
        let source = work.envelope[k];
        let delta = q.abs_diff(source) as u32;
        let distance = work.costs[k].saturating_add(delta.saturating_mul(delta));
        data[index] = if distance >= cutoff_u32 { 255 } else { 0 };
        index += stride;
    }
}

/// Op-owned buffers of the Rayon L2 passes: the transposed plane the column
/// pass runs on, and pooled per-task envelope buffers.
#[derive(Default)]
pub(crate) struct L2Columns {
    transposed: Option<FrameLease>,
    work: WorkerScratchPool<ColumnBuffers>,
    /// The serial pass's strip of [`L2_STRIP_COLUMNS`] copied columns.
    strip: Vec<u8>,
    /// The lane column pass's envelope stacks.
    lane_stacks: LaneStacks,
}

/// Columns the serial column pass copies out at once: one register-wide
/// load per row, and a strip of a few hundred rows stays in the L1 data
/// cache of in-order and wide cores alike.
const L2_STRIP_COLUMNS: usize = 16;

/// One task's lower-envelope buffers for columns of `height` rows.
#[derive(Default)]
pub(crate) struct ColumnBuffers {
    envelope: Vec<usize>,
    starts: Vec<i64>,
    costs: Vec<u32>,
}

impl ColumnBuffers {
    /// The buffers sized for `height`, as the serial pass slices them. The
    /// passes write every entry they read, so stale contents never leak.
    fn work(&mut self, height: usize) -> SquaredDistanceColumnWork<'_> {
        self.envelope.resize(height, 0);
        self.starts.resize(height.saturating_add(1), 0);
        self.costs.resize(height, 0);
        SquaredDistanceColumnWork {
            envelope: &mut self.envelope,
            starts: &mut self.starts,
            costs: &mut self.costs,
        }
    }
}

impl L2Columns {
    pub(crate) fn capacity_bytes(&self) -> usize {
        let plane = self.transposed.as_ref().map_or(0, |frame| {
            frame.planes().iter().map(|plane| plane.data().len()).sum()
        });
        plane
            + self.strip.capacity()
            + self.lane_stacks.capacity_bytes()
            + self.work.retained_bytes(|buffers| {
                buffers.envelope.capacity() * core::mem::size_of::<usize>()
                    + buffers.starts.capacity() * core::mem::size_of::<i64>()
                    + buffers.costs.capacity() * core::mem::size_of::<u32>()
            })
    }

    /// Whether the automatic scheduler runs a `width x height` mask on Rayon.
    pub(crate) fn applies(width: usize, height: usize) -> bool {
        row_execution::auto_prefers_rayon(height, width.saturating_mul(height))
    }

    /// Runs `column` over every column of `mask` on the row executor: the
    /// columns are gathered into the rows of the op-owned transposed plane,
    /// transformed there (a contiguous column, stride 1), and scattered
    /// back. Each column's transform only reads its own column, so the
    /// result is the serial column pass's.
    pub(crate) fn run(
        &mut self,
        mask: &mut MaskFrame,
        column: impl Fn(&mut [u8], SquaredDistanceColumnWork<'_>) + Sync,
    ) -> EidosResult<ExecutionSummary> {
        let shape = mask.as_frame().plane_shape(0)?;
        let (width, height, stride) = (shape.row_bytes, shape.height, shape.stride);
        let fits = self.transposed.as_ref().is_some_and(|frame| {
            let descriptor = frame.descriptor();
            descriptor.width as usize == height && descriptor.height as usize == width
        });
        if !fits {
            self.transposed = None;
            self.transposed = Some(eidos_frame::allocate(
                eidos_core::FourCc::R8,
                dimension(height)?,
                dimension(width)?,
            )?);
        }
        let transposed = self
            .transposed
            .as_mut()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "L2 transposed plane is missing",
            })?;
        let pool = &self.work;
        // Bands of one register width of rows let each task move whole
        // register tiles: the gather and scatter run as `U8x::transpose_tile`
        // (per-byte strided copies only at the frame's ragged edges).
        let lanes = crate::luma_vector::lanes();
        let mut executor = {
            let planes = mask.as_frame().planes();
            let data = planes
                .first()
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "distance transform mask has no plane",
                })?
                .data();
            ExecutionSummary::from(row_execution::for_each_visible_band_mut_with_state(
                transposed,
                0,
                lanes,
                || {
                    pool.take_for_task(
                        || {
                            let mut buffers = ColumnBuffers::default();
                            buffers.work(height);
                            buffers
                        },
                        |_| true,
                    )
                },
                |buffers, x0, mut band| {
                    let (count, band_stride) = (band.len(), band.stride());
                    let band_data = band.data_mut();
                    dispatch(Transpose {
                        src: data,
                        src_first: x0,
                        src_stride: stride,
                        src_rows: height,
                        dst: band_data,
                        dst_stride: band_stride,
                        dst_rows: count,
                    });
                    for row in 0..count {
                        let column_row = &mut band_data[row * band_stride..][..height];
                        column(column_row, buffers.work(height));
                    }
                    Ok(())
                },
            )?)
        };
        let transposed_shape = transposed.plane_shape(0)?;
        let planes = transposed.planes();
        let columns = planes
            .first()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "L2 transposed plane is missing",
            })?
            .data();
        let columns_stride = transposed_shape.stride;
        executor.merge(row_execution::for_each_visible_band_mut_with_state(
            mask.as_frame_mut(),
            0,
            lanes,
            || (),
            |(), y0, mut band| {
                let (count, band_stride) = (band.len(), band.stride());
                dispatch(Transpose {
                    src: columns,
                    src_first: y0,
                    src_stride: columns_stride,
                    src_rows: width,
                    dst: band.data_mut(),
                    dst_stride: band_stride,
                    dst_rows: count,
                });
                Ok(())
            },
        )?);
        Ok(executor)
    }
}

/// Runs `column` over every column of the `width x height` plane `data`
/// (rows `stride` apart) on this thread. Strips of [`L2_STRIP_COLUMNS`]
/// columns are copied row by row into `strip` (rows `L2_STRIP_COLUMNS`
/// apart, small enough to stay in the data cache), and `column(strip,
/// count, strip_stride)` transforms its `count` columns there before the
/// strip is copied back. The column pass walking the
/// plane `stride` apart missed the data cache on nearly every row; a strip
/// reads each cache line of its columns once. Each column's transform only
/// reads its own column, so the result is the strided pass's.
fn l2_serial_strips(
    strip: &mut Vec<u8>,
    data: &mut [u8],
    stride: usize,
    width: usize,
    height: usize,
    mut column: impl FnMut(&mut [u8], usize, usize),
) {
    strip.resize(L2_STRIP_COLUMNS * height, 0);
    let strip = &mut strip[..];
    for x0 in (0..width).step_by(L2_STRIP_COLUMNS) {
        let count = (width - x0).min(L2_STRIP_COLUMNS);
        // A whole strip copies a constant length (one register move per
        // row, not a `memcpy` call); only the last strip may be narrower.
        if count == L2_STRIP_COLUMNS {
            copy_strip(data, stride, x0, height, strip, true);
        } else {
            copy_strip_tail(data, stride, x0, count, height, strip, true);
        }
        column(strip, count, L2_STRIP_COLUMNS);
        if count == L2_STRIP_COLUMNS {
            copy_strip(data, stride, x0, height, strip, false);
        } else {
            copy_strip_tail(data, stride, x0, count, height, strip, false);
        }
    }
}

/// Copies the [`L2_STRIP_COLUMNS`] columns from `x0` of `height` rows of
/// `data` (rows `stride` apart) into `strip` (rows `L2_STRIP_COLUMNS`
/// apart) when `into_strip`, else back.
#[inline(always)]
fn copy_strip(
    data: &mut [u8],
    stride: usize,
    x0: usize,
    height: usize,
    strip: &mut [u8],
    into_strip: bool,
) {
    let strip = &mut strip[..height * L2_STRIP_COLUMNS];
    let rows = data[x0..].chunks_mut(stride);
    for (row, strip_row) in rows.zip(strip.chunks_exact_mut(L2_STRIP_COLUMNS)) {
        let row: &mut [u8; L2_STRIP_COLUMNS] = (&mut row[..L2_STRIP_COLUMNS])
            .try_into()
            .expect("a slice of L2_STRIP_COLUMNS bytes");
        let strip_row: &mut [u8; L2_STRIP_COLUMNS] = strip_row
            .try_into()
            .expect("chunks_exact yields L2_STRIP_COLUMNS bytes");
        if into_strip {
            *strip_row = *row;
        } else {
            *row = *strip_row;
        }
    }
}

/// [`copy_strip`] for the last, narrower strip of `count` columns.
fn copy_strip_tail(
    data: &mut [u8],
    stride: usize,
    x0: usize,
    count: usize,
    height: usize,
    strip: &mut [u8],
    into_strip: bool,
) {
    let strip = &mut strip[..height * L2_STRIP_COLUMNS];
    for (y, strip_row) in strip.chunks_exact_mut(L2_STRIP_COLUMNS).enumerate() {
        let row = &mut data[y * stride + x0..][..count];
        if into_strip {
            strip_row[..count].copy_from_slice(row);
        } else {
            row.copy_from_slice(&strip_row[..count]);
        }
    }
}

/// Writes columns `src_first..src_first + dst_rows` of the `src_rows` rows
/// of `src` as the rows of `dst`: byte `y` of `dst` row `j` is byte
/// `src_first + j` of `src` row `y`. Whole register tiles move with
/// [`U8x::transpose_tile`]; a band narrower than a register and the rows
/// past the last whole tile copy byte by byte.
struct Transpose<'a> {
    src: &'a [u8],
    src_first: usize,
    src_stride: usize,
    src_rows: usize,
    dst: &'a mut [u8],
    dst_stride: usize,
    dst_rows: usize,
}

impl U8Kernel for Transpose<'_> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(self) {
        let lanes = V::LANES;
        let tiled = if self.dst_rows == lanes {
            self.src_rows / lanes * lanes
        } else {
            0
        };
        for y0 in (0..tiled).step_by(lanes) {
            V::transpose_tile(
                self.src,
                TileRows {
                    first: y0 * self.src_stride + self.src_first,
                    step: self.src_stride as isize,
                },
                self.dst,
                TileRows {
                    first: y0,
                    step: self.dst_stride as isize,
                },
            );
        }
        for j in 0..self.dst_rows {
            for y in tiled..self.src_rows {
                self.dst[j * self.dst_stride + y] =
                    self.src[y * self.src_stride + self.src_first + j];
            }
        }
    }
}

fn dimension(value: usize) -> EidosResult<u32> {
    u32::try_from(value).map_err(|_| EidosError::InvalidFrameDescriptor {
        reason: "L2 transposed plane dimension exceeds u32",
    })
}

/// [`distance_transform_l2`] on the row executor, or `None` when the
/// scheduler would stay serial.
pub(crate) fn distance_transform_l2_parallel(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    columns: &mut L2Columns,
) -> EidosResult<Option<ExecutionSummary>> {
    const OUTPUT_CAP: u16 = 255 * 255;
    let rows = src.as_frame().visible_rows(0)?;
    let (width, height) = (rows.row_bytes(), rows.len());
    if !L2Columns::applies(width, height) {
        return Ok(None);
    }
    let has_background = AtomicBool::new(false);
    let mut executor = ExecutionSummary::from(row_execution::for_each_visible_row_mut(
        dst.as_frame_mut(),
        0,
        |y, row| {
            let src_row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "distance transform source row is outside mask data",
            })?;
            if horizontal_binary_distance_row_u8(src_row.data(), width, &mut row[..width]) {
                has_background.store(true, Ordering::Relaxed);
            }
            Ok(())
        },
    )?);
    if has_background.into_inner() {
        executor.merge(columns.run(dst, |column, work| {
            squared_distance_transform_strided_u8_to_u8(column, 1, 0, height, work, OUTPUT_CAP);
        })?);
    }
    Ok(Some(executor))
}

/// The capped-u8 route of [`l2_distance_threshold_seeds`] on the row
/// executor, or `None` when the scheduler would stay serial or the cutoff
/// needs the u16 rows.
pub(crate) fn l2_distance_threshold_seeds_parallel(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    min_seed_distance: u8,
    columns: &mut L2Columns,
) -> EidosResult<Option<ExecutionSummary>> {
    let rows = src.as_frame().visible_rows(0)?;
    let (width, height) = (rows.row_bytes(), rows.len());
    let min_distance = min_seed_distance as u32;
    let squared_cutoff = min_distance
        .saturating_mul(min_distance)
        .saturating_sub(min_distance)
        .saturating_add(1)
        .min(u16::MAX as u32) as u16;
    if squared_cutoff > u8::MAX as u16 || !L2Columns::applies(width, height) {
        return Ok(None);
    }
    let capped_cutoff = squared_cutoff as u8;
    let has_background = AtomicBool::new(false);
    let mut executor = ExecutionSummary::from(row_execution::for_each_visible_row_mut(
        dst.as_frame_mut(),
        0,
        |y, row| {
            let src_row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "distance transform source row is outside mask data",
            })?;
            if horizontal_binary_squared_distance_row_capped_u8(
                src_row.data(),
                width,
                &mut row[..width],
                capped_cutoff,
            ) {
                has_background.store(true, Ordering::Relaxed);
            }
            Ok(())
        },
    )?);
    if !has_background.into_inner() || min_seed_distance == 0 {
        executor.merge(row_execution::for_each_visible_row_mut(
            dst.as_frame_mut(),
            0,
            |_, row| {
                row[..width].fill(255);
                Ok(())
            },
        )?);
        return Ok(Some(executor));
    }
    executor.merge(columns.run(dst, |column, work| {
        squared_distance_transform_strided_u8_to_threshold_mask(
            column,
            1,
            0,
            height,
            work,
            squared_cutoff,
        );
    })?);
    Ok(Some(executor))
}
