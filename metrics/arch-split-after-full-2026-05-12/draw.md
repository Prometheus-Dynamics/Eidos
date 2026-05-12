# Eidos draw Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1265.55 | 16.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.80 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1244.06 | 16.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1268.36 | 16.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1260.65 | 16.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.90 | 16.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.12 ms | 5 | 171.07 | 121.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.12 | 117.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.38 | 116.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.90 ms | 5 | 174.18 | 119.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.39 | 116.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.61 | 117.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.90 us | 0 | 26280.04 | 789.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.56 us | 0 | 26064.66 | 795.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.24 us | 0 | 26169.92 | 792.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.26 us | 0 | 26161.34 | 792.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.41 us | 0 | 26112.25 | 794.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.12 us | 0 | 26206.64 | 791.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.13 us | 0 | 26884.83 | 771.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.38 us | 0 | 26799.35 | 773.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.58 us | 0 | 26728.54 | 775.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 77.04 us | 0 | 26917.29 | 770.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.20 us | 0 | 26861.50 | 771.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.39 us | 0 | 26119.49 | 793.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 724.00 us | 0 | 2864.09 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 748.87 us | 0 | 2768.96 | 7.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 725.70 us | 0 | 2857.38 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 725.06 us | 0 | 2859.89 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 748.35 us | 0 | 2770.89 | 7.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 724.83 us | 0 | 2860.81 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.43 us | 0 | 166795.37 | 124.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.55 us | 0 | 165161.29 | 125.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.48 us | 0 | 166127.22 | 124.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.31 us | 0 | 168380.02 | 123.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.45 us | 0 | 166540.84 | 124.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.44 us | 0 | 166714.91 | 124.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 9.79 ms | 4 | 211.81 | 97.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 9.73 ms | 4 | 213.14 | 97.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.46 ms | 4 | 245.21 | 84.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.52 ms | 4 | 243.28 | 85.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 9.42 ms | 4 | 220.20 | 94.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.54 ms | 4 | 242.94 | 85.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.98 | 115.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.51 ms | 5 | 180.15 | 115.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.46 ms | 5 | 180.98 | 114.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.47 ms | 5 | 180.71 | 114.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.26 | 115.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.44 | 115.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.97 ms | 5 | 173.23 | 119.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.87 ms | 5 | 174.75 | 118.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 10.99 ms | 5 | 188.64 | 109.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.05 ms | 5 | 187.57 | 110.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.24 | 116.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.14 ms | 5 | 186.13 | 111.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 147.08 us | 0 | 14098.83 | 1.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 252.94 us | 0 | 8197.99 | 2.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 174.15 us | 0 | 11907.32 | 1.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 176.46 us | 0 | 11750.84 | 1.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 267.73 us | 0 | 7745.09 | 2.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 319.44 us | 0 | 6491.42 | 3.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1247.71 | 16.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1265.93 | 16.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.14 | 16.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.62 | 16.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1256.91 | 16.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1233.03 | 16.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.10 | 117.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.48 | 116.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.11 | 116.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 177.94 | 116.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.85 ms | 5 | 175.02 | 118.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.84 | 116.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 81.71 us | 0 | 25376.93 | 817.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 82.05 us | 0 | 25273.32 | 820.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 96.28 us | 0 | 21536.29 | 962.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 81.86 us | 0 | 25331.98 | 818.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 78.73 us | 0 | 26339.12 | 787.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.07 us | 0 | 26224.20 | 790.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.96 us | 0 | 26261.73 | 789.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.17 us | 0 | 26872.29 | 771.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.37 us | 0 | 26800.39 | 773.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 75.94 us | 0 | 27307.21 | 759.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.31 us | 0 | 26822.93 | 773.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.59 us | 0 | 26052.87 | 795.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 728.00 us | 0 | 2848.36 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 726.76 us | 0 | 2853.19 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 744.98 us | 0 | 2783.42 | 7.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 723.49 us | 0 | 2866.09 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 724.69 us | 0 | 2861.35 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 746.83 us | 0 | 2776.55 | 7.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.55 us | 0 | 165253.43 | 125.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.85 us | 0 | 161369.65 | 128.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.74 us | 0 | 162762.95 | 127.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.58 us | 0 | 164806.87 | 125.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.65 us | 0 | 163907.99 | 126.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.61 us | 0 | 164506.15 | 126.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.55 | 84.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.44 | 84.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.64 ms | 4 | 240.09 | 86.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.59 ms | 4 | 241.39 | 85.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.67 | 84.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.86 ms | 4 | 233.94 | 88.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.30 | 115.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.40 | 116.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.44 | 115.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.53 ms | 5 | 179.92 | 115.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.52 ms | 5 | 180.01 | 115.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.55 ms | 5 | 179.56 | 115.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.03 ms | 5 | 187.94 | 110.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.41 | 111.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.52 ms | 5 | 180.01 | 115.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.46 ms | 5 | 180.86 | 114.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.05 ms | 5 | 187.61 | 110.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.08 ms | 5 | 187.20 | 110.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 160.62 us | 0 | 12909.73 | 1.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 220.14 us | 0 | 9419.33 | 2.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 230.16 us | 0 | 9009.58 | 2.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 163.21 us | 0 | 12705.03 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 208.93 us | 0 | 9924.86 | 2.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 187.73 us | 0 | 11045.89 | 1.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1250.86 | 16.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1239.23 | 16.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.80 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.24 | 16.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1240.35 | 16.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1230.63 | 16.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.82 ms | 5 | 175.43 | 118.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.58 | 116.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.77 | 116.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.02 | 117.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.69 | 116.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.92 ms | 5 | 173.98 | 119.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.28 us | 0 | 26156.39 | 792.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 82.45 us | 0 | 25148.87 | 824.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 86.75 us | 0 | 23902.07 | 867.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.04 us | 0 | 26234.15 | 790.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 85.65 us | 0 | 24209.87 | 856.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.03 us | 0 | 26575.42 | 780.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 81.74 us | 0 | 25368.55 | 817.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 80.54 us | 0 | 25745.25 | 805.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 80.57 us | 0 | 25736.95 | 805.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 80.57 us | 0 | 25737.58 | 805.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.50 us | 0 | 25758.37 | 805.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 76.67 us | 0 | 27045.43 | 766.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 762.65 us | 0 | 2718.95 | 7.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 753.09 us | 0 | 2753.47 | 7.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 757.50 us | 0 | 2737.41 | 7.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 752.45 us | 0 | 2755.79 | 7.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 725.00 us | 0 | 2860.13 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 726.39 us | 0 | 2854.66 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.23 us | 0 | 156758.39 | 132.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.66 us | 0 | 163791.47 | 126.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.61 us | 0 | 152380.95 | 136.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.88 us | 0 | 160981.29 | 128.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.99 us | 0 | 159618.20 | 129.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.78 us | 0 | 162215.44 | 127.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1863.55 | 11.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.09 ms | 0 | 1896.03 | 10.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.12 ms | 0 | 1847.75 | 11.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.17 ms | 0 | 1777.21 | 11.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.10 ms | 0 | 1888.82 | 10.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.11 ms | 0 | 1871.90 | 11.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.49 ms | 5 | 180.44 | 114.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.51 ms | 5 | 180.12 | 115.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.50 ms | 5 | 180.33 | 114.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.55 ms | 5 | 179.46 | 115.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.66 | 116.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.40 | 115.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.03 ms | 5 | 187.96 | 110.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.46 | 111.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.49 | 111.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.17 ms | 5 | 185.66 | 111.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.48 | 110.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.14 ms | 5 | 186.11 | 111.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 134.55 us | 0 | 15411.83 | 1.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 160.02 us | 0 | 12958.46 | 1.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 152.50 us | 0 | 13597.29 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 222.63 us | 0 | 9313.98 | 2.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 185.06 us | 0 | 11205.20 | 1.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 195.19 us | 0 | 10623.55 | 1.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1268.20 | 16.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.26 | 16.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1252.62 | 16.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1243.33 | 16.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1262.43 | 16.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1270.60 | 16.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.20 | 115.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.38 | 116.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.78 | 116.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 178.01 | 116.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.79 | 116.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.74 | 116.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.95 us | 0 | 26264.72 | 789.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 78.76 us | 0 | 26329.09 | 787.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 78.10 us | 0 | 26550.92 | 780.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.10 us | 0 | 26216.24 | 790.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 81.74 us | 0 | 25369.17 | 817.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.03 us | 0 | 26238.80 | 790.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.86 us | 0 | 26633.44 | 778.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 76.75 us | 0 | 27017.94 | 767.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 76.91 us | 0 | 26960.68 | 769.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 77.45 us | 0 | 26772.37 | 774.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.63 us | 0 | 26711.67 | 776.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 80.11 us | 0 | 25883.76 | 801.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 726.93 us | 0 | 2852.52 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 748.32 us | 0 | 2771.02 | 7.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 731.27 us | 0 | 2835.61 | 7.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 724.09 us | 0 | 2863.74 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 753.76 us | 0 | 2751.00 | 7.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 753.63 us | 0 | 2751.49 | 7.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.06 us | 0 | 158714.12 | 130.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.64 us | 0 | 164011.71 | 126.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.43 us | 0 | 166795.37 | 124.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.63 us | 0 | 164180.52 | 126.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.65 us | 0 | 163972.80 | 126.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.47 us | 0 | 166313.76 | 124.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 9.71 ms | 4 | 213.63 | 97.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 9.24 ms | 4 | 224.47 | 92.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.41 ms | 4 | 246.62 | 84.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.42 ms | 4 | 246.37 | 84.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 9.34 ms | 4 | 221.93 | 93.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.43 ms | 4 | 245.87 | 84.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.51 ms | 5 | 180.09 | 115.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.58 ms | 5 | 179.05 | 115.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.50 ms | 5 | 180.35 | 114.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.53 ms | 5 | 179.78 | 115.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.36 | 116.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.18 | 115.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.16 ms | 5 | 185.84 | 111.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.09 ms | 5 | 186.96 | 110.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.35 | 115.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.48 ms | 5 | 180.67 | 114.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.48 | 111.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.07 ms | 5 | 187.37 | 110.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 141.25 us | 0 | 14680.04 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 176.27 us | 0 | 11763.70 | 1.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 149.46 us | 0 | 13873.85 | 1.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 212.29 us | 0 | 9767.91 | 2.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 200.59 us | 0 | 10337.76 | 2.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 187.42 us | 0 | 11063.98 | 1.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.70 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1260.05 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.79 | 16.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.24 | 16.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1235.64 | 16.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1235.30 | 16.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.43 | 116.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.08 | 116.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.09 | 117.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.36 | 116.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.19 | 116.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.17 | 117.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 80.98 us | 0 | 25607.27 | 809.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 78.94 us | 0 | 26267.05 | 789.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.00 us | 0 | 26247.44 | 790.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.84 us | 0 | 25972.92 | 798.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 81.14 us | 0 | 25555.51 | 811.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 81.97 us | 0 | 25297.99 | 819.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.27 us | 0 | 26837.51 | 772.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.48 us | 0 | 26763.38 | 774.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.11 us | 0 | 26892.50 | 771.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 91.40 us | 0 | 22686.84 | 914.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 97.69 us | 0 | 21226.98 | 976.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 94.40 us | 0 | 21967.03 | 943.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 756.84 us | 0 | 2739.80 | 7.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 744.44 us | 0 | 2785.45 | 7.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 744.78 us | 0 | 2784.18 | 7.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 728.88 us | 0 | 2844.92 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 753.23 us | 0 | 2752.96 | 7.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 726.94 us | 0 | 2852.49 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.43 us | 0 | 166875.91 | 124.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.25 us | 0 | 156462.69 | 132.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.96 us | 0 | 160024.70 | 129.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 13.06 us | 0 | 158774.89 | 130.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.07 us | 0 | 158617.00 | 130.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.47 us | 0 | 166247.09 | 124.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 9.77 ms | 4 | 212.28 | 97.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 9.51 ms | 4 | 218.00 | 95.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.51 | 84.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.43 ms | 4 | 245.85 | 84.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.78 ms | 4 | 236.12 | 87.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.25 | 84.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.08 | 117.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.93 | 115.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.53 ms | 5 | 179.91 | 115.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.48 ms | 5 | 180.55 | 114.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.44 | 115.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.20 | 115.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.42 | 115.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.98 ms | 5 | 173.15 | 119.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.10 ms | 5 | 186.77 | 111.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.05 ms | 5 | 187.71 | 110.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.50 ms | 5 | 180.24 | 115.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.16 ms | 5 | 185.80 | 111.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 133.71 us | 0 | 15508.31 | 1.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 270.30 us | 0 | 7671.45 | 2.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 208.69 us | 0 | 9936.32 | 2.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 131.77 us | 0 | 15736.15 | 1.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 215.85 us | 0 | 9606.85 | 2.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 295.28 us | 0 | 7022.49 | 2.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.61 | 16.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1256.73 | 16.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.63 | 16.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1229.08 | 16.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1249.50 | 16.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.11 | 16.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.82 ms | 5 | 175.45 | 118.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.40 | 116.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.57 | 116.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.35 | 116.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.12 | 117.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.67 | 116.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.37 us | 0 | 26124.42 | 793.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.54 us | 0 | 26070.23 | 795.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.53 us | 0 | 26073.84 | 795.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 81.25 us | 0 | 25519.66 | 812.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.35 us | 0 | 26132.33 | 793.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.44 us | 0 | 26102.06 | 794.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.95 us | 0 | 25937.51 | 799.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.40 us | 0 | 26790.35 | 774.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 80.63 us | 0 | 25717.16 | 806.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 78.09 us | 0 | 26554.32 | 780.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.24 us | 0 | 26846.89 | 772.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.38 us | 0 | 26796.58 | 773.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 729.35 us | 0 | 2843.06 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 742.33 us | 0 | 2793.36 | 7.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 727.15 us | 0 | 2851.67 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 756.66 us | 0 | 2740.45 | 7.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 724.78 us | 0 | 2861.00 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 750.60 us | 0 | 2762.58 | 7.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.06 us | 0 | 158787.04 | 130.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.03 us | 0 | 159201.54 | 130.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.56 us | 0 | 165082.40 | 125.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.86 us | 0 | 161194.03 | 128.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.70 us | 0 | 163224.18 | 127.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.56 us | 0 | 165082.40 | 125.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 9.74 ms | 4 | 212.85 | 97.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 9.81 ms | 4 | 211.48 | 98.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.51 ms | 4 | 243.66 | 85.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.51 ms | 4 | 243.78 | 85.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 9.37 ms | 4 | 221.37 | 93.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.43 ms | 4 | 246.05 | 84.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.53 ms | 5 | 179.85 | 115.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.84 ms | 5 | 175.21 | 118.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.94 | 115.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.25 | 115.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.40 | 116.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.61 ms | 6 | 164.49 | 126.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.19 ms | 5 | 185.24 | 111.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.15 ms | 5 | 186.04 | 111.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.55 ms | 5 | 179.46 | 115.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.55 | 111.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.25 ms | 5 | 184.29 | 112.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.21 ms | 5 | 185.05 | 112.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 152.10 us | 0 | 13632.78 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 224.08 us | 0 | 9253.71 | 2.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 160.14 us | 0 | 12948.51 | 1.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 140.60 us | 0 | 14748.01 | 1.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 226.23 us | 0 | 9165.97 | 2.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 202.42 us | 0 | 10244.00 | 2.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1243.50 | 16.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1268.10 | 16.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1254.94 | 16.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1260.17 | 16.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1265.52 | 16.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.42 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.55 | 116.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.36 | 116.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.27 | 116.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.01 | 117.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.19 | 117.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.80 ms | 5 | 175.74 | 117.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 80.31 us | 0 | 25819.95 | 803.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.83 us | 0 | 25975.52 | 798.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.37 us | 0 | 26124.75 | 793.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.82 us | 0 | 25978.45 | 798.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.38 us | 0 | 26123.44 | 793.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 82.61 us | 0 | 25101.08 | 826.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 81.08 us | 0 | 25573.16 | 810.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 76.94 us | 0 | 26949.12 | 769.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 80.44 us | 0 | 25776.62 | 804.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 77.56 us | 0 | 26735.09 | 775.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.55 us | 0 | 26740.60 | 775.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.64 us | 0 | 26708.23 | 776.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 725.10 us | 0 | 2859.73 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 756.57 us | 0 | 2740.78 | 7.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 724.86 us | 0 | 2860.69 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 726.92 us | 0 | 2852.56 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 741.34 us | 0 | 2797.10 | 7.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 726.09 us | 0 | 2855.84 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.62 us | 0 | 164362.71 | 126.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.87 us | 0 | 161081.33 | 128.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.27 us | 0 | 156297.58 | 132.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 13.15 us | 0 | 157652.25 | 131.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.15 us | 0 | 157640.26 | 131.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.63 us | 0 | 164128.54 | 126.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 9.73 ms | 4 | 213.11 | 97.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 244.03 | 84.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.43 ms | 4 | 246.05 | 84.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 243.89 | 85.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 9.36 ms | 4 | 221.52 | 93.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.53 ms | 4 | 243.05 | 85.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.60 ms | 5 | 178.72 | 116.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.53 ms | 5 | 179.85 | 115.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.96 | 115.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.29 | 115.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.96 | 115.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.22 | 116.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.18 ms | 5 | 185.45 | 111.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.07 ms | 5 | 187.27 | 110.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.49 | 111.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.28 ms | 5 | 183.89 | 112.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.55 | 110.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.16 ms | 5 | 185.88 | 111.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 133.93 us | 0 | 15482.83 | 1.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 152.71 us | 0 | 13579.03 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 146.22 us | 0 | 14181.47 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 170.35 us | 0 | 12172.37 | 1.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 205.35 us | 0 | 10098.08 | 2.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 222.84 us | 0 | 9305.37 | 2.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
