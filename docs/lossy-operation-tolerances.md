# Lossy Operation Tolerances

This document extends `docs/color-conversion-tolerances.md` to interpolation and rounded filter paths. The scalar implementation or explicit oracle remains the correctness target. Accelerated backends must match these outputs exactly unless a public mode states a different rounding policy.

## Geometry And Sampling

| Operation family | Contract | Current tolerance |
| --- | --- | --- |
| Resize nearest | Source coordinate is integer floor mapping: `sx = dx * src_width / dst_width`, `sy = dy * src_height / dst_height`. | Exact byte match. |
| Resize linear | Endpoint-aligned bilinear interpolation using `f32`, then `round()` to `u8`. | Exact byte match against scalar/oracle. |
| Resize area | Integer-ratio area downscale. Output is `(sum + area / 2) / area`. | Exact byte match. |
| Remap nearest | Coordinate map uses rounded source coordinates with the configured border policy. Packed pixels must move as whole channel groups. | Exact byte match. |
| Remap linear | Bilinear interpolation uses scalar `f32` weights and rounded/clamped output. Constant border contributes the constant value to out-of-bounds samples. | Exact byte match. |
| Warp affine nearest | Destination-to-source affine map with nearest sampling and configured border policy. | Exact byte match. |
| Warp affine linear | Destination-to-source affine map with the same bilinear rounding contract as remap linear. | Exact byte match. |
| Sampling bilinear | `sample_luma_bilinear` and dense bilinear remap use the same rounded/clamped scalar result. | Exact byte match. |

## Filter And Adjustment Rounding

| Operation family | Contract | Current tolerance |
| --- | --- | --- |
| Box blur | Integer/truncated-edge local average as covered by the full-frame oracle. | Exact byte match. |
| Binomial Gaussian | Separable binomial kernels with integer sums and documented rounding for fixed kernels. | Exact byte match. |
| Bilateral radius-1 | Fixed spatial/range weights for the named mode; accumulator is rounded/clamped to `u8`. | Exact byte match. |
| Unsharp/high-boost | Gaussian blur plus scalar blend formula, rounded then clamped. | Exact byte match. |
| CLAHE | Tile-local histogram equalization table uses rounded/clamped table values. | Exact byte match against scalar path. |
| Gamma/contrast/equalize | LUT/table generation is the scalar contract. | Exact byte match. |

## Color

Color conversion tolerances are owned by `docs/color-conversion-tolerances.md`:

- HSV, YCbCr, premultiply/unpremultiply, and Bayer accelerated paths must exactly match scalar bytes.
- Encoded Lab may differ from exact floating Lab by the documented oracle tolerance, but accelerated Lab must exactly match the current fixed-table scalar path.

## Rule For New Backends

Before adding an x86/neon/rayon backend to any lossy path, add a scalar parity test with non-vector widths and border or tail cases. Performance comparison does not justify a backend that changes the named rounding, border, interpolation, or kernel policy.
