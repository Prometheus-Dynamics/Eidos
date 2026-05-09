# eidos-color Task List

Color crate. This crate owns color-space transforms, channel transforms, color masks, color statistics, and color/luma conversion when conversion is the operation. Raw packed pixel access stays in `eidos-frame`; thresholding and binary mask logic stay in `eidos-mask`.

## Identity

- [x] Own color interpretation above frame layout primitives.
- [x] Own color range masks and color adjustment.
- [x] Own color-to-luma conversion as an explicit operation.
- [x] Add complete color-space conversion coverage for common CV workflows.
- [x] Keep detector-specific color heuristics in detector crates.

## CV Method Ownership

- [x] Color masking
  - [x] RGB range mask
  - [x] HSV range mask
  - [x] Multiple range sets
  - [x] Formats: RGB/BGR/RGBA/BGRA
  - [x] Formats: NV12/YUYV color-aware path
  - [ ] Formats: Bayer/high-bit-depth
  - [x] ROI/masked color masking
  - [ ] Benchmark/regression coverage
- [x] Color adjustment
  - [x] Brightness/contrast
  - [x] Saturation/hue
  - [x] Formats: RGB/BGR/RGBA/BGRA
  - [ ] Gamma as color adjustment or filter boundary decision
  - [ ] White balance/gain/offset
  - [ ] Alpha preserve/premultiply policy
  - [ ] LUT-backed hot path
  - [ ] Benchmark/regression coverage
- [x] Color to luma
  - [x] RGB/BGR/RGBA/BGRA weighted luma
  - [x] Configurable luma coefficients
  - [ ] High-bit-depth luma conversion
  - [ ] Direct luma extraction policy for NV12/YUYV as explicit copy
  - [x] ROI conversion
  - [ ] Benchmark/regression coverage
- [x] Color-space conversion
  - [x] RGB/BGR channel swap
    - [x] Same-byte-depth packed channel reorder
    - [x] Row-padding preserve coverage
  - [x] RGB/BGR/RGBA/BGRA to HSV
    - [x] Packed byte HSV encoding
    - [x] Alpha preserve coverage
  - [x] HSV to RGB/BGR/RGBA/BGRA
    - [x] Packed byte HSV decoding
    - [x] Alpha preserve coverage
  - [x] RGB/BGR to YUV family
    - [x] First-cut BT.601 full-range YCbCr byte encoding
  - [x] YUV family to RGB/BGR
    - [x] First-cut BT.601 full-range YCbCr byte decoding
  - [x] RGB/BGR to YCbCr
    - [x] RGB/BGR/RGBA/BGRA packed-frame support
    - [x] Alpha preserve coverage
  - [x] YCbCr to RGB/BGR
    - [x] RGB/BGR/RGBA/BGRA packed-frame support
  - [x] RGB/BGR to Lab decision
  - [x] Lab to RGB/BGR decision
  - [x] RGB to grayscale variants
  - [x] Alpha premultiply/unpremultiply
  - [x] In-place conversions where byte layout allows
  - [ ] Benchmark/regression coverage
- [ ] Color statistics
  - [x] Per-channel histogram
    - [x] Logical RGB/RGBA channel counting independent of packed storage order
  - [x] Joint/channel-pair histogram
  - [x] Mean/stddev/min/max
    - [x] Logical RGB/RGBA stats independent of packed storage order
  - [x] Masked statistics
  - [ ] Dominant color / simple palette extraction
  - [ ] Histogram backprojection decision
  - [ ] Color normalization/white patch helper
  - [ ] Histogram equalization handoff boundary with `eidos-filter`
  - [ ] Reusable histogram scratch
  - [ ] Benchmark/regression coverage
- [x] Mask application helpers
  - [x] Apply mask/highlight packed color frames
  - [x] Merge mask compatibility helpers
  - [ ] Move pure binary mask merge to `eidos-mask` if still duplicated
  - [ ] Blend mode parity with `eidos-draw`
  - [ ] Benchmark/regression coverage

## Format Targets

- [x] RGB3/RG24, BGR3/BG24, RGBA, BGRA
- [x] NV12/YUYV for color-aware masking
- [ ] R8/GREY as luma-like color input where meaningful
- [x] Bayer/high-bit-depth conversion policies
- [x] Explicit alpha handling policy for every mutating operation
