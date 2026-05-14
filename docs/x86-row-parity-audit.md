# x86 Row Parity Audit

This audit tracks crate-local x86 row kernels that are not already owned by `eidos-frame` shared row helpers. The rule is that x86 code may change execution backend only; it must not change the named algorithm, rounding policy, border behavior, or tail handling.

## Shared Owner Coverage

`eidos-frame` owns the broad byte, packed-luma, blend, alpha, histogram, scan, prefix, and occupancy rows. Its tests cover short rows, odd widths, vector tails, padded destination tails, odd strides, packed layout pairs, and ROI/visible-row padding.

## Crate-Local Coverage

| Crate | x86 row family | Coverage |
| --- | --- | --- |
| `color` | Bayer bilinear demosaic rows | `bayer_bilinear_wide_rows_match_oracle_for_x86_chunked_paths` checks a 37-pixel odd width across RGGB/BGGR/GBRG/GRBG and RGB/BGR/RGBA/BGRA layouts against the scalar oracle. Packed YCbCr x86 rows are frame-owned, not color-local. |
| `filter` | Gaussian blur rows | `x86_horizontal_3tap_native_row_matches_scalar_tail_widths` and `x86_gaussian_3tap_vertical_row_matches_scalar_tail_widths` cover zero, short, odd, vector-tail, and post-vector widths. |
| `filter` | DoG rows | `x86_horizontal_radius1_radius2_rows_match_scalar_tail_widths`, `x86_horizontal_radius2_row_matches_scalar_tail_widths`, and `x86_dog_combine_row_matches_scalar_tail_widths` cover zero, short, odd, vector-tail, and post-vector widths. |
| `filter` | Gaussian unsharp/high-boost blend rows | `x86_blend_gaussian_linear_row_matches_scalar_tail_widths` checks both blend modes against the scalar row formula across zero, short, odd, vector-tail, and post-vector widths. |
| `geometry` | Bilinear warp/remap row fast paths | `x86_linear_half_luma_row_matches_scalar_tail_widths`, `x86_linear_fixed_luma_row_matches_scalar_tail_widths`, and `x86_linear_half_packed4_row_matches_scalar_tail_widths` cover vector prefixes and untouched tails for luma and packed4 rows. |
| `mask` | Adaptive threshold/local-stat/hysteresis rows | `threshold::baseline::x86::tests` covers column sums, local stats, Gaussian radius-3 vertical sums, adaptive mean prefixes, and hysteresis classify/finalize prefixes for short, odd, vector-tail, and strided rows where applicable. |
| `motion` | Running variance background row | `x86_running_variance_row_matches_scalar_tail_widths` checks vector prefixes against the scalar model update and verifies tails remain untouched. |

## Remaining Policy

- New crate-local x86 row kernels must add a scalar-oracle test in the same module before being treated as ready.
- If a crate uses an x86 helper through `eidos-frame`, the parity test belongs with the frame-owned helper, not in the consuming crate.
- Operation-level tests remain necessary when a row helper is only one stage of a larger algorithm.
