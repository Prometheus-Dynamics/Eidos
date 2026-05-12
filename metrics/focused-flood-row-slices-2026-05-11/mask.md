# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 20 | 8.77 ms | 4 | 236.52 | 175.34 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 20 | 8.72 ms | 4 | 237.68 | 174.49 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 20 | 11.52 ms | 5 | 180.06 | 230.32 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 20 | 11.47 ms | 5 | 180.83 | 229.34 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 20 | 4.03 ms | 1 | 513.93 | 80.70 ms | 8.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 20 | 4.10 ms | 1 | 505.45 | 82.05 ms | 8.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
