# Eidos Support Matrix

| Crate | Operation | Method | Input | Output | Path | Reads/px | Writes/px | Scratch | Materializes | Bench |
| --- | --- | --- | --- | --- | --- | ---: | ---: | --- | --- | --- |
| mask | threshold | fixed scalar threshold over luma source | R8 | R8 | Native | 1 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | R8 | GREY | Native | 1 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | GREY | R8 | Native | 1 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | GREY | GREY | Native | 1 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | NV12 | R8 | Native | 1 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | NV12 | GREY | Native | 1 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | YUYV | R8 | DerivedLuma | 2 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | YUYV | GREY | DerivedLuma | 2 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | RG24 | R8 | DerivedLuma | 3 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | RG24 | GREY | DerivedLuma | 3 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | RGB3 | R8 | DerivedLuma | 3 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | RGB3 | GREY | DerivedLuma | 3 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | BGR3 | R8 | DerivedLuma | 3 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | BGR3 | GREY | DerivedLuma | 3 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | BG24 | R8 | DerivedLuma | 3 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | BG24 | GREY | DerivedLuma | 3 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | RGBA | R8 | DerivedLuma | 4 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | RGBA | GREY | DerivedLuma | 4 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | BGRA | R8 | DerivedLuma | 4 | 1 | no | no | yes |
| mask | threshold | fixed scalar threshold over luma source | BGRA | GREY | DerivedLuma | 4 | 1 | no | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | 1 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | 1 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | 1 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | 1 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | 1 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | 1 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | 2 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | 2 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | 3 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | 3 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | 3 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | 3 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | 3 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | 3 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | 3 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | 3 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | 4 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | 4 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | 4 | 1 | yes | no | yes |
| filter | blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | 4 | 1 | yes | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | RG24 | R8 | Converted | 3 | 1 | no | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | RG24 | GREY | Converted | 3 | 1 | no | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | RGB3 | R8 | Converted | 3 | 1 | no | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | RGB3 | GREY | Converted | 3 | 1 | no | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | BGR3 | R8 | Converted | 3 | 1 | no | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | BGR3 | GREY | Converted | 3 | 1 | no | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | BG24 | R8 | Converted | 3 | 1 | no | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | BG24 | GREY | Converted | 3 | 1 | no | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | RGBA | R8 | Converted | 4 | 1 | no | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | RGBA | GREY | Converted | 4 | 1 | no | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | BGRA | R8 | Converted | 4 | 1 | no | no | yes |
| color | convert_to_luma | packed-color weighted luma conversion | BGRA | GREY | Converted | 4 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | R8 | R8 | Native | 2 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | R8 | GREY | Native | 2 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | GREY | R8 | Native | 2 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | GREY | GREY | Native | 2 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | NV12 | R8 | Native | 2 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | NV12 | GREY | Native | 2 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | YUYV | R8 | DerivedLuma | 4 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | YUYV | GREY | DerivedLuma | 4 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | RG24 | R8 | DerivedLuma | 6 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | RG24 | GREY | DerivedLuma | 6 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | RGB3 | R8 | DerivedLuma | 6 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | RGB3 | GREY | DerivedLuma | 6 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | BGR3 | R8 | DerivedLuma | 6 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | BGR3 | GREY | DerivedLuma | 6 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | BG24 | R8 | DerivedLuma | 6 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | BG24 | GREY | DerivedLuma | 6 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | RGBA | R8 | DerivedLuma | 8 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | RGBA | GREY | DerivedLuma | 8 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | BGRA | R8 | DerivedLuma | 8 | 1 | no | no | yes |
| motion | difference | absolute luma difference with threshold | BGRA | GREY | DerivedLuma | 8 | 1 | no | no | yes |
| geometry | resize_nearest | nearest-neighbor resampling | R8 | R8 | Native | 1 | 1 | no | no | yes |
| geometry | resize_nearest | nearest-neighbor resampling | GREY | GREY | Native | 1 | 1 | no | no | yes |
| geometry | resize_nearest | nearest-neighbor resampling | RG24 | RG24 | Native | 3 | 3 | no | no | yes |
| geometry | resize_nearest | nearest-neighbor resampling | RGB3 | RGB3 | Native | 3 | 3 | no | no | yes |
| geometry | resize_nearest | nearest-neighbor resampling | BGR3 | BGR3 | Native | 3 | 3 | no | no | yes |
| geometry | resize_nearest | nearest-neighbor resampling | BG24 | BG24 | Native | 3 | 3 | no | no | yes |
| geometry | resize_nearest | nearest-neighbor resampling | RGBA | RGBA | Native | 4 | 4 | no | no | yes |
| geometry | resize_nearest | nearest-neighbor resampling | BGRA | BGRA | Native | 4 | 4 | no | no | yes |
| contour | connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | R8 | R8 | Native | 1 | 0 | yes | no | yes |
| contour | connected_component_boundaries | flood-fill connected components, boundary pixels, background-component hole hierarchy | GREY | GREY | Native | 1 | 0 | yes | no | yes |
