# Eidos draw Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1219.76 | 17.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1265.03 | 16.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1261.20 | 16.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.96 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.78 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1260.86 | 16.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.63 | 116.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.79 ms | 5 | 175.83 | 117.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.88 ms | 5 | 174.53 | 118.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.75 | 117.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.76 ms | 5 | 176.36 | 117.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.79 ms | 5 | 175.83 | 117.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.82 us | 0 | 26307.71 | 788.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 81.89 us | 0 | 25323.01 | 818.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 81.54 us | 0 | 25431.40 | 815.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.07 us | 0 | 26224.86 | 790.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 81.55 us | 0 | 25428.28 | 815.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.46 us | 0 | 26097.46 | 794.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.33 us | 0 | 26816.68 | 773.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 80.35 us | 0 | 25807.42 | 803.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 76.99 us | 0 | 26933.37 | 769.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 77.28 us | 0 | 26832.99 | 772.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.58 us | 0 | 25733.43 | 805.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.38 us | 0 | 26798.31 | 773.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 727.78 us | 0 | 2849.21 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 747.98 us | 0 | 2772.26 | 7.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 745.02 us | 0 | 2783.28 | 7.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 753.80 us | 0 | 2750.85 | 7.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 727.97 us | 0 | 2848.47 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 750.99 us | 0 | 2761.16 | 7.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.53 us | 0 | 165504.03 | 125.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.74 us | 0 | 162814.07 | 127.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.27 us | 0 | 156309.36 | 132.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.86 us | 0 | 161256.71 | 128.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.44 us | 0 | 166688.10 | 124.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.39 us | 0 | 154884.97 | 133.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 244.09 | 84.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.38 | 84.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.51 ms | 4 | 243.76 | 85.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.52 ms | 4 | 243.51 | 85.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 9.32 ms | 4 | 222.58 | 93.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 243.83 | 85.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.52 ms | 5 | 179.95 | 115.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.60 ms | 5 | 178.78 | 115.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.53 ms | 5 | 179.85 | 115.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.96 | 117.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.75 ms | 5 | 176.43 | 117.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.58 ms | 5 | 179.09 | 115.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.59 | 116.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 178.00 | 116.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.15 ms | 5 | 186.00 | 111.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.03 ms | 5 | 187.98 | 110.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.53 ms | 5 | 179.92 | 115.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.23 ms | 5 | 184.57 | 112.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 130.04 us | 0 | 15945.25 | 1.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 161.34 us | 0 | 12852.68 | 1.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 185.15 us | 0 | 11199.57 | 1.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 150.88 us | 0 | 13743.74 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 324.07 us | 0 | 6398.68 | 3.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 252.13 us | 0 | 8224.46 | 2.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1211.45 | 17.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1267.07 | 16.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1223.20 | 16.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1265.09 | 16.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.00 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1224.44 | 16.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.13 | 117.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.76 ms | 5 | 176.33 | 117.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.69 | 116.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.89 | 117.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.91 | 116.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.87 ms | 5 | 174.63 | 118.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.73 us | 0 | 26338.12 | 787.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.57 us | 0 | 26059.09 | 795.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.26 us | 0 | 26161.01 | 792.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.57 us | 0 | 26059.75 | 795.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.58 us | 0 | 26056.14 | 795.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.58 us | 0 | 26056.80 | 795.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.54 us | 0 | 26740.95 | 775.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.08 us | 0 | 26901.22 | 770.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 80.34 us | 0 | 25809.02 | 803.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 77.12 us | 0 | 26886.22 | 771.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.81 us | 0 | 25982.68 | 798.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.42 us | 0 | 26782.39 | 774.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 752.85 us | 0 | 2754.34 | 7.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 726.29 us | 0 | 2855.05 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 740.43 us | 0 | 2800.53 | 7.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 725.16 us | 0 | 2859.52 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 727.65 us | 0 | 2849.71 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 753.11 us | 0 | 2753.40 | 7.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.66 us | 0 | 163765.60 | 126.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.02 us | 0 | 159274.91 | 130.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.50 us | 0 | 165834.93 | 125.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.75 us | 0 | 162622.54 | 127.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.79 us | 0 | 162164.70 | 127.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.38 us | 0 | 154919.69 | 133.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 9.24 ms | 4 | 224.43 | 92.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 9.39 ms | 4 | 220.89 | 93.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.66 | 84.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.53 ms | 4 | 242.99 | 85.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.67 ms | 4 | 239.06 | 86.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.54 ms | 4 | 242.78 | 85.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.87 ms | 5 | 174.64 | 118.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.70 | 117.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.25 | 115.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.15 | 117.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.41 | 116.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.09 | 116.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.19 ms | 5 | 185.36 | 111.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.40 | 110.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.13 ms | 5 | 186.34 | 111.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.49 | 111.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.24 ms | 5 | 184.56 | 112.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.48 | 111.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 140.18 us | 0 | 14791.99 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 163.38 us | 0 | 12691.73 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 124.50 us | 0 | 16654.89 | 1.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 202.82 us | 0 | 10223.79 | 2.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 212.46 us | 0 | 9759.77 | 2.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 185.34 us | 0 | 11188.03 | 1.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1239.05 | 16.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.34 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1235.27 | 16.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1251.54 | 16.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1260.15 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1261.62 | 16.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.75 ms | 5 | 176.54 | 117.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.87 | 117.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.81 ms | 5 | 175.61 | 118.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.86 ms | 5 | 174.91 | 118.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.17 | 117.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.04 ms | 5 | 172.21 | 120.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 82.71 us | 0 | 25070.43 | 827.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 78.36 us | 0 | 26463.83 | 783.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.59 us | 0 | 26054.18 | 795.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.38 us | 0 | 26123.77 | 793.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 81.80 us | 0 | 25350.87 | 817.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.31 us | 0 | 26145.83 | 793.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.11 us | 0 | 26548.88 | 781.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.61 us | 0 | 26719.58 | 776.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.55 us | 0 | 26065.97 | 795.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 80.44 us | 0 | 25778.22 | 804.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.61 us | 0 | 26719.58 | 776.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.06 us | 0 | 26564.52 | 780.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 728.14 us | 0 | 2847.82 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 758.98 us | 0 | 2732.10 | 7.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 727.65 us | 0 | 2849.71 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 750.79 us | 0 | 2761.91 | 7.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 729.07 us | 0 | 2844.16 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 728.91 us | 0 | 2844.80 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.76 us | 0 | 162507.84 | 127.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.90 us | 0 | 160756.65 | 128.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.00 us | 0 | 159495.42 | 130.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 13.05 us | 0 | 158908.73 | 130.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.34 us | 0 | 155395.68 | 133.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.78 us | 0 | 162317.03 | 127.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 921.08 us | 0 | 2251.27 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 900.89 us | 0 | 2301.72 | 9.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 888.73 us | 0 | 2333.21 | 8.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 914.30 us | 0 | 2267.96 | 9.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 919.52 us | 0 | 2255.08 | 9.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 886.53 us | 0 | 2338.99 | 8.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.97 | 117.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 177.95 | 116.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.87 ms | 5 | 174.76 | 118.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.79 | 116.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 177.95 | 116.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.15 | 116.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.08 ms | 5 | 187.23 | 110.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.21 ms | 5 | 185.05 | 112.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.13 ms | 5 | 186.25 | 111.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.10 ms | 5 | 186.74 | 111.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.17 ms | 5 | 185.62 | 111.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.23 ms | 5 | 184.71 | 112.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 138.91 us | 0 | 14927.65 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 187.27 us | 0 | 11072.96 | 1.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 163.98 us | 0 | 12645.44 | 1.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 146.96 us | 0 | 14109.67 | 1.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 239.03 us | 0 | 8675.24 | 2.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 204.40 us | 0 | 10145.06 | 2.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1234.35 | 16.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1260.11 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1255.15 | 16.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1252.70 | 16.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1229.70 | 16.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.45 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.79 ms | 5 | 175.85 | 117.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.73 | 117.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.21 | 117.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.85 ms | 5 | 174.92 | 118.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.34 | 118.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.05 ms | 5 | 172.02 | 120.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 83.16 us | 0 | 24935.66 | 831.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.74 us | 0 | 26003.86 | 797.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 82.49 us | 0 | 25137.29 | 824.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.86 us | 0 | 25964.79 | 798.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.13 us | 0 | 25877.95 | 801.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 81.87 us | 0 | 25328.58 | 818.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.33 us | 0 | 26139.24 | 793.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 80.16 us | 0 | 25869.88 | 801.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 78.19 us | 0 | 26521.03 | 781.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.62 us | 0 | 26044.36 | 796.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.27 us | 0 | 26836.81 | 772.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.87 us | 0 | 26630.02 | 778.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 728.69 us | 0 | 2845.65 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 754.44 us | 0 | 2748.51 | 7.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 728.37 us | 0 | 2846.90 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 756.46 us | 0 | 2741.21 | 7.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 754.36 us | 0 | 2748.83 | 7.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 759.75 us | 0 | 2729.33 | 7.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.07 us | 0 | 158629.13 | 130.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.72 us | 0 | 151081.97 | 137.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.15 us | 0 | 157736.19 | 131.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 13.35 us | 0 | 155337.48 | 133.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.16 us | 0 | 157508.55 | 131.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.16 us | 0 | 157544.45 | 131.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.62 ms | 4 | 240.46 | 86.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.60 ms | 4 | 241.11 | 86.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.75 ms | 4 | 237.03 | 87.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.65 ms | 4 | 239.68 | 86.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.48 | 84.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.54 | 84.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.59 | 116.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.63 | 116.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.60 ms | 5 | 178.73 | 116.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.60 ms | 5 | 178.73 | 116.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.19 | 117.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.40 | 116.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.89 | 115.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.21 | 115.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.03 ms | 5 | 187.98 | 110.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.11 ms | 5 | 186.63 | 111.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.44 | 115.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.51 | 110.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 131.34 us | 0 | 15788.27 | 1.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 150.75 us | 0 | 13755.68 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 179.44 us | 0 | 11555.82 | 1.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 158.19 us | 0 | 13108.62 | 1.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 183.16 us | 0 | 11321.31 | 1.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 219.57 us | 0 | 9444.00 | 2.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1248.10 | 16.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1257.55 | 16.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1244.00 | 16.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1265.05 | 16.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1225.78 | 16.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1256.02 | 16.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.75 ms | 5 | 176.52 | 117.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.62 | 117.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.46 | 116.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.76 ms | 5 | 176.33 | 117.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.47 | 116.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.35 | 118.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.19 us | 0 | 26185.46 | 791.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.92 us | 0 | 25945.30 | 799.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 82.17 us | 0 | 25236.72 | 821.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.46 us | 0 | 26096.48 | 794.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.94 us | 0 | 25938.81 | 799.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.71 us | 0 | 26014.30 | 797.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.80 us | 0 | 26653.64 | 777.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 78.34 us | 0 | 26470.25 | 783.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.77 us | 0 | 26662.89 | 777.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 77.78 us | 0 | 26661.52 | 777.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.69 us | 0 | 25696.76 | 806.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.29 us | 0 | 26485.13 | 782.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 730.75 us | 0 | 2837.64 | 7.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 760.26 us | 0 | 2727.50 | 7.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 728.89 us | 0 | 2844.85 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 732.25 us | 0 | 2831.81 | 7.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 730.63 us | 0 | 2838.11 | 7.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 728.81 us | 0 | 2845.20 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.01 us | 0 | 159336.10 | 130.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.59 us | 0 | 164754.49 | 125.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.84 us | 0 | 161533.07 | 128.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.95 us | 0 | 160086.47 | 129.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.75 us | 0 | 162609.79 | 127.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.54 us | 0 | 165345.67 | 125.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.85 ms | 4 | 234.43 | 88.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.84 ms | 4 | 234.51 | 88.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.27 | 84.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.47 ms | 4 | 244.88 | 84.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.43 ms | 4 | 245.93 | 84.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.97 ms | 4 | 231.11 | 89.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.65 | 116.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.57 | 116.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.44 | 115.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.81 ms | 5 | 175.53 | 118.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.90 ms | 5 | 174.22 | 119.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.75 ms | 5 | 176.47 | 117.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.23 ms | 5 | 184.59 | 112.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.27 ms | 5 | 184.00 | 112.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.50 ms | 5 | 180.27 | 115.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.08 ms | 5 | 187.12 | 110.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.18 ms | 5 | 185.39 | 111.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.24 ms | 5 | 184.55 | 112.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 162.15 us | 0 | 12788.32 | 1.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 266.74 us | 0 | 7773.83 | 2.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 153.81 us | 0 | 13481.39 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 129.21 us | 0 | 16047.80 | 1.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 189.36 us | 0 | 10950.80 | 1.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 200.22 us | 0 | 10356.50 | 2.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1257.32 | 16.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1267.75 | 16.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1218.39 | 17.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1255.22 | 16.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1238.33 | 16.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1257.97 | 16.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.05 ms | 5 | 172.07 | 120.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.89 ms | 5 | 174.38 | 118.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.99 ms | 5 | 173.02 | 119.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.82 ms | 5 | 175.45 | 118.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.51 | 116.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.11 | 117.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 82.72 us | 0 | 25068.61 | 827.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 82.52 us | 0 | 25128.15 | 825.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 82.83 us | 0 | 25035.01 | 828.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.23 us | 0 | 26171.24 | 792.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 82.32 us | 0 | 25189.81 | 823.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 83.50 us | 0 | 24835.02 | 834.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.65 us | 0 | 26704.79 | 776.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 78.60 us | 0 | 26382.02 | 785.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 81.22 us | 0 | 25529.71 | 812.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 78.41 us | 0 | 26446.96 | 784.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.89 us | 0 | 26621.13 | 778.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 81.20 us | 0 | 25536.00 | 812.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 731.01 us | 0 | 2836.62 | 7.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 730.18 us | 0 | 2839.84 | 7.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 733.75 us | 0 | 2826.03 | 7.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 765.13 us | 0 | 2710.12 | 7.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 744.43 us | 0 | 2785.47 | 7.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 728.49 us | 0 | 2846.45 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.58 us | 0 | 164859.28 | 125.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.66 us | 0 | 163778.53 | 126.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.81 us | 0 | 161848.27 | 128.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 13.14 us | 0 | 157748.19 | 131.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.16 us | 0 | 157592.34 | 131.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.49 us | 0 | 153668.30 | 134.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 9.00 ms | 4 | 230.40 | 90.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 9.02 ms | 4 | 229.81 | 90.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.53 ms | 4 | 243.20 | 85.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.55 ms | 4 | 242.47 | 85.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.98 ms | 4 | 230.84 | 89.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.53 ms | 4 | 243.05 | 85.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.76 ms | 5 | 176.40 | 117.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.52 ms | 5 | 179.98 | 115.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.52 ms | 5 | 180.03 | 115.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.42 | 116.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.78 | 117.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.58 ms | 5 | 179.08 | 115.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.49 ms | 5 | 180.51 | 114.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.49 ms | 5 | 180.40 | 114.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.17 ms | 5 | 185.64 | 111.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.14 ms | 5 | 186.10 | 111.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.19 ms | 5 | 185.33 | 111.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.08 ms | 5 | 187.22 | 110.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 154.22 us | 0 | 13445.73 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 170.11 us | 0 | 12189.47 | 1.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 182.26 us | 0 | 11377.22 | 1.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 176.73 us | 0 | 11733.02 | 1.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 220.12 us | 0 | 9420.27 | 2.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 221.78 us | 0 | 9349.60 | 2.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1260.46 | 16.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1249.11 | 16.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1261.82 | 16.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1261.35 | 16.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1224.47 | 16.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1244.05 | 16.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.97 ms | 5 | 173.28 | 119.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.92 | 117.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.80 ms | 5 | 175.71 | 118.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.16 | 117.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.75 ms | 5 | 176.43 | 117.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.57 | 117.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.97 us | 0 | 26259.74 | 789.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 81.57 us | 0 | 25421.11 | 815.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.24 us | 0 | 26169.59 | 792.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 81.22 us | 0 | 25529.71 | 812.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 82.20 us | 0 | 25227.50 | 821.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 81.93 us | 0 | 25310.03 | 819.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.09 us | 0 | 26899.83 | 770.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.57 us | 0 | 26733.36 | 775.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.58 us | 0 | 26728.88 | 775.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 81.21 us | 0 | 25534.43 | 812.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 78.98 us | 0 | 26256.08 | 789.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.49 us | 0 | 26086.63 | 794.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 725.64 us | 0 | 2857.63 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 756.04 us | 0 | 2742.71 | 7.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 728.46 us | 0 | 2846.55 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 728.05 us | 0 | 2848.14 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 727.81 us | 0 | 2849.11 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 745.93 us | 0 | 2779.89 | 7.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.51 us | 0 | 165702.41 | 125.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.05 us | 0 | 158847.86 | 130.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.48 us | 0 | 166167.16 | 124.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.47 us | 0 | 166220.44 | 124.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.53 us | 0 | 165438.01 | 125.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.75 us | 0 | 162660.81 | 127.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.98 ms | 4 | 230.79 | 89.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.94 ms | 4 | 232.00 | 89.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.55 ms | 4 | 242.61 | 85.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.42 ms | 4 | 246.31 | 84.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.49 | 84.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.46 ms | 4 | 245.00 | 84.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.78 | 116.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.95 | 115.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.50 ms | 5 | 180.36 | 114.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.50 ms | 5 | 180.28 | 115.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.88 | 115.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.68 | 116.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.34 | 116.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.51 ms | 5 | 180.12 | 115.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.25 ms | 5 | 184.26 | 112.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.15 ms | 5 | 186.05 | 111.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.32 ms | 5 | 183.20 | 113.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.29 ms | 5 | 183.69 | 112.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 158.39 us | 0 | 13091.82 | 1.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 160.75 us | 0 | 12899.13 | 1.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 153.19 us | 0 | 13535.78 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 223.52 us | 0 | 9276.94 | 2.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 205.08 us | 0 | 10111.37 | 2.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 234.78 us | 0 | 8832.10 | 2.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
