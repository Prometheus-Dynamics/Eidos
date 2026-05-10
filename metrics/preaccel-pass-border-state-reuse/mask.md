# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| clear_border | run-length 4-connected border component removal | R8 | R8 | Native | n/a | 1920x1080 | 100 | 491.56 us | 0 | 4218.36 | 49.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clear_border | run-length 4-connected border component removal | GREY | GREY | Native | n/a | 1920x1080 | 100 | 469.63 us | 0 | 4415.39 | 46.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | R8 | R8 | Native | n/a | 1920x1080 | 100 | 4.90 ms | 2 | 422.87 | 490.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remove_small_holes | background inversion plus component max-area hole fill | GREY | GREY | Native | n/a | 1920x1080 | 100 | 4.85 ms | 2 | 427.36 | 485.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
