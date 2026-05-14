# Filter Median Compare Network

This note records the exact scalar median behavior used by `eidos-filter` for
3x3 clamp-border median-style filters. It is the parity target for scalar
rewrites and x86 backends.

## Scope

- Operations: `blur_median`, `filter_local` when `mode = Median`, and
  `denoise_speckles`.
- Window: 3x3 luma values, clamp border.
- Inputs: native luma rows directly, or packed/YUYV rows first converted into a
  three-row luma cache.
- Output: the fifth value after the fixed compare-swap network below.

## Network

The scalar `median9` implementation applies this ordered compare-swap sequence
and returns slot `4`:

| Step | Compare-Swap Slots |
| ---: | --- |
| 1 | `(1, 2)` |
| 2 | `(4, 5)` |
| 3 | `(7, 8)` |
| 4 | `(0, 1)` |
| 5 | `(3, 4)` |
| 6 | `(6, 7)` |
| 7 | `(1, 2)` |
| 8 | `(4, 5)` |
| 9 | `(7, 8)` |
| 10 | `(0, 3)` |
| 11 | `(5, 8)` |
| 12 | `(4, 7)` |
| 13 | `(3, 6)` |
| 14 | `(1, 4)` |
| 15 | `(2, 5)` |
| 16 | `(4, 7)` |
| 17 | `(4, 2)` |
| 18 | `(6, 4)` |
| 19 | `(4, 2)` |

`denoise_speckles` then compares the original center value against that median:
if `center.abs_diff(median) >= threshold`, it writes the median; otherwise it
writes the original center.

## Guardrails

- Border handling is not part of the network; callers must construct the 3x3
  window using the configured border policy before calling `median9`.
- Packed and YUYV inputs must match the frame-owned Rec.601 luma conversion
  policy before the network runs.
- Any accelerated backend must match the scalar result for odd widths, padded
  strides, duplicate values, already-sorted windows, reverse-sorted windows, and
  impulse windows.
