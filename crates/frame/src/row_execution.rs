//! Safe serial and Rayon execution over mutable visible frame rows.
//!
//! The dispatcher owns the stride-aware splitting needed to hand independent
//! rows to workers without exposing row padding. Callers keep algorithm policy
//! in a small row closure and may immutably capture source rows.

use crate::{EidosError, EidosResult, FrameFormatClass, FrameLease, FrameRef};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Minimum visible bytes assigned to each Rayon worker by [`RowExecutionPolicy::Auto`].
///
/// The row-count gate below is applied as well. Keeping this value here gives
/// all row-streaming operations the same conservative parallel break-even
/// point instead of growing per-operation thresholds.
pub const AUTO_MIN_VISIBLE_BYTES_PER_WORKER: usize = 64 * 1024;

/// AArch64's shared memory system is commonly saturated by one efficient
/// native row kernel well before the generic byte-count gate is reached.
/// These larger break-even points apply only when a caller identifies that
/// kind of work; balanced/default traversal keeps its existing behavior.
#[cfg(all(feature = "rayon", target_arch = "aarch64"))]
const AUTO_MIN_BANDWIDTH_BYTES_PER_WORKER: usize = 4 * 1024 * 1024;
#[cfg(all(feature = "rayon", target_arch = "aarch64"))]
const AUTO_MIN_LIGHT_NATIVE_BYTES_PER_WORKER: usize = 2 * 1024 * 1024;

/// Bandwidth-bound work below this many visible bytes in total runs
/// serially: Rayon's fixed per-call cost then outweighs the split. It is
/// the light-kernel gate: on a 4-worker Ryzen 9 5900X pool, banded copies
/// lost at 480p (0.64x) and won from 900 KB on a loaded host: 1.2x for
/// 720p luma flips, 1.3x for 720p mask copies, 1.4-1.5x for VGA RGB24
/// flips and 1.6x for 720p mask downscales (a quieter pass saw ties).
#[cfg(feature = "rayon")]
const AUTO_MIN_BANDWIDTH_TOTAL_BYTES: usize = LIGHT_KERNEL_MIN_BYTES;

#[cfg(feature = "rayon")]
const AUTO_MIN_ROWS_PER_WORKER: usize = 2;
const RAYON_TASKS_PER_WORKER: usize = 4;

/// Visible bytes below which [`light_kernel_policy`] keeps a whole-frame
/// byte kernel (a compare, combine, copy or invert per byte, run once per
/// band) on the calling thread. Handing a call to Rayon costs about 7-10 us
/// on a Ryzen 9 5900X however many workers take it: at 640x480 (300 KiB)
/// such kernels ran 1.3-2.0x slower on four Rayon workers than serially, at
/// 1280x720 (900 KiB) 1.2-1.6x faster.
const LIGHT_KERNEL_MIN_BYTES: usize = 512 * 1024;

/// The shared total-byte gate for light kernels: [`auto_policy_with_min_bytes`]
/// at 512 KiB (`LIGHT_KERNEL_MIN_BYTES`). Operations whose rows measured a
/// different break-even pass their own total. On AArch64 the Auto policy's
/// per-worker gates still apply above it.
#[must_use]
pub fn light_kernel_policy(visible_bytes: usize) -> RowExecutionPolicy {
    auto_policy_with_min_bytes(visible_bytes, LIGHT_KERNEL_MIN_BYTES)
}

/// Requested scheduling policy for a mutable row traversal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RowExecutionPolicy {
    /// Select Rayon only when the active pool and visible work justify it.
    #[default]
    Auto,
    /// Always run the traversal on the calling thread.
    Serial,
    /// Use the active Rayon pool regardless of the automatic work gate.
    ///
    /// This returns an error when `eidos-frame` was built without its `rayon`
    /// feature.
    Rayon,
}

/// Relative cost of the row closure used by automatic scheduling.
///
/// This is deliberately a small semantic hint rather than an operation ID or
/// CPU-model table. Callers describe the selected kernel after format/backend
/// dispatch, while [`RowExecutionPolicy::Serial`] and
/// [`RowExecutionPolicy::Rayon`] remain unconditional expert overrides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RowExecutionWorkHint {
    /// General row work with the historical automatic break-even point.
    #[default]
    Balanced,
    /// Copy/fill/gather work whose throughput is primarily memory bandwidth.
    BandwidthBound,
    /// A low-arithmetic native SIMD kernel that can finish before Rayon
    /// scheduling and shared-memory traffic amortize on AArch64.
    LightNative,
    /// Arithmetic-heavy work expected to scale across independent rows.
    ComputeHeavy,
}

/// Backend actually used by a completed mutable row traversal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowExecutionMode {
    Serial,
    Rayon,
}

/// Scheduling details for a completed mutable row traversal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowExecutionReport {
    mode: RowExecutionMode,
    worker_threads: usize,
    rows: usize,
    visible_bytes: usize,
}

impl RowExecutionReport {
    pub const fn mode(self) -> RowExecutionMode {
        self.mode
    }

    pub const fn used_rayon(self) -> bool {
        matches!(self.mode, RowExecutionMode::Rayon)
    }

    /// Number of worker threads available to the selected backend.
    ///
    /// Serial execution reports one. Rayon execution reports the size of the
    /// active pool; an individual call is not guaranteed to occupy every
    /// worker for its full duration.
    pub const fn worker_threads(self) -> usize {
        self.worker_threads
    }

    pub const fn rows(self) -> usize {
        self.rows
    }

    pub const fn visible_bytes(self) -> usize {
        self.visible_bytes
    }

    /// The executor this traversal ran on, as operation telemetry names it.
    pub const fn parallelism(self) -> eidos_core::CvParallelismKind {
        ExecutionSummary::from_rows(self).parallelism()
    }

    /// Records this traversal's executor and worker count as the operation's
    /// selected parallelism.
    pub fn record_into(self, metrics: &mut eidos_core::CvMetricsState) {
        ExecutionSummary::from_rows(self).record_into(metrics);
    }
}

/// The executor an operation used, merged across all of its traversals.
///
/// Multi-pass operations fold each pass in with [`ExecutionSummary::merge`]:
/// the operation counts as parallel if any pass ran on Rayon, and reports the
/// largest worker pool it used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecutionSummary {
    used_rayon: bool,
    worker_threads: usize,
}

impl ExecutionSummary {
    pub const fn serial() -> Self {
        Self {
            used_rayon: false,
            worker_threads: 1,
        }
    }

    pub const fn from_rows(report: RowExecutionReport) -> Self {
        Self {
            used_rayon: report.used_rayon(),
            worker_threads: report.worker_threads(),
        }
    }

    pub const fn from_parallelism(
        parallelism: eidos_core::CvParallelismKind,
        worker_threads: usize,
    ) -> Self {
        Self {
            used_rayon: matches!(parallelism, eidos_core::CvParallelismKind::Rayon),
            worker_threads,
        }
    }

    pub fn merge(&mut self, other: impl Into<Self>) {
        let other = other.into();
        self.used_rayon |= other.used_rayon;
        self.worker_threads = self.worker_threads.max(other.worker_threads);
    }

    pub const fn used_rayon(self) -> bool {
        self.used_rayon
    }

    pub const fn worker_threads(self) -> usize {
        if self.worker_threads == 0 {
            1
        } else {
            self.worker_threads
        }
    }

    pub const fn parallelism(self) -> eidos_core::CvParallelismKind {
        if self.used_rayon {
            eidos_core::CvParallelismKind::Rayon
        } else {
            eidos_core::CvParallelismKind::Serial
        }
    }

    /// Sets this executor on a call record.
    pub const fn on(self, run: eidos_core::CvRun) -> eidos_core::CvRun {
        run.with_parallelism(self.parallelism(), self.worker_threads())
    }

    /// Records the executor and worker count as the operation's selected
    /// parallelism.
    pub fn record_into(self, metrics: &mut eidos_core::CvMetricsState) {
        metrics.select_parallelism(self.parallelism(), self.worker_threads());
    }
}

impl Default for ExecutionSummary {
    fn default() -> Self {
        Self::serial()
    }
}

impl From<RowExecutionReport> for ExecutionSummary {
    fn from(report: RowExecutionReport) -> Self {
        Self::from_rows(report)
    }
}

/// Returns whether the shared automatic row scheduler would select Rayon for
/// this amount of visible work in the active pool.
///
/// Multi-phase operations use this before choosing between a low-memory
/// stateful row ring and a full intermediate whose independent rows can be
/// processed by the same pool. Keeping the decision here prevents composite
/// operations from duplicating (and drifting from) the executor's gates.
#[must_use]
pub fn auto_prefers_rayon(rows: usize, visible_bytes: usize) -> bool {
    auto_prefers_rayon_with_hint(rows, visible_bytes, RowExecutionWorkHint::Balanced)
}

/// Threads in the active Rayon pool: the most tasks a Rayon traversal runs
/// at once. One without the `rayon` feature.
#[must_use]
pub fn rayon_worker_threads() -> usize {
    #[cfg(feature = "rayon")]
    {
        rayon::current_num_threads().max(1)
    }
    #[cfg(not(feature = "rayon"))]
    {
        1
    }
}

/// [`RowExecutionPolicy::Auto`], or `Serial` below `min_bytes` visible
/// bytes: a per-operation gate for light rows, whose serial pass beats
/// Rayon's fixed per-call cost (7-12 us for a 4-worker pool entered from
/// outside it on a loaded x86-64 host) well past the shared gate. The cost
/// is per call, not per worker, so the gate is a total. `Auto` still
/// applies its own gates.
#[must_use]
pub fn auto_policy_with_min_bytes(visible_bytes: usize, min_bytes: usize) -> RowExecutionPolicy {
    if visible_bytes < min_bytes {
        RowExecutionPolicy::Serial
    } else {
        RowExecutionPolicy::Auto
    }
}

/// Hint-aware variant of [`auto_prefers_rayon`].
#[must_use]
pub fn auto_prefers_rayon_with_hint(
    rows: usize,
    visible_bytes: usize,
    hint: RowExecutionWorkHint,
) -> bool {
    matches!(
        selected_mode_with_hint(RowExecutionPolicy::Auto, rows, visible_bytes, hint),
        Ok((RowExecutionMode::Rayon, _))
    )
}

/// The executor `policy` selects, in the active pool on this target, for a
/// traversal of `rows` rows and `visible_bytes` bytes of `hint` work: the
/// decision the traversals themselves make, for callers and tests that need
/// the route without duplicating the thresholds.
pub fn planned_parallelism(
    policy: RowExecutionPolicy,
    hint: RowExecutionWorkHint,
    rows: usize,
    visible_bytes: usize,
) -> EidosResult<eidos_core::CvParallelismKind> {
    let (mode, _) = selected_mode_with_hint(policy, rows, visible_bytes, hint)?;
    Ok(match mode {
        RowExecutionMode::Serial => eidos_core::CvParallelismKind::Serial,
        RowExecutionMode::Rayon => eidos_core::CvParallelismKind::Rayon,
    })
}

/// Applies a fallible closure to every visible mutable row in a frame plane.
///
/// This is the default [`RowExecutionPolicy::Auto`] entry point. The closure
/// receives `(row_index, visible_row_bytes)`; stride padding is never included
/// and is never modified by the dispatcher. A closure may immutably capture
/// source rows because only `Sync` is required of the capture.
///
/// If a closure returns an error, rows already visited may remain modified.
pub fn for_each_visible_row_mut<F>(
    frame: &mut FrameLease,
    plane_index: usize,
    row_fn: F,
) -> EidosResult<RowExecutionReport>
where
    F: Fn(usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    for_each_visible_row_mut_with_policy(frame, plane_index, RowExecutionPolicy::Auto, row_fn)
}

/// Applies a fallible closure to every visible mutable row using `policy`.
///
/// The Rayon route splits the plane into disjoint safe bands and then exposes
/// one visible row at a time to `row_fn`. No temporary contiguous image and no
/// unsafe pointer reconstruction are used.
pub fn for_each_visible_row_mut_with_policy<F>(
    frame: &mut FrameLease,
    plane_index: usize,
    policy: RowExecutionPolicy,
    row_fn: F,
) -> EidosResult<RowExecutionReport>
where
    F: Fn(usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    for_each_visible_row_mut_with_policy_and_hint(
        frame,
        plane_index,
        policy,
        RowExecutionWorkHint::Balanced,
        row_fn,
    )
}

/// Applies a row closure with automatic scheduling informed by `hint`.
pub fn for_each_visible_row_mut_with_hint<F>(
    frame: &mut FrameLease,
    plane_index: usize,
    hint: RowExecutionWorkHint,
    row_fn: F,
) -> EidosResult<RowExecutionReport>
where
    F: Fn(usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    for_each_visible_row_mut_with_policy_and_hint(
        frame,
        plane_index,
        RowExecutionPolicy::Auto,
        hint,
        row_fn,
    )
}

/// Copies `src` into `dst`. A single `memcpy` of a very large plane crosses
/// glibc's non-temporal threshold, whose streaming stores measured 2-3x
/// slower than cached copies on a Ryzen 9 5900X (a 33 MB plane: 4.7-8.0 ms
/// as one call, 2.5 ms in 1 MiB chunks). Below the threshold one call is
/// fastest, so only planes past it are split.
#[inline]
fn copy_in_chunks(dst: &mut [u8], src: &[u8]) {
    const SINGLE_CALL_LIMIT: usize = 24 << 20;
    const CHUNK: usize = 1 << 20;
    if src.len() <= SINGLE_CALL_LIMIT {
        dst.copy_from_slice(src);
        return;
    }
    for (dst, src) in dst.chunks_mut(CHUNK).zip(src.chunks(CHUNK)) {
        dst.copy_from_slice(src);
    }
}

/// Copies one visible plane while preserving stride padding.
///
/// Tight serial planes use one contiguous copy. Strided planes and calls for
/// which the automatic scheduler selects Rayon use the shared row executor,
/// so callers get the same scheduling report as other row-streaming kernels.
pub fn copy_visible_plane<'a>(
    src: impl Into<FrameRef<'a>>,
    dst: &mut FrameLease,
    plane_index: usize,
) -> EidosResult<RowExecutionReport> {
    copy_visible_plane_with_policy(src, dst, plane_index, RowExecutionPolicy::Auto)
}

/// Policy-selectable variant of [`copy_visible_plane`].
pub fn copy_visible_plane_with_policy<'a>(
    src: impl Into<FrameRef<'a>>,
    dst: &mut FrameLease,
    plane_index: usize,
    policy: RowExecutionPolicy,
) -> EidosResult<RowExecutionReport> {
    let src = src.into();
    crate::validate_no_alias_if_required_ref(src, dst)?;
    let src_shape = src.plane_shape(plane_index)?;
    let dst_shape = dst.plane_shape(plane_index)?;
    let height = src_shape.height;
    if src_shape.row_bytes != dst_shape.row_bytes || src_shape.height != dst_shape.height {
        return Err(EidosError::IncompatibleFrames {
            reason: "visible plane dimensions differ",
        });
    }

    let visible_bytes = src_shape.row_bytes.saturating_mul(height);
    let (mode, worker_threads) = selected_mode_with_hint(
        policy,
        height,
        visible_bytes,
        RowExecutionWorkHint::BandwidthBound,
    )?;
    if mode == RowExecutionMode::Serial
        && let Some(src_data) = src.try_as_contiguous_visible_plane(plane_index)?
        && let Some(mut dst_data) = dst.try_as_contiguous_visible_plane_mut(plane_index)?
    {
        copy_in_chunks(dst_data.data(), src_data.data());
        return Ok(RowExecutionReport {
            mode,
            worker_threads,
            rows: height,
            visible_bytes,
        });
    }

    // Tight planes copy each Rayon band in one call.
    let src_rows = src.visible_rows(plane_index)?;
    let src_tight = src.try_as_contiguous_visible_plane(plane_index)?;
    let row_bytes = src_shape.row_bytes;
    for_each_visible_band_mut_with_policy_and_hint(
        dst,
        plane_index,
        policy,
        RowExecutionWorkHint::BandwidthBound,
        |start, mut band| {
            let (count, stride) = (band.len(), band.stride());
            let data = band.data_mut();
            if stride == row_bytes
                && let Some(ref src) = src_tight
            {
                let span = start * row_bytes..(start + count) * row_bytes;
                let src = src
                    .data()
                    .get(span)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "visible plane copy source is shorter than its visible span",
                    })?;
                copy_in_chunks(&mut data[..count * row_bytes], src);
                return Ok(());
            }
            for row in 0..count {
                let src_row =
                    src_rows
                        .row(start + row)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "visible plane copy source row is outside frame data",
                        })?;
                data[row * stride..row * stride + row_bytes].copy_from_slice(src_row.data());
            }
            Ok(())
        },
    )
}

/// Copies a rectangular source window into the whole visible destination plane.
///
/// `source_x_bytes` is a byte offset within each visible source row and
/// `source_y` is a visible source row. The destination's visible row width and
/// height define the copied window. Callers that work in pixels remain
/// responsible for converting and validating pixel alignment before this
/// byte-oriented frame primitive is called.
///
/// The serial route validates both layouts and their backing spans once, then
/// copies directly between borrowed plane slices. Automatic and explicit
/// Rayon execution retain the shared bandwidth-bound row scheduler.
pub fn copy_visible_plane_window(
    src: &FrameLease,
    dst: &mut FrameLease,
    plane_index: usize,
    source_x_bytes: usize,
    source_y: usize,
) -> EidosResult<RowExecutionReport> {
    copy_visible_plane_window_with_policy(
        src,
        dst,
        plane_index,
        source_x_bytes,
        source_y,
        RowExecutionPolicy::Auto,
    )
}

/// Policy-selectable variant of [`copy_visible_plane_window`].
pub fn copy_visible_plane_window_with_policy(
    src: &FrameLease,
    dst: &mut FrameLease,
    plane_index: usize,
    source_x_bytes: usize,
    source_y: usize,
    policy: RowExecutionPolicy,
) -> EidosResult<RowExecutionReport> {
    let mut copy = validate_visible_plane_copy_pair(src, dst)?;
    copy.copy_window_with_policy(plane_index, source_x_bytes, source_y, policy)
}

/// A source/destination pair proven readable, writable, and non-aliasing.
///
/// The fields are private so safe callers can obtain this guard only through
/// [`validate_visible_plane_copy_pair`]. Holding both borrows keeps the
/// non-alias proof valid while raw plane spans are borrowed for copying.
pub struct ValidatedVisiblePlaneCopy<'src, 'dst> {
    src: FrameRef<'src>,
    dst: &'dst mut FrameLease,
    source_format_class: FrameFormatClass,
}

impl ValidatedVisiblePlaneCopy<'_, '_> {
    pub const fn source_format_class(&self) -> FrameFormatClass {
        self.source_format_class
    }

    pub fn copy_window(
        &mut self,
        plane_index: usize,
        source_x_bytes: usize,
        source_y: usize,
    ) -> EidosResult<RowExecutionReport> {
        self.copy_window_with_policy(
            plane_index,
            source_x_bytes,
            source_y,
            RowExecutionPolicy::Auto,
        )
    }

    pub fn copy_window_with_policy(
        &mut self,
        plane_index: usize,
        source_x_bytes: usize,
        source_y: usize,
        policy: RowExecutionPolicy,
    ) -> EidosResult<RowExecutionReport> {
        copy_visible_plane_window_validated_with_policy(
            self.src,
            self.dst,
            plane_index,
            source_x_bytes,
            source_y,
            policy,
        )
    }
}

/// Validates and borrows a frame pair for one or more visible-plane copies.
///
/// Validation order is aliasing, source readability, then destination
/// writability. Operation facades can acquire this guard at the matching point
/// in their public contract, inspect the validated source format, and perform
/// a window copy without repeating whole-frame validation.
pub fn validate_visible_plane_copy_pair<'src, 'dst>(
    src: impl Into<FrameRef<'src>>,
    dst: &'dst mut FrameLease,
) -> EidosResult<ValidatedVisiblePlaneCopy<'src, 'dst>> {
    let src = src.into();
    crate::validate_no_alias_if_required_ref(src, dst)?;
    let source_format_class = crate::validate_readable_ref(src)?;
    crate::validate_writable(dst)?;
    Ok(ValidatedVisiblePlaneCopy {
        src,
        dst,
        source_format_class,
    })
}

fn copy_visible_plane_window_validated_with_policy(
    src: FrameRef<'_>,
    dst: &mut FrameLease,
    plane_index: usize,
    source_x_bytes: usize,
    source_y: usize,
    policy: RowExecutionPolicy,
) -> EidosResult<RowExecutionReport> {
    let source_shape = src.plane_shape(plane_index)?;
    let destination_shape = dst.plane_shape(plane_index)?;
    let source_row_bytes = source_shape.row_bytes;
    let source_rows = source_shape.height;
    let source_stride = source_shape.stride;
    let row_bytes = destination_shape.row_bytes;
    let rows = destination_shape.height;
    let destination_stride = destination_shape.stride;

    let source_right =
        source_x_bytes
            .checked_add(row_bytes)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "visible plane window horizontal span overflowed",
            })?;
    if source_right > source_row_bytes {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "visible plane window is outside the source row",
        });
    }
    let source_bottom = source_y
        .checked_add(rows)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "visible plane window vertical span overflowed",
        })?;
    if source_bottom > source_rows {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "visible plane window is outside the source rows",
        });
    }

    let source_start = source_y
        .checked_mul(source_stride)
        .and_then(|offset| offset.checked_add(source_x_bytes))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "visible plane window source offset overflowed",
        })?;
    let source_span_len = required_plane_span(rows, row_bytes, source_stride)?;
    let source_end =
        source_start
            .checked_add(source_span_len)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "visible plane window source span overflowed",
            })?;
    let destination_span_len = required_plane_span(rows, row_bytes, destination_stride)?;
    let visible_bytes = row_bytes.saturating_mul(rows);
    let (mode, worker_threads) = selected_mode_with_hint(
        policy,
        rows,
        visible_bytes,
        RowExecutionWorkHint::BandwidthBound,
    )?;

    let source_planes = src.planes();
    let source_plane =
        source_planes
            .get(plane_index)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "visible plane window source plane is missing",
            })?;
    let source_data = source_plane.data();
    let source_span = source_data.get(source_start..source_end).ok_or_else(|| {
        EidosError::InvalidFrameLayout {
            reason: "visible plane window source backing is too small".to_owned(),
        }
    })?;

    if mode == RowExecutionMode::Rayon {
        return for_each_visible_row_mut_with_policy_and_hint(
            dst,
            plane_index,
            RowExecutionPolicy::Rayon,
            RowExecutionWorkHint::BandwidthBound,
            |y, destination| {
                let source_start = y.saturating_mul(source_stride);
                let source = &source_span[source_start..source_start + row_bytes];
                destination.copy_from_slice(source);
                Ok(())
            },
        );
    }

    let mut destination_planes = dst.write().ok_or(EidosError::FrameNotWritable {
        mutability: crate::FrameMutability::ReadOnly,
    })?;
    let destination_plane =
        destination_planes
            .plane(plane_index)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "visible plane window destination plane is missing",
            })?;
    let destination_data = destination_plane.data;
    let destination_span = destination_data
        .get_mut(..destination_span_len)
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: "visible plane window destination backing is too small".to_owned(),
        })?;
    copy_window_rows_serial(
        source_span,
        destination_span,
        row_bytes,
        source_stride,
        destination_stride,
    );

    Ok(RowExecutionReport {
        mode,
        worker_threads,
        rows,
        visible_bytes,
    })
}

/// Policy-selectable variant of [`for_each_visible_row_mut_with_hint`].
///
/// `hint` affects only [`RowExecutionPolicy::Auto`]. Explicit serial and Rayon
/// policies preserve their unconditional behavior.
pub fn for_each_visible_row_mut_with_policy_and_hint<F>(
    frame: &mut FrameLease,
    plane_index: usize,
    policy: RowExecutionPolicy,
    hint: RowExecutionWorkHint,
    row_fn: F,
) -> EidosResult<RowExecutionReport>
where
    F: Fn(usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    let shape = frame.plane_shape(plane_index)?;
    let height = shape.height;
    {
        // This performs Styx's writability and complete layout validation and
        // grows owned storage when a valid lease has not materialized it yet.
        let rows = frame.visible_rows_mut(plane_index)?;
        debug_assert_eq!(rows.len(), height);
        debug_assert_eq!(rows.row_bytes(), shape.row_bytes);
        debug_assert_eq!(rows.stride(), shape.stride);
    }

    let visible_bytes = shape.row_bytes.saturating_mul(height);
    let (mode, worker_threads) = selected_mode_with_hint(policy, height, visible_bytes, hint)?;
    let required_len = required_plane_span(height, shape.row_bytes, shape.stride)?;

    let mut planes = frame.write().ok_or(EidosError::FrameNotWritable {
        mutability: crate::FrameMutability::ReadOnly,
    })?;
    let plane = planes
        .plane(plane_index)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "mutable row execution plane is missing",
        })?;
    let actual_len = plane.data.len();
    let data = plane
        .data
        .get_mut(..required_len)
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: format!(
                "mutable row execution plane is too small: expected {required_len} bytes, got {actual_len}"
            ),
        })?;

    match mode {
        RowExecutionMode::Serial => {
            run_serial_rows(data, height, shape.row_bytes, shape.stride, &row_fn)?;
        }
        RowExecutionMode::Rayon => {
            #[cfg(feature = "rayon")]
            run_rayon_rows(
                data,
                height,
                shape.row_bytes,
                shape.stride,
                worker_threads,
                &row_fn,
            )?;
            #[cfg(not(feature = "rayon"))]
            unreachable!("Rayon mode is rejected by selected_mode without the feature");
        }
    }

    Ok(RowExecutionReport {
        mode,
        worker_threads,
        rows: height,
        visible_bytes,
    })
}

/// Applies a fallible closure to every visible mutable row together with one
/// row-aligned mutable auxiliary slice.
///
/// The auxiliary storage must contain exactly `height * auxiliary_row_elements`
/// items. Both the frame row and auxiliary row are split into disjoint bands
/// before Rayon work begins, so callers can safely update typed model state
/// alongside a stride-padded output frame without pointer reconstruction.
pub fn for_each_visible_row_mut_with_aux<T, F>(
    frame: &mut FrameLease,
    plane_index: usize,
    auxiliary: &mut [T],
    auxiliary_row_elements: usize,
    row_fn: F,
) -> EidosResult<RowExecutionReport>
where
    T: Send,
    F: Fn(usize, &mut [u8], &mut [T]) -> EidosResult<()> + Sync,
{
    for_each_visible_row_mut_with_policy_and_aux(
        frame,
        plane_index,
        RowExecutionPolicy::Auto,
        auxiliary,
        auxiliary_row_elements,
        row_fn,
    )
}

/// Policy-selectable variant of [`for_each_visible_row_mut_with_aux`].
pub fn for_each_visible_row_mut_with_policy_and_aux<T, F>(
    frame: &mut FrameLease,
    plane_index: usize,
    policy: RowExecutionPolicy,
    auxiliary: &mut [T],
    auxiliary_row_elements: usize,
    row_fn: F,
) -> EidosResult<RowExecutionReport>
where
    T: Send,
    F: Fn(usize, &mut [u8], &mut [T]) -> EidosResult<()> + Sync,
{
    let shape = frame.plane_shape(plane_index)?;
    let height = shape.height;
    {
        let rows = frame.visible_rows_mut(plane_index)?;
        debug_assert_eq!(rows.len(), height);
        debug_assert_eq!(rows.row_bytes(), shape.row_bytes);
        debug_assert_eq!(rows.stride(), shape.stride);
    }
    validate_auxiliary_layout(
        auxiliary.len(),
        auxiliary_row_elements,
        height,
        "first auxiliary row width must be non-zero",
        "first auxiliary storage length does not match its row layout",
    )?;

    let visible_bytes = shape.row_bytes.saturating_mul(height);
    let (mode, worker_threads) = selected_mode(policy, height, visible_bytes)?;
    let required_len = required_plane_span(height, shape.row_bytes, shape.stride)?;
    let mut planes = frame.write().ok_or(EidosError::FrameNotWritable {
        mutability: crate::FrameMutability::ReadOnly,
    })?;
    let plane = planes
        .plane(plane_index)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "auxiliary mutable row execution plane is missing",
        })?;
    let actual_len = plane.data.len();
    let data = plane
        .data
        .get_mut(..required_len)
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: format!(
                "auxiliary mutable row execution plane is too small: expected {required_len} bytes, got {actual_len}"
            ),
        })?;

    match mode {
        RowExecutionMode::Serial => run_serial_rows_with_aux(
            data,
            height,
            shape.row_bytes,
            shape.stride,
            auxiliary,
            auxiliary_row_elements,
            &row_fn,
        )?,
        RowExecutionMode::Rayon => {
            #[cfg(feature = "rayon")]
            run_rayon_rows_with_aux(
                data,
                height,
                shape.row_bytes,
                shape.stride,
                auxiliary,
                auxiliary_row_elements,
                worker_threads,
                &row_fn,
            )?;
            #[cfg(not(feature = "rayon"))]
            unreachable!("Rayon mode is rejected by selected_mode without the feature");
        }
    }

    Ok(RowExecutionReport {
        mode,
        worker_threads,
        rows: height,
        visible_bytes,
    })
}

/// Applies a fallible closure to every visible mutable row together with two
/// independently typed, row-aligned mutable auxiliary slices.
pub fn for_each_visible_row_mut_with_two_aux<A, B, F>(
    frame: &mut FrameLease,
    plane_index: usize,
    first_auxiliary: &mut [A],
    first_row_elements: usize,
    second_auxiliary: &mut [B],
    second_row_elements: usize,
    row_fn: F,
) -> EidosResult<RowExecutionReport>
where
    A: Send,
    B: Send,
    F: Fn(usize, &mut [u8], &mut [A], &mut [B]) -> EidosResult<()> + Sync,
{
    for_each_visible_row_mut_with_policy_and_two_aux(
        frame,
        plane_index,
        RowExecutionPolicy::Auto,
        first_auxiliary,
        first_row_elements,
        second_auxiliary,
        second_row_elements,
        row_fn,
    )
}

/// Policy-selectable variant of [`for_each_visible_row_mut_with_two_aux`].
#[allow(clippy::too_many_arguments)]
pub fn for_each_visible_row_mut_with_policy_and_two_aux<A, B, F>(
    frame: &mut FrameLease,
    plane_index: usize,
    policy: RowExecutionPolicy,
    first_auxiliary: &mut [A],
    first_row_elements: usize,
    second_auxiliary: &mut [B],
    second_row_elements: usize,
    row_fn: F,
) -> EidosResult<RowExecutionReport>
where
    A: Send,
    B: Send,
    F: Fn(usize, &mut [u8], &mut [A], &mut [B]) -> EidosResult<()> + Sync,
{
    let shape = frame.plane_shape(plane_index)?;
    let height = shape.height;
    {
        let rows = frame.visible_rows_mut(plane_index)?;
        debug_assert_eq!(rows.len(), height);
        debug_assert_eq!(rows.row_bytes(), shape.row_bytes);
        debug_assert_eq!(rows.stride(), shape.stride);
    }
    validate_auxiliary_layout(
        first_auxiliary.len(),
        first_row_elements,
        height,
        "first auxiliary row width must be non-zero",
        "first auxiliary storage length does not match its row layout",
    )?;
    validate_auxiliary_layout(
        second_auxiliary.len(),
        second_row_elements,
        height,
        "second auxiliary row width must be non-zero",
        "second auxiliary storage length does not match its row layout",
    )?;

    let visible_bytes = shape.row_bytes.saturating_mul(height);
    let (mode, worker_threads) = selected_mode(policy, height, visible_bytes)?;
    let required_len = required_plane_span(height, shape.row_bytes, shape.stride)?;
    let mut planes = frame.write().ok_or(EidosError::FrameNotWritable {
        mutability: crate::FrameMutability::ReadOnly,
    })?;
    let plane = planes
        .plane(plane_index)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "two-auxiliary mutable row execution plane is missing",
        })?;
    let actual_len = plane.data.len();
    let data = plane
        .data
        .get_mut(..required_len)
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: format!(
                "two-auxiliary mutable row execution plane is too small: expected {required_len} bytes, got {actual_len}"
            ),
        })?;

    match mode {
        RowExecutionMode::Serial => run_serial_rows_with_two_aux(
            data,
            height,
            shape.row_bytes,
            shape.stride,
            first_auxiliary,
            first_row_elements,
            second_auxiliary,
            second_row_elements,
            &row_fn,
        )?,
        RowExecutionMode::Rayon => {
            #[cfg(feature = "rayon")]
            run_rayon_rows_with_two_aux(
                data,
                height,
                shape.row_bytes,
                shape.stride,
                first_auxiliary,
                first_row_elements,
                second_auxiliary,
                second_row_elements,
                worker_threads,
                &row_fn,
            )?;
            #[cfg(not(feature = "rayon"))]
            unreachable!("Rayon mode is rejected by selected_mode without the feature");
        }
    }

    Ok(RowExecutionReport {
        mode,
        worker_threads,
        rows: height,
        visible_bytes,
    })
}

/// Applies a fallible mutable row closure with lazily initialized worker-local state.
///
/// Serial execution initializes one state value. Rayon execution initializes
/// state per active task and reuses it for that task's rows, which is suitable
/// for row rings, temporary conversion buffers, and other scratch that must
/// never be shared between workers.
pub fn for_each_visible_row_mut_with_state<State, Init, F>(
    frame: &mut FrameLease,
    plane_index: usize,
    init: Init,
    row_fn: F,
) -> EidosResult<RowExecutionReport>
where
    State: Send,
    Init: Fn() -> State + Sync,
    F: Fn(&mut State, usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    for_each_visible_row_mut_with_policy_and_state(
        frame,
        plane_index,
        RowExecutionPolicy::Auto,
        init,
        row_fn,
    )
}

/// Stateful variant of [`for_each_visible_row_mut_with_policy`].
pub fn for_each_visible_row_mut_with_policy_and_state<State, Init, F>(
    frame: &mut FrameLease,
    plane_index: usize,
    policy: RowExecutionPolicy,
    init: Init,
    row_fn: F,
) -> EidosResult<RowExecutionReport>
where
    State: Send,
    Init: Fn() -> State + Sync,
    F: Fn(&mut State, usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    let shape = frame.plane_shape(plane_index)?;
    let height = shape.height;
    {
        let rows = frame.visible_rows_mut(plane_index)?;
        debug_assert_eq!(rows.len(), height);
        debug_assert_eq!(rows.row_bytes(), shape.row_bytes);
        debug_assert_eq!(rows.stride(), shape.stride);
    }

    let visible_bytes = shape.row_bytes.saturating_mul(height);
    let (mode, worker_threads) = selected_mode(policy, height, visible_bytes)?;
    let required_len = required_plane_span(height, shape.row_bytes, shape.stride)?;
    let mut planes = frame.write().ok_or(EidosError::FrameNotWritable {
        mutability: crate::FrameMutability::ReadOnly,
    })?;
    let plane = planes
        .plane(plane_index)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "stateful mutable row execution plane is missing",
        })?;
    let actual_len = plane.data.len();
    let data = plane
        .data
        .get_mut(..required_len)
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: format!(
                "stateful mutable row execution plane is too small: expected {required_len} bytes, got {actual_len}"
            ),
        })?;

    match mode {
        RowExecutionMode::Serial => {
            let mut state = init();
            run_serial_rows_with_state(
                data,
                height,
                shape.row_bytes,
                shape.stride,
                &mut state,
                &row_fn,
            )?;
        }
        RowExecutionMode::Rayon => {
            #[cfg(feature = "rayon")]
            run_rayon_rows_with_state(
                data,
                height,
                shape.row_bytes,
                shape.stride,
                worker_threads,
                &init,
                &row_fn,
            )?;
            #[cfg(not(feature = "rayon"))]
            unreachable!("Rayon mode is rejected by selected_mode without the feature");
        }
    }

    Ok(RowExecutionReport {
        mode,
        worker_threads,
        rows: height,
        visible_bytes,
    })
}

/// Applies a fallible closure to adjacent mutable row pairs with worker-local state.
///
/// The closure receives the first row index, that row, and the following row
/// when one exists. Pairing rows lets kernels share vertical work without a
/// temporary output row or unsafe pointer reconstruction. Rayon assigns whole
/// pairs to tasks, so both rows always remain in the same worker-local call.
pub fn for_each_visible_row_pair_mut_with_state<State, Init, F>(
    frame: &mut FrameLease,
    plane_index: usize,
    init: Init,
    row_pair_fn: F,
) -> EidosResult<RowExecutionReport>
where
    State: Send,
    Init: Fn() -> State + Sync,
    F: Fn(&mut State, usize, &mut [u8], Option<&mut [u8]>) -> EidosResult<()> + Sync,
{
    let shape = frame.plane_shape(plane_index)?;
    let height = shape.height;
    {
        let rows = frame.visible_rows_mut(plane_index)?;
        debug_assert_eq!(rows.len(), height);
        debug_assert_eq!(rows.row_bytes(), shape.row_bytes);
        debug_assert_eq!(rows.stride(), shape.stride);
    }

    let visible_bytes = shape.row_bytes.saturating_mul(height);
    let (mode, worker_threads) = selected_mode(RowExecutionPolicy::Auto, height, visible_bytes)?;
    let required_len = required_plane_span(height, shape.row_bytes, shape.stride)?;
    let mut planes = frame.write().ok_or(EidosError::FrameNotWritable {
        mutability: crate::FrameMutability::ReadOnly,
    })?;
    let plane = planes
        .plane(plane_index)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "paired mutable row execution plane is missing",
        })?;
    let actual_len = plane.data.len();
    let data = plane
        .data
        .get_mut(..required_len)
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: format!(
                "paired mutable row execution plane is too small: expected {required_len} bytes, got {actual_len}"
            ),
        })?;

    match mode {
        RowExecutionMode::Serial => {
            let mut state = init();
            run_serial_row_pairs_with_state(
                data,
                height,
                shape.row_bytes,
                shape.stride,
                &mut state,
                &row_pair_fn,
            )?;
        }
        RowExecutionMode::Rayon => {
            #[cfg(feature = "rayon")]
            run_rayon_row_pairs_with_state(
                data,
                height,
                shape.row_bytes,
                shape.stride,
                worker_threads,
                &init,
                &row_pair_fn,
            )?;
            #[cfg(not(feature = "rayon"))]
            unreachable!("Rayon mode is rejected by selected_mode without the feature");
        }
    }

    Ok(RowExecutionReport {
        mode,
        worker_threads,
        rows: height,
        visible_bytes,
    })
}

/// Applies a fallible closure to consecutive bands of `band_rows` visible
/// rows with lazily initialized worker-local state.
///
/// The closure receives the band's first row index and a [`BandRowsMut`]
/// over its rows (the last band may be shorter). Bands never share rows, so
/// tile algorithms whose statistics and writes stay inside a band of rows
/// run their bands independently. Scheduling is decided as for rows.
pub fn for_each_visible_band_mut_with_state<State, Init, F>(
    frame: &mut FrameLease,
    plane_index: usize,
    band_rows: usize,
    init: Init,
    band_fn: F,
) -> EidosResult<RowExecutionReport>
where
    State: Send,
    Init: Fn() -> State + Sync,
    F: Fn(&mut State, usize, BandRowsMut<'_>) -> EidosResult<()> + Sync,
{
    if band_rows == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "band row execution requires a non-zero band height",
        });
    }
    run_visible_bands(
        frame,
        plane_index,
        RowExecutionPolicy::Auto,
        RowExecutionWorkHint::Balanced,
        |_, _, _| band_rows,
        init,
        band_fn,
    )
}

/// Applies a fallible closure to the visible rows of a plane in as few
/// bands as the executor needs: the whole plane in one band when `policy`
/// selects serial execution for `hint` work, and the bands of
/// [`for_each_tight_band_mut`] when it selects Rayon. Light kernels over
/// tightly packed planes then run once per band, without a call per row;
/// unlike [`for_each_tight_band_mut`], padded planes work too.
pub fn for_each_visible_band_mut_with_policy_and_hint<F>(
    frame: &mut FrameLease,
    plane_index: usize,
    policy: RowExecutionPolicy,
    hint: RowExecutionWorkHint,
    band_fn: F,
) -> EidosResult<RowExecutionReport>
where
    F: Fn(usize, BandRowsMut<'_>) -> EidosResult<()> + Sync,
{
    run_visible_bands(
        frame,
        plane_index,
        policy,
        hint,
        |rows, visible_bytes, workers| match workers {
            Some(workers) => rayon_band_rows(rows, visible_bytes, workers),
            None => rows,
        },
        || (),
        |(), start, band| band_fn(start, band),
    )
}

/// Rows per band of a Rayon traversal over `rows` rows and `visible_bytes`
/// bytes on `workers` workers: bands of about 64 KiB, 4 to 16 per worker.
/// More bands rebalance work around workers that other processes preempt
/// (1.3x for HSV rows at 720p on a loaded host); fewer keep light rows'
/// per-band cost down.
fn rayon_band_rows(rows: usize, visible_bytes: usize, workers: usize) -> usize {
    let bands = (visible_bytes / (64 * 1024))
        .clamp(
            workers.saturating_mul(RAYON_TASKS_PER_WORKER),
            workers.saturating_mul(16),
        )
        .clamp(1, rows.max(1));
    rows.div_ceil(bands).max(1)
}

/// The band traversal behind [`for_each_visible_band_mut_with_state`] and
/// [`for_each_visible_band_mut_with_policy_and_hint`]: `band_rows(rows,
/// visible_bytes, workers)` sizes the bands, `workers` being the Rayon pool
/// size or `None` for a serial traversal.
fn run_visible_bands<State, Init, F>(
    frame: &mut FrameLease,
    plane_index: usize,
    policy: RowExecutionPolicy,
    hint: RowExecutionWorkHint,
    band_rows: impl Fn(usize, usize, Option<usize>) -> usize,
    init: Init,
    band_fn: F,
) -> EidosResult<RowExecutionReport>
where
    State: Send,
    Init: Fn() -> State + Sync,
    F: Fn(&mut State, usize, BandRowsMut<'_>) -> EidosResult<()> + Sync,
{
    let shape = frame.plane_shape(plane_index)?;
    let height = shape.height;
    {
        let rows = frame.visible_rows_mut(plane_index)?;
        debug_assert_eq!(rows.len(), height);
    }
    let visible_bytes = shape.row_bytes.saturating_mul(height);
    let (mode, worker_threads) = selected_mode_with_hint(policy, height, visible_bytes, hint)?;
    let band_rows = match mode {
        RowExecutionMode::Rayon => band_rows(height, visible_bytes, Some(worker_threads)),
        RowExecutionMode::Serial => band_rows(height, visible_bytes, None),
    }
    .max(1);
    let required_len = required_plane_span(height, shape.row_bytes, shape.stride)?;
    let mut planes = frame.write().ok_or(EidosError::FrameNotWritable {
        mutability: crate::FrameMutability::ReadOnly,
    })?;
    let plane = planes
        .plane(plane_index)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "band row execution plane is missing",
        })?;
    let actual_len = plane.data.len();
    let data = plane
        .data
        .get_mut(..required_len)
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: format!(
                "band row execution plane is too small: expected {required_len} bytes, got {actual_len}"
            ),
        })?;
    let band_span = band_rows.saturating_mul(shape.stride);
    let band = |start: usize, data| BandRowsMut {
        data,
        rows: band_rows.min(height - start),
        row_bytes: shape.row_bytes,
        stride: shape.stride,
    };
    if height > 0 && shape.row_bytes > 0 {
        match mode {
            RowExecutionMode::Serial => {
                let mut state = init();
                for (index, data) in data.chunks_mut(band_span).enumerate() {
                    let start = index * band_rows;
                    band_fn(&mut state, start, band(start, data))?;
                }
            }
            RowExecutionMode::Rayon => {
                #[cfg(feature = "rayon")]
                {
                    use rayon::prelude::*;
                    // Output notes made on workers count toward the caller's tally, once
                    // per Rayon task.
                    let tally = crate::backend_tally::capture();
                    data.par_chunks_mut(band_span)
                        .enumerate()
                        .try_for_each_init(
                            || (tally.enter(), init()),
                            |(_, state), (index, data)| {
                                let start = index * band_rows;
                                band_fn(state, start, band(start, data))
                            },
                        )?;
                }
                #[cfg(not(feature = "rayon"))]
                unreachable!("Rayon mode is rejected by selected_mode without the feature");
            }
        }
    }
    Ok(RowExecutionReport {
        mode,
        worker_threads,
        rows: height,
        visible_bytes,
    })
}

/// The mutable visible rows of one band of [`for_each_visible_band_mut_with_state`].
pub struct BandRowsMut<'a> {
    data: &'a mut [u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
}

impl BandRowsMut<'_> {
    pub fn len(&self) -> usize {
        self.rows
    }

    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }

    /// The band's storage from its first row; row `i` starts at `i *
    /// stride` and its visible bytes are `row_bytes` long.
    pub fn data_mut(&mut self) -> &mut [u8] {
        self.data
    }

    pub fn stride(&self) -> usize {
        self.stride
    }

    pub fn row_bytes(&self) -> usize {
        self.row_bytes
    }
}
/// Folds visible immutable rows and returns the accumulator plus executor report.
///
/// Under Rayon, `init` creates task-local accumulators and `reduce` merges
/// them. The reducer should be associative; callers requiring a fixed
/// floating-point reduction order should request [`RowExecutionPolicy::Serial`].
pub fn fold_visible_rows<'a, State, Init, Fold, Reduce>(
    frame: impl Into<FrameRef<'a>>,
    plane_index: usize,
    init: Init,
    fold: Fold,
    reduce: Reduce,
) -> EidosResult<(State, RowExecutionReport)>
where
    State: Send,
    Init: Fn() -> State + Sync,
    Fold: Fn(&mut State, usize, &[u8]) -> EidosResult<()> + Sync,
    Reduce: Fn(&mut State, State) -> EidosResult<()> + Sync,
{
    fold_visible_rows_with_policy(
        frame,
        plane_index,
        RowExecutionPolicy::Auto,
        init,
        fold,
        reduce,
    )
}

/// Policy-selectable variant of [`fold_visible_rows`].
pub fn fold_visible_rows_with_policy<'a, State, Init, Fold, Reduce>(
    frame: impl Into<FrameRef<'a>>,
    plane_index: usize,
    policy: RowExecutionPolicy,
    init: Init,
    fold: Fold,
    reduce: Reduce,
) -> EidosResult<(State, RowExecutionReport)>
where
    State: Send,
    Init: Fn() -> State + Sync,
    Fold: Fn(&mut State, usize, &[u8]) -> EidosResult<()> + Sync,
    Reduce: Fn(&mut State, State) -> EidosResult<()> + Sync,
{
    #[cfg(not(feature = "rayon"))]
    let _ = &reduce;
    let frame = frame.into();
    let shape = frame.plane_shape(plane_index)?;
    let height = shape.height;
    {
        let rows = frame.visible_rows(plane_index)?;
        debug_assert_eq!(rows.len(), height);
        debug_assert_eq!(rows.row_bytes(), shape.row_bytes);
        debug_assert_eq!(rows.stride(), shape.stride);
    }
    let visible_bytes = shape.row_bytes.saturating_mul(height);
    let (mode, worker_threads) = selected_mode(policy, height, visible_bytes)?;
    let required_len = required_plane_span(height, shape.row_bytes, shape.stride)?;
    let planes = frame.planes();
    let plane = planes
        .get(plane_index)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "immutable row fold plane is missing",
        })?;
    let actual_len = plane.data().len();
    let data = plane
        .data()
        .get(..required_len)
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: format!(
                "immutable row fold plane is too small: expected {required_len} bytes, got {actual_len}"
            ),
        })?;

    let state = match mode {
        RowExecutionMode::Serial => {
            let mut state = init();
            run_serial_fold(
                data,
                height,
                shape.row_bytes,
                shape.stride,
                &mut state,
                &fold,
            )?;
            state
        }
        RowExecutionMode::Rayon => {
            #[cfg(feature = "rayon")]
            {
                run_rayon_fold(
                    data,
                    height,
                    shape.row_bytes,
                    shape.stride,
                    &init,
                    &fold,
                    &reduce,
                )?
            }
            #[cfg(not(feature = "rayon"))]
            unreachable!("Rayon mode is rejected by selected_mode without the feature");
        }
    };
    Ok((
        state,
        RowExecutionReport {
            mode,
            worker_threads,
            rows: height,
            visible_bytes,
        },
    ))
}

fn required_plane_span(rows: usize, row_bytes: usize, stride: usize) -> EidosResult<usize> {
    if rows == 0 || row_bytes == 0 {
        return Ok(0);
    }
    if stride == 0 || row_bytes > stride {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "mutable row execution requires stride >= visible row bytes",
        });
    }
    (rows - 1)
        .checked_mul(stride)
        .and_then(|prefix| prefix.checked_add(row_bytes))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "mutable row execution plane span overflowed",
        })
}

fn validate_auxiliary_layout(
    actual_len: usize,
    row_elements: usize,
    rows: usize,
    zero_width_reason: &'static str,
    length_reason: &'static str,
) -> EidosResult<()> {
    if rows > 0 && row_elements == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: zero_width_reason,
        });
    }
    let expected_len =
        row_elements
            .checked_mul(rows)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "auxiliary row layout overflowed",
            })?;
    if actual_len != expected_len {
        return Err(EidosError::InvalidFrameLayout {
            reason: format!("{length_reason}: expected {expected_len} items, got {actual_len}"),
        });
    }
    Ok(())
}

fn selected_mode(
    policy: RowExecutionPolicy,
    rows: usize,
    visible_bytes: usize,
) -> EidosResult<(RowExecutionMode, usize)> {
    selected_mode_with_hint(policy, rows, visible_bytes, RowExecutionWorkHint::Balanced)
}

fn selected_mode_with_hint(
    policy: RowExecutionPolicy,
    rows: usize,
    visible_bytes: usize,
    hint: RowExecutionWorkHint,
) -> EidosResult<(RowExecutionMode, usize)> {
    #[cfg(not(feature = "rayon"))]
    let _ = (rows, visible_bytes, hint);
    match policy {
        RowExecutionPolicy::Serial => Ok((RowExecutionMode::Serial, 1)),
        RowExecutionPolicy::Auto => {
            #[cfg(feature = "rayon")]
            {
                let workers = rayon::current_num_threads().max(1);
                if auto_parallel_work_is_sufficient(rows, visible_bytes, workers, hint) {
                    return Ok((RowExecutionMode::Rayon, workers));
                }
            }
            Ok((RowExecutionMode::Serial, 1))
        }
        RowExecutionPolicy::Rayon => {
            #[cfg(feature = "rayon")]
            {
                Ok((RowExecutionMode::Rayon, rayon::current_num_threads().max(1)))
            }
            #[cfg(not(feature = "rayon"))]
            {
                Err(EidosError::OperationFailed {
                    context: "eidos-frame::row_execution".to_owned(),
                    reason: "Rayon execution requested without the eidos-frame rayon feature"
                        .to_owned(),
                })
            }
        }
    }
}

#[cfg(feature = "rayon")]
fn auto_parallel_work_is_sufficient(
    rows: usize,
    visible_bytes: usize,
    workers: usize,
    hint: RowExecutionWorkHint,
) -> bool {
    let minimum_bytes_per_worker = auto_min_visible_bytes_per_worker(hint);
    workers > 1
        && rows >= workers.saturating_mul(AUTO_MIN_ROWS_PER_WORKER)
        && visible_bytes >= workers.saturating_mul(minimum_bytes_per_worker)
        && (hint != RowExecutionWorkHint::BandwidthBound
            || visible_bytes >= AUTO_MIN_BANDWIDTH_TOTAL_BYTES)
}

#[cfg(feature = "rayon")]
fn auto_min_visible_bytes_per_worker(hint: RowExecutionWorkHint) -> usize {
    #[cfg(target_arch = "aarch64")]
    {
        match hint {
            RowExecutionWorkHint::BandwidthBound => AUTO_MIN_BANDWIDTH_BYTES_PER_WORKER,
            RowExecutionWorkHint::LightNative => AUTO_MIN_LIGHT_NATIVE_BYTES_PER_WORKER,
            RowExecutionWorkHint::Balanced | RowExecutionWorkHint::ComputeHeavy => {
                AUTO_MIN_VISIBLE_BYTES_PER_WORKER
            }
        }
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let _ = hint;
        AUTO_MIN_VISIBLE_BYTES_PER_WORKER
    }
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every row drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn run_serial_rows<F>(
    data: &mut [u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    row_fn: &F,
) -> EidosResult<()>
where
    F: Fn(usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    if rows == 0 || row_bytes == 0 {
        return Ok(());
    }
    for (y, storage_row) in data.chunks_mut(stride).take(rows).enumerate() {
        let visible =
            storage_row
                .get_mut(..row_bytes)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "mutable row execution encountered a short row",
                })?;
        row_fn(y, visible)?;
    }
    Ok(())
}

fn copy_window_rows_serial(
    source: &[u8],
    destination: &mut [u8],
    row_bytes: usize,
    source_stride: usize,
    destination_stride: usize,
) {
    if row_bytes == 0 || source.is_empty() || destination.is_empty() {
        return;
    }
    if row_bytes > source_stride
        || row_bytes > destination_stride
        || source.len() < row_bytes
        || destination.len() < row_bytes
    {
        return;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::row_kernels::rvv::copy_window_rows(
        source,
        destination,
        row_bytes,
        source_stride,
        destination_stride,
    ) {
        return;
    }
    if source_stride == row_bytes && destination_stride == row_bytes {
        destination.copy_from_slice(source);
        return;
    }

    let source_last_start = source.len() - row_bytes;
    let destination_last_start = destination.len() - row_bytes;
    let (source_rows, source_last) = source.split_at(source_last_start);
    let (destination_rows, destination_last) = destination.split_at_mut(destination_last_start);
    for (source_row, destination_row) in source_rows
        .chunks_exact(source_stride)
        .zip(destination_rows.chunks_exact_mut(destination_stride))
    {
        destination_row[..row_bytes].copy_from_slice(&source_row[..row_bytes]);
    }
    destination_last.copy_from_slice(source_last);
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every row drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn run_serial_rows_with_state<State, F>(
    data: &mut [u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    state: &mut State,
    row_fn: &F,
) -> EidosResult<()>
where
    F: Fn(&mut State, usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    if rows == 0 || row_bytes == 0 {
        return Ok(());
    }
    for (y, storage_row) in data.chunks_mut(stride).take(rows).enumerate() {
        let visible =
            storage_row
                .get_mut(..row_bytes)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "stateful mutable row execution encountered a short row",
                })?;
        row_fn(state, y, visible)?;
    }
    Ok(())
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn run_serial_row_pairs_with_state<State, F>(
    data: &mut [u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    state: &mut State,
    row_pair_fn: &F,
) -> EidosResult<()>
where
    F: Fn(&mut State, usize, &mut [u8], Option<&mut [u8]>) -> EidosResult<()> + Sync,
{
    if rows == 0 || row_bytes == 0 {
        return Ok(());
    }
    let pair_stride = stride
        .checked_mul(2)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "paired mutable row execution stride overflowed",
        })?;
    for (pair_index, storage_pair) in data
        .chunks_mut(pair_stride)
        .take(rows.div_ceil(2))
        .enumerate()
    {
        let y = pair_index.saturating_mul(2);
        if y + 1 < rows {
            let (first_storage, second_storage) = storage_pair.split_at_mut(stride);
            let first = first_storage.get_mut(..row_bytes).ok_or_else(|| {
                EidosError::InvalidFrameDescriptor {
                    reason: "paired mutable row execution encountered a short first row",
                }
            })?;
            let second = second_storage.get_mut(..row_bytes).ok_or_else(|| {
                EidosError::InvalidFrameDescriptor {
                    reason: "paired mutable row execution encountered a short second row",
                }
            })?;
            row_pair_fn(state, y, first, Some(second))?;
        } else {
            let first =
                storage_pair
                    .get_mut(..row_bytes)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "paired mutable row execution encountered a short final row",
                    })?;
            row_pair_fn(state, y, first, None)?;
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn run_serial_rows_with_aux<T, F>(
    data: &mut [u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    auxiliary: &mut [T],
    auxiliary_row_elements: usize,
    row_fn: &F,
) -> EidosResult<()>
where
    F: Fn(usize, &mut [u8], &mut [T]) -> EidosResult<()> + Sync,
{
    if rows == 0 || row_bytes == 0 {
        return Ok(());
    }
    for (y, (storage_row, auxiliary_row)) in data
        .chunks_mut(stride)
        .take(rows)
        .zip(auxiliary.chunks_mut(auxiliary_row_elements))
        .enumerate()
    {
        let visible =
            storage_row
                .get_mut(..row_bytes)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "auxiliary mutable row execution encountered a short frame row",
                })?;
        row_fn(y, visible, auxiliary_row)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn run_serial_rows_with_two_aux<A, B, F>(
    data: &mut [u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    first_auxiliary: &mut [A],
    first_row_elements: usize,
    second_auxiliary: &mut [B],
    second_row_elements: usize,
    row_fn: &F,
) -> EidosResult<()>
where
    F: Fn(usize, &mut [u8], &mut [A], &mut [B]) -> EidosResult<()> + Sync,
{
    if rows == 0 || row_bytes == 0 {
        return Ok(());
    }
    for (y, ((storage_row, first_row), second_row)) in data
        .chunks_mut(stride)
        .take(rows)
        .zip(first_auxiliary.chunks_mut(first_row_elements))
        .zip(second_auxiliary.chunks_mut(second_row_elements))
        .enumerate()
    {
        let visible =
            storage_row
                .get_mut(..row_bytes)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "two-auxiliary mutable row execution encountered a short frame row",
                })?;
        row_fn(y, visible, first_row, second_row)?;
    }
    Ok(())
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn run_serial_fold<State, Fold>(
    data: &[u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    state: &mut State,
    fold: &Fold,
) -> EidosResult<()>
where
    Fold: Fn(&mut State, usize, &[u8]) -> EidosResult<()> + Sync,
{
    if rows == 0 || row_bytes == 0 {
        return Ok(());
    }
    for (y, storage_row) in data.chunks(stride).take(rows).enumerate() {
        let visible =
            storage_row
                .get(..row_bytes)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "immutable row fold encountered a short row",
                })?;
        fold(state, y, visible)?;
    }
    Ok(())
}

#[cfg(feature = "rayon")]
fn run_rayon_rows<F>(
    data: &mut [u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    worker_threads: usize,
    row_fn: &F,
) -> EidosResult<()>
where
    F: Fn(usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    use rayon::prelude::*;

    // Output notes made on workers count toward the caller's tally, once
    // per Rayon task.
    let tally = crate::backend_tally::capture();

    if rows == 0 || row_bytes == 0 {
        return Ok(());
    }
    let target_tasks = worker_threads.saturating_mul(RAYON_TASKS_PER_WORKER).max(1);
    let minimum_band_rows = rows.div_ceil(target_tasks).max(1);
    data.par_chunks_mut(stride)
        .take(rows)
        .enumerate()
        .with_min_len(minimum_band_rows)
        .try_for_each_init(
            || tally.enter(),
            |_, (y, storage_row)| {
                let visible =
                    storage_row
                        .get_mut(..row_bytes)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "mutable Rayon row execution encountered a short row",
                        })?;
                row_fn(y, visible)
            },
        )
}

#[cfg(feature = "rayon")]
fn run_rayon_rows_with_state<State, Init, F>(
    data: &mut [u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    worker_threads: usize,
    init: &Init,
    row_fn: &F,
) -> EidosResult<()>
where
    State: Send,
    Init: Fn() -> State + Sync,
    F: Fn(&mut State, usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    use rayon::prelude::*;

    // Output notes made on workers count toward the caller's tally, once
    // per Rayon task.
    let tally = crate::backend_tally::capture();

    if rows == 0 || row_bytes == 0 {
        return Ok(());
    }
    let target_tasks = worker_threads.saturating_mul(RAYON_TASKS_PER_WORKER).max(1);
    let minimum_band_rows = rows.div_ceil(target_tasks).max(1);
    data.par_chunks_mut(stride)
        .take(rows)
        .enumerate()
        .with_min_len(minimum_band_rows)
        .try_for_each_init(
            || (tally.enter(), init()),
            |(_, state), (y, storage_row)| -> EidosResult<()> {
                let visible =
                    storage_row
                        .get_mut(..row_bytes)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "stateful mutable Rayon row execution encountered a short row",
                        })?;
                row_fn(state, y, visible)
            },
        )
}

#[cfg(feature = "rayon")]
#[allow(clippy::too_many_arguments)]
fn run_rayon_row_pairs_with_state<State, Init, F>(
    data: &mut [u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    worker_threads: usize,
    init: &Init,
    row_pair_fn: &F,
) -> EidosResult<()>
where
    State: Send,
    Init: Fn() -> State + Sync,
    F: Fn(&mut State, usize, &mut [u8], Option<&mut [u8]>) -> EidosResult<()> + Sync,
{
    use rayon::prelude::*;

    // Output notes made on workers count toward the caller's tally, once
    // per Rayon task.
    let tally = crate::backend_tally::capture();

    if rows == 0 || row_bytes == 0 {
        return Ok(());
    }
    let pair_stride = stride
        .checked_mul(2)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "paired mutable Rayon row execution stride overflowed",
        })?;
    let pairs = rows.div_ceil(2);
    let target_tasks = worker_threads.saturating_mul(RAYON_TASKS_PER_WORKER).max(1);
    let minimum_band_pairs = pairs.div_ceil(target_tasks).max(1);
    data.par_chunks_mut(pair_stride)
        .take(pairs)
        .enumerate()
        .with_min_len(minimum_band_pairs)
        .try_for_each_init(
            || (tally.enter(), init()),
            |(_, state), (pair_index, storage_pair)| {
                let y = pair_index.saturating_mul(2);
                if y + 1 < rows {
                    let (first_storage, second_storage) = storage_pair.split_at_mut(stride);
                    let first = first_storage.get_mut(..row_bytes).ok_or(
                    EidosError::InvalidFrameDescriptor {
                        reason: "paired mutable Rayon row execution encountered a short first row",
                    },
                )?;
                    let second = second_storage.get_mut(..row_bytes).ok_or(
                    EidosError::InvalidFrameDescriptor {
                        reason: "paired mutable Rayon row execution encountered a short second row",
                    },
                )?;
                    row_pair_fn(state, y, first, Some(second))
                } else {
                    let first = storage_pair.get_mut(..row_bytes).ok_or(
                    EidosError::InvalidFrameDescriptor {
                        reason: "paired mutable Rayon row execution encountered a short final row",
                    },
                )?;
                    row_pair_fn(state, y, first, None)
                }
            },
        )
}

#[cfg(feature = "rayon")]
#[allow(clippy::too_many_arguments)]
fn run_rayon_rows_with_aux<T, F>(
    data: &mut [u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    auxiliary: &mut [T],
    auxiliary_row_elements: usize,
    worker_threads: usize,
    row_fn: &F,
) -> EidosResult<()>
where
    T: Send,
    F: Fn(usize, &mut [u8], &mut [T]) -> EidosResult<()> + Sync,
{
    use rayon::prelude::*;

    // Output notes made on workers count toward the caller's tally, once
    // per Rayon task.
    let tally = crate::backend_tally::capture();

    if rows == 0 || row_bytes == 0 {
        return Ok(());
    }
    let target_tasks = worker_threads.saturating_mul(RAYON_TASKS_PER_WORKER).max(1);
    let minimum_band_rows = rows.div_ceil(target_tasks).max(1);
    data.par_chunks_mut(stride)
        .take(rows)
        .zip(auxiliary.par_chunks_mut(auxiliary_row_elements))
        .enumerate()
        .with_min_len(minimum_band_rows)
        .try_for_each_init(
            || tally.enter(),
            |_, (y, (storage_row, auxiliary_row))| {
                let visible = storage_row.get_mut(..row_bytes).ok_or(
                    EidosError::InvalidFrameDescriptor {
                        reason: "auxiliary mutable Rayon row execution encountered a short frame row",
                    },
                )?;
                row_fn(y, visible, auxiliary_row)
            },
        )
}

#[cfg(feature = "rayon")]
#[allow(clippy::too_many_arguments)]
fn run_rayon_rows_with_two_aux<A, B, F>(
    data: &mut [u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    first_auxiliary: &mut [A],
    first_row_elements: usize,
    second_auxiliary: &mut [B],
    second_row_elements: usize,
    worker_threads: usize,
    row_fn: &F,
) -> EidosResult<()>
where
    A: Send,
    B: Send,
    F: Fn(usize, &mut [u8], &mut [A], &mut [B]) -> EidosResult<()> + Sync,
{
    use rayon::prelude::*;

    // Output notes made on workers count toward the caller's tally, once
    // per Rayon task.
    let tally = crate::backend_tally::capture();

    if rows == 0 || row_bytes == 0 {
        return Ok(());
    }
    let target_tasks = worker_threads.saturating_mul(RAYON_TASKS_PER_WORKER).max(1);
    let minimum_band_rows = rows.div_ceil(target_tasks).max(1);
    data.par_chunks_mut(stride)
        .take(rows)
        .zip(first_auxiliary.par_chunks_mut(first_row_elements))
        .zip(second_auxiliary.par_chunks_mut(second_row_elements))
        .enumerate()
        .with_min_len(minimum_band_rows)
        .try_for_each_init(
            || tally.enter(),
            |_, (y, ((storage_row, first_row), second_row))| {
                let visible =
                    storage_row
                        .get_mut(..row_bytes)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "two-auxiliary mutable Rayon row execution encountered a short frame row",
                        })?;
                row_fn(y, visible, first_row, second_row)
            },
        )
}

#[cfg(feature = "rayon")]
fn run_rayon_fold<State, Init, Fold, Reduce>(
    data: &[u8],
    rows: usize,
    row_bytes: usize,
    stride: usize,
    init: &Init,
    fold: &Fold,
    reduce: &Reduce,
) -> EidosResult<State>
where
    State: Send,
    Init: Fn() -> State + Sync,
    Fold: Fn(&mut State, usize, &[u8]) -> EidosResult<()> + Sync,
    Reduce: Fn(&mut State, State) -> EidosResult<()> + Sync,
{
    use rayon::prelude::*;

    if rows == 0 || row_bytes == 0 {
        return Ok(init());
    }
    let target_tasks = rayon::current_num_threads()
        .saturating_mul(RAYON_TASKS_PER_WORKER)
        .max(1);
    // Each band folds its rows into one state in place and the bands then
    // reduce pairwise: a per-row `try_fold` would move the state for every
    // row, and `try_reduce` would build and merge an identity per band,
    // which for kilobyte histograms cost more than the counting at 640x480.
    let band_rows = rows.div_ceil(target_tasks).max(1);
    let band_span = band_rows.saturating_mul(stride);
    data.par_chunks(band_span)
        .enumerate()
        .map(|(index, band)| -> EidosResult<State> {
            let mut state = init();
            let start = index * band_rows;
            for (offset, storage_row) in band.chunks(stride).enumerate() {
                let visible =
                    storage_row
                        .get(..row_bytes)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "immutable Rayon row fold encountered a short row",
                        })?;
                fold(&mut state, start + offset, visible)?;
            }
            Ok(state)
        })
        .try_reduce_with(|mut left, right| {
            reduce(&mut left, right)?;
            Ok(left)
        })
        .unwrap_or_else(|| Ok(init()))
}

/// Runs `row(y, visible_row)` over every row of plane `plane_index` and
/// returns the executor that ran. Under [`RowExecutionPolicy::Auto`] the rows
/// go to the shared executor only when it picks Rayon for `hint`; every
/// other case runs them in a plain frame loop. For light rows that the
/// executor's serial loop slows down (frame overlays and apply-mask rows
/// measured 1.1-1.2x slower through it).
#[inline(always)]
pub fn for_each_visible_row_mut_rayon_or_loop<F>(
    frame: &mut FrameLease,
    plane_index: usize,
    policy: RowExecutionPolicy,
    hint: RowExecutionWorkHint,
    row: F,
) -> EidosResult<ExecutionSummary>
where
    F: Fn(usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    let shape = frame.plane_shape(plane_index)?;
    let height = shape.height;
    if policy == RowExecutionPolicy::Auto
        && auto_prefers_rayon_with_hint(height, shape.row_bytes.saturating_mul(height), hint)
    {
        return for_each_visible_row_mut_with_policy_and_hint(
            frame,
            plane_index,
            RowExecutionPolicy::Rayon,
            hint,
            row,
        )
        .map(ExecutionSummary::from);
    }
    let mut result = Ok(());
    frame
        .visible_rows_mut(plane_index)?
        .for_each_row_mut(|y, mut visible| {
            if result.is_ok() {
                result = row(y, visible.data());
            }
        });
    result.map(|()| ExecutionSummary::serial())
}

/// Runs `band(rows, values)` over a tight plane: `data` holds `rows` rows
/// of `row_len` values back to back, bytes for frame planes. Serial execution passes the whole
/// plane as one band; Rayon splits it into whole-row bands, a few per
/// worker. Kernels that run on contiguous spans skip the per-row setup and
/// tally scope of [`for_each_visible_row_mut`], which made light Rayon rows
/// no faster than serial ones at 720p.
pub fn for_each_tight_band_mut<T, F>(
    data: &mut [T],
    rows: usize,
    row_len: usize,
    policy: RowExecutionPolicy,
    hint: RowExecutionWorkHint,
    band: F,
) -> EidosResult<ExecutionSummary>
where
    T: Send,
    F: Fn(core::ops::Range<usize>, &mut [T]) -> EidosResult<()> + Sync,
{
    let len = rows
        .checked_mul(row_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "tight band execution byte count overflowed",
        })?;
    let data = data
        .get_mut(..len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "tight band execution plane is shorter than its rows",
        })?;
    let visible_bytes = len.saturating_mul(core::mem::size_of::<T>());
    let (mode, worker_threads) = selected_mode_with_hint(policy, rows, visible_bytes, hint)?;
    if len == 0 {
        return Ok(ExecutionSummary::serial());
    }
    match mode {
        RowExecutionMode::Serial => {
            band(0..rows, data)?;
            Ok(ExecutionSummary::serial())
        }
        RowExecutionMode::Rayon => {
            #[cfg(feature = "rayon")]
            {
                use rayon::prelude::*;
                // Output notes made on workers count toward the caller's tally.
                let tally = crate::backend_tally::capture();
                let band_rows = rayon_band_rows(rows, visible_bytes, worker_threads);
                data.par_chunks_mut(band_rows * row_len)
                    .enumerate()
                    .try_for_each_init(
                        || tally.enter(),
                        |_, (index, chunk)| {
                            let start = index * band_rows;
                            let end = start + chunk.len() / row_len;
                            band(start..end, chunk)
                        },
                    )?;
                Ok(ExecutionSummary {
                    used_rayon: true,
                    worker_threads,
                })
            }
            #[cfg(not(feature = "rayon"))]
            {
                let _ = worker_threads;
                unreachable!("Rayon mode is rejected by selected_mode without the feature");
            }
        }
    }
}
