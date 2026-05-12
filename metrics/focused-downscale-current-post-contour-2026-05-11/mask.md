# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| camera_frame | downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 200 | 352.28 us | 0 | 5886.16 | 70.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 200 | 353.56 us | 0 | 5864.98 | 70.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 200 | 353.28 us | 0 | 5869.52 | 70.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 200 | 354.50 us | 0 | 5849.32 | 70.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
