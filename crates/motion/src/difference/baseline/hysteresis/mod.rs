pub(crate) use super::*;
use crate::lanes::{LumaSlice, hysteresis_mask_row, hysteresis_mask_row_pair, threshold_state_row};
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;

// Hysteresis here is one 3x3 pass, not iterative propagation: a pixel is set
// when it is at least weak and a strong state lies in its neighborhood. The
// mask pass, which writes the output, therefore runs on the vector lanes for
// every source format.

#[derive(Clone, Copy)]
pub(crate) struct ThresholdStateRows<'a, 'b> {
    pub(crate) low: u8,
    pub(crate) high: u8,
    pub(crate) prev: &'a LumaRows<'b>,
    pub(crate) current: &'a LumaRows<'b>,
    pub(crate) width: usize,
}

/// Writes the hysteresis mask and returns the backend that wrote it; a
/// frame without rows reports `ScalarSpecialized`.
pub(crate) fn threshold_hysteresis_rows(
    config: ThresholdDifferenceConfig,
    prev: &LumaRows<'_>,
    current: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    state_ring: &mut Vec<u8>,
    state_tags: &mut Vec<usize>,
) -> EidosResult<CvBackendKind> {
    let rows = ThresholdStateRows {
        low: config.low,
        high: config.high,
        prev,
        current,
        width: prev.width(),
    };
    if let Some(mut dst) = dst.try_as_contiguous_visible_plane_mut(0)? {
        return threshold_hysteresis_rows_contiguous(rows, dst.data(), state_ring, state_tags);
    }
    let mut dst = dst.visible_rows_mut(0)?;
    threshold_hysteresis_rows_strided(rows, &mut dst, state_ring, state_tags)
}

/// A row-executor task's four-slot state ring, reused across calls.
#[derive(Default)]
pub(crate) struct StateRing {
    rows: Vec<u8>,
    tags: Vec<usize>,
}

impl StateRing {
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.rows.capacity() + self.tags.capacity() * core::mem::size_of::<usize>()
    }
}

/// [`threshold_hysteresis_rows`] on the row executor: row pairs go to tasks
/// whose rings start empty, so every row reads the serial route's states.
/// `None` when the automatic scheduler would stay serial.
pub(crate) fn threshold_hysteresis_rows_parallel(
    config: ThresholdDifferenceConfig,
    prev: &LumaRows<'_>,
    current: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    pool: &eidos_frame::worker_scratch::WorkerScratchPool<StateRing>,
) -> EidosResult<
    Option<(
        eidos_frame::row_execution::RowExecutionReport,
        CvBackendKind,
    )>,
> {
    let width = prev.width();
    let height = prev.len();
    if !eidos_frame::row_execution::auto_prefers_rayon(height, width.saturating_mul(height)) {
        return Ok(None);
    }
    let rows = ThresholdStateRows {
        low: config.low,
        high: config.high,
        prev,
        current,
        width,
    };
    pool.reserve(eidos_frame::row_execution::rayon_worker_threads(), || {
        StateRing {
            rows: vec![0; width.saturating_mul(4)],
            tags: vec![usize::MAX; 4],
        }
    });
    let (report, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_pair_mut_with_state(
                dst,
                0,
                || (pool.take(), true),
                |(ring, fresh), y, first, second| {
                    let StateRing { rows: ring, tags } = &mut **ring;
                    if core::mem::take(fresh) {
                        ring.resize(width.saturating_mul(4), 0);
                        tags.clear();
                        tags.resize(4, usize::MAX);
                    }
                    let first = &mut first[..width];
                    let backend = match second {
                        Some(second) => {
                            let indices = [y.saturating_sub(1), y, y + 1, (y + 2).min(height - 1)];
                            let mut slots = [0usize; 4];
                            for (slot, row) in slots.iter_mut().zip(indices) {
                                *slot = ensure_threshold_state_row(&rows, row, ring, tags)?;
                            }
                            let states = slots.map(|slot| &ring[slot * width..(slot + 1) * width]);
                            hysteresis_mask_row_pair(states, width, first, &mut second[..width])
                        }
                        None => {
                            let states = threshold_state_triplet(&rows, y, ring, tags)?;
                            hysteresis_mask_row(states, width, first)
                        }
                    };
                    let written = if y + 1 < height { 2 * width } else { width };
                    eidos_frame::backend_tally::note(backend, written);
                    Ok(())
                },
            )
        });
    Ok(Some((report?, backend)))
}
/// Masks rows in pairs, which share three of their four state rows.
fn threshold_hysteresis_rows_contiguous(
    rows: ThresholdStateRows<'_, '_>,
    dst: &mut [u8],
    state_ring: &mut Vec<u8>,
    state_tags: &mut Vec<usize>,
) -> EidosResult<CvBackendKind> {
    let width = rows.width;
    let height = rows.prev.len();
    state_ring.resize(width.saturating_mul(4), 0);
    state_tags.clear();
    state_tags.resize(4, usize::MAX);
    let mut backend = CvBackendKind::ScalarSpecialized;
    let mut y = 0;
    while y + 1 < height {
        let indices = [y.saturating_sub(1), y, y + 1, (y + 2).min(height - 1)];
        let mut slots = [0usize; 4];
        for (slot, row) in slots.iter_mut().zip(indices) {
            *slot = ensure_threshold_state_row(&rows, row, state_ring, state_tags)?;
        }
        let states = slots.map(|slot| &state_ring[slot * width..(slot + 1) * width]);
        let (first, second) = dst[y * width..(y + 2) * width].split_at_mut(width);
        backend = hysteresis_mask_row_pair(states, width, first, second);
        y += 2;
    }
    if y < height {
        let states = threshold_state_triplet(&rows, y, state_ring, state_tags)?;
        backend = hysteresis_mask_row(states, width, &mut dst[y * width..(y + 1) * width]);
    }
    Ok(backend)
}

fn threshold_hysteresis_rows_strided(
    rows: ThresholdStateRows<'_, '_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    state_ring: &mut Vec<u8>,
    state_tags: &mut Vec<usize>,
) -> EidosResult<CvBackendKind> {
    state_ring.resize(rows.width.saturating_mul(3), 0);
    state_tags.clear();
    state_tags.resize(3, usize::MAX);
    let mut result = Ok(CvBackendKind::ScalarSpecialized);
    dst.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        result = threshold_state_triplet(&rows, y, state_ring, state_tags)
            .map(|states| hysteresis_mask_row(states, rows.width, row.data()));
    });
    result
}

/// The state rows above, at and below `y`, clamped at the frame edges.
fn threshold_state_triplet<'a>(
    rows: &ThresholdStateRows<'_, '_>,
    y: usize,
    state_ring: &'a mut [u8],
    state_tags: &mut [usize],
) -> EidosResult<[&'a [u8]; 3]> {
    let width = rows.width;
    let last = rows.prev.len() - 1;
    let mut slots = [0usize; 3];
    for (slot, row) in slots
        .iter_mut()
        .zip([y.saturating_sub(1), y, (y + 1).min(last)])
    {
        *slot = ensure_threshold_state_row(rows, row, state_ring, state_tags)?;
    }
    let state_ring: &'a [u8] = state_ring;
    Ok(slots.map(|slot| &state_ring[slot * width..(slot + 1) * width]))
}

/// Fills the ring slot for state row `y` unless it already holds it.
fn ensure_threshold_state_row(
    rows: &ThresholdStateRows<'_, '_>,
    y: usize,
    state_ring: &mut [u8],
    state_tags: &mut [usize],
) -> EidosResult<usize> {
    let slot = y % state_tags.len();
    if state_tags[slot] == y {
        return Ok(slot);
    }
    let state = &mut state_ring[slot * rows.width..(slot + 1) * rows.width];
    fill_threshold_state_row(
        rows.low,
        rows.high,
        rows.prev.row(y)?,
        rows.current.row(y)?,
        state,
    )?;
    state_tags[slot] = y;
    Ok(slot)
}

/// State rows are an intermediate pass; the mask pass reports the backend.
fn fill_threshold_state_row(
    low: u8,
    high: u8,
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    state: &mut [u8],
) -> EidosResult<()> {
    let width = prev_row.width();
    match (prev_row.kind(), current_row.kind()) {
        // The scalar native row auto-vectorizes and measured faster than
        // the lane kernel on every backend; packed pairs derive luma on the
        // lanes.
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = &prev_row.data()[..width];
            let current = &current_row.data()[..width];
            eidos_frame::threshold_state_native_row(low, high, prev, current, state);
            return Ok(());
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let prev = &prev_row.data()[..width * 2];
            let current = &current_row.data()[..width * 2];
            eidos_frame::threshold_state_strided_row(low, high, 2, width, prev, current, state);
            return Ok(());
        }
        _ => {}
    }
    if let (Some(prev), Some(current)) = (
        LumaSlice::of_row(prev_row)?,
        LumaSlice::of_row(current_row)?,
    ) {
        threshold_state_row(low, high, prev, current, width, state);
        return Ok(());
    }
    for (x, state) in state.iter_mut().enumerate().take(width) {
        *state = threshold_state(
            current_row.value(x)?.abs_diff(prev_row.value(x)?),
            low,
            high,
        );
    }
    Ok(())
}

#[inline]
pub(crate) fn threshold_state(delta: u8, low: u8, high: u8) -> u8 {
    if delta >= high {
        2
    } else if delta >= low {
        1
    } else {
        0
    }
}
