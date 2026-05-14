# In-Place Capability Matrix

This matrix records whether an operation can safely write into existing output
storage without changing the named algorithm. "Safe in-place" means the current
API already mutates the destination directly. "Scratch-assisted" means the
operation can support aliasing only with temporary rows/frames. "Unsafe" means
the source dependency would be overwritten before all reads complete.

| Area | Operation Family | Capability | Notes |
| --- | --- | --- | --- |
| Frame rows | Fill, invert, threshold-like byte rows | Safe in-place | One row is read and written once; use shared row helpers. |
| Frame rows | Copy/select rows | Safe only for exact same range or non-overlap | Partial overlap needs memmove-style handling or an explicit no-op check. |
| Frame rows | Binary byte math | Safe in-place for `dst == lhs` or `dst == rhs` when op semantics permit | `absdiff`, min/max, saturating add/sub can be alias-safe if rows are processed left-to-right and each output byte only depends on current input bytes. |
| Mask | `InvertMask` | Safe in-place | Already mutates the mask visible rows only. |
| Mask | `MaskFill` | Safe in-place | Destination-only ROI fill; padding must remain untouched. |
| Mask | `MaskCopy` | Safe for exact no-op, otherwise non-overlap or memmove row spans | Current API rejects aliases; relaxing it needs row-span overlap checks. |
| Mask | `MaskSparseApply` | Unsafe for source/destination alias unless semantics are changed | The source mask gates destination writes; writing destination can alter later source reads if aliased. |
| Mask | `MaskCombine` | Partly safe | `Replace` is copy-like; `And`, `Or`, `Xor`, `Subtract` can be row alias-safe for one input if each byte is read before write. |
| Mask | Fixed/global threshold | Unsafe for arbitrary alias | Source may be packed/luma and destination is mask; exact same mask-source threshold could be special-cased later. |
| Mask | Adaptive/local thresholds | Unsafe without scratch | Neighbor windows read rows that destination writes would overwrite. |
| Mask | Morphology, hit-or-miss, majority, sparse pruner | Scratch-assisted | Local windows require original neighboring rows; row-ring or temp output is required. |
| Mask | Reconstruction, flood fill, clear border, hole fill, components | Scratch-assisted | Topology state and queues are intrinsic; can mutate final mask after state is resolved. |
| Mask | Distance transform, watershed prep | Unsafe for source/destination alias | Distance passes need binary source stable while writing distances/seeds. |
| Mask | Skeletonize | Scratch-assisted | Iterative morphology and Zhang-Suen need stable iteration state and delayed deletion. |
| Motion | Scene scoring | No destination | Read-only reduction. |
| Motion | Absolute/threshold difference | Safe for output alias only if neither input row is overwritten before read | In practice reject alias until row-pair alias checks exist. |
| Motion | Trails, heat fade, background update | Safe or scratch-assisted by mode | Model/update buffers are intended to mutate; source frame aliasing needs explicit validation. |
| Color | Channel swap | Safe in-place when byte layout size is unchanged | RGB/BGR and RGBA/BGRA swaps are native in-place; channel add/drop is not. |
| Color | Alpha premultiply/unpremultiply, LUT, color adjust | Safe in-place | Each pixel depends only on its original pixel bytes. |
| Color | Format conversion with size/layout change | Unsafe | Requires separate destination or caller-managed output allocation. |
| Color | Bayer demosaic and Bayer-to-luma | Unsafe for destination alias | Mosaic source is smaller/different semantic layout. |
| Filter | Box/Gaussian/median/bilateral/local filters | Scratch-assisted | Neighbor reads require original rows; separable filters may use row rings and temp rows. |
| Filter | LUT, gamma, contrast stretch output pass | Safe in-place after reduction/precompute | Reductions must finish before mutation. |
| Filter | DoG, unsharp, high-boost, LoG | Scratch-assisted | Intermediate blur/combine stages require stable source rows. |
| Geometry | Crop | Safe only for ordered same-buffer moves with overlap-aware copy | Current safest path is separate destination. |
| Geometry | Flip | Scratch-assisted or direction-aware in-place | Horizontal flip can swap in row; vertical flip needs row temp. |
| Geometry | Rotate, resize, remap, warp | Unsafe generally | Source coordinates may revisit overwritten output locations. |
| Draw | Fill primitives | Safe in-place | Destination-only spans. |
| Draw | Overlay/blend/mask draw | Safe in-place for destination, source overlay must not alias unless exact policy allows | Blend reads destination pixel before writing it. |
| Contour | Suzuki-Abe contour extraction | No destination mutation | Reads mask and writes contour vectors; optional debug label maps must be separate. |
| Contour | Contour draw | Safe in-place for draw target | Contour geometry is precomputed; draw target is destination-only spans. |
| Detectors/Aruco | Preprocessing pipeline | Scratch-assisted | Threshold, contour, warp, and sampling stages should reuse owned intermediate buffers. |
| Temporal | Decay/fade/blend accumulators | Safe in-place for model buffers | External frame input must not alias model/output unless mode explicitly supports it. |

## Implementation Rules

- Operations that are safe in-place should call `validate_output_alias(..., Allow)` only after their row loop has an alias-safe implementation.
- Operations that are unsafe should continue using `validate_no_alias_if_required`.
- Scratch-assisted operations should expose reusable operation state before allowing aliasing.
- Any relaxed alias policy needs tests for separate buffers, exact same backing, and padded rows.
