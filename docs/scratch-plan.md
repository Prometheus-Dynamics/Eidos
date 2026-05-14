# Scratch Plan

Scratch exists to make temporary memory explicit, reusable, and measurable. Operations should request named semantic buffers instead of allocating local `Vec`s or hiding state inside algorithm modules.

## Policies

| Policy | Use case | Expected behavior |
| --- | --- | --- |
| Persistent operation scratch | Repeated video-stream calls through an operation object | Capacity is retained across calls; live buffers are cleared when the operation asks for reuse. |
| Caller-provided scratch | Pipelines that coordinate memory across multiple operations | The caller owns the lifetime and can inspect aggregate diagnostics. |
| Temporary scoped scratch | One-off helper work inside a larger operation | Live buffers are cleared before and after the scope, while capacity is retained. |
| Budgeted scratch | CM5-style constrained deployments | Checked reservations reject growth before crossing the caller-provided capacity cap. |

## Named Buffer Rules

Every reusable scratch allocation should have a stable name that identifies the operation family and purpose, for example `adaptive-column-sums`, `contours-labels-u16`, or `hysteresis-frontier`. Names are surfaced in `ScratchDiagnostics::named_region_details`, sorted by retained capacity, so memory reports can identify the largest pressure point instead of only reporting total scratch.

## Primitive Selection

| Need | Preferred primitive | Notes |
| --- | --- | --- |
| Packed or derived luma row reuse | `named_u8_row_ring_with_tags` | Tags must be invalidated when dimensions or source rows change. |
| Binary visited/candidate state | `named_bitset_frame` | Use row occupancy helpers before scanning a row. |
| Pixel/frontier traversal | `named_u32_deque` | Store compact pixel indices or row-run ids; avoid `usize` unless required. |
| Component or contour labels | `named_label_buffer` | Prefer `u16` when the configured label ceiling permits it; fall back to `u32`. |
| Dense region spans | `named_row_runs` | Use half-open row spans for fills, components, reconstruction, and contour prep. |
| Histograms | `named_u32_histogram` | Returns a zeroed histogram region for deterministic reuse. |
| Reusable index/label maps | `named_u32_map` | Use semantic map names rather than raw `named_u32s` where the buffer is long-lived. |
| Repeated visited maps | `named_generation_marks` | Advance generation between passes instead of clearing the full buffer. |

## Adoption Order

1. Replace local full-frame visited byte buffers with bitset frames or generation marks.
2. Replace pixel queues with compact `u32` deques, then row-run queues where connectivity permits.
3. Replace full-frame `u32` label maps with `named_label_buffer` and record selected label width in metrics.
4. Move packed luma extraction caches to shared row rings.
5. Route operation metrics through named-region diagnostics and report the largest scratch regions.

## Operation Notes

| Family | Scratch target |
| --- | --- |
| Contours and connected components | Label buffer, row runs, bitset/generation marks, compact frontier deque. |
| Flood fill, clear border, fill holes | Bitset frame or generation marks plus row-run/deque frontier. |
| Hysteresis and watershed prep | Generation marks and compact frontier deque; use bitset occupancy for skip rows. |
| Adaptive/local statistics | Row rings, histograms, column maps sized by width or radius rather than full frame. |
| Histogram/equalization/CLAHE | Named histograms and touched-bin maps so diagnostics report tile/local memory separately. |

