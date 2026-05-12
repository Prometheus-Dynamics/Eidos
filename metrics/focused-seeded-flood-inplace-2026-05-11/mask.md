# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 20 | 25.32 ms | 12 | 81.88 | 506.47 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 20 | 24.74 ms | 11 | 83.82 | 494.80 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 20 | 34.16 ms | 16 | 60.71 | 683.11 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 20 | 34.39 ms | 16 | 60.29 | 687.84 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 20 | 11.91 ms | 5 | 174.14 | 238.15 ms | 8.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 20 | 12.19 ms | 5 | 170.17 | 243.70 ms | 8.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
