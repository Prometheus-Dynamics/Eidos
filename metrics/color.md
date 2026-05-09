# Eidos color Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| convert_to_luma | packed-color weighted luma conversion | RG24 | R8 | Converted | Converted | 640x480 | 1 | 893.67 us | 2 | 343.75 | 893.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RG24 | GREY | Converted | Converted | 640x480 | 1 | 885.77 us | 2 | 346.82 | 885.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGB3 | R8 | Converted | Converted | 640x480 | 1 | 888.01 us | 2 | 345.94 | 888.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGB3 | GREY | Converted | Converted | 640x480 | 1 | 888.48 us | 2 | 345.76 | 888.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGR3 | R8 | Converted | Converted | 640x480 | 1 | 872.39 us | 2 | 352.13 | 872.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGR3 | GREY | Converted | Converted | 640x480 | 1 | 872.03 us | 2 | 352.28 | 872.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BG24 | R8 | Converted | Converted | 640x480 | 1 | 877.36 us | 2 | 350.14 | 877.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BG24 | GREY | Converted | Converted | 640x480 | 1 | 873.01 us | 2 | 351.88 | 873.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGBA | R8 | Converted | Converted | 640x480 | 1 | 972.99 us | 3 | 315.73 | 972.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGBA | GREY | Converted | Converted | 640x480 | 1 | 975.70 us | 3 | 314.85 | 975.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGRA | R8 | Converted | Converted | 640x480 | 1 | 880.41 us | 2 | 348.93 | 880.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGRA | GREY | Converted | Converted | 640x480 | 1 | 876.19 us | 2 | 350.61 | 876.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RG24 | R8 | Converted | Converted | 1280x720 | 1 | 3.03 ms | 3 | 304.61 | 3.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RG24 | GREY | Converted | Converted | 1280x720 | 1 | 3.24 ms | 3 | 284.62 | 3.24 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGB3 | R8 | Converted | Converted | 1280x720 | 1 | 3.40 ms | 3 | 271.22 | 3.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGB3 | GREY | Converted | Converted | 1280x720 | 1 | 3.32 ms | 3 | 277.58 | 3.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGR3 | R8 | Converted | Converted | 1280x720 | 1 | 2.76 ms | 2 | 333.94 | 2.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGR3 | GREY | Converted | Converted | 1280x720 | 1 | 2.95 ms | 3 | 312.04 | 2.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BG24 | R8 | Converted | Converted | 1280x720 | 1 | 2.95 ms | 3 | 312.43 | 2.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BG24 | GREY | Converted | Converted | 1280x720 | 1 | 3.13 ms | 3 | 294.16 | 3.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGBA | R8 | Converted | Converted | 1280x720 | 1 | 2.91 ms | 3 | 317.07 | 2.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGBA | GREY | Converted | Converted | 1280x720 | 1 | 3.06 ms | 3 | 301.61 | 3.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGRA | R8 | Converted | Converted | 1280x720 | 1 | 2.86 ms | 3 | 322.64 | 2.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGRA | GREY | Converted | Converted | 1280x720 | 1 | 2.69 ms | 2 | 342.25 | 2.69 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RG24 | R8 | Converted | Converted | 1920x1080 | 1 | 6.05 ms | 2 | 342.58 | 6.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RG24 | GREY | Converted | Converted | 1920x1080 | 1 | 6.00 ms | 2 | 345.70 | 6.00 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGB3 | R8 | Converted | Converted | 1920x1080 | 1 | 5.96 ms | 2 | 348.05 | 5.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGB3 | GREY | Converted | Converted | 1920x1080 | 1 | 5.99 ms | 2 | 346.29 | 5.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGR3 | R8 | Converted | Converted | 1920x1080 | 1 | 5.85 ms | 2 | 354.69 | 5.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGR3 | GREY | Converted | Converted | 1920x1080 | 1 | 5.86 ms | 2 | 353.93 | 5.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BG24 | R8 | Converted | Converted | 1920x1080 | 1 | 5.82 ms | 2 | 356.54 | 5.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BG24 | GREY | Converted | Converted | 1920x1080 | 1 | 5.80 ms | 2 | 357.25 | 5.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGBA | R8 | Converted | Converted | 1920x1080 | 1 | 5.96 ms | 2 | 347.96 | 5.96 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | RGBA | GREY | Converted | Converted | 1920x1080 | 1 | 5.99 ms | 2 | 346.36 | 5.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGRA | R8 | Converted | Converted | 1920x1080 | 1 | 5.83 ms | 2 | 355.96 | 5.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
| convert_to_luma | packed-color weighted luma conversion | BGRA | GREY | Converted | Converted | 1920x1080 | 1 | 5.87 ms | 2 | 353.44 | 5.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 1 | 0 | no |
