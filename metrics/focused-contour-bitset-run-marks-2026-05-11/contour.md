# Eidos contour Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 20 | 9.37 ms | 4 | 221.25 | 187.45 ms | 285.34 KiB | 0.14 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 20 | 9.22 ms | 4 | 224.97 | 184.35 ms | 285.34 KiB | 0.14 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 20 | 6.41 ms | 3 | 323.67 | 128.13 ms | 701.62 KiB | 0.35 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 20 | 6.38 ms | 3 | 325.25 | 127.51 ms | 701.62 KiB | 0.35 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 20 | 9.20 ms | 4 | 225.27 | 184.10 ms | 317.34 KiB | 0.16 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 20 | 9.35 ms | 4 | 221.76 | 187.01 ms | 317.34 KiB | 0.16 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 20 | 6.26 ms | 3 | 331.43 | 125.13 ms | 701.62 KiB | 0.35 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 20 | 6.29 ms | 3 | 329.90 | 125.71 ms | 701.62 KiB | 0.35 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 20 | 8.59 ms | 4 | 241.52 | 171.71 ms | 253.36 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | connected_component_external_boundaries | scanline four-connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 20 | 8.79 ms | 4 | 235.81 | 175.87 ms | 253.36 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | R8 | R8 | Native | Native | 1920x1080 | 20 | 5.37 ms | 2 | 386.31 | 107.35 ms | 253.36 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | raster_boundary_scan | raster boundary-pixel scan, external boundary groups only | GREY | GREY | Native | Native | 1920x1080 | 20 | 5.40 ms | 2 | 384.28 | 107.92 ms | 253.36 KiB | 0.13 | 0 B | 0 B | 0 | 0 | 0 | no |
