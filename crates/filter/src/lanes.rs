//! Row drivers for filter kernels written once over [`U8x`].

#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{F32x, Lane1, U8x};

/// One step of a row kernel at column `x`, written once for every lane type.
pub(crate) trait LaneStep {
    fn step<V: U8x>(&mut self, x: usize);
}

/// Runs `kernel` over `start..end` in full `V` registers, then single lanes
/// for the tail. Returns how many columns the full registers covered.
#[inline(always)]
pub(crate) fn run_lanes<V: U8x, K: LaneStep>(kernel: &mut K, start: usize, end: usize) -> usize {
    let mut x = start;
    while x + V::LANES <= end {
        kernel.step::<V>(x);
        x += V::LANES;
    }
    let vector = x.saturating_sub(start);
    while x < end {
        kernel.step::<Lane1>(x);
        x += 1;
    }
    vector
}

/// [`run_lanes`] for kernels whose output columns depend only on inputs
/// they never write: a tail shorter than a register reruns the register
/// that ends at `end`, rewriting some columns with the same values, instead
/// of stepping single lanes (up to 31 on AVX2). Returns the columns full
/// registers covered.
#[inline(always)]
pub(crate) fn run_lanes_overlapping<V: U8x, K: LaneStep>(
    kernel: &mut K,
    start: usize,
    end: usize,
) -> usize {
    if end.saturating_sub(start) < V::LANES {
        return run_lanes::<V, K>(kernel, start, end);
    }
    let mut x = start;
    while x + V::LANES <= end {
        kernel.step::<V>(x);
        x += V::LANES;
    }
    if x < end {
        kernel.step::<V>(end - V::LANES);
    }
    end - start
}

/// Where a row's luma samples sit for vector taps: contiguous bytes, or
/// the even bytes of YUYV pairs. Both read in place, so a derived-luma row
/// needs no scratch copy.
pub(crate) trait LumaTaps: Copy {
    /// Bytes per luma sample in the row.
    const STRIDE: usize;
    /// The `V::LANES` luma samples starting at sample `x` of `row`.
    fn load<V: U8x>(row: &[u8], x: usize) -> V;
}

/// Luma bytes stored one per sample.
#[derive(Clone, Copy)]
pub(crate) struct NativeTaps;

impl LumaTaps for NativeTaps {
    const STRIDE: usize = 1;
    #[inline(always)]
    fn load<V: U8x>(row: &[u8], x: usize) -> V {
        V::load(&row[x..][..V::LANES])
    }
}

/// YUYV rows: luma is the even byte of each `[Y, U|V]` pair.
#[derive(Clone, Copy)]
pub(crate) struct YuyvTaps;

impl LumaTaps for YuyvTaps {
    const STRIDE: usize = 2;
    #[inline(always)]
    fn load<V: U8x>(row: &[u8], x: usize) -> V {
        V::load2(&row[2 * x..][..2 * V::LANES])[0]
    }
}

/// Loads the register at column `x` of `row`. Kernels call helpers like
/// this rather than closures: closures do not inherit the dispatch entry's
/// target features, so vector code inside them would not inline.
#[inline(always)]
pub(crate) fn load_at<V: U8x>(row: &[u8], x: usize) -> V {
    V::load(&row[x..x + V::LANES])
}

/// `value.round().clamp(0.0, 255.0) as u8` in 32-bit lanes, exactly.
/// Rounding is monotonic, so clamping first changes nothing. `value` must
/// not be NaN.
#[inline(always)]
pub(crate) fn round_to_u8<F: F32x>(value: F) -> F::I32 {
    value
        .max(F::splat(0.0))
        .min(F::splat(255.0))
        .round_half_away()
}

/// The register width and backend [`eidos_frame::vector::dispatch`] selects
/// in this build and on this machine, for once-per-frame route choices.
pub(crate) fn dispatched_lanes() -> (usize, eidos_core::CvBackendKind) {
    struct Probe;
    impl eidos_frame::vector::U8Kernel for Probe {
        type Output = usize;
        fn run<V: U8x>(self) -> usize {
            V::LANES
        }
    }
    eidos_frame::vector::dispatch(Probe)
}

/// Whether a route takes its vector kernel on the backend
/// [`eidos_frame::vector::dispatch`] selects: always with x86 and NEON
/// lanes, and on `wide` or the portable arrays only where the caller says
/// those measured faster than its scalar rows. Checked once per frame.
pub(crate) fn vector_route(wide: bool, arrays: bool) -> bool {
    match dispatched_lanes().1 {
        eidos_core::CvBackendKind::PortableSimd => wide,
        eidos_core::CvBackendKind::ScalarSpecialized => arrays,
        _ => true,
    }
}

/// `row` shifted by zero, one and two columns, each exactly `count` long:
/// the three horizontal taps of a 3x3 kernel's interior columns. Exact
/// lengths let lane loads drop their bounds checks.
#[inline]
pub(crate) fn shifted_views(row: &[u8], count: usize) -> [&[u8]; 3] {
    let start = |dx: usize| dx.min(row.len());
    [
        &row[start(0)..][..count],
        &row[start(1)..][..count],
        &row[start(2)..][..count],
    ]
}

/// Worker-local decoded luma rows keyed by source row, so kernels that read
/// contiguous luma can run on derived-luma sources (YUYV, packed color).
/// Operations pool them across calls (see [`crate::scratch_pool`]).
pub(crate) struct LumaRing<const SLOTS: usize> {
    rows: Vec<u8>,
    tags: [usize; SLOTS],
    width: usize,
}

impl<const SLOTS: usize> LumaRing<SLOTS> {
    /// A ring of rows `width` long; a zero width allocates nothing.
    pub(crate) fn new(width: usize) -> Self {
        Self {
            rows: vec![0; Self::bytes(width)],
            tags: [usize::MAX; SLOTS],
            width,
        }
    }

    /// Bytes one ring of rows `width` long holds.
    pub(crate) fn bytes(width: usize) -> usize {
        width.saturating_mul(SLOTS)
    }

    /// Bytes the ring holds.
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.rows.capacity()
    }

    /// Decodes source row `y` into its slot unless it is already there.
    pub(crate) fn ensure(
        &mut self,
        src: &eidos_frame::LumaRows<'_>,
        y: usize,
    ) -> crate::EidosResult<()> {
        let slot = y % SLOTS;
        if self.tags[slot] != y {
            let out = &mut self.rows[slot * self.width..][..self.width];
            if src.row(y)?.copy_luma_to(out)? != self.width {
                return Err(eidos_core::EidosError::InvalidFrameDescriptor {
                    reason: "luma ring row is shorter than visible width",
                });
            }
            self.tags[slot] = y;
        }
        Ok(())
    }

    /// Decoded row `y`; [`LumaRing::ensure`] must have run for it.
    pub(crate) fn row(&self, y: usize) -> &[u8] {
        let slot = y % SLOTS;
        debug_assert_eq!(self.tags[slot], y);
        &self.rows[slot * self.width..][..self.width]
    }
}

impl<const SLOTS: usize> crate::scratch_pool::Reusable for LumaRing<SLOTS> {
    type Shape = usize;

    fn build(width: usize) -> Self {
        Self::new(width)
    }

    fn reset(&mut self, width: usize) -> bool {
        self.tags = [usize::MAX; SLOTS];
        self.width == width && crate::scratch_pool::fits(&self.rows, Self::bytes(width))
    }
}

/// Runs `row_fn(rows, dst)` for every output row `y`, where `rows` are the
/// clamped source luma rows `y - 1`, `y` and `y + 1`, each exactly `width`
/// long, and `dst` is the output row cut to `width`. Native rows are
/// borrowed; derived rows are decoded once into a worker-local [`LumaRing`].
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn for_each_clamped_row_triple<F>(
    src: &eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    rings: &eidos_frame::worker_scratch::WorkerScratchPool<LumaRing<3>>,
    row_fn: F,
) -> crate::EidosResult<eidos_frame::row_execution::RowExecutionReport>
where
    F: Fn([&[u8]; 3], &mut [u8]) + Sync,
{
    let width = src.width();
    let last = src.len().saturating_sub(1);
    let derived = clamped_triple_ring_bytes(src) != 0;
    eidos_frame::row_execution::for_each_visible_row_mut_with_state(
        dst,
        0,
        crate::scratch_pool::task_scratch(rings, if derived { width } else { 0 }),
        |ring, y, dst| {
            let ys = [y.saturating_sub(1), y, (y + 1).min(last)];
            let native;
            let rows: [&[u8]; 3] = if derived {
                for yy in ys {
                    ring.ensure(src, yy)?;
                }
                ys.map(|yy| ring.row(yy))
            } else {
                native = [src.row(ys[0])?, src.row(ys[1])?, src.row(ys[2])?];
                let [a, b, c] = native.each_ref().map(|row| row.data().get(..width));
                match (a, b, c) {
                    (Some(a), Some(b), Some(c)) => [a, b, c],
                    _ => {
                        return Err(eidos_core::EidosError::InvalidFrameDescriptor {
                            reason: "luma source row is shorter than visible width",
                        });
                    }
                }
            };
            let dst = dst.get_mut(..width).ok_or_else(|| {
                eidos_core::EidosError::InvalidFrameDescriptor {
                    reason: "destination row is shorter than visible width",
                }
            })?;
            row_fn(rows, dst);
            Ok(())
        },
    )
}

/// Bytes of one worker's [`for_each_clamped_row_triple`] ring for `src`.
pub(crate) fn clamped_triple_ring_bytes(src: &eidos_frame::LumaRows<'_>) -> usize {
    match src.kind() {
        eidos_frame::LumaSourceKind::Yuyv
        | eidos_frame::LumaSourceKind::Uyvy
        | eidos_frame::LumaSourceKind::PackedColor(_) => LumaRing::<3>::bytes(src.width()),
        eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12 => 0,
    }
}
