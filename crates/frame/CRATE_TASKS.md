# eidos-frame Task List

Frame crate. This crate owns FrameLease validation, format classification, luma/color row access, ROI views, output policy helpers, and shared packed-pixel byte access. It is infrastructure for CV methods, not an algorithm owner.

## Identity

- [x] Own readable/writable frame validation.
- [x] Own first-class format classification and row access.
- [x] Own shared packed-pixel helper functions.
- [ ] Add plane-aware views for more formats without adding algorithm semantics.
- [ ] Keep CV kernels in operation crates.

## Support Surface

- [x] Format classification
  - [x] R8/GREY
  - [x] RGB/BGR/RGBA/BGRA
  - [x] NV12/YUYV
  - [x] Compressed/Bayer/high-bit-depth rejection classes
  - [x] High-bit-depth readable classes
    - [x] R16 luma as `HighBitDepthKind::Luma16`
    - [x] D32F depth as `HighBitDepthKind::DepthF32`
    - [x] RG48/BG48 color as 16-bit packed RGB/BGR classes
    - [x] Keep high-bit-depth out of first-cut 8-bit luma/color operations
  - [x] Bayer metadata/read policy
    - [x] Classify RGGB/BGGR/GBRG/GRBG by explicit mosaic pattern
    - [x] Expose raw Bayer row/sample reads without demosaic semantics
    - [x] Expose per-sample mosaic color metadata
    - [x] Keep Bayer out of first-cut 8-bit luma/color operations
  - [ ] Explicit color-space/chroma policy helpers
- [x] Validation
  - [x] Host-readable checks
  - [x] Writable/mutability checks
  - [x] Plane count/layout checks
  - [x] Same-dim/no-alias helpers
  - [ ] ROI/plane alignment checks for subsampled formats
  - [x] Better operation-context error labels
- [x] Luma access
  - [x] Native R8/GREY rows
  - [x] Packed color weighted luma
  - [x] NV12/YUYV luma rows
  - [ ] High-bit-depth luma policy
  - [ ] ROI luma rows for subsampled formats
  - [ ] Benchmark/regression coverage
- [x] Packed color access
  - [x] Packed color rows
  - [x] `Rgb8`/`Rgba8` read/write helpers
  - [x] `PixelValue` read/write helpers
  - [x] Packed luma and YUV-to-RGB helpers
  - [x] Mutable packed-color row views
  - [x] Packed color ROI row views
  - [x] Chroma sample access helpers for NV12/YUYV
  - [ ] Alpha policy helpers
  - [ ] Benchmark/regression coverage
- [x] ROI and output helpers
  - [x] Metadata ROI view
  - [x] Luma ROI rows
  - [x] Borrowed/allocated output helper
  - [x] Packed-color ROI rows
  - [ ] Multi-plane ROI views
  - [ ] Output pool policy helpers

## Not Owned Here

- [ ] No threshold/filter/color/draw/motion algorithms.
- [ ] No detector-specific format preferences.
- [ ] No hidden frame conversion or materialization.
