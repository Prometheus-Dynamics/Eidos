# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 60 | 10.39 ms | 5 | 199.52 | 623.57 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 60 | 10.57 ms | 5 | 196.17 | 634.24 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 60 | 9.27 ms | 4 | 223.79 | 555.96 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 60 | 9.20 ms | 4 | 225.49 | 551.77 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 60 | 5.48 ms | 2 | 378.71 | 328.53 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 60 | 5.49 ms | 2 | 377.71 | 329.39 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | R8 | R8 | Native | Native | 1920x1080 | 60 | 1.19 ms | 0 | 1743.93 | 71.34 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | GREY | GREY | Native | Native | 1920x1080 | 60 | 1.22 ms | 0 | 1702.78 | 73.07 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_contours | axis-aligned contour bounds and point count scan | R8 | R8 | Native | n/a | 1920x1080 | 60 | 328 ns | 0 | 6321951.22 | 19.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_contours | predicate filter over contour measurements | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.97 us | 0 | 1055267.18 | 117.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| select_largest_contour | single-pass largest contour selection | R8 | R8 | Native | n/a | 1920x1080 | 60 | 2.25 us | 0 | 922009.78 | 134.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rank_contours | sort contour indices by configured metric | R8 | R8 | Native | n/a | 1920x1080 | 60 | 2.46 us | 0 | 841217.04 | 147.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| analyze_contours | spatial moments, Hu moments, and shape metrics | R8 | R8 | Native | n/a | 1920x1080 | 60 | 845 ns | 0 | 2453964.50 | 50.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convex_hull | monotonic-chain convex hull | R8 | R8 | Native | n/a | 1920x1080 | 60 | 3.74 us | 0 | 554883.60 | 224.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convexity_defects | convex-hull edge farthest-point defects | R8 | R8 | Native | n/a | 1920x1080 | 60 | 6.06 us | 0 | 341952.51 | 363.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| enclosing_circle | Ritter-style minimum enclosing circle approximation | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.21 us | 0 | 1713719.01 | 72.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| simplify_contours | Douglas-Peucker contour simplification | R8 | R8 | Native | n/a | 1920x1080 | 60 | 3.68 us | 0 | 563325.18 | 220.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_quads | Douglas-Peucker quad candidate extraction | R8 | R8 | Native | n/a | 1920x1080 | 60 | 4.27 us | 0 | 485393.26 | 256.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| shape_matching | Hu-moment contour shape distance | R8 | R8 | Native | n/a | 1920x1080 | 60 | 11.38 us | 0 | 182230.42 | 682.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
