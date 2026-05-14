# Performance Hot Loop Audit

This audit records the current repeated-pass, dispatch, and branch-density risks seen in the operation crates. It is a planning artifact for kernel work; it does not change algorithm semantics.

## Repeated Pass Audit

| Area | Representative Operations | Source Reads | Destination Writes | Scratch Scans | Current Risk | Next Action |
| --- | --- | ---: | ---: | ---: | --- | --- |
| Streaming byte rows | threshold, invert, copy, fill, sparse apply, luma arithmetic | 1 | 1 | 0 | Low. Most hot rows route through `eidos-frame` row helpers. | Keep new streaming ops on frame-owned rows and record backend in metrics. |
| Packed luma-derived rows | threshold from RGB/BGR/RGBA/BGRA/YUYV, motion difference, scene change | 1 packed read | 0-1 | 0 | Medium. Shared luma rows exist, but several consumers still pay packed extraction cost per op. | Add fused packed row kernels for operation pairs before adding rayon. |
| Color packed transforms | HSV/HSL/Lab/YCbCr, channel add/drop/swap | 1 | 1 | tables only | Medium. Transform dispatch is outside rows, but generic packed transform closures remain in per-pixel loops. | Split same-layout, layout-change, channel-add, and channel-drop plans. |
| Draw spans and overlays | fill, contours, mask overlay, frame overlay | 1-2 | 1 | 0 | Medium. Primitive setup is separate, but some blend-mode decisions still occur inside pixel loops. | Emit spans first, then use row/span writers with preselected blend functions. |
| Local-window filters | box, Gaussian, median, edge, morphology, bilateral | 3+ rows per output row | 1 | row-ring/window | Medium/high. Row rings reduce materialization, but each family manages rings separately. | Consolidate row-ring and stencil helpers across filter/mask/frame. |
| Gaussian-family combine filters | DoG, unsharp, high-boost, LoG-style paths | multiple blur reads | 1 | full/row blur buffers | Medium. Some combine passes are separate from blur passes. | Fuse blur+combine only when output is exact versus separate scalar passes. |
| Adaptive/local statistics | adaptive mean/gaussian, local threshold/stat rows | 1 plus column/window updates | 1 | column sums/row rings | Medium. Setup is mostly outside loops; repeated packed luma extraction remains costly. | Reuse luma rings and column sums across video frames/configured plans. |
| Distance/state masks | distance transform, watershed, hysteresis | 1+ passes | 1 | frame-scale state | High memory pressure. Scratch is algorithmic but must be compact. | Prefer bitsets, generation marks, u16 labels, and bounded queues. |
| Topology/thinning | Zhang-Suen, skeletonize, hit-or-miss | iterative full scans | 1 per iteration | mark/candidate maps | High. Correct algorithms require repeated passes, but unchanged rows can be skipped. | Add row occupancy/frontier metrics and row-run candidate sets. |
| Contours/components | Suzuki-Abe, connected components, hierarchy | scan plus border follow | contour output | labels/visited/point buffers | High on dense/random inputs. Label width and point-buffer churn dominate memory. | Shrink labels, reuse contour storage, add row occupancy scans. |
| Geometry sampling | remap, warp, resize | 1-4 source samples per output pixel | 1 | maps/plans | Medium. Dispatch mostly happens before row loops, but sampler modes remain split across local modules. | Move remap/warp/resize under shared sampling plan objects. |

## Dispatch Audit

| Area | Setup State | Hot-Loop Risk | Required Cleanup |
| --- | --- | --- | --- |
| Runtime backend selection | Centralized through `eidos-core::X86FeatureSet`. | Low. Some loops still do operation-specific capability checks before entering rows. | Continue using metrics `CvBackendKind` for selected/rejected backends. |
| Format/layout dispatch | Most public ops match format before row loops. | Medium in color packed transforms and mask format paths. | Store per-run plan structs with width, layout, coefficients, and function pointer/monomorphized row op. |
| Algorithm/mode dispatch | Named algorithms exist for Suzuki-Abe, Zhang-Suen, adaptive mean/gaussian, fixed kernels. | Medium where mode `match` remains inside row or pixel loops. | Hoist mode matches into row-function selection. |
| Border dispatch | Shared scalar border policies exist. | Medium in geometry/filter local samplers. | Precompute border policy into sampler/stencil plan. |
| Output alias/in-place dispatch | Capability matrix exists. | Low/medium. Some ops still allocate destination by default. | Prefer borrowed output for streaming paths and reject unsafe aliasing early. |
| Dynamic trait/object calls | No broad hot-path trait-object dependency found in operation loops. | Low. Main risk is closure-heavy generic row transforms, not trait objects. | Replace closure transforms with named row kernels for the slow formats. |

## Inner-Loop Dispatch Findings

| Area | Representative Sites | Finding | Cleanup Target |
| --- | --- | --- | --- |
| Dynamic trait objects | Operation crates do not show broad `dyn`/`Box<dyn>` use in row or pixel loops. | Trait-object dispatch is not the common slowdown. The dispatch risk is mostly generic closures and format/mode branches in scalar loops. | Keep row kernels as concrete functions or monomorphized helpers; do not add trait-object backend APIs on hot paths. |
| Color packed conversion closures | `crates/color/src/rows/packed_rows/mod.rs` generic transform helpers using `FnMut(Rgb8) -> Rgb8`. | This keeps public conversion code compact but can hide per-pixel call overhead and inhibits layout-specific row tuning. | Split same-layout, layout-change, channel-add, and channel-drop conversion plans; keep generic closure rows only as fallback. |
| Draw pixel blending | `crates/draw/src/pixels/mod.rs` blend decisions and mask-run loops. | Many paths have been moved to span/row kernels, but generic pixel writers still retain blend/mode dispatch for fallback cases. | Continue replacing hot overlay modes with preselected RGB/BGR/RGBA/BGRA row writers. |
| Geometry remap/warp sampling | `crates/geometry/src/warp/remap_sampling/mod.rs` interpolation and border decisions. | `sample_remap_rows` still branches on interpolation and sample validity per output pixel for general maps. | Build remap/warp plan structs that preselect nearest/linear and border policy, and split interior ROI from border rows. |
| Filter generic local windows | `crates/filter/src/blur/baseline/local_filters/mod.rs`, `median_speckle`, `bilateral`, and generic convolution rows. | Radius/border/sample decisions are still present in the general fallback loops; fixed 3x3 paths are faster where already split. | Keep named fixed-kernel radius-1/radius-3 paths separate from generic radius/border fallbacks. |
| Filter gradient dispatch | `crates/filter/src/edges/baseline/gradient/*`. | Kernel and output-shape dispatch is mostly outside loops, but border/error handling remains mixed into row paths. | Split border rows from interior rows and keep Sobel/Prewitt/Scharr row functions separate. |
| Mask threshold output setup | `crates/mask/src/threshold/output/mod.rs`. | Closure use is setup-level output routing, not per-pixel. | Keep as-is unless benchmarked output allocation or alias decisions regress. |
| Motion background update policy | Motion background code and tests use update-policy matches around per-pixel update rules. | Config policy can be hoisted into selected row update functions when these rows become a target again. | Add running-average and running-variance row kernels with policy selected once per operation. |

## Branch Density Notes

| Area | Branch Pattern | Why It Matters | Mitigation |
| --- | --- | --- | --- |
| Topology/thinning | Neighbor-count and transition predicates per foreground pixel. | Random/noisy masks cause unpredictable branches. | Use occupancy rows to skip empty/stable rows, and keep exact predicate logic local to candidate pixels. |
| Contours/components | Foreground/background transitions plus queue/label checks. | Dense and random masks stress branch prediction and memory bandwidth. | Row-run scans, compact labels, and generation/bitset visited maps. |
| Color HSV/HSL | Sector/max/min decisions per pixel. | Natural video varies by pixel, so branch predictor sees mixed paths. | Table or fixed-point row kernels where tolerances allow; split common RGB/RGBA layouts. |
| Lab/gamma transforms | Lookup/table path plus clamp/round decisions. | Mostly compute/table-load bound; branches are less important than cache locality. | Table-size budget and reusable transform plans. |
| Geometry samplers | Border checks and interpolation mode decisions. | Warps near borders branch more; per-pixel mode matches are avoidable. | ROI/output-window clipping and sampler plan objects. |
| Draw blending | Blend mode, alpha, mask, and clipping conditions. | Overlay operations are throughput-sensitive and branch-heavy on mixed-alpha content. | Span generation plus preselected row blend kernels. |
| Local filters | Border handling and min/max/median compare networks. | Interior rows can be branch-light; borders should not tax whole-frame loops. | Split border rows from interior rows and reuse fixed-kernel row functions. |

## Direct Row Iteration Inventory

| Crate | Main Local Row Iteration Sites | Shared Owner Target |
| --- | --- | --- |
| `eidos-color` | `rows/packed_rows`, `rows/mask_rows`, `rows/stats_rows`, `ops/merge_masks` | `eidos-frame` row readers/writers plus color conversion plans |
| `eidos-mask` | threshold, grayscale arithmetic, downscale, flood fill, cleanup, skeletonize, distance transform | `eidos-frame` byte rows and `eidos-scratch` state primitives |
| `eidos-motion` | scene scoring/reporting, highlight, summary | `eidos-frame` pair-row and draw/color overlay helpers |
| `eidos-filter` | blur, Gaussian, bilateral, median/local filters, edges, pyramids | shared row-ring/stencil primitives |
| `eidos-geometry` | warp fast paths, remap sampling, pixel helpers | `eidos-sampling` sampler plans and row writers |
| `eidos-draw` | raster basic/polygon and pixel blend loops | span generator plus frame-owned fill/blend rows |
| `eidos-contour` | scanline components, Suzuki-Abe label/visited scans | `eidos-scratch` bitset/label/row-run storage plus mask occupancy scans |
