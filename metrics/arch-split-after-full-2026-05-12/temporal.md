# Eidos temporal Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.05 us | 0 | 1969230.77 | 10.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 441 ns | 0 | 4702040.82 | 4.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 152 ns | 0 | 13642105.26 | 1.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 297 ns | 0 | 6981818.18 | 2.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 714 ns | 0 | 2904201.68 | 7.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 50 ns | 0 | 41472000.00 | 500 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 303 ns | 0 | 6843564.36 | 3.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 211 ns | 0 | 9827488.15 | 2.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 207 ns | 0 | 10017391.30 | 2.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 247 ns | 0 | 8395141.70 | 2.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 722 ns | 0 | 2872022.16 | 7.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 61 ns | 0 | 33993442.62 | 610 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 375 ns | 0 | 5529600.00 | 3.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 208 ns | 0 | 9969230.77 | 2.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 152 ns | 0 | 13642105.26 | 1.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 243 ns | 0 | 8533333.33 | 2.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 691 ns | 0 | 3000868.31 | 6.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 58 ns | 0 | 35751724.14 | 580 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 299 ns | 0 | 6935117.06 | 2.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 401 ns | 0 | 5171072.32 | 4.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 165 ns | 0 | 12567272.73 | 1.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 302 ns | 0 | 6866225.17 | 3.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 759 ns | 0 | 2732015.81 | 7.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 52 ns | 0 | 39876923.08 | 520 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 254 ns | 0 | 8163779.53 | 2.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 204 ns | 0 | 10164705.88 | 2.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 154 ns | 0 | 13464935.06 | 1.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 252 ns | 0 | 8228571.43 | 2.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 710 ns | 0 | 2920563.38 | 7.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 55 ns | 0 | 37701818.18 | 550 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 339 ns | 0 | 6116814.16 | 3.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 273 ns | 0 | 7595604.40 | 2.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 149 ns | 0 | 13916778.52 | 1.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 252 ns | 0 | 8228571.43 | 2.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 801 ns | 0 | 2588764.04 | 8.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54 ns | 0 | 38400000.00 | 540 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 267 ns | 0 | 7766292.13 | 2.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 237 ns | 0 | 8749367.09 | 2.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 158 ns | 0 | 13124050.63 | 1.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 311 ns | 0 | 6667524.12 | 3.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 694 ns | 0 | 2987896.25 | 6.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 56 ns | 0 | 37028571.43 | 560 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
