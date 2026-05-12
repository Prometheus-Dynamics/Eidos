# Eidos draw Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1255.88 | 16.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1262.51 | 16.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1255.57 | 16.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1260.58 | 16.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1258.93 | 16.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1229.95 | 16.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.84 ms | 5 | 175.14 | 118.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.64 ms | 5 | 178.18 | 116.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.81 ms | 5 | 175.60 | 118.09 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.80 ms | 5 | 175.76 | 117.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.92 ms | 5 | 173.99 | 119.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.22 | 118.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 82.81 us | 0 | 25041.06 | 828.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 80.08 us | 0 | 25895.08 | 800.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 83.10 us | 0 | 24952.77 | 831.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 82.26 us | 0 | 25208.49 | 822.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.61 us | 0 | 26046.65 | 796.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.47 us | 0 | 26091.22 | 794.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 80.26 us | 0 | 25835.07 | 802.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.73 us | 0 | 26675.24 | 777.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 76.86 us | 0 | 26979.27 | 768.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 80.82 us | 0 | 25657.97 | 808.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.64 us | 0 | 26038.15 | 796.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.91 us | 0 | 25949.84 | 799.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 733.30 us | 0 | 2827.76 | 7.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 733.92 us | 0 | 2825.39 | 7.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 733.49 us | 0 | 2827.02 | 7.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 784.74 us | 0 | 2642.40 | 7.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 736.23 us | 0 | 2816.53 | 7.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 735.00 us | 0 | 2821.24 | 7.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.40 us | 0 | 154757.82 | 133.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.01 us | 0 | 159434.11 | 130.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.37 us | 0 | 167685.59 | 123.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.63 us | 0 | 164180.52 | 126.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.50 us | 0 | 165914.55 | 124.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.53 us | 0 | 165543.67 | 125.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.42 ms | 4 | 246.23 | 84.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.49 ms | 4 | 244.16 | 84.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.54 ms | 4 | 242.93 | 85.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.50 ms | 4 | 243.99 | 84.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 9.34 ms | 4 | 222.07 | 93.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.57 ms | 4 | 241.97 | 85.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.46 | 116.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.50 ms | 5 | 180.34 | 114.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.54 ms | 5 | 179.68 | 115.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.19 | 115.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.58 ms | 5 | 179.08 | 115.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.56 | 116.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.45 | 110.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.13 ms | 5 | 186.29 | 111.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.03 ms | 5 | 187.92 | 110.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.15 ms | 5 | 185.93 | 111.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.15 ms | 5 | 186.04 | 111.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.15 ms | 5 | 186.06 | 111.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 152.09 us | 0 | 13634.12 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 162.64 us | 0 | 12749.40 | 1.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 157.06 us | 0 | 13202.18 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 138.69 us | 0 | 14950.79 | 1.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 217.12 us | 0 | 9550.61 | 2.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 195.39 us | 0 | 10612.78 | 1.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1243.07 | 16.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.71 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.97 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1228.63 | 16.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.28 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.19 | 16.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.87 ms | 5 | 174.69 | 118.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.03 | 117.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.91 ms | 5 | 174.04 | 119.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.76 ms | 5 | 176.29 | 117.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.27 | 116.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.79 ms | 5 | 175.95 | 117.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.34 us | 0 | 26136.61 | 793.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.22 us | 0 | 26173.56 | 792.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 81.48 us | 0 | 25449.81 | 814.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 81.89 us | 0 | 25322.39 | 818.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.22 us | 0 | 25848.92 | 802.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.26 us | 0 | 26163.32 | 792.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 80.09 us | 0 | 25891.52 | 800.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.47 us | 0 | 26767.53 | 774.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.69 us | 0 | 26690.35 | 776.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.02 us | 0 | 26241.46 | 790.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.42 us | 0 | 26782.74 | 774.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.55 us | 0 | 26740.60 | 775.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 730.14 us | 0 | 2839.99 | 7.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 740.92 us | 0 | 2798.68 | 7.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 735.27 us | 0 | 2820.18 | 7.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 750.94 us | 0 | 2761.33 | 7.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 751.50 us | 0 | 2759.28 | 7.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 728.94 us | 0 | 2844.69 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.29 us | 0 | 156085.81 | 132.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.51 us | 0 | 153463.59 | 135.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.75 us | 0 | 162597.04 | 127.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 13.06 us | 0 | 158811.37 | 130.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.29 us | 0 | 156085.81 | 132.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.73 us | 0 | 162865.22 | 127.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 9.38 ms | 4 | 221.11 | 93.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 9.35 ms | 4 | 221.78 | 93.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.55 ms | 4 | 242.41 | 85.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.53 | 84.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 9.16 ms | 4 | 226.32 | 91.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.58 ms | 4 | 241.57 | 85.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.93 | 117.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.13 | 117.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.96 | 117.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.87 ms | 5 | 174.70 | 118.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.53 ms | 5 | 179.80 | 115.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.66 | 116.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.34 ms | 5 | 182.90 | 113.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.29 ms | 5 | 183.71 | 112.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.28 ms | 5 | 183.84 | 112.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.25 ms | 5 | 184.27 | 112.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.40 ms | 5 | 181.91 | 113.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.43 ms | 5 | 181.45 | 114.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 192.75 us | 0 | 10758.20 | 1.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 130.09 us | 0 | 15939.86 | 1.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 167.41 us | 0 | 12386.28 | 1.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 151.24 us | 0 | 13710.39 | 1.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 360.40 us | 0 | 5753.65 | 3.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 190.19 us | 0 | 10903.01 | 1.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.68 ms | 0 | 1237.88 | 16.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1241.16 | 16.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1254.98 | 16.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1254.34 | 16.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1216.38 | 17.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1225.24 | 16.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.76 | 117.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.88 ms | 5 | 174.60 | 118.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 14.84 ms | 7 | 139.71 | 148.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.10 ms | 5 | 171.37 | 121.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.11 | 117.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.10 | 117.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 82.46 us | 0 | 25146.13 | 824.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.70 us | 0 | 26018.22 | 796.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.87 us | 0 | 25963.49 | 798.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 83.37 us | 0 | 24871.06 | 833.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 78.91 us | 0 | 26277.04 | 789.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.14 us | 0 | 26202.33 | 791.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 80.23 us | 0 | 25845.69 | 802.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 78.18 us | 0 | 26523.07 | 781.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 78.28 us | 0 | 26489.86 | 782.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 78.53 us | 0 | 26406.20 | 785.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 78.65 us | 0 | 26364.24 | 786.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 81.64 us | 0 | 25399.94 | 816.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 729.01 us | 0 | 2844.42 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 724.92 us | 0 | 2860.45 | 7.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 762.40 us | 0 | 2719.85 | 7.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 731.80 us | 0 | 2833.54 | 7.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 751.20 us | 0 | 2760.37 | 7.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 734.32 us | 0 | 2823.82 | 7.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.23 us | 0 | 156687.32 | 132.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.72 us | 0 | 163031.68 | 127.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.51 us | 0 | 165742.15 | 125.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 13.07 us | 0 | 158629.13 | 130.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 13.37 us | 0 | 155093.49 | 133.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.02 us | 0 | 159323.86 | 130.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 899.47 us | 0 | 2305.35 | 8.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 918.24 us | 0 | 2258.23 | 9.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.07 ms | 0 | 1943.63 | 10.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 921.32 us | 0 | 2250.69 | 9.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 886.72 us | 0 | 2338.52 | 8.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 895.95 us | 0 | 2314.41 | 8.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.71 ms | 5 | 177.05 | 117.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.33 | 116.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.60 ms | 5 | 178.80 | 115.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.37 | 115.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.15 | 115.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.55 ms | 5 | 179.51 | 115.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.17 ms | 5 | 185.67 | 111.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.24 ms | 5 | 184.56 | 112.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.11 ms | 5 | 186.68 | 111.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.19 ms | 5 | 185.29 | 111.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.53 | 110.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.10 ms | 5 | 186.89 | 110.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 157.08 us | 0 | 13201.00 | 1.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 155.23 us | 0 | 13358.24 | 1.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 160.23 us | 0 | 12941.40 | 1.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 152.16 us | 0 | 13627.49 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 177.24 us | 0 | 11699.46 | 1.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 286.86 us | 0 | 7228.54 | 2.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1266.18 | 16.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1265.27 | 16.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1246.27 | 16.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1207.42 | 17.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1267.08 | 16.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.15 | 16.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.77 ms | 5 | 176.14 | 117.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.78 | 116.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.72 | 116.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.84 ms | 5 | 175.08 | 118.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.94 ms | 5 | 173.68 | 119.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.05 ms | 5 | 172.06 | 120.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 78.24 us | 0 | 26503.07 | 782.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.62 us | 0 | 26044.36 | 796.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 78.56 us | 0 | 26394.78 | 785.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 82.56 us | 0 | 25114.76 | 825.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 79.14 us | 0 | 26202.99 | 791.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.76 us | 0 | 25999.30 | 797.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.87 us | 0 | 25960.89 | 798.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 77.05 us | 0 | 26912.74 | 770.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.37 us | 0 | 26801.78 | 773.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 76.94 us | 0 | 26951.22 | 769.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.12 us | 0 | 25882.47 | 801.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 81.34 us | 0 | 25493.31 | 813.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 755.64 us | 0 | 2744.15 | 7.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 727.42 us | 0 | 2850.61 | 7.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 753.15 us | 0 | 2753.25 | 7.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 728.24 us | 0 | 2847.42 | 7.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 748.67 us | 0 | 2769.72 | 7.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 740.08 us | 0 | 2801.87 | 7.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.15 us | 0 | 157628.28 | 131.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.47 us | 0 | 166273.76 | 124.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.76 us | 0 | 162469.64 | 127.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.79 us | 0 | 162164.70 | 127.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.62 us | 0 | 164271.57 | 126.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 13.57 us | 0 | 152751.38 | 135.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.59 ms | 4 | 241.35 | 85.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.55 ms | 4 | 242.58 | 85.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.53 ms | 4 | 243.15 | 85.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.75 ms | 4 | 236.91 | 87.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.64 ms | 4 | 239.88 | 86.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.51 ms | 4 | 243.81 | 85.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.98 | 115.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.76 ms | 5 | 176.37 | 117.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.58 ms | 5 | 179.12 | 115.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.74 | 116.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.55 ms | 5 | 179.61 | 115.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.47 ms | 5 | 180.86 | 114.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.02 ms | 5 | 188.17 | 110.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.07 ms | 5 | 187.24 | 110.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.51 | 111.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.16 ms | 5 | 185.78 | 111.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.12 ms | 5 | 186.52 | 111.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.05 ms | 5 | 187.72 | 110.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 156.29 us | 0 | 13267.39 | 1.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 154.22 us | 0 | 13446.08 | 1.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 134.50 us | 0 | 15416.87 | 1.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 194.28 us | 0 | 10673.42 | 1.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 246.41 us | 0 | 8415.07 | 2.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 193.68 us | 0 | 10706.26 | 1.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.66 ms | 0 | 1247.45 | 16.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1261.25 | 16.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1257.32 | 16.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1256.73 | 16.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1257.96 | 16.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1190.89 | 17.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.20 | 117.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.88 ms | 5 | 174.61 | 118.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.69 ms | 6 | 151.47 | 136.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.10 ms | 5 | 171.41 | 120.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.22 ms | 5 | 169.63 | 122.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.74 ms | 5 | 176.67 | 117.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.49 us | 0 | 26084.99 | 794.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 81.38 us | 0 | 25479.52 | 813.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 82.10 us | 0 | 25255.77 | 821.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.47 us | 0 | 26092.87 | 794.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.12 us | 0 | 25882.15 | 801.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.95 us | 0 | 25937.51 | 799.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.98 us | 0 | 26591.43 | 779.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 78.01 us | 0 | 26579.84 | 780.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 78.53 us | 0 | 26405.87 | 785.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 80.22 us | 0 | 25847.30 | 802.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.03 us | 0 | 25911.90 | 800.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.47 us | 0 | 26768.22 | 774.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 750.96 us | 0 | 2761.25 | 7.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 734.19 us | 0 | 2824.33 | 7.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 736.19 us | 0 | 2816.65 | 7.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 738.53 us | 0 | 2807.73 | 7.39 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 742.17 us | 0 | 2793.95 | 7.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 742.04 us | 0 | 2794.45 | 7.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.63 us | 0 | 152101.52 | 136.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 13.80 us | 0 | 150249.98 | 138.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 13.40 us | 0 | 154757.82 | 133.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.55 us | 0 | 165227.09 | 125.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.83 us | 0 | 161633.80 | 128.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.56 us | 0 | 165056.12 | 125.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.86 ms | 4 | 234.02 | 88.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.99 ms | 4 | 230.74 | 89.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.38 ms | 4 | 247.32 | 83.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.38 ms | 4 | 247.32 | 83.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.43 ms | 4 | 245.88 | 84.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.57 ms | 4 | 242.04 | 85.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.32 | 116.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.51 ms | 5 | 180.09 | 115.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.34 | 115.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.54 ms | 5 | 179.66 | 115.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.82 ms | 5 | 175.37 | 118.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.61 ms | 5 | 178.55 | 116.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.07 ms | 5 | 187.37 | 110.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.11 ms | 5 | 186.72 | 111.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.05 ms | 5 | 187.67 | 110.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.10 ms | 5 | 186.81 | 111.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.22 ms | 5 | 184.83 | 112.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.26 ms | 5 | 184.14 | 112.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 125.47 us | 0 | 16526.00 | 1.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 183.39 us | 0 | 11307.11 | 1.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 164.16 us | 0 | 12631.89 | 1.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 142.41 us | 0 | 14561.08 | 1.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 230.20 us | 0 | 9007.66 | 2.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 194.83 us | 0 | 10643.18 | 1.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1255.37 | 16.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1258.84 | 16.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1223.06 | 16.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1256.42 | 16.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1217.81 | 17.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1258.19 | 16.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.63 | 116.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.74 | 116.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.77 | 116.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.86 | 116.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.82 | 116.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.72 ms | 5 | 176.89 | 117.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.49 us | 0 | 26086.30 | 794.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 81.71 us | 0 | 25376.62 | 817.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 80.08 us | 0 | 25894.43 | 800.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 79.81 us | 0 | 25980.40 | 798.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 82.92 us | 0 | 25008.14 | 829.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.92 us | 0 | 26273.04 | 789.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.40 us | 0 | 26790.70 | 774.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 80.02 us | 0 | 25913.52 | 800.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.85 us | 0 | 25969.67 | 798.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 77.06 us | 0 | 26907.51 | 770.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 80.01 us | 0 | 25917.73 | 800.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 78.96 us | 0 | 26261.73 | 789.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 731.64 us | 0 | 2834.18 | 7.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 732.02 us | 0 | 2832.69 | 7.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 734.19 us | 0 | 2824.32 | 7.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 733.65 us | 0 | 2826.42 | 7.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 735.30 us | 0 | 2820.05 | 7.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 731.36 us | 0 | 2835.26 | 7.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.82 us | 0 | 161696.82 | 128.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.77 us | 0 | 162444.18 | 127.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.66 us | 0 | 163843.24 | 126.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.69 us | 0 | 163352.77 | 126.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.74 us | 0 | 162801.29 | 127.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.68 us | 0 | 163546.02 | 126.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.47 ms | 4 | 244.85 | 84.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.61 ms | 4 | 240.96 | 86.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.47 ms | 4 | 244.69 | 84.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.60 | 84.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 8.56 ms | 4 | 242.30 | 85.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.63 ms | 4 | 240.35 | 86.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.52 ms | 5 | 179.98 | 115.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.30 | 115.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.66 ms | 5 | 177.90 | 116.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.60 | 116.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.56 ms | 5 | 179.33 | 115.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.62 ms | 5 | 178.43 | 116.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.17 ms | 5 | 185.59 | 111.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.05 ms | 5 | 187.71 | 110.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.18 ms | 5 | 185.43 | 111.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.11 ms | 5 | 186.62 | 111.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.17 ms | 5 | 185.68 | 111.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.06 ms | 5 | 187.53 | 110.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 135.49 us | 0 | 15304.34 | 1.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 166.97 us | 0 | 12418.77 | 1.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 163.77 us | 0 | 12661.66 | 1.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 145.68 us | 0 | 14234.04 | 1.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 199.48 us | 0 | 10395.08 | 1.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 235.49 us | 0 | 8805.39 | 2.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1219.58 | 17.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.98 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.83 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 1.64 ms | 0 | 1263.49 | 16.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1260.14 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_primitives | Bresenham lines, filled rectangles, and circles | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 1.65 ms | 0 | 1259.62 | 16.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.96 ms | 5 | 173.44 | 119.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.29 | 116.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.75 | 117.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.84 ms | 5 | 175.09 | 118.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.83 ms | 5 | 175.30 | 118.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_contours | polyline contour rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.68 ms | 5 | 177.61 | 116.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 79.49 us | 0 | 26086.96 | 794.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.82 us | 0 | 25977.48 | 798.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 79.70 us | 0 | 26016.59 | 797.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 82.09 us | 0 | 25261.31 | 820.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 82.02 us | 0 | 25281.02 | 820.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_detections | detection bounding-box overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 79.72 us | 0 | 26010.71 | 797.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 77.34 us | 0 | 26810.44 | 773.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 79.98 us | 0 | 25927.13 | 799.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 77.53 us | 0 | 26744.05 | 775.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 78.88 us | 0 | 26289.37 | 788.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 77.58 us | 0 | 26728.19 | 775.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_component_labels | component label colorization overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 77.12 us | 0 | 26887.27 | 771.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 732.16 us | 0 | 2832.16 | 7.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 731.47 us | 0 | 2834.82 | 7.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 728.53 us | 0 | 2846.29 | 7.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 729.81 us | 0 | 2841.27 | 7.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 760.32 us | 0 | 2727.28 | 7.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_pose_axes | projected pose-axis line rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 731.98 us | 0 | 2832.86 | 7.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 13.00 us | 0 | 159556.79 | 129.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.54 us | 0 | 165411.61 | 125.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.84 us | 0 | 161482.75 | 128.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.55 us | 0 | 165161.29 | 125.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.67 us | 0 | 163636.36 | 126.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_flow_vectors | sparse optical-flow vector rasterization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.46 us | 0 | 166433.90 | 124.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 8.91 ms | 4 | 232.67 | 89.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 8.92 ms | 4 | 232.56 | 89.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 8.45 ms | 4 | 245.47 | 84.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 8.48 ms | 4 | 244.54 | 84.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 9.00 ms | 4 | 230.51 | 89.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_mask | alpha mask overlay over packed color frame | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 8.58 ms | 4 | 241.73 | 85.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.69 ms | 5 | 177.43 | 116.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.70 ms | 5 | 177.28 | 116.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.79 ms | 5 | 175.80 | 117.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.78 ms | 5 | 175.99 | 117.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.59 ms | 5 | 178.94 | 115.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_heat_map | heat-map lookup colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.51 ms | 5 | 180.19 | 115.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.19 ms | 5 | 185.24 | 111.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.10 ms | 5 | 186.82 | 110.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.08 ms | 5 | 187.14 | 110.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.17 ms | 5 | 185.63 | 111.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.13 ms | 5 | 186.36 | 111.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | draw_label_map | label-map palette colorization | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.16 ms | 5 | 185.78 | 111.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 140.31 us | 0 | 14778.39 | 1.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 176.60 us | 0 | 11741.99 | 1.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 151.94 us | 0 | 13647.22 | 1.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 179.34 us | 0 | 11562.27 | 1.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 193.49 us | 0 | 10716.94 | 1.93 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | overlay_frame | alpha blend packed color frame overlay | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 200.36 us | 0 | 10349.27 | 2.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
