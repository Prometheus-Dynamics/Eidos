# eidos-draw Task List

Draw crate. This crate owns visual annotation, overlays, raster primitives, debug visualization, and structured render adapters over writable packed-color frames. It should not own CV detection or measurement logic.

## Identity

- [x] Own primitive drawing over packed-color frames.
- [x] Own mask/contour/detection overlay adapters.
- [x] Add text/HUD and richer debug visualization.
- [ ] Keep mask generation, contour extraction, and detector logic out of draw.

## CV/Visualization Method Ownership

- [x] Raster primitives
  - [x] Point
  - [x] Line
  - [x] Rect
  - [x] Circle
  - [x] Ellipse
  - [x] Crosshair
  - [x] Point batches
  - [x] Polygon/polyline
    - [x] Open polyline
    - [x] Closed polyline
    - [x] Polygon outline
    - [x] Filled polygon
    - [x] Clipped edge behavior
  - [x] Rotated rectangle/quad
    - [x] Geometry `Quad` primitive
    - [x] Geometry `RotatedRect` primitive
    - [x] Outline mode
    - [x] Filled mode through polygon rasterizer
  - [x] Arrow/vector
    - [x] Arrow primitive
    - [x] Vector delta primitive
    - [x] Arrowhead rasterization
    - [x] Clipped drawing through line rasterizer
  - [ ] Anti-aliased line/circle decision
  - [ ] Benchmark/regression coverage
- [x] Blend and pixel write
  - [x] Replace
  - [x] Source-over
  - [x] Formats: RGB/BGR/RGBA/BGRA
  - [ ] Alpha premultiply policy
  - [ ] Saturating/additive blend
  - [ ] Benchmark/regression coverage
- [x] Structured overlays
  - [x] Mask overlay
  - [x] Contour overlay
  - [x] Detection overlay
  - [x] Frame overlay
  - [x] Component/label overlay
    - [x] Consume `eidos-mask` connected components
    - [x] Draw component bounds
    - [x] Generate structured component labels
    - [x] Optional component area labels
  - [ ] Keypoint/track overlay
  - [x] Pose axes overlay
    - [x] Consume `eidos-calibration` camera calibration
    - [x] Consume `eidos-calibration` device pose
    - [x] Project local XYZ axes into image space
    - [x] Draw axes through arrow primitives
  - [ ] Camera/frustum overlay
  - [x] Flow vector overlay
    - [x] Consume `eidos-motion` sparse flow observations
    - [x] Draw tracked flow vectors
    - [x] Optional rejected observation visualization
    - [x] Scale vector deltas for debug display
  - [ ] Benchmark/regression coverage
- [x] Text/HUD
  - [x] Bitmap font strategy
  - [x] Numeric labels
  - [x] Debug counters
  - [x] Anchor/layout policy
  - [ ] Benchmark/regression coverage
- [x] Heatmap/debug visualization
  - [x] Scalar map colorize
  - [x] Edge/magnitude visualization
  - [x] Label map pseudo-color
  - [x] Optical-flow hue/magnitude visualization
  - [x] Candidate score heatmap
  - [x] Rejection/candidate visualization helpers
  - [ ] Benchmark/regression coverage

## Format Targets

- [x] RGB/BGR/RGBA/BGRA output
- [ ] R8/GREY drawing decision
- [x] HeatMapFrame colorize path
- [ ] No hidden conversion for non-packed formats
