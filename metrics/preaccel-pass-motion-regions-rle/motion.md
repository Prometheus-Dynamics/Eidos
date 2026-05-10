# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| extract_regions | run-length connected motion-region extraction | R8 | R8 | Native | n/a | 1920x1080 | 50 | 883.34 us | 0 | 2347.46 | 44.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_regions | run-length connected motion-region extraction | GREY | GREY | Native | n/a | 1920x1080 | 50 | 693.44 us | 0 | 2990.32 | 34.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
