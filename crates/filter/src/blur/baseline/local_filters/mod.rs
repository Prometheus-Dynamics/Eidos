pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

mod extrema;
use extrema::*;

const LOCAL_5X5_RING_ROWS: usize = 6;
const LOCAL_5X5_ROW_ALIGNMENT: usize = 64;

/// Fixed-width rows whose visible starts are cache-line aligned.
///
/// The extra prefix lets this stay entirely in safe Rust even though `Vec<u8>`
/// does not promise cache-line alignment. Padding each row is important for
/// widths such as 2160: tightly packing those rows would shift every other
/// 256-bit vertical load by 16 bytes and make it cross cache-line boundaries.
struct AlignedRowRing {
    storage: Vec<u8>,
    aligned_offset: usize,
    row_stride: usize,
    width: usize,
}

impl AlignedRowRing {
    fn new(width: usize, rows: usize, enabled: bool) -> Self {
        if !enabled || width == 0 || rows == 0 {
            return Self {
                storage: Vec::new(),
                aligned_offset: 0,
                row_stride: 0,
                width,
            };
        }

        let row_stride = width
            .div_ceil(LOCAL_5X5_ROW_ALIGNMENT)
            .saturating_mul(LOCAL_5X5_ROW_ALIGNMENT);
        let visible_span = row_stride.saturating_mul(rows);
        let storage = vec![0; visible_span.saturating_add(LOCAL_5X5_ROW_ALIGNMENT - 1)];
        let address = storage.as_ptr() as usize;
        let aligned_offset = address.wrapping_neg() & (LOCAL_5X5_ROW_ALIGNMENT - 1);
        debug_assert!(aligned_offset.saturating_add(visible_span) <= storage.len());
        debug_assert_eq!(
            (address + aligned_offset) & (LOCAL_5X5_ROW_ALIGNMENT - 1),
            0
        );

        Self {
            storage,
            aligned_offset,
            row_stride,
            width,
        }
    }

    fn required_capacity_bytes(width: usize, rows: usize, enabled: bool) -> usize {
        if !enabled || width == 0 || rows == 0 {
            return 0;
        }
        width
            .div_ceil(LOCAL_5X5_ROW_ALIGNMENT)
            .saturating_mul(LOCAL_5X5_ROW_ALIGNMENT)
            .saturating_mul(rows)
            .saturating_add(LOCAL_5X5_ROW_ALIGNMENT - 1)
    }

    fn is_empty(&self) -> bool {
        self.storage.is_empty()
    }

    fn row(&self, slot: usize) -> &[u8] {
        let start = self
            .aligned_offset
            .saturating_add(slot.saturating_mul(self.row_stride));
        self.storage
            .get(start..start.saturating_add(self.width))
            .expect("validated aligned local 5x5 scratch row")
    }

    fn row_mut(&mut self, slot: usize) -> &mut [u8] {
        let start = self
            .aligned_offset
            .saturating_add(slot.saturating_mul(self.row_stride));
        self.storage
            .get_mut(start..start.saturating_add(self.width))
            .expect("validated aligned local 5x5 scratch row")
    }

    #[cfg(test)]
    fn rows_are_aligned(&self, rows: usize) -> bool {
        self.is_empty()
            || (0..rows)
                .all(|slot| (self.row(slot).as_ptr() as usize) & (LOCAL_5X5_ROW_ALIGNMENT - 1) == 0)
    }
}

/// Worker-local scratch for the paired 5x5 extrema kernel.
pub(crate) struct Local5x5RowScratch {
    horizontal_min: AlignedRowRing,
    horizontal_max: AlignedRowRing,
    horizontal_tags: Vec<usize>,
    luma_ring: Vec<u8>,
    luma_tags: Vec<usize>,
    next_pair_y: Option<usize>,
    prepared_last_y: usize,
    /// Whether horizontal taps shift in from two loads (see
    /// [`extrema::shift_taps_route`]).
    shift_taps: bool,
    #[cfg(test)]
    horizontal_rows_populated: usize,
}

impl Local5x5RowScratch {
    pub(crate) fn new(width: usize, mode: LocalFilterMode, source: LumaSourceKind) -> Self {
        let row_elements = width.saturating_mul(LOCAL_5X5_RING_ROWS);
        let needs_min = matches!(mode, LocalFilterMode::Min | LocalFilterMode::Range);
        let needs_max = matches!(mode, LocalFilterMode::Max | LocalFilterMode::Range);
        let derived = matches!(
            source,
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
        );
        Self {
            horizontal_min: AlignedRowRing::new(width, LOCAL_5X5_RING_ROWS, needs_min),
            horizontal_max: AlignedRowRing::new(width, LOCAL_5X5_RING_ROWS, needs_max),
            horizontal_tags: vec![usize::MAX; LOCAL_5X5_RING_ROWS],
            luma_ring: vec![0; row_elements.saturating_mul(usize::from(derived))],
            luma_tags: vec![usize::MAX; LOCAL_5X5_RING_ROWS.saturating_mul(usize::from(derived))],
            next_pair_y: None,
            prepared_last_y: 0,
            shift_taps: extrema::shift_taps_route(),
            #[cfg(test)]
            horizontal_rows_populated: 0,
        }
    }

    #[cfg(test)]
    pub(crate) fn horizontal_rows_populated(&self) -> usize {
        self.horizontal_rows_populated
    }

    #[cfg(test)]
    pub(crate) fn horizontal_rows_are_aligned(&self) -> bool {
        self.horizontal_min.rows_are_aligned(LOCAL_5X5_RING_ROWS)
            && self.horizontal_max.rows_are_aligned(LOCAL_5X5_RING_ROWS)
    }

    pub(crate) fn required_capacity_bytes(
        width: usize,
        mode: LocalFilterMode,
        source: LumaSourceKind,
    ) -> usize {
        let horizontal_planes = match mode {
            LocalFilterMode::Min | LocalFilterMode::Max => 1usize,
            LocalFilterMode::Range => 2,
            LocalFilterMode::Mean | LocalFilterMode::Median | LocalFilterMode::Rank { .. } => 0,
        };
        let derived = usize::from(matches!(
            source,
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
        ));
        AlignedRowRing::required_capacity_bytes(width, LOCAL_5X5_RING_ROWS, horizontal_planes >= 1)
            .saturating_add(AlignedRowRing::required_capacity_bytes(
                width,
                LOCAL_5X5_RING_ROWS,
                horizontal_planes >= 2,
            ))
            .saturating_add(
                width
                    .saturating_mul(LOCAL_5X5_RING_ROWS)
                    .saturating_mul(derived),
            )
            .saturating_add(
                LOCAL_5X5_RING_ROWS
                    .saturating_mul(1usize.saturating_add(derived))
                    .saturating_mul(core::mem::size_of::<usize>()),
            )
    }
}

/// Processes one local-filter output row without shared mutable state.
pub(crate) fn local_filter_independent_row(
    config: LocalFilterConfig,
    src: &LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if config.radius == 0 {
        if config.mode == LocalFilterMode::Range {
            eidos_frame::fill_u8_row(width, dst, 0);
            return Ok(());
        }
        return src.row(y)?.copy_luma_to(&mut dst[..width]).map(|_| ());
    }

    if config.radius == 1 && config.border == BorderMode::Clamp {
        let y0 = y.saturating_sub(1);
        let y2 = (y + 1).min(height.saturating_sub(1));
        let row0 = src.row(y0)?;
        let row1 = src.row(y)?;
        let row2 = src.row(y2)?;
        if config.mode == LocalFilterMode::Median
            && matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
        {
            median_3x3_filter_row(row0.data(), row1.data(), row2.data(), width, dst);
            return Ok(());
        }
        for (x, out) in dst.iter_mut().enumerate().take(width) {
            let x0 = x.saturating_sub(1);
            let x2 = (x + 1).min(width.saturating_sub(1));
            *out = local_filter_value_3x3(config.mode, luma_3x3(row0, row1, row2, x0, x, x2)?);
        }
        return Ok(());
    }

    match config.mode {
        LocalFilterMode::Median | LocalFilterMode::Rank { .. } => {
            local_rank_histogram_row(config, src, y, dst)
        }
        LocalFilterMode::Min
        | LocalFilterMode::Max
        | LocalFilterMode::Mean
        | LocalFilterMode::Range => local_direct_row(config, src, y, dst),
    }
}

pub(crate) fn local_filter_5x5_min_max_range_row_pair(
    mode: LocalFilterMode,
    src: &LumaRows<'_>,
    y: usize,
    first_dst: &mut [u8],
    second_dst: Option<&mut [u8]>,
    scratch: &mut Local5x5RowScratch,
) -> EidosResult<()> {
    let ys = local_5x5_pair_source_rows(src.len(), y);
    let last_y = ys[if second_dst.is_some() { 5 } else { 4 }];
    prepare_local_5x5_scratch_horizontal_rows(src, src.width(), y, ys[0], last_y, scratch)?;
    match mode {
        LocalFilterMode::Min => {
            write_local_5x5_ring_rows::<MIN>(scratch, ys, first_dst, second_dst)
        }
        LocalFilterMode::Max => {
            write_local_5x5_ring_rows::<MAX>(scratch, ys, first_dst, second_dst)
        }
        LocalFilterMode::Range => {
            write_local_5x5_ring_rows::<RANGE>(scratch, ys, first_dst, second_dst)
        }
        LocalFilterMode::Mean | LocalFilterMode::Median | LocalFilterMode::Rank { .. } => {
            unreachable!()
        }
    }
    Ok(())
}

/// Direct-luma Min/Max row-pair path with source and operation dispatch
/// resolved once by the facade.
///
/// `FIND_MAX = false` selects Min and `FIND_MAX = true` selects Max. Keeping
/// that choice const-generic lets the worker callback contain only the chosen
/// horizontal ring and vertical writer; Native and NV12 both expose their
/// luma plane directly through `LumaRows`.
pub(crate) fn local_filter_5x5_native_extrema_row_pair<const FIND_MAX: bool>(
    src: &LumaRows<'_>,
    y: usize,
    first_dst: &mut [u8],
    second_dst: Option<&mut [u8]>,
    scratch: &mut Local5x5RowScratch,
) -> EidosResult<()> {
    debug_assert!(matches!(
        src.kind(),
        LumaSourceKind::Native | LumaSourceKind::Nv12
    ));
    let width = src.width();
    debug_assert!(
        width == 0
            || scratch.horizontal_min.is_empty() == FIND_MAX
                && scratch.horizontal_max.is_empty() != FIND_MAX
    );
    let ys = local_5x5_pair_source_rows(src.len(), y);
    let last_y = ys[if second_dst.is_some() { 5 } else { 4 }];
    prepare_local_5x5_native_extrema_horizontal_rows::<FIND_MAX>(
        src, width, y, ys[0], last_y, scratch,
    )?;
    if FIND_MAX {
        write_local_5x5_ring_rows::<MAX>(scratch, ys, first_dst, second_dst);
    } else {
        write_local_5x5_ring_rows::<MIN>(scratch, ys, first_dst, second_dst);
    }
    Ok(())
}

/// Clamped source rows `y - 2..=y + 3` of an output-row pair at `y`.
fn local_5x5_pair_source_rows(height: usize, y: usize) -> [usize; LOCAL_5X5_RING_ROWS] {
    let last = height.saturating_sub(1);
    [
        y.saturating_sub(2),
        y.saturating_sub(1),
        y,
        (y + 1).min(last),
        (y + 2).min(last),
        (y + 3).min(last),
    ]
}

/// Writes output row `ys[2]` and, for a pair, the row after it from the
/// horizontal rings.
fn write_local_5x5_ring_rows<const MODE: u8>(
    scratch: &Local5x5RowScratch,
    ys: [usize; LOCAL_5X5_RING_ROWS],
    first_dst: &mut [u8],
    second_dst: Option<&mut [u8]>,
) {
    let min_ring = if MODE == MAX {
        &scratch.horizontal_max
    } else {
        &scratch.horizontal_min
    };
    let max_ring = if MODE == MIN {
        &scratch.horizontal_min
    } else {
        &scratch.horizontal_max
    };
    write_local_5x5_rows::<MODE>(
        ys.map(|yy| min_ring.row(yy % LOCAL_5X5_RING_ROWS)),
        ys.map(|yy| max_ring.row(yy % LOCAL_5X5_RING_ROWS)),
        min_ring.width,
        first_dst,
        second_dst,
    );
}

/// Advances the worker-local six-row ring for an adjacent output-row pair.
///
/// Serial execution visits `y` in steps of two, so after the first call only
/// the zero, one, or two newly exposed source rows need horizontal filtering.
/// Rayon can initialize a worker in the middle of the frame or later reuse its
/// state for a non-adjacent band; that discontinuity takes the reset branch and
/// validates the unique required source-row range against the ring tags.
#[inline]
fn prepare_local_5x5_scratch_horizontal_rows(
    src: &LumaRows<'_>,
    width: usize,
    pair_y: usize,
    first_y: usize,
    last_y: usize,
    scratch: &mut Local5x5RowScratch,
) -> EidosResult<()> {
    prepare_local_5x5_horizontal_rows(pair_y, first_y, last_y, scratch, |y, scratch| {
        ensure_local_5x5_scratch_horizontal_row(src, width, y, scratch)
    })
}

#[inline]
fn prepare_local_5x5_native_extrema_horizontal_rows<const FIND_MAX: bool>(
    src: &LumaRows<'_>,
    width: usize,
    pair_y: usize,
    first_y: usize,
    last_y: usize,
    scratch: &mut Local5x5RowScratch,
) -> EidosResult<()> {
    prepare_local_5x5_horizontal_rows(pair_y, first_y, last_y, scratch, |y, scratch| {
        ensure_local_5x5_native_extrema_horizontal_row::<FIND_MAX>(src, width, y, scratch)
    })
}

#[inline]
fn prepare_local_5x5_horizontal_rows<Ensure>(
    pair_y: usize,
    first_y: usize,
    last_y: usize,
    scratch: &mut Local5x5RowScratch,
    mut ensure: Ensure,
) -> EidosResult<()>
where
    Ensure: FnMut(usize, &mut Local5x5RowScratch) -> EidosResult<()>,
{
    debug_assert!(first_y <= last_y);
    let refill_first = if scratch.next_pair_y == Some(pair_y) {
        scratch.prepared_last_y.saturating_add(1).max(first_y)
    } else {
        first_y
    };
    if refill_first <= last_y {
        for y in refill_first..=last_y {
            ensure(y, scratch)?;
        }
    }
    scratch.prepared_last_y = last_y;
    scratch.next_pair_y = pair_y.checked_add(2);
    Ok(())
}

#[inline(always)]
fn ensure_local_5x5_native_extrema_horizontal_row<const FIND_MAX: bool>(
    src: &LumaRows<'_>,
    width: usize,
    y: usize,
    scratch: &mut Local5x5RowScratch,
) -> EidosResult<()> {
    let slot = y % LOCAL_5X5_RING_ROWS;
    if scratch.horizontal_tags[slot] == y {
        return Ok(());
    }
    populate_local_5x5_native_extrema_horizontal_row::<FIND_MAX>(src, width, y, slot, scratch)
}

#[inline(never)]
fn populate_local_5x5_native_extrema_horizontal_row<const FIND_MAX: bool>(
    src: &LumaRows<'_>,
    width: usize,
    y: usize,
    slot: usize,
    scratch: &mut Local5x5RowScratch,
) -> EidosResult<()> {
    let row = src.row(y)?;
    if row.data().len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "native luma row is shorter than visible width",
        });
    }
    let shift = scratch.shift_taps;
    if FIND_MAX {
        let max = scratch.horizontal_max.row_mut(slot);
        horizontal_5x5_extrema_row::<MAX>(row.data(), width, &mut [], max, shift)?;
    } else {
        let min = scratch.horizontal_min.row_mut(slot);
        horizontal_5x5_extrema_row::<MIN>(row.data(), width, min, &mut [], shift)?;
    }
    scratch.horizontal_tags[slot] = y;
    #[cfg(test)]
    {
        scratch.horizontal_rows_populated += 1;
    }
    Ok(())
}

#[inline(always)]
fn ensure_local_5x5_scratch_horizontal_row(
    src: &LumaRows<'_>,
    width: usize,
    y: usize,
    scratch: &mut Local5x5RowScratch,
) -> EidosResult<()> {
    let slot = y % LOCAL_5X5_RING_ROWS;
    if scratch.horizontal_tags[slot] == y {
        return Ok(());
    }
    populate_local_5x5_scratch_horizontal_row(src, width, y, slot, scratch)
}

#[inline(never)]
fn populate_local_5x5_scratch_horizontal_row(
    src: &LumaRows<'_>,
    width: usize,
    y: usize,
    slot: usize,
    scratch: &mut Local5x5RowScratch,
) -> EidosResult<()> {
    let shift = scratch.shift_taps;
    let source = match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let row = src.row(y)?;
            if row.data().len() < width {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "native luma row is shorter than visible width",
                });
            }
            row.data()
        }
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            ensure_derived_luma_ring_row(
                src,
                width,
                y,
                &mut scratch.luma_ring,
                &mut scratch.luma_tags,
            )?;
            derived_luma_ring_row(&scratch.luma_ring, width, y, LOCAL_5X5_RING_ROWS)
        }
    };
    match (
        !scratch.horizontal_min.is_empty(),
        !scratch.horizontal_max.is_empty(),
    ) {
        (true, true) => {
            let min = scratch.horizontal_min.row_mut(slot);
            let max = scratch.horizontal_max.row_mut(slot);
            horizontal_5x5_extrema_row::<RANGE>(source, width, min, max, shift)?;
        }
        (true, false) => {
            let min = scratch.horizontal_min.row_mut(slot);
            horizontal_5x5_extrema_row::<MIN>(source, width, min, &mut [], shift)?;
        }
        (false, true) => {
            let max = scratch.horizontal_max.row_mut(slot);
            horizontal_5x5_extrema_row::<MAX>(source, width, &mut [], max, shift)?;
        }
        (false, false) => unreachable!(),
    }
    scratch.horizontal_tags[slot] = y;
    #[cfg(test)]
    {
        scratch.horizontal_rows_populated += 1;
    }
    Ok(())
}

fn local_direct_row(
    config: LocalFilterConfig,
    src: &LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    for (x, out) in dst.iter_mut().enumerate().take(width) {
        let mut min = u8::MAX;
        let mut max = u8::MIN;
        let mut sum = 0u32;
        let mut count = 0u32;
        for yy in y as i32 - radius..=y as i32 + radius {
            for xx in x as i32 - radius..=x as i32 + radius {
                let value = sample_luma(config.border, src, width, height, xx, yy)?;
                min = min.min(value);
                max = max.max(value);
                sum = sum.saturating_add(u32::from(value));
                count = count.saturating_add(1);
            }
        }
        *out = match config.mode {
            LocalFilterMode::Min => min,
            LocalFilterMode::Max => max,
            LocalFilterMode::Mean => ((sum + count / 2) / count.max(1)).min(255) as u8,
            LocalFilterMode::Range => max.saturating_sub(min),
            LocalFilterMode::Median | LocalFilterMode::Rank { .. } => unreachable!(),
        };
    }
    Ok(())
}

fn local_rank_histogram_row(
    config: LocalFilterConfig,
    src: &LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let window_len = diameter.saturating_mul(diameter);
    let target_rank = match config.mode {
        LocalFilterMode::Median => window_len / 2,
        LocalFilterMode::Rank { rank } => {
            (usize::from(rank).saturating_mul(window_len.saturating_sub(1)) + 50) / 100
        }
        LocalFilterMode::Min
        | LocalFilterMode::Max
        | LocalFilterMode::Mean
        | LocalFilterMode::Range => unreachable!(),
    };
    let mut histogram = [0u32; 256];

    if config.border == BorderMode::Clamp {
        for yy in y as i32 - radius..=y as i32 + radius {
            for xx in -radius..=radius {
                let value = sample_luma(BorderMode::Clamp, src, width, height, xx, yy)?;
                histogram[value as usize] = histogram[value as usize].saturating_add(1);
            }
        }
        let (mut rank, mut below) = tracked_rank_from_histogram(&histogram, target_rank);
        for (x, out) in dst.iter_mut().enumerate().take(width) {
            *out = rank;
            if x + 1 == width {
                continue;
            }
            let remove_x = x as i32 - radius;
            let add_x = x as i32 + radius + 1;
            for yy in y as i32 - radius..=y as i32 + radius {
                let remove = sample_luma(BorderMode::Clamp, src, width, height, remove_x, yy)?;
                histogram[remove as usize] = histogram[remove as usize].saturating_sub(1);
                if remove < rank {
                    below = below.saturating_sub(1);
                }
                let add = sample_luma(BorderMode::Clamp, src, width, height, add_x, yy)?;
                histogram[add as usize] = histogram[add as usize].saturating_add(1);
                if add < rank {
                    below = below.saturating_add(1);
                }
            }
            rebalance_tracked_rank(&histogram, target_rank, &mut rank, &mut below);
        }
        return Ok(());
    }

    let mut touched_bins = [0u8; 256];
    for (x, out) in dst.iter_mut().enumerate().take(width) {
        let mut touched_len = 0usize;
        for yy in y as i32 - radius..=y as i32 + radius {
            for xx in x as i32 - radius..=x as i32 + radius {
                let value = sample_luma(config.border, src, width, height, xx, yy)?;
                let count = &mut histogram[value as usize];
                if *count == 0 {
                    touched_bins[touched_len] = value;
                    touched_len += 1;
                }
                *count = count.saturating_add(1);
            }
        }
        let touched = &mut touched_bins[..touched_len];
        if touched_len < 32 {
            touched.sort_unstable();
            *out = rank_from_touched_histogram(&histogram, touched, target_rank);
        } else {
            *out = rank_from_histogram(&histogram, target_rank);
        }
        for bin in touched.iter().copied() {
            histogram[bin as usize] = 0;
        }
    }
    Ok(())
}

fn tracked_rank_from_histogram(histogram: &[u32; 256], target_rank: usize) -> (u8, u32) {
    let mut seen = 0u32;
    for (value, count) in histogram.iter().copied().enumerate() {
        if seen.saturating_add(count) > target_rank as u32 {
            return (value as u8, seen);
        }
        seen = seen.saturating_add(count);
    }
    (255, seen.saturating_sub(histogram[255]))
}

fn rebalance_tracked_rank(
    histogram: &[u32; 256],
    target_rank: usize,
    rank: &mut u8,
    below: &mut u32,
) {
    let target_rank = target_rank as u32;
    while usize::from(*rank) < 255 && below.saturating_add(histogram[*rank as usize]) <= target_rank
    {
        *below = below.saturating_add(histogram[*rank as usize]);
        *rank += 1;
    }
    while *rank > 0 && *below > target_rank {
        *rank -= 1;
        *below = below.saturating_sub(histogram[*rank as usize]);
    }
}

fn rank_from_histogram(histogram: &[u32; 256], target_rank: usize) -> u8 {
    let mut seen = 0usize;
    for (value, count) in histogram.iter().copied().enumerate() {
        seen = seen.saturating_add(count as usize);
        if seen > target_rank {
            return value as u8;
        }
    }
    255
}

fn rank_from_touched_histogram(
    histogram: &[u32; 256],
    touched_bins: &[u8],
    target_rank: usize,
) -> u8 {
    let mut seen = 0usize;
    for value in touched_bins.iter().copied() {
        seen = seen.saturating_add(histogram[value as usize] as usize);
        if seen > target_rank {
            return value;
        }
    }
    touched_bins.last().copied().unwrap_or(0)
}

pub(crate) fn local_filter_rows(
    config: LocalFilterConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
    row_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    if config.radius == 0 {
        return match config.mode {
            LocalFilterMode::Range => fill_luma_rows(dst, src.width(), 0),
            LocalFilterMode::Min
            | LocalFilterMode::Max
            | LocalFilterMode::Mean
            | LocalFilterMode::Median
            | LocalFilterMode::Rank { .. } => copy_luma_rows(src, dst),
        };
    }
    if config.radius == 1 && config.border == BorderMode::Clamp {
        window.reserve(9);
        return local_filter_rows_3x3_clamp(config.mode, src, dst, window);
    }
    if config.radius > 2
        && config.border == BorderMode::Clamp
        && matches!(
            config.mode,
            LocalFilterMode::Min | LocalFilterMode::Max | LocalFilterMode::Range
        )
        && matches!(
            src.kind(),
            eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
        )
    {
        return local_filter_rows_large_min_max_range_clamp_native(
            config.mode,
            config.radius,
            src,
            dst,
            window,
            row_tags,
        );
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    match config.mode {
        LocalFilterMode::Min
        | LocalFilterMode::Max
        | LocalFilterMode::Mean
        | LocalFilterMode::Range => {
            return local_filter_rows_direct(config, src, dst, radius, width, height);
        }
        LocalFilterMode::Median | LocalFilterMode::Rank { .. } => {}
    }
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    window.reserve(diameter.saturating_mul(diameter));
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            window.clear();
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    match sample_luma(config.border, src, width, height, xx, yy) {
                        Ok(value) => window.push(value),
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
            *dst = local_filter_value(config.mode, window);
        }
    });
    result
}

pub(crate) fn copy_luma_rows(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = src.width();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let row = match src.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        if let Err(err) = row.copy_luma_to(&mut dst_row.data()[..width]) {
            result = Err(err);
        }
    });
    result
}

pub(crate) fn fill_luma_rows(
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    value: u8,
) -> EidosResult<()> {
    dst.for_each_row_mut(|_, mut dst_row| {
        eidos_frame::fill_u8_row(width, dst_row.data(), value);
    });
    Ok(())
}

fn local_filter_rows_direct(
    config: LocalFilterConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    radius: i32,
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let mut min = u8::MAX;
            let mut max = u8::MIN;
            let mut sum = 0u32;
            let mut count = 0u32;
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    match sample_luma(config.border, src, width, height, xx, yy) {
                        Ok(value) => {
                            min = min.min(value);
                            max = max.max(value);
                            sum += u32::from(value);
                            count += 1;
                        }
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
            *dst = match config.mode {
                LocalFilterMode::Min => min,
                LocalFilterMode::Max => max,
                LocalFilterMode::Mean => ((sum + count / 2) / count.max(1)).min(255) as u8,
                LocalFilterMode::Range => max.saturating_sub(min),
                LocalFilterMode::Median | LocalFilterMode::Rank { .. } => unreachable!(),
            };
        }
    });
    result
}

pub(crate) fn local_filter_rows_large_min_max_range_clamp_native(
    mode: LocalFilterMode,
    radius: u32,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
    deque: &mut Vec<usize>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let pixels = width.saturating_mul(height);
    if pixels == 0 {
        return Ok(());
    }
    let radius = radius as usize;
    match mode {
        LocalFilterMode::Min => {
            scratch.resize(pixels.saturating_mul(2), 0);
            let (horizontal_min, output) = scratch.split_at_mut(pixels);
            fill_horizontal_min_max_clamp_rows(
                src,
                width,
                height,
                radius,
                false,
                horizontal_min,
                deque,
            )?;
            fill_vertical_min_max_clamp_columns(
                horizontal_min,
                width,
                height,
                radius,
                false,
                output,
                deque,
            );
            copy_luma_frame_to_rows(output, width, dst)
        }
        LocalFilterMode::Max => {
            scratch.resize(pixels.saturating_mul(2), 0);
            let (horizontal_max, output) = scratch.split_at_mut(pixels);
            fill_horizontal_min_max_clamp_rows(
                src,
                width,
                height,
                radius,
                true,
                horizontal_max,
                deque,
            )?;
            fill_vertical_min_max_clamp_columns(
                horizontal_max,
                width,
                height,
                radius,
                true,
                output,
                deque,
            );
            copy_luma_frame_to_rows(output, width, dst)
        }
        LocalFilterMode::Range => {
            scratch.resize(pixels.saturating_mul(4), 0);
            let (horizontal_min, rest) = scratch.split_at_mut(pixels);
            let (horizontal_max, rest) = rest.split_at_mut(pixels);
            let (vertical_min, vertical_max) = rest.split_at_mut(pixels);
            fill_horizontal_min_max_clamp_rows(
                src,
                width,
                height,
                radius,
                false,
                horizontal_min,
                deque,
            )?;
            fill_horizontal_min_max_clamp_rows(
                src,
                width,
                height,
                radius,
                true,
                horizontal_max,
                deque,
            )?;
            fill_vertical_min_max_clamp_columns(
                horizontal_min,
                width,
                height,
                radius,
                false,
                vertical_min,
                deque,
            );
            fill_vertical_min_max_clamp_columns(
                horizontal_max,
                width,
                height,
                radius,
                true,
                vertical_max,
                deque,
            );
            copy_luma_range_frame_to_rows(vertical_min, vertical_max, width, dst)
        }
        LocalFilterMode::Mean | LocalFilterMode::Median | LocalFilterMode::Rank { .. } => {
            unreachable!()
        }
    }
}

fn fill_horizontal_min_max_clamp_rows(
    src: &LumaRows<'_>,
    width: usize,
    height: usize,
    radius: usize,
    find_max: bool,
    output: &mut [u8],
    deque: &mut Vec<usize>,
) -> EidosResult<()> {
    for y in 0..height {
        let row = src.row(y)?;
        let data = row.data();
        if data.len() < width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "native luma row is shorter than visible width",
            });
        }
        sliding_min_max_clamp_indexed(
            width,
            radius,
            find_max,
            deque,
            |x| data[x],
            |x, value| output[y * width + x] = value,
        );
    }
    Ok(())
}

fn fill_vertical_min_max_clamp_columns(
    input: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    find_max: bool,
    output: &mut [u8],
    deque: &mut Vec<usize>,
) {
    for x in 0..width {
        sliding_min_max_clamp_indexed(
            height,
            radius,
            find_max,
            deque,
            |y| input[y * width + x],
            |y, value| output[y * width + x] = value,
        );
    }
}

fn sliding_min_max_clamp_indexed<F, G>(
    len: usize,
    radius: usize,
    find_max: bool,
    deque: &mut Vec<usize>,
    value_at: F,
    mut set_output: G,
) where
    F: Fn(usize) -> u8,
    G: FnMut(usize, u8),
{
    deque.clear();
    deque.reserve(len.saturating_add(radius.saturating_mul(2)));
    let diameter = radius.saturating_mul(2);
    let expanded_len = len.saturating_add(diameter);
    let mut head = 0usize;
    for position in 0..expanded_len {
        let index = clamp_expanded_index(position, radius, len);
        let value = value_at(index);
        while deque.len() > head {
            let back = *deque.last().expect("deque has a back element");
            let back_value = value_at(clamp_expanded_index(back, radius, len));
            if (find_max && back_value <= value) || (!find_max && back_value >= value) {
                deque.pop();
            } else {
                break;
            }
        }
        deque.push(position);
        if position < diameter {
            continue;
        }
        let output_index = position - diameter;
        while deque.get(head).is_some_and(|&front| front < output_index) {
            head += 1;
        }
        let source_index = clamp_expanded_index(deque[head], radius, len);
        set_output(output_index, value_at(source_index));
    }
}

fn clamp_expanded_index(position: usize, radius: usize, len: usize) -> usize {
    if position < radius {
        0
    } else {
        (position - radius).min(len.saturating_sub(1))
    }
}

fn copy_luma_frame_to_rows(
    frame: &[u8],
    width: usize,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src) = frame.get(y * width..(y + 1) * width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "local filter scratch frame is shorter than destination rows",
            });
            return;
        };
        dst_row.data()[..width].copy_from_slice(src);
    });
    result
}

fn copy_luma_range_frame_to_rows(
    min_frame: &[u8],
    max_frame: &[u8],
    width: usize,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(min_row) = min_frame.get(y * width..(y + 1) * width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "local min scratch frame is shorter than destination rows",
            });
            return;
        };
        let Some(max_row) = max_frame.get(y * width..(y + 1) * width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "local max scratch frame is shorter than destination rows",
            });
            return;
        };
        for ((dst, min), max) in dst_row
            .data()
            .iter_mut()
            .take(width)
            .zip(min_row.iter().copied())
            .zip(max_row.iter().copied())
        {
            *dst = max.saturating_sub(min);
        }
    });
    result
}

pub(crate) fn speckle_rows(
    config: SpeckleDenoiseConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
) -> EidosResult<()> {
    if config.radius == 0 || config.threshold == 0 {
        return copy_luma_rows(src, dst);
    }
    if config.radius == 1 && config.border == BorderMode::Clamp {
        window.reserve(9);
        return speckle_rows_3x3_clamp(config, src, dst, window);
    }
    let local = LocalFilterConfig {
        radius: config.radius,
        mode: LocalFilterMode::Median,
        border: config.border,
    };
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    window.reserve((config.radius.saturating_mul(2).saturating_add(1) as usize).pow(2));
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let center = match sample_luma(config.border, src, width, height, x as i32, y as i32) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            window.clear();
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    match sample_luma(local.border, src, width, height, xx, yy) {
                        Ok(value) => window.push(value),
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
            let median = local_filter_value(local.mode, window);
            *dst = if center.abs_diff(median) >= config.threshold {
                median
            } else {
                center
            };
        }
    });
    result
}

pub(crate) fn local_filter_value(mode: LocalFilterMode, window: &mut [u8]) -> u8 {
    match mode {
        LocalFilterMode::Min => *window.iter().min().unwrap_or(&0),
        LocalFilterMode::Max => *window.iter().max().unwrap_or(&0),
        LocalFilterMode::Mean => {
            let sum: u32 = window.iter().map(|value| *value as u32).sum();
            ((sum + window.len() as u32 / 2) / window.len().max(1) as u32).min(255) as u8
        }
        LocalFilterMode::Range => {
            let min = *window.iter().min().unwrap_or(&0);
            let max = *window.iter().max().unwrap_or(&0);
            max.saturating_sub(min)
        }
        LocalFilterMode::Median => {
            window.sort_unstable();
            window[window.len() / 2]
        }
        LocalFilterMode::Rank { rank } => {
            window.sort_unstable();
            let index = ((rank as usize * window.len().saturating_sub(1)) + 50) / 100;
            window[index]
        }
    }
}

impl AlignedRowRing {
    /// Whether the ring was built for `width`, `rows` and `enabled`; its
    /// rows are guarded by the scratch's tags and its aligned offset stays
    /// valid in the same allocation.
    fn reset(&mut self, width: usize, rows: usize, enabled: bool) -> bool {
        self.width == width
            && crate::scratch_pool::fits(
                &self.storage,
                Self::required_capacity_bytes(width, rows, enabled),
            )
    }
}

impl crate::scratch_pool::Reusable for Local5x5RowScratch {
    type Shape = (usize, LocalFilterMode, LumaSourceKind);

    fn build((width, mode, source): Self::Shape) -> Self {
        Self::new(width, mode, source)
    }

    fn reset(&mut self, (width, mode, source): Self::Shape) -> bool {
        let row_elements = width.saturating_mul(LOCAL_5X5_RING_ROWS);
        let needs_min = matches!(mode, LocalFilterMode::Min | LocalFilterMode::Range);
        let needs_max = matches!(mode, LocalFilterMode::Max | LocalFilterMode::Range);
        let derived = usize::from(matches!(
            source,
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
        ));
        self.next_pair_y = None;
        self.prepared_last_y = 0;
        #[cfg(test)]
        {
            self.horizontal_rows_populated = 0;
        }
        self.horizontal_min
            .reset(width, LOCAL_5X5_RING_ROWS, needs_min)
            && self
                .horizontal_max
                .reset(width, LOCAL_5X5_RING_ROWS, needs_max)
            && crate::scratch_pool::refill(
                &mut self.horizontal_tags,
                LOCAL_5X5_RING_ROWS,
                usize::MAX,
            )
            && crate::scratch_pool::fits(&self.luma_ring, row_elements * derived)
            && crate::scratch_pool::refill(
                &mut self.luma_tags,
                LOCAL_5X5_RING_ROWS * derived,
                usize::MAX,
            )
    }
}
