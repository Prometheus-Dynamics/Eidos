# Mask Operation Classes

This classifies `eidos-mask` operations by their dominant data dependency. The
classification is intentionally independent of current implementation details so
we can decide whether an optimization should be a row kernel, row-ring kernel,
region representation, full-state topology pass, or distance-state pass.

| Operation | Class | Primary Dependency | Optimization Direction |
| --- | --- | --- | --- |
| `ThresholdLuma` | Streaming | One input luma row to one mask row | Shared luma row readers, packed-luma fused rows, in-place forbidden unless source is already the destination mask. |
| `OtsuThreshold` | Streaming + Reduction | Histogram pass, then threshold write pass | Shared histogram rows, reusable histogram storage, optional caller-owned histogram state. |
| `TriangleThreshold` | Streaming + Reduction | Histogram pass, then threshold write pass | Same histogram plan as Otsu; keep threshold selection scalar and deterministic. |
| `AdaptiveMeanThreshold` | Local Window | Sliding box sums over luma rows | Shared luma row ring, column-sum scratch reuse, fixed-radius specialized updates. |
| `AdaptiveGaussianThreshold` | Local Window | Fixed weighted neighborhood over luma rows | Shared luma row ring, row/column partial reuse, radius-specialized kernels. |
| `SauvolaThreshold` | Local Window | Local mean and variance | Shared local-stat row kernel, reusable sum/square-sum columns. |
| `NiblackThreshold` | Local Window | Local mean and variance | Same local-stat core as Sauvola with different decision rule. |
| `HysteresisThreshold` | Topology/State | Weak/strong connectivity propagation | Compact state buffers, bitset queues, shared threshold classification rows. |
| `InvertMask` | Streaming | One mask row in place | Shared byte invert row, in-place native. |
| `MaskCopy` | Streaming | Source mask row to destination row | Shared copy row, ROI-span copy, in-place allowed only as exact no-op. |
| `MaskFill` | Streaming | Destination row only | Shared fill row, ROI-span fill. |
| `MaskSparseApply` | Streaming | Source mask row conditionally writes destination row | Shared sparse apply row, span/run skip for sparse masks. |
| `GrayscaleArithmetic` | Streaming | Two luma rows to one output row | Shared row-pair byte math, packed-luma fused rows. |
| `MaskCombine` | Streaming | Two mask rows to one output row | Shared binary mask combine rows, in-place variants for lhs/rhs destination. |
| `Morphology` | Local Window | Structuring element over neighboring mask rows | Row-ring neighborhood kernels, separable rectangle modes, compact bit rows for binary masks. |
| `HitOrMiss` | Local Window | Ternary structuring element over neighboring rows | Shared row-ring neighborhood kernel, precomputed kernel offsets. |
| `MorphologicalReconstruction` | Region/Topology | Iterative constrained propagation | Row-run queue, changed-row tracking, compact frontier state. |
| `ConnectedComponents` | Region/Topology | Connected foreground regions | Row-run labels by default, compact labels when possible, optional full labels only when requested. |
| `ComponentFilter` | Region/Topology | Component labels and features | Reuse connected-component output, avoid relabeling when filtering in place. |
| `MaskDownscale` | Local Window | Fixed source block to one output pixel | Fixed-factor row/block kernels, packed bit output option later. |
| `MajorityFilter` | Local Window | Neighborhood foreground count | Shared local-count/integral core, row-ring alternative for small radii. |
| `SparsePruner` | Local Window | Neighborhood foreground count plus source mask | Same local-count core as majority, skip empty spans. |
| `SeededFloodFill` | Region/Topology | Seeded connected region | Bitset visited/candidate storage, row-run flood fill for broad regions. |
| `ToleranceLumaFloodFill` | Region/Topology | Seeded connected region with luma tolerance | Shared luma row readers plus row-run/bitset frontier. |
| `HoleFill` | Region/Topology | Background regions not connected to border | Border-connected row-run state, avoid full byte background where possible. |
| `BorderClear` | Region/Topology | Foreground components touching border | Row-run labels and border-touch flags, compact union-find state. |
| `RemoveSmallNoise` | Region/Topology | Foreground component area | Connected-components row-run reuse, selected-label bitset. |
| `RemoveSmallHoles` | Region/Topology | Background component area inside foreground | Border clear plus connected-components reuse, compact background representation. |
| `DistanceTransform` | Distance/State | Multi-pass nearest-background distance | Typed scratch rows/columns, smaller distance storage when output cap permits. |
| `WatershedPrep` | Distance/State | Distance transform plus seed threshold | Reuse distance scratch and threshold write, expose metrics for each stage. |
| `Skeletonize` (`IterativeMorphology`) | Topology/State | Repeated erosion/opening until convergence | Reuse morphology row rings and scratch frames, changed-row early stop. |
| `Skeletonize` (`ZhangSuenThinning`) | Topology/State | Iterative thinning with neighbor transitions | Bitset marks, row occupancy scans, changed-row bounds. |
| `GradientGate` | Local Window + Streaming | Gradient neighborhood then mask gate | Shared gradient row-ring, fused gate write where exact output is preserved. |

## Shared Rules

- Streaming operations should not allocate full-frame scratch.
- Local-window operations should prefer row rings or compact fixed-size column state.
- Region/topology operations should prefer row runs, bitsets, and reusable queues over byte-per-pixel side maps.
- Distance/state operations may need full-frame state, but the width of that state must be justified by the configured output cap and algorithm.
- Packed-derived operations should consume shared luma readers or fused packed-luma rows; they should not materialize a full luma frame unless a caller explicitly chooses that path.
