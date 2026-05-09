# OpenCV vs Eidos Quick Comparison

- Size: 1920x1080
- OpenCV: 4.11.0 from system `pkg-config`, single-thread, optimized enabled
- Eidos: `cargo run --release -p eidos-benches`, 20 iterations
- OpenCV 4.13.0 path provided is source-only in this workspace; no built 4.13 libraries were found.

| Crate | Operation | Eidos | OpenCV | Eidos / OpenCV |
| --- | --- | ---: | ---: | ---: |
| mask | threshold | 0.101 ms | 0.041 ms | 2.5x slower |
| mask | threshold_adaptive_mean | 35.39 ms | 1.973 ms | 17.9x slower |
| mask | threshold_adaptive_gaussian | 98.26 ms | 2.321 ms | 42.3x slower |
| filter | blur_gaussian | 12.77 ms | 0.467 ms | 27.3x slower |
| filter | blur_median | 29.52 ms | 0.574 ms | 51.4x slower |
| filter | filter_bilateral | 58.92 ms | 3.772 ms | 15.6x slower |
| filter | difference_of_gaussians | 346.44 ms | 1.357 ms | 255.3x slower |
| filter | unsharp_mask | 10.82 ms | 0.842 ms | 12.9x slower |
| filter | high_boost_sharpen | 10.39 ms | 0.861 ms | 12.1x slower |
| motion | absolute_difference | 0.086 ms | 0.062 ms | 1.4x slower |
| motion | scene_change | 2.65 ms | 0.112 ms | 23.7x slower |
| geometry | remap | 3.47 ms | 2.362 ms | 1.5x slower |
| geometry | warp | 0.068 ms | 2.142 ms | 31.6x faster |
| color | rgb_to_lab | 55.21 ms | 7.867 ms | 7.0x slower |
| color | lab_to_rgb | 56.59 ms | 8.542 ms | 6.6x slower |
| color | bayer_demosaic_to_rgb | 21.10 ms | 0.682 ms | 30.9x slower |
| contour | connected_component_boundaries | 70.38 ms | 0.557 ms | 126.4x slower |

## Takeaways

OpenCV is already far ahead on almost every broad image primitive even with threads pinned to one. The closest Eidos paths are `absolute_difference`, `remap`, and the identity `warp` fast path. The worst gaps are `difference_of_gaussians`, contour boundary extraction, adaptive Gaussian threshold, median blur, Bayer demosaic, and Gaussian blur.

The major pre-acceleration priorities are still algorithmic and memory-path work before NEON/SIMD/Rayon: reuse separable row buffers for Gaussian-family composites, remove generic per-pixel sampling from hot loops, avoid temporary whole-frame buffers where a row/ring buffer is sufficient, and replace contour flood-fill boundary extraction with a real border-following path for the named contour algorithm.
