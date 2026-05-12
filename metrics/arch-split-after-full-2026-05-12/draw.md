# Eidos draw Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.11 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.71 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1220.78 | 16.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.22 | 16.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1250.95 | 16.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1238.50 | 16.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.09 | 116.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.37 | 116.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.92 ms | 5 | 173.98 | 119.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.42 | 116.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.73 | 116.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 177.99 | 116.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.09 us | 0 | 26217.57 | 790.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.69 us | 0 | 26020.18 | 796.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.57 us | 0 | 26061.38 | 795.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.18 us | 0 | 26187.77 | 791.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 81.99 us | 0 | 25292.12 | 819.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.85 us | 0 | 26298.37 | 788.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 80.51 us | 0 | 25756.13 | 805.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.81 us | 0 | 26648.50 | 778.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.50 us | 0 | 26755.09 | 775.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 80.12 us | 0 | 25880.86 | 801.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.26 us | 0 | 26839.59 | 772.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 80.48 us | 0 | 25766.69 | 804.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 768.81 us | 0 | 2697.16 | 7.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 757.71 us | 0 | 2736.66 | 7.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 719.12 us | 0 | 2883.51 | 7.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 739.93 us | 0 | 2802.43 | 7.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 727.19 us | 0 | 2851.53 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 758.51 us | 0 | 2733.77 | 7.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.51 us | 0 | 165821.67 | 125.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.97 us | 0 | 159851.99 | 129.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.04 us | 0 | 159018.40 | 130.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.47 us | 0 | 166327.10 | 124.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.02 us | 0 | 159287.14 | 130.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.52 us | 0 | 165662.70 | 125.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 243.91 | 85.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 243.90 | 85.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.94 ms | 4 | 232.02 | 89.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 9.00 ms | 4 | 230.43 | 89.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.53 ms | 4 | 243.12 | 85.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.46 ms | 4 | 245.23 | 84.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.85 ms | 5 | 175.02 | 118.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.06 | 117.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.82 ms | 5 | 175.46 | 118.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.82 ms | 5 | 175.47 | 118.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.11 ms | 5 | 171.18 | 121.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.07 ms | 5 | 171.85 | 120.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.08 ms | 5 | 187.10 | 110.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.03 ms | 5 | 188.00 | 110.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.11 ms | 5 | 186.71 | 111.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.11 ms | 5 | 186.64 | 111.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.15 ms | 5 | 185.91 | 111.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.09 ms | 5 | 186.96 | 110.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 142.53 us | 0 | 14548.72 | 1.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 224.51 us | 0 | 9236.28 | 2.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 152.23 us | 0 | 13621.40 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 133.69 us | 0 | 15510.63 | 1.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 204.34 us | 0 | 10147.59 | 2.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 173.65 us | 0 | 11941.40 | 1.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1268.00 | 16.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.82 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1267.15 | 16.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1252.60 | 16.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.52 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1267.34 | 16.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.60 ms | 5 | 178.80 | 115.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.41 | 116.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 177.98 | 116.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.92 | 117.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.37 | 116.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 178.00 | 116.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.10 us | 0 | 26214.92 | 791.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 80.07 us | 0 | 25896.69 | 800.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.58 us | 0 | 26056.47 | 795.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.69 us | 0 | 26020.18 | 796.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.91 us | 0 | 25947.89 | 799.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 82.04 us | 0 | 25274.55 | 820.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.77 us | 0 | 26663.24 | 777.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 81.23 us | 0 | 25527.83 | 812.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.53 us | 0 | 26744.05 | 775.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.79 us | 0 | 25989.20 | 797.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.19 us | 0 | 25856.97 | 801.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 82.05 us | 0 | 25271.47 | 820.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 717.00 us | 0 | 2892.03 | 7.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 725.66 us | 0 | 2857.53 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 724.10 us | 0 | 2863.68 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 769.40 us | 0 | 2695.10 | 7.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 740.53 us | 0 | 2800.14 | 7.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 727.99 us | 0 | 2848.39 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.48 us | 0 | 153816.48 | 134.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.93 us | 0 | 160346.43 | 129.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.65 us | 0 | 163895.04 | 126.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.80 us | 0 | 162050.64 | 127.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.73 us | 0 | 162839.64 | 127.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.72 us | 0 | 163031.68 | 127.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.54 ms | 4 | 242.77 | 85.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.51 ms | 4 | 243.61 | 85.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.41 ms | 4 | 246.47 | 84.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.62 ms | 4 | 240.58 | 86.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.92 ms | 4 | 232.35 | 89.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.51 ms | 4 | 243.66 | 85.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.31 | 118.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.06 ms | 5 | 171.89 | 120.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.89 ms | 5 | 174.46 | 118.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.97 ms | 5 | 173.29 | 119.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.09 ms | 5 | 171.55 | 120.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.08 ms | 5 | 171.66 | 120.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.09 ms | 5 | 186.97 | 110.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.07 ms | 5 | 187.32 | 110.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.14 ms | 5 | 186.09 | 111.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.13 ms | 5 | 186.34 | 111.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.03 ms | 5 | 187.93 | 110.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.42 | 111.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 147.94 us | 0 | 14016.21 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 151.02 us | 0 | 13730.63 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 154.15 us | 0 | 13452.27 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 141.70 us | 0 | 14634.15 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 223.02 us | 0 | 9297.70 | 2.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 232.95 us | 0 | 8901.48 | 2.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.04 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1239.65 | 16.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.83 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1265.50 | 16.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1230.71 | 16.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1242.75 | 16.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.59 | 116.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.49 | 116.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.60 ms | 5 | 178.72 | 116.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.42 | 116.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.39 | 116.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.56 | 116.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.56 us | 0 | 26064.99 | 795.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 80.34 us | 0 | 25811.27 | 803.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.84 us | 0 | 25970.32 | 798.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 81.82 us | 0 | 25344.68 | 818.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.86 us | 0 | 25643.37 | 808.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 81.85 us | 0 | 25333.84 | 818.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.97 us | 0 | 26595.87 | 779.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.57 us | 0 | 26730.61 | 775.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.43 us | 0 | 26106.01 | 794.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 77.90 us | 0 | 26618.40 | 779.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.97 us | 0 | 26596.21 | 779.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.38 us | 0 | 26456.07 | 783.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 729.53 us | 0 | 2842.39 | 7.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 726.45 us | 0 | 2854.41 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 726.20 us | 0 | 2855.42 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 726.89 us | 0 | 2852.70 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 738.59 us | 0 | 2807.50 | 7.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 732.20 us | 0 | 2832.02 | 7.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.88 us | 0 | 161006.29 | 128.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.03 us | 0 | 159128.23 | 130.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.69 us | 0 | 163391.38 | 126.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 16.90 us | 0 | 122720.01 | 168.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.84 us | 0 | 161482.75 | 128.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.19 us | 0 | 157162.35 | 131.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 895.63 us | 0 | 2315.24 | 8.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.19 ms | 0 | 1744.28 | 11.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 932.53 us | 0 | 2223.63 | 9.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1939.46 | 10.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.09 ms | 0 | 1898.78 | 10.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 895.74 us | 0 | 2314.95 | 8.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.79 ms | 5 | 175.83 | 117.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.99 ms | 5 | 172.92 | 119.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.81 ms | 5 | 175.61 | 118.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.15 ms | 5 | 170.64 | 121.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.98 ms | 5 | 173.05 | 119.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.01 ms | 5 | 172.70 | 120.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.14 ms | 5 | 186.07 | 111.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.15 ms | 5 | 185.95 | 111.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.03 ms | 5 | 187.94 | 110.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.05 ms | 5 | 187.69 | 110.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.29 ms | 5 | 183.73 | 112.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.18 ms | 5 | 185.43 | 111.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 119.53 us | 0 | 17348.09 | 1.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 146.56 us | 0 | 14148.09 | 1.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 138.18 us | 0 | 15007.06 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 132.78 us | 0 | 15617.04 | 1.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 198.75 us | 0 | 10433.37 | 1.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 238.70 us | 0 | 8687.09 | 2.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1269.41 | 16.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.44 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1254.15 | 16.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1267.85 | 16.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.78 | 16.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1258.78 | 16.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.47 | 116.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.53 | 116.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.62 | 116.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.60 ms | 5 | 178.81 | 115.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.29 | 116.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.14 | 116.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.71 us | 0 | 26014.30 | 797.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 82.42 us | 0 | 25160.16 | 824.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.55 us | 0 | 26065.31 | 795.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 82.70 us | 0 | 25074.67 | 826.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.76 us | 0 | 25997.34 | 797.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.37 us | 0 | 26125.08 | 793.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.73 us | 0 | 26676.27 | 777.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 80.23 us | 0 | 25845.69 | 802.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.42 us | 0 | 26783.43 | 774.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 78.08 us | 0 | 26557.72 | 780.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 78.07 us | 0 | 26561.80 | 780.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.95 us | 0 | 26263.73 | 789.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 728.10 us | 0 | 2847.96 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 734.70 us | 0 | 2822.40 | 7.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 724.94 us | 0 | 2860.37 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 731.01 us | 0 | 2836.62 | 7.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 753.97 us | 0 | 2750.26 | 7.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 726.20 us | 0 | 2855.42 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.73 us | 0 | 162890.81 | 127.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.43 us | 0 | 154412.09 | 134.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.43 us | 0 | 154435.09 | 134.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.64 us | 0 | 163985.77 | 126.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.73 us | 0 | 162903.61 | 127.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.81 us | 0 | 161911.45 | 128.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.86 ms | 4 | 233.97 | 88.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.92 ms | 4 | 232.35 | 89.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.53 ms | 4 | 243.20 | 85.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.58 ms | 4 | 241.55 | 85.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.57 ms | 4 | 241.95 | 85.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.41 ms | 4 | 246.53 | 84.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.88 ms | 6 | 161.05 | 128.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.02 ms | 5 | 172.55 | 120.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.94 ms | 5 | 173.72 | 119.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.04 ms | 5 | 172.17 | 120.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.01 ms | 5 | 172.60 | 120.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.13 ms | 5 | 170.92 | 121.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.49 | 111.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.43 ms | 5 | 181.38 | 114.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.20 ms | 5 | 185.10 | 112.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.19 ms | 5 | 185.28 | 111.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.07 ms | 5 | 187.31 | 110.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.07 ms | 5 | 187.35 | 110.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 133.05 us | 0 | 15585.47 | 1.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 139.11 us | 0 | 14906.62 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 151.40 us | 0 | 13696.17 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 144.73 us | 0 | 14327.07 | 1.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 223.10 us | 0 | 9294.32 | 2.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 186.95 us | 0 | 11091.62 | 1.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1247.55 | 16.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1230.82 | 16.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.52 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1225.51 | 16.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.62 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.49 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.91 | 116.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.06 ms | 5 | 172.00 | 120.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.87 ms | 5 | 174.70 | 118.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.86 ms | 5 | 174.86 | 118.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.81 ms | 5 | 175.53 | 118.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.60 | 117.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.76 us | 0 | 25997.99 | 797.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.87 us | 0 | 25961.86 | 798.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.68 us | 0 | 26025.08 | 796.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.39 us | 0 | 26119.16 | 793.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.24 us | 0 | 26167.28 | 792.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.12 us | 0 | 26206.97 | 791.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 80.63 us | 0 | 25718.43 | 806.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.32 us | 0 | 26819.46 | 773.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.77 us | 0 | 26664.95 | 777.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.81 us | 0 | 25981.71 | 798.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.11 us | 0 | 26211.27 | 791.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 80.20 us | 0 | 25854.39 | 802.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 728.67 us | 0 | 2845.72 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 737.56 us | 0 | 2811.45 | 7.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 728.08 us | 0 | 2848.05 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 747.83 us | 0 | 2772.84 | 7.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 728.91 us | 0 | 2844.81 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 752.31 us | 0 | 2756.32 | 7.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.01 us | 0 | 159434.11 | 130.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.13 us | 0 | 157964.50 | 131.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.94 us | 0 | 160197.78 | 129.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 13.14 us | 0 | 157820.23 | 131.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.56 us | 0 | 165148.14 | 125.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.39 us | 0 | 154815.59 | 133.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.37 ms | 4 | 247.71 | 83.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.38 ms | 4 | 247.33 | 83.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.40 ms | 4 | 246.82 | 84.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.33 | 84.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.84 ms | 4 | 234.58 | 88.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.54 ms | 4 | 242.83 | 85.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.33 | 118.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.22 | 118.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.97 | 117.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.81 ms | 5 | 175.53 | 118.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.06 ms | 5 | 171.97 | 120.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.98 ms | 5 | 173.05 | 119.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.15 ms | 5 | 186.00 | 111.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.19 ms | 5 | 185.32 | 111.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.08 ms | 5 | 187.21 | 110.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.16 ms | 5 | 185.73 | 111.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.08 ms | 5 | 187.09 | 110.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.22 ms | 5 | 184.78 | 112.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 138.16 us | 0 | 15009.12 | 1.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 166.99 us | 0 | 12417.51 | 1.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 162.51 us | 0 | 12759.52 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 122.31 us | 0 | 16953.09 | 1.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 228.73 us | 0 | 9065.83 | 2.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 196.45 us | 0 | 10555.36 | 1.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.49 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.02 | 16.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1257.67 | 16.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1262.73 | 16.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1258.71 | 16.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1214.60 | 17.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.87 ms | 5 | 174.62 | 118.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.74 | 117.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.86 ms | 5 | 174.88 | 118.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.22 | 118.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.96 ms | 5 | 173.41 | 119.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.88 | 117.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.73 us | 0 | 26006.47 | 797.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.87 us | 0 | 25961.54 | 798.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 80.23 us | 0 | 25846.34 | 802.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 82.81 us | 0 | 25041.06 | 828.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.13 us | 0 | 26204.65 | 791.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 87.42 us | 0 | 23718.62 | 874.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.52 us | 0 | 26749.23 | 775.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 80.24 us | 0 | 25841.51 | 802.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.92 us | 0 | 26611.57 | 779.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.55 us | 0 | 26066.62 | 795.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 78.62 us | 0 | 26375.64 | 786.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.82 us | 0 | 26308.38 | 788.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 765.57 us | 0 | 2708.58 | 7.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 732.42 us | 0 | 2831.14 | 7.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 758.27 us | 0 | 2734.65 | 7.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 738.09 us | 0 | 2809.42 | 7.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 757.52 us | 0 | 2737.35 | 7.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 751.57 us | 0 | 2759.01 | 7.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.71 us | 0 | 163185.65 | 127.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.91 us | 0 | 160632.12 | 129.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.06 us | 0 | 158823.53 | 130.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.60 us | 0 | 164597.56 | 125.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.57 us | 0 | 152807.66 | 135.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.58 us | 0 | 164819.97 | 125.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.80 | 84.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 244.08 | 84.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.96 ms | 4 | 231.51 | 89.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.90 ms | 4 | 232.88 | 89.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.52 ms | 4 | 243.52 | 85.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.63 ms | 4 | 240.34 | 86.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.81 ms | 5 | 175.60 | 118.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.86 ms | 5 | 174.78 | 118.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.82 ms | 5 | 175.43 | 118.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.76 ms | 5 | 176.36 | 117.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.00 ms | 5 | 172.82 | 119.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.16 ms | 5 | 170.49 | 121.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.48 ms | 5 | 180.67 | 114.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.32 ms | 5 | 183.17 | 113.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.17 ms | 5 | 185.65 | 111.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.30 ms | 5 | 183.53 | 112.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.16 ms | 5 | 185.73 | 111.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.19 ms | 5 | 185.29 | 111.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 147.38 us | 0 | 14069.75 | 1.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 162.94 us | 0 | 12726.16 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 179.15 us | 0 | 11574.85 | 1.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 145.56 us | 0 | 14245.67 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 226.42 us | 0 | 9158.20 | 2.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 198.76 us | 0 | 10432.47 | 1.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1254.31 | 16.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.90 | 16.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1219.96 | 17.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1219.38 | 17.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1272.44 | 16.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1221.96 | 16.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.55 | 116.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.30 | 116.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.88 ms | 5 | 174.55 | 118.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.60 ms | 5 | 178.73 | 116.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 178.03 | 116.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.63 | 116.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.08 us | 0 | 26221.88 | 790.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.75 us | 0 | 26001.25 | 797.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.57 us | 0 | 26061.38 | 795.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 78.95 us | 0 | 26263.73 | 789.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 82.26 us | 0 | 25208.49 | 822.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.70 us | 0 | 26017.57 | 797.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.35 us | 0 | 26464.84 | 783.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.60 us | 0 | 26721.99 | 775.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 80.05 us | 0 | 25902.52 | 800.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 78.15 us | 0 | 26533.59 | 781.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.81 us | 0 | 26649.53 | 778.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.62 us | 0 | 26713.39 | 776.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 730.56 us | 0 | 2838.36 | 7.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 733.14 us | 0 | 2828.37 | 7.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 723.86 us | 0 | 2864.63 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 768.98 us | 0 | 2696.57 | 7.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 750.82 us | 0 | 2761.78 | 7.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 728.26 us | 0 | 2847.33 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.66 us | 0 | 151789.77 | 136.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.54 us | 0 | 165345.67 | 125.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.19 us | 0 | 157162.35 | 131.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.48 us | 0 | 166193.80 | 124.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.12 us | 0 | 158048.78 | 131.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.93 us | 0 | 160383.63 | 129.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.76 ms | 4 | 236.63 | 87.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.85 ms | 4 | 234.32 | 88.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.42 ms | 4 | 246.31 | 84.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.55 ms | 4 | 242.64 | 85.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.41 | 84.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.49 ms | 4 | 244.13 | 84.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.78 ms | 5 | 176.07 | 117.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.86 ms | 5 | 174.84 | 118.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.78 ms | 5 | 175.97 | 117.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.63 | 117.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.07 ms | 5 | 171.86 | 120.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.98 ms | 5 | 173.09 | 119.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.15 ms | 5 | 185.96 | 111.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.14 ms | 5 | 186.22 | 111.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.20 ms | 5 | 185.16 | 111.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.22 ms | 5 | 184.74 | 112.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.46 | 111.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.20 ms | 5 | 185.11 | 112.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 160.15 us | 0 | 12947.94 | 1.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 144.30 us | 0 | 14369.96 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 149.29 us | 0 | 13889.37 | 1.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 233.02 us | 0 | 8898.65 | 2.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 219.16 us | 0 | 9461.49 | 2.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 214.88 us | 0 | 9649.99 | 2.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
