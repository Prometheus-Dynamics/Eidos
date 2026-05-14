# Shared Byte Math Row Audit

`eidos-frame` owns the byte math rows used by mask, motion, draw, color, and
metrics-style operations. The scalar implementation remains the correctness
source, with x86 rows only handling contiguous SIMD-width prefixes and falling
back to the scalar tail in the same public helper.

| Primitive | Scalar owner | x86 owner | Tail behavior |
| --- | --- | --- | --- |
| `abs_diff_u8_row` | `eidos-frame::pixels` | SSE2 prefix in `pixels::x86` | Scalar tail |
| `saturating_add_u8_row` | `eidos-frame::pixels` | SSE2 prefix in `pixels::x86` | Scalar tail |
| `saturating_sub_u8_row` | `eidos-frame::pixels` | SSE2 prefix in `pixels::x86` | Scalar tail |
| `min_u8_row` | `eidos-frame::pixels` | SSE2 prefix in `pixels::x86` | Scalar tail |
| `max_u8_row` | `eidos-frame::pixels` | SSE2 prefix in `pixels::x86` | Scalar tail |
| `clamp_u8_row` | `eidos-frame::pixels` | SSE2 prefix in `pixels::x86` | Scalar tail |
| `threshold_luma_native_row` | `eidos-frame::pixels` | SSE2/AVX2 in `pixels::x86` | x86 helper handles tail |
| `threshold_luma_strided_row` | `eidos-frame::pixels` | SSE2/AVX2 for stride-2 in `pixels::x86` | x86 helper handles tail |
| `range_mask_u8_row` | `eidos-frame::pixels` | SSE2 prefix in `pixels::x86` | Scalar tail |
| `equal_mask_u8_row` | `eidos-frame::pixels` | SSE2 prefix in `pixels::x86` | Scalar tail |
| `greater_than_mask_u8_row` | `eidos-frame::pixels` | SSE2 prefix in `pixels::x86` | Scalar tail |
| `combine_binary_mask_row` | `eidos-frame::pixels` | SSE2 in `pixels::x86` | x86 helper handles tail |

The public helpers keep validation, width clipping, and tail preservation in one
place. Crates should call these helpers instead of adding crate-local byte math
loops unless the operation has a documented algorithm-specific reason.
