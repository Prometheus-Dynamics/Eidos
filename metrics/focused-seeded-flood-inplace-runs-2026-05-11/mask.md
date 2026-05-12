# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 20 | 24.84 ms | 11 | 83.47 | 496.86 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 20 | 25.00 ms | 12 | 82.93 | 500.06 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 20 | 34.99 ms | 16 | 59.26 | 699.86 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 20 | 34.98 ms | 16 | 59.28 | 699.55 ms | 128.00 KiB | 0.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flood_fill_seeded | seeded 4-connected binary flood fill | R8 | R8 | Native | n/a | 1920x1080 | 20 | 12.14 ms | 5 | 170.83 | 242.77 ms | 8.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | flood_fill_seeded | seeded 4-connected binary flood fill | GREY | GREY | Native | n/a | 1920x1080 | 20 | 12.28 ms | 5 | 168.84 | 245.63 ms | 8.00 KiB | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
