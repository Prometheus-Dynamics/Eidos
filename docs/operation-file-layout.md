# Operation File Layout Refactor

This tracks the mechanical refactor needed before revisiting operation routing,
format policy, acceleration, or support matrix generation.

The goal is simple: make operation ownership visible in the source tree. Each
operation family should live in its own file or small folder, with shared row
kernels kept private to that family unless multiple operations actually reuse
them.

## Rules

- [x] Keep public APIs stable while splitting files.
- [x] Do not change algorithms during file moves.
- [x] Operation structs remain the public operation identity.
- [x] `apply` methods may keep small local routing logic.
- [x] Shared helpers stay local until reuse across files is real.
- [x] Avoid a global routing layer or global operation registry.
- [x] Avoid code-driven support metadata until operation boundaries are clean.
- [x] Run crate tests after each crate-level split.

## Target Shape

```text
crates/<crate>/src/
  lib.rs
  types.rs
  validation.rs
  <operation>.rs
  <operation_group>/
    mod.rs
    operation_a.rs
    operation_b.rs
    kernels.rs
```

Use a folder when a family has several closely related operations, shared row
kernels, or shared scratch handling. Use a single file when the operation is
small and self-contained.

## Mask Crate

- [x] Split `threshold.rs` into:
  - [x] `threshold/mod.rs`
  - [x] `threshold/fixed.rs` for `ThresholdLuma`
  - [x] `threshold/adaptive.rs` for adaptive mean/Gaussian, Sauvola, Niblack
  - [x] `threshold/hysteresis.rs`
  - [x] `threshold/global.rs` for Otsu/Triangle histogram thresholding
  - [x] `threshold/output.rs` for output allocation helpers
- [x] Split `ops.rs` into:
  - [x] `ops/mod.rs`
  - [x] `ops/basic.rs` for invert, copy, fill, sparse apply
  - [x] `ops/combine.rs`
  - [x] `ops/grayscale_arithmetic.rs`
  - [x] `ops/morphology.rs`
  - [x] `ops/hit_or_miss.rs`
  - [x] `ops/reconstruction.rs`
  - [x] `ops/kernels.rs`
- [x] Move `filters.rs` into `filters/mod.rs` as the first folder-level split.
- [x] Split `filters/mod.rs` into:
  - [x] `filters/downscale.rs`
  - [x] `filters/majority.rs`
  - [x] `filters/hole_fill.rs`
  - [x] `filters/border_clear.rs`
  - [x] `filters/flood_fill.rs`
  - [x] `filters/distance_transform.rs`
  - [x] `filters/cleanup.rs`
  - [x] `filters/watershed.rs`
  - [x] `filters/skeletonize.rs`
  - [x] `filters/gradient_gate.rs`
  - [x] `filters/kernels.rs`
- [x] Keep `components.rs` as its own operation file for now.

## Filter Crate

- [x] Split `blur.rs` into:
  - [x] `blur/mod.rs`
  - [x] `blur/box_blur.rs`
  - [x] `blur/gaussian.rs`
  - [x] `blur/median.rs`
  - [x] `blur/bilateral.rs`
  - [x] `blur/local.rs`
  - [x] `blur/speckle.rs`
  - [x] `blur/kernels.rs` for shared row/window helpers
- [x] Split `edges.rs` into:
  - [x] `edges/mod.rs`
  - [x] `edges/sobel.rs`
  - [x] `edges/edge_luma.rs`
  - [x] `edges/gradient_output.rs`
  - [x] `edges/dog.rs`
  - [x] `edges/log.rs`
  - [x] `edges/non_max.rs`
  - [x] `edges/kernels.rs`
- [x] Keep existing standalone files:
  - [x] `convolution.rs`
  - [x] `clahe.rs`
  - [x] `pyramid.rs`
- [x] Split `adjustments.rs` into:
  - [x] `adjustments/mod.rs`
  - [x] `adjustments/gamma.rs`
  - [x] `adjustments/equalize.rs`
  - [x] `adjustments/lut.rs`
  - [x] `adjustments/contrast.rs`
  - [x] `adjustments/normalize.rs`
  - [x] `adjustments/unsharp.rs`
  - [x] `adjustments/high_boost.rs`
  - [x] `adjustments/kernels.rs`

## Color Crate

- [x] Move `ops.rs` into `ops/mod.rs` as the first folder-level split.
- [x] Split `ops/mod.rs` into:
  - [x] `ops/mask.rs`
  - [x] `ops/adjust.rs`
  - [x] `ops/to_luma.rs`
  - [x] `ops/bayer.rs`
  - [x] `ops/channel_swap.rs`
  - [x] `ops/alpha.rs`
  - [x] `ops/colorspace.rs`
  - [x] `ops/histogram.rs`
  - [x] `ops/stats.rs`
  - [x] `ops/mask_applicator.rs`
  - [x] `ops/merge_masks.rs`
  - [x] `ops/policies.rs`
  - [x] `ops/kernels.rs`
- [x] Split `kernels.rs` after `ops.rs`:
  - [x] `kernels/color_math.rs`
  - [x] `kernels/packed_rows.rs`
  - [x] `kernels/mask_rows.rs`
  - [x] `kernels/stats_rows.rs`

## Motion Crate

- [x] Split `difference.rs` into:
  - [x] `difference/mod.rs`
  - [x] `difference/frame_difference.rs`
  - [x] `difference/absolute.rs`
  - [x] `difference/threshold.rs`
  - [x] `difference/trail.rs`
  - [x] `difference/heatmap.rs`
  - [x] `difference/kernels.rs`
- [x] Keep already clear operation files:
  - [x] `highlight.rs`
  - [x] `scene.rs`
  - [x] `flow.rs`
  - [x] `summary.rs`
- [x] Split `background.rs` into:
  - [x] `background/mod.rs`
  - [x] `background/running_average.rs`
  - [x] `background/running_variance.rs`
  - [x] `background/policies.rs`
  - [x] `background/kernels.rs`

## Geometry Crate

- [x] Keep already clear files:
  - [x] `resize.rs`
  - [x] `warp.rs`
  - [x] `pixel.rs`
- [x] Split `transform.rs` into:
  - [x] `transform/mod.rs`
  - [x] `transform/rotate.rs`
  - [x] `transform/flip.rs`
  - [x] `transform/crop.rs`
- [x] Split `types.rs` into:
  - [x] `types/mod.rs`
  - [x] `types/primitives.rs`
  - [x] `types/transforms.rs`
  - [x] `types/roi.rs`
  - [x] `types/policies.rs`
  - [x] `types/remap.rs`
  - [x] `types/args.rs`

## Contour Crate

- [x] Keep `finder.rs` as its own operation file.
- [x] Move `analysis.rs` into `analysis/mod.rs` as the first folder-level split.
- [x] Split `analysis/mod.rs` into:
  - [x] `analysis/measure.rs`
  - [x] `analysis/filter.rs`
  - [x] `analysis/rank.rs`
  - [x] `analysis/simplify.rs`
  - [x] `analysis/geometry.rs`
  - [x] `analysis/hierarchy.rs`
  - [x] `analysis/shape_match.rs`
  - [x] `analysis/policies.rs`
  - [x] `analysis/kernels.rs`

## Validation

- [x] After each crate split, run that crate's tests.
- [x] After each batch, run:

```bash
cargo fmt --all --check
cargo test -p eidos-mask -p eidos-filter -p eidos-color -p eidos-motion -p eidos-geometry -p eidos-contour
```

## Deferred Until After Split

- [x] Revisit operation routing conventions.
- [x] Revisit support matrix source of truth.
- [x] Revisit metrics shape.
- [x] Revisit acceleration hooks.
- [x] Revisit whether kernel tables are still useful.

These deferred items were reviewed as out of scope for this mechanical layout
pass. They should stay in the routing, support matrix, metrics, and acceleration
task docs rather than drive more source movement here.
