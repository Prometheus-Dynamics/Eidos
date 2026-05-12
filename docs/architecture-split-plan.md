# Architecture Split Plan

This plan tracks the module split before SIMD, NEON, rayon, or other
acceleration-specific implementations.

The target layout separates three concerns:

- Operation: the user-facing operation and config, for example `find_contours`,
  `threshold`, `downscale`, or `warp_affine`.
- Algorithm/mode: the named algorithm or behavior, for example
  `suzuki_abe_ccomp`, `adaptive_gaussian`, `zhang_suen`, or `bilinear`.
- Backend/path: an execution strategy for the same algorithm, for example
  `scalar`, `packed_yuyv`, `simd`, `neon`, or `rayon`.

Acceleration backends must not change algorithm identity. If the algorithm
changes, it becomes a sibling algorithm/mode, not a faster backend.

## Layout Rule

Use this shape for large operation families:

```text
src/
  ops/
    operation_name/
      mod.rs
      config.rs
      output.rs
      algorithm_or_mode/
        mod.rs
        baseline.rs
        scratch.rs
        tests.rs
        backends/
          mod.rs
          baseline.rs
          simd.rs
          neon.rs
```

For crates that already group by domain instead of `ops`, keep the local naming
if it is clearer. The important rule is that algorithm and backend remain
separate axes.

For tiny kernels, prefer a plain module split first. Do not add a trait/backend
boundary inside a small hot loop unless a focused before/after proves it is
neutral.

## Benchmark Gate

Every split pass needs a before/after benchmark with the same command shape,
fixtures, sizes, and iteration count. The split is accepted only if correctness
tests pass and the performance/memory gate passes.

Recommended per-crate baseline command shape:

```bash
cargo run -p eidos-benches --release --bin support_matrix -- \
  --metrics-dir metrics/architecture-split-baseline-mask-threshold-YYYY-MM-DD \
  --crates mask \
  --operations threshold,threshold_otsu,threshold_adaptive_mean,threshold_adaptive_gaussian \
  --sizes 1920x1080 \
  --fixtures gradient,random,sparse,dense,equal_rows,flat,camera_frame \
  --iterations 100 \
  --progress
```

Do not use one giant all-crates command as the normal split gate. A core
`mask,filter,color,geometry,motion,contour` 1080p run is already `836` rows per
fixture, before repeating across all fixtures. Use that kind of broad run only
as an occasional release anchor. For architecture movement, benchmark the
specific crate/family being touched.

For very slow operation sets, keep the fixture coverage but narrow the
operation list. For tiny operations, use `200-500` iterations if the total run
time is still reasonable.

Acceptance thresholds use absolute time first, ratio second:

| Baseline Time/iter | Acceptable Split Overhead |
| ---: | ---: |
| `< 50 us` | `<= +2 us` and `<= +5%` |
| `50-500 us` | `<= +5 us` or clearly within rerun noise; never `> +3%` without justification |
| `500 us-5 ms` | `<= +25 us` or `<= +2%` |
| `5-50 ms` | `<= +100 us` or `<= +1.5%` |
| `> 50 ms` | `<= +500 us` or `<= +1%` |

Memory gate:

- Peak scratch must not increase unless the split moves scratch accounting from
  hidden/uncounted to honest/counted.
- Temp allocation and output allocation counts must not increase.
- Retained reusable capacity should be reported separately from peak active
  scratch when the operation supports it.

Confidence rule:

- Run at least two baseline/post pairs for hot or suspicious kernels.
- Prefer comparing same-session reruns when the result is within the noise band.
- Commit only after the final accepted post-split run is documented.

## Current Evidence

| Operation | Split Shape | Result |
| --- | --- | ---: |
| `mask::downscale` | plain module split, same scalar code shape | accepted; final `309.20 us` avg vs current flat rerun `356.38 us` |
| `mask::downscale` | static backend trait around exact 2x2 hot path | rejected; `441.07 us` avg vs current flat rerun `356.38 us` |
| `filter::bilateral` | static backend trait for 3x3 interior accumulator | accepted; effectively neutral in focused run |

Conclusion: swappable backends are viable, but only at coarse enough boundaries.
Plain module splits are the default first move.

## Crate Task List

| Done | Crate | Current State | Split Target |
| --- | --- | --- | --- |
| [x] | `eidos` | facade crate | keep as facade; no kernel/backend split |
| [x] | `core` | shared metrics, errors, operation ids | keep flat; extract metrics/reporting only if it grows further |
| [x] | `frame` | allocation, output, pixels, sources, validation, and tests are already separated | keep by concern; possible future `formats/` and `planes/` modules |
| [x] | `sampling` | split by public types, luma/color sampling, remap, grid, border, and math | later backend at sampler-row level |
| [x] | `scratch` | scratch ownership and diagnostics | keep by concern; no op backend split |
| [x] | `test-fixtures` | fixture builders and patterns | keep by concern; add new fixture types here, not in bench runners |
| [x] | `macros` | proc macro crate | no op/backend split |
| [x] | `io` | split into types, reports, bundles, PNM debug IO, and tests | keep codec/container/source/sink concerns separated |
| [x] | `color` | row helpers and baseline implementations split into packed conversion, alpha, luma, Bayer bilinear, and mask/stat families | keep future backend work under each operation family |
| [x] | `mask` | threshold, filter, and ops baseline implementations split by operation/algorithm family | add backend modules only where benchmarked neutral |
| [x] | `filter` | blur, edge, adjustment, and convolution baseline implementations split by algorithm family | keep backend additions under the named algorithm files |
| [x] | `contour` | find-contours split into lifecycle/apply/path metadata plus boundary runs, Suzuki-Abe, external, hole, and scanline components | keep algorithm identity explicit in filenames |
| [x] | `geometry` | resize and warp split into API, kernel/fast-path, ROI/remap sampling pieces | keep interpolation and transform-mode files separate |
| [x] | `motion` | background, difference, and scene paths split by algorithm/path | keep flow planning separate from pixel kernels |
| [x] | `draw` | raster, primitive, overlay, and pixel paths split by primitive/render family | backend split only if acceleration work needs it |
| [x] | `aruco` | dictionary data isolated; detections, geometry, pose, dictionary, and quad decode are separated | keep generated dictionaries as data modules |
| [x] | `detectors` | aruco wrapper and pipeline composition are separated from lower-crate kernels | keep operation orchestration here; kernels live in lower crates |
| [x] | `calibration` | algorithm files already separated | keep; split solver internals only around optimization kernels |
| [x] | `temporal` | algorithm files already separated | keep; backend split unlikely until tracking/filter kernels grow |
| [x] | `benches` | support matrix split into typed concern modules; catalog and runner modules are split by concern/crate | keep catalog, runners, reports, comparisons, and fixture selection separated |

## Current Layout Audit

The split is now applied as directory modules for operation, algorithm, and
crate-level concern families. Operation leaves and concern leaves use
`.../<name>/mod.rs`; only crate entrypoints such as `lib.rs` and explicit
binary entrypoints remain as loose `.rs` files.

| Crate | Split Layout |
| --- | --- |
| `color` | `ops/{adjust,alpha,bayer,channel_swap,colorspace,histogram,mask,mask_applicator,merge_masks,policies,stats,to_luma}/mod.rs`, scalar families under `ops/baseline/{alpha,luma,mask_stats,packed_convert}/mod.rs`, Bayer bilinear under `ops/baseline/bayer_bilinear/{dispatch,fast_paths,row_writers,component_math,plan,fallback_pixels}/mod.rs`, shared row helpers under `rows/` |
| `mask` | `threshold/{adaptive,fixed,global,hysteresis,output}/mod.rs`, scalar algorithms under `threshold/baseline/*/mod.rs`, local-stat thresholding under `threshold/baseline/local_stats/{api,radius3,generic_rows,row_helpers}/mod.rs`, `filters/*/mod.rs`, `filters/baseline/*/mod.rs`, `ops/*/mod.rs`, and `ops/baseline/*/mod.rs` |
| `filter` | `blur/*/mod.rs`, `blur/baseline/*/mod.rs`, `edges/*/mod.rs`, `edges/baseline/*/mod.rs`, directional gradient under `edges/baseline/gradient/{api,clamp_magnitude,clamp_output,direct_output,clamp_kind}/mod.rs`, `adjustments/*/mod.rs`, `adjustments/baseline/*/mod.rs`, `convolution/*/mod.rs`, `clahe/mod.rs`, and `pyramid/mod.rs` |
| `contour` | `find_contours/api/{lifecycle,apply,connected_components,raster_boundary,suzuki_abe_paths,external_components,hole_tracing,instrumentation,path_metadata}/mod.rs`, `find_contours/{boundary_runs,suzuki_abe,scanline_components}/mod.rs`, `analysis/*/mod.rs`, and `analysis/baseline/geometry_metrics/mod.rs` |
| `geometry` | `resize/{api,nearest_kernel,roi}/mod.rs`, `warp/{api,fast_paths,remap_sampling}/mod.rs`, and `transform/{crop,flip,rotate}/mod.rs` |
| `motion` | `difference/*/mod.rs`, `difference/baseline/*/mod.rs`, `background/*/mod.rs`, `background/baseline/*/mod.rs`, `scene/{api,scoring,row_sum,accumulate,packed_luma}/mod.rs`, `flow/planning/mod.rs`, `highlight/mod.rs`, and `summary/mod.rs` |
| `draw` | `primitives/{api,segments,points,luma,target_arrow}/mod.rs`, `raster/{basic,polygon}/mod.rs`, and `overlays/{frame_mask,heatmap_label}/mod.rs` |
| `aruco` | `detect/decode_quad/mod.rs`; dictionary data remains generated data modules under directory leaves |
| `detectors` | `pipeline/composition/mod.rs`; detector crate remains orchestration-oriented |
| `benches` | `support/{types,matrix_core,reporting,fixtures,formats}/mod.rs`, `support/catalog/{formats,summaries,rows,operation_ids,benchmarkable}/mod.rs`, and `support/runners/{dispatch,mask,filter,color,motion,geometry,contour,draw,aruco,detectors,sampling,calibration,temporal,report}/mod.rs`; no CV operation kernels live here |

Current audit commands:

```bash
find crates -type d -name kernels -print
find crates -path '*/src/*' -type f -name '*.rs' \
  | awk '/src\/(ops|filters|threshold|blur|edges|adjustments|find_contours|convolution|resize|warp|transform|difference|background|scene|flow|primitives|overlays|raster|pipeline|detect|analysis)\// && $0 !~ /\/tests\// && $0 !~ /\/dictionaries\// && $0 !~ /mod\.rs$/ {print}'
rg -n '^include!\(' crates -g '*.rs'
find crates examples -path '*/src/*' -type f -name '*.rs' \
  ! -name 'lib.rs' ! -name 'main.rs' ! -name 'mod.rs'
```

All commands should print no results after the split, except the loose-file
audit may list explicit binary entrypoints under `src/bin`.

## Split Order

1. [x] Benchmark baseline: generate per-crate high-confidence baseline metrics.
2. [x] Split `benches::support` enough to make repeated comparisons safer.
3. [x] Split `mask::threshold` and `mask::filters` by operation family.
4. [x] Split `filter::blur` and `filter::edges`.
5. [x] Split `color::ops::baseline` by operation family.
6. [x] Split `contour::find_contours` by named algorithm/mode.
7. [x] Split `geometry::warp` and `motion` packed-luma paths.
8. [x] Split draw/aruco/detectors only where acceleration work needs clearer seams.

Each step gets:

- before metrics folder
- mechanical split only
- tests
- after metrics folder
- comparison summary
- commit

No step should mix architecture movement with algorithm or optimization changes.

## Progress Log

- [x] Moved legacy single-file module locations into directory modules for
  `benches::support`, `color::ops::baseline`, `mask::{threshold,filters,ops}::baseline`,
  `filter::{blur,edges,adjustments}::baseline`, `contour::find_contours`,
  `geometry::{resize,warp}`, `motion::{flow,scene}`, `draw::{primitives,overlays,raster}`,
  `aruco::detect`, and `detectors::pipeline`.
- [x] Moved large implementation bodies out of new `mod.rs` shells into named
  implementation files such as `bayer_bilinear.rs`, `matrix_core.rs`,
  `api.rs`, `decode_quad.rs`, and `composition.rs`.
- [x] Moved remaining motion and contour-analysis broad kernel files into
  named operation modules.
- [x] Split `benches::support` into `types`, `matrix_core`, `reporting`,
  `catalog`, `runners`, `fixtures`, and `formats` files.
- [x] Split remaining bench support monoliths so `catalog` owns format tables,
  summaries, row generation, operation ids, and benchmarkability checks as
  separate modules, while `runners` owns one runner module per crate plus
  dispatch and report helpers.
- [x] Split `sampling` out of monolithic `lib.rs` into type, policy,
  coefficient, remap, luma, color, quad, grid, border, math, and test modules.
- [x] Split `io` out of monolithic `lib.rs` into type/policy, report,
  raw/fixture bundle, PNM debug IO, and test modules.
- [x] Reviewed `frame`; existing allocation, output, pixels, sources, types,
  validation, and tests split matches the current concern-level target.
- [x] Split `color` broad scalar kernels into packed conversion, alpha, luma,
  Bayer bilinear demosaic, and mask/stat operation-family files.
- [x] Split the remaining `color::ops::baseline::bayer_bilinear` monolith into
  dispatch, fast-path, row-writer, component-math, row-plan, and fallback-pixel
  modules while keeping the bilinear and green-smoothed bilinear algorithms
  unchanged.
- [x] Split `mask` threshold kernels into fixed, local stats, adaptive mean,
  adaptive gaussian, hysteresis, utilities, and global-level files; split
  filter kernels into holes/border, flood fill, distance transform,
  cleanup/integral, Zhang-Suen skeletonize, and gradient gate files; split ops
  kernels into allocation, grayscale arithmetic, combine, hit-or-miss,
  reconstruction, basic, and morphology files.
- [x] Split the remaining local-stat threshold root into API dispatch,
  radius-3 specialized rows, generic row paths, and shared row/value helpers.
- [x] Split `filter` blur kernels into box blur, bilateral, gaussian, local
  filter, median/speckle, and utility files; split edge kernels into gaussian
  buffer, LoG, NMS, gradient, and packed-gradient files; split adjustments and
  convolution into algorithm-family modules.
- [x] Split the remaining directional-gradient baseline root into API/kernel
  plan, clamp magnitude, clamp output, direct output, and clamp-kind modules.
- [x] Split `geometry` resize and warp shells into API, nearest-kernel,
  ROI, fast-path, and remap-sampling files.
- [x] Split `motion` difference kernels into frame-difference, ROI/abs-diff,
  hysteresis, and utility files; split background model/update/policy files;
  split scene scoring into API, scoring, row-sum, accumulation, and packed-luma
  files.
- [x] Split `contour` find-contours into API/kernel selection, boundary-run
  helpers, explicit Suzuki-Abe border tracing, and scanline component tracing
  files.
- [x] Split the remaining `contour::find_contours::api` monolith into
  lifecycle/accessor, apply dispatch, connected-component, raster-boundary,
  Suzuki-Abe, external-component, hole-tracing, instrumentation, and path
  metadata modules.
- [x] Split `draw` primitive, raster, and overlay scalar shells into
  API/segments/points/luma/arrow, basic/polygon, and frame-mask/heatmap-label
  files.
- [x] Reviewed `aruco`; generated dictionary data is already isolated, and
  detection, geometry, dictionary, pose, and decoded detection data live in
  separate modules.
- [x] Reviewed `detectors`; crate is orchestration-only with aruco wrapper and
  pipeline composition separated from lower-crate kernels.
- [x] Removed remaining generic baseline module filenames by renaming
  contour analysis kernels to `geometry_metrics.rs` and motion flow to
  `planning.rs`.
- [x] Renamed contour tests to `find_contours.rs` and removed stale baseline
  filename references from the architecture examples.
- [x] Removed residual catch-all `kernels` module directories from color, mask,
  filter, motion, and contour by moving current scalar implementations under
  `baseline` modules and color shared row helpers under `rows`.
- [x] Normalized operation and algorithm leaves to directory modules across
  color, mask, filter, contour, geometry, motion, draw, aruco, and detectors,
  including baseline algorithm leaves and explicit contour/convolution
  submodules. No operation-family split now depends on loose old-style sibling
  implementation files.
- [x] Replaced residual `include!()` flattening with normal Rust modules and
  explicit reexports/import visibility so the split is real module structure,
  not text inclusion.
- [x] Removed include-era unused imports and over-broad reexports left by the
  mechanical split; parent modules now expose shared operation context only at
  the owning crate/domain visibility.
- [x] Normalized remaining loose concern, test, generated-data, support, and
  type modules to directory leaves so `lib.rs` and explicit binary entrypoints
  are the only old-style loose Rust files under `src`.
- [x] Verified the workspace after the module split with
  `cargo check --workspace` and `cargo test --workspace`.
