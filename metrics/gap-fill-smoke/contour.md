# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 32x32 | 1 | 33.57 us | 32 | 30.50 | 33.57 us | 9.19 KiB | 9.19 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 32x32 | 1 | 36.68 us | 35 | 27.92 | 36.68 us | 9.19 KiB | 9.19 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_contours | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 660 ns | 0 | 1551.52 | 660 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_contours | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 2.22 us | 2 | 461.26 | 2.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| select_largest_contour | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 2.68 us | 2 | 382.09 | 2.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rank_contours | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 2.63 us | 2 | 389.35 | 2.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| analyze_contours | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 930 ns | 0 | 1101.08 | 930 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convex_hull | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 3.92 us | 3 | 261.22 | 3.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convexity_defects | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 6.06 us | 5 | 168.98 | 6.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| enclosing_circle | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 1.42 us | 1 | 721.13 | 1.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| simplify_contours | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 4.08 us | 3 | 250.98 | 4.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_quads | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 5.21 us | 5 | 196.55 | 5.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| shape_matching | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 14.42 us | 14 | 71.01 | 14.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
