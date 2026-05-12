# Eidos sampling Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 91.08 us | 0 | 22768.05 | 910.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.69 us | 0 | 105290.95 | 196.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.92 ms | 0 | 1082.54 | 19.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 89.42 us | 0 | 23189.96 | 894.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.03 us | 0 | 108959.07 | 190.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.67 ms | 0 | 1238.25 | 16.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 91.34 us | 0 | 22702.74 | 913.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.10 us | 0 | 108548.40 | 191.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.74 ms | 0 | 1190.81 | 17.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 91.82 us | 0 | 22582.82 | 918.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.80 us | 0 | 104753.73 | 197.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1215.53 | 17.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 91.40 us | 0 | 22687.83 | 913.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 20.22 us | 0 | 102557.00 | 202.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.79 ms | 0 | 1155.74 | 17.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 89.21 us | 0 | 23244.81 | 892.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.10 us | 0 | 108571.13 | 190.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.71 ms | 0 | 1209.43 | 17.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 89.01 us | 0 | 23296.00 | 890.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.15 us | 0 | 108293.29 | 191.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.81 ms | 0 | 1147.88 | 18.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
