# Eidos draw Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1226.24 | 16.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1245.39 | 16.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1236.77 | 16.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1213.44 | 17.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1220.72 | 16.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1199.54 | 17.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.63 ms | 6 | 152.18 | 136.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.74 ms | 6 | 162.71 | 127.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.07 ms | 5 | 171.78 | 120.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.10 ms | 5 | 171.36 | 121.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.07 ms | 5 | 171.73 | 120.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.10 ms | 5 | 171.36 | 121.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 81.55 us | 0 | 25427.97 | 815.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 82.82 us | 0 | 25038.64 | 828.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 80.31 us | 0 | 25819.95 | 803.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.87 us | 0 | 25961.21 | 798.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 82.04 us | 0 | 25276.09 | 820.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 85.67 us | 0 | 24203.66 | 856.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.40 us | 0 | 26448.64 | 784.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 81.58 us | 0 | 25418.62 | 815.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.45 us | 0 | 26100.75 | 794.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 80.53 us | 0 | 25750.37 | 805.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 78.34 us | 0 | 26469.91 | 783.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.70 us | 0 | 26017.89 | 796.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 735.98 us | 0 | 2817.45 | 7.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 739.75 us | 0 | 2803.10 | 7.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 743.05 us | 0 | 2790.66 | 7.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 761.55 us | 0 | 2722.85 | 7.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 740.83 us | 0 | 2799.04 | 7.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 740.74 us | 0 | 2799.35 | 7.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.62 us | 0 | 152235.52 | 136.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.75 us | 0 | 162597.04 | 127.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.92 us | 0 | 160520.20 | 129.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.49 us | 0 | 166034.11 | 124.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.05 us | 0 | 158860.03 | 130.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.01 us | 0 | 159348.34 | 130.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.72 ms | 4 | 237.72 | 87.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.72 ms | 4 | 237.78 | 87.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 10.00 ms | 4 | 207.39 | 99.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 10.03 ms | 4 | 206.84 | 100.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.79 ms | 4 | 235.94 | 87.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 9.16 ms | 4 | 226.31 | 91.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.79 ms | 5 | 175.93 | 117.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.85 ms | 5 | 174.92 | 118.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.86 ms | 5 | 174.88 | 118.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.94 ms | 5 | 173.62 | 119.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.10 ms | 5 | 171.36 | 121.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.96 ms | 5 | 173.41 | 119.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.32 | 115.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.39 ms | 5 | 182.01 | 113.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.47 ms | 5 | 180.75 | 114.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.58 ms | 5 | 179.09 | 115.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.39 | 115.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.45 ms | 5 | 181.08 | 114.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 23.87 ms | 11 | 86.85 | 238.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 23.98 ms | 11 | 86.48 | 239.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 23.72 ms | 11 | 87.43 | 237.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 23.40 ms | 11 | 88.60 | 234.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 27.11 ms | 13 | 76.49 | 271.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 29.43 ms | 14 | 70.45 | 294.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
