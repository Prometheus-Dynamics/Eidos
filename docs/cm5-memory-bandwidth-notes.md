# CM5 Memory Bandwidth Notes

These notes turn the metrics byte counters into a CM5-oriented review checklist. They are estimates for ranking operation families, not replacements for hardware profiling.

Current metrics support:

- `Input Read`, `Prev Read`, `Model Read`, and `Output Written` columns in support-matrix metric markdown.
- `Scratch`, `Scratch Class`, and `Scratch B/px` columns for scratch pressure.
- `visible_frame_bytes` and `estimate_row_stream_bandwidth` in `eidos-frame` for format-level byte estimates.

## 1080p Visible Payload Baselines

At `1920x1080` (`2,073,600` pixels):

| Format Class | Visible Bytes | Bytes/px | Notes |
| --- | ---: | ---: | --- |
| `R8` / `GREY` / Bayer single plane | `1.98 MiB` | `1.00` | Native luma and mask rows. |
| `NV12` | `2.97 MiB` | `1.50` | Y plane plus interleaved half-height chroma. |
| `YUYV` | `3.96 MiB` | `2.00` | Luma can be read with stride-2 rows when chroma is not needed. |
| `RGB3` / `BGR3` / `RG24` / `BG24` | `5.93 MiB` | `3.00` | Packed3 is alignment-hostile but lower bandwidth than packed4. |
| `RGBA` / `BGRA` | `7.91 MiB` | `4.00` | Packed4 is row-kernel friendly but doubles native luma bandwidth. |

## Operation Family Estimates

| Family | Typical Visible Traffic | Bandwidth Risk | Main CM5 Control |
| --- | ---: | --- | --- |
| Native streaming mask/luma rows | `1 read + 1 write` = `2 B/px` | Usually memory-light | Keep `0 B` scratch and one destination write. |
| Packed luma-derived rows | `2-4 read + 1 write` = `3-5 B/px` | Medium on RGB/BGRA video | Fuse luma extraction with the operation; avoid materialized luma frames. |
| Two-input motion diff/SAD | `2 reads + optional 1 write` = `2-9 B/px` depending formats | Medium/high for packed pair rows | Use shared pair-row kernels and account previous/current reads separately. |
| Color packed transforms | `3-4 read + 3-4 write` = `6-8 B/px` | Often compute-bound for HSV/Lab, bandwidth-bound for channel copy/swap | Split channel-copy/add/drop from math transforms. |
| Draw frame overlay/blend | `src read + dst read + dst write` = `9-12 B/px` for packed3/4 | High unless mode collapses to copy/fill | Hoist blend mode and use opaque/copy/span shortcuts that preserve semantics. |
| Separable filters | Row-ring reads plus one write, usually `3+ B/px` visible and row scratch | Mixed compute/bandwidth | Keep scratch to row rings; fuse combine passes when exact. |
| Median/bilateral/local stencils | Neighborhood reads dominate cache reuse | Often compute-bound, but packed luma extraction adds bandwidth | Reuse luma row rings and fixed-radius specialized accumulators. |
| Integral/local-stat masks | One read, multiple column/window state updates, one write | State bandwidth can dominate | Keep column sums small and reusable; avoid full-frame intermediates. |
| Distance/topology/contours | Multiple mask scans plus label/visited/candidate state | High memory-pressure risk | Prefer bitsets, generation marks, compact labels, row-runs, and ROI bounds. |
| Geometry remap/warp | `1-4` source samples plus one write; map reads may exceed image reads | Map bandwidth can dominate | Use plan-owned maps, compact fixed-point maps, and ROI/output-window clipping. |

## CM5 Target Budget

| Class | Scratch Target | 1080p Bandwidth Target | 60 FPS Budget | Notes |
| --- | ---: | ---: | ---: | --- |
| Streaming row op | `0 B` | `<= 8 B/px` (`<= 15.82 MiB/frame`) | `<= 949 MiB/s` visible traffic | Good fit for video pipelines if no hidden allocation. |
| Row-ring stencil | `< 100 KiB` | `<= 16 B/px` (`<= 31.64 MiB/frame`) | `<= 1.85 GiB/s` visible traffic | Still feasible when row reuse is cache-friendly. |
| Small-table color/filter | Static or reused tables; hot scratch `< 100 KiB` | Depends on table locality | Avoid per-frame table allocation | Lab/HSV tables should be initialized once. |
| Frame-state topology | Prefer bitset/compact labels; justify any `> 100 KiB` | Multiple frame scans expected | FPS target depends on active pixels/iterations | Metrics need active rows, changed pixels, and queue counts. |
| Map-driven geometry | Plan-owned map memory; no per-frame map rebuild | Image traffic plus map traffic | Reused maps are mandatory for video | Fixed-point maps reduce bandwidth before threading. |

## Review Rules

- A streaming operation over `100 KiB` scratch is a defect unless the task list names the algorithmic reason.
- A packed-derived operation should either fuse luma extraction into the row kernel or document why luma must be reused later.
- Any operation above `1 MiB` scratch needs a row/tile/bitset/compact-label alternative listed before acceleration work.
- For video paths, prefer caller-owned plans/scratch over per-frame allocation even when timing looks acceptable.
- Compare bytes separately for current input, previous input, model state, and output writes; model traffic is often the hidden CM5 cost.

## Full-Frame Scratch Alternatives

Current `metrics/current` rows over `100 KiB` are concentrated in stateful mask, contour, and exact histogram operations. The table below lists the non-acceleration alternatives to try before adding more backend-specific code.

| Operation Family | Current Pressure | Avoid Full-Frame Scratch Path | Row/Tile Streaming Path | Reuse Path |
| --- | --- | --- | --- | --- |
| `mask::distance_transform` L2 | Historic full-frame `7.91 MiB`; current L2 row buffers about `41.26 KiB` on non-trivial fixtures | Keep L1/chessboard on destination-backed `u8`; keep L2 on capped `u16` row work buffers | Process only current envelope rows; do not restore full-frame distance planes | Keep row buffers in operation scratch or caller scratch between video frames. |
| `contour::suzuki_abe_ccomp_border_following` | Up to about `4.46 MiB` label/visited state | Use `u8 -> i16 -> i32` label fallback only when border numbering requires it | Crop to foreground bounds and scan row transitions before following borders | Add caller-provided contour scratch and reusable contour point storage. |
| `mask::threshold_hysteresis` | About `4.00 MiB` on equal-row full-frame cases in old full matrix | Classify directly into destination; use compact `u16/u32` queues only for weak-pixel propagation | Queue spans or row runs of weak pixels instead of whole-frame state | Reuse threshold/luma row scratch when a pipeline performs threshold then hysteresis. |
| `mask::skeletonize` iterative morphology | About `3.96 MiB` work masks | Replace full mark/work buffers with bitsets where the algorithm only needs binary state | Track active bounds, dirty rows, and candidate spans across iterations | Reuse eroded/current/deletion state between frames with identical dimensions. |
| `mask::skeletonize_zhang_suen` | Scratch now smaller, but time dominates; candidate marks still matter | Keep compact deletion index buffers; avoid reviving active-candidate vectors that increased scratch | Add dirty-row/frontier metrics, then skip unchanged row ranges without changing predicates | Reuse deletion buffers and generation marks between sub-iterations and frames. |
| `contour::connected_component_boundaries` | Around `2.0 MiB` label/state rows on dense/random fixtures | Use `LabelPlane` width fallback and row-run components | Emit boundary candidates from row runs instead of scanning full labels repeatedly | Share row-run/label scratch with contour and fill/region ops. |
| `mask::prepare_watershed` | Around `2.02 MiB` state on non-trivial fixtures | Compact labels and queues; avoid separate full-frame visited maps | Tile or row-run frontiers for basins and borders | Reuse label/queue scratch from connected components when the pipeline permits. |
| `color::joint_histogram` exact bins | `256 KiB` exact 256x256 bins | Use quantized NxN APIs when exact 256-bin pairs are not required | Stream rows directly into caller-owned bins | Prefer `calculate_into`/`calculate_quantized_into` in video loops. |

Persistent scratch examples for video loops:

- Keep one operation instance per stream and resolution when the API owns reusable scratch internally.
- Prefer `*_into` APIs for histograms and stats so caller-owned buffers hold capacity across frames.
- Pass a future caller scratch object through contour/mask pipelines once exposed, rather than letting each stage retain separate full-frame state.
- Keep geometry remap maps as plan-owned data and update only when calibration or transform parameters change.
