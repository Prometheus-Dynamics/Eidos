pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) struct ZhangSuenThinningWork<'a> {
    pub(crate) current: &'a mut Vec<u8>,
    pub(crate) marks_u16: &'a mut Vec<u16>,
    pub(crate) marks_u32: &'a mut Vec<u32>,
    pub(crate) scans: ZhangSuenScanWork<'a>,
}

pub(crate) struct ZhangSuenScanWork<'a> {
    pub(crate) scan_a: &'a mut Vec<ZhangSuenRowRange>,
    pub(crate) scan_b: &'a mut Vec<ZhangSuenRowRange>,
    pub(crate) active_a: &'a mut Vec<u32>,
    pub(crate) active_b: &'a mut Vec<u32>,
    pub(crate) scan_c: &'a mut Vec<ZhangSuenRowRange>,
    pub(crate) active_c: &'a mut Vec<u32>,
    /// One row of the vector rows' delete masks.
    pub(crate) deletes: &'a mut Vec<u8>,
    /// The Rayon route's full-frame delete masks and per-row deletions.
    pub(crate) plane: &'a mut Vec<u8>,
    pub(crate) row_marks: &'a mut Vec<[u32; 3]>,
}

pub(crate) fn zhang_suen_thinning(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    mut work: ZhangSuenThinningWork<'_>,
) -> EidosResult<SkeletonizeStats> {
    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let pixels = width.saturating_mul(height);
    if pixels > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen mark indices exceed u32 pixel index capacity",
        });
    }
    if let Some(mut dst_state) = dst.as_frame_mut().try_as_contiguous_visible_plane_mut(0)? {
        let dst_state = dst_state.data();
        work.current.clear();
        work.current.shrink_to_fit();
        if pixels <= u16::MAX as usize {
            return zhang_suen_thinning_contiguous(
                rows,
                width,
                height,
                dst_state,
                &mut *work.marks_u16,
                &mut work.scans,
            );
        }
        return zhang_suen_thinning_contiguous(
            rows,
            width,
            height,
            dst_state,
            &mut *work.marks_u32,
            &mut work.scans,
        );
    }

    if work.current.len() != pixels {
        work.current.resize(pixels, 0);
    }
    let mut active = ScanBounds::empty();
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen source row is outside mask data",
        })?;
        for x in 0..width {
            let foreground = row.data()[x] != 0;
            work.current[y * width + x] = u8::from(foreground);
            if foreground {
                active.include(x, y);
            }
        }
    }

    if pixels <= u16::MAX as usize {
        let stats = zhang_suen_thin_current(
            work.current,
            &mut *work.marks_u16,
            width,
            height,
            active,
            &mut work.scans,
        );
        write_zhang_suen_output(dst, work.current, width)?;
        Ok(stats)
    } else {
        let stats = zhang_suen_thin_current(
            work.current,
            &mut *work.marks_u32,
            width,
            height,
            active,
            &mut work.scans,
        );
        write_zhang_suen_output(dst, work.current, width)?;
        Ok(stats)
    }
}

pub(crate) fn zhang_suen_thinning_contiguous(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    current: &mut [u8],
    marks: &mut impl ZhangSuenMarkBuffer,
    scans: &mut ZhangSuenScanWork<'_>,
) -> EidosResult<SkeletonizeStats> {
    if current.len() < width.saturating_mul(height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen destination plane is smaller than visible mask",
        });
    }
    let mut active = ScanBounds::empty();
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen source row is outside mask data",
        })?;
        let dst_row = &mut current[y * width..(y + 1) * width];
        for (x, (dst, &value)) in dst_row
            .iter_mut()
            .zip(row.data().iter())
            .take(width)
            .enumerate()
        {
            let foreground = value != 0;
            *dst = u8::from(foreground);
            if foreground {
                active.include(x, y);
            }
        }
    }

    let stats = zhang_suen_thin_current(current, marks, width, height, active, scans);

    // The output pass writes every pixel and notes its backend.
    crate::luma_vector::map_in_place(
        crate::luma_vector::AtLeast(1),
        &mut current[..width.saturating_mul(height)],
    );
    Ok(stats)
}

fn write_zhang_suen_output(dst: &mut MaskFrame, current: &[u8], width: usize) -> EidosResult<()> {
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        let backend = eidos_frame::vector::map1_row(
            crate::luma_vector::AtLeast(1),
            &current[y * width..(y + 1) * width],
            &mut row.data()[..width],
        );
        eidos_frame::backend_tally::note(backend, width);
    });
    Ok(())
}

pub(crate) fn zhang_suen_thin_current(
    current: &mut [u8],
    marks: &mut impl ZhangSuenMarkBuffer,
    width: usize,
    height: usize,
    active: ScanBounds,
    scans: &mut ZhangSuenScanWork<'_>,
) -> SkeletonizeStats {
    let mut stats = SkeletonizeStats::default();
    let deletes = &mut *scans.deletes;
    let (plane, row_marks) = (&mut *scans.plane, &mut *scans.row_marks);
    // Whole-frame subiterations run on Rayon where the scheduler would; the
    // serial rows keep their mark lists, which skip the delete plane.
    let parallel = cfg!(feature = "rayon")
        && eidos_frame::row_execution::auto_prefers_rayon(height, width.saturating_mul(height));
    #[cfg(not(feature = "rayon"))]
    let _ = (&plane, &row_marks);
    let mut subiteration = |current: &mut [u8],
                            rows: &ZhangSuenScanRows<'_>,
                            second: bool,
                            changed: &mut ZhangSuenScanRows<'_>| {
        #[cfg(feature = "rayon")]
        if parallel {
            return zhang_suen_subiteration_rows_parallel(
                current, plane, row_marks, width, rows, second, changed,
            );
        }
        zhang_suen_subiteration_rows(current, marks, deletes, width, rows, second, changed)
    };
    if width >= 3 && height >= 3 && !active.is_empty() {
        let mut first_rows =
            ZhangSuenScanRows::new(&mut *scans.scan_a, &mut *scans.active_a, height);
        let mut second_rows =
            ZhangSuenScanRows::new(&mut *scans.scan_b, &mut *scans.active_b, height);
        // Rows the second subiteration rescans for its own previous
        // deletions: a pixel's test changes only when a neighbour changed
        // since that subiteration last ran, so each subiteration scans the
        // neighbourhoods of both subiterations' latest deletions (all
        // foreground rows the first time).
        let mut second_pending =
            ZhangSuenScanRows::new(&mut *scans.scan_c, &mut *scans.active_c, height);
        first_rows.set_from_bounds(active.expanded(width, height));
        second_pending.set_from_bounds(active.expanded(width, height));
        loop {
            let skipped_before = height.saturating_sub(first_rows.active_len()) as u64;
            stats.active_pixels = stats.active_pixels.saturating_add(first_rows.area() as u64);
            let first_changed = subiteration(current, &first_rows, false, &mut second_rows);
            second_rows.merge_from(&second_pending);
            let skipped_between = height.saturating_sub(second_rows.active_len()) as u64;
            stats.active_pixels = stats
                .active_pixels
                .saturating_add(second_rows.area() as u64);
            let second_changed = subiteration(current, &second_rows, true, &mut first_rows);
            second_pending.copy_from(&first_rows);
            stats.iterations = stats.iterations.saturating_add(1);
            stats.skipped_rows = stats
                .skipped_rows
                .saturating_add(skipped_before.saturating_add(skipped_between));
            stats.changed_pixels = stats.changed_pixels.saturating_add(
                first_changed
                    .map(|changed| changed.changed_pixels as u64)
                    .unwrap_or(0)
                    .saturating_add(
                        second_changed
                            .map(|changed| changed.changed_pixels as u64)
                            .unwrap_or(0),
                    ),
            );
            if first_changed.is_none() && second_changed.is_none() {
                break;
            }
            first_rows.merge_from(&second_rows);
        }
        if parallel {
            stats.executor = eidos_frame::row_execution::ExecutionSummary::from_parallelism(
                eidos_core::CvParallelismKind::Rayon,
                eidos_frame::row_execution::rayon_worker_threads(),
            );
        }
    }
    stats
}

#[derive(Clone, Copy)]
pub(crate) struct ScanBounds {
    min_x: usize,
    min_y: usize,
    max_x: usize,
    max_y: usize,
}

impl ScanBounds {
    fn empty() -> Self {
        Self {
            min_x: usize::MAX,
            min_y: usize::MAX,
            max_x: 0,
            max_y: 0,
        }
    }

    fn is_empty(self) -> bool {
        self.min_x == usize::MAX
    }

    fn include(&mut self, x: usize, y: usize) {
        self.min_x = self.min_x.min(x);
        self.min_y = self.min_y.min(y);
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
    }

    fn expanded(self, width: usize, height: usize) -> Self {
        if self.is_empty() {
            return self;
        }
        Self {
            min_x: self.min_x.saturating_sub(1).max(1),
            min_y: self.min_y.saturating_sub(1).max(1),
            max_x: self.max_x.saturating_add(1).min(width.saturating_sub(2)),
            max_y: self.max_y.saturating_add(1).min(height.saturating_sub(2)),
        }
    }
}

pub(crate) struct ZhangSuenScanRows<'a> {
    ranges: &'a mut Vec<ZhangSuenRowRange>,
    active_rows: &'a mut Vec<u32>,
}

impl<'a> ZhangSuenScanRows<'a> {
    fn new(
        ranges: &'a mut Vec<ZhangSuenRowRange>,
        active_rows: &'a mut Vec<u32>,
        height: usize,
    ) -> Self {
        if ranges.len() < height {
            ranges.resize(height, ZhangSuenRowRange::empty());
        }
        let mut rows = Self {
            ranges,
            active_rows,
        };
        rows.clear();
        rows
    }

    fn clear(&mut self) {
        for row in self.active_rows.drain(..) {
            self.ranges[row as usize] = ZhangSuenRowRange::empty();
        }
    }

    fn active_len(&self) -> usize {
        self.active_rows.len()
    }

    fn area(&self) -> usize {
        self.active_rows
            .iter()
            .map(|row| self.ranges[*row as usize].width())
            .sum()
    }

    fn set_from_bounds(&mut self, bounds: ScanBounds) {
        self.clear();
        if bounds.is_empty() || bounds.min_x > bounds.max_x || bounds.min_y > bounds.max_y {
            return;
        }
        for y in bounds.min_y..=bounds.max_y {
            self.ranges[y] = ZhangSuenRowRange {
                min_x: bounds.min_x as u32,
                max_x: bounds.max_x as u32,
            };
            self.active_rows.push(y as u32);
        }
    }

    fn copy_from(&mut self, other: &ZhangSuenScanRows<'_>) {
        self.clear();
        self.active_rows.reserve(other.active_rows.len());
        for row in other.active_rows.iter().copied() {
            let row_index = row as usize;
            self.ranges[row_index] = other.ranges[row_index];
            self.active_rows.push(row);
        }
    }

    fn merge_from(&mut self, other: &ZhangSuenScanRows<'_>) {
        self.active_rows.reserve(other.active_rows.len());
        for row in other.active_rows.iter().copied() {
            let row_index = row as usize;
            let other_range = other.ranges[row_index];
            if self.ranges[row_index].is_empty() {
                self.ranges[row_index] = other_range;
                self.active_rows.push(row);
            } else {
                self.ranges[row_index].include(other_range.min_x(), other_range.max_x());
            }
        }
    }

    fn include_expanded_pixel(&mut self, x: usize, y: usize, width: usize, height: usize) {
        if width < 3 || height < 3 {
            return;
        }
        let min_y = y.saturating_sub(1).max(1);
        let max_y = y.saturating_add(1).min(height.saturating_sub(2));
        let min_x = x.saturating_sub(1).max(1);
        let max_x = x.saturating_add(1).min(width.saturating_sub(2));
        if min_x > max_x || min_y > max_y {
            return;
        }
        for yy in min_y..=max_y {
            if self.ranges[yy].is_empty() {
                self.active_rows.push(yy as u32);
            }
            self.ranges[yy].include(min_x, max_x);
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ZhangSuenChanged {
    changed_pixels: usize,
}

pub(crate) fn zhang_suen_subiteration_rows(
    current: &mut [u8],
    marks: &mut impl ZhangSuenMarkBuffer,
    deletes: &mut Vec<u8>,
    width: usize,
    rows: &ZhangSuenScanRows<'_>,
    second: bool,
    changed_rows: &mut ZhangSuenScanRows<'_>,
) -> Option<ZhangSuenChanged> {
    marks.clear();
    changed_rows.clear();
    if rows.active_rows.is_empty() {
        return None;
    }
    // The vector delete masks run on hardware lanes; the portable arrays
    // keep the per-pixel rows.
    let vector = crate::luma_vector::vector_hardware_selected();
    let height = rows.ranges.len();
    for y in rows.active_rows.iter().copied().map(|row| row as usize) {
        let range = rows.ranges[y];
        if range.is_empty() || range.min_x() > range.max_x() {
            continue;
        }
        let row_start = y * width;
        let scan_start = row_start + range.min_x();
        let scan_end = row_start + range.max_x() + 1;
        let scan = &current[scan_start..scan_end];
        let Some(first_foreground) = eidos_frame::first_nonzero_u8(scan) else {
            continue;
        };
        let Some(last_foreground) = eidos_frame::last_nonzero_u8(scan) else {
            continue;
        };
        let x_start = range.min_x() + first_foreground;
        let x_end = range.min_x() + last_foreground;
        if vector {
            // The span's neighbours, one column either side, in the rows
            // above, at and below.
            let span = x_end + 1 - x_start;
            deletes.resize(span, 0);
            let neighbours = |row: usize| &current[row + x_start - 1..row + x_end + 2];
            let (up, mid, down) = (
                neighbours(row_start - width),
                neighbours(row_start),
                neighbours(row_start + width),
            );
            let deletes = &mut deletes[..span];
            if second {
                dispatch(Deletes::<true> {
                    up,
                    mid,
                    down,
                    deletes,
                });
            } else {
                dispatch(Deletes::<false> {
                    up,
                    mid,
                    down,
                    deletes,
                });
            }
            push_deletes(deletes, row_start + x_start, marks);
            continue;
        }
        for x in x_start..=x_end {
            let index = row_start + x;
            if current[index] == 0 {
                continue;
            }
            let p2 = current[index - width];
            let p3 = current[index - width + 1];
            let p4 = current[index + 1];
            let p5 = current[index + width + 1];
            let p6 = current[index + width];
            let p7 = current[index + width - 1];
            let p8 = current[index - 1];
            let p9 = current[index - width - 1];
            let neighbors = p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9;
            if !(2..=6).contains(&neighbors) {
                continue;
            }
            let transitions = u8::from(p2 == 0 && p3 != 0)
                + u8::from(p3 == 0 && p4 != 0)
                + u8::from(p4 == 0 && p5 != 0)
                + u8::from(p5 == 0 && p6 != 0)
                + u8::from(p6 == 0 && p7 != 0)
                + u8::from(p7 == 0 && p8 != 0)
                + u8::from(p8 == 0 && p9 != 0)
                + u8::from(p9 == 0 && p2 != 0);
            if transitions != 1 {
                continue;
            }
            let should_delete = if second {
                p2 * p4 * p8 == 0 && p2 * p6 * p8 == 0
            } else {
                p2 * p4 * p6 == 0 && p4 * p6 * p8 == 0
            };
            if should_delete {
                marks.push_mark(index);
            }
        }
    }
    let changed_pixels = marks.len();
    for mark_index in 0..changed_pixels {
        let index = marks.mark_at(mark_index);
        current[index] = 0;
        changed_rows.include_expanded_pixel(index % width, index / width, width, height);
    }
    marks.clear();
    (changed_pixels != 0).then_some(ZhangSuenChanged { changed_pixels })
}

/// Marks the pixels of one row span a Zhang-Suen subiteration deletes:
/// `0xFF` in `deletes[i]` for pixel `i + 1` of `mid` when it is set, has
/// two to six set neighbours, exactly one `0 -> 1` transition around them,
/// and the subiteration's (`SECOND`) pair of neighbour triples each holds a
/// clear pixel; else `0`. `up`, `mid` and `down` hold the `0`/`1` pixels of
/// the rows above, at and below, from one column left of the span, so each
/// is `deletes.len() + 2` long. The scalar rule is
/// `zhang_suen_subiteration_rows`' per-pixel test.
struct Deletes<'a, const SECOND: bool> {
    up: &'a [u8],
    mid: &'a [u8],
    down: &'a [u8],
    deletes: &'a mut [u8],
}

impl<const SECOND: bool> Deletes<'_, SECOND> {
    #[inline(always)]
    fn block<V: U8x>(&mut self, x: usize) {
        let p9 = V::load(&self.up[x..]);
        let p2 = V::load(&self.up[x + 1..]);
        let p3 = V::load(&self.up[x + 2..]);
        let p8 = V::load(&self.mid[x..]);
        let p1 = V::load(&self.mid[x + 1..]);
        let p4 = V::load(&self.mid[x + 2..]);
        let p7 = V::load(&self.down[x..]);
        let p6 = V::load(&self.down[x + 1..]);
        let p5 = V::load(&self.down[x + 2..]);
        let one = V::splat(1);
        let neighbours = p2
            .saturating_add(p3)
            .saturating_add(p4)
            .saturating_add(p5)
            .saturating_add(p6)
            .saturating_add(p7)
            .saturating_add(p8)
            .saturating_add(p9);
        let in_range = neighbours.gt_mask(one).and(V::splat(7).gt_mask(neighbours));
        let transitions = rise(p2, p3)
            .saturating_add(rise(p3, p4))
            .saturating_add(rise(p4, p5))
            .saturating_add(rise(p5, p6))
            .saturating_add(rise(p6, p7))
            .saturating_add(rise(p7, p8))
            .saturating_add(rise(p8, p9))
            .saturating_add(rise(p9, p2));
        let triples = if SECOND {
            p2.and(p4).and(p8).or(p2.and(p6).and(p8))
        } else {
            p2.and(p4).and(p6).or(p4.and(p6).and(p8))
        };
        p1.eq_mask(one)
            .and(in_range)
            .and(transitions.eq_mask(one))
            .and(triples.eq_mask(V::splat(0)))
            .store(&mut self.deletes[x..]);
    }
}

/// `1` where `from` is `0` and `to` is `1`, for `0`/`1` lanes.
#[inline(always)]
fn rise<V: U8x>(from: V, to: V) -> V {
    to.and(from.xor(V::splat(1)))
}

impl<const SECOND: bool> U8Kernel for Deletes<'_, SECOND> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(mut self) {
        let (blocks, tail) = block_starts(self.deletes.len(), V::LANES);
        for x in blocks {
            self.block::<V>(x);
        }
        for x in tail {
            self.block::<Lane1>(x);
        }
    }
}

/// Pushes the index `base + i` of every set byte `i` of `deletes`, skipping
/// clear eight-byte words.
fn push_deletes(deletes: &[u8], base: usize, marks: &mut impl ZhangSuenMarkBuffer) {
    let mut words = deletes.chunks_exact(8);
    let mut offset = 0;
    for word in &mut words {
        if u64::from_ne_bytes(word.try_into().expect("eight bytes")) != 0 {
            for (i, &value) in word.iter().enumerate() {
                if value != 0 {
                    marks.push_mark(base + offset + i);
                }
            }
        }
        offset += 8;
    }
    for (i, &value) in words.remainder().iter().enumerate() {
        if value != 0 {
            marks.push_mark(base + offset + i);
        }
    }
}

/// One subiteration of [`zhang_suen_subiteration_rows`] on Rayon: every
/// active row marks its deletions into its row of `plane` from the
/// unchanged `current` (rows are independent, as the serial pass's marks
/// are), then every row clears its marked pixels. Each row records the
/// first, last and count of its deletions in `row_marks`, from which the
/// changed rows are tracked serially, so the result is the serial pass's.
#[cfg(feature = "rayon")]
pub(crate) fn zhang_suen_subiteration_rows_parallel(
    current: &mut [u8],
    plane: &mut Vec<u8>,
    row_marks: &mut Vec<[u32; 3]>,
    width: usize,
    rows: &ZhangSuenScanRows<'_>,
    second: bool,
    changed_rows: &mut ZhangSuenScanRows<'_>,
) -> Option<ZhangSuenChanged> {
    use rayon::prelude::*;
    changed_rows.clear();
    if rows.active_rows.is_empty() {
        return None;
    }
    let height = rows.ranges.len();
    plane.resize(width * height, 0);
    row_marks.clear();
    row_marks.resize(height, [0; 3]);
    let ranges = &rows.ranges[..height];
    let band = height
        .div_ceil(rayon::current_num_threads().saturating_mul(4))
        .max(1);
    {
        let current = &*current;
        plane[..width * height]
            .par_chunks_mut(width)
            .zip(row_marks.par_iter_mut())
            .enumerate()
            .with_min_len(band)
            .for_each(|(y, (deletes, marks))| {
                let range = ranges[y];
                if range.is_empty() || range.min_x() > range.max_x() {
                    return;
                }
                let row_start = y * width;
                let scan = &current[row_start + range.min_x()..=row_start + range.max_x()];
                let (Some(first), Some(last)) = (
                    eidos_frame::first_nonzero_u8(scan),
                    eidos_frame::last_nonzero_u8(scan),
                ) else {
                    return;
                };
                let (x_start, x_end) = (range.min_x() + first, range.min_x() + last);
                let neighbours = |row: usize| &current[row + x_start - 1..row + x_end + 2];
                let (up, mid, down) = (
                    neighbours(row_start - width),
                    neighbours(row_start),
                    neighbours(row_start + width),
                );
                let span = &mut deletes[x_start..=x_end];
                if second {
                    dispatch(Deletes::<true> {
                        up,
                        mid,
                        down,
                        deletes: span,
                    });
                } else {
                    dispatch(Deletes::<false> {
                        up,
                        mid,
                        down,
                        deletes: span,
                    });
                }
                let count = span.iter().filter(|&&mark| mark != 0).count();
                if count != 0 {
                    let first = eidos_frame::first_nonzero_u8(span).unwrap_or(0);
                    let last = eidos_frame::last_nonzero_u8(span).unwrap_or(0);
                    *marks = [
                        (x_start + first) as u32,
                        (x_start + last) as u32,
                        count as u32,
                    ];
                }
            });
    }
    current[..width * height]
        .par_chunks_mut(width)
        .zip(plane[..width * height].par_chunks(width))
        .zip(row_marks.par_iter())
        .with_min_len(band)
        .for_each(|((row, deletes), &[first, last, count])| {
            if count != 0 {
                let (first, last) = (first as usize, last as usize);
                for (value, &mark) in row[first..=last].iter_mut().zip(&deletes[first..=last]) {
                    *value &= !mark;
                }
            }
        });
    let mut changed_pixels = 0usize;
    for (y, &[first, last, count]) in row_marks.iter().enumerate() {
        if count != 0 {
            changed_pixels += count as usize;
            changed_rows.include_expanded_pixel(first as usize, y, width, height);
            changed_rows.include_expanded_pixel(last as usize, y, width, height);
        }
    }
    (changed_pixels != 0).then_some(ZhangSuenChanged { changed_pixels })
}

pub(crate) trait ZhangSuenMarkBuffer {
    fn clear(&mut self);
    fn len(&self) -> usize;
    fn push_mark(&mut self, index: usize);
    fn mark_at(&self, index: usize) -> usize;
}

impl ZhangSuenMarkBuffer for Vec<u16> {
    #[inline(always)]
    fn clear(&mut self) {
        Vec::clear(self);
    }

    #[inline(always)]
    fn len(&self) -> usize {
        Vec::len(self)
    }

    #[inline(always)]
    fn push_mark(&mut self, index: usize) {
        self.push(index as u16);
    }

    #[inline(always)]
    fn mark_at(&self, index: usize) -> usize {
        self[index] as usize
    }
}

impl ZhangSuenMarkBuffer for Vec<u32> {
    #[inline(always)]
    fn clear(&mut self) {
        Vec::clear(self);
    }

    #[inline(always)]
    fn len(&self) -> usize {
        Vec::len(self)
    }

    #[inline(always)]
    fn push_mark(&mut self, index: usize) {
        self.push(index as u32);
    }

    #[inline(always)]
    fn mark_at(&self, index: usize) -> usize {
        self[index] as usize
    }
}

#[cfg(test)]
mod tests {
    use super::Deletes;
    use eidos_frame::vector::{Lane1, U8Kernel, dispatch};

    fn bits(len: usize, seed: usize) -> Vec<u8> {
        (0..len)
            .map(|x| u8::from((x * 37 + seed * 11 + x / 5) % 7 < 3))
            .collect()
    }

    /// The Zhang-Suen delete marks of both subiterations on the dispatched
    /// lanes against the one-lane form of the same kernel, at every span tail.
    #[test]
    fn delete_marks_match_the_one_lane_rule_at_every_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.mask.skeletonize_zhang_suen",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.mask.skeletonize_zhang_suen",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.skeletonize_zhang_suen",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.skeletonize_zhang_suen",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.skeletonize_zhang_suen",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for span in (1usize..=70).chain([95, 96, 97, 127, 128, 129, 257, 1001]) {
                    for seed in 0..4 {
                        let (up, mid, down) = (
                            bits(span + 2, seed),
                            bits(span + 2, seed + 5),
                            bits(span + 2, seed + 9),
                        );
                        for second in [false, true] {
                            let mut lanes = vec![0xA5u8; span];
                            let mut scalar = vec![0x5Au8; span];
                            if second {
                                dispatch(Deletes::<true> {
                                    up: &up,
                                    mid: &mid,
                                    down: &down,
                                    deletes: &mut lanes,
                                });
                                Deletes::<true> {
                                    up: &up,
                                    mid: &mid,
                                    down: &down,
                                    deletes: &mut scalar,
                                }
                                .run::<Lane1>();
                            } else {
                                dispatch(Deletes::<false> {
                                    up: &up,
                                    mid: &mid,
                                    down: &down,
                                    deletes: &mut lanes,
                                });
                                Deletes::<false> {
                                    up: &up,
                                    mid: &mid,
                                    down: &down,
                                    deletes: &mut scalar,
                                }
                                .run::<Lane1>();
                            }
                            assert_eq!(lanes, scalar, "span {span} seed {seed} second {second}");
                        }
                    }
                }
            },
        );
    }
}
