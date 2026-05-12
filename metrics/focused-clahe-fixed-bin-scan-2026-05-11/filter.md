# Eidos filter Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 20 | 18.26 ms | 8 | 113.59 | 365.12 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 20 | 18.37 ms | 8 | 112.87 | 367.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 18.32 ms | 8 | 113.18 | 366.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 20 | 25.75 ms | 12 | 80.53 | 514.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 20 | 25.34 ms | 12 | 81.83 | 506.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 25.36 ms | 12 | 81.77 | 507.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 20 | 9.00 ms | 4 | 230.47 | 179.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 20 | 9.04 ms | 4 | 229.27 | 180.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 9.01 ms | 4 | 230.10 | 180.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
