# Eidos draw Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.63 ms | 0 | 1268.91 | 16.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1212.61 | 17.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1208.38 | 17.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1219.32 | 17.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.83 | 16.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1228.94 | 16.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.22 | 117.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.94 | 117.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.18 | 117.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.19 | 117.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.43 | 116.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.37 | 116.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 80.62 us | 0 | 25719.71 | 806.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.36 us | 0 | 26128.37 | 793.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 78.89 us | 0 | 26284.37 | 788.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 83.50 us | 0 | 24835.02 | 834.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.19 us | 0 | 26186.45 | 791.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 81.22 us | 0 | 25532.23 | 812.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.62 us | 0 | 26713.39 | 776.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.61 us | 0 | 26718.55 | 776.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.44 us | 0 | 26778.59 | 774.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.80 us | 0 | 25985.94 | 797.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 82.00 us | 0 | 25286.57 | 820.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.77 us | 0 | 26323.74 | 787.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 750.71 us | 0 | 2762.20 | 7.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 728.07 us | 0 | 2848.07 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 762.87 us | 0 | 2718.15 | 7.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 725.82 us | 0 | 2856.90 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 723.45 us | 0 | 2866.26 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 724.96 us | 0 | 2860.31 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.59 us | 0 | 164767.58 | 125.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.45 us | 0 | 166621.13 | 124.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.76 us | 0 | 162456.91 | 127.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.87 us | 0 | 161168.97 | 128.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.84 us | 0 | 161495.33 | 128.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.70 us | 0 | 163327.03 | 126.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.68 | 84.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.40 ms | 4 | 246.80 | 84.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.62 | 84.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.42 ms | 4 | 246.35 | 84.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.85 ms | 4 | 234.26 | 88.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.60 | 84.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.45 ms | 5 | 181.03 | 114.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.52 ms | 5 | 180.07 | 115.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.52 ms | 5 | 179.93 | 115.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.48 ms | 5 | 180.65 | 114.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.26 | 115.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.43 | 115.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.52 ms | 5 | 180.02 | 115.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.45 ms | 5 | 181.16 | 114.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.07 ms | 5 | 187.40 | 110.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.04 ms | 5 | 187.84 | 110.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.09 ms | 5 | 186.93 | 110.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.47 | 110.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 143.51 us | 0 | 14449.07 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 148.96 us | 0 | 13920.80 | 1.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 184.88 us | 0 | 11216.23 | 1.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 156.66 us | 0 | 13236.39 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 203.68 us | 0 | 10180.68 | 2.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 187.34 us | 0 | 11068.94 | 1.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.26 | 16.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1230.39 | 16.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.83 | 16.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1262.15 | 16.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.90 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1260.86 | 16.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.13 | 117.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.95 ms | 5 | 173.46 | 119.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.18 | 116.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.87 ms | 5 | 174.64 | 118.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.44 | 116.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.20 | 117.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 80.28 us | 0 | 25829.92 | 802.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.18 us | 0 | 26188.10 | 791.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 78.77 us | 0 | 26323.74 | 787.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.25 us | 0 | 26164.31 | 792.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.32 us | 0 | 25817.38 | 803.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 80.29 us | 0 | 25826.06 | 802.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.27 us | 0 | 26834.73 | 772.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.82 us | 0 | 26645.76 | 778.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 81.09 us | 0 | 25572.53 | 810.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 80.44 us | 0 | 25777.26 | 804.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.34 us | 0 | 26811.83 | 773.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.42 us | 0 | 26782.05 | 774.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 740.63 us | 0 | 2799.79 | 7.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 726.27 us | 0 | 2855.12 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 722.50 us | 0 | 2870.03 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 723.49 us | 0 | 2866.12 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 723.70 us | 0 | 2865.26 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 747.57 us | 0 | 2773.78 | 7.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.40 us | 0 | 167266.27 | 123.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.70 us | 0 | 163327.03 | 126.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.52 us | 0 | 165623.00 | 125.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.68 us | 0 | 163494.44 | 126.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.12 us | 0 | 158024.69 | 131.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.03 us | 0 | 159103.81 | 130.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 9.26 ms | 4 | 223.82 | 92.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 9.28 ms | 4 | 223.54 | 92.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.42 ms | 4 | 246.39 | 84.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.43 ms | 4 | 246.09 | 84.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.85 ms | 4 | 234.24 | 88.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.55 ms | 4 | 242.62 | 85.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.55 ms | 5 | 179.52 | 115.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.73 | 116.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.50 ms | 5 | 180.30 | 115.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.32 | 116.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.99 ms | 5 | 172.88 | 119.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.97 | 115.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.11 ms | 5 | 186.64 | 111.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.23 ms | 5 | 184.66 | 112.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.46 ms | 5 | 180.88 | 114.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.27 | 115.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.07 ms | 5 | 187.40 | 110.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.44 | 110.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 143.82 us | 0 | 14417.62 | 1.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 156.31 us | 0 | 13266.12 | 1.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 152.88 us | 0 | 13563.93 | 1.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 158.66 us | 0 | 13069.87 | 1.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 202.96 us | 0 | 10216.59 | 2.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 186.99 us | 0 | 11089.42 | 1.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1261.52 | 16.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1262.38 | 16.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.49 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1262.25 | 16.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1261.93 | 16.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1261.85 | 16.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.31 | 116.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.19 | 117.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.09 | 116.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.91 | 116.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.62 | 116.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.80 ms | 5 | 175.73 | 118.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.33 us | 0 | 26139.24 | 793.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.27 us | 0 | 26160.35 | 792.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 78.21 us | 0 | 26514.59 | 782.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.12 us | 0 | 26206.64 | 791.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 78.28 us | 0 | 26491.22 | 782.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.86 us | 0 | 26295.70 | 788.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.42 us | 0 | 26441.22 | 784.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.52 us | 0 | 26748.54 | 775.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 80.55 us | 0 | 25742.38 | 805.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 77.54 us | 0 | 26743.71 | 775.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.45 us | 0 | 25775.34 | 804.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.67 us | 0 | 26696.54 | 776.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 727.44 us | 0 | 2850.54 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 729.90 us | 0 | 2840.93 | 7.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 734.61 us | 0 | 2822.72 | 7.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 741.67 us | 0 | 2795.85 | 7.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 739.91 us | 0 | 2802.52 | 7.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 724.81 us | 0 | 2860.88 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.52 us | 0 | 165689.17 | 125.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.14 us | 0 | 157832.24 | 131.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.82 us | 0 | 161785.13 | 128.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.93 us | 0 | 160321.63 | 129.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.93 us | 0 | 160396.04 | 129.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.71 us | 0 | 163121.46 | 127.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 888.78 us | 0 | 2333.07 | 8.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 884.60 us | 0 | 2344.11 | 8.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 900.50 us | 0 | 2302.71 | 9.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 897.36 us | 0 | 2310.78 | 8.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 885.32 us | 0 | 2342.19 | 8.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.08 ms | 0 | 1913.61 | 10.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.47 ms | 5 | 180.77 | 114.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.46 ms | 5 | 180.95 | 114.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.51 ms | 5 | 180.12 | 115.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.50 ms | 5 | 180.36 | 114.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.15 | 115.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.54 ms | 5 | 179.74 | 115.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.56 | 110.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.20 ms | 5 | 185.14 | 112.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.49 ms | 5 | 180.42 | 114.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.42 ms | 5 | 181.53 | 114.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.16 ms | 5 | 185.80 | 111.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.53 | 110.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 133.65 us | 0 | 15515.04 | 1.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 156.62 us | 0 | 13239.27 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 149.87 us | 0 | 13835.71 | 1.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 206.23 us | 0 | 10054.84 | 2.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 210.48 us | 0 | 9851.86 | 2.10 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 227.30 us | 0 | 9122.67 | 2.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1256.28 | 16.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1257.48 | 16.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.96 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1260.42 | 16.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1215.94 | 17.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1219.76 | 17.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.12 | 117.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.12 | 117.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.30 | 116.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.79 | 116.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.34 | 116.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.66 | 116.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.35 us | 0 | 26465.52 | 783.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.61 us | 0 | 26047.63 | 796.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.17 us | 0 | 26190.09 | 791.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 78.84 us | 0 | 26301.70 | 788.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.44 us | 0 | 26104.03 | 794.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 83.31 us | 0 | 24889.57 | 833.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 81.17 us | 0 | 25547.64 | 811.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 81.50 us | 0 | 25441.38 | 815.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.70 us | 0 | 26688.63 | 776.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 77.82 us | 0 | 26647.48 | 778.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.24 us | 0 | 25842.15 | 802.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.01 us | 0 | 26246.11 | 790.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 728.26 us | 0 | 2847.33 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 748.35 us | 0 | 2770.89 | 7.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 728.11 us | 0 | 2847.94 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 754.30 us | 0 | 2749.02 | 7.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 722.47 us | 0 | 2870.14 | 7.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 734.24 us | 0 | 2824.15 | 7.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.79 us | 0 | 162126.66 | 127.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.84 us | 0 | 161507.91 | 128.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.58 us | 0 | 164806.87 | 125.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.59 us | 0 | 164675.98 | 125.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.73 us | 0 | 162929.21 | 127.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.37 us | 0 | 155047.11 | 133.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.71 | 84.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.81 | 84.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.52 ms | 4 | 243.28 | 85.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.62 ms | 4 | 240.50 | 86.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.54 ms | 4 | 242.75 | 85.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.41 ms | 4 | 246.48 | 84.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 178.04 | 116.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.32 | 115.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.55 ms | 5 | 179.47 | 115.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.49 ms | 5 | 180.50 | 114.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.21 | 116.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.16 | 115.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.50 ms | 5 | 180.26 | 115.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.18 ms | 5 | 185.43 | 111.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.44 | 110.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.13 ms | 5 | 186.26 | 111.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.47 ms | 5 | 180.83 | 114.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.31 ms | 5 | 183.39 | 113.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 149.42 us | 0 | 13877.38 | 1.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 154.52 us | 0 | 13419.54 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 151.94 us | 0 | 13647.22 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 179.07 us | 0 | 11579.51 | 1.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 178.04 us | 0 | 11646.56 | 1.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 186.40 us | 0 | 11124.52 | 1.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1260.42 | 16.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1254.46 | 16.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.54 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1205.31 | 17.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1262.52 | 16.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1247.27 | 16.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.62 | 117.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.55 | 116.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.06 | 117.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.87 | 116.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.17 | 117.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.80 | 116.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.81 us | 0 | 26311.72 | 788.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 82.37 us | 0 | 25173.60 | 823.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 78.97 us | 0 | 26258.41 | 789.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 82.00 us | 0 | 25286.88 | 820.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.13 us | 0 | 26205.64 | 791.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.22 us | 0 | 26176.20 | 792.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.00 us | 0 | 26929.52 | 770.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 106.35 us | 0 | 19497.15 | 1.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 78.15 us | 0 | 26533.93 | 781.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 80.18 us | 0 | 25862.13 | 801.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 78.45 us | 0 | 26433.47 | 784.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.21 us | 0 | 26855.23 | 772.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 726.24 us | 0 | 2855.25 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 825.61 us | 0 | 2511.61 | 8.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 723.25 us | 0 | 2867.07 | 7.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 727.00 us | 0 | 2852.26 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 725.42 us | 0 | 2858.48 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 723.73 us | 0 | 2865.15 | 7.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.47 us | 0 | 166327.10 | 124.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.78 us | 0 | 162228.13 | 127.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.55 us | 0 | 165227.09 | 125.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.55 us | 0 | 165227.09 | 125.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.53 us | 0 | 165556.89 | 125.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.71 us | 0 | 151214.18 | 137.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.60 ms | 4 | 241.13 | 85.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.64 ms | 4 | 240.11 | 86.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.58 ms | 4 | 241.77 | 85.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.46 ms | 4 | 245.16 | 84.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.80 | 84.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.43 ms | 4 | 245.90 | 84.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.86 ms | 5 | 174.78 | 118.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.58 ms | 5 | 179.07 | 115.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.51 ms | 5 | 180.22 | 115.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.51 ms | 5 | 180.14 | 115.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.42 | 116.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.55 ms | 5 | 179.55 | 115.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.47 ms | 5 | 180.78 | 114.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.47 ms | 5 | 180.75 | 114.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.08 ms | 5 | 187.19 | 110.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.16 ms | 5 | 185.83 | 111.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.13 ms | 5 | 186.25 | 111.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.14 ms | 5 | 186.12 | 111.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 132.90 us | 0 | 15602.94 | 1.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 227.91 us | 0 | 9098.41 | 2.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 169.43 us | 0 | 12238.75 | 1.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 238.37 us | 0 | 8699.01 | 2.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 227.72 us | 0 | 9105.88 | 2.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 223.37 us | 0 | 9283.09 | 2.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.88 | 16.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1233.94 | 16.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1249.89 | 16.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1261.09 | 16.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1255.75 | 16.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1261.08 | 16.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.01 ms | 5 | 172.72 | 120.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.49 | 116.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.79 | 117.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.84 ms | 5 | 175.18 | 118.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.14 | 116.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.72 | 117.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.30 us | 0 | 26149.79 | 792.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 82.41 us | 0 | 25163.52 | 824.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.70 us | 0 | 26017.57 | 797.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 81.70 us | 0 | 25380.35 | 817.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 82.55 us | 0 | 25120.54 | 825.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 82.19 us | 0 | 25230.27 | 821.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.11 us | 0 | 26548.20 | 781.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 80.94 us | 0 | 25617.71 | 809.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.59 us | 0 | 26723.37 | 775.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 77.50 us | 0 | 26756.47 | 774.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.78 us | 0 | 26659.47 | 777.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.14 us | 0 | 26880.65 | 771.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 748.59 us | 0 | 2770.02 | 7.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 747.94 us | 0 | 2772.42 | 7.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 729.80 us | 0 | 2841.34 | 7.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 730.13 us | 0 | 2840.03 | 7.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 726.94 us | 0 | 2852.52 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 729.44 us | 0 | 2842.73 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.70 us | 0 | 163301.31 | 126.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.71 us | 0 | 151280.37 | 137.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.56 us | 0 | 165095.54 | 125.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.42 us | 0 | 166916.20 | 124.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.15 us | 0 | 157652.25 | 131.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.53 us | 0 | 165477.62 | 125.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.86 ms | 4 | 234.10 | 88.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.85 ms | 4 | 234.33 | 88.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.37 | 84.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.46 ms | 4 | 245.19 | 84.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.42 ms | 4 | 246.26 | 84.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.69 ms | 4 | 238.53 | 86.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.47 ms | 5 | 180.79 | 114.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.49 ms | 5 | 180.44 | 114.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.49 ms | 5 | 180.41 | 114.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.49 ms | 5 | 180.43 | 114.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.58 | 116.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.58 ms | 5 | 179.13 | 115.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.95 | 115.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.53 ms | 5 | 179.85 | 115.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.10 ms | 5 | 186.79 | 111.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.55 | 111.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.19 ms | 5 | 185.30 | 111.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.08 ms | 5 | 187.23 | 110.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 147.91 us | 0 | 14019.72 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 203.91 us | 0 | 10169.29 | 2.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 148.44 us | 0 | 13969.37 | 1.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 130.61 us | 0 | 15876.76 | 1.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 188.14 us | 0 | 11021.58 | 1.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 194.64 us | 0 | 10653.35 | 1.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.45 | 16.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.50 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1264.05 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1260.60 | 16.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.09 | 16.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1240.30 | 16.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.27 | 116.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.23 | 116.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.91 | 116.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.81 ms | 5 | 175.57 | 118.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.37 | 116.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.35 | 116.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.76 us | 0 | 25997.67 | 797.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.31 us | 0 | 26146.49 | 793.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 78.85 us | 0 | 26298.03 | 788.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 78.55 us | 0 | 26398.14 | 785.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.47 us | 0 | 26091.55 | 794.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.46 us | 0 | 26428.42 | 784.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.79 us | 0 | 26657.41 | 777.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.00 us | 0 | 26928.12 | 770.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.58 us | 0 | 26729.92 | 775.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 76.99 us | 0 | 26933.37 | 769.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.56 us | 0 | 26736.81 | 775.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.14 us | 0 | 26881.00 | 771.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 727.14 us | 0 | 2851.74 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 727.35 us | 0 | 2850.89 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 725.76 us | 0 | 2857.13 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 726.64 us | 0 | 2853.69 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 726.40 us | 0 | 2854.63 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 725.80 us | 0 | 2857.00 | 7.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.55 us | 0 | 165213.93 | 125.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.59 us | 0 | 164649.83 | 125.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.27 us | 0 | 168956.25 | 122.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.31 us | 0 | 168503.17 | 123.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.83 us | 0 | 161659.00 | 128.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.78 us | 0 | 150511.72 | 137.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.44 ms | 4 | 245.76 | 84.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.47 | 84.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.52 | 84.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.52 ms | 4 | 243.40 | 85.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.60 | 84.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.47 ms | 4 | 244.69 | 84.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.80 ms | 5 | 175.68 | 118.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.54 ms | 5 | 179.62 | 115.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.23 | 115.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.48 ms | 5 | 180.59 | 114.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.15 | 115.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.53 ms | 5 | 179.77 | 115.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.47 ms | 5 | 180.73 | 114.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.48 ms | 5 | 180.56 | 114.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.11 ms | 5 | 186.68 | 111.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.11 ms | 5 | 186.67 | 111.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.50 ms | 5 | 180.26 | 115.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.08 ms | 5 | 187.12 | 110.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 157.43 us | 0 | 13171.57 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 151.39 us | 0 | 13697.07 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 160.32 us | 0 | 12934.29 | 1.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 176.87 us | 0 | 11723.60 | 1.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 205.50 us | 0 | 10090.56 | 2.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 204.51 us | 0 | 10139.26 | 2.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
