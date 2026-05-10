# Packed Threshold Direct Sum Pass

- Scope: `mask.threshold` fixed scalar threshold on packed RGB/BGR/RGBA/BGRA derived-luma paths.
- Algorithm: unchanged Rec.601 integer luma threshold. The hot path now compares `77R + 150G + 29B` directly against `level << 8`, which is equivalent to thresholding the existing `((sum) >> 8)` luma byte.
- Memory: unchanged zero scratch, zero temp allocation, zero output allocation.
- Benchmark: 1920x1080, 100 iterations, support-matrix release harness.

| Path | Baseline | Direct sum |
| --- | ---: | ---: |
| RG24 -> R8 | 1.57 ms | 1.50 ms |
| RGB3 -> R8 | 1.57 ms | 1.46 ms |
| BGR3 -> R8 | 1.56 ms | 1.55 ms |
| BG24 -> R8 | 1.59 ms | 1.60 ms |
| RGBA -> R8 | 1.64 ms | 1.48 ms |
| BGRA -> R8 | 1.59 ms | 1.50 ms |

OpenCV quick-compare remains about `0.054 ms` for native single-channel threshold; this pass narrows only the packed derived-luma overhead, not the native threshold path.
