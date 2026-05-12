# Eidos temporal Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 384 ns | 0 | 5400000.00 | 3.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 518 ns | 0 | 4003088.80 | 5.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 165 ns | 0 | 12567272.73 | 1.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 318 ns | 0 | 6520754.72 | 3.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 705 ns | 0 | 2941276.60 | 7.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 56 ns | 0 | 37028571.43 | 560 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 316 ns | 0 | 6562025.32 | 3.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 221 ns | 0 | 9382805.43 | 2.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 170 ns | 0 | 12197647.06 | 1.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 256 ns | 0 | 8100000.00 | 2.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 740 ns | 0 | 2802162.16 | 7.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54 ns | 0 | 38400000.00 | 540 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 335 ns | 0 | 6189850.75 | 3.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 262 ns | 0 | 7914503.82 | 2.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 169 ns | 0 | 12269822.49 | 1.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 253 ns | 0 | 8196047.43 | 2.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 724 ns | 0 | 2864088.40 | 7.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 55 ns | 0 | 37701818.18 | 550 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 255 ns | 0 | 8131764.71 | 2.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 381 ns | 0 | 5442519.69 | 3.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 162 ns | 0 | 12800000.00 | 1.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 302 ns | 0 | 6866225.17 | 3.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 683 ns | 0 | 3036017.57 | 6.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 98 ns | 0 | 21159183.67 | 980 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 275 ns | 0 | 7540363.64 | 2.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 246 ns | 0 | 8429268.29 | 2.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 154 ns | 0 | 13464935.06 | 1.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 281 ns | 0 | 7379359.43 | 2.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 688 ns | 0 | 3013953.49 | 6.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 53 ns | 0 | 39124528.30 | 530 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 400 ns | 0 | 5184000.00 | 4.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 221 ns | 0 | 9382805.43 | 2.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 179 ns | 0 | 11584357.54 | 1.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 345 ns | 0 | 6010434.78 | 3.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 736 ns | 0 | 2817391.30 | 7.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 55 ns | 0 | 37701818.18 | 550 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 296 ns | 0 | 7005405.41 | 2.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 220 ns | 0 | 9425454.55 | 2.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 219 ns | 0 | 9468493.15 | 2.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 252 ns | 0 | 8228571.43 | 2.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 712 ns | 0 | 2912359.55 | 7.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54 ns | 0 | 38400000.00 | 540 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
