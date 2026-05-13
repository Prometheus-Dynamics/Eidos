# SIMD/X86 Acceleration Plan

Scope: add real `simd`/`x86` acceleration crate by crate. Do not add NEON in this pass. `x86` means runtime-dispatched x86/x86_64 intrinsics behind crate feature gates. `simd` remains the portable feature name, but stable `std::simd` is not available on the current toolchain, so portable SIMD should stay as wiring or use a proven safe crate only after a separate decision.

## Rules

- Scalar remains the correctness oracle.
- `x86` backends must be feature-gated and target-gated.
- Runtime detection is required for optional x86 ISA levels such as SSSE3, SSE4.1, AVX2, and AVX512.
- Unsafe is allowed only inside backend modules that need intrinsics.
- Every backend needs before/after metrics on at least `random`, `gradient`, and `camera_frame` fixtures at 1080p.
- Keep a backend only if it improves real fixtures or is required shared infrastructure for an immediately following measured win.
- No algorithm changes: backend output must match the named scalar algorithm.
- No rayon in this pass unless a later task explicitly changes scope.

## Shared Setup

| Status | Task |
| --- | --- |
| [x] | Add `simd`, `x86`, and `neon` feature names to `eidos-frame` so shared frame kernels can actually be accelerated. |
| [x] | Wire `eidos-color/x86` and `eidos-motion/x86` through to `eidos-frame/x86`. |
| [x] | Isolate unsafe in `eidos-frame::pixels::x86`; keep the rest of `eidos-frame` at `unsafe_code = "deny"`. |
| [x] | Add first real SSSE3 packed luma conversion backend and prove scalar vs `--features x86`. |
| [x] | Add focused parity tests for x86 row kernels against scalar across non-multiple-of-vector widths. |
| [x] | Add a metrics marker or support-matrix field that reports selected backend: scalar, x86-ssse3, x86-avx2, etc. Support-matrix benchmark and crate metric markdown now include a conservative `Backend` column for known x86 row-kernel dispatches. |
| [x] | Add focused parity tests for packed x86 row kernels against scalar across all packed layouts and non-multiple-of-vector widths. |
| [x] | Add CI/build check that `--all-features` builds on non-x86 targets without compiling x86-only modules. CI now checks `cargo check --workspace --all-features --target aarch64-unknown-linux-gnu`; local x86-gated crates pass the same target check, while full workspace local validation needs the AArch64 C toolchain used by CI for `minifb`. |

## Crate Order

1. `frame`: shared pixel/luma/difference primitives.
2. `color`: packed color conversion and channel transforms.
3. `mask`: threshold and mask byte kernels.
4. `motion`: frame difference, scene scoring, background update byte/float kernels.
5. `filter`: Gaussian-family, median, edge, bilateral, packed luma row rings.
6. `geometry`: warp/remap/interpolation kernels.
7. `draw`: fills, blends, mask overlay, packed pixel writes.
8. `contour`: scan helpers only; border following mostly stays scalar.
9. `aruco` and `detectors`: threshold/warp/bit sampling helpers after upstream crates are accelerated.
10. `sampling`: interpolation primitives used by geometry/filter/detectors.
11. `temporal`, `calibration`, `io`, `core`, `scratch`, `macros`, `test-fixtures`, `eidos`: mostly wiring or no SIMD work unless benches identify a hot kernel.

## `eidos-frame`

| Status | Task | Bench Target |
| --- | --- | --- |
| [x] | SSSE3 packed `RGB3/BGR3/RGBA/BGRA -> luma row` backend. | `color::convert_to_luma` packed, 1080p fixtures. Current win: about 55-59%. |
| [x] | Add backend reporting for packed luma dispatch. | Metrics now show packed luma consumers as `x86-ssse3` when the `x86` feature and runtime SSSE3 are present, otherwise `scalar`. |
| [x] | Add AVX2 packed luma backend if SSSE3 becomes shuffle-bound. | Current SSSE3 packed luma conversion is not the active bottleneck: 1080p packed `convert_to_luma` is ~364-608 us with 0 B scratch versus ~789-917 us scalar across random/gradient/camera-frame. Keep AVX2 deferred until profiling shows shuffle pressure after larger downstream kernels are accelerated. |
| [x] | Add x86 byte-threshold row primitive for native luma rows. | `mask::threshold` native 1080p average: 51.96 us scalar -> 50.22 us x86 across random/gradient/camera_frame. |
| [x] | Add x86 byte absolute-difference primitive for native luma rows. | `motion::difference` native 1080p average: 82.96 us scalar -> 73.91 us x86 across random/gradient/camera_frame. |
| [x] | Add x86 native luma sum-of-absolute-differences primitive. | `motion::scene_change` native 1080p average: 870.13 us scalar -> 60.28 us x86 across random/gradient/camera_frame. |
| [x] | Add x86 binary mask combine and byte invert row primitives. | `mask::combine` native 1080p average: 1.37 ms scalar -> 61.12 us x86; `invert` average: 33.16 us -> 31.67 us. |
| [x] | Revisit packed difference only after native byte diff is vectorized; first SSSE3 attempt did not move `threshold_difference`. | Added shared SSSE3 packed luma thresholded-difference rows for all RGB/BGR/RGBA/BGRA layout pairs. 1080p `motion::threshold_difference` random RGBA/BGRA improved from ~9.75-10.27 ms scalar to ~5.29-5.39 ms x86, 0 B temp/output alloc and 5.66 KiB scratch unchanged. Gradient/camera packed rows remain ~5.1-5.3 ms because hysteresis/state work dominates once luma difference is no longer the worst piece. |
| [x] | Add reusable row-kernel API so crates can call packed luma SIMD without duplicating intrinsics. | Color/mask/filter packed luma consumers; frame owns the unsafe backend surface. |
| [x] | Add shared x86 horizontal 3-tap luma row primitives for `u16` and `u32` sums. | Gaussian-family filter rows; parity tested across vector tails. |
| [x] | Add shared SSSE3 exact 2x2 byte downscale row primitive. | `mask::downscale` 1080p average: 58.47 us scalar -> 41.42 us x86; zero scratch. |

## `eidos-color`

| Status | Task | Bench Target |
| --- | --- | --- |
| [x] | Route `convert_to_luma` packed formats through `eidos-frame` packed luma row backend. | Packed luma conversion. |
| [x] | Add x86 packed RGBA/BGRA channel swap/copy helpers. | `channel_swap` RGBA/BGRA 1080p average: 721.00 us scalar -> 184.49 us x86 across random/gradient/camera_frame. RGB/BGR 3-byte remains scalar. |
| [x] | Add x86 alpha premultiply for RGBA/BGRA; keep unpremultiply scalar. | Premultiply 1080p average: 3.54 ms scalar -> 723.72 us x86 across random/gradient/camera_frame. Unpremultiply stayed scalar/no material win. |
| [x] | Add x86 RGB <-> YCbCr packed transform for RGBA/BGRA rows. | RGBA/BGRA 1080p candidates: `rgb_to_ycbcr` 6.70 ms -> 2.66 ms; `ycbcr_to_rgb` 8.80 ms -> 2.48 ms across random/gradient/camera_frame. RGB/BGR 3-byte paths remain scalar. |
| [x] | Add x86 HSV/HSL range support only if scalar color mask remains hot after luma work. | Not hot enough for an initial backend: 1080p `threshold_color` packed random/gradient/camera-frame is ~3.45-3.61 ms with 0 B scratch; NV12 is ~75-91 us, YUYV ~2.07-2.16 ms. Keep scalar for now. |
| [x] | Investigate RGB -> Lab SIMD feasibility after rounding/tolerance tests are locked. | Current scalar/table path is zero-scratch and mostly under target: 1080p `rgb_to_lab` ~6.6-8.8 ms. `lab_to_rgb` same-layout rows now use a direct inverse-Lab row loop instead of the generic closure transform: random 3-byte layouts moved from ~11.15-11.59 ms to ~10.77-11.13 ms, gradient from ~9.06-9.31 ms to ~8.70-9.07 ms, and camera-frame from ~6.25-6.49 ms to ~5.65-5.88 ms. Do not add SIMD until a dedicated Lab tolerance suite is in place, because rounding drift is the main risk. |
| [x] | Keep Bayer demosaic in `color`, but implement after filter-style stencil patterns are settled. | Current bilinear Bayer is zero-scratch and below target: 1080p `bayer_demosaic_bilinear_3x3_to_rgb` ~2.8-3.1 ms across random/gradient/camera-frame. A safe 4-byte packed writer trial for RGBA/BGRA was rejected because it regressed rows by roughly 20-250 us; keep scalar byte stores until a real backend can preserve exact bilinear semantics and beat the current row-pair algebra. |

## `eidos-mask`

| Status | Task | Bench Target |
| --- | --- | --- |
| [x] | Use shared x86 native luma threshold primitive for R8/GREY/NV12 rows. | `mask::threshold` native 1080p average: 51.96 us scalar -> 50.22 us x86. |
| [x] | Add x86 packed fixed threshold via shared packed luma + compare, only if it beats current scalar packed threshold. | `mask::threshold` packed: 1080p packed fixtures improved from ~872 us-1.16 ms scalar to ~399-698 us x86, 1.32x-2.83x faster, 0 B scratch. |
| [x] | Add x86 mask combine byte ops: and/or/xor/not/subtract. | `combine_masks` native 1080p average: 1.37 ms scalar -> 61.12 us x86; `invert_mask` average: 33.16 us -> 31.67 us. |
| [x] | Add x86 morphology row helpers for rectangular 3x3/5x5 byte windows if scalar remains over target. | 3x3 rectangular erode/dilate/gradient inner rows added with scalar edge handling preserved; 1080p morphology improved from ~7.27-8.18 ms scalar to ~687-792 us x86, 9.48x-11.85x faster, 0 B scratch. 5x5 remains future work if radius-2 benches are hot. |
| [x] | Add x86 downscale factor-2/average row kernels. | `downscale` factor 2 1080p average: 58.47 us scalar -> 41.42 us x86 across random/gradient/camera_frame; no scratch change. |
| [x] | Keep connected components, flood fill, watershed, contours handoff scalar-first; only scan/clear/fill helpers are SIMD candidates. | Benchmarked mask fill/clear cleanup spans with shared SSE2 `u8` fill and rejected it: 1080p mask fill regressed from ~24.98-28.98 us scalar to ~29.01-33.09 us x86, while clear-border was mixed/noisy and traversal dominated. Keep these scalar/std-slice fill paths for now. |

## `eidos-motion`

| Status | Task | Bench Target |
| --- | --- | --- |
| [x] | Use shared x86 native byte abs-diff primitive for `absolute_difference`. | Covered by native `difference` row path: 82.96 us scalar -> 73.91 us x86 average. |
| [x] | Use shared x86 native thresholded-diff primitive for `threshold_difference`. | Covered by native `difference` row path: 18/18 native fixture/format cases improved. |
| [x] | Add x86 packed thresholded-diff only if a redesigned kernel beats scalar; first SSSE3 packed attempt was neutral. | Implemented in `eidos-frame` as a shared packed luma-difference row backend, with `eidos-motion` picking it up through the existing row API. Correctness is covered against scalar oracle for every packed layout pair, width tails, and Absolute/CurrentBrighter/CurrentDarker modes. |
| [x] | Add x86 scene-change native abs-diff sum using vector widened partial sums. | Native 1080p average: 870.13 us scalar -> 60.28 us x86; 9/9 native fixture/format cases improved. |
| [x] | Add x86 packed scene-change sum by combining packed luma SIMD with vector abs/sum. | Same-layout packed `scene_change` 1080p fixtures improved from ~2.60-4.89 ms scalar to ~803-826 us x86, 3.23x-6.09x faster, 0 B scratch. Mixed packed layouts remain scalar. |
| [x] | Add x86 running-average and running-variance update kernels after exact rounding tests. | Kept SSE2 native/NV12 running-variance update: 1080p native rows improved from ~1.22-1.28 ms scalar to ~1.12-1.20 ms x86 with 0 B scratch. Rejected running-average SSE2: native rows regressed from ~542-555 us scalar to ~854-903 us x86, so average stays scalar. |
| [x] | Add x86 motion highlighter replace kernels for RGBA/BGRA. | `highlight_motion` RGBA/BGRA 1080p average: 1.63 ms scalar -> 213.49 us x86 across random/gradient/camera_frame. Source-over/additive remain scalar. |

## `eidos-filter`

| Status | Task | Bench Target |
| --- | --- | --- |
| [x] | Add x86 separable horizontal 3-tap native luma row kernels. | `blur_gaussian` 1080p average: 1.99 ms scalar -> 1.97 ms x86; low single-digit win/noise. |
| [x] | Reuse x86 3-tap rows in fused blur+combine paths where scalar already has fused algorithm semantics. | `unsharp_mask` 1.91 ms -> 1.85 ms; `high_boost_sharpen` 1.92 ms -> 1.85 ms average across 1080p fixtures/formats. |
| [x] | Add x86 Sobel/Scharr/Prewitt inner row kernels for native luma. | 1080p native averages across random/gradient/camera_frame: Sobel 6.89 ms -> 662.34 us, Prewitt 7.03 ms -> 658.98 us, Scharr 7.90 ms -> 837.83 us, all 0 B scratch unchanged. Packed RGB/BGR/RGBA/BGRA row-ring paths also reuse the exact row kernel after luma cache fill: Sobel 6.76 ms -> 1.03 ms, Prewitt 6.61 ms -> 1.03 ms, Scharr 8.77 ms -> 1.19 ms, 5.62 KiB scratch unchanged. YUYV remains stride-2 scalar. |
| [x] | Add x86 packed luma row-ring fill using `eidos-frame` packed luma SIMD. | Packed edge row-ring users now reuse shared packed-luma SIMD. 1080p packed Laplacian/Prewitt/Scharr generally improved ~1.03x-1.17x with 5.62 KiB scratch unchanged; Sobel packed remained noise-level with a few ~1-3% regressions, so native edge math remains the real hotspot. |
| [x] | Add x86 median 3x3 compare-network for native luma. | `blur_median` 1080p native R8/GREY/NV12 average: 12.56 ms scalar -> 430.37 us x86 across random/gradient/camera_frame, 29.18x faster, 9 B scratch unchanged. Derived-luma packed/YUYV rows also reuse the exact SIMD median row after row-cache fill: 12.77 ms -> 1.64 ms average, 11.25 KiB scratch unchanged. |
| [x] | Add x86 bilateral 3x3 accumulator only after scalar tables and exactness tests are locked. | Bilateral radius 1 remains scalar for accumulator math because table/gather-heavy trials did not produce a keepable x86 backend. Kept the proven memory win instead: common radius-1 disc fixed weights are now static, so native bilateral drops from 3.00 KiB scratch to 0 B with timing still ~6.8-6.9 ms, while derived-luma paths drop from 6.66 KiB to 5.66 KiB and stay around ~6.0-8.2 ms across 1080p random/gradient/camera-frame. |

## `eidos-geometry`

| Status | Task | Bench Target |
| --- | --- | --- |
| [x] | Add x86 nearest-neighbor copy/remap rows for R8 and packed RGBA/BGRA. | Translation nearest-clamp border spans now reuse shared R8/packed4 row fill backends; contiguous interior remains zero-copy row copy. |
| [x] | Add x86 bilinear interpolation for R8. | Warp/remap bilinear. R8/GREY affine-style half-pixel remap rows now detect row translation and reuse the direct bilinear row backend instead of per-point sampling. 1080p `remap_linear` R8/GREY improved from ~40.70-48.20 ms to ~3.06-3.31 ms across random/gradient/camera-frame, 0 B scratch unchanged. `warp_affine_linear` R8/GREY remains ~370-473 us with 0 B scratch. |
| [x] | Add x86 affine transform inner loop for common no-perspective path. | `warp_affine`. Exact SSE2 half-pixel interior rows cover R8/GREY and RGBA/BGRA; R8/GREY and packed remap rows now share translation detection. 3-byte RGB/BGR half-pixel rows use exact integer averaging instead of scalar float channel math. 1080p camera-frame: R8/GREY ~387-399 us, RGBA/BGRA ~869-891 us, RGB/BGR/RG24/BG24 ~5.38-5.60 ms, all 0 B scratch. General shear/rotation affine batching remains a future task, but the benchmarked/common translation path is covered. |
| [x] | Keep border handling scalar outside inner vector spans. | Geometry keeps border policy/indexing scalar and only dispatches the resulting R8/packed4 fill spans to row backends. |
| [x] | Add backend selection metrics for identity/translation/general warp paths. | Support metrics now distinguish identity row-copy, translation row-copy/x86-SSE2 span fill, and scalar remap. |

## `eidos-draw`

| Status | Task | Bench Target |
| --- | --- | --- |
| [x] | Add x86 fills/clears for R8 masks and RGBA/BGRA surfaces. | Shared `eidos-frame` SSE2 row fills now cover `u8` rows and packed RGBA/BGRA rows. `draw_primitives` uses row spans for filled rectangles; 1080p RGBA average 1.96 ms scalar -> 1.75 ms x86, BGRA 1.76 ms -> 1.72 ms, 0 B scratch. |
| [x] | Add x86 alpha blend rows for packed RGBA/BGRA. | `overlay_frame` SourceOver now uses exact SSSE3 same-layout RGBA/BGRA row blending. 1080p RGBA average: 34.43 ms scalar -> 941.08 us x86; BGRA 33.72 ms -> 958.73 us, 0 B scratch. |
| [x] | Add x86 mask-apply color rows. | `overlay_mask` Replace mode now uses SSSE3 masked packed RGBA/BGRA row writes with alpha preserved. 1080p RGBA average: 2.22 ms scalar -> 243.55 us x86; BGRA 2.42 ms -> 246.28 us, 0 B scratch. |
| [x] | Keep line/circle/contour primitive raster traversal scalar; vectorize only row spans and blends. | Draw traversal remains scalar for primitive topology; x86 work is limited to filled row spans, masked overlay rows, and SourceOver rows. |

## `eidos-contour`

| Status | Task | Bench Target |
| --- | --- | --- |
| [x] | Do not SIMD Suzuki-Abe border following initially. | Suzuki-Abe border following remains scalar; x86 contour work is limited to shared mask scan helpers. |
| [x] | Add x86 mask scan helpers for first foreground and row occupancy. | Shared frame scan helpers now feed Suzuki-Abe foreground bounds and row empty/full checks. 1080p contour scan pass improved camera-frame Suzuki-Abe rows from ~126-182 us scalar to ~69-70 us x86; gradient/external rows improved, CCOMP random rows remain mixed because border following dominates. Clear/copy spans remain future draw/mask work. |
| [x] | Add x86 draw-contour span/overlay helpers through `eidos-draw`, not contour algorithm duplication. | Horizontal contour/polyline segments now rasterize as clipped spans, so replace-mode packed4 rows reuse the shared x86 fill backend. |
| [x] | Keep hierarchy and border-number logic scalar and parity-tested against OpenCV-style expectations. | Hierarchy and border-number state remain in the scalar Suzuki-Abe implementation; x86 scan helpers do not alter contour topology. |

## `eidos-sampling`

| Status | Task | Bench Target |
| --- | --- | --- |
| [x] | Add x86 R8 bilinear sample batches for geometry/filter users. | Remap/warp sampling. Exact SSE2 half-pixel dense R8/NV12 clamp rows are in with scalar oracle fallback for arbitrary maps. 1080p `sample_remap_linear`: scalar random/gradient/camera-frame ~35.36/26.71/27.79 ms -> x86 ~6.14/5.85/5.88 ms, 0 B scratch. |
| [x] | Add x86 packed RGBA/BGRA bilinear sample batches if geometry needs it. | Packed warp/remap. Geometry now reuses exact SSE2 packed4 half-pixel rows for affine-style remap translations and direct affine translations. 1080p `remap_linear` RGBA/BGRA improved from ~180-203 ms to ~3.66-3.85 ms across random/gradient/camera-frame, 0 B scratch unchanged. 3-byte RGB/BGR remap uses the scalar exact half-pixel row and is down to ~8.12-8.34 ms from ~169-200 ms. |
| [x] | Keep scalar single-sample API; expose batch row kernels for SIMD callers. | `fill_luma_remap_bilinear` keeps `sample_luma_bilinear` as the scalar oracle while exposing a borrowed-output dense remap batch that avoids per-sample dispatch on native clamp rows. |

## `eidos-aruco`

| Status | Task | Bench Target |
| --- | --- | --- |
| [x] | Reuse mask/color accelerated threshold paths before adding local SIMD. | `eidos-aruco` now exposes feature wiring for upstream accelerated frame/geometry/sampling paths; detector preprocessing uses `eidos-mask` threshold primitives rather than local SIMD. |
| [x] | Add x86 bit-grid sampling only if benches show it is hot after warp/threshold work. | Not hot enough for local SIMD: 1080p `sample_bit_grid` measured ~0.58-0.83 us across random/gradient/camera_frame, 0 B scratch. Keep scalar. |
| [x] | Keep dictionary matching scalar unless a vector Hamming-distance helper is clearly hot. | `decode_quad` measured ~0.44-0.48 us, 0 B scratch. Keep scalar dictionary/Hamming matching. |

## `eidos-detectors`

| Status | Task | Bench Target |
| --- | --- | --- |
| [x] | Reuse accelerated mask/filter/color primitives first. | `eidos-detectors`, `eidos-benches`, and facade `eidos` now forward feature gates to aruco/mask/contour/frame dependencies so composed detectors can run accelerated upstream primitives. |
| [x] | Add x86 non-max suppression or score scan helpers only where detector benches identify a hotspot. | Detector benches show no detector-local NMS/score scan hotspot; time is upstream adaptive threshold/contour/decode composition. Keep detector-specific scans scalar until a concrete hotspot appears. |

## Mostly Wiring / No Initial SIMD

| Crate | Plan |
| --- | --- |
| `eidos` | Feature forwarding only; no kernels. |
| `eidos-core` | No SIMD; shared types/errors/metrics. |
| `eidos-scratch` | No SIMD; scratch accounting only. |
| `eidos-io` | No SIMD in this pass. |
| `eidos-calibration` | Defer until calibration benches identify hot math. |
| `eidos-temporal` | Defer unless frame blending/tracking kernels become hot. |
| `eidos-macros` | No SIMD. |
| `eidos-test-fixtures` | Add fixtures/validation only. |
| `eidos-benches` | Add feature-specific comparison commands and backend reporting. |

## Validation Commands

Use scalar and x86 metrics side by side:

```bash
cargo test -p eidos-frame -p eidos-color -p eidos-mask -p eidos-motion --features x86
cargo check -p eidos-frame -p eidos-color -p eidos-mask -p eidos-motion --all-features

cargo run -p eidos-benches --release --bin support_matrix -- \
  --metrics-dir metrics/current-simd-scalar \
  --crates color,mask,motion,filter,geometry,draw,contour \
  --sizes 1920x1080 \
  --fixtures random,gradient,real \
  --iterations 100 \
  --progress

cargo run -p eidos-benches --release --features x86 --bin support_matrix -- \
  --metrics-dir metrics/current-simd-x86 \
  --crates color,mask,motion,filter,geometry,draw,contour \
  --sizes 1920x1080 \
  --fixtures random,gradient,real \
  --iterations 100 \
  --progress
```

For each crate pass, record:

- scalar before
- x86 after
- exact operations/formats affected
- correctness tests added or reused
- scratch/allocation change
- keep/reject decision for each backend
