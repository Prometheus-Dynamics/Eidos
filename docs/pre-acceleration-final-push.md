# Pre-Acceleration Final Push

This document tracks the last scalar cleanup pass before adding SIMD, NEON,
rayon, or other acceleration-specific implementations.

## Current OpenCV Gap Targets

The current joined report is
`metrics/opencv-eidos-overlap-rerun-2026-05-12.md`, generated at 1920x1080
across gradient, random, sparse, dense, equal_rows, flat, and camera_frame
fixtures. OpenCV was run single-threaded with optimized and scalar-ish modes;
the gaps below use optimized OpenCV.

| Area | Gap | Scratch | Target |
| --- | ---: | ---: | --- |
| Contour Suzuki-Abe CCOMP | faster except sparse at `1.44-1.47x` | `224 B-4.56 MiB` | keep speed, reduce active label-plane memory |
| Bayer bilinear demosaic | `4.65-5.15x` | `0 B` | reduce row-pair algebra and write-path overhead |
| Mask downscale factor 2 | `2.16-5.25x` | `0 B` | specialize exact 2x2 average without changing output |
| Lab to RGB | worst `2.53x` | `0 B` | reduce inverse Lab nonlinear conversion cost |
| Unsharp/high-boost | `2.19-2.34x` | `75.25 KiB` | fuse row-ring blur and blend/combine work further |
| Difference of Gaussians | `1.88-2.21x` | `30.07 KiB` | dual-radius row-ring fusion with exact binomial kernels |
| Adaptive Gaussian threshold | `1.62-1.68x` | `20.68 KiB` | tighten radius-3 native/YUYV row kernels |
| Bilateral radius 1 | `1.59-1.65x` | `9.66 KiB` | reduce per-neighbor loads/divides in exact 3x3 mode |
| Motion absdiff/scene edge cases | `1.52-1.64x` | `0 B` | specialize native row accumulators |

## Rejected During This Pass

- Rejected: replacing factor-2 downscale `chunks_exact`/zip traversal with
  manual direct indexing. It preserved the exact 2x2 average but regressed the
  1920x1080 fixture run from roughly `294-340 us` to roughly `368-430 us`.
  Keep the current iterator-shaped kernel until a stronger implementation is
  proven.
- Rejected: shrinking inactive contour fallback buffers before metrics. The
  high contour scratch is mostly active algorithm state, not stale capacity:
  random/gradient use the wider Suzuki label plane plus hierarchy side tables.
  Lowering reported scratch without lowering peak active working memory would
  hide the CM5 risk.
- Rejected: moving mask downscale factor-2 into a backend trait boundary. A
  same-session rerun showed the old baseline had run-to-run noise, but the
  backend-trait shape still regressed the current flat kernel from `356.38 us`
  average to `441.07 us` average at 1920x1080. That is roughly `+84.70 us`
  average, not a small constant dispatch cost.

## Architecture Split Experiment

Focused runs at 1920x1080 across gradient, random, sparse, dense, equal_rows,
flat, and camera_frame fixtures.

| Operation | Split Shape | Result | Decision |
| --- | --- | ---: | --- |
| Mask downscale factor 2 | static backend trait around exact 2x2 row kernel | current flat `356.38 us`; backend trait `441.07 us`; `+84.70 us` avg | rejected |
| Mask downscale factor 2 | plain module split with same scalar kernel shape | current flat `356.38 us`; final split module `309.20 us`; `-47.18 us` avg | accepted |
| Bilateral radius 1 | static backend trait for 3x3 interior sample accumulator | avg `1.002x`, worst `1.05x`, best `0.96x` | accepted |

Rule from this pass: backend boundaries must be coarse enough to avoid taxing a
tiny scalar hot loop. Bilateral has enough arithmetic per backend call for its
split to inline cleanly. Downscale does not tolerate the tested backend-trait
shape, but a plain module split with the same scalar kernel shape was neutral to
positive. For small kernels, prefer a plain module split or const-generic helper
first, and only introduce an execution backend after a focused before/after
proves the overhead is neutral.

## Contour Memory Plan

Contour speed is no longer the primary issue. The active memory shape is.

Valid scalar options:

- Add an explicit compact-label Suzuki CCOMP mode that uses a `u16`/`u32`
  state choice without retaining lower-width attempts. This must report peak
  active scratch honestly.
- Replace sparse/equal-row full padded byte state with row-run state only if
  the Suzuki-Abe neighbor mutation and CCOMP hierarchy rules can be preserved.
- Add a separate external-only Suzuki mode for callers that do not require
  holes/hierarchy. Do not silently substitute it for CCOMP.
- Add operation policy for retaining vs releasing large reusable buffers after
  a frame. This affects retained memory, not peak scratch, and should be
  reported separately.

Invalid shortcut:

- Do not lower scratch metrics by dropping buffers after the algorithm has
  already needed them. Metrics must reflect peak working memory.

## File Structure State

Several modules are now too monolithic for acceleration work:

| File | Lines | Issue |
| --- | ---: | --- |
| `crates/contour/src/finder.rs` | ~3.3k | multiple algorithms, label planes, Suzuki variants, component scans, metrics |
| `crates/mask/src/threshold/kernels.rs` | ~2.9k | fixed/adaptive/hysteresis/native/packed kernels in one file |
| `crates/mask/src/filters/kernels.rs` | ~2.7k | downscale, flood/hole ops, morphology, skeleton, hysteresis-adjacent helpers |
| `crates/filter/src/edges/kernels.rs` | ~2.4k | edge families and format-native kernels mixed together |
| `crates/filter/src/blur/kernels.rs` | ~2.3k | Gaussian/median/bilateral/local row machinery together |
| `crates/color/src/ops/kernels.rs` | ~1.8k | packed conversions, Bayer, Lab/HSV, and helper tables together |
| `crates/benches/src/support.rs` | ~4.6k | support matrix, fixture generation, runners, markdown, operation dispatch |

## Recommended Layout Before SIMD/Rayon

Use one operation family per module, with scalar kept as the reference
implementation and acceleration behind explicit submodules.

Recommended pattern:

```text
src/
  ops/
    bayer/
      mod.rs
      scalar.rs
      scalar_bilinear.rs
      scalar_green_smoothed.rs
      simd.rs        # feature-gated later
      neon.rs        # feature-gated later
      tests.rs
    lab/
      mod.rs
      scalar.rs
      tables.rs
      simd.rs
```

For mask/contour:

```text
crates/contour/src/
  finder/
    mod.rs
    config.rs
    raster_boundary.rs
    suzuki_abe_ccomp/
      mod.rs
      u8_padded.rs
      i16.rs
      i32.rs
      border_follow.rs
      hierarchy.rs
    connected_components.rs
    metrics.rs
```

For benchmarks:

```text
crates/benches/src/
  support/
    mod.rs
    matrix.rs
    fixtures.rs
    runners/
      mask.rs
      color.rs
      filter.rs
      contour.rs
      motion.rs
    reports.rs
```

## Acceleration Integration Rules

- Scalar modules remain the correctness reference and must be callable in
  tests/benches.
- Acceleration modules must not change algorithm names. If the algorithm
  changes, add a new explicit mode.
- SIMD/Rayon dispatch should live at the operation boundary, not inside every
  inner helper.
- Scratch accounting must report peak active working memory and retained
  reusable capacity separately when possible.
- Bench reports should always include fixture, format, operation mode, selected
  path, scratch, and OpenCV ratio.
