# Eidos draw Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 1.72 ms | 0 | 1206.14 | 103.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 1.72 ms | 0 | 1205.06 | 103.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 1.69 ms | 0 | 1227.79 | 101.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 1.67 ms | 0 | 1239.08 | 100.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 1.69 ms | 0 | 1223.48 | 101.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 1.68 ms | 0 | 1236.65 | 100.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 11.91 ms | 5 | 174.11 | 714.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 11.86 ms | 5 | 174.88 | 711.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 11.78 ms | 5 | 175.98 | 706.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 11.98 ms | 5 | 173.04 | 718.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 12.44 ms | 5 | 166.69 | 746.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 11.94 ms | 5 | 173.60 | 716.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 79.57 us | 0 | 26058.76 | 4.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 81.92 us | 0 | 25311.26 | 4.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 79.75 us | 0 | 26002.23 | 4.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 81.74 us | 0 | 25367.93 | 4.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 80.11 us | 0 | 25886.02 | 4.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 80.87 us | 0 | 25641.47 | 4.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 79.36 us | 0 | 26129.36 | 4.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 79.90 us | 0 | 25953.74 | 4.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 77.87 us | 0 | 26628.31 | 4.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 77.86 us | 0 | 26633.44 | 4.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 78.34 us | 0 | 26468.56 | 4.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 83.43 us | 0 | 24855.26 | 5.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 735.09 us | 0 | 2820.86 | 44.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 750.14 us | 0 | 2764.28 | 45.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 748.63 us | 0 | 2769.87 | 44.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 751.72 us | 0 | 2758.48 | 45.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 753.47 us | 0 | 2752.07 | 45.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 747.01 us | 0 | 2775.88 | 44.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 12.29 us | 0 | 168736.27 | 737.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 14.59 us | 0 | 142124.74 | 875.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 12.95 us | 0 | 160074.11 | 777.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 12.71 us | 0 | 163121.46 | 762.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 12.86 us | 0 | 161231.63 | 771.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 12.84 us | 0 | 161457.60 | 770.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 8.73 ms | 4 | 237.41 | 524.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 8.65 ms | 4 | 239.65 | 519.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 8.75 ms | 4 | 237.03 | 524.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 8.77 ms | 4 | 236.42 | 526.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 8.67 ms | 4 | 239.18 | 520.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 8.59 ms | 4 | 241.52 | 515.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 11.73 ms | 5 | 176.77 | 703.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 11.82 ms | 5 | 175.45 | 709.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 11.97 ms | 5 | 173.28 | 718.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 11.75 ms | 5 | 176.55 | 704.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 11.95 ms | 5 | 173.50 | 717.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 11.83 ms | 5 | 175.27 | 709.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 11.35 ms | 5 | 182.74 | 680.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 11.42 ms | 5 | 181.64 | 684.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 11.38 ms | 5 | 182.29 | 682.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 11.38 ms | 5 | 182.17 | 682.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 11.34 ms | 5 | 182.87 | 680.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 11.38 ms | 5 | 182.27 | 682.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 23.99 ms | 11 | 86.44 | 1439.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 24.02 ms | 11 | 86.31 | 1441.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 23.61 ms | 11 | 87.83 | 1416.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 23.60 ms | 11 | 87.85 | 1416.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 24.12 ms | 11 | 85.98 | 1447.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 23.95 ms | 11 | 86.59 | 1436.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
