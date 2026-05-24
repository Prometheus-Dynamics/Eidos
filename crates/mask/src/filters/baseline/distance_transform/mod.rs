pub(crate) use super::*;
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
    if fill_constant_distance_output_if_trivial(rows, dst, width)? {
        return Ok(());
    }
    if distance_transform_l1_contiguous_u8(rows, dst, width, height)? {
        return Ok(());
    }
    let distances = scratch.named_bytes("distance-transform-l1-u8", width.saturating_mul(height));
    initialize_distance_buffer_u8(rows, width, height, distances)?;
    l1_forward_pass_u8(distances, width, height);
    l1_backward_pass_u8(distances, width, height);
    write_distance_buffer_u8(dst, width, distances)
}

pub(crate) fn distance_transform_l1_contiguous_u8(
    rows: eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    height: usize,
) -> EidosResult<bool> {
    let mut dst_planes = dst.as_frame_mut().planes_mut();
    let Some(mut dst_plane) = dst_planes.pop() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "distance transform destination has no mask plane",
        });
    };
    if dst_plane.stride() != width {
        return Ok(false);
    }
    let distances = dst_plane.data();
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
    if fill_constant_distance_output_if_trivial(rows, dst, width)? {
        return Ok(());
    }
    if distance_transform_chessboard_contiguous_u8(rows, dst, width, height)? {
        return Ok(());
    }
    let distances = scratch.named_u32s(
        "distance-transform-chessboard",
        width.saturating_mul(height),
    );
    initialize_distance_buffer(rows, width, height, distances, INF)?;

    chessboard_forward_pass(distances, width, height);
    chessboard_backward_pass(distances, width, height);
    write_distance_buffer(dst, width, distances)
}

pub(crate) fn distance_transform_chessboard_contiguous_u8(
    rows: eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    height: usize,
) -> EidosResult<bool> {
    let mut dst_planes = dst.as_frame_mut().planes_mut();
    let Some(mut dst_plane) = dst_planes.pop() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "distance transform destination has no mask plane",
        });
    };
    if dst_plane.stride() != width {
        return Ok(false);
    }
    let distances = dst_plane.data();
    initialize_distance_buffer_u8(rows, width, height, distances)?;
    chessboard_forward_pass_u8(distances, width, height);
    chessboard_backward_pass_u8(distances, width, height);
    Ok(true)
}

pub(crate) fn distance_transform_l2(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    const OUTPUT_CAP: u16 = 255 * 255;

    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;

    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    if fill_constant_distance_output_if_trivial(rows, dst, width)? {
        return Ok(());
    }
    let work_len = width.max(height);
    let mut has_background = false;
    let (_row_output, row_input, envelope, starts) =
        scratch.l2_row_work_buffers("distance-transform-l2-capped", work_len);
    let mut dst_planes = dst.as_frame_mut().planes_mut();
    let Some(mut dst_plane) = dst_planes.pop() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "distance transform destination has no mask plane",
        });
    };
    let dst_stride = dst_plane.stride();
    let dst_data = dst_plane.data();

    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "distance transform source row is outside mask data",
        })?;
        let horizontal_row = &mut dst_data[y * dst_stride..y * dst_stride + width];
        has_background |= horizontal_binary_distance_row_u8(row.data(), width, horizontal_row);
    }

    if !has_background {
        return Ok(());
    }

    for x in 0..width {
        squared_distance_transform_strided_u8_to_u8(
            dst_data,
            dst_stride,
            x,
            height,
            &mut envelope[..height],
            &mut starts[..height.saturating_add(1)],
            &mut row_input[..height],
            OUTPUT_CAP,
        );
    }
    Ok(())
}

// The first EDT dimension sees only binary costs, so nearest-seed distance is
// equivalent to the capped 1D lower-envelope result without building envelopes.
pub(crate) fn horizontal_binary_distance_row_u8(src: &[u8], width: usize, out: &mut [u8]) -> bool {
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

pub(crate) fn l1_forward_pass_u8(distances: &mut [u8], width: usize, height: usize) {
    if width == 0 || height == 0 {
        return;
    }
    for x in 1..width {
        distances[x] = distances[x].min(capped_distance_increment_u8(distances[x - 1]));
    }
    for y in 1..height {
        let row_start = y * width;
        let (before, row_and_after) = distances.split_at_mut(row_start);
        let prev = &before[row_start - width..row_start];
        let row = &mut row_and_after[..width];
        row[0] = row[0].min(capped_distance_increment_u8(prev[0]));
        for x in 1..width {
            let neighbor = row[x - 1].min(prev[x]);
            row[x] = row[x].min(capped_distance_increment_u8(neighbor));
        }
    }
}

pub(crate) fn l1_backward_pass_u8(distances: &mut [u8], width: usize, height: usize) {
    if width == 0 || height == 0 {
        return;
    }
    let bottom = (height - 1) * width;
    for x in (0..width.saturating_sub(1)).rev() {
        let index = bottom + x;
        distances[index] = distances[index].min(capped_distance_increment_u8(distances[index + 1]));
    }
    for y in (0..height.saturating_sub(1)).rev() {
        let row_start = y * width;
        let (_, row_and_after) = distances.split_at_mut(row_start);
        let (row, after) = row_and_after.split_at_mut(width);
        let next = &after[..width];
        if width > 1 {
            let x = width - 1;
            row[x] = row[x].min(capped_distance_increment_u8(next[x]));
            for x in (0..width - 1).rev() {
                let neighbor = row[x + 1].min(next[x]);
                row[x] = row[x].min(capped_distance_increment_u8(neighbor));
            }
        } else {
            row[0] = row[0].min(capped_distance_increment_u8(next[0]));
        }
    }
}

pub(crate) fn chessboard_forward_pass_u8(distances: &mut [u8], width: usize, height: usize) {
    if width == 0 || height == 0 {
        return;
    }
    for x in 1..width {
        distances[x] = distances[x].min(capped_distance_increment_u8(distances[x - 1]));
    }
    for y in 1..height {
        let row_start = y * width;
        let (before, row_and_after) = distances.split_at_mut(row_start);
        let prev = &before[row_start - width..row_start];
        let row = &mut row_and_after[..width];
        let neighbor = prev[0].min(prev[1.min(width - 1)]);
        row[0] = row[0].min(capped_distance_increment_u8(neighbor));
        for x in 1..width.saturating_sub(1) {
            let neighbor = row[x - 1].min(prev[x - 1]).min(prev[x]).min(prev[x + 1]);
            row[x] = row[x].min(capped_distance_increment_u8(neighbor));
        }
        if width > 1 {
            let x = width - 1;
            let neighbor = row[x - 1].min(prev[x - 1]).min(prev[x]);
            row[x] = row[x].min(capped_distance_increment_u8(neighbor));
        }
    }
}

pub(crate) fn chessboard_backward_pass_u8(distances: &mut [u8], width: usize, height: usize) {
    if width == 0 || height == 0 {
        return;
    }
    let bottom = (height - 1) * width;
    for x in (0..width.saturating_sub(1)).rev() {
        let index = bottom + x;
        distances[index] = distances[index].min(capped_distance_increment_u8(distances[index + 1]));
    }
    for y in (0..height.saturating_sub(1)).rev() {
        let row_start = y * width;
        let (_, row_and_after) = distances.split_at_mut(row_start);
        let (row, after) = row_and_after.split_at_mut(width);
        let next = &after[..width];
        if width > 1 {
            let x = width - 1;
            let neighbor = next[x].min(next[x - 1]);
            row[x] = row[x].min(capped_distance_increment_u8(neighbor));
        }
        for x in (1..width.saturating_sub(1)).rev() {
            let neighbor = row[x + 1].min(next[x - 1]).min(next[x]).min(next[x + 1]);
            row[x] = row[x].min(capped_distance_increment_u8(neighbor));
        }
        let neighbor = row[1.min(width - 1)]
            .min(next[0])
            .min(next[1.min(width - 1)]);
        row[0] = row[0].min(capped_distance_increment_u8(neighbor));
    }
}

pub(crate) fn l2_distance_threshold_seeds(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    min_seed_distance: u8,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    const INF: u32 = 1_000_000_000;

    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;

    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    if fill_constant_l2_seed_output_if_trivial(rows, dst, width, min_seed_distance)? {
        return Ok(());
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
    let mut dst_planes = dst.as_frame_mut().planes_mut();
    let Some(mut dst_plane) = dst_planes.pop() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "watershed seed destination has no mask plane",
        });
    };
    let dst_stride = dst_plane.stride();
    let dst_data = dst_plane.data();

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
            for x in 0..width {
                row_input[x] = if row.data()[x] == 0 {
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
        return Ok(());
    }

    for x in 0..width {
        squared_distance_transform_strided_u8_to_threshold_mask(
            dst_data,
            dst_stride,
            x,
            height,
            &mut envelope[..height],
            &mut starts[..height.saturating_add(1)],
            &mut row_input[..height],
            squared_cutoff,
        );
    }

    Ok(())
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

pub(crate) fn squared_distance_transform_strided_u8_to_u8(
    data: &mut [u8],
    stride: usize,
    x: usize,
    height: usize,
    envelope: &mut [usize],
    starts: &mut [i64],
    costs: &mut [u32],
    cap: u16,
) {
    if height == 0 {
        return;
    }
    let cap_u32 = cap as u32;
    let mut k = 0usize;
    let mut has_candidate = false;

    let mut index = x;
    for q in 0..height {
        let cost = SQUARED_U8[data[index] as usize];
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
        let mut s = distance_start_values(cost, q, costs[k], envelope[k]);
        while k > 0 && s <= starts[k] {
            k -= 1;
            s = distance_start_values(cost, q, costs[k], envelope[k]);
        }
        if s <= starts[k] {
            envelope[0] = q;
            costs[0] = cost;
            starts[0] = i64::MIN;
            starts[1] = i64::MAX;
            k = 0;
        } else {
            k += 1;
            envelope[k] = q;
            costs[k] = cost;
            starts[k] = s;
            starts[k + 1] = i64::MAX;
        }
    }

    if !has_candidate {
        for y in 0..height {
            data[y * stride + x] = 255;
        }
        return;
    }

    k = 0;
    let distance_table = rounded_l2_distance_table();
    let mut index = x;
    for q in 0..height {
        while starts[k + 1] <= q as i64 {
            k += 1;
        }
        let source = envelope[k];
        let delta = q.abs_diff(source) as u32;
        let distance = costs[k]
            .saturating_add(delta.saturating_mul(delta))
            .min(cap_u32);
        data[index] = if distance >= MAX_U8_DISTANCE_SQUARED {
            255
        } else {
            distance_table[distance as usize]
        };
        index += stride;
    }
}

pub(crate) fn squared_distance_transform_strided_u8_to_threshold_mask(
    data: &mut [u8],
    stride: usize,
    x: usize,
    height: usize,
    envelope: &mut [usize],
    starts: &mut [i64],
    costs: &mut [u32],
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
            envelope[0] = q;
            costs[0] = cost;
            starts[0] = i64::MIN;
            starts[1] = i64::MAX;
            has_candidate = true;
            continue;
        }
        let mut s = distance_start_values(cost, q, costs[k], envelope[k]);
        while k > 0 && s <= starts[k] {
            k -= 1;
            s = distance_start_values(cost, q, costs[k], envelope[k]);
        }
        if s <= starts[k] {
            envelope[0] = q;
            costs[0] = cost;
            starts[0] = i64::MIN;
            starts[1] = i64::MAX;
            k = 0;
        } else {
            k += 1;
            envelope[k] = q;
            costs[k] = cost;
            starts[k] = s;
            starts[k + 1] = i64::MAX;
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
        while starts[k + 1] <= q as i64 {
            k += 1;
        }
        let source = envelope[k];
        let delta = q.abs_diff(source) as u32;
        let distance = costs[k].saturating_add(delta.saturating_mul(delta));
        data[index] = if distance >= cutoff_u32 { 255 } else { 0 };
        index += stride;
    }
}

pub(crate) fn horizontal_binary_squared_distance_row_capped_u8(
    src: &[u8],
    width: usize,
    out: &mut [u8],
    cap: u8,
) -> bool {
    let src = &src[..width];
    if src.iter().all(|&pixel| pixel != 0) {
        out[..width].fill(cap);
        return false;
    }
    if src.iter().all(|&pixel| pixel == 0) {
        out[..width].fill(0);
        return true;
    }

    let mut has_background = false;
    let mut distance = u16::from(cap);
    for x in 0..width {
        if src[x] == 0 {
            distance = 0;
            has_background = true;
        } else if distance < u16::from(cap) {
            distance += 1;
        }
        out[x] = capped_square_u8(distance, cap);
    }

    distance = u16::from(cap);
    for x in (0..width).rev() {
        if src[x] == 0 {
            distance = 0;
        } else if distance < u16::from(cap) {
            distance += 1;
        }
        out[x] = out[x].min(capped_square_u8(distance, cap));
    }
    has_background
}

#[inline(always)]
pub(crate) fn capped_square_u8(distance: u16, cap: u8) -> u8 {
    distance.saturating_mul(distance).min(u16::from(cap)) as u8
}

pub(crate) fn distance_start(input: &[u32], q: usize, source: usize) -> i64 {
    distance_start_values(input[q], q, input[source], source)
}

pub(crate) fn distance_start_values(
    q_value: u32,
    q: usize,
    source_value: u32,
    source: usize,
) -> i64 {
    let q_i = q as i64;
    let source_i = source as i64;
    let q_value = q_value as i64 + q_i * q_i;
    let source_value = source_value as i64 + source_i * source_i;
    let numerator = q_value - source_value;
    let denominator = 2 * (q_i - source_i);
    div_floor_i64(numerator, denominator) + 1
}

pub(crate) fn div_floor_i64(numerator: i64, denominator: i64) -> i64 {
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    if remainder != 0 && ((remainder < 0) != (denominator < 0)) {
        quotient - 1
    } else {
        quotient
    }
}

pub(crate) fn rounded_l2_distance_table() -> &'static [u8; 255 * 255] {
    static TABLE: std::sync::OnceLock<[u8; 255 * 255]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = [0; 255 * 255];
        for (squared, distance) in table.iter_mut().enumerate() {
            *distance = (squared as f32).sqrt().round().min(255.0) as u8;
        }
        table
    })
}

const MAX_U8_DISTANCE_SQUARED: u32 = 255 * 255;
const SQUARED_U8: [u32; 256] = squared_u8_table();

const fn squared_u8_table() -> [u32; 256] {
    let mut table = [0; 256];
    let mut value = 0;
    while value < 256 {
        table[value] = (value as u32) * (value as u32);
        value += 1;
    }
    table
}

#[inline]
pub(crate) fn capped_distance_increment(distance: u32) -> u32 {
    if distance < 255 { distance + 1 } else { 255 }
}

#[inline]
pub(crate) fn capped_distance_increment_u8(distance: u8) -> u8 {
    distance.saturating_add(1)
}

pub(crate) fn fill_constant_distance_output_if_trivial(
    rows: eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
) -> EidosResult<bool> {
    let Some((has_background, _has_foreground)) = constant_mask_occupancy(
        rows,
        width,
        "distance transform source row is outside mask data",
    )?
    else {
        return Ok(false);
    };

    let fill = if has_background { 0 } else { 255 };
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|_, mut row| {
        row.data()[..width].fill(fill);
    });
    Ok(true)
}

pub(crate) fn fill_constant_l2_seed_output_if_trivial(
    rows: eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    min_seed_distance: u8,
) -> EidosResult<bool> {
    let Some((has_background, _has_foreground)) = constant_mask_occupancy(
        rows,
        width,
        "watershed seed source row is outside mask data",
    )?
    else {
        return Ok(false);
    };

    let fill = if !has_background || min_seed_distance == 0 {
        255
    } else {
        0
    };
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|_, mut row| {
        row.data()[..width].fill(fill);
    });
    Ok(true)
}

fn constant_mask_occupancy(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    error_reason: &'static str,
) -> EidosResult<Option<(bool, bool)>> {
    let mut has_background = false;
    let mut has_foreground = false;
    for y in 0..rows.len() {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: error_reason,
        })?;
        let data = &row.data()[..width];
        if data.is_empty() {
            continue;
        }
        if data[0] == 0 {
            has_background = true;
            if !has_foreground && !eidos_frame::row_all_zero_u8(data, width) {
                has_foreground = true;
            }
        } else {
            has_foreground = true;
            if !has_background && !eidos_frame::row_all_nonzero_u8(data, width) {
                has_background = true;
            }
        }
        if has_background && has_foreground {
            return Ok(None);
        }
    }
    Ok(Some((has_background, has_foreground)))
}

pub(crate) fn initialize_distance_buffer(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    distances: &mut [u32],
    foreground_value: u32,
) -> EidosResult<()> {
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "distance transform source row is outside mask data",
        })?;
        for x in 0..width {
            distances[y * width + x] = if row.data()[x] == 0 {
                0
            } else {
                foreground_value
            };
        }
    }
    Ok(())
}

pub(crate) fn initialize_distance_buffer_u8(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    distances: &mut [u8],
) -> EidosResult<()> {
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "distance transform source row is outside mask data",
        })?;
        let dst = &mut distances[y * width..(y + 1) * width];
        for (dst, &src) in dst.iter_mut().zip(row.data()[..width].iter()) {
            *dst = if src == 0 { 0 } else { 255 };
        }
    }
    Ok(())
}

pub(crate) fn write_distance_buffer(
    dst: &mut MaskFrame,
    width: usize,
    distances: &[u32],
) -> EidosResult<()> {
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            row.data()[x] = distances[y * width + x].min(255) as u8;
        }
    });
    Ok(())
}

pub(crate) fn write_distance_buffer_u8(
    dst: &mut MaskFrame,
    width: usize,
    distances: &[u8],
) -> EidosResult<()> {
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        let src = &distances[y * width..(y + 1) * width];
        row.data()[..width].copy_from_slice(src);
    });
    Ok(())
}
