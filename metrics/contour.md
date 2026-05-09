# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 640x480 | 1 | 10.49 ms | 34 | 29.30 | 10.49 ms | 2.00 MiB | 6.83 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 640x480 | 1 | 11.22 ms | 36 | 27.39 | 11.22 ms | 2.00 MiB | 6.83 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1280x720 | 1 | 39.74 ms | 43 | 23.19 | 39.74 ms | 5.50 MiB | 6.26 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1280x720 | 1 | 39.12 ms | 42 | 23.56 | 39.12 ms | 5.50 MiB | 6.26 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 1 | 76.00 ms | 36 | 27.28 | 76.00 ms | 12.14 MiB | 6.14 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 1 | 76.76 ms | 37 | 27.01 | 76.76 ms | 12.14 MiB | 6.14 | 0 B | 0 B | 0 | 0 | 0 | no |
