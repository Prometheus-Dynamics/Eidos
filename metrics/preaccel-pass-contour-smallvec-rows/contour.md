# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 20 | 15.70 ms | 7 | 132.11 | 313.92 ms | 9.16 MiB | 4.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 20 | 15.55 ms | 7 | 133.38 | 310.94 ms | 9.16 MiB | 4.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | flood-fill connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 20 | 16.29 ms | 7 | 127.30 | 325.78 ms | 1.25 MiB | 0.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | flood-fill connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 20 | 16.24 ms | 7 | 127.67 | 324.84 ms | 1.25 MiB | 0.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 20 | 5.61 ms | 2 | 369.89 | 112.12 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 20 | 5.77 ms | 2 | 359.35 | 115.41 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 617 ns | 0 | 3360777.96 | 12.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.93 us | 0 | 1072736.68 | 38.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| select_largest_contour | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.94 us | 0 | 706026.56 | 58.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rank_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.77 us | 0 | 749674.62 | 55.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| analyze_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 900 ns | 0 | 2304000.00 | 18.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convex_hull | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.98 us | 0 | 520481.93 | 79.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convexity_defects | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 5.48 us | 0 | 378532.31 | 109.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| enclosing_circle | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.28 us | 0 | 1620000.00 | 25.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| simplify_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 4.20 us | 0 | 494302.74 | 83.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_quads | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 5.10 us | 0 | 406747.74 | 101.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| shape_matching | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 11.89 us | 0 | 174398.65 | 237.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
