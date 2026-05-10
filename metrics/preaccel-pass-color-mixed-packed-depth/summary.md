# Mixed Packed Color Depth Pass

- Change: allow packed color conversions to run when source and destination byte depth differ, using the existing row kernels instead of rejecting before dispatch.
- Coverage: added RG24<->RGBA and BGR3<->BGRA benchmark rows for RGB/HSV, RGB/YCbCr, and RGB/Lab conversions.
- Memory: all focused color conversion rows report 0 B scratch, 0 B temp alloc, and 0 B output alloc.
- OpenCV reference: system OpenCV 4.11.0, single-thread, refreshed in `opencv.md`.

| Operation | Same-depth Eidos | Mixed-depth Eidos | OpenCV optimized |
| --- | ---: | ---: | ---: |
| rgb_to_hsv | 7.03-7.37 ms | 10.60-11.51 ms | n/a |
| hsv_to_rgb | 5.30-5.81 ms | 9.84-10.47 ms | n/a |
| rgb_to_ycbcr | 2.50-5.44 ms | 6.48-7.47 ms | n/a |
| ycbcr_to_rgb | 4.71-4.91 ms | 7.30-7.98 ms | n/a |
| rgb_to_lab | 28.07-29.41 ms | 31.95-33.99 ms | 7.805 ms |
| lab_to_rgb | 18.63-19.24 ms | 23.07-23.47 ms | 8.280 ms |

The mixed-depth rows are slower because they currently use the generic reorder/depth-change row path, but they avoid an external conversion/materialization step and keep allocation at zero.
