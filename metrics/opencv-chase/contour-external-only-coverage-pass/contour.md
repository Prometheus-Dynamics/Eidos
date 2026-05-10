# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 20 | 16.18 ms | 7 | 128.16 | 323.59 ms | 9.17 MiB | 4.64 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 20 | 16.25 ms | 7 | 127.57 | 325.09 ms | 9.17 MiB | 4.64 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | flood-fill connected components, external boundary pixels only | R8 | R8 | Native | Native | 1920x1080 | 20 | 14.50 ms | 6 | 143.05 | 289.92 ms | 8.91 MiB | 4.51 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_external_boundaries | flood-fill connected components, external boundary pixels only | GREY | GREY | Native | Native | 1920x1080 | 20 | 14.24 ms | 6 | 145.57 | 284.89 ms | 8.91 MiB | 4.51 | 0 B | 0 B | 0 | 0 | 0 | no |
