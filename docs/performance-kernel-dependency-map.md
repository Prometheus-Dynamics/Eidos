# Performance Kernel Dependency Map

This map is the current consolidation target for scalar and x86 work. It is deliberately about ownership and consumers, not benchmark data. The goal is one tested primitive per behavior, with crate-local code only where the algorithm truly owns different semantics.

## Owner Model

| Owner | Primitive Family | Current Consumers | Consolidation Rule |
| --- | --- | --- | --- |
| `eidos-frame` | Format-native row readers/writers, packed luma extraction, packed copy/fill, row pair validation | `color`, `mask`, `motion`, `filter`, `geometry`, `draw`, `sampling` | Any byte-layout, FourCC, stride, or packed-channel primitive starts here unless it is algorithm-specific. |
| `eidos-frame` | Byte row math: copy, fill, threshold, absdiff, min/max, horizontal sum, blend/select | `mask`, `motion`, `draw`, `color` | Scalar and x86 variants should share one API and one parity test surface. |
| `eidos-frame` | Pair-row luma readers for two-input operations | `motion`, future detector/template scoring | Pair readers should fuse luma extraction with the caller callback instead of materializing full luma frames. |
| `eidos-filter` | Stencil row rings, border policies, fixed-kernel 3x3/5x5 helpers | `filter`, `mask`, detector preprocessing | Reusable local-window traversal belongs here until it becomes frame-format generic enough to move to `eidos-frame`. |
| `eidos-mask` | Binary-mask topology and region state: bitsets, compact queues, label buffers, row runs | `mask`, `contour`, `detectors` | Region/topology state should be shared through scratch primitives rather than copied across contour/mask/detector code. |
| `eidos-geometry` / `eidos-sampling` | Interpolation, remap, warp, fixed-point map plans | `geometry`, `sampling`, `aruco`, detectors | Sampling math stays centralized; detector and ArUco code should consume plans instead of embedding samplers. |
| `eidos-draw` | Span generation and primitive clipping | `draw`, motion overlays, contour visualization | Shape traversal stays in draw; row writes and blends come from frame-owned byte primitives. |

## Shared Kernel Consumers

| Kernel | Existing Or Near-Term Consumers | First API Shape To Prefer |
| --- | --- | --- |
| Packed luma row reader | `color::convert_to_luma`, `mask::threshold`, adaptive threshold packed rows, `motion::absolute_difference`, `motion::scene_change`, packed filter edges/median | `read_luma_row(src, y, dst)` plus `with_luma_row(src, y, callback)` for fused callers. |
| Pair packed luma reader | `motion::difference`, `absolute_difference`, `threshold_difference`, `scene_change` | `with_luma_pair_rows(current, previous, y, callback)` to avoid two temporary rows when possible. |
| Threshold row | `mask::threshold`, hysteresis classification, detector mask prep, color threshold masks | `threshold_row(src, threshold, polarity, dst)` with scalar and x86 parity tests. |
| Abs difference row | `motion`, mask arithmetic, frame comparison metrics | `absdiff_row(a, b, dst)` and `absdiff_sum_row(a, b)` for SAD-only consumers. |
| Horizontal sum / SAD | `motion::scene_change`, histograms, template scoring, future metrics | `sum_u8_row`, `sad_u8_row`, and packed-luma fused variants. |
| Mask combine/select | `mask::combine`, `mask::apply_sparse`, draw overlay, color apply-mask, motion highlight | `select_row(mask, a, b, dst)` and `masked_copy_row(mask, src, dst)`. |
| Packed4 blend | draw overlays, motion highlight, color alpha operations | One packed4 blend row with explicit blend mode and alpha policy. |
| Row ring luma cache | packed median, packed edges, adaptive threshold packed rows, Gaussian-family packed filters | Fixed-size row-ring object with tags, width, and format policy. |
| 3x3 stencil row | Sobel/Prewitt/Scharr/Laplacian, morphology, hit-or-miss, local threshold radius-3 | Shared traversal plus algorithm callback; keep exact border policy explicit. |
| Prefix/sliding window row | adaptive mean/local stats, box blur, local variance | Shared row update primitives, with u16/u32 accumulator modes selected at setup. |
| Bitset occupancy scan | contours, skeletonize, connected components, flood fill, hysteresis | `any`, `all`, `first_set`, row clear/fill, and generation-marker support. |
| Compact queue/deque | flood fill, hole fill, clear border, watershed, hysteresis, topology thinning | One queue/deque scratch primitive with high-water reporting. |
| Label buffer | connected components, Suzuki-Abe CCOMP hierarchy, watershed | `u16` first, overflow to `u32`, with row-run mode where possible. |

## Duplication Audit

| Pattern | Current Spread | Target |
| --- | --- | --- |
| Packed RGB/BGR luma math | `color::rows`, `mask::threshold`, `filter::edges`, `filter::median_speckle`, `motion` paths | Single coefficient and rounding policy in `eidos-frame`, with scalar/x86 implementations behind the same function names. |
| x86 byte threshold/compare | mask threshold, hysteresis classification, detector prep | One x86 compare/threshold module consumed by mask and detector paths. |
| x86 absdiff/SAD | motion difference, scene change, mask arithmetic | One x86 byte math module with direct output and sum-only modes. |
| Packed4 blend/write | draw overlay, motion highlight, alpha premultiply/channel ops | Shared packed4 blend/write rows; draw owns span generation only. |
| Row-ring tag handling | filter median, filter edge, mask adaptive/local stats | One row-ring helper with explicit border policy and no full-frame materialization unless documented. |
| Scratch high-water accounting | per-crate operation structs | Shared scratch primitives report named-buffer high-water, then support metrics classify it. |

## Immediate Work Order

1. Move scalar packed-luma row readers and pair readers behind a single `eidos-frame` API.
2. Add parity tests for packed luma and pair-row luma over odd widths, padded strides, RGB/BGR ordering, RGBA/BGRA ordering, YUYV, and NV12.
3. Retarget `mask::threshold`, `motion::absolute_difference`, `motion::scene_change`, and packed filter edges to the shared readers.
4. Move scalar/x86 threshold, absdiff, and SAD rows into one byte-math owner module.
5. Retarget mask/motion/detector byte ops to the shared byte-math module.
6. Consolidate row-ring luma cache helpers before doing more packed stencil work.
7. Consolidate bitset/queue/label scratch primitives before the next topology or contour memory pass.
