# eidos-motion Task List

Motion crate. This crate owns raster motion primitives: frame differencing, motion masks, background models, optical-flow primitives, and motion visualizations. Long-lived object identity/tracking belongs in `eidos-temporal`, `eidos-detectors`, or a future tracking crate.

## Identity

- [x] Own low-level frame difference and motion mask generation.
- [x] Own direct highlight application from motion masks.
- [x] Add background subtraction and optical-flow primitives.
- [x] Keep full object tracking pipelines out of this crate.

## CV Method Ownership

- [x] Frame difference
  - [x] Previous/current frame to `MotionMask`
  - [x] Formats: R8/GREY
  - [x] Formats: RGB/BGR/RGBA/BGRA through luma access
  - [x] Formats: NV12/YUYV through luma access
  - [x] Absolute difference output frame
  - [x] Thresholded difference with hysteresis
  - [x] ROI difference
  - [x] Benchmark/regression coverage
- [x] Motion visualization
  - [x] Highlight packed-color frames from `MotionMask`
  - [x] Heatmap output
  - [x] Trail/fade visualization
  - [x] Blend mode parity with `eidos-draw`
  - [x] Benchmark/regression coverage
- [x] Background subtraction
  - [x] Running average
    - [x] Stateful luma background model
    - [x] Thresholded foreground mask output
    - [x] Model adaptation rate
    - [x] Reset control
    - [x] R8/GREY, packed color, NV12, and YUYV luma access
  - [x] Running variance
    - [x] Stateful luma mean and variance model
    - [x] Absolute threshold and sigma-gated foreground mask output
    - [x] Mean and variance adaptation rates
    - [x] Initial variance control
    - [x] Reset control
    - [x] R8/GREY, packed color, NV12, and YUYV luma access
  - [ ] Median background decision
  - [ ] MOG-style model decision
  - [x] Frame-to-background confidence map
  - [x] Shadow/low-confidence policy
  - [x] Model reset/update controls
  - [x] Benchmark/regression coverage
- [x] Optical flow
  - [x] Sparse Lucas-Kanade plan
    - [x] Subpixel point and flow vector structs
    - [x] Track status enum
    - [x] Window/pyramid/iteration config
    - [x] Ordered implementation steps
    - [x] Input and point validation contract
  - [ ] Sparse Lucas-Kanade tracker
  - [x] Dense block matching first cut
  - [x] Pyramidal flow composition with `eidos-filter`/`eidos-geometry`
  - [x] Flow vector output structs
  - [x] Flow magnitude/orientation frame output
  - [x] Benchmark/regression coverage
- [x] Motion regions
  - [x] Motion mask cleanup recipe via `eidos-mask`
  - [x] Component extraction handoff
  - [x] Region merge helper
  - [x] Region lifecycle helper
  - [ ] Region velocity estimate
  - [ ] Detector handoff structs
  - [x] Benchmark/regression coverage
- [x] Scene/shot change primitives
  - [x] Global frame difference score
    - [x] Mean absolute luma delta
    - [x] Normalized score
    - [x] Thresholded changed-pixel fraction
    - [x] Max luma delta
    - [x] R8/GREY, packed color, NV12, and YUYV luma access
  - [ ] Histogram difference score via `eidos-color`
  - [x] Motion energy summary
    - [x] Active pixel count
    - [x] Normalized active fraction
    - [x] Normalized mean energy
    - [x] Weighted centroid
    - [x] Active bounds
  - [x] Benchmark/regression coverage

## Format Targets

- [x] R8/GREY
- [x] RGB/BGR/RGBA/BGRA through luma access
- [x] NV12/YUYV through luma access
- [ ] High-bit-depth luma
- [x] Flow vector storage format decision
