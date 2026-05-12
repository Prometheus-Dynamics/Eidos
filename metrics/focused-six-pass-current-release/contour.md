# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 10 | 11.87 ms | 5 | 174.68 | 118.71 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 10 | 12.37 ms | 5 | 167.65 | 123.69 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 10 | 9.34 ms | 4 | 222.12 | 93.36 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 10 | 9.84 ms | 4 | 210.80 | 98.37 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 10 | 6.33 ms | 3 | 327.65 | 63.29 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 10 | 6.70 ms | 3 | 309.48 | 67.00 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | R8 | R8 | Native | Native | 1920x1080 | 10 | 2.67 ms | 1 | 777.99 | 26.65 ms | 514.69 KiB | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | GREY | GREY | Native | Native | 1920x1080 | 10 | 2.61 ms | 1 | 793.18 | 26.14 ms | 514.69 KiB | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_contours | axis-aligned contour bounds and point count scan | R8 | R8 | Native | n/a | 1920x1080 | 10 | 462 ns | 0 | 4488311.69 | 4.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_contours | predicate filter over contour measurements | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.98 us | 0 | 1047801.92 | 19.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| select_largest_contour | single-pass largest contour selection | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.44 us | 0 | 851581.11 | 24.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rank_contours | sort contour indices by configured metric | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.85 us | 0 | 427811.02 | 48.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| analyze_contours | spatial moments, Hu moments, and shape metrics | R8 | R8 | Native | n/a | 1920x1080 | 10 | 910 ns | 0 | 2278681.32 | 9.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convex_hull | monotonic-chain convex hull | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.81 us | 0 | 543966.42 | 38.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convexity_defects | convex-hull edge farthest-point defects | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.72 us | 0 | 268705.46 | 77.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| enclosing_circle | Ritter-style minimum enclosing circle approximation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.30 us | 0 | 1598766.38 | 12.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| simplify_contours | Douglas-Peucker contour simplification | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.94 us | 0 | 526829.27 | 39.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_quads | Douglas-Peucker quad candidate extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.20 us | 0 | 399153.03 | 51.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| shape_matching | Hu-moment contour shape distance | R8 | R8 | Native | n/a | 1920x1080 | 10 | 12.00 us | 0 | 172771.20 | 120.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
