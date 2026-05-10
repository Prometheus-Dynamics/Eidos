# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 20 | 12.06 ms | 5 | 171.90 | 241.26 ms | 8.16 MiB | 4.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 20 | 12.67 ms | 6 | 163.61 | 253.48 ms | 8.16 MiB | 4.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 20 | 10.93 ms | 5 | 189.74 | 218.58 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 20 | 11.24 ms | 5 | 184.42 | 224.88 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 20 | 5.65 ms | 2 | 366.86 | 113.05 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 20 | 5.66 ms | 2 | 366.42 | 113.18 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_contours | axis-aligned contour bounds and point count scan | R8 | R8 | Native | n/a | 1920x1080 | 20 | 607 ns | 0 | 3416144.98 | 12.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_contours | predicate filter over contour measurements | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.89 us | 0 | 1097723.66 | 37.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| select_largest_contour | single-pass largest contour selection | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.30 us | 0 | 901957.37 | 45.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rank_contours | sort contour indices by configured metric | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.43 us | 0 | 852631.58 | 48.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| analyze_contours | spatial moments, Hu moments, and shape metrics | R8 | R8 | Native | n/a | 1920x1080 | 20 | 852 ns | 0 | 2433802.82 | 17.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convex_hull | monotonic-chain convex hull | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.77 us | 0 | 550172.46 | 75.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convexity_defects | convex-hull edge farthest-point defects | R8 | R8 | Native | n/a | 1920x1080 | 20 | 5.76 us | 0 | 359812.60 | 115.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| enclosing_circle | Ritter-style minimum enclosing circle approximation | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.23 us | 0 | 1689975.55 | 24.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| simplify_contours | Douglas-Peucker contour simplification | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.71 us | 0 | 559374.16 | 74.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_quads | Douglas-Peucker quad candidate extraction | R8 | R8 | Native | n/a | 1920x1080 | 20 | 5.38 us | 0 | 385642.55 | 107.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| shape_matching | Hu-moment contour shape distance | R8 | R8 | Native | n/a | 1920x1080 | 20 | 11.83 us | 0 | 175342.47 | 236.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
