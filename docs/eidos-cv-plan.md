# Eidos CV Plan

Eidos is the raw computer-vision library split out from HeliOS/lib-cv. It should own the frame-level algorithms, data structures, and performance work directly. It should not expose Daedalus nodes in this repo. Graph/plugin integration can live in a separate adapter repo or crate after the raw APIs are stable.

## Core Direction

Eidos should be a `FrameLease`-first CV library.

The public processing APIs should accept Styx `FrameLease` values or borrowed `FrameLease` references, inspect frame metadata, and dispatch to the fastest supported implementation for the current format and backing. Algorithms should adapt to the frame's actual encoding when practical and return clear errors when the frame is compressed, non-readable, read-only, or encoded in an unsupported layout.

Raster outputs should also be `FrameLease`-backed. A mask, luma output, edge map, heat map, motion map, or debug overlay is still frame-shaped pixel data and should retain FrameLease residency, stride, mutability, and format metadata so it can chain into later operations without conversion overhead. Typed outputs can exist as zero-cost wrappers around `FrameLease` when they add semantic clarity, but the backing should remain the same frame contract.

Do not use `image`, `imageproc`, `DynamicImage`, `GrayImage`, `RgbImage`, `RgbaImage`, or `ImageBuffer` as core dependencies. We can reconsider narrow optional compatibility later, but the migration target is to prove how much of the stack we can own directly.

## Design Rules

- Keep raw CV separate from graph runtimes.
- Prefer zero-copy reads from `FrameLease::planes()` whenever the backing is host-readable.
- Preserve native encoding where possible instead of eagerly converting to RGBA or gray.
- Treat stride, plane count, color space, mutability, and residency as first-class inputs to every algorithm.
- Avoid conversion-only APIs as the main model. If an algorithm can run on the existing encoding, run there.
- Keep raster intermediates in `FrameLease`-compatible storage so masks can feed draw, motion, ArUco, and graph adapters without materializing another image type.
- Return explicit unsupported-format errors for compressed or incompatible frames.
- Keep allocations visible and intentional. Scratch buffers should be reusable.
- Favor small, composable kernels over large opaque pipelines.
- Benchmark hot paths before choosing general abstractions.

## Project Makeup

The project should be built around Styx, not around generic image buffers. `styx::core::buffer::FrameLease` is the core frame contract and `styx::core::format::FourCc` is the core format dispatch key. The crate layout should come from the old lib-cv function inventory, not from arbitrary broad buckets.

Current workspace baseline:

- `eidos-core`
  - Directly depends on `styx`.
  - Owns error types, scalar geometry, points, pixels, boxes, contours as data, detection structs, config structs, and stable public result types.
  - Re-exports the Styx frame/format types Eidos treats as public API: `FrameLease`, `FrameLeaseDescriptor`, `FrameLayoutInfo`, `FramePlaneShape`, `FourCc`, `MediaFormat`, `ColorSpace`, `FrameResidency`, `FrameMutability`, visible row views, and frame validation/allocation types.
- `eidos`
  - Facade crate for users.
  - Re-exports stable `eidos-core` APIs and selected raw CV APIs from subcrates.
  - Should stay thin; no graph runtime concerns.

Target crate layout by responsibility:

- `eidos-frame`
  - Eidos semantic access over Styx frame primitives: format dispatch classes, luma access, packed pixel readers, planar Y/UV readers, destination compatibility, output policy, and ROI frame descriptors.
  - Styx owns mechanical frame layout facts: `FourCc::layout_info`, plane shapes, visible rows, tight-packing checks, visible payload bytes, host allocation, stride/plane alignment, and shared-backing overlap validation.
  - Home for former `luma.rs`, DynamicImage conversion helpers, and all "what does this frame mean to a CV algorithm?" logic.
- `eidos-scratch`
  - Internal reusable scratch buffers, frame-local arenas, high-water diagnostics, per-thread scratch pools.
  - Home for old runtime scratch patterns without tying them to any graph executor.
  - Scratch should be hidden behind operation structs for normal users, not forced into every common function signature.
- `eidos-macros`
  - Proc macros for low-boilerplate operation structs and format dispatch tables.
  - Should generate repetitive, auditable glue only: operation builders, config defaults, lifecycle metadata, trace labels, and format support declarations.
  - Must not hide algorithm kernels or generate complex unsafe pixel loops.
- `eidos-mask`
  - Binary and gray-mask algorithms: threshold, adaptive threshold, Otsu, invert, morphology, skeleton, components, mask merge/apply where the output is a mask.
  - Owns mask semantics over `FrameLease`-backed storage. A `MaskFrame` type should be a transparent typed wrapper, not a separate image buffer.
- `eidos-filter`
  - Frame filters and enhancement: blur, Gaussian/box filters, convolution, Sobel, Laplacian, Canny prep, CLAHE, equalize, gamma, guided filter.
  - Edge/luma outputs should be `FrameLease`-backed typed wrappers when useful, not bespoke buffers.
- `eidos-geometry`
  - Frame geometry operations: resize, downscale, crop, ROI, rotate90, skew, undistort, ROI offsets, pixel get/set.
- `eidos-color`
  - Color transforms and color-space-ish algorithms: RGB/BGR/HSV range masks, brightness, contrast, hue, saturation, grayscale/luma production where it is a color operation rather than a frame accessor.
- `eidos-contour`
  - Contour extraction, compact contours, largest contour, Douglas-Peucker, contour area/perimeter/bounding box/centroid, min-area rect, shape classification.
- `eidos-draw`
  - Primitive rasterization and overlays over writable `FrameLease` planes: points, lines, rectangles, circles, ellipses, text/HUD, contours, quads, detection overlays, frame overlay/composite.
- `eidos-aruco`
  - ArUco dictionaries, bit grids, decode stats, config structs, 2D detection stages, camera calibration, tag pose helpers, and projection helpers.
  - Keep this as one crate until implementation size or compile-time pressure proves a split is useful.
- `eidos-temporal`
  - Temporal smoothing/stabilization for detections and future frame-to-frame utilities.
- `eidos-motion`
  - Frame difference, motion masks, motion highlighting or mask-driven output generation.
- `eidos-io`
  - Optional debug/test IO only. This must not become an `image`/`imageproc` dependency loophole. Raw encoded debug output can be added later behind explicit features if needed.
- `eidos-benches`
  - Criterion or custom benchmark targets, synthetic frame fixtures, performance reports.
- `eidos-test-fixtures`
  - Synthetic `FrameLease` builders for padded stride, packed RGB/BGR/RGBA, NV12, YUYV, empty frames, unsupported compressed descriptors.

This is more crates than we should create on day one, but it is the correct ownership map. The initial extraction can start with `eidos-core`, `eidos-frame`, `eidos-mask`, and `eidos-contour`, then add crates as ported APIs need a stable home.

Data lifecycle labels:

- `[borrow]`: reads existing frame or FrameLease-backed raster bytes only. No output allocation and no mutation.
- `[metadata]`: returns descriptors, measurements, or views over existing data. No pixel copy.
- `[in-place preferred]`: should mutate the provided owned/mutable frame or mask when format, mutability, and aliasing allow it. Allocate only when the input cannot be mutated safely.
- `[dst required]`: source and destination must be separate, but the destination should be caller-provided/reused when possible.
- `[alloc convenience]`: convenience wrapper may allocate an output when no destination is supplied.
- `[scratch only]`: may use temporary scratch memory but should not allocate persistent image-sized output unless requested.
- `[copy required]`: inherently copies pixel regions or composites into another backing.
- `[stateful]`: updates caller-owned state. No hidden global state.

For `[in-place preferred]` APIs, mutability should be expressed through arguments, not alternate method names. The primary performance API should take `&mut FrameLease` or a mutable FrameLease-backed typed wrapper directly. Allocating convenience should be expressed through an output policy/argument when it exists, not by creating a separate execution verb.

In-place viability rules:

- Per-pixel independent transforms can usually mutate in place when the frame is writable, unaliased, and the output format/layout is identical. Examples: invert, gamma, brightness/contrast on packed RGB/BGR/RGBA, mask apply when it only changes existing pixels.
- Neighborhood kernels are usually `dst required` because writing an output pixel can corrupt source pixels needed by nearby output pixels. Examples: blur, convolution, Sobel, adaptive threshold, morphology. Some can use row-ring scratch or ping-pong masks internally, but the public contract should not promise true in-place unless the algorithm proves it.
- Geometry that changes dimensions, stride, plane layout, or pixel positions is usually `dst required`. Crop should be a metadata ROI/view when possible; materialized crop is a copy into a destination. Rotate90 can be in-place only for narrow square/same-layout cases and should not be the default contract.
- Format conversion is `dst required` when bytes-per-pixel, plane count, or chroma layout changes. Same-size packed channel operations may be in-place only when each pixel can be rewritten without needing a later unread value.
- Contour/detection result cleanup can mutate result vectors in place because those are owned data structures, not borrowed frame planes.

Output representation rules:

- Raster outputs are `FrameLease`-backed. This includes masks, luma frames, color masks, edge maps, threshold outputs, motion maps, heat maps, remap outputs, and debug/draw overlays.
- Typed raster outputs should be transparent semantic wrappers over `FrameLease`, for example `MaskFrame`, `LumaFrame`, `EdgeFrame`, or `MotionMask`. They exist to prevent wiring mistakes and carry format expectations, not to own a different buffer type.
- Conversions between typed raster wrappers and raw `FrameLease` must be zero-cost ownership/borrow conversions. If that is not possible with Styx today, improve `FrameLease`/metadata rather than adding a parallel image representation.
- Structured outputs stay structured. Contours, components, ArUco detections, quads, pose estimates, measurements, calibration data, and stats are not fake frames.
- Daedalus adapters can expose distinct graph types for `MaskFrame`, `EdgeFrame`, `ArucoDetections`, etc., while using `FrameLease` as the runtime carrier for all raster payloads.
- Frame metadata should be rich enough to distinguish semantic raster roles where needed: mask vs luma vs RGB/BGR/RGBA vs edge/magnitude. If Styx lacks a clean place for this, Eidos should propose extending `FrameLeaseDescriptor` or attaching lightweight semantic metadata.

Scratch model:

Most public APIs should be operation structs with owned reusable scratch. Regular users should be able to call a one-shot convenience function without seeing scratch, while high-throughput users should keep an operation instance alive and reuse it across frames.

The shape should be closer to:

```rust
let detections = ArucoDetector::new(config).apply(&frame)?;

let mut detector = ArucoDetector::new(config);
for frame in frames {
    let detections = detector.apply(&frame)?;
}

let mut threshold = ThresholdLuma::new(config);
threshold.apply(ThresholdArgs {
    src: &frame,
    dst: &mut mask,
})?;

let mut adjust = ColorAdjust::new(config);
adjust.apply(&mut frame)?;
```

Use configs for stable algorithm settings and plain arguments for per-call data. Avoid builder chains for ordinary calls. If an operation needs output policy, scratch policy, ROI, or optional intermediate products, put those in a typed args struct instead of adding another execution method.

Standard execution rule:

- `apply` is the only operation execution verb.
- Each operation has one primary per-call argument shape. Use a direct reference only when the operation truly has one obvious input; otherwise use a named args struct.
- Read-only algorithms take borrowed inputs, for example `apply(&FrameLease)` or `apply(MeasureArgs { input: &mask_frame })`.
- In-place algorithms take mutable inputs, for example `apply(&mut FrameLease)` or `apply(&mut MaskFrame)`.
- Destination-writing algorithms take source and destination args, for example `apply(ThresholdArgs { src: &frame, dst: &mut mask })`.
- Allocating convenience, when offered, should be an output policy inside args, for example `dst: Output::Alloc(mask_spec)`, not a separate `run` method.
- Avoid clever generic trait overloading unless it earns its keep in real call sites. Predictable typed args are better than magic.

Implementation pattern:

- `Operation::new(config)` owns reusable scratch and cached planning decisions.
- `Operation::apply(...)` inspects frame metadata and dispatches to the correct kernel.
- The argument type encodes lifecycle: borrowed input, mutable input, destination output, allocation policy, or stateful update.
- One-shot convenience functions may allocate temporary scratch internally, but they should still call the same `apply` path.
- Scratch can still be exposed through advanced APIs for embedding runtimes, but it should not be the default user experience.

Proposed raw function surface:

- `eidos-frame`
  - `[metadata] describe(frame) -> FrameDescription`
  - `[metadata] validate_readable(frame) -> ReadableFrame`
  - `[metadata] validate_writable(frame) -> WritableFrame`
  - `[borrow] luma_source(frame, policy) -> LumaSource`
  - `[borrow] packed_color_source(frame, policy) -> ColorSource`
  - `[metadata] roi(frame, rect) -> FrameRoi`
  - `[alloc convenience] allocate_like(frame, format, allocation) -> FrameLease`
  - `[copy required] copy_roi(src, dst, src_rect, dst_origin)`
  - These replace all DynamicImage/GrayImage conversion helpers. They do not convert by default; they expose format-aware access.
- `eidos-mask`
  - `[dst required] ThresholdLuma::apply(ThresholdArgs { src, dst })`
  - `[alloc convenience] ThresholdLuma::apply(ThresholdArgs { src, dst: Output::Alloc(spec) }) -> MaskFrame`
  - `[dst required] AdaptiveThreshold::apply(AdaptiveThresholdArgs { src, dst })`
  - `[alloc convenience] AdaptiveThreshold::apply(AdaptiveThresholdArgs { src, dst: Output::Alloc(spec) }) -> MaskFrame`
  - `[borrow] OtsuLevel::apply(&frame) -> u8`
  - `[in-place preferred] Morphology::apply(&mut mask)`
  - `[scratch only] ConnectedComponents::apply(&mask) -> Components`
  - `[in-place preferred] ComponentFilter::apply(&mut components_or_mask)`
  - `[in-place preferred] MaskCombine::apply(MaskCombineArgs { inputs, dst })`
  - `[borrow] mask_density(mask) -> MaskStats`
  - Sister nodes like erode/dilate/open/close/top-hat/black-hat/gradient become one `morphology` API with an enum op.
- `eidos-filter`
  - `[dst required] Blur::apply(FrameToFrameArgs { src, dst })`
  - `[dst required] ConvolveLuma::apply(FrameToFrameArgs { src, dst })`
  - `[dst required] EdgeLuma::apply(EdgeArgs { src, dst }) -> EdgeFrame when allocating`
  - `[dst required] ClaheLuma::apply(FrameToFrameArgs { src, dst })`
  - `[in-place preferred] EqualizeLuma::apply(&mut frame)`
  - `[in-place preferred] GammaLuma::apply(&mut frame)`
  - Emboss, sharpen, Laplacian, Sobel, and weighted blur become named configs over `convolve_luma` or `edge_luma`, not separate top-level APIs unless benchmarking proves they need special kernels.
- `eidos-geometry`
  - `[dst required] Resize::apply(FrameToFrameArgs { src, dst })`
  - `[dst required] Downscale::apply(FrameToFrameArgs { src, dst })`
  - `[dst required] Crop::apply(CropArgs { src, dst, rect })`
  - `[dst required] Rotate::apply(FrameToFrameArgs { src, dst })`
  - `[dst required] Remap::apply(RemapArgs { src, dst, map })`
  - `[dst required] Undistort::apply(UndistortArgs { src, dst, calibration })`
  - `[borrow] sample_pixel(frame, PointI) -> PixelSample`
  - `[in-place preferred] PixelWriter::apply(PixelWriteArgs { frame: &mut frame, point, value })`
  - ROI passthrough is not a standalone raw CV function; it is an accessor/descriptor operation in `eidos-frame`.
- `eidos-color`
  - `[dst required] Luma::apply(FrameToFrameArgs { src, dst })`
  - `[dst required] ColorMask::apply(ColorMaskArgs { src, dst })`
  - `[in-place preferred] ColorAdjust::apply(&mut frame)`
  - `[in-place preferred] MaskApply::apply(MaskApplyArgs { frame: &mut frame, mask })`
  - RGB range and HSV range are variants of `ColorMaskConfig`; brightness/contrast/hue/saturation are fields in `ColorAdjustConfig`.
- `eidos-contour`
  - `[borrow] ContourFinder::apply(&MaskFrame) -> Contours`
  - `[in-place preferred] ContourSimplifier::apply(&mut contours)`
  - `[in-place preferred] ContourFilter::apply(&mut contours)`
  - `[borrow] ContourMeasurer::apply(&contours) -> Vec<ContourMeasurement>`
  - `[borrow] largest_contour(contours, SelectionMetric) -> Option<Contour>`
  - `[borrow] contour_features(contour) -> ContourFeatures`
  - Area, perimeter, bounding box, centroid, min-area rect, and shape classification become returned measurements/features instead of many separate functions.
- `eidos-draw`
  - `[in-place preferred] PrimitiveDrawer::apply(DrawArgs { frame: &mut frame, primitives })`
  - `[in-place preferred] ContourDrawer::apply(ContourDrawArgs { frame: &mut frame, contours })`
  - `[in-place preferred] DetectionDrawer::apply(DetectionDrawArgs { frame: &mut frame, detections })`
  - `[copy required] FrameOverlay::apply(OverlayArgs { base, top, dst })`
  - Point/line/rect/circle/ellipse/text/crosshair are `DrawPrimitive` variants, not separate public functions.
- `eidos-motion`
  - `[dst required] FrameDifference::apply(FrameDifferenceArgs { prev, current, dst }) -> MaskFrame when allocating`
  - `[in-place preferred] MaskHighlighter::apply(MaskApplyArgs { frame: &mut frame, mask })`
  - Motion stays small unless we add real tracking later.
- `eidos-aruco`
  - `[metadata] dictionary(kind) -> ArucoDictionary`
  - `[borrow] decode_bit_grid(grid, dictionary) -> DecodeCandidate`
  - data types: `ArucoDetection2d`, `ArucoQuad`, `ArucoDecodeStats`, `ArucoDictionaryKind`.
  - `[borrow] QuadDecoder::apply(QuadDecodeArgs { frame: &frame, quads: &quads }) -> ArucoDetections`
  - `[in-place preferred] DetectionMerger::apply(&mut detections)`
- `eidos-detectors::aruco`
  - `[scratch only] ArucoDetector::apply(&frame) -> ArucoDetections`
  - `[dst required] ArucoMaskPrep::apply(ArucoMaskPrepArgs { src, dst })`
  - `[borrow] CandidateQuadFinder::apply(&MaskFrame) -> Vec<ArucoQuad>`
  - `[in-place preferred] DetectionFilter::apply(&mut detections)`
  - `[in-place preferred] DetectionOrderer::apply(&mut detections)`
  - The full detector is the normal API; stage APIs exist because they are useful for profiling, tuning, and reuse.
  - `[borrow] TagPoseEstimator::apply(PoseArgs { detections, calibration }) -> TagPoses`
  - `[borrow] project_tag_points(poses, CameraCalibration) -> ProjectedPoints`
  - Keep pose math separate from 2D detection so the detector can stay lean.
- `eidos-temporal`
  - `[stateful] DetectionSmoother::apply(&mut detections)`
  - `[stateful] DetectionStabilizer::apply(&mut detections)`
  - State is explicit. No hidden global graph-node state.

Functions to avoid carrying forward as-is:

- Separate public `erode`, `dilate`, `open`, `close`, `gradient`, `outline`, etc. Use `morphology`.
- Separate public `drawpoint`, `drawline`, `drawrect`, etc. Use `draw_primitives`.
- ROI passthrough functions. Use frame/ROI descriptors.
- `*_json` functions in algorithm crates. Use optional serde helpers.
- Graph gates/selectors in raw CV crates.
- Debug overlay functions mixed into detection. Detection returns data; drawing consumes data.
- Conversion-first helpers like `to_gray`, `to_rgba`, or `expect_cpu_frame` as public APIs.

Workspace dependency baseline:

```toml
[workspace.dependencies]
styx = { version = "2.0.0", git = "https://github.com/Prometheus-Dynamics/Styx.git", branch = "dev", default-features = false }
```

`eidos-core` should depend on `styx` directly because any serious API in Eidos starts from `FrameLease`.

## Public API Shape

The target style is direct and explicit:

```rust
let mut threshold = ThresholdLuma::new(config);
threshold.apply(ThresholdArgs {
    src: &frame,
    dst: &mut mask,
})?;

let mut detector = ArucoDetector::new(config);
let detections = detector.apply(&frame)?;

let mut adjust = ColorAdjust::new(config);
adjust.apply(&mut frame)?;
```

Exact names can change, but the important parts are:

- `FrameLease` is the frame contract.
- Borrowed inputs are used when an algorithm does not need to mutate or replace the frame.
- Mutable inputs and destinations are passed as `&mut` arguments when an algorithm changes bytes.
- Raster outputs are `FrameLease` or transparent typed wrappers over `FrameLease`, so graph adapters can chain them without conversion overhead.
- Structured outputs remain typed Rust data when they are not naturally raster data.
- Output allocation is explicit through args/config policy, not hidden behind a different method name.
- Scratch is owned by reusable operation structs by default; explicit scratch APIs are advanced/runtime-facing.

## Design Methodology

Build Eidos in layers. Each layer should have a clear ownership contract and benchmark story before the next layer depends on it.

1. Frame contract first.
   Use Styx `FrameLease` validation, layout metadata, visible rows, plane shapes, and allocation primitives before porting algorithms. Eidos-frame should adapt those mechanical facts into CV-specific access semantics rather than duplicate storage logic.

2. Lifecycle before code.
   Every operation must declare its lifecycle class: borrow, metadata, in-place, destination-required, allocation convenience, scratch-only, copy-required, or stateful. This declaration belongs in docs, tests, and eventually macro-generated metadata.

3. Destination reuse by default for output-producing kernels.
   If an operation cannot mutate source in-place, prefer args with `dst: &mut ...` over hidden allocation. Allocating output is convenience policy inside args, not a separate execution verb.

4. Operation structs own scratch.
   Heavy operations are structs that cache scratch, temporary buffers, and format-derived plans. Stateless free functions are allowed only for cheap metadata/math utilities.

5. Format dispatch is explicit.
   Do not funnel everything through a universal intermediate format. Each operation declares supported `FourCc`/layout inputs, derives dispatch from Styx layout metadata, and chooses a specialized path. Unsupported formats return typed errors.

6. Kernels are smaller than operations.
   Operations manage validation, scratch, dispatch, and lifecycle. Kernels do the tight loop over rows/planes. Kernels should be easy to benchmark in isolation.

7. Macros remove ceremony, not judgment.
   Use `eidos-macros` to define operation metadata, lifecycle labels, config defaults, and format support tables. Do not use macros to hide algorithm behavior, memory copies, or unsafe code.

8. Tests encode memory behavior.
   Each operation needs tests for supported formats, padded stride, read-only backing, destination reuse, in-place behavior where promised, and unsupported format errors.

9. Benchmarks gate abstraction.
   If a generic abstraction costs measurable performance in hot paths, specialize the kernel. The public API can stay generic while internals split by format or CPU feature.

10. Adapters come last.
   Daedalus, HeliOS, CLI, and debug adapters should call stable raw APIs. They should not create new algorithm behavior or alternate memory lifecycles.

Macro crate responsibilities:

- Derive or declare operation metadata:
  - name, config type, lifecycle, supported formats, output policy, scratch policy.
- Generate simple builder methods:
  - `new(config)`, config defaults, typed args helpers, and one `apply` entry point where applicable.
- Generate documentation/test metadata:
  - lifecycle tables, format support assertions, trace labels.
- Keep generated code inspectable:
  - no generated unsafe kernels, no generated complex dispatch that cannot be audited quickly.

## Frame Support Matrix

First-class formats:

- `R8` / `GREY`: direct gray processing.
- `RG24` / `RGB3`: packed RGB processing.
- `BGR3` / `BG24`: packed BGR processing without channel swapping unless required.
- `RGBA`: packed RGBA processing.
- `BGRA`: packed BGRA processing.
- `NV12`: direct luma-plane processing for gray algorithms; UV-aware color paths later.
- `YUYV`: direct packed luma extraction for gray algorithms.

Unsupported at first:

- compressed packets: `MJPG`, `JPEG`, `H264`, `H265`, `HEVC`.
- raw Bayer: `RGGB`, `BGGR`, `GBRG`, `GRBG`.
- high bit-depth and float formats: `R16`, `D32F`, `RG48`, `BG48`.
- GPU-only residency when no host-readable mapping is available.

Unsupported does not mean never. It means no silent copy/convert path in the core algorithm.

## Feature Inventory

The initial feature set should be smaller than lib-cv's node count. Eidos should expose fewer, stronger APIs that choose the correct low-level kernel internally.

First-cut features:

- Frame inspection and validation adapters over Styx `FrameLease` layout primitives.
- Borrowed luma access over `R8`, `GREY`, `NV12`, `YUYV`, `RG24`, `BGR3`, `RGBA`, and `BGRA`.
- Borrowed packed-color access over `RG24`, `BGR3`, `RGBA`, and `BGRA`.
- FrameLease-backed typed raster wrappers for masks, luma outputs, edge maps, and motion maps.
- Output frame allocation with explicit format/allocation policy using Styx host allocation, same-layout allocation, timestamp override allocation, and stride/plane alignment controls.
- Operation structs that cache scratch and metadata-derived plans across frames.
- Thresholding: fixed, Otsu, and adaptive mean.
- Mask morphology through one enum-driven operation.
- Connected components and component filtering.
- Contour extraction, simplification, filtering, and measurement.
- Resize, crop, rotate90, and undistort/remap as frame geometry operations.
- Blur/convolution/edge operations through config-driven filter APIs.
- Color masking and color adjustment through config-driven color APIs.
- ArUco full detection plus reusable stage APIs for mask prep, quads, decode, merge/filter/order.
- Drawing through batched primitives and data overlays.
- Motion through frame difference and mask highlighting.

Deferred features:

- Raw Bayer processing.
- High bit-depth image processing.
- GPU-only frame processing.
- Compressed packet decode.
- Text rendering beyond simple debug/HUD needs.
- Daedalus nodes and graph adapters.

## Implementation Phases

1. Establish core types.
   Define `EidosError`, geometry primitives, detection structs, config structs, and thin frame-format semantic helpers over Styx layout metadata.

2. Build the `FrameLease` access layer.
   Build luma/color/ROI adapters over Styx validation, visible rows, plane shapes, and allocation helpers. Add tests with synthetic `FrameLease` fixtures using varied stride and plane layouts.

3. Port gray/mask kernels first.
   Move threshold, Otsu, adaptive threshold, invert, morphology, components, and contour extraction away from `image`/`imageproc` types.

4. Port ArUco detection.
   Keep detection split into real stages: luma access, threshold, contours/quads, filtering, decode, refine/finalize.

5. Port color kernels.
   Implement packed RGB/BGR/RGBA paths, then add NV12/YUYV color-aware paths only where needed.

6. Port draw/debug utilities.
   Write directly into mutable packed formats. Error clearly on read-only or unsupported frames.

7. Add benchmark coverage.
   Benchmark old lib-cv behavior where possible, then benchmark Eidos kernels by format, stride, resolution, operation reuse, and scratch reuse.

8. Add integration adapters outside core.
   After raw APIs stabilize, build HeliOS/lib-cv or Daedalus adapters around Eidos. Eidos itself remains runtime-agnostic except for its explicit Styx `FrameLease` dependency.

## Migration Notes From lib-cv

Immediate source areas to mine:

- `modules/image`: threshold, morphology, resize, blur, luma, convolution, CLAHE, components.
- `modules/contour`: current Eidos coverage is flood-fill connected-component boundary extraction with background-component hole hierarchy; Suzuki-Abe border following would be a separate future operation.
- `modules/aruco`: dictionaries, candidates, decode, adaptive frame stages.
- `modules/color`: range masks, mask apply/merge, color transforms.
- `modules/draw`: primitive rasterization and overlays.
- `binary_image.rs`, `pixel.rs`, `point.rs`: core utility types that may become Eidos primitives.

Things not to carry forward directly:

- `DynamicImage`-centric signatures.
- `GrayImage` as the internal algorithm currency.
- Conversion nodes or conversion-first architecture.
- Hidden RGBA round trips.
- Daedalus node declarations.
- Daedalus type registry code.

## Definition Of Done For The First Cut

- Eidos builds without direct `image` or `imageproc` dependencies.
- Core gray/mask algorithms run directly on `FrameLease`.
- Tests cover padded stride and at least `R8`, `RG24`, `BGR3`, `RGBA`, `NV12`, and `YUYV`.
- Unsupported compressed formats return typed errors.
- ArUco detection has a raw function path independent of any graph runtime.
- Benchmarks show allocation counts and per-frame runtime for common camera resolutions.
