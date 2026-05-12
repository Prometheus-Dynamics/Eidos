# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 10 | 12.05 ms | 5 | 172.12 | 120.47 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 10 | 12.08 ms | 5 | 171.64 | 120.81 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 10 | 8.80 ms | 4 | 235.58 | 88.02 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 10 | 8.79 ms | 4 | 235.80 | 87.94 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 10 | 5.79 ms | 2 | 358.34 | 57.87 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 10 | 5.72 ms | 2 | 362.52 | 57.20 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | R8 | R8 | Native | Native | 1920x1080 | 10 | 2.20 ms | 1 | 943.42 | 21.98 ms | 514.69 KiB | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | GREY | GREY | Native | Native | 1920x1080 | 10 | 2.16 ms | 1 | 959.50 | 21.61 ms | 514.69 KiB | 0.25 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_contours | axis-aligned contour bounds and point count scan | R8 | R8 | Native | n/a | 1920x1080 | 10 | 386 ns | 0 | 5372020.73 | 3.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_contours | predicate filter over contour measurements | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.07 us | 0 | 1001255.43 | 20.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| select_largest_contour | single-pass largest contour selection | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.38 us | 0 | 873094.74 | 23.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rank_contours | sort contour indices by configured metric | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.52 us | 0 | 824165.34 | 25.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| analyze_contours | spatial moments, Hu moments, and shape metrics | R8 | R8 | Native | n/a | 1920x1080 | 10 | 882 ns | 0 | 2351020.41 | 8.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convex_hull | monotonic-chain convex hull | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4.29 us | 0 | 483356.64 | 42.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convexity_defects | convex-hull edge farthest-point defects | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.43 us | 0 | 322488.34 | 64.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| enclosing_circle | Ritter-style minimum enclosing circle approximation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.27 us | 0 | 1636621.94 | 12.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| simplify_contours | Douglas-Peucker contour simplification | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.94 us | 0 | 525760.65 | 39.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_quads | Douglas-Peucker quad candidate extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5.39 us | 0 | 384998.14 | 53.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| shape_matching | Hu-moment contour shape distance | R8 | R8 | Native | n/a | 1920x1080 | 10 | 11.86 us | 0 | 174825.06 | 118.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
