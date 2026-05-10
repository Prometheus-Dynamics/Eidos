# Eidos geometry Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 20 | 3.15 ms | 1 | 659.15 | 62.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 20 | 3.13 ms | 1 | 662.42 | 62.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 3.52 ms | 1 | 588.32 | 70.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 3.37 ms | 1 | 614.90 | 67.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 3.39 ms | 1 | 612.55 | 67.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 3.36 ms | 1 | 617.59 | 67.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 3.61 ms | 1 | 574.03 | 72.25 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 3.55 ms | 1 | 584.91 | 70.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 20 | 52.47 us | 0 | 39521.99 | 1.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 20 | 47.27 us | 0 | 43867.15 | 945.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 20 | 131.54 us | 0 | 15764.03 | 2.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 20 | 159.15 us | 0 | 13029.30 | 3.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 20 | 158.64 us | 0 | 13071.10 | 3.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 20 | 119.04 us | 0 | 17419.79 | 2.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 20 | 234.22 us | 0 | 8853.25 | 4.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 20 | 232.25 us | 0 | 8928.16 | 4.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
