# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 30 | 11.21 ms | 5 | 185.06 | 336.16 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 30 | 11.41 ms | 5 | 181.71 | 342.35 ms | 4.20 MiB | 2.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 30 | 8.64 ms | 4 | 240.14 | 259.05 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 30 | 8.59 ms | 4 | 241.40 | 257.70 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 30 | 5.48 ms | 2 | 378.44 | 164.38 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 30 | 5.52 ms | 2 | 375.81 | 165.53 ms | 253.58 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
