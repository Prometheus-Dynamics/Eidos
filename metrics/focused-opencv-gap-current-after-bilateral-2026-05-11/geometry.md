# Eidos geometry Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.37 ms | 0 | 1509.15 | 82.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 60 | 1.41 ms | 0 | 1467.38 | 84.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 1.59 ms | 0 | 1303.66 | 95.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 1.54 ms | 0 | 1348.06 | 92.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 1.51 ms | 0 | 1371.21 | 90.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 1.52 ms | 0 | 1368.63 | 90.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 1.69 ms | 0 | 1224.09 | 101.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 1.70 ms | 0 | 1222.50 | 101.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 44.27 us | 0 | 46845.14 | 2.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 60 | 41.06 us | 0 | 50502.93 | 2.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 114.13 us | 0 | 18168.75 | 6.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 104.68 us | 0 | 19808.94 | 6.28 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 104.26 us | 0 | 19888.93 | 6.26 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 108.79 us | 0 | 19059.87 | 6.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 165.00 us | 0 | 12566.89 | 9.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 167.76 us | 0 | 12360.74 | 10.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.38 ms | 0 | 1507.85 | 82.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 60 | 1.40 ms | 0 | 1481.53 | 83.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 1.61 ms | 0 | 1288.68 | 96.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 1.67 ms | 0 | 1244.53 | 99.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 1.63 ms | 0 | 1274.87 | 97.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 1.58 ms | 0 | 1312.19 | 94.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 1.70 ms | 0 | 1222.78 | 101.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 1.67 ms | 0 | 1244.52 | 99.97 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 44.48 us | 0 | 46621.85 | 2.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 60 | 39.95 us | 0 | 51900.98 | 2.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 107.56 us | 0 | 19278.72 | 6.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 116.58 us | 0 | 17787.08 | 6.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 106.37 us | 0 | 19493.49 | 6.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 104.93 us | 0 | 19761.75 | 6.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 155.88 us | 0 | 13302.28 | 9.35 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 165.28 us | 0 | 12545.91 | 9.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.38 ms | 0 | 1505.52 | 82.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 60 | 1.38 ms | 0 | 1503.77 | 82.74 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 1.54 ms | 0 | 1343.31 | 92.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 1.53 ms | 0 | 1351.71 | 92.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 1.55 ms | 0 | 1340.98 | 92.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 1.57 ms | 0 | 1323.60 | 94.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 1.77 ms | 0 | 1173.29 | 106.04 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | remap | identity point-map nearest remap, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 1.86 ms | 0 | 1115.03 | 111.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | R8 | R8 | Native | n/a | 1920x1080 | 60 | 42.76 us | 0 | 48499.59 | 2.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | GREY | GREY | Native | n/a | 1920x1080 | 60 | 42.58 us | 0 | 48701.21 | 2.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 110.31 us | 0 | 18798.79 | 6.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 104.79 us | 0 | 19788.15 | 6.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 124.31 us | 0 | 16680.48 | 7.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 102.88 us | 0 | 20155.33 | 6.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 160.12 us | 0 | 12950.61 | 9.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | warp | identity affine nearest warp, clamp border | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 166.39 us | 0 | 12462.36 | 9.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
