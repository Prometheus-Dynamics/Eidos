# Filter Scratch Targets

These targets define what counts as acceptable memory pressure for filter
families before adding more acceleration backends. They are budgets, not proof
that every row already meets the target.

| Filter Family | Target Scratch Class | Target Budget | Current Direction |
| --- | --- | ---: | --- |
| LUT, gamma, contrast, normalize, equalize output rows | `zero` or small fixed table | `0 B` hot scratch; fixed tables/results owned by config/output | Keep streaming row writes and report table/result memory separately from scratch. |
| Box blur / adaptive box-style filters | `row-ring` or column sums | Under `100 KiB` at 1080p for common radii | Reuse row/column scratch in the operation object; avoid full-frame integral images unless a named mode requires them. |
| Gaussian / binomial blur | `row-ring` | Under `100 KiB` at 1080p | Keep separable horizontal/vertical rows and exact binomial kernels; current focused Gaussian rows are already row-ring sized. |
| DoG, unsharp, high-boost, sharpen | `row-ring` plus combine row | Under `100 KiB` at 1080p | Fuse blur/combine where exact separate-pass output is preserved; do not retain full-frame blurred intermediates. |
| Median, speckle, local min/max | `row-ring` | Under `100 KiB` for 3x3/common radii | Use shared luma row rings and fixed-radius kernels; larger radii need an explicit histogram/sliding-window mode. |
| Bilateral radius-1/common kernels | `row-ring` or zero extra beyond luma rows | Under `100 KiB`; no large pair table | Keep spatial/range constants small and reusable; avoid the rejected 1 MiB pair-table strategy. |
| Edge gradients, Sobel/Prewitt/Scharr | `row-ring` | Under `100 KiB` | Share 3-row neighborhood buffers with filter/mask stencils and report gradient output writes separately. |
| LoG / convolution with arbitrary kernels | documented row/tile state | Under `100 KiB` for small kernels; larger kernels need documented coefficient/tile state | Separate fixed-kernel paths from generic convolution so common kernels stay row-ring sized. |
| CLAHE | tile histograms and clip buffers | Under `100 KiB` when bin/channel count permits; otherwise documented tile-state exception | Reuse tile histograms/clip buffers across frames and scale storage by requested bins/channels. |

## Rules

- A streaming filter using more than `100 KiB` scratch is a defect unless this
  file names the algorithmic reason.
- A local-window filter should prefer row rings or fixed-size column state over
  full-frame temporaries.
- Any full-frame scratch must be tied to a named public algorithm mode and
  recorded in the optimization decision ledger before it is kept.
- For video streams, retained scratch capacity is acceptable only when it avoids
  per-frame allocation and remains visible through metrics.

