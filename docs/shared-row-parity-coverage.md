# Shared Row Parity Coverage

This note records the current parity coverage for shared `eidos-frame` row helpers. It is scoped to shared helpers only; crate-local x86 kernels remain tracked by the scalar-vs-x86 task in `docs/performance-gap-task-list.md`.

## Covered Shared Helpers

| Helper family | Coverage |
| --- | --- |
| Row fill/copy | `fill_u8_row`, packed RGBA/BGRA fill, packed4 pattern fill, `copy_u8_row`, and packed row copy cover zero, short, odd, vector-tail, and padded destination tails. |
| Strided luma | `luma_strided_row`, `threshold_luma_strided_row`, and `sum_abs_diff_luma_strided_row` cover odd strides `1`, `3`, `5`, and `7`, with destination tail preservation. |
| Native threshold/diff | Native threshold, difference mask, threshold-state rows, and gate-by-threshold rows cover scalar oracles across tail widths and threshold edge values. |
| Byte arithmetic | `abs_diff`, saturating add/subtract, min, max, and clamp rows cover odd/tail widths and verify untouched destination padding. |
| Mask compare rows | Range, equality, greater-than, packed-channel range, and channel row extraction cover expected values and output tails. |
| Packed luma rows | Packed luma extraction, packed threshold, packed luma SAD, packed absdiff, packed pair SAD, packed threshold-state, and packed grayscale arithmetic cover RGB/BGR/RGBA/BGRA layout pairs and odd/tail widths. |
| Packed color rows | Channel swap, premultiply, unpremultiply, RGB/YCbCr conversion, mask clear/apply/highlight, source-over, and additive packed rows cover layout-specific scalar oracles and tails. |
| Local 3x3 rows | Median, gradient magnitude, morphology, and neighborhood helpers cover short and odd row widths against scalar oracles. |
| Pack/unpack rows | `u8 -> u16`, `u8 -> i16`, saturating `u16/i16 -> u8`, and binary mask bit-pack/unpack cover tail widths and tail-byte preservation. |
| Format row views | Single-plane stride padding, packed color source/sink, ROI luma, ROI packed color, and NV12 validation tests verify visible rows exclude padding. |

## Remaining Boundary

The shared-helper task is considered covered by the frame test suite. The remaining parity work is crate-local backend coverage: filter Gaussian/DoG rows, mask adaptive threshold rows, Bayer stores, draw overlay x86 rows, and any new x86-only row kernels added after this audit.
