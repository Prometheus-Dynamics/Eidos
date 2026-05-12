# Eidos temporal Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 392 ns | 0 | 5289795.92 | 3.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 381 ns | 0 | 5442519.69 | 3.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 173 ns | 0 | 11986127.17 | 1.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 289 ns | 0 | 7175086.51 | 2.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 749 ns | 0 | 2768491.32 | 7.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 59 ns | 0 | 35145762.71 | 590 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 258 ns | 0 | 8037209.30 | 2.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 212 ns | 0 | 9781132.08 | 2.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 222 ns | 0 | 9340540.54 | 2.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 251 ns | 0 | 8261354.58 | 2.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 723 ns | 0 | 2868049.79 | 7.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54 ns | 0 | 38400000.00 | 540 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 330 ns | 0 | 6283636.36 | 3.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 230 ns | 0 | 9015652.17 | 2.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 170 ns | 0 | 12197647.06 | 1.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 245 ns | 0 | 8463673.47 | 2.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 711 ns | 0 | 2916455.70 | 7.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 48 ns | 0 | 43200000.00 | 480 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 311 ns | 0 | 6667524.12 | 3.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 398 ns | 0 | 5210050.25 | 3.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 175 ns | 0 | 11849142.86 | 1.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 249 ns | 0 | 8327710.84 | 2.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 688 ns | 0 | 3013953.49 | 6.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54 ns | 0 | 38400000.00 | 540 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 296 ns | 0 | 7005405.41 | 2.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 249 ns | 0 | 8327710.84 | 2.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 194 ns | 0 | 10688659.79 | 1.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 307 ns | 0 | 6754397.39 | 3.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 962 ns | 0 | 2155509.36 | 9.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54 ns | 0 | 38400000.00 | 540 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 282 ns | 0 | 7353191.49 | 2.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 196 ns | 0 | 10579591.84 | 1.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 236 ns | 0 | 8786440.68 | 2.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 381 ns | 0 | 5442519.69 | 3.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 961 ns | 0 | 2157752.34 | 9.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 80 ns | 0 | 25920000.00 | 800 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 281 ns | 0 | 7379359.43 | 2.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 215 ns | 0 | 9644651.16 | 2.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 207 ns | 0 | 10017391.30 | 2.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 236 ns | 0 | 8786440.68 | 2.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 704 ns | 0 | 2945454.55 | 7.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 52 ns | 0 | 39876923.08 | 520 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
