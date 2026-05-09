# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| blur_box | separable sliding-window box blur, clamp border | R8 | R8 | Native | Native | 32x32 | 1 | 20.41 us | 19 | 50.17 | 20.41 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | R8 | GREY | Native | Native | 32x32 | 1 | 16.52 us | 16 | 61.99 | 16.52 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | R8 | Native | Native | 32x32 | 1 | 16.34 us | 15 | 62.67 | 16.34 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | GREY | GREY | Native | Native | 32x32 | 1 | 16.41 us | 16 | 62.40 | 16.41 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | R8 | Native | Native | 32x32 | 1 | 22.74 us | 22 | 45.03 | 22.74 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | NV12 | GREY | Native | Native | 32x32 | 1 | 16.41 us | 16 | 62.40 | 16.41 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 16.25 us | 15 | 63.01 | 16.25 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | YUYV | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 16.16 us | 15 | 63.37 | 16.16 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 21.25 us | 20 | 48.19 | 21.25 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RG24 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 20.75 us | 20 | 49.35 | 20.75 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 20.77 us | 20 | 49.30 | 20.77 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGB3 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 21.44 us | 20 | 47.76 | 21.44 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 20.59 us | 20 | 49.73 | 20.59 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGR3 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 20.42 us | 19 | 50.15 | 20.42 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 20.69 us | 20 | 49.49 | 20.69 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BG24 | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 20.35 us | 19 | 50.32 | 20.35 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 21.61 us | 21 | 47.39 | 21.61 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | RGBA | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 21.41 us | 20 | 47.83 | 21.41 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | R8 | DerivedLuma | DerivedLuma | 32x32 | 1 | 20.72 us | 20 | 49.42 | 20.72 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_box | separable sliding-window box blur, clamp border | BGRA | GREY | DerivedLuma | DerivedLuma | 32x32 | 1 | 20.37 us | 19 | 50.27 | 20.37 us | 512 B | 0.50 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | R8 | R8 | Native | n/a | 32x32 | 1 | 64.85 us | 63 | 15.79 | 64.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | GREY | R8 | Native | n/a | 32x32 | 1 | 63.77 us | 62 | 16.06 | 63.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | NV12 | R8 | Native | n/a | 32x32 | 1 | 63.45 us | 61 | 16.14 | 63.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 63.29 us | 61 | 16.18 | 63.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 72.40 us | 70 | 14.14 | 72.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 71.80 us | 70 | 14.26 | 71.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 71.44 us | 69 | 14.33 | 71.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 71.54 us | 69 | 14.31 | 71.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 71.97 us | 70 | 14.23 | 71.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_gaussian | separable binomial Gaussian blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 71.50 us | 69 | 14.32 | 71.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | R8 | R8 | Native | n/a | 32x32 | 1 | 172.41 us | 168 | 5.94 | 172.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | GREY | R8 | Native | n/a | 32x32 | 1 | 171.94 us | 167 | 5.96 | 171.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | NV12 | R8 | Native | n/a | 32x32 | 1 | 175.30 us | 171 | 5.84 | 175.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 171.91 us | 167 | 5.96 | 171.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 197.63 us | 193 | 5.18 | 197.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 196.86 us | 192 | 5.20 | 196.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 194.15 us | 189 | 5.27 | 194.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 197.90 us | 193 | 5.17 | 197.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 195.01 us | 190 | 5.25 | 195.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| blur_median | 3x3 windowed median blur, clamp border | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 193.71 us | 189 | 5.29 | 193.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 32x32 | 1 | 19.59 us | 19 | 52.27 | 19.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 32x32 | 1 | 19.10 us | 18 | 53.61 | 19.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 32x32 | 1 | 18.97 us | 18 | 53.98 | 18.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 18.84 us | 18 | 54.35 | 18.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 56.73 us | 55 | 18.05 | 56.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 56.51 us | 55 | 18.12 | 56.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 47.02 us | 45 | 21.78 | 47.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 47.01 us | 45 | 21.78 | 47.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 61.41 us | 59 | 16.67 | 61.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma | 3x3 i16 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 46.96 us | 45 | 21.81 | 46.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | R8 | R8 | Native | n/a | 32x32 | 1 | 10.25 us | 10 | 99.90 | 10.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | GREY | R8 | Native | n/a | 32x32 | 1 | 9.67 us | 9 | 105.89 | 9.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | NV12 | R8 | Native | n/a | 32x32 | 1 | 9.69 us | 9 | 105.68 | 9.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 8.60 us | 8 | 119.07 | 8.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 30.19 us | 29 | 33.92 | 30.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 29.24 us | 28 | 35.02 | 29.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 25.61 us | 25 | 39.98 | 25.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 26.99 us | 26 | 37.94 | 26.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 30.29 us | 29 | 33.81 | 30.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| edge_luma | 3x3 Laplacian edge response | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 24.85 us | 24 | 41.21 | 24.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | R8 | R8 | Native | n/a | 32x32 | 1 | 12.74 us | 12 | 80.37 | 12.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | GREY | R8 | Native | n/a | 32x32 | 1 | 12.42 us | 12 | 82.45 | 12.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | NV12 | R8 | Native | n/a | 32x32 | 1 | 12.35 us | 12 | 82.91 | 12.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 12.56 us | 12 | 81.52 | 12.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 44.59 us | 43 | 22.96 | 44.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 44.14 us | 43 | 23.20 | 44.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 36.92 us | 36 | 27.73 | 36.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 36.70 us | 35 | 27.90 | 36.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 44.27 us | 43 | 23.13 | 44.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sobel_edges | 3x3 Sobel edge magnitude | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 36.98 us | 36 | 27.69 | 36.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | R8 | R8 | Native | n/a | 32x32 | 1 | 19.82 us | 19 | 51.66 | 19.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | GREY | R8 | Native | n/a | 32x32 | 1 | 18.97 us | 18 | 53.98 | 18.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | NV12 | R8 | Native | n/a | 32x32 | 1 | 23.08 us | 22 | 44.37 | 23.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 18.95 us | 18 | 54.04 | 18.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 50.65 us | 49 | 20.22 | 50.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 50.52 us | 49 | 20.27 | 50.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 43.31 us | 42 | 23.64 | 43.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 42.30 us | 41 | 24.21 | 42.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 49.23 us | 48 | 20.80 | 49.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| compute_gradient | 3x3 Sobel magnitude and orientation | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 42.25 us | 41 | 24.24 | 42.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | R8 | R8 | Native | n/a | 32x32 | 1 | 22.73 us | 22 | 45.05 | 22.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | GREY | R8 | Native | n/a | 32x32 | 1 | 22.06 us | 21 | 46.42 | 22.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | NV12 | R8 | Native | n/a | 32x32 | 1 | 22.06 us | 21 | 46.42 | 22.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 22.10 us | 21 | 46.33 | 22.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 56.84 us | 55 | 18.02 | 56.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 56.56 us | 55 | 18.10 | 56.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 47.81 us | 46 | 21.42 | 47.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 47.75 us | 46 | 21.44 | 47.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 57.31 us | 55 | 17.87 | 57.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| convolve_luma_f32 | 3x3 f32 sharpen convolution, clamp border | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 47.78 us | 46 | 21.43 | 47.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | R8 | R8 | Native | n/a | 32x32 | 1 | 1.86 us | 1 | 550.54 | 1.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | GREY | R8 | Native | n/a | 32x32 | 1 | 1.54 us | 1 | 664.94 | 1.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| contrast_stretch | linear low/high contrast stretch | NV12 | R8 | Native | n/a | 32x32 | 1 | 1.53 us | 1 | 669.28 | 1.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | R8 | R8 | Native | n/a | 32x32 | 1 | 1.95 us | 1 | 525.13 | 1.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | GREY | R8 | Native | n/a | 32x32 | 1 | 1.72 us | 1 | 595.00 | 1.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| min_max_normalize | linear min/max normalization | NV12 | R8 | Native | n/a | 32x32 | 1 | 1.70 us | 1 | 602.35 | 1.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | R8 | R8 | Native | n/a | 32x32 | 1 | 710 ns | 0 | 1442.25 | 710 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | GREY | R8 | Native | n/a | 32x32 | 1 | 520 ns | 0 | 1969.23 | 520 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| apply_lut | in-place lookup table transform | NV12 | R8 | Native | n/a | 32x32 | 1 | 510 ns | 0 | 2007.84 | 510 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | R8 | R8 | Native | n/a | 32x32 | 1 | 212.00 us | 207 | 4.83 | 212.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | GREY | R8 | Native | n/a | 32x32 | 1 | 205.11 us | 200 | 4.99 | 205.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | NV12 | R8 | Native | n/a | 32x32 | 1 | 204.72 us | 199 | 5.00 | 204.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 204.54 us | 199 | 5.01 | 204.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 249.63 us | 243 | 4.10 | 249.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 249.50 us | 243 | 4.10 | 249.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 248.06 us | 242 | 4.13 | 248.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 253.01 us | 247 | 4.05 | 253.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 249.16 us | 243 | 4.11 | 249.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_bilateral | 3x3 bilateral filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 247.79 us | 241 | 4.13 | 247.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | R8 | R8 | Native | n/a | 32x32 | 1 | 178.38 us | 174 | 5.74 | 178.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | GREY | R8 | Native | n/a | 32x32 | 1 | 177.24 us | 173 | 5.78 | 177.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | NV12 | R8 | Native | n/a | 32x32 | 1 | 176.73 us | 172 | 5.79 | 176.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 176.97 us | 172 | 5.79 | 176.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 202.41 us | 197 | 5.06 | 202.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 201.86 us | 197 | 5.07 | 201.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 208.15 us | 203 | 4.92 | 208.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 203.78 us | 199 | 5.02 | 203.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 207.86 us | 202 | 4.93 | 207.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_local | 3x3 local median rank filter, clamp border | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 210.08 us | 205 | 4.87 | 210.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | R8 | R8 | Native | n/a | 32x32 | 1 | 208.26 us | 203 | 4.92 | 208.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | GREY | R8 | Native | n/a | 32x32 | 1 | 211.42 us | 206 | 4.84 | 211.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | NV12 | R8 | Native | n/a | 32x32 | 1 | 203.48 us | 198 | 5.03 | 203.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 202.28 us | 197 | 5.06 | 202.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 227.86 us | 222 | 4.49 | 227.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 231.68 us | 226 | 4.42 | 231.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 226.54 us | 221 | 4.52 | 226.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 225.16 us | 219 | 4.55 | 225.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 226.69 us | 221 | 4.52 | 226.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| denoise_speckles | 3x3 local median speckle denoise | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 229.11 us | 223 | 4.47 | 229.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | R8 | R8 | Native | n/a | 32x32 | 1 | 167.62 us | 163 | 6.11 | 167.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | GREY | R8 | Native | n/a | 32x32 | 1 | 167.43 us | 163 | 6.12 | 167.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | NV12 | R8 | Native | n/a | 32x32 | 1 | 167.28 us | 163 | 6.12 | 167.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 166.79 us | 162 | 6.14 | 166.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 192.28 us | 187 | 5.33 | 192.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 191.89 us | 187 | 5.34 | 191.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 191.89 us | 187 | 5.34 | 191.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 193.13 us | 188 | 5.30 | 193.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 194.79 us | 190 | 5.26 | 194.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| difference_of_gaussians | separable binomial difference of Gaussians | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 197.53 us | 192 | 5.18 | 197.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | R8 | R8 | Native | n/a | 32x32 | 1 | 64.09 us | 62 | 15.98 | 64.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | GREY | R8 | Native | n/a | 32x32 | 1 | 63.50 us | 62 | 16.13 | 63.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | NV12 | R8 | Native | n/a | 32x32 | 1 | 63.54 us | 62 | 16.12 | 63.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 63.79 us | 62 | 16.05 | 63.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 73.52 us | 71 | 13.93 | 73.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 73.52 us | 71 | 13.93 | 73.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 72.96 us | 71 | 14.03 | 72.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 72.78 us | 71 | 14.07 | 72.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 73.40 us | 71 | 13.95 | 73.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| laplacian_of_gaussian | separable binomial Gaussian plus 3x3 Laplacian | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 72.92 us | 71 | 14.04 | 72.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | R8 | R8 | Native | n/a | 32x32 | 1 | 3.87 us | 3 | 264.53 | 3.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | GREY | R8 | Native | n/a | 32x32 | 1 | 3.30 us | 3 | 310.30 | 3.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| non_max_suppression | Sobel-gradient directional non-maximum suppression | NV12 | R8 | Native | n/a | 32x32 | 1 | 3.27 us | 3 | 313.15 | 3.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | R8 | R8 | Native | n/a | 32x32 | 1 | 33.27 us | 32 | 30.78 | 33.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | GREY | R8 | Native | n/a | 32x32 | 1 | 32.53 us | 31 | 31.48 | 32.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | NV12 | R8 | Native | n/a | 32x32 | 1 | 32.57 us | 31 | 31.44 | 32.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 31.61 us | 30 | 32.39 | 31.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 37.13 us | 36 | 27.58 | 37.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 36.41 us | 35 | 28.12 | 36.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 34.92 us | 34 | 29.32 | 34.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 34.63 us | 33 | 29.57 | 34.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 35.69 us | 34 | 28.69 | 35.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| build_pyramid | iterative half-scale luma image pyramid build | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 34.60 us | 33 | 29.59 | 34.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | R8 | R8 | Native | n/a | 32x32 | 1 | 2.93 us | 2 | 349.49 | 2.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | GREY | R8 | Native | n/a | 32x32 | 1 | 2.25 us | 2 | 455.11 | 2.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gamma_correction | in-place gamma lookup-table correction | NV12 | R8 | Native | n/a | 32x32 | 1 | 2.28 us | 2 | 449.12 | 2.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | R8 | R8 | Native | n/a | 32x32 | 1 | 2.14 us | 2 | 478.50 | 2.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | GREY | R8 | Native | n/a | 32x32 | 1 | 1.85 us | 1 | 553.51 | 1.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equalize_histogram | CDF histogram equalization | NV12 | R8 | Native | n/a | 32x32 | 1 | 1.80 us | 1 | 568.89 | 1.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | R8 | R8 | Native | n/a | 32x32 | 1 | 173.74 us | 169 | 5.89 | 173.74 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | GREY | R8 | Native | n/a | 32x32 | 1 | 172.78 us | 168 | 5.93 | 172.78 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | NV12 | R8 | Native | n/a | 32x32 | 1 | 175.61 us | 171 | 5.83 | 175.61 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 173.08 us | 169 | 5.92 | 173.08 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 173.52 us | 169 | 5.90 | 173.52 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 173.27 us | 169 | 5.91 | 173.27 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 173.70 us | 169 | 5.90 | 173.70 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 176.75 us | 172 | 5.79 | 176.75 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 173.31 us | 169 | 5.91 | 173.31 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| unsharp_mask | separable Gaussian unsharp mask | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 173.60 us | 169 | 5.90 | 173.60 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | R8 | R8 | Native | n/a | 32x32 | 1 | 173.96 us | 169 | 5.89 | 173.96 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | GREY | R8 | Native | n/a | 32x32 | 1 | 173.72 us | 169 | 5.89 | 173.72 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | NV12 | R8 | Native | n/a | 32x32 | 1 | 173.75 us | 169 | 5.89 | 173.75 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 173.23 us | 169 | 5.91 | 173.23 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 172.36 us | 168 | 5.94 | 172.36 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 171.98 us | 167 | 5.95 | 171.98 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 172.15 us | 168 | 5.95 | 172.15 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 172.02 us | 167 | 5.95 | 172.02 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 177.12 us | 172 | 5.78 | 177.12 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| high_boost_sharpen | separable Gaussian high-boost sharpening | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 172.87 us | 168 | 5.92 | 172.87 us | 1.00 KiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 32x32 | 1 | 18.01 us | 17 | 56.86 | 18.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 32x32 | 1 | 17.25 us | 16 | 59.36 | 17.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 32x32 | 1 | 17.23 us | 16 | 59.43 | 17.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
