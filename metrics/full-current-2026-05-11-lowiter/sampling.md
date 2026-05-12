# Eidos sampling Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 3 | 88.86 us | 0 | 23335.32 | 266.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 3 | 21.21 us | 0 | 97751.38 | 63.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 3 | 3.30 ms | 1 | 627.69 | 9.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 3 | 92.18 us | 0 | 22494.14 | 276.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 3 | 19.32 us | 0 | 107329.19 | 57.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 3 | 2.79 ms | 1 | 743.24 | 8.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 3 | 90.92 us | 0 | 22807.62 | 272.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 3 | 19.54 us | 0 | 106120.78 | 58.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 3 | 3.00 ms | 1 | 692.35 | 8.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
