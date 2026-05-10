# Packed Scene Change Same-Layout Pass

- Change: add a same-layout packed-color fast path for `SceneChangeMode::SumOnly`.
- Algorithm: unchanged global absolute Rec.601 integer luma delta sum.
- Scope: RGB/RGBA and BGR/BGRA source pairs with matching packed layout.
- Memory: all rows remain 0 B scratch, 0 B temp alloc, and 0 B output alloc.
- OpenCV reference from `metrics/opencv-quick-compare/opencv-now.md`: `scene_change` optimized single-thread is 0.111 ms.

| Path | Before | After |
| --- | ---: | ---: |
| RG24->R8 | 3.19 ms | 2.86 ms |
| RGB3->R8 | 3.20 ms | 2.84 ms |
| BGR3->R8 | 3.19 ms | 2.80 ms |
| BG24->R8 | 3.19 ms | 2.81 ms |
| RGBA->R8 | 3.20 ms | 2.84 ms |
| BGRA->R8 | 3.23 ms | 2.78 ms |

The packed-path gap remains dominated by scalar luma derivation plus summation, but this removes about 10-14% from the matching-layout video-color cases without changing the operation.
