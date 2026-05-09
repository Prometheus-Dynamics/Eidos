# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 20 | 16.44 ms | 7 | 126.13 | 328.80 ms | 9.16 MiB | 4.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 20 | 15.96 ms | 7 | 129.93 | 319.20 ms | 9.16 MiB | 4.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 391 ns | 0 | 5303324.81 | 7.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.92 us | 0 | 1077754.68 | 38.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| select_largest_contour | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.30 us | 0 | 901957.37 | 45.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rank_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.58 us | 0 | 804344.45 | 51.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| analyze_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 856 ns | 0 | 2422429.91 | 17.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convex_hull | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.48 us | 0 | 595690.89 | 69.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convexity_defects | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 5.45 us | 0 | 380477.06 | 109.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| enclosing_circle | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.23 us | 0 | 1692734.69 | 24.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| simplify_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.71 us | 0 | 559676.11 | 74.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_quads | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 5.38 us | 0 | 385714.29 | 107.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| shape_matching | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 11.61 us | 0 | 178635.42 | 232.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
