# Operation Observability Tasks

This board defines the shared metrics and path-insight layer Eidos CV operations should use before acceleration work starts. The goal is to answer what each operation can run, what path it actually selected, what formats paid derived-luma or conversion costs, what temporary memory was used, and how long the normal `apply` call took without requiring a separate observed pipeline.

## Design Constraints

- [x] Keep the normal operation call shape unchanged: users still call `op.apply(args)`.
- [x] Store observability state on each operation struct so callers can inspect `op.metrics()` after a normal run.
- [x] Support both global defaults and per-operation overrides.
- [x] Use compact enums and numeric payloads for operation ids, path ids, event ids, format classes, and counters.
- [x] Avoid per-event string storage in the core metrics data model.
- [x] Gate human-readable labels, detailed reason text, and report formatting behind feature-gated helpers where possible.
- [x] Make the no-metrics path cheap enough that regular CV pipelines do not need to be reworked to enable or disable metrics.
- [x] Do not add acceleration tasks here; this layer measures baseline path choices and costs.

## Core Types

- [x] Add `CvMetricsLevel`.
  - [x] `Off`
  - [x] `Timing`
  - [x] `Summary`
  - [x] `Detailed`
  - [x] `Trace`
- [x] Add `CvPathPolicy`.
  - [x] `Auto`
  - [x] `PreferNative`
  - [x] `RequireNative`
  - [x] `AllowDerivedLuma`
  - [x] `AllowMaterializedIntermediate`
- [x] Add `CvOperationId` as a compact enum.
  - [x] Include ids for the first rollout operations.
  - [x] Reserve ids or ranges per crate so future additions are stable.
- [x] Add `CvPathKind`.
  - [x] `Native`
  - [x] `DerivedLuma`
  - [x] `Converted`
  - [x] `MaterializedIntermediate`
  - [x] `Unsupported`
- [x] Add `CvEventKind` as a compact enum.
  - [x] selected native path
  - [x] selected derived-luma path
  - [x] converted format
  - [x] allocated temporary
  - [x] reused scratch
  - [x] fallback path
  - [x] path rejected by policy
  - [x] borrowed output
  - [x] allocated output
- [x] Add `CvEvent` with numeric payload slots instead of owned strings.
- [x] Add `CvOutputStorage`.
  - [x] `Unknown`
  - [x] `Borrowed`
  - [x] `Allocated`
- [x] Add `CvPathDeclaration`.
  - [x] operation id
  - [x] path kind
  - [x] input/output format pair
  - [x] per-pixel read/write shape
  - [x] materialized-intermediate flag
  - [x] scratch-expectation flag
- [x] Add `CvOperationCounters`.
  - [x] input pixels read
  - [x] output pixels written
  - [x] temporary bytes allocated
  - [x] output bytes allocated
  - [x] scratch high-water bytes
  - [x] conversions
  - [x] materializations
  - [x] fallback paths
  - [x] output allocations
- [x] Add `CvOperationMetrics`.
  - [x] operation id
  - [x] selected path kind
  - [x] input format
  - [x] output format
  - [x] dimensions
  - [x] ROI dimensions when applicable
  - [x] elapsed nanoseconds when enabled
  - [x] output storage mode
  - [x] counters
  - [x] bounded event buffer
- [x] Add optional label/render helpers for operation ids and event ids.

## Traits And Storage Pattern

- [x] Add a shared trait for instrumented operations.
  - [x] `operation_id()`
  - [x] `metrics_level()`
  - [x] `set_metrics_level(level)`
  - [x] `path_policy()`
  - [x] `set_path_policy(policy)`
  - [x] `metrics()`
  - [x] `reset_metrics()`
- [x] Add a small reusable metrics state struct that operation structs can embed.
- [x] Add builder-style helpers for operation structs.
  - [x] `with_metrics_level(level)`
  - [x] `with_path_policy(policy)`
- [x] Keep methods available whether or not the metrics feature is enabled.
- [x] When metrics are disabled, return an empty/no-op metrics object instead of changing APIs.
- [x] Add a bounded event capacity policy so trace-level recording cannot grow without limit.

## Global Configuration

- [x] Add global metrics level accessors.
  - [x] `global_metrics_level()`
  - [x] `set_global_metrics_level(level)`
- [x] Add global path policy accessors if the design remains simple.
  - [x] `global_path_policy()`
  - [x] `set_global_path_policy(policy)`
- [x] Make operation constructors initialize metrics level from the global default.
- [x] Make per-operation settings override global defaults.
- [x] Add tests that changing the global level affects newly created operations but not already customized operations.

## Feature Flags

- [x] Add a workspace-level `metrics` feature plan.
- [x] Add `metrics` feature to `eidos-core`.
- [x] Wire `metrics` through the facade crate.
- [x] Decide which crates should expose metrics in the first rollout.
- [x] Keep default features empty unless we explicitly decide observability should be default-on.
- [x] Add tests that public metrics methods compile with and without the feature.

Current plan: keep metrics feature wiring crate-local, forward it through the `eidos` facade, and keep it default-off. The first rollout exposes metrics through `eidos-core`, `eidos-mask`, `eidos-filter`, `eidos-color`, `eidos-motion`, `eidos-geometry`, `eidos-contour`, and the facade; other crates opt in when their operation instrumentation lands. Human-readable labels stay behind the `labels` feature.

## Path And Cost Declarations

- [x] Add static path declarations per operation using compact structs.
- [x] Record supported input/output format pairs.
- [x] Distinguish true native paths from derived-luma paths.
- [x] Distinguish zero-materialization derived paths from conversion/materialization paths.
- [x] Record expected per-pixel read/write shape.
- [x] Record whether scratch or temporary allocation is expected.
- [x] Add a helper to query supported paths without running the operation.
- [x] Add tests that unsupported or policy-rejected paths are reported deterministically.

## First Rollout Operations

- [x] Instrument `eidos-mask::ThresholdLuma`.
  - [x] report native `R8/GREY` path
  - [x] report derived-luma packed color path
  - [x] report direct NV12 Y-plane path
  - [x] report YUYV derived-luma path
  - [x] report borrowed versus allocated output
  - [x] enforce `RequireNative`
- [x] Instrument `eidos-filter::BoxBlur`.
  - [x] report direct luma path
  - [x] report derived-luma input path
  - [x] report destination writes
  - [x] report scratch/intermediate row state if used
- [x] Instrument `eidos-color::ColorToLuma`.
  - [x] report packed color conversion path
  - [x] report ROI path
  - [x] report coefficient policy
- [x] Instrument `eidos-motion::FrameDifference`.
  - [x] report native luma path
  - [x] report derived-luma path
  - [x] report ROI path
  - [x] report cleanup/fallback path if cleanup runs
- [x] Instrument one geometry operation after the first four patterns settle.
  - [x] `NearestResizer`
- [x] Instrument one contour operation after mask metrics are stable.
  - [x] `ContourFinder` as flood-fill connected-component boundary extraction, not Suzuki-Abe border following

## Timing

- [x] Add a timer helper that compiles to a no-op when metrics timing is unavailable.
- [x] Measure total `apply` elapsed time at `Timing` and above.
- [x] Do not time every inner stage by default.
- [x] Allow stage timing only at `Detailed` or `Trace`.
- [x] Record timing in nanoseconds using a stable integer field.
- [x] Avoid calling timers inside hot per-pixel loops.

## Runtime Events

- [x] Emit a path-selected event once per operation run at `Summary` and above.
- [x] Emit conversion/materialization events when they actually happen.
- [x] Emit scratch reuse/allocation events where scratch is already available.
- [x] Emit fallback-path events when alternate algorithms or cleanup paths run.
- [x] Emit policy rejection events before returning an error.
- [x] Emit borrowed/allocated output events from operations with output-policy APIs.
- [x] Keep event payloads numeric and decode labels only in report rendering.

## Bench Integration

- [x] Extend `eidos-benches` reports to optionally embed `CvOperationMetrics`.
- [x] Capture selected path kind in benchmark output.
- [x] Capture input/output format and ROI from operation metrics instead of duplicating labels where possible.
- [x] Add benchmark tests that verify metrics are populated for smoke runners.
- [x] Add a benchmark mode that runs with metrics off and metrics on to quantify overhead.
- [x] Add a report field that states whether metrics were enabled for the run.

## IO And Human Reports

- [x] Add markdown rendering for `CvOperationMetrics`.
- [x] Add JSON serialization if the relevant crate features are enabled.
- [x] Keep compact enum ids in serialized reports.
- [x] Include optional human labels in reports only through rendering helpers.
- [x] Add an operation diagnostics bundle that can combine frame metadata and operation metrics.

## Rollout Rules For Remaining Operations

- [x] Add operation ids for each public operation struct before instrumenting it.
- [x] Add path declarations before runtime counters.
- [x] Add metrics tests next to the existing operation tests.
- [x] Require every instrumented op to report at least selected path, formats, dimensions, and elapsed time at the appropriate level.
- [x] Require any materialized temporary or format conversion to emit an event.
- [x] Require `RequireNative` tests where an operation supports derived or materialized paths.
- [x] Do not mark an operation fully instrumented until both borrowed-output and allocated-output behavior are covered where applicable.

## Validation Gates

- [x] `cargo test -p eidos-core`
- [x] `cargo test -p eidos-core --features labels`
- [x] `cargo test -p eidos-core --features serde`
- [x] `cargo test -p eidos-mask`
- [x] `cargo test -p eidos-filter`
- [x] `cargo test -p eidos-color`
- [x] `cargo test -p eidos-motion`
- [x] `cargo test -p eidos-geometry`
- [x] `cargo test -p eidos-contour`
- [x] `cargo test -p eidos-benches`
- [x] `cargo test -p eidos-io`
- [x] `cargo test -p eidos`
- [x] `cargo test -p eidos --features metrics`
- [x] `cargo test -p eidos --features labels,serde,metrics`
- [x] `cargo fmt --all --check`
