# Packed Alpha Depth Fast Path

- Change: add a scalar fast path for RGB<->RGBA and BGR<->BGRA packed conversions when the operation only needs to add or drop alpha while preserving byte order.
- Algorithm: the color transforms are unchanged: RGB/HSV cylindrical encoded, BT.601 fixed-point YCbCr, and CIE Lab D65 encoded sRGB.
- Memory: all rows remain 0 B scratch, 0 B temp alloc, and 0 B output alloc.
- OpenCV reference: system OpenCV 4.11.0, single-thread, refreshed in `opencv.md`.

| Operation | Mixed-depth before | Mixed-depth after | OpenCV optimized |
| --- | ---: | ---: | ---: |
| rgb_to_hsv | 10.60-11.51 ms | 7.30-7.58 ms | n/a |
| hsv_to_rgb | 9.84-10.47 ms | 5.21-5.56 ms | n/a |
| rgb_to_ycbcr | 6.48-7.47 ms | 2.14-5.70 ms | n/a |
| ycbcr_to_rgb | 7.30-7.98 ms | 4.65-4.84 ms | n/a |
| rgb_to_lab | 31.95-33.99 ms | 29.82-31.50 ms | 7.716 ms |
| lab_to_rgb | 23.07-23.47 ms | 19.01-19.47 ms | 8.364 ms |

The largest win is removing the generic offset/depth-change loop overhead for alpha-only format transitions. Lab remains compute-bound and still trails OpenCV, but the mixed-depth penalty is mostly gone.
