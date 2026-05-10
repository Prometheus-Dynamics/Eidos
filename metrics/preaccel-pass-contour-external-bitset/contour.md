# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 20 | 16.09 ms | 7 | 128.91 | 321.70 ms | 9.16 MiB | 4.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 20 | 16.18 ms | 7 | 128.18 | 323.53 ms | 9.16 MiB | 4.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | flood-fill connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 20 | 16.28 ms | 7 | 127.40 | 325.54 ms | 1.25 MiB | 0.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | flood-fill connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 20 | 16.16 ms | 7 | 128.28 | 323.28 ms | 1.25 MiB | 0.63 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 20 | 5.55 ms | 2 | 373.59 | 111.01 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 20 | 5.55 ms | 2 | 373.80 | 110.95 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
