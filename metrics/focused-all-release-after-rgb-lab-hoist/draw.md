# Eidos draw Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1227.51 | 16.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1232.37 | 16.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1218.09 | 17.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1247.85 | 16.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1224.50 | 16.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1215.39 | 17.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.21 ms | 5 | 169.89 | 122.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.42 ms | 5 | 166.97 | 124.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.31 ms | 5 | 168.50 | 123.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.26 ms | 5 | 169.10 | 122.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.03 ms | 5 | 172.33 | 120.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.17 ms | 5 | 170.43 | 121.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 83.29 us | 0 | 24895.85 | 832.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.76 us | 0 | 25997.99 | 797.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 82.12 us | 0 | 25249.93 | 821.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 80.58 us | 0 | 25732.16 | 805.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 84.66 us | 0 | 24492.40 | 846.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 81.97 us | 0 | 25295.52 | 819.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 80.51 us | 0 | 25756.77 | 805.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 82.13 us | 0 | 25246.55 | 821.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 81.54 us | 0 | 25430.15 | 815.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.37 us | 0 | 26126.07 | 793.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 81.91 us | 0 | 25317.14 | 819.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.63 us | 0 | 26039.78 | 796.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 821.08 us | 0 | 2525.46 | 8.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 825.66 us | 0 | 2511.45 | 8.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 777.23 us | 0 | 2667.95 | 7.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 750.51 us | 0 | 2762.92 | 7.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 764.12 us | 0 | 2713.70 | 7.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 764.91 us | 0 | 2710.89 | 7.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.04 us | 0 | 159042.80 | 130.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.38 us | 0 | 154954.42 | 133.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.60 us | 0 | 152504.23 | 135.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 13.83 us | 0 | 149891.57 | 138.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.29 us | 0 | 156015.35 | 132.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.58 us | 0 | 152728.88 | 135.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 9.28 ms | 4 | 223.39 | 92.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 10.91 ms | 5 | 190.04 | 109.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 9.34 ms | 4 | 222.10 | 93.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 9.34 ms | 4 | 222.00 | 93.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 10.12 ms | 4 | 204.95 | 101.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 9.41 ms | 4 | 220.32 | 94.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.98 ms | 5 | 173.03 | 119.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.19 ms | 5 | 170.17 | 121.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.28 ms | 5 | 168.84 | 122.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.23 ms | 5 | 169.53 | 122.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.95 ms | 5 | 173.58 | 119.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.14 ms | 5 | 170.77 | 121.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.49 ms | 5 | 180.52 | 114.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.42 ms | 5 | 181.55 | 114.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.51 ms | 5 | 180.17 | 115.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 177.93 | 116.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.72 | 117.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.84 ms | 5 | 175.18 | 118.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 25.49 ms | 12 | 81.36 | 254.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 24.38 ms | 11 | 85.05 | 243.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 24.47 ms | 11 | 84.74 | 244.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 24.38 ms | 11 | 85.05 | 243.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 24.87 ms | 11 | 83.37 | 248.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 24.52 ms | 11 | 84.56 | 245.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
