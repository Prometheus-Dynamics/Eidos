# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 50 | 299.19 us | 0 | 6930.67 | 14.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 50 | 317.77 us | 0 | 6525.56 | 15.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 50 | 311.80 us | 0 | 6650.35 | 15.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 50 | 304.78 us | 0 | 6803.69 | 15.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 50 | 302.52 us | 0 | 6854.31 | 15.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 50 | 314.03 us | 0 | 6603.11 | 15.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 50 | 303.96 us | 0 | 6821.95 | 15.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 50 | 303.12 us | 0 | 6840.86 | 15.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 50 | 327.93 us | 0 | 6323.32 | 16.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 50 | 309.38 us | 0 | 6702.37 | 15.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 50 | 315.38 us | 0 | 6574.90 | 15.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 50 | 310.41 us | 0 | 6680.15 | 15.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 50 | 307.58 us | 0 | 6741.73 | 15.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 50 | 300.95 us | 0 | 6890.20 | 15.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
