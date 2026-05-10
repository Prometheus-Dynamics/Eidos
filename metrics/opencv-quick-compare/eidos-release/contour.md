# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 20 | 16.50 ms | 7 | 125.71 | 329.90 ms | 9.16 MiB | 4.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 20 | 16.10 ms | 7 | 128.83 | 321.91 ms | 9.16 MiB | 4.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | flood-fill connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 20 | 16.34 ms | 7 | 126.90 | 326.81 ms | 1.25 MiB | 0.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | flood-fill connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 20 | 16.41 ms | 7 | 126.39 | 328.14 ms | 1.25 MiB | 0.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 20 | 5.55 ms | 2 | 373.85 | 110.93 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 20 | 5.63 ms | 2 | 368.19 | 112.64 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
