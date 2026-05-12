# Eidos contour Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 20 | 12.93 ms | 6 | 160.33 | 258.66 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 20 | 13.02 ms | 6 | 159.21 | 260.48 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 20 | 12.89 ms | 6 | 160.91 | 257.73 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 20 | 12.69 ms | 6 | 163.45 | 253.72 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 20 | 8.96 ms | 4 | 231.38 | 179.24 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 20 | 9.21 ms | 4 | 225.03 | 184.30 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
