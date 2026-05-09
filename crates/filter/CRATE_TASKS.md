# eidos-filter Task List

Filter crate. This crate owns local and global image enhancement kernels over luma/color-readable frames: blur, convolution, edges, sharpening, denoise, histogram enhancement, and derivative filters. It consumes `eidos-sampling` for border/interpolation policy and should not own binary mask morphology or detector pipelines.

## Identity

- [x] Own luma filtering and enhancement operations.
- [x] Own convolution and edge kernels.
- [x] Add broader denoise, sharpen, pyramid, and frequency-like filter coverage.
- [x] Use `eidos-sampling` for border/sample policy instead of private sampling logic.
- [x] Keep thresholding/binary morphology in `eidos-mask`.

## CV Method Ownership

- [x] Blur / smoothing
  - [x] Box blur
  - [ ] Separable box blur optimized path
  - [x] Gaussian blur
    - [x] Separable integer Gaussian/binomial weights
    - [x] Border policy through `eidos-sampling`
    - [x] Luma-readable source support through `eidos-frame`
  - [x] Median blur
    - [x] Square radius window
    - [x] Border policy through `eidos-sampling`
    - [x] Luma-readable source support through `eidos-frame`
  - [x] Bilateral filter
  - [ ] Guided-filter decision
  - [x] Formats: luma-readable first-class formats
  - [x] Reusable row/kernel scratch
  - [x] Benchmark/regression coverage
- [x] Convolution
  - [x] Static luma kernel
  - [x] Divisor/offset/normalization
  - [ ] Separable kernels
  - [x] Arbitrary f32 kernels
  - [x] Kernel anchor policy
  - [x] Border policy from `eidos-sampling`
  - [x] Precomputed kernel plan
  - [x] Benchmark/regression coverage
- [x] Edge/gradient filters
  - [x] Sobel
  - [x] Laplacian
  - [x] Scharr
    - [x] 3x3 Scharr X/Y kernels
    - [x] Magnitude projection into edge frame
    - [x] Border policy through `eidos-sampling`
  - [x] Prewitt
    - [x] 3x3 Prewitt X/Y kernels
    - [x] Magnitude projection into edge frame
    - [x] Border policy through `eidos-sampling`
  - [x] Roberts
  - [x] Difference of Gaussian
  - [x] Laplacian of Gaussian
  - [x] Gradient magnitude/orientation output
    - [x] Magnitude-only output path
    - [x] Optional u8 orientation map
    - [x] Sobel/Scharr/Prewitt directional kernel support
  - [x] Non-maximum suppression helper
  - [ ] Canny stage ownership decision
  - [x] Benchmark/regression coverage
- [x] Intensity transforms
  - [x] Gamma correction
  - [x] Histogram equalization
  - [x] CLAHE contract
  - [x] CLAHE implementation completion
    - [x] Tile-local histogram equalization
    - [x] Clip-limit redistribution
    - [x] In-place luma frame remap
    - [x] Padding preservation coverage
  - [x] Contrast stretching
  - [x] Normalize/min-max
  - [x] LUT application
  - [ ] Masked histogram/equalization handoff with `eidos-color`
  - [x] Benchmark/regression coverage
- [x] Sharpening
  - [x] Unsharp mask
    - [x] Gaussian-blurred luma baseline
    - [x] Configured amount with clamp/round policy
    - [x] In-place luma frame update
  - [x] High-boost filter
  - [ ] Laplacian sharpen
  - [x] Configured clipping/rounding policy
  - [x] Benchmark/regression coverage
- [x] Denoise filters
  - [x] Median blur optimized path
  - [x] Bilateral filter optimized path
  - [ ] Non-local means decision
  - [x] Speckle/noise reduction for binary-prep workflows
  - [x] Edge-preserving smoothing policy
  - [x] Benchmark/regression coverage
- [x] Image pyramids
  - [x] Gaussian pyramid down
  - [ ] Laplacian pyramid
  - [x] Half/quarter scale filter kernels
  - [x] Scratch reuse for multi-level output
  - [x] Boundary with `eidos-geometry` resize
  - [x] Benchmark/regression coverage
- [x] Rank/local statistics filters
  - [x] Min/max filter
  - [x] Percentile filter
  - [x] Local mean/variance
  - [x] Benchmark/regression coverage
- [ ] Frequency/texture filters
  - [ ] Gabor filter
  - [ ] Difference-of-box texture response
  - [ ] FFT-backed filters decision
  - [ ] Frequency-domain API boundary
  - [ ] Benchmark/regression coverage

## Format Targets

- [x] R8/GREY
- [x] RGB/BGR/RGBA/BGRA through luma access where operation is luma-defined
- [x] NV12/YUYV through luma access
- [ ] High-bit-depth luma
- [x] Packed-color filtering only when operation is explicitly channel-wise
