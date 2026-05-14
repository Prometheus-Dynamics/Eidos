# Packed Luma Row Audit

This audit records the frame-owned packed-luma primitives and the current crate
callers. The goal is to keep packed input support honest while making every
shared improvement visible to all consumers.

## Frame-Owned Primitives

| Primitive | Layout coverage | X86 coverage | Current consumers |
| --- | --- | --- | --- |
| `packed_luma_row` | `RGB3/RG24`, `BGR3/BG24`, `RGBA`, `BGRA` | SSSE3 for packed3/4, AVX2 for packed4 | `color::to_luma`, filter Gaussian/median/speckle/bilateral/packed-gradient row fill, frame luma row materialization |
| `threshold_packed_luma_row` | `RGB3/RG24`, `BGR3/BG24`, `RGBA`, `BGRA` | SSSE3 for packed3/4, AVX2 for packed4 | `mask::threshold_luma`, hysteresis classify rows |
| `packed_luma_difference_mask_row` | All packed3/packed4 pair layouts, including mixed RGB/BGR/RGBA/BGRA pairs | SSSE3 pair kernels | `motion::frame_difference` thresholded output, `mask::grayscale_arithmetic` thresholded `AbsDiff` |
| `abs_diff_packed_luma_row` | Same-layout packed3/packed4 pairs | SSSE3 for packed3/4, AVX2 for packed4 | Used by `abs_diff_packed_luma_pair_row` for same-layout pairs |
| `abs_diff_packed_luma_pair_row` | All packed3/packed4 pair layouts, including mixed RGB/BGR/RGBA/BGRA pairs | Delegates same-layout pairs to `abs_diff_packed_luma_row`; mixed pairs are scalar | `motion::absolute_difference` raw output, `mask::grayscale_arithmetic` raw `AbsDiff` |
| `sum_abs_diff_packed_luma_row` | Same-layout packed3/packed4 pairs | SSSE3 for packed3/4, AVX2 for packed4 | Used by `sum_abs_diff_packed_luma_pair_row` for same-layout pairs |
| `sum_abs_diff_packed_luma_pair_row` | All packed3/packed4 pair layouts, including mixed RGB/BGR/RGBA/BGRA pairs | Delegates same-layout pairs to `sum_abs_diff_packed_luma_row`; mixed pairs are scalar | `motion::scene_change` sum-only rows through `sum_abs_diff_luma_rows` |
| `luma_row_pair_delta_stats` / histogram stats | Native, YUYV, same-layout packed, mixed packed3/packed4 pairs | Scalar packed-pair specialized loop | `motion::scene_change` score/report modes |
| Packed luma histogram rows | `RGB3/RG24`, `BGR3/BG24`, `RGBA`, `BGRA` | Scalar | Frame luma histogram users, mask global threshold histogram paths through `LumaRows` |
| Strided luma rows | YUYV luma bytes through stride-2 reads | SSE2/AVX2 for copy/threshold/arithmetic/SAD where available | YUYV threshold, frame difference, scene change, and grayscale arithmetic paths |

## Remaining Gaps

| Gap | Current fallback | Next action |
| --- | --- | --- |
| Raw mixed-layout packed absdiff | Frame-owned scalar mixed-layout row | Add x86 only if mixed-layout raw absdiff remains a measured gap after scalar consolidation. |
| Mixed-layout packed SAD | Frame-owned scalar mixed-layout row for sum-only and score/report stats | Add x86 only if mixed-layout scene-change remains a measured gap after scalar consolidation. |
| Packed local-window filters | Median, speckle, Gaussian, bilateral, DoG, and packed-gradient row fills use frame-owned luma rows | Move remaining neighborhood extraction and adjustment blur/blend row fill to shared frame row helpers before adding more x86. |
| Packed adaptive/local stats | Uses local packed luma helpers inside local-stat row builders | Route luma row fill through frame-owned packed luma rows and cache rows by tag. |
| Packed YUYV threshold/diff | YUYV is handled by strided luma helpers, not packed color helpers | Keep as strided luma ownership; add explicit YUYV x86 rows where still slower. |
| Draw point-style channel paths | Draw still uses scalar per-pixel read/write for isolated point primitives | Keep point writes scalar unless metrics show setup dominates; span, mask, highlight, and frame overlay rows are now frame-owned. |

## Ownership Rule

New packed luma behavior should land in `eidos-frame` first when it is a row
primitive. Crate-local code should only decide operation mode and pass row
slices into frame-owned kernels.
