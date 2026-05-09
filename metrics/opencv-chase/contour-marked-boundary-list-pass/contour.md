# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 20 | 15.92 ms | 7 | 130.28 | 318.32 ms | 9.17 MiB | 4.64 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 20 | 15.66 ms | 7 | 132.45 | 313.11 ms | 9.17 MiB | 4.64 | 0 B | 0 B | 0 | 0 | 0 | no |
| measure_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 605 ns | 0 | 3427438.02 | 12.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.89 us | 0 | 1095404.12 | 37.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| select_largest_contour | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.29 us | 0 | 905502.18 | 45.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| rank_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.46 us | 0 | 842926.83 | 49.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| analyze_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 863 ns | 0 | 2402781.00 | 17.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convex_hull | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.48 us | 0 | 595862.07 | 69.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convexity_defects | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 5.36 us | 0 | 387154.59 | 107.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| enclosing_circle | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.23 us | 0 | 1687225.39 | 24.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| simplify_contours | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.67 us | 0 | 565167.62 | 73.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_quads | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 5.40 us | 0 | 383928.90 | 108.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| shape_matching | not benchmarked | R8 | R8 | Native | n/a | 1920x1080 | 20 | 11.75 us | 0 | 176506.64 | 234.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
