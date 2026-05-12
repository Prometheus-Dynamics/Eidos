# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 10 | 11.30 ms | 5 | 183.56 | 112.96 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 10 | 11.27 ms | 5 | 184.04 | 112.67 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 10 | 8.93 ms | 4 | 232.30 | 89.26 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 10 | 8.91 ms | 4 | 232.74 | 89.09 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 10 | 5.54 ms | 2 | 374.57 | 55.36 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 10 | 5.53 ms | 2 | 375.05 | 55.29 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | R8 | R8 | Native | Native | 1920x1080 | 10 | 2.53 ms | 1 | 818.68 | 25.33 ms | 514.69 KiB | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | GREY | GREY | Native | Native | 1920x1080 | 10 | 2.56 ms | 1 | 809.61 | 25.61 ms | 514.69 KiB | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_contours | axis-aligned contour bounds and point count scan | R8 | R8 | Native | n/a | 1920x1080 | 10 | 420 ns | 0 | 4937142.86 | 4.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_contours | predicate filter over contour measurements | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.97 us | 0 | 1055267.18 | 19.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| select_largest_contour | single-pass largest contour selection | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.40 us | 0 | 864720.60 | 23.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rank_contours | sort contour indices by configured metric | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.54 us | 0 | 817665.62 | 25.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| analyze_contours | spatial moments, Hu moments, and shape metrics | R8 | R8 | Native | n/a | 1920x1080 | 10 | 909 ns | 0 | 2281188.12 | 9.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convex_hull | monotonic-chain convex hull | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.33 us | 0 | 622515.76 | 33.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convexity_defects | convex-hull edge farthest-point defects | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.01 us | 0 | 295974.88 | 70.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| enclosing_circle | Ritter-style minimum enclosing circle approximation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.27 us | 0 | 1626352.94 | 12.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| simplify_contours | Douglas-Peucker contour simplification | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.09 us | 0 | 506621.06 | 40.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_quads | Douglas-Peucker quad candidate extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 7.20 us | 0 | 287960.01 | 72.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| shape_matching | Hu-moment contour shape distance | R8 | R8 | Native | n/a | 1920x1080 | 10 | 13.20 us | 0 | 157150.44 | 131.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
