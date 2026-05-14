# Video Precompute Plan Matrix

Repeated video processing should separate setup-time decisions from per-frame
row work. This matrix lists which operation families should grow reusable plans
or persistent state before more backend-specific acceleration is added.

| Area | Reusable Plan/State | Per-Frame Work That Should Remain | Notes |
| --- | --- | --- | --- |
| Frame access | Format class, channel offsets, luma policy, row byte shapes | Borrow rows and validate dimensions | Dispatch should happen once per operation call, not inside row loops. |
| Mask threshold | Source format path, output mask spec, threshold level | Row threshold writes | Packed paths should use fused luma rows selected by format. |
| Otsu/Triangle | Histogram storage and source luma path | Histogram clear/update, threshold decision, output pass | Persistent histogram array avoids allocation; clear cost remains explicit. |
| Adaptive thresholds | Radius, window area, row-ring capacity, column sums | Row-ring fill, rolling sums, output writes | Radius-specialized plans can remove repeated branch/setup. |
| Local statistics | Radius, sum/square buffers, threshold formula mode | Column updates and decision rows | Shared with Sauvola, Niblack, local filters. |
| Morphology | Structuring element offsets, separability, temp mask specs | Row-ring/window evaluation | Rect/cross/ellipse should split before loops. |
| Connected components | Connectivity, label storage width, row-run buffers | Row scan, union-find, component finalization | Label width should be chosen from frame size/component budget. |
| Flood fill/region ops | Connectivity, queue/bitset/row-run scratch | Seeded traversal and final writes | Queue capacity should persist across frames. |
| Distance transform | Metric, output cap, scratch distance width | Two-pass or FH distance work | Choose u8/u16/u32 scratch by cap and metric. |
| Skeletonize | Algorithm mode, temp buffers, occupancy/mark storage | Iterations and deletion decisions | Zhang-Suen predicate remains named and scalar-correct. |
| Contours | Retrieval mode, approximation mode, reusable contour vectors | Border following and hierarchy writes | Suzuki-Abe stays explicit; vectors retain capacity. |
| Color conversion | Layout conversion mode, coefficients, LUT/table pointers | Row conversion | HSV/Lab/gamma plans should document tolerances and table memory. |
| Bayer demosaic | Bayer pattern, output channel order, border policy | Row interpolation and stores | Bilinear 3x3 remains named until alternate modes are added. |
| Filters | Kernel coefficients, separability, row-ring/temp buffers | Row fill, horizontal/vertical/combine passes | DoG/unsharp/high-boost can reuse Gaussian plan components. |
| Geometry resize | Scale factors, interpolation mode, fixed-point map for stable sizes | Row sampling and stores | Identity/scale-only should be selected before hot loops. |
| Remap/warp | Map representation, border mode, interpolation mode | Row sampling and stores | Stable camera transforms should never rebuild maps per frame. |
| Draw | Clipped spans, color/blend mode, source/mask format path | Span writes/blends | Batch draw should amortize clipping and style setup. |
| Motion | Pair format path, thresholds, model buffer layout | Row-pair difference/update | Scene-change and absdiff share luma pair plans. |
| Detectors/Aruco | Preprocessing chain, candidate buffers, warp/sampling plans | Frame threshold, contour, candidate scoring, decode | Detector state should reuse mask/filter/geometry plans. |
| IO | Decode output format, stride/alignment policy | Decode into selected output buffers | Avoid decode-then-convert when camera/video can provide native target format. |

## Rules

- Plan creation may allocate; per-frame `apply` should reuse capacity and report any growth.
- Plans must include algorithm names or modes where multiple algorithms exist.
- Backend choice belongs in the plan or operation setup, not inside per-pixel loops.
- Plans should expose selected format/path in metrics so OpenCV comparisons are explainable.
