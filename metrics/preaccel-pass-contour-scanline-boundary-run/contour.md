# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 30 | 11.17 ms | 5 | 185.69 | 335.01 ms | 8.16 MiB | 4.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 30 | 11.28 ms | 5 | 183.89 | 338.30 ms | 8.16 MiB | 4.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 30 | 10.15 ms | 4 | 204.22 | 304.62 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 30 | 10.08 ms | 4 | 205.67 | 302.47 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 30 | 5.85 ms | 2 | 354.42 | 175.52 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 30 | 5.88 ms | 2 | 352.91 | 176.27 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
