# Eidos temporal Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 446 ns | 0 | 4649327.35 | 4.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 436 ns | 0 | 4755963.30 | 4.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 199 ns | 0 | 10420100.50 | 1.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 310 ns | 0 | 6689032.26 | 3.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 694 ns | 0 | 2987896.25 | 6.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 47 ns | 0 | 44119148.94 | 470 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 371 ns | 0 | 5589218.33 | 3.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 259 ns | 0 | 8006177.61 | 2.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 208 ns | 0 | 9969230.77 | 2.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 267 ns | 0 | 7766292.13 | 2.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 795 ns | 0 | 2608301.89 | 7.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 48 ns | 0 | 43200000.00 | 480 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 276 ns | 0 | 7513043.48 | 2.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 268 ns | 0 | 7737313.43 | 2.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 162 ns | 0 | 12800000.00 | 1.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 281 ns | 0 | 7379359.43 | 2.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 754 ns | 0 | 2750132.63 | 7.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 50 ns | 0 | 41472000.00 | 500 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 328 ns | 0 | 6321951.22 | 3.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 414 ns | 0 | 5008695.65 | 4.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 172 ns | 0 | 12055813.95 | 1.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 276 ns | 0 | 7513043.48 | 2.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 716 ns | 0 | 2896089.39 | 7.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 51 ns | 0 | 40658823.53 | 510 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 260 ns | 0 | 7975384.62 | 2.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 255 ns | 0 | 8131764.71 | 2.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 149 ns | 0 | 13916778.52 | 1.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 286 ns | 0 | 7250349.65 | 2.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 702 ns | 0 | 2953846.15 | 7.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 47 ns | 0 | 44119148.94 | 470 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 295 ns | 0 | 7029152.54 | 2.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 258 ns | 0 | 8037209.30 | 2.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 155 ns | 0 | 13378064.52 | 1.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 260 ns | 0 | 7975384.62 | 2.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 979 ns | 0 | 2118079.67 | 9.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 50 ns | 0 | 41472000.00 | 500 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 674 ns | 0 | 3076557.86 | 6.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 228 ns | 0 | 9094736.84 | 2.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 163 ns | 0 | 12721472.39 | 1.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 265 ns | 0 | 7824905.66 | 2.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 703 ns | 0 | 2949644.38 | 7.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 45 ns | 0 | 46080000.00 | 450 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
