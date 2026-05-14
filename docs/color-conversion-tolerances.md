# Color Conversion Correctness And Tolerance Notes

These notes define the current scalar correctness boundary for color conversion work. Accelerated backends should match these outputs unless the public operation explicitly names a different algorithm or rounding policy.

## HSV

- Public full-frame `rgb_to_hsv` emits encoded HSV bytes through `rgb_to_encoded_hsv`.
- ROI `rgb_to_hsv` must match the same encoded path, not the older float HSV path.
- Current tests cover RGB/BGR/RGBA/BGRA alpha add/drop behavior and ROI-vs-full-frame parity.
- Expected accelerated tolerance: exact byte match.

## Lab

- Public full-frame `rgb_to_lab` emits encoded Lab bytes through the fixed-table D65 sRGB path.
- ROI `rgb_to_lab` must use the same fixed encoded tables as full-frame conversion.
- Encoded Lab is allowed to differ from the floating scalar Lab reference by at most `1` encoded byte per channel in the existing oracle tests.
- Lab round-trip through `RgbToLabFrame` then `LabToRgbFrame` is allowed to differ from the original RGB by at most `3` bytes per channel in the current frame-level tests.
- Expected accelerated tolerance for the encoded path: exact byte match against the current fixed-table scalar implementation.

## YCbCr

- RGB <-> YCbCr uses the BT.601 fixed-point integer path.
- Tests cover packed frame conversion, alpha preservation, round-trip behavior, and full-frame packed-layout oracles.
- Expected accelerated tolerance: exact byte match against the current fixed-point scalar implementation.

## Alpha Premultiply

- Premultiply uses rounded `(value * alpha + 127) / 255` style behavior through the frame-owned packed alpha helpers.
- Unpremultiply uses the current table-backed inverse policy and preserves alpha.
- Tests cover edge alpha values `0`, `1`, `127`, and `255` for RGBA and BGRA, including padding preservation.
- Expected accelerated tolerance: exact byte match.

## Bayer

- `bayer_demosaic_bilinear_3x3_to_rgb` is the standard 3x3 bilinear Bayer demosaic mode.
- Tests cover all four CFA patterns, RGB/BGR/RGBA/BGRA output layouts, repeated edge rows, odd sizes, and wide x86 chunk/tail rows against a full-frame oracle.
- Expected accelerated tolerance: exact byte match against the scalar bilinear oracle for this named algorithm.

## OpenCV Comparison Notes

- OpenCV comparison is useful for performance and broad sanity, but the local scalar/oracle output remains the binding correctness target unless an operation explicitly declares OpenCV-compatible rounding as its contract.
- Any future x86/neon/rayon backend must first pass local scalar parity over non-vector widths, odd strides, and representative fixture data before performance comparisons are used to justify keeping it.
