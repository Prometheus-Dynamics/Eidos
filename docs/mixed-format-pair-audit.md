# Mixed-Format Pair Audit

Pair operations are a repeated video-path risk because the slow fallback is
usually two independent `value(x)` reads per pixel. That is correct, but it
can hide a large packed/planar tax behind an innocent operation name.

## Current Owners

| Pair Family | Owner | Specialized Pairs | Generic Fallback |
| --- | --- | --- | --- |
| SAD / scene-change sum | `eidos-frame::sum_abs_diff_luma_rows` | native/NV12 with native/NV12, YUYV with YUYV, packed color with packed color including mixed RGB/BGR and 3/4-byte layouts | Any cross-family pair, such as packed color versus YUYV/NV12/native |
| Scene-change stats/histogram | `eidos-frame::luma_row_pair_delta_stats` and `luma_row_pair_delta_histogram_stats` | native/NV12, YUYV, packed color layout pairs | Any cross-family pair |
| Absolute-difference heatmap | `eidos_frame::abs_diff_packed_luma_pair_row` plus native/strided row helpers | packed color layout pairs, native luma, YUYV-style strided luma | Cross-family pairs should be rejected or routed through a named specialized row, not silent materialization |
| Thresholded motion state | `eidos_frame::threshold_state_packed_luma_pair_row` plus native/strided helpers | packed color layout pairs, native luma, YUYV-style strided luma | Cross-family pairs need an explicit support-matrix row before being accepted |

## Keep / Reject Rule

- Same-family pairs are specialized in `eidos-frame` and may stay benchmarkable.
- Cross-family pairs are rejected by default unless a row helper is added with
  direct source access for both formats.
- No motion/filter/detector pair operation should materialize two luma frames
  just to make a generic pair path convenient.
- New pair support must add scalar expected-output tests for at least:
  native/native, YUYV/YUYV, packed3/packed3, packed3/packed4, packed4/packed3,
  and packed4/packed4.

## Next Specialization Candidates

| Pair | Reason |
| --- | --- |
| Native luma + YUYV | Common camera/decoded-mask comparison path; can be a strided/native row loop. |
| Native luma + packed4 | Useful when a model or previous frame is luma but current frame is display RGBA/BGRA. |
| NV12 + YUYV | Camera-format bridge; only worthwhile if it appears in real ingest pipelines. |

Anything outside these pairs should stay unsupported until a workload proves it
is worth a direct row kernel.

