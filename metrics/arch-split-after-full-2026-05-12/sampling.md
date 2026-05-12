# Eidos sampling Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 101.59 us | 0 | 20411.46 | 1.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 20.01 us | 0 | 103638.54 | 200.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.35 ms | 1 | 882.70 | 23.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 90.38 us | 0 | 22944.40 | 903.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.32 us | 0 | 107329.19 | 193.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1241.35 | 16.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 89.14 us | 0 | 23261.76 | 891.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.77 us | 0 | 104902.11 | 197.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1180.76 | 17.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 92.42 us | 0 | 22436.46 | 924.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.10 us | 0 | 108548.40 | 191.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.72 ms | 0 | 1202.97 | 17.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 89.73 us | 0 | 23109.33 | 897.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.14 us | 0 | 108310.26 | 191.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.77 ms | 0 | 1169.02 | 17.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 89.56 us | 0 | 23153.97 | 895.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.39 us | 0 | 106925.18 | 193.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.78 ms | 0 | 1162.55 | 17.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 92.00 us | 0 | 22540.36 | 919.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.68 us | 0 | 105365.85 | 196.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1191.61 | 17.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
