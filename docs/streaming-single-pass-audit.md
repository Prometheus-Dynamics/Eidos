# Streaming Single-Pass Audit

This audit tracks hot row-streaming operations that should not allocate scratch or hide destination allocation inside the operation. The default rule is caller-owned output, one visible row at a time, and `0 B` scratch unless the operation is explicitly a convenience allocator.

| Family | Operations | Output Ownership | Scratch Policy | Notes |
| --- | --- | --- | --- | --- |
| Mask threshold | `ThresholdLuma::apply`, `apply_roi`, `apply_with_output` | Borrowed destination by default; `MaskOutput::Alloc` is explicit | `0 B` for fixed threshold | Adaptive/local thresholds are not single-pass streaming and keep named scratch. |
| Mask row ops | `InvertMask`, `MaskCopy`, `MaskFill`, `MaskSparseApply` | Borrowed mask/frame output | `0 B` | Implemented as visible-row loops through frame row helpers. |
| Mask pair ops | `MaskCombine`, `GrayscaleArithmetic` | Borrowed mask output | `0 B` | Pair rows dispatch to frame-owned scalar/x86 row helpers where available. |
| Motion difference | `FrameDifference`, `AbsoluteDifference`, scene scoring | Borrowed mask/heatmap output | `0 B` for direct streaming paths | Thresholded frame difference owns reusable scratch only for pipeline variants that need an intermediate mask. |
| Motion trail/fade | `MotionTrail`, `HeatMapFade` | Borrowed heatmap output | `0 B` | Routes through frame-owned byte row helpers. |
| Color write rows | `ColorToLuma`, `ColorMask`, color conversions, alpha/channel ops | Borrowed destination frame/mask | `0 B` for direct row conversions | Histogram/statistic operations are reductions, not destination-row streaming writes. |
| Draw overlay/span | mask overlay, frame overlay, spans | Borrowed destination frame | `0 B` | Draw owns clipping/span traversal; packed row writes/blends are frame-owned helpers. |
| IO/debug loaders | PGM/PPM/raw load helpers | Allocated by API role, or zero-copy raw wrap when caller owns storage | `0 B` hot scratch | These are ingest/materialization APIs, not row-streaming transforms.

Open accounting gap: not every row-streaming operation records identical source-byte and destination-byte counters yet. The source code paths are row-streaming and borrowed-output, but metrics normalization remains tracked by the separate checklist item for row IO accounting.
