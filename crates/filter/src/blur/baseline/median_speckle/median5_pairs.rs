//! Adjacent-row Median 5x5 route for feature builds.
//!
//! The no-feature build keeps its retained serial sorted-column routes. Any
//! Rayon or vector build instead hands whole output-row pairs to the shared
//! row executor, which runs them serially or across Rayon workers. Each pair
//! uses the selected vector leaf when one exists and the scalar sorted-column
//! oracle otherwise, so every executor/backend combination is byte-identical.

use super::*;
use eidos_frame::row_kernels::median_5x5_u8_clamp_row_pair_sorted_columns;

const PAIR_SOURCE_ROWS: usize = 6;

/// Worker-local state for one adjacent-row Median 5x5 task.
pub(crate) struct Median5x5PairScratch {
    ranks: Vec<u8>,
    rows: Vec<u8>,
    tags: [usize; PAIR_SOURCE_ROWS],
}

impl Median5x5PairScratch {
    pub(crate) fn new(width: usize, source: LumaSourceKind) -> Self {
        Self {
            ranks: vec![0; rank_bytes(width)],
            rows: vec![0; cached_row_bytes(width, source)],
            tags: [usize::MAX; PAIR_SOURCE_ROWS],
        }
    }

    pub(crate) fn required_capacity_bytes(width: usize, source: LumaSourceKind) -> usize {
        rank_bytes(width).saturating_add(cached_row_bytes(width, source))
    }
}

fn rank_bytes(width: usize) -> usize {
    width.saturating_add(4).saturating_mul(10)
}

fn cached_row_bytes(width: usize, source: LumaSourceKind) -> usize {
    if matches!(
        source,
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
    ) {
        width.saturating_mul(PAIR_SOURCE_ROWS)
    } else {
        0
    }
}

/// Whether [`median_adjacent_rows_5x5`] owns this configuration and source.
pub(crate) fn median_5x5_pair_route_applies(config: BlurConfig, source: LumaSourceKind) -> bool {
    config.radius == 2
        && config.border == BorderMode::Clamp
        && matches!(
            source,
            LumaSourceKind::Native
                | LumaSourceKind::Nv12
                | LumaSourceKind::Yuyv
                | LumaSourceKind::Uyvy
                | LumaSourceKind::PackedColor(_)
        )
}

/// Writes output row `y` and, when present, row `y + 1`.
pub(crate) fn median_adjacent_rows_5x5(
    src: &LumaRows<'_>,
    y: usize,
    first_dst: &mut [u8],
    second_dst: Option<&mut [u8]>,
    scratch: &mut Median5x5PairScratch,
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))] backend_plan: Option<
        eidos_frame::row_kernels::Median5x5RowPairPlan,
    >,
) -> EidosResult<()> {
    let width = src.width();
    let last = src.len().saturating_sub(1);
    let ys: [usize; PAIR_SOURCE_ROWS] = [
        y.saturating_sub(2),
        y.saturating_sub(1),
        y,
        (y + 1).min(last),
        (y + 2).min(last),
        (y + 3).min(last),
    ];
    let row_count = if second_dst.is_some() {
        PAIR_SOURCE_ROWS
    } else {
        PAIR_SOURCE_ROWS - 1
    };

    let native;
    let rows: [&[u8]; PAIR_SOURCE_ROWS] = match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            native = [
                src.row(ys[0])?,
                src.row(ys[1])?,
                src.row(ys[2])?,
                src.row(ys[3])?,
                src.row(ys[4])?,
                src.row(ys[row_count - 1])?,
            ];
            native.each_ref().map(|row| row.data())
        }
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            for &yy in &ys[..row_count] {
                ensure_packed_luma_cache_row(src, width, yy, &mut scratch.rows, &mut scratch.tags)?;
            }
            let cached = &scratch.rows;
            ys.map(|yy| packed_luma_cache_row_with_slots(cached, width, yy, PAIR_SOURCE_ROWS))
        }
    };
    if rows[..row_count].iter().any(|row| row.len() < width) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "median 5x5 source row is shorter than visible width",
        });
    }
    if first_dst.len() < width || second_dst.as_ref().is_some_and(|dst| dst.len() < width) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "median 5x5 destination row is shorter than visible width",
        });
    }

    let Some(second_dst) = second_dst else {
        eidos_frame::row_kernels::median_5x5_u8_clamp_row_sorted_columns(
            [rows[0], rows[1], rows[2], rows[3], rows[4]],
            width,
            first_dst,
            &mut scratch.ranks,
        );
        return Ok(());
    };
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    if let Some(plan) = backend_plan {
        plan.execute(rows, width, first_dst, second_dst, &mut scratch.ranks);
        return Ok(());
    }
    median_5x5_u8_clamp_row_pair_sorted_columns(
        rows,
        width,
        first_dst,
        second_dst,
        &mut scratch.ranks,
    );
    Ok(())
}

impl crate::scratch_pool::Reusable for Median5x5PairScratch {
    type Shape = (usize, LumaSourceKind);

    fn build((width, source): (usize, LumaSourceKind)) -> Self {
        Self::new(width, source)
    }

    fn reset(&mut self, (width, source): (usize, LumaSourceKind)) -> bool {
        self.tags = [usize::MAX; PAIR_SOURCE_ROWS];
        crate::scratch_pool::fits(&self.ranks, rank_bytes(width))
            && crate::scratch_pool::fits(&self.rows, cached_row_bytes(width, source))
    }
}
