# Eidos motion Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| scene_change | global absolute luma scene-change score | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.47 ms | 1 | 839.00 | 49.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | GREY | R8 | Native | n/a | 1920x1080 | 20 | 2.40 ms | 1 | 863.90 | 48.01 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 2.34 ms | 1 | 885.69 | 46.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 2.30 ms | 1 | 900.65 | 46.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.20 ms | 2 | 399.07 | 103.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.19 ms | 2 | 399.54 | 103.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.13 ms | 2 | 404.57 | 102.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.08 ms | 2 | 407.89 | 101.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.12 ms | 2 | 405.29 | 102.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| scene_change | global absolute luma scene-change score | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 5.14 ms | 2 | 403.08 | 102.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
