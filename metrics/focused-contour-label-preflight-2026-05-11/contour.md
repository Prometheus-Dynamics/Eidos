# Eidos contour Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| random | connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 30 | 11.36 ms | 5 | 182.49 | 340.88 ms | 4.02 MiB | 2.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 30 | 10.76 ms | 5 | 192.77 | 322.71 ms | 4.02 MiB | 2.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 30 | 9.42 ms | 4 | 220.16 | 282.55 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 30 | 9.54 ms | 4 | 217.29 | 286.29 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
