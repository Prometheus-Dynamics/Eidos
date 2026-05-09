# eidos-mask Task List

Mask crate. This crate owns binary/gray mask generation and mask algorithms: thresholding, morphology, connected components, flood fill, distance transforms, skeletons, and mask logic over `MaskFrame` storage. Detector-specific preprocessing recipes belong in `eidos-detectors`.

## Identity

- [x] Own mask-producing operations.
- [x] Own binary morphology and connected component analysis.
- [x] Own mask boolean logic and cleanup primitives.
- [x] Add distance transform, flood fill, skeleton, watershed-prep coverage.
- [x] Keep contour tracing in `eidos-contour`.

## CV Method Ownership

- [x] Thresholding
  - [x] Fixed threshold
  - [x] Otsu threshold
  - [x] Adaptive mean threshold
  - [x] Adaptive Gaussian threshold
    - [x] Separable integer Gaussian/binomial window
    - [x] Edge-cropped local normalization
    - [x] Reuses scratch column sums
    - [x] Supports luma access formats through `eidos-frame`
  - [x] Triangle threshold
  - [x] Sauvola/Niblack threshold
  - [x] Hysteresis threshold
    - [x] Low/high threshold classification
    - [x] 8-connected weak-pixel promotion from strong seeds
    - [x] Reuses scratch state buffer
    - [x] Supports luma access formats through `eidos-frame`
  - [x] ROI thresholding
  - [x] Benchmark/regression coverage
- [x] Mask boolean operations
  - [x] Invert
  - [x] And/or/xor/subtract/replace
  - [x] Saturating gray mask arithmetic
  - [x] Mask copy/fill with ROI
  - [x] Sparse mask apply
  - [x] Benchmark/regression coverage
- [x] Morphology
  - [x] Erode/dilate
  - [x] Open/close
  - [x] Gradient/top-hat/black-hat
  - [x] Rectangular radius kernel
  - [x] Cross/ellipse kernels
  - [x] Arbitrary binary kernel
  - [x] Hit-or-miss
  - [x] Reconstruction morphology
  - [ ] Separable/sliding-window min-max strategy
  - [x] Benchmark/regression coverage
- [x] Connected components
  - [x] Labels scratch reuse
  - [x] Component bounds/area metadata
  - [x] 4/8-connectivity policy
  - [ ] Two-pass union-find audit
  - [x] Run-length CCL path
  - [x] Label image output decision
  - [x] Component statistics: centroid, moments handoff
  - [x] Benchmark/regression coverage
- [x] Component filtering
  - [x] Area/bounds filters
  - [x] Retained-mask writeback
  - [ ] Shape filters from component metadata
  - [x] Keep/remove by label set
  - [x] Top-N components
  - [x] Benchmark/regression coverage
- [x] Mask reduction / cleanup
  - [x] Downscale/majority
  - [x] Sparse prune
  - [x] Gradient gate
  - [x] Generalize operation names beyond ArUco-derived needs
  - [x] Hole fill
    - [x] Border-background flood mark
    - [x] Fill enclosed zero regions in place
    - [x] Preserve visible-row padding
    - [x] Reuses scratch visited buffer
  - [x] Border clear
    - [x] Border-foreground flood mark
    - [x] Clear border-connected components in place
    - [x] Four-connected policy covered by tests
    - [x] Reuses scratch visited buffer
  - [x] Remove small holes/noise
  - [x] Benchmark/regression coverage
- [x] Flood fill and region growing
  - [x] Seeded flood fill
    - [x] Four-connected seed region fill
    - [x] Fill foreground or background regions in place
    - [x] Return filled pixel count
    - [x] Reuses scratch visited buffer
  - [x] Tolerance-based luma flood decision with `eidos-frame`
  - [x] Fill/copy/mask output modes
  - [ ] Queue scratch reuse
  - [x] Benchmark/regression coverage
- [x] Distance/skeleton/watershed prep
  - [x] L1 distance transform first cut
    - [x] Two-pass city-block distance
    - [x] Saturating u8 mask-shaped output
    - [x] Reuses scratch distance buffer
  - [x] L2/chessboard distance transform
  - [ ] Voronoi/nearest component labels decision
  - [x] Thinning/skeletonization
  - [x] Watershed marker prep
  - [x] Benchmark/regression coverage

## Format Targets

- [x] Destination: R8/GREY `MaskFrame`
- [x] Sources: R8/GREY, RGB/BGR/RGBA/BGRA, NV12/YUYV through luma access
- [ ] Bayer/high-bit-depth luma policy
- [x] Label output storage type decision
