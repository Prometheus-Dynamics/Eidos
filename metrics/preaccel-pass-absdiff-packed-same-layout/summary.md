# Packed Absolute Difference Same-Layout Pass

- Change: add a same-layout packed-color fast path for absolute luma difference heat maps.
- Algorithm: unchanged absolute difference over Rec.601 integer luma.
- Scope: RGB/RGBA and BGR/BGRA source pairs with matching packed layout.
- Memory: all rows remain 0 B scratch, 0 B temp alloc, and 0 B output alloc.
- OpenCV reference from `metrics/opencv-quick-compare/opencv-now.md`: `absolute_difference` optimized single-thread is 0.060 ms.

| Path | Before | After |
| --- | ---: | ---: |
| RG24->R8 | 3.62 ms | 2.93 ms |
| RGB3->R8 | 3.66 ms | 2.94 ms |
| BGR3->R8 | 3.60 ms | 2.82 ms |
| BG24->R8 | 3.61 ms | 2.97 ms |
| RGBA->R8 | 3.67 ms | 3.04 ms |
| BGRA->R8 | 3.73 ms | 2.83 ms |

The gap is still large versus OpenCV, but this removes about 18-24% of the packed same-layout path cost without changing the operation or adding acceleration.
