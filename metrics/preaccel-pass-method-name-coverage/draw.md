# Eidos draw Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 32x32 | 1 | 7.94 us | 7 | 128.97 | 7.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 2.24 us | 2 | 457.14 | 2.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 2.33 us | 2 | 439.48 | 2.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 32x32 | 1 | 2.01 us | 1 | 509.45 | 2.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 32x32 | 1 | 2.38 us | 2 | 430.25 | 2.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 32x32 | 1 | 2.31 us | 2 | 443.29 | 2.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 32x32 | 1 | 42.93 us | 41 | 23.85 | 42.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 24.79 us | 24 | 41.31 | 24.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 25.69 us | 25 | 39.86 | 25.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 32x32 | 1 | 27.87 us | 27 | 36.74 | 27.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 32x32 | 1 | 27.81 us | 27 | 36.82 | 27.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 32x32 | 1 | 26.54 us | 25 | 38.58 | 26.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 32x32 | 1 | 2.77 us | 2 | 369.68 | 2.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 2.31 us | 2 | 443.29 | 2.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 2.36 us | 2 | 433.90 | 2.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 32x32 | 1 | 2.13 us | 2 | 480.75 | 2.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 32x32 | 1 | 2.35 us | 2 | 435.74 | 2.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 32x32 | 1 | 2.31 us | 2 | 443.29 | 2.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 32x32 | 1 | 8.10 us | 7 | 126.42 | 8.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 2.19 us | 2 | 467.58 | 2.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 2.20 us | 2 | 465.45 | 2.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 32x32 | 1 | 1.99 us | 1 | 514.57 | 1.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 32x32 | 1 | 2.25 us | 2 | 455.11 | 2.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 32x32 | 1 | 2.22 us | 2 | 461.26 | 2.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 32x32 | 1 | 10.80 us | 10 | 94.81 | 10.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 1.86 us | 1 | 550.54 | 1.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 1.90 us | 1 | 538.95 | 1.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 32x32 | 1 | 1.74 us | 1 | 588.51 | 1.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 32x32 | 1 | 1.90 us | 1 | 538.95 | 1.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 32x32 | 1 | 2.01 us | 1 | 509.45 | 2.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 32x32 | 1 | 1.60 us | 1 | 640.00 | 1.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 1.16 us | 1 | 882.76 | 1.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 1.39 us | 1 | 736.69 | 1.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 32x32 | 1 | 1.07 us | 1 | 957.01 | 1.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 32x32 | 1 | 1.37 us | 1 | 747.45 | 1.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 32x32 | 1 | 1.33 us | 1 | 769.92 | 1.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 32x32 | 1 | 5.43 us | 5 | 188.58 | 5.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 4.95 us | 4 | 206.83 | 4.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 4.63 us | 4 | 221.17 | 4.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 32x32 | 1 | 4.49 us | 4 | 228.06 | 4.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 32x32 | 1 | 4.90 us | 4 | 208.98 | 4.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 32x32 | 1 | 4.69 us | 4 | 218.34 | 4.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 32x32 | 1 | 6.78 us | 6 | 151.03 | 6.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 6.31 us | 6 | 162.28 | 6.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 6.23 us | 6 | 164.37 | 6.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 32x32 | 1 | 6.22 us | 6 | 164.63 | 6.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 32x32 | 1 | 6.53 us | 6 | 156.81 | 6.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 32x32 | 1 | 6.46 us | 6 | 158.51 | 6.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 32x32 | 1 | 6.38 us | 6 | 160.50 | 6.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 6.27 us | 6 | 163.32 | 6.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 6.06 us | 5 | 168.98 | 6.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 32x32 | 1 | 6.04 us | 5 | 169.54 | 6.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 32x32 | 1 | 6.16 us | 6 | 166.23 | 6.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 32x32 | 1 | 6.19 us | 6 | 165.43 | 6.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 32x32 | 1 | 14.53 us | 14 | 70.47 | 14.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 13.37 us | 13 | 76.59 | 13.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 12.79 us | 12 | 80.06 | 12.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 32x32 | 1 | 12.70 us | 12 | 80.62 | 12.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 32x32 | 1 | 14.07 us | 13 | 72.78 | 14.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 32x32 | 1 | 12.72 us | 12 | 80.50 | 12.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
