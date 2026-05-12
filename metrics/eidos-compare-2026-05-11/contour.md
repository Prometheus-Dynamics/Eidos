# Eidos contour Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | Native | 1920x1080 | 30 | 9.74 ms | 4 | 212.92 | 292.16 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| connected_component_boundaries | scanline four-connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | Native | 1920x1080 | 30 | 9.43 ms | 4 | 219.90 | 282.89 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | R8 | R8 | Native | Native | 1920x1080 | 30 | 1.23 ms | 0 | 1684.94 | 36.92 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| suzuki_abe_external_border_following | Suzuki-Abe-style Moore-neighbor external border following | GREY | GREY | Native | Native | 1920x1080 | 30 | 1.29 ms | 0 | 1610.97 | 38.62 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
