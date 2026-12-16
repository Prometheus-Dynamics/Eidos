use super::{
    CvBackendKind, CvDimensions, CvEvent, CvEventKind, CvMetricsLevel, CvOperationId,
    CvOperationMetrics, CvOutputStorage, CvParallelismKind, CvPathDeclaration, CvPathKind,
    CvPathPolicy, CvStageTiming,
};
use crate::FourCc;
use crate::sync::{AtomicU8, Ordering};
#[cfg(feature = "metrics")]
use crate::time::Instant;

static GLOBAL_METRICS_LEVEL: AtomicU8 = AtomicU8::new(CvMetricsLevel::Off as u8);
static GLOBAL_PATH_POLICY: AtomicU8 = AtomicU8::new(CvPathPolicy::Auto as u8);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CvMetricsState {
    level: CvMetricsLevel,
    path_policy: CvPathPolicy,
    metrics: CvOperationMetrics,
    event_capacity: usize,
}

impl CvMetricsState {
    pub fn new(operation_id: CvOperationId) -> Self {
        Self {
            level: global_metrics_level(),
            path_policy: global_path_policy(),
            metrics: CvOperationMetrics {
                operation_id,
                ..CvOperationMetrics::default()
            },
            event_capacity: 16,
        }
    }

    pub fn level(&self) -> CvMetricsLevel {
        self.level
    }

    pub fn set_level(&mut self, level: CvMetricsLevel) {
        self.level = level;
    }

    pub fn path_policy(&self) -> CvPathPolicy {
        self.path_policy
    }

    pub fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.path_policy = policy;
    }

    pub fn metrics(&self) -> &CvOperationMetrics {
        &self.metrics
    }

    /// Clears the record for the next call. The event and stage-timing
    /// buffers keep their capacity, so a steady-state call at a recording
    /// level does not allocate.
    pub fn reset(&mut self) {
        let operation_id = self.metrics.operation_id;
        let mut events = core::mem::take(&mut self.metrics.events);
        let mut stage_timings = core::mem::take(&mut self.metrics.stage_timings);
        events.clear();
        stage_timings.clear();
        self.metrics = CvOperationMetrics {
            operation_id,
            stage_timings,
            events,
            ..CvOperationMetrics::default()
        };
    }

    pub fn begin(
        &mut self,
        input_format: FourCc,
        output_format: FourCc,
        dimensions: CvDimensions,
        roi_dimensions: Option<CvDimensions>,
    ) -> CvTimer {
        self.reset();
        self.metrics.input_format = Some(input_format);
        self.metrics.output_format = Some(output_format);
        self.metrics.dimensions = Some(dimensions);
        self.metrics.roi_dimensions = roi_dimensions;
        CvTimer::start(self.level)
    }

    pub fn begin_output_only(
        &mut self,
        output_format: FourCc,
        dimensions: CvDimensions,
        roi_dimensions: Option<CvDimensions>,
    ) -> CvTimer {
        self.reset();
        self.metrics.output_format = Some(output_format);
        self.metrics.dimensions = Some(dimensions);
        self.metrics.roi_dimensions = roi_dimensions;
        CvTimer::start(self.level)
    }

    /// Times one operation call and records what it selected.
    ///
    /// `work` runs the operation and returns its value together with a
    /// [`CvRun`] describing the path, backend and executor it actually used.
    /// Failed calls record only the timing, like a hand-written `begin` /
    /// `finish` pair.
    pub fn measure<T>(
        &mut self,
        input_format: FourCc,
        output_format: FourCc,
        dimensions: CvDimensions,
        work: impl FnOnce() -> crate::EidosResult<(T, CvRun)>,
    ) -> crate::EidosResult<T> {
        self.measure_roi(input_format, output_format, dimensions, None, work)
    }

    /// [`measure`](Self::measure) for a call restricted to a region of
    /// interest, which is recorded alongside the frame dimensions.
    pub fn measure_roi<T>(
        &mut self,
        input_format: FourCc,
        output_format: FourCc,
        dimensions: CvDimensions,
        roi_dimensions: Option<CvDimensions>,
        work: impl FnOnce() -> crate::EidosResult<(T, CvRun)>,
    ) -> crate::EidosResult<T> {
        let timer = self.begin(input_format, output_format, dimensions, roi_dimensions);
        let result = work();
        if let Ok((_, run)) = &result {
            self.record_run(*run);
        }
        self.finish(timer);
        result.map(|(value, _)| value)
    }

    /// Records the selections and volumes of a completed call.
    pub fn record_run(&mut self, run: CvRun) {
        self.select_path(run.path);
        self.select_backend(run.backend);
        self.select_parallelism(run.parallelism, run.worker_threads);
        if run.input_pixels != 0 || run.output_pixels != 0 {
            self.record_pixels(run.input_pixels, run.output_pixels);
        }
        if run.input_bytes != 0 || run.output_bytes != 0 {
            self.record_io_bytes(run.input_bytes, run.output_bytes);
        }
    }

    pub fn finish(&mut self, timer: CvTimer) {
        if self.level.records_timing() {
            self.metrics.elapsed_ns = timer.elapsed_ns();
        }
    }

    pub fn select_path(&mut self, path: CvPathKind) {
        self.metrics.selected_path = path;
        if !self.level.records_summary() {
            return;
        }
        let kind = match path {
            CvPathKind::Native => CvEventKind::SelectedNativePath,
            CvPathKind::DerivedLuma => CvEventKind::SelectedDerivedLumaPath,
            CvPathKind::Converted => CvEventKind::ConvertedFormat,
            CvPathKind::MaterializedIntermediate => CvEventKind::AllocatedTemporary,
            CvPathKind::Unsupported => return,
        };
        self.push_event(kind, 0, 0);
    }

    pub fn select_backend(&mut self, backend: CvBackendKind) {
        self.metrics.selected_backend = backend;
        if self.level.records_summary() && backend != CvBackendKind::Unknown {
            self.push_event(CvEventKind::SelectedBackend, backend as u32, 0);
        }
    }

    pub fn select_parallelism(&mut self, parallelism: CvParallelismKind, worker_threads: usize) {
        self.metrics.selected_parallelism = parallelism;
        self.metrics.worker_threads = worker_threads.min(u16::MAX as usize) as u16;
    }

    pub fn reject_backend(&mut self, backend: CvBackendKind, reason_id: u32) {
        self.metrics.counters.fallback_paths =
            self.metrics.counters.fallback_paths.saturating_add(1);
        if self.level.records_summary() {
            self.push_event(CvEventKind::BackendRejected, backend as u32, reason_id);
        }
    }

    pub fn reject_path_by_policy(&mut self, required: CvPathPolicy, actual: CvPathKind) {
        self.metrics.counters.fallback_paths =
            self.metrics.counters.fallback_paths.saturating_add(1);
        if self.level.records_summary() {
            self.push_event(
                CvEventKind::PathRejectedByPolicy,
                required as u32,
                actual as u32,
            );
        }
    }

    pub fn record_fallback_path(&mut self, path_id: u32) {
        self.metrics.counters.fallback_paths =
            self.metrics.counters.fallback_paths.saturating_add(1);
        if self.level.records_summary() {
            self.push_event(CvEventKind::FallbackPath, path_id, 0);
        }
    }

    pub fn record_pixels(&mut self, input_pixels: u64, output_pixels: u64) {
        if self.level.records_summary() {
            self.metrics.counters.input_pixels_read = self
                .metrics
                .counters
                .input_pixels_read
                .saturating_add(input_pixels);
            self.metrics.counters.output_pixels_written = self
                .metrics
                .counters
                .output_pixels_written
                .saturating_add(output_pixels);
        }
    }

    pub fn record_io_bytes(&mut self, input_bytes: u64, output_bytes: u64) {
        if self.level.records_summary() {
            self.metrics.counters.input_bytes_read = self
                .metrics
                .counters
                .input_bytes_read
                .saturating_add(input_bytes);
            self.metrics.counters.output_bytes_written = self
                .metrics
                .counters
                .output_bytes_written
                .saturating_add(output_bytes);
        }
    }

    pub fn record_pair_input_bytes(&mut self, previous_bytes: u64, current_bytes: u64) {
        if self.level.records_summary() {
            self.metrics.counters.previous_input_bytes_read = self
                .metrics
                .counters
                .previous_input_bytes_read
                .saturating_add(previous_bytes);
            self.metrics.counters.input_bytes_read = self
                .metrics
                .counters
                .input_bytes_read
                .saturating_add(current_bytes);
        }
    }

    pub fn record_model_bytes(&mut self, bytes: u64) {
        if self.level.records_summary() {
            self.metrics.counters.model_bytes_read =
                self.metrics.counters.model_bytes_read.saturating_add(bytes);
        }
    }

    pub fn record_model_footprint_bytes(&mut self, bytes: u64) {
        if self.level.records_summary() {
            self.metrics.counters.model_footprint_bytes =
                self.metrics.counters.model_footprint_bytes.max(bytes);
        }
    }

    pub fn record_output_items(&mut self, items: u64) {
        if self.level.records_summary() {
            self.metrics.counters.output_items =
                self.metrics.counters.output_items.saturating_add(items);
        }
    }

    pub fn record_hierarchy_nodes(&mut self, nodes: u64) {
        if self.level.records_summary() {
            self.metrics.counters.hierarchy_nodes =
                self.metrics.counters.hierarchy_nodes.saturating_add(nodes);
        }
    }

    pub fn record_points_emitted(&mut self, points: u64) {
        if self.level.records_summary() {
            self.metrics.counters.points_emitted =
                self.metrics.counters.points_emitted.saturating_add(points);
        }
    }

    pub fn record_border_tracing(&mut self, borders: u64, pixels_visited: u64) {
        if self.level.records_summary() {
            self.metrics.counters.borders_followed = self
                .metrics
                .counters
                .borders_followed
                .saturating_add(borders);
            self.metrics.counters.border_pixels_visited = self
                .metrics
                .counters
                .border_pixels_visited
                .saturating_add(pixels_visited);
        }
    }

    pub fn record_queue_activity(&mut self, pushes: u64, pops: u64) {
        if self.level.records_summary() {
            self.metrics.counters.queue_pushes =
                self.metrics.counters.queue_pushes.saturating_add(pushes);
            self.metrics.counters.queue_pops =
                self.metrics.counters.queue_pops.saturating_add(pops);
        }
    }

    pub fn record_iteration_activity(
        &mut self,
        iterations: u64,
        active_pixels: u64,
        skipped_rows: u64,
        changed_pixels: u64,
    ) {
        if self.level.records_summary() {
            self.metrics.counters.iterations =
                self.metrics.counters.iterations.saturating_add(iterations);
            self.metrics.counters.active_pixels = self
                .metrics
                .counters
                .active_pixels
                .saturating_add(active_pixels);
            self.metrics.counters.skipped_rows = self
                .metrics
                .counters
                .skipped_rows
                .saturating_add(skipped_rows);
            self.metrics.counters.changed_pixels = self
                .metrics
                .counters
                .changed_pixels
                .saturating_add(changed_pixels);
        }
    }

    pub fn record_temporary_allocation(&mut self, bytes: usize) {
        self.metrics.counters.temporary_bytes_allocated = self
            .metrics
            .counters
            .temporary_bytes_allocated
            .saturating_add(bytes);
        self.metrics.counters.materializations =
            self.metrics.counters.materializations.saturating_add(1);
        if self.level.records_summary() {
            self.push_event(CvEventKind::AllocatedTemporary, bytes as u32, 0);
        }
    }

    pub fn record_borrowed_output(&mut self) {
        self.metrics.output_storage = CvOutputStorage::Borrowed;
        if self.level.records_summary() {
            self.push_event(CvEventKind::BorrowedOutput, 0, 0);
        }
    }

    pub fn record_allocated_output(&mut self, bytes: usize) {
        self.metrics.output_storage = CvOutputStorage::Allocated;
        self.metrics.counters.output_allocations =
            self.metrics.counters.output_allocations.saturating_add(1);
        self.metrics.counters.output_bytes_allocated = self
            .metrics
            .counters
            .output_bytes_allocated
            .saturating_add(bytes);
        if self.level.records_summary() {
            self.push_event(CvEventKind::AllocatedOutput, bytes as u32, 0);
        }
    }

    pub fn record_conversion(&mut self, from: FourCc, to: FourCc) {
        self.metrics.counters.conversions = self.metrics.counters.conversions.saturating_add(1);
        if self.level.records_summary() {
            self.push_event(CvEventKind::ConvertedFormat, from.to_u32(), to.to_u32());
        }
    }

    pub fn record_coefficient_policy(&mut self, policy_id: u32) {
        if self.level.records_summary() {
            self.push_event(CvEventKind::CoefficientPolicy, policy_id, 0);
        }
    }

    pub fn record_label_storage(&mut self, width_bits: u32, retained_bytes: usize) {
        if self.level.records_summary() {
            self.push_event(
                CvEventKind::SelectedLabelStorage,
                width_bits,
                retained_bytes.min(u32::MAX as usize) as u32,
            );
        }
    }

    pub fn record_scratch_high_water(&mut self, bytes: usize) {
        self.metrics.counters.scratch_high_water_bytes =
            self.metrics.counters.scratch_high_water_bytes.max(bytes);
        if self.level.records_detailed() {
            self.push_event(CvEventKind::ReusedScratch, bytes as u32, 0);
        }
    }

    pub fn record_retained_buffer_high_water(&mut self, bytes: usize) {
        self.metrics.counters.retained_buffer_high_water_bytes = self
            .metrics
            .counters
            .retained_buffer_high_water_bytes
            .max(bytes);
    }

    pub fn record_stage_timing(&mut self, stage_id: u16, elapsed_ns: u128) {
        if self.level.records_detailed() && self.metrics.stage_timings.len() < self.event_capacity {
            self.metrics.stage_timings.push(CvStageTiming {
                stage_id,
                elapsed_ns,
            });
        }
    }

    fn push_event(&mut self, kind: CvEventKind, a: u32, b: u32) {
        if self.metrics.events.len() < self.event_capacity {
            self.metrics.events.push(CvEvent { kind, a, b });
        }
    }
}

pub struct CvTimer {
    #[cfg(feature = "metrics")]
    start: Option<Instant>,
}

impl CvTimer {
    pub fn start(level: CvMetricsLevel) -> Self {
        #[cfg(feature = "metrics")]
        {
            Self {
                start: level.records_timing().then(Instant::now),
            }
        }
        #[cfg(not(feature = "metrics"))]
        {
            let _ = level;
            Self {}
        }
    }

    pub fn elapsed_ns(self) -> Option<u128> {
        #[cfg(feature = "metrics")]
        {
            self.start.map(|start| start.elapsed().as_nanos())
        }
        #[cfg(not(feature = "metrics"))]
        {
            None
        }
    }
}

pub trait CvInstrumentedOp {
    fn operation_id(&self) -> CvOperationId;
    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        &[]
    }
    fn metrics_level(&self) -> CvMetricsLevel;
    fn set_metrics_level(&mut self, level: CvMetricsLevel);
    fn path_policy(&self) -> CvPathPolicy;
    fn set_path_policy(&mut self, policy: CvPathPolicy);
    fn metrics(&self) -> &CvOperationMetrics;
    fn reset_metrics(&mut self);
}

pub fn cv_path_declaration(
    paths: &[CvPathDeclaration],
    input_format: FourCc,
    output_format: FourCc,
) -> Option<&CvPathDeclaration> {
    paths
        .iter()
        .find(|path| path.input_format == input_format && path.output_format == output_format)
}

pub fn global_metrics_level() -> CvMetricsLevel {
    metrics_level_from_u8(GLOBAL_METRICS_LEVEL.load(Ordering::Relaxed))
}

pub fn set_global_metrics_level(level: CvMetricsLevel) {
    GLOBAL_METRICS_LEVEL.store(level as u8, Ordering::Relaxed);
}

pub fn global_path_policy() -> CvPathPolicy {
    path_policy_from_u8(GLOBAL_PATH_POLICY.load(Ordering::Relaxed))
}

pub fn set_global_path_policy(policy: CvPathPolicy) {
    GLOBAL_PATH_POLICY.store(policy as u8, Ordering::Relaxed);
}

fn metrics_level_from_u8(value: u8) -> CvMetricsLevel {
    match value {
        1 => CvMetricsLevel::Timing,
        2 => CvMetricsLevel::Summary,
        3 => CvMetricsLevel::Detailed,
        4 => CvMetricsLevel::Trace,
        _ => CvMetricsLevel::Off,
    }
}

fn path_policy_from_u8(value: u8) -> CvPathPolicy {
    match value {
        1 => CvPathPolicy::PreferNative,
        2 => CvPathPolicy::RequireNative,
        3 => CvPathPolicy::AllowDerivedLuma,
        4 => CvPathPolicy::AllowMaterializedIntermediate,
        _ => CvPathPolicy::Auto,
    }
}

/// What one operation call selected and processed. Built by the operation and
/// recorded through [`CvMetricsState::measure`] or
/// [`CvMetricsState::record_run`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CvRun {
    pub path: CvPathKind,
    pub backend: CvBackendKind,
    pub parallelism: CvParallelismKind,
    pub worker_threads: usize,
    pub input_pixels: u64,
    pub output_pixels: u64,
    pub input_bytes: u64,
    pub output_bytes: u64,
}

impl CvRun {
    /// A serial call on `path` with `backend` and no recorded volumes.
    pub const fn new(path: CvPathKind, backend: CvBackendKind) -> Self {
        Self {
            path,
            backend,
            parallelism: CvParallelismKind::Serial,
            worker_threads: 1,
            input_pixels: 0,
            output_pixels: 0,
            input_bytes: 0,
            output_bytes: 0,
        }
    }

    pub const fn with_parallelism(
        mut self,
        parallelism: CvParallelismKind,
        worker_threads: usize,
    ) -> Self {
        self.parallelism = parallelism;
        self.worker_threads = worker_threads;
        self
    }

    pub const fn with_pixels(mut self, input: u64, output: u64) -> Self {
        self.input_pixels = input;
        self.output_pixels = output;
        self
    }

    pub const fn with_io_bytes(mut self, input: u64, output: u64) -> Self {
        self.input_bytes = input;
        self.output_bytes = output;
        self
    }
}
