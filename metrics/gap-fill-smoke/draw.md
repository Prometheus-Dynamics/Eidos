# Eidos draw Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| draw_primitives | not benchmarked | RG24 | RG24 | Native | n/a | 32x32 | 1 | 6.16 us | 6 | 166.23 | 6.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | not benchmarked | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 2.14 us | 2 | 478.50 | 2.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | not benchmarked | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 2.21 us | 2 | 463.35 | 2.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | not benchmarked | BG24 | BG24 | Native | n/a | 32x32 | 1 | 2.00 us | 1 | 512.00 | 2.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | not benchmarked | RGBA | RGBA | Native | n/a | 32x32 | 1 | 2.22 us | 2 | 461.26 | 2.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | not benchmarked | BGRA | BGRA | Native | n/a | 32x32 | 1 | 2.23 us | 2 | 459.19 | 2.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | not benchmarked | RG24 | RG24 | Native | n/a | 32x32 | 1 | 33.18 us | 32 | 30.86 | 33.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | not benchmarked | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 26.94 us | 26 | 38.01 | 26.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | not benchmarked | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 26.89 us | 26 | 38.08 | 26.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | not benchmarked | BG24 | BG24 | Native | n/a | 32x32 | 1 | 25.84 us | 25 | 39.63 | 25.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | not benchmarked | RGBA | RGBA | Native | n/a | 32x32 | 1 | 30.02 us | 29 | 34.11 | 30.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | not benchmarked | BGRA | BGRA | Native | n/a | 32x32 | 1 | 26.97 us | 26 | 37.97 | 26.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | not benchmarked | RG24 | RG24 | Native | n/a | 32x32 | 1 | 2.76 us | 2 | 371.01 | 2.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | not benchmarked | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 2.28 us | 2 | 448.93 | 2.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | not benchmarked | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 2.35 us | 2 | 435.74 | 2.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | not benchmarked | BG24 | BG24 | Native | n/a | 32x32 | 1 | 2.14 us | 2 | 478.50 | 2.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | not benchmarked | RGBA | RGBA | Native | n/a | 32x32 | 1 | 2.24 us | 2 | 457.14 | 2.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | not benchmarked | BGRA | BGRA | Native | n/a | 32x32 | 1 | 2.30 us | 2 | 445.22 | 2.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | not benchmarked | RG24 | RG24 | Native | n/a | 32x32 | 1 | 2.82 us | 2 | 363.12 | 2.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | not benchmarked | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 2.11 us | 2 | 485.31 | 2.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | not benchmarked | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 2.14 us | 2 | 478.50 | 2.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | not benchmarked | BG24 | BG24 | Native | n/a | 32x32 | 1 | 1.99 us | 1 | 514.57 | 1.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | not benchmarked | RGBA | RGBA | Native | n/a | 32x32 | 1 | 2.31 us | 2 | 443.29 | 2.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | not benchmarked | BGRA | BGRA | Native | n/a | 32x32 | 1 | 2.18 us | 2 | 469.72 | 2.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | not benchmarked | RG24 | RG24 | Native | n/a | 32x32 | 1 | 2.60 us | 2 | 393.85 | 2.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | not benchmarked | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 1.87 us | 1 | 547.59 | 1.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | not benchmarked | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 1.94 us | 1 | 527.84 | 1.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | not benchmarked | BG24 | BG24 | Native | n/a | 32x32 | 1 | 1.74 us | 1 | 588.51 | 1.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | not benchmarked | RGBA | RGBA | Native | n/a | 32x32 | 1 | 1.87 us | 1 | 547.59 | 1.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | not benchmarked | BGRA | BGRA | Native | n/a | 32x32 | 1 | 1.91 us | 1 | 536.13 | 1.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | not benchmarked | RG24 | RG24 | Native | n/a | 32x32 | 1 | 1.51 us | 1 | 678.15 | 1.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | not benchmarked | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 1.19 us | 1 | 860.50 | 1.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | not benchmarked | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 1.43 us | 1 | 716.08 | 1.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | not benchmarked | BG24 | BG24 | Native | n/a | 32x32 | 1 | 1.11 us | 1 | 922.52 | 1.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | not benchmarked | RGBA | RGBA | Native | n/a | 32x32 | 1 | 1.37 us | 1 | 747.45 | 1.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | not benchmarked | BGRA | BGRA | Native | n/a | 32x32 | 1 | 1.35 us | 1 | 758.52 | 1.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | not benchmarked | RG24 | RG24 | Native | n/a | 32x32 | 1 | 4.99 us | 4 | 205.21 | 4.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | not benchmarked | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 4.77 us | 4 | 214.68 | 4.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | not benchmarked | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 4.64 us | 4 | 220.64 | 4.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | not benchmarked | BG24 | BG24 | Native | n/a | 32x32 | 1 | 4.56 us | 4 | 224.56 | 4.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | not benchmarked | RGBA | RGBA | Native | n/a | 32x32 | 1 | 4.81 us | 4 | 212.89 | 4.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | not benchmarked | BGRA | BGRA | Native | n/a | 32x32 | 1 | 4.62 us | 4 | 221.65 | 4.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | not benchmarked | RG24 | RG24 | Native | n/a | 32x32 | 1 | 6.72 us | 6 | 152.38 | 6.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | not benchmarked | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 6.42 us | 6 | 159.50 | 6.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | not benchmarked | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 6.47 us | 6 | 158.27 | 6.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | not benchmarked | BG24 | BG24 | Native | n/a | 32x32 | 1 | 6.43 us | 6 | 159.25 | 6.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | not benchmarked | RGBA | RGBA | Native | n/a | 32x32 | 1 | 6.56 us | 6 | 156.10 | 6.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | not benchmarked | BGRA | BGRA | Native | n/a | 32x32 | 1 | 6.62 us | 6 | 154.68 | 6.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | not benchmarked | RG24 | RG24 | Native | n/a | 32x32 | 1 | 6.19 us | 6 | 165.43 | 6.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | not benchmarked | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 6.05 us | 5 | 169.26 | 6.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | not benchmarked | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 6.25 us | 6 | 163.84 | 6.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | not benchmarked | BG24 | BG24 | Native | n/a | 32x32 | 1 | 6.08 us | 5 | 168.42 | 6.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | not benchmarked | RGBA | RGBA | Native | n/a | 32x32 | 1 | 6.11 us | 5 | 167.59 | 6.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | not benchmarked | BGRA | BGRA | Native | n/a | 32x32 | 1 | 6.11 us | 5 | 167.59 | 6.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | not benchmarked | RG24 | RG24 | Native | n/a | 32x32 | 1 | 13.83 us | 13 | 74.04 | 13.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | not benchmarked | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 13.40 us | 13 | 76.42 | 13.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | not benchmarked | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 12.61 us | 12 | 81.20 | 12.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | not benchmarked | BG24 | BG24 | Native | n/a | 32x32 | 1 | 12.53 us | 12 | 81.72 | 12.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | not benchmarked | RGBA | RGBA | Native | n/a | 32x32 | 1 | 13.27 us | 12 | 77.17 | 13.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | not benchmarked | BGRA | BGRA | Native | n/a | 32x32 | 1 | 12.86 us | 12 | 79.63 | 12.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
