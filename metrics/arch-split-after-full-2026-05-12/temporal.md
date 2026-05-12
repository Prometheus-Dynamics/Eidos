# Eidos temporal Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 499 ns | 0 | 4155511.02 | 4.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 579 ns | 0 | 3581347.15 | 5.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 227 ns | 0 | 9134801.76 | 2.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 335 ns | 0 | 6189850.75 | 3.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 999 ns | 0 | 2075675.68 | 9.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 93 ns | 0 | 22296774.19 | 930 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 322 ns | 0 | 6439751.55 | 3.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 256 ns | 0 | 8100000.00 | 2.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 165 ns | 0 | 12567272.73 | 1.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 278 ns | 0 | 7458992.81 | 2.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 721 ns | 0 | 2876005.55 | 7.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 55 ns | 0 | 37701818.18 | 550 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 349 ns | 0 | 5941547.28 | 3.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 253 ns | 0 | 8196047.43 | 2.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 164 ns | 0 | 12643902.44 | 1.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 241 ns | 0 | 8604149.38 | 2.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 668 ns | 0 | 3104191.62 | 6.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 58 ns | 0 | 35751724.14 | 580 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 693 ns | 0 | 2992207.79 | 6.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 384 ns | 0 | 5400000.00 | 3.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 163 ns | 0 | 12721472.39 | 1.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 261 ns | 0 | 7944827.59 | 2.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 731 ns | 0 | 2836662.11 | 7.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54 ns | 0 | 38400000.00 | 540 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 288 ns | 0 | 7200000.00 | 2.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 201 ns | 0 | 10316417.91 | 2.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 159 ns | 0 | 13041509.43 | 1.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 277 ns | 0 | 7485920.58 | 2.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 692 ns | 0 | 2996531.79 | 6.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 52 ns | 0 | 39876923.08 | 520 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 335 ns | 0 | 6189850.75 | 3.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 199 ns | 0 | 10420100.50 | 1.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 168 ns | 0 | 12342857.14 | 1.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 254 ns | 0 | 8163779.53 | 2.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 689 ns | 0 | 3009579.10 | 6.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54 ns | 0 | 38400000.00 | 540 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 285 ns | 0 | 7275789.47 | 2.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 202 ns | 0 | 10265346.53 | 2.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 202 ns | 0 | 10265346.53 | 2.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 235 ns | 0 | 8823829.79 | 2.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 677 ns | 0 | 3062924.67 | 6.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 47 ns | 0 | 44119148.94 | 470 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
