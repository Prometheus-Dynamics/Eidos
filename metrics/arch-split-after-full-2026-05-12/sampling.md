# Eidos sampling Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 91.27 us | 0 | 22720.65 | 912.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 19.46 us | 0 | 106551.56 | 194.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.99 ms | 0 | 1039.56 | 19.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 92.69 us | 0 | 22372.31 | 926.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 18.00 us | 0 | 115225.61 | 179.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1221.45 | 16.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 91.22 us | 0 | 22730.86 | 912.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 18.14 us | 0 | 114317.22 | 181.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.73 ms | 0 | 1199.98 | 17.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 91.45 us | 0 | 22673.45 | 914.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 17.95 us | 0 | 115508.02 | 179.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.69 ms | 0 | 1225.41 | 16.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 91.39 us | 0 | 22690.32 | 913.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 18.01 us | 0 | 115148.82 | 180.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.78 ms | 0 | 1167.66 | 17.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 92.20 us | 0 | 22490.97 | 921.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 18.10 us | 0 | 114550.88 | 181.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.76 ms | 0 | 1179.97 | 17.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 91.41 us | 0 | 22684.11 | 914.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 18.01 us | 0 | 115116.86 | 180.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.70 ms | 0 | 1217.85 | 17.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
