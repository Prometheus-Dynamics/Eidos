# Op metrics: the work each accelerated op does

[stage-metrics.md](stage-metrics.md) measures the pipelines stage by stage. This
page measures the ops of the acceleration registry one at a time
([backend-matrix.md](backend-matrix.md)): how many instructions a pixel costs
on each backend, how many bytes an op moves against the least it must move,
its cache and branch misses and its allocations. The aim is to find the work
an op does beyond what it needs and cut it. The numbers in the first table are
instruction counts and simulated cache misses: they do not change from run to
run, so they can be compared between commits and between backends without a
board.

## Harness

| Piece | Where | What |
| --- | --- | --- |
| Op cases | `eidos-benches` `op_metrics` module | One case per registry op: the op's native path from the support-matrix catalogue (luma input where it has one, then packed RGB), plus custom runners for the feature, stereo, sparse-flow and tag-path ops on synthetic inputs (a tiled texture, the same moved, a scene of 36h11 tags). |
| Regions | `op_metrics::region_a` / `region_b` | A case runs once to warm up (tables, scratch, CPU detection), then inside region A with one iteration and inside region B with two. B minus A is one steady-state call: the setup and the op instance's first call (its scratch growth) cancel. |
| Host counters | `op_metrics perf` | The stage metrics' `perf_event_open` group (`stage_metrics::perf_counters`) around the regions: instructions, cycles, L1D fills, DRAM reads, then a second group for branches and branch misses. Best of three region pairs; the region pair is sized to at least 30 ms. |
| Allocations | the stage metrics' counting allocator | Calls and bytes per steady-state call, every backend. |
| x86 counts and simulated caches | callgrind, `--toggle-collect` on the two regions | Instructions, data reads and writes, D1 and LL misses with a Cortex-A55-like geometry (32 KiB 4-way L1D, 512 KiB LL) and a Cortex-A76-like one (64 KiB L1D, 2 MiB LL), simulated branch mispredicts. |
| aarch64 and RVV counts | `qemu_icount` (host tool) | Guest instructions under qemu-user between the region markers. The distribution's static qemu has no TCG plugins, so qemu logs each translated block's bytes (`-d in_asm`) and each executed block (`-d exec,nochain`) into a FIFO the tool reads; it also lists the hottest blocks. aarch64: `-cpu cortex-a76`, and `-cpu cortex-a55` for the ops with in-order-core variants (`eidos_frame::arm_core` picks them from the MIDR). RVV: `-cpu rv64,v=true,vlen=128` (the K230D's C908). |
| Cycle estimates | `llvm-mca` on the hottest blocks | The aarch64 blocks that cover 99.5% of a call's instructions, disassembled with `llvm-mc` and run through `llvm-mca -mcpu=cortex-a55` and `cortex-a76`; cycles per call = sum of executions x cycles per block iteration, divided by the share covered. A static estimate: no cache misses, no branch mispredicts. |
| Runner, tables | `scripts/op-metrics.py` | `perf`, `cg`, `qemu`, `mca` write CSVs; `table` merges them into `docs/op-metrics.csv` and the tables below; `check` is the regression check. |

The feature is bench-only: `eidos-benches/op-metrics` (it turns on
`stage-metrics`; the two `daedalus.*` rows also need `graph`). No library crate depends on it and the default build stays
portable scalar. `op_metrics` turns on the support runners' fixture cache
(each input pattern is generated once and later frames are byte copies), so
the setup a qemu trace logs stays small next to the op.

```sh
# Builds (keep the symbols: the tools key on the region functions).
export CARGO_PROFILE_RELEASE_STRIP=none
cargo build --release -p eidos-benches --bin op_metrics --bin qemu_icount --features op-metrics,x86,simd
cargo build --release -p eidos-benches --bin op_metrics --features op-metrics          # scalar
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release \
    --target aarch64-unknown-linux-musl -p eidos-benches --bin op_metrics --features op-metrics,neon,simd
CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_MUSL_LINKER=<zig cc wrapper> cargo build --release \
    --target riscv64gc-unknown-linux-musl -p eidos-benches --bin op_metrics --features op-metrics,rvv
# Runs (one CSV each), then the tables.
P=scripts/op-metrics.py
$P qemu --bin NEON/op_metrics --icount qemu_icount --arch aarch64 --cpu cortex-a76 --label aarch64-a76-neon --out q-a76.csv --hot hot
$P qemu --bin NEON/op_metrics --icount qemu_icount --arch aarch64 --cpu cortex-a55 --label aarch64-a55-neon --ops ... --out q-a55.csv --hot hot
$P qemu --bin RVV/op_metrics --icount qemu_icount --arch riscv64 --label riscv64-vlen128-rvv --out q-rvv.csv --hot hot
$P cg --bin X86/op_metrics --geometry a55 --out cg-x86-a55.csv      # and a76, and the scalar build
$P mca --hot hot --out mca.csv
$P perf --bin X86/op_metrics --out perf-x86.csv --core 6
$P table --perf perf-x86.csv --cg cg-*.csv --qemu q-*.csv --mca mca.csv \
    --csv-out docs/op-metrics.csv --md-out docs/op-metrics.md
```

### What each column means

- **floor B/px**: the bytes one pass must move per pixel, read plus written,
  as the op's path declaration states its I/O shape (`CvPathDeclaration::io_shape`).
  Reductions (histograms, statistics) write almost nothing; ops on lists
  (contours, descriptors, keypoints) have a floor of 0 per pixel.
- **ipx**: instructions per pixel of the input, one steady-state call
  (callgrind on x86, qemu on aarch64 and RVV).
- **A55 / A76 cpx**: llvm-mca cycles per pixel on the aarch64 NEON build.
- **L1/floor, LL/floor**: callgrind's simulated D1 and LL misses (read and
  write) x 64 B over the floor. 1.0 means every line the op needs comes in
  once; above it, the op re-reads or spills. The frame of a 1280x800 case
  (1 MB) does not fit the A55 LL (512 KiB), so LL/floor near 1 is a single
  pass, 2 is two.
- **Host counters**: Zen 3 events as in stage-metrics.md: L1 fill is
  `ls_any_fills_from_sys` (demand and prefetch), DRAM rd is fills from DRAM
  plus L2 prefetches that miss L3 (reads only). A 1280x800 frame sits in the
  32 MB L3, so DRAM/floor reads ~0 there; the 4K rows are the ones to read.

### What it cannot measure without a board

- Cycles on the A55, A76 and C908 themselves: the mca column is a static
  estimate of the executed blocks (no cache misses, no branch mispredicts,
  no memory-level parallelism), and qemu gives instruction counts only.
- Cache and branch behaviour of the aarch64 and RVV code: the simulated
  misses are those of the x86 build's access pattern in A55/A76 geometry
  (the row kernels walk memory the same way on every backend, but prefetch,
  write-allocate policy and replacement differ on the real cores).
- DRAM bandwidth and the bandwidth-bound share of an op on a narrow bus (the
  CM5 rows of stage-metrics.md are the board numbers for the tag stages).
- GPU kernels (the GPU layer is deferred on this line; see docs/gpu.md).

### Caveats of the counts

- callgrind runs the x86 build on valgrind's synthetic CPU, which reports
  fewer x86 extensions than the host: an op whose runtime dispatch picks a
  narrower route under valgrind counts more instructions there than the
  host counters do (`mask.threshold` at 1280x800: 233k under callgrind,
  127k from `perf_event_open`). Compare callgrind with callgrind.
- The counts are of the case as the runner calls it. The in-place contour
  cases (`contour.filter_contours`, `contour.simplify_contours`) clone
  their input contours in each iteration, so their allocations and part of
  their instructions are the clone's.
- The RVV build is the `rvv` feature alone, as the K230D builds it: an op
  with no RVV kernel runs its scalar route there.

## Regression check

`scripts/op-icount-check.sh CRATE...` builds the aarch64 NEON `op_metrics`,
counts one steady-state call of each baseline op of those crates and of the
crates that depend on them (dev-dependencies aside) at 1280x800 under
`qemu -cpu cortex-a76`, and compares with `docs/op-icount-baseline.csv`.
The baseline holds the ops of up to 150M instructions per call; the largest
today is `mask.distance_transform_signed_l2_bias128` at 142.7M. Ops above that
are sweep-only, counted by the full sweep and not by the check: the lanczos3
`warp_perspective`, `remap` and `warp_affine` (745.7M to 853.8M), and
`depth.stereo_block_matching` and `depth.stereo_sgbm` (2979M and 3094M, which
time out under qemu). A change that reaches no baseline op skips the build. A count more than 2% above its
baseline fails (`TOL`); below it, the case prints `BETTER` and passes.
`UPDATE=1` rewrites the baseline rows of the cases it ran, for an intended
change. The counts are exact: the same commit gives the same numbers on any
host, and a change in a count is a change in the code that runs (each case
is isolated from the other rows, see below). Six ops vary between two runs
of one binary by at most 0.05% (heap addresses steer a few branches):
`draw_label_map`, `tile_percentile_contrast_stretch`, `histogram_color`,
`convert_to_luma`, `sample_grid` and `sample_homography_grid_direct`. `ci-targeted.sh` runs it on the
crates it tests (`EIDOS_OP_ICOUNT=0` skips it).

### Case isolation

Every measured loop in `eidos-benches` runs inside `case::counted`, a generic
`#[inline(never)]` function. Each call site gets its own instance, and that
instance holds the loop and the op it calls as one unit. Before this, fat LTO
folded the loops into the shared dispatcher `run_support_row`, so a change to
any other row moved a case's register allocation and block layout.
`temporal.smooth_detections` went from 406 to 407 instructions when only
styx-frame (frame rows) changed: two adds where a load had been, two spill
reloads fewer, and one more branch block at the loop exit.

The check proves the isolation every time it runs. It builds a second
`op_metrics` with `EIDOS_ISOLATION_PROBE=1`, which drops the frame rows from
the dispatcher. It then counts eight small cases from six runners on both
builds (`ISOLATED op N`) and fails unless every count matches exactly
(`NOT-ISOLATED`). `ISOLATION=0` skips the probe, and `UPDATE=1` runs skip it.

The Daedalus graph is kept out of the binary for the same reason. From
2026-12-06 to 2026-12-10 the check's binary linked it, for the two
`daedalus.*` rows, and library ops' counts moved by up to 16%
(`mask.clear_border` 142,854 to 166,085 instructions from the same source).
The `daedalus.*` rows now come from a second `op_metrics`, built with `graph`;
no other row is counted there. A baseline row that neither binary has fails.

## Ops measured through another case

Most registry ids are a support-catalogue op and get their own case; the
feature, sparse-flow, stereo and tag-path ops get a custom case (the last
rows of each table). The remaining ids are kernels that no public op runs
alone, or stages of a pipeline; their work shows up in the case or stage
named here.

| Registry ids | Measured through |
| --- | --- |
| `frame.luma_threshold_rows`, `frame.window_stats_rows`, `mask.threshold_adaptive_mean_radius5` | `mask.threshold`, `mask.threshold_adaptive_mean` and the other `mask.threshold_*` cases |
| `frame.luma_difference_rows` | `motion.difference`, `motion.absolute_difference`, `motion.threshold_difference` |
| `frame.packed_pixel_io_rows`, `frame.packed_luma_alpha_rows`, `frame.color_downscale_rows` | the `color.*` and `geometry.resize_*` cases on packed input |
| `frame.median_rows`, `frame.speckle_rows` | `filter.blur_median`, `filter.blur_median_radius2`, `filter.denoise_speckles` |
| `frame.source_stats` | `motion.difference`, `motion.scene_change` (its sum-of-absolute-difference rows) |
| `frame.vector_layer` | every vector-layer kernel (the lane types are not an op of their own) |
| `scratch.bitset_row_scan` | the `contour.*` boundary cases and `mask.component_stats_*` (label and visit maps) |
| `contour.approximate_douglas_peucker`, `contour.contour_perimeter`, `contour.contour_area_and_hull` | `contour.simplify_contours`, `contour.analyze_contours`, `contour.convex_hull` (catalogue rows the support matrix does not benchmark; `op_metrics` runs them on the runner's synthetic contours) |
| `features.response_box_sums`, `features.response_reach_scan` | `features.good_features`, `features.fast` |
| `depth.census_transform`, `depth.sgm_aggregate` | `depth.stereo_sgbm` |
| `depth.plane_sweep`, `depth.fill_planes`, `depth.depth_consistency`, `depth.depth_temporal_filter`, `depth.semidense_depth`, `depth.depth_downsample_remap` | the dense stages of [stage-metrics.md](stage-metrics.md) |
| `reconstruction.tsdf_integrate`, `reconstruction.tsdf_raycast`, `reconstruction.marching_cubes` | the reconstruction stages of stage-metrics.md |
| `calibration.pnp_normal_equations`, `calibration.pnp_robust_cost`, `estimation.schur_eliminate`, `mapping.guided_template_build`, `mapping.guided_template_align` | the live-map stages of stage-metrics.md |
| `detectors.tracked_window_masks`, `aruco.aruco_corner_refine` | the detector stages of stage-metrics.md (`tracked`, `refine`) |

<!-- op-metrics tables: generated by scripts/op-metrics.py table; do not edit -->

## Deterministic counts, 1280x800

Per pixel of the input, one steady-state call. `ipx` is instructions per pixel; A55/A76 `cpx` is the llvm-mca estimate of cycles per pixel from the executed blocks (no cache or branch-miss stalls). L1 and LL are callgrind's simulated misses x 64 B over the analytic floor, with the A55 geometry (32 KiB L1D, 512 KiB LL); allocs are per call.

### aruco

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `aruco_decode` | GREY tags + quads -> detections | 0.00 | 13.48 | 13.48 | 11.03 | - | 14.58 | 42.02 | 7.47 | - | - | 9.88 | 0 |
| `decode_quad` | R8 -> R8 | 2.00 | 1.38 | 1.38 | 0.00 | - | 0.00 | 0.00 | 0.00 | 0.69 | 0.65 | 0.00 | 0 |
| `detect_and_decode_quads` | GREY -> R8 | 2.00 | 0.49 | 0.49 | 0.02 | - | 0.02 | 0.03 | 0.01 | 0.94 | 0.89 | 0.00 | 0 |
| `estimate_tag_pose` | R8 -> R8 | 2.00 | 1.05 | 1.05 | 0.04 | - | 0.07 | 0.08 | 0.04 | 0.50 | 0.50 | 0.06 | 0 |
| `sample_bit_grid` | GREY -> R8 | 2.00 | 0.08 | 0.08 | 0.01 | - | 0.01 | 0.02 | 0.00 | 0.75 | 0.75 | 0.00 | 1 |

### calibration

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `calibrate_camera` | R8 -> R8 | 2.00 | 1.66 | 1.66 | 1.60 | - | 1.99 | 2.98 | 1.71 | 0.03 | 0.00 | 7.92 | 142 |
| `estimate_pose` | R8 -> R8 | 2.00 | 0.02 | 0.02 | 0.01 | - | 0.02 | 0.02 | 0.01 | 0.00 | 0.00 | 0.12 | 1 |
| `solve_fixed_intrinsics` | R8 -> R8 | 2.00 | 0.00 | 0.00 | 0.00 | - | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 |
| `solve_stereo` | R8 -> R8 | 2.00 | 0.06 | 0.06 | 0.05 | - | 0.05 | 0.12 | 0.06 | 0.00 | 0.00 | 0.01 | 0 |
| `undistort_map` | R8 -> R8 | 2.00 | 6.47 | 6.47 | 5.76 | - | 6.02 | 13.96 | 8.41 | 0.26 | 0.00 | 0.22 | 1 |

### color

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `adjust_color` | RG24 -> RG24 | 6.00 | 16.25 | 2.85 | 3.29 | - | 21.19 | 6.10 | 6.62 | 1.48 | 1.50 | 0.62 | 1 |
| `alpha_premultiply` | RGBA -> RGBA | 8.00 | 31.49 | 5.06 | 4.44 | - | 61.12 | 6.98 | 2.61 | 1.20 | 1.25 | 0.61 | 1 |
| `alpha_unpremultiply` | RGBA -> RGBA | 8.00 | 18.76 | 8.35 | 11.07 | - | 187 | 15.74 | 27.80 | 1.20 | 1.25 | 0.61 | 1 |
| `apply_mask` | RG24 -> RG24 | 2.00 | 6.55 | 2.68 | 1.32 | - | 16.60 | 2.01 | 0.89 | 4.93 | 5.00 | 0.00 | 0 |
| `bayer_demosaic_bilinear_3x3_to_rgb` | RGGB -> RG24 | 2.00 | 35.82 | 11.38 | 8.78 | - | 35.13 | 11.81 | 4.43 | 5.25 | 5.50 | 7.75 | 0 |
| `bayer_demosaic_to_rgb` | RGGB -> RG24 | 2.00 | 40.80 | 12.23 | 9.89 | - | 90.15 | 12.58 | 4.62 | 5.26 | 5.50 | 19.81 | 0 |
| `bayer_to_luma` | RGGB -> R8 | 2.00 | 1.98 | 1.98 | 0.16 | - | 0.06 | 0.24 | 0.16 | 1.50 | 1.50 | 0.00 | 0 |
| `channel_swap` | RG24 -> RG24 | 6.00 | 0.58 | 0.58 | 0.48 | - | 7.14 | 0.72 | 0.47 | 1.98 | 2.01 | 0.35 | 1 |
| `convert_to_luma` | RG24 -> R8 | 4.00 | 10.52 | 2.95 | 2.07 | 2.07 | 31.79 | 3.14 | 1.33 | 1.97 | 2.00 | 0.00 | 1 |
| `histogram_color` | RG24 -> RG24 | 6.00 | 30.23 | 30.23 | 20.57 | - | 7.92 | 34.31 | 10.20 | 1.48 | 1.50 | 0.66 | 1 |
| `hls_to_rgb` | RG24 -> RG24 | 6.00 | 204 | 18.81 | 32.94 | - | 26.26 | 42.36 | 23.50 | 1.98 | 2.00 | 0.00 | 0 |
| `hsv_to_rgb` | RG24 -> RG24 | 6.00 | 30.37 | 11.96 | 16.88 | - | 274 | 21.66 | 16.22 | 1.98 | 2.00 | 0.00 | 0 |
| `in_place_channel_swap` | RG24 -> RG24 | 6.00 | 9.18 | 2.64 | 1.13 | - | 12.76 | 2.57 | 1.33 | 1.48 | 1.50 | 0.00 | 1 |
| `joint_histogram` | RG24 -> RG24 | 3.00 | 22.48 | 22.48 | 7.89 | - | 15.57 | 17.59 | 4.96 | 3.04 | 3.09 | 0.66 | 1 |
| `lab_to_rgb` | RG24 -> RG24 | 6.00 | 50.18 | 26.59 | 39.76 | - | 421 | 52.06 | 74.74 | 1.97 | 2.00 | 0.00 | 0 |
| `luv_to_rgb` | RG24 -> RG24 | 6.00 | 373 | 209 | 263 | - | 323 | 636 | 250 | 1.97 | 2.00 | 623 | 0 |
| `measure_color_percentiles` | RG24 -> RG24 | 3.00 | 35.24 | 35.24 | 20.59 | - | 7.96 | 34.34 | 10.21 | 2.96 | 3.01 | 0.65 | 1 |
| `measure_color_stats` | RG24 -> RG24 | 3.00 | 28.86 | 6.52 | 6.93 | - | 91.87 | 10.29 | 5.65 | 2.95 | 3.00 | 15.45 | 1 |
| `merge_masks` | GREY -> GREY | 2.00 | 0.21 | 0.02 | 0.38 | - | 1.35 | 0.64 | 0.32 | 4.98 | 5.25 | 0.00 | 0 |
| `rgb_to_hls` | RG24 -> RG24 | 6.00 | 160 | 16.27 | 24.44 | - | 21.26 | 28.96 | 26.36 | 1.98 | 2.00 | 0.00 | 0 |
| `rgb_to_hsv` | RG24 -> RG24 | 6.00 | 42.04 | 8.77 | 11.69 | - | 205 | 14.70 | 26.67 | 1.98 | 2.00 | 0.00 | 0 |
| `rgb_to_lab` | RG24 -> RG24 | 6.00 | 55.14 | 15.38 | 50.38 | - | 448 | 72.26 | 28.66 | 4.15 | 2.00 | 0.00 | 0 |
| `rgb_to_luv` | RG24 -> RG24 | 6.00 | 421 | 65.99 | 80.13 | - | 69.01 | 260 | 151 | 1.95 | 2.00 | 0.00 | 0 |
| `rgb_to_xyz` | RG24 -> RG24 | 6.00 | 22.74 | 8.02 | 7.38 | - | 132 | 9.26 | 6.09 | 1.98 | 2.00 | 0.00 | 0 |
| `rgb_to_ycbcr` | RG24 -> RG24 | 6.00 | 44.22 | 7.64 | 7.10 | - | 127 | 9.07 | 3.84 | 1.98 | 2.00 | 0.61 | 0 |
| `threshold_color` | RG24 -> R8 | 2.00 | 11.00 | 3.18 | 2.27 | - | 34.28 | 3.59 | 2.34 | 5.38 | 5.51 | 0.63 | 0 |
| `xyz_to_rgb` | RG24 -> RG24 | 6.00 | 19.68 | 8.02 | 7.38 | - | 132 | 9.26 | 6.09 | 1.98 | 2.00 | 0.00 | 0 |
| `ycbcr_to_rgb` | RG24 -> RG24 | 6.00 | 40.16 | 6.23 | 6.34 | - | 123 | 8.31 | 3.89 | 1.98 | 2.00 | 0.60 | 0 |
| `yuv_to_rgb` | YUYV -> RG24 | 5.00 | 74.06 | 7.46 | 8.22 | - | 122 | 11.35 | 5.80 | 2.35 | 2.40 | 0.64 | 0 |

### contour

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `analyze_contours` | R8 -> R8 | 2.00 | 0.02 | 0.03 | 0.02 | - | 0.02 | 0.03 | 0.01 | 0.00 | 0.00 | 0.00 | 0 |
| `connected_component_boundaries` | GREY -> GREY | 1.00 | 78.91 | 78.94 | 73.03 | - | 70.06 | 109 | 35.60 | 10.54 | 10.01 | 74.20 | 15 |
| `connected_component_external_boundaries` | GREY -> GREY | 1.00 | 81.91 | 85.90 | 74.45 | 74.45 | 82.15 | 119 | 44.05 | 4.53 | 3.95 | 50.14 | 2 |
| `convex_hull` | R8 -> R8 | 2.00 | 0.06 | 0.06 | 0.09 | - | 0.11 | 0.27 | 0.05 | 0.00 | 0.00 | 0.13 | 192 |
| `convexity_defects` | R8 -> R8 | 2.00 | 0.12 | 0.12 | 0.16 | - | 0.17 | 0.40 | 0.09 | 0.00 | 0.00 | 1.61 | 256 |
| `enclosing_circle` | R8 -> R8 | 2.00 | 0.01 | 0.01 | 0.01 | - | 0.01 | 0.02 | 0.01 | 0.00 | 0.00 | 0.00 | 0 |
| `extract_quads` | R8 -> R8 | 2.00 | 0.08 | 0.08 | 0.11 | - | 0.13 | 0.30 | 0.06 | 0.00 | 0.00 | 0.13 | 192 |
| `filter_contours` | R8 -> R8 | 2.00 | 0.03 | 0.03 | 0.03 | - | 0.04 | 0.09 | 0.02 | 0.00 | 0.00 | 0.05 | 65 |
| `link_runs_ccomp_boundaries` | GREY -> GREY | 1.00 | 33.06 | 33.03 | 19.51 | - | 19.59 | 32.46 | 9.14 | 7.91 | 6.64 | 120 | 15 |
| `link_runs_external_boundaries` | GREY -> GREY | 1.00 | 20.97 | 20.96 | 14.17 | 14.17 | 14.45 | 24.26 | 6.78 | 4.02 | 4.11 | 49.14 | 2 |
| `measure_contours` | R8 -> R8 | 2.00 | 0.01 | 0.01 | 0.00 | - | 0.01 | 0.01 | 0.00 | 0.00 | 0.00 | 0.00 | 0 |
| `rank_contours` | R8 -> R8 | 2.00 | 0.06 | 0.07 | 0.04 | - | 0.06 | 0.09 | 0.03 | 0.00 | 0.00 | 0.00 | 0 |
| `raster_boundary_scan` | GREY -> GREY | 1.00 | 35.49 | 15.66 | 13.60 | - | 25.11 | 19.55 | 7.64 | 4.37 | 3.93 | 163 | 14 |
| `run_quad_tracer` | half-level runs -> quads | 0.00 | 9.23 | 7.30 | 7.45 | 6.67 | 8.85 | 8.80 | 3.78 | - | - | 15.26 | 0 |
| `select_largest_contour` | R8 -> R8 | 2.00 | 0.05 | 0.05 | 0.03 | - | 0.05 | 0.07 | 0.02 | 0.00 | 0.00 | 0.00 | 0 |
| `shape_matching` | R8 -> R8 | 2.00 | 0.15 | 0.15 | 0.15 | - | 0.17 | 0.35 | 0.13 | 0.00 | 0.00 | 0.00 | 0 |
| `simplify_contours` | R8 -> R8 | 2.00 | 0.06 | 0.07 | 0.06 | - | 0.09 | 0.18 | 0.04 | 0.00 | 0.00 | 0.06 | 65 |
| `suzuki_abe_ccomp_border_following` | GREY -> GREY | 1.00 | 26.09 | 27.25 | 22.09 | - | 37.34 | 37.56 | 10.39 | 10.58 | 9.86 | 24.45 | 153 |
| `suzuki_abe_ccomp_border_following_release_scratch` | GREY -> GREY | 1.00 | 26.77 | 27.92 | 22.09 | - | 37.34 | 37.56 | 10.39 | 11.45 | 11.25 | 23.70 | 153 |
| `suzuki_abe_external_border_following` | GREY -> GREY | 1.00 | 8.38 | 8.37 | 1.78 | - | 1.41 | 3.40 | 0.87 | 3.38 | 3.02 | 4.68 | 3 |

### depth

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `stereo_block_matching` | GREY pair -> i16 disparity | 4.00 | 2979 | 2979 | - | - | - | - | - | 189 | 5.85 | 6490 | 0 |
| `stereo_sgbm` | GREY pair -> i16 disparity | 4.00 | 3094 | 3094 | - | - | - | - | - | 212 | 84.87 | 7811 | 0 |

### detectors

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `aruco_mask_prep` | GREY -> R8 | 2.00 | 37.16 | 4.07 | 5.43 | - | 34.70 | 7.36 | 2.81 | 2.26 | 2.25 | 8.44 | 0 |
| `detect_aruco` | RG24 -> RG24 | 2.00 | 63.20 | 19.90 | 17.79 | - | 74.35 | 27.19 | 9.25 | 5.83 | 4.11 | 131 | 10 |
| `find_candidate_quads` | GREY -> GREY | 2.00 | 4.61 | 4.70 | 3.11 | - | 2.15 | 5.30 | 1.47 | 1.65 | 1.55 | 25.94 | 1 |
| `run_pipeline` | R8 -> R8 | 2.00 | 46.30 | 10.97 | 11.76 | - | 41.95 | 17.00 | 5.92 | 3.42 | 3.17 | 82.12 | 7 |

### draw

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `draw_component_labels` | RG24 -> RG24 | 2.00 | 3.78 | 3.78 | 0.05 | - | 0.05 | 0.08 | 0.03 | 2.37 | 2.51 | 0.17 | 3 |
| `draw_contours` | RG24 -> RG24 | 2.00 | 81.22 | 81.15 | 49.15 | - | 70.29 | 72.38 | 19.85 | 2.58 | 2.51 | 13.11 | 0 |
| `draw_detections` | RG24 -> RG24 | 2.00 | 2.88 | 2.88 | 0.63 | - | 0.89 | 0.92 | 0.26 | 2.36 | 2.50 | 0.01 | 0 |
| `draw_flow_vectors` | RG24 -> RG24 | 2.00 | 2.14 | 2.14 | 0.12 | - | 0.17 | 0.18 | 0.05 | 2.36 | 2.50 | 0.00 | 0 |
| `draw_heat_map` | RG24 -> RG24 | 2.00 | 107 | 3.93 | 1.37 | - | 104 | 2.16 | 1.14 | 4.37 | 4.50 | 1.40 | 0 |
| `draw_label_map` | RG24 -> RG24 | 2.00 | 103 | 13.72 | 12.18 | - | 109 | 15.72 | 7.19 | 5.88 | 6.01 | 8.42 | 0 |
| `draw_pose_axes` | RG24 -> RG24 | 2.00 | 6.69 | 6.69 | 2.96 | - | 4.25 | 4.41 | 1.20 | 2.38 | 2.50 | 0.61 | 0 |
| `draw_primitives` | RG24 -> RG24 | 2.00 | 29.56 | 29.45 | 5.89 | - | 8.49 | 8.75 | 2.44 | 2.47 | 2.51 | 4.36 | 0 |
| `overlay_frame` | RG24 -> RG24 | 2.00 | 2.23 | 2.23 | 0.47 | - | 7.14 | 0.71 | 0.47 | 5.37 | 5.50 | 0.17 | 0 |
| `overlay_frame_additive` | RG24 -> RG24 | 2.00 | 2.94 | 2.65 | 1.13 | - | 3.95 | 1.89 | 1.70 | 5.37 | 5.50 | 0.00 | 0 |
| `overlay_frame_replace` | RG24 -> RG24 | 2.00 | 2.23 | 2.23 | 0.47 | - | 7.14 | 0.71 | 0.47 | 5.37 | 5.50 | 0.15 | 0 |
| `overlay_frame_source_over` | RG24 -> RG24 | 2.00 | 2.23 | 2.23 | 0.47 | - | 7.14 | 0.71 | 0.47 | 5.37 | 5.50 | 0.17 | 0 |
| `overlay_mask` | RG24 -> RG24 | 2.00 | 21.93 | 4.30 | 0.93 | - | 18.06 | 2.14 | 1.10 | 4.36 | 4.50 | 0.58 | 0 |
| `overlay_mask_additive` | RG24 -> RG24 | 2.00 | 35.91 | 4.46 | 1.31 | - | 30.05 | 2.64 | 1.47 | 4.37 | 4.50 | 0.59 | 0 |
| `overlay_mask_replace` | RG24 -> RG24 | 2.00 | 21.93 | 4.30 | 0.93 | - | 18.06 | 2.14 | 1.10 | 4.38 | 4.51 | 0.59 | 0 |
| `overlay_mask_source_over` | RG24 -> RG24 | 2.00 | 43.88 | 6.13 | 3.88 | - | 35.01 | 5.26 | 3.04 | 4.37 | 4.50 | 0.60 | 0 |

### features

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `brief` | GREY texture -> descriptors | 0.00 | 80.96 | 22.74 | 36.76 | - | 16.24 | 49.61 | 22.80 | - | - | 45.46 | 0 |
| `corner_subpix` | GREY texture -> corners | 0.00 | 51.63 | 28.51 | 28.69 | - | 33.68 | 37.75 | 18.50 | - | - | 14.99 | 0 |
| `fast` | GREY texture -> keypoints | 1.00 | 25.72 | 4.81 | 7.94 | - | 17.26 | 10.10 | 4.42 | 1.36 | 1.05 | 27.16 | 0 |
| `feature_pyramid` | GREY texture -> 8 levels | 2.00 | 180 | 53.60 | 67.60 | - | 53.19 | 86.09 | 48.19 | 34.98 | 19.25 | 85.98 | 31 |
| `good_features` | GREY texture -> corners | 1.00 | 76.00 | 49.56 | 58.60 | - | 67.26 | 76.74 | 57.97 | 154 | 1.11 | 20.44 | 0 |
| `match` | 500+500 descriptors -> matches | 0.00 | 11.97 | 11.62 | 4.34 | 3.89 | 12.75 | 6.13 | 1.95 | - | - | 3.19 | 0 |
| `orb` | GREY texture -> keypoints+descriptors | 1.00 | 264 | 58.17 | 80.08 | - | 140 | 113 | 54.29 | 22.13 | 16.74 | 286 | 0 |

### filter

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `apply_lut` | GREY -> GREY | 2.00 | 3.24 | 2.58 | 1.25 | - | 0.94 | 1.25 | 1.35 | 3.98 | 4.25 | 0.00 | 1 |
| `blur_box` | GREY -> GREY | 2.00 | 3.31 | 3.11 | 3.40 | - | 23.90 | 6.87 | 1.77 | 1.06 | 1.00 | 2.19 | 1 |
| `blur_gaussian` | GREY -> GREY | 2.00 | 3.17 | 1.85 | 3.17 | - | 23.58 | 4.94 | 1.63 | 4.48 | 4.75 | 2.13 | 1 |
| `blur_median` | GREY -> GREY | 2.00 | 5.67 | 1.40 | 3.39 | - | 16.84 | 3.11 | 1.42 | 4.49 | 4.76 | 6.86 | 2 |
| `blur_median_radius2` | GREY -> GREY | 2.00 | 11.86 | 4.69 | 9.32 | - | 365 | 9.00 | 3.82 | 4.70 | 4.76 | 2.18 | 1 |
| `build_pyramid` | GREY -> R8 | 2.00 | 6.92 | 4.29 | 0.91 | - | 5.32 | 1.97 | 0.57 | 4.52 | 4.80 | 2.75 | 1 |
| `canny` | GREY -> GREY | 2.00 | 228 | 44.40 | 52.09 | - | 1790 | 61.59 | 25.93 | 9.90 | 6.59 | 32.61 | 1 |
| `clahe` | GREY -> GREY | 2.00 | 66.73 | 66.73 | 65.36 | - | 76.19 | 82.22 | 29.79 | 3.98 | 4.25 | 731 | 1 |
| `clahe_64bin` | GREY -> GREY | 2.00 | 35.66 | 35.66 | 27.74 | - | 32.48 | 44.72 | 14.09 | 3.98 | 4.25 | 212 | 1 |
| `compute_gradient` | GREY -> GREY | 2.00 | 128 | 126 | 111 | - | 150 | 246 | 68.47 | 4.92 | 5.25 | 49.16 | 0 |
| `contrast_stretch` | GREY -> GREY | 2.00 | 3.24 | 2.59 | 1.25 | - | 0.94 | 1.25 | 1.35 | 3.98 | 4.25 | 0.00 | 0 |
| `convolve_luma` | GREY -> GREY | 2.00 | 4.75 | 3.46 | 3.00 | - | 29.46 | 5.12 | 1.27 | 4.48 | 4.75 | 1.39 | 1 |
| `convolve_luma_f32` | GREY -> GREY | 2.00 | 4.76 | 3.47 | 2.90 | - | 29.26 | 4.90 | 1.23 | 4.49 | 4.76 | 2.18 | 1 |
| `denoise_speckles` | GREY -> GREY | 2.00 | 5.18 | 2.27 | 3.37 | - | 4.03 | 4.20 | 1.47 | 4.48 | 4.75 | 0.93 | 1 |
| `difference_of_gaussians` | GREY -> GREY | 2.00 | 46.15 | 5.36 | 8.62 | - | 78.09 | 10.12 | 4.13 | 5.41 | 4.75 | 6.84 | 1 |
| `edge_luma` | GREY -> GREY | 2.00 | 23.03 | 3.01 | 2.08 | - | 16.29 | 3.48 | 1.07 | 4.48 | 4.75 | 3.54 | 1 |
| `equalize_histogram` | GREY -> GREY | 3.00 | 5.69 | 5.03 | 5.68 | - | 7.30 | 5.64 | 4.02 | 3.00 | 3.18 | 0.61 | 1 |
| `filter_bilateral` | GREY -> GREY | 2.00 | 71.13 | 19.04 | 21.26 | - | 54.59 | 19.82 | 20.56 | 4.48 | 4.75 | 2.95 | 1 |
| `filter_fast_guided` | GREY -> GREY | 2.00 | 81.72 | 56.10 | 35.42 | - | 82.17 | 54.86 | 51.27 | 7.78 | 6.93 | 97.72 | 1 |
| `filter_local` | GREY -> GREY | 2.00 | 5.63 | 1.89 | 3.77 | - | 17.67 | 4.31 | 1.67 | 4.49 | 4.76 | 7.65 | 1 |
| `filter_local_range_radius2` | GREY -> GREY | 2.00 | 4.66 | 2.85 | 3.10 | - | 16.03 | 3.72 | 1.58 | 4.70 | 4.74 | 4.92 | 1 |
| `gamma_correction` | GREY -> GREY | 2.00 | 3.24 | 2.58 | 1.25 | - | 0.94 | 1.25 | 1.35 | 3.98 | 4.25 | 0.00 | 1 |
| `high_boost_sharpen` | GREY -> GREY | 2.00 | 10.81 | 4.69 | 4.18 | - | 36.89 | 4.99 | 1.96 | 3.98 | 4.25 | 5.00 | 1 |
| `integral_mean_stddev_normalize` | GREY -> GREY | 3.00 | 62.78 | 40.90 | 46.07 | - | 144 | 67.83 | 51.64 | 13.89 | 11.19 | 9.25 | 0 |
| `laplacian_of_gaussian` | GREY -> GREY | 2.00 | 7.65 | 5.44 | 4.67 | - | 30.33 | 6.80 | 2.49 | 4.49 | 4.75 | 6.86 | 1 |
| `log_intensity_correction` | GREY -> GREY | 2.00 | 3.24 | 2.58 | 1.25 | - | 0.94 | 1.25 | 1.35 | 3.98 | 4.25 | 0.00 | 1 |
| `min_max_normalize` | GREY -> GREY | 3.00 | -0.05 | -0.12 | 0.04 | - | 0.17 | 0.05 | 0.02 | 2.34 | 2.50 | 0.00 | 0 |
| `non_max_suppression` | GREY -> GREY | 5.00 | 35.27 | 3.88 | 4.92 | - | 36.58 | 8.17 | 2.75 | 1.99 | 2.10 | 4.17 | 0 |
| `prewitt_edges` | GREY -> GREY | 2.00 | 5.36 | 2.74 | 3.76 | - | 31.29 | 6.00 | 1.77 | 4.48 | 4.75 | 1.44 | 1 |
| `row_ring_mean_stddev_normalize` | GREY -> GREY | 2.00 | 42.41 | 22.87 | 25.99 | - | 131 | 40.58 | 45.35 | 6.95 | 4.76 | 11.55 | 0 |
| `scharr_edges` | GREY -> GREY | 2.00 | 7.28 | 3.55 | 3.52 | - | 36.84 | 5.72 | 1.68 | 4.48 | 4.75 | 2.23 | 1 |
| `sobel_edges` | GREY -> GREY | 2.00 | 5.59 | 2.78 | 3.44 | - | 32.10 | 5.25 | 1.53 | 4.48 | 4.75 | 0.66 | 1 |
| `tile_mean_gain_map_correction` | GREY -> GREY | 3.00 | 15.02 | 5.79 | 5.96 | - | 18.95 | 11.93 | 8.21 | 2.99 | 3.17 | 9.47 | 0 |
| `tile_mean_stddev_fixed_point_normalize` | GREY -> GREY | 3.00 | 12.41 | 9.38 | 7.97 | - | 24.29 | 12.98 | 3.88 | 2.86 | 2.84 | 1.66 | 0 |
| `tile_mean_stddev_normalize` | GREY -> GREY | 3.00 | 31.14 | 16.97 | 15.79 | - | 41.21 | 27.28 | 7.75 | 2.84 | 2.84 | 32.90 | 0 |
| `tile_percentile_contrast_stretch` | GREY -> GREY | 3.00 | 25.87 | 13.61 | 15.41 | - | 37.55 | 29.90 | 15.78 | 2.85 | 2.84 | 33.89 | 0 |
| `unsharp_mask` | GREY -> GREY | 2.00 | 11.43 | 4.98 | 4.43 | - | 40.77 | 5.49 | 2.15 | 3.98 | 4.25 | 5.39 | 1 |

### geometry

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `crop` | GREY -> GREY | 2.00 | 1.01 | 1.01 | 0.16 | - | 0.06 | 0.25 | 0.16 | 2.43 | 2.50 | 0.00 | 1 |
| `flip` | GREY -> GREY | 2.00 | 0.49 | 0.19 | 0.40 | - | 1.03 | 0.86 | 0.33 | 2.40 | 2.48 | 0.63 | 1 |
| `remap` | GREY -> GREY | 2.00 | 15.22 | 15.22 | 11.25 | - | 11.18 | 14.39 | 5.35 | 6.43 | 6.50 | 1.41 | 1 |
| `remap_cubic` | GREY -> GREY | 2.00 | 1263 | 1263 | 778 | - | - | 2335 | 481 | 6.48 | 6.50 | 1041 | 1 |
| `remap_general_nearest` | GREY -> GREY | 2.00 | 18.57 | 9.42 | 15.73 | - | 90.53 | 21.46 | 10.28 | 6.46 | 6.50 | 13.14 | 1 |
| `remap_lanczos3` | GREY -> GREY | 2.00 | 2535 | 2535 | - | - | - | - | - | 6.77 | 6.50 | 3142 | 1 |
| `remap_linear` | GREY -> GREY | 2.00 | 32.39 | 32.10 | 25.53 | - | 32.53 | 39.73 | 12.00 | 6.45 | 6.50 | 5.32 | 1 |
| `remap_prepared_compact_fixed_point_linear` | GREY -> GREY | 2.00 | 33.40 | 34.10 | 29.54 | - | 36.54 | 61.74 | 41.67 | 4.43 | 4.50 | 3.76 | 1 |
| `remap_prepared_fixed_point_linear` | GREY -> GREY | 2.00 | 31.40 | 32.10 | 29.54 | - | 36.54 | 61.74 | 41.68 | 6.46 | 6.50 | 2.97 | 1 |
| `remap_prepared_translation_nearest` | GREY -> GREY | 2.00 | 5.31 | 5.32 | 0.86 | - | 0.23 | 1.81 | 0.57 | 2.41 | 2.48 | 1.39 | 1 |
| `resize_area` | GREY -> GREY | 2.00 | 0.85 | 0.75 | 0.31 | - | 2.15 | 0.68 | 0.18 | 1.49 | 1.49 | 6.88 | 1 |
| `resize_cubic` | GREY -> GREY | 2.00 | 58.18 | 58.18 | 79.29 | - | 11.07 | 96.96 | 38.26 | 1.52 | 1.50 | 251 | 1 |
| `resize_lanczos3` | GREY -> GREY | 2.00 | 111 | 111 | 170 | - | 18.03 | 208 | 78.13 | 2.24 | 1.50 | 251 | 1 |
| `resize_linear` | GREY -> GREY | 2.00 | 0.85 | 0.75 | 0.31 | - | 2.15 | 0.68 | 0.18 | 1.49 | 1.49 | 6.87 | 1 |
| `resize_nearest` | GREY -> GREY | 2.00 | 1.18 | 0.48 | 0.14 | - | 2.31 | 0.36 | 0.11 | 1.24 | 1.24 | 0.22 | 1 |
| `rotate` | GREY -> GREY | 2.00 | 0.48 | 0.33 | 0.51 | - | 1.07 | 0.89 | 0.32 | 2.43 | 2.38 | 0.00 | 1 |
| `warp_affine_cubic` | GREY -> GREY | 2.00 | 1263 | 1263 | 775 | - | 305 | 2331 | 481 | 2.43 | 2.50 | 1041 | 1 |
| `warp_affine_identity_copy` | GREY -> GREY | 2.00 | 0.21 | 0.21 | 0.25 | - | 0.17 | 0.67 | 0.21 | 2.43 | 2.50 | 0.63 | 1 |
| `warp_affine_lanczos3` | GREY -> GREY | 2.00 | 2535 | 2535 | - | - | - | - | - | 2.43 | 2.50 | 3142 | 1 |
| `warp_affine_linear` | GREY -> GREY | 2.00 | 3.45 | 3.15 | 2.58 | - | 12.59 | 4.07 | 1.29 | 2.43 | 2.50 | 2.20 | 1 |
| `warp_affine_translation_nearest` | GREY -> GREY | 2.00 | 5.31 | 5.32 | 0.86 | - | 0.23 | 1.81 | 0.57 | 2.43 | 2.50 | 1.40 | 1 |
| `warp_perspective_cubic` | GREY -> GREY | 2.00 | 1258 | 1258 | 770 | - | - | 2209 | 499 | 2.43 | 2.49 | 1001 | 1 |
| `warp_perspective_lanczos3` | GREY -> GREY | 2.00 | 2494 | 2494 | - | - | - | - | - | 2.50 | 2.49 | 4386 | 1 |
| `warp_perspective_linear` | GREY -> GREY | 2.00 | 288 | 59.17 | 57.03 | - | 148 | 99.40 | 55.64 | 2.41 | 2.48 | 19.39 | 1 |

### mask

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `apply_luma_arithmetic` | GREY -> GREY | 3.00 | 0.72 | 0.38 | 1.13 | - | 13.02 | 1.64 | 1.14 | 1.50 | 1.50 | 0.00 | 1 |
| `apply_sparse` | GREY -> GREY | 2.00 | 1.67 | 0.79 | 1.17 | - | 5.03 | 1.45 | 0.57 | 1.75 | 1.75 | 0.60 | 0 |
| `clear_border` | GREY -> GREY | 2.00 | 0.23 | 0.23 | 0.16 | - | 0.14 | 0.27 | 0.11 | 0.80 | 0.75 | 1.87 | 0 |
| `combine` | GREY -> GREY | 3.00 | 0.49 | 0.29 | 0.45 | - | 2.55 | 0.83 | 0.32 | 1.50 | 1.50 | 0.00 | 1 |
| `component_stats_block2x2_run_length` | GREY -> GREY | 2.00 | 8.72 | 2.23 | 2.29 | - | 2.02 | 7.75 | 1.28 | 1.27 | 1.34 | 15.41 | 0 |
| `component_stats_quad_like_candidates` | GREY -> GREY | 2.00 | 7.91 | 1.36 | 1.44 | - | 1.07 | 2.22 | 0.60 | 1.25 | 1.25 | 9.44 | 0 |
| `component_stats_run_length` | GREY -> GREY | 2.00 | 7.91 | 1.36 | 1.44 | - | 1.07 | 2.22 | 0.60 | 1.25 | 1.25 | 9.47 | 0 |
| `component_stats_run_length_release_workspace` | GREY -> GREY | 2.00 | 7.91 | 1.36 | 1.44 | - | 1.07 | 2.22 | 0.60 | 1.25 | 1.25 | 9.42 | 0 |
| `connected_components` | GREY -> GREY | 2.00 | 7.91 | 1.36 | 1.44 | - | 1.07 | 2.22 | 0.60 | 1.25 | 1.25 | 9.45 | 0 |
| `copy` | GREY -> GREY | 2.00 | 1.06 | 1.06 | 0.16 | - | 0.09 | 0.25 | 0.16 | 1.75 | 1.75 | 0.00 | 0 |
| `distance_transform` | GREY -> GREY | 2.00 | 29.33 | 29.33 | 4.15 | - | 8.35 | 7.50 | 4.92 | 2.72 | 2.37 | 3.73 | 0 |
| `distance_transform_chessboard` | GREY -> GREY | 2.00 | 30.09 | 30.09 | 5.04 | - | 8.48 | 8.90 | 5.21 | 2.72 | 2.37 | 3.79 | 0 |
| `distance_transform_cityblock` | GREY -> GREY | 2.00 | 29.33 | 29.33 | 4.15 | - | 8.36 | 7.50 | 4.92 | 2.72 | 2.37 | 3.71 | 0 |
| `distance_transform_l2` | GREY -> GREY | 2.00 | 191 | 191 | 122 | - | 142 | 202 | 139 | 66.60 | 2.23 | 936 | 0 |
| `distance_transform_signed_l2_bias128` | GREY -> GREY | 2.00 | 370 | 370 | 239 | - | 286 | 390 | 242 | 143 | 10.35 | 955 | 8 |
| `downscale` | GREY -> GREY | 2.00 | 3.20 | 0.43 | 0.30 | - | 0.35 | 0.70 | 0.18 | 1.37 | 1.38 | 0.22 | 0 |
| `fill` | GREY -> GREY | 2.00 | 0.18 | 0.26 | 0.33 | - | 0.11 | 0.65 | 0.17 | 1.25 | 1.25 | 0.62 | 0 |
| `fill_holes` | GREY -> GREY | 2.00 | 2.84 | 2.33 | 1.56 | - | 4.28 | 2.47 | 0.85 | 5.19 | 5.44 | 3.77 | 0 |
| `filter_majority` | GREY -> GREY | 2.00 | 13.34 | 4.68 | 8.00 | - | 33.45 | 11.23 | 5.39 | 1.25 | 1.25 | 35.79 | 0 |
| `flood_fill_luma_tolerance` | GREY -> GREY | 2.00 | 0.85 | 0.85 | 0.73 | - | 0.99 | 1.65 | 0.43 | 1.30 | 1.27 | 6.85 | 0 |
| `flood_fill_seeded` | GREY -> GREY | 2.00 | 8.90 | 8.90 | 6.05 | - | 10.87 | 8.85 | 2.81 | 5.14 | 5.40 | 54.71 | 0 |
| `gate_by_gradient` | GREY -> GREY | 2.00 | 0.17 | 0.27 | 0.32 | - | 0.11 | 0.63 | 0.16 | 1.25 | 1.25 | 0.63 | 0 |
| `hit_or_miss` | GREY -> GREY | 2.00 | 5.47 | 3.18 | 4.57 | - | 9.97 | 6.95 | 2.47 | 1.75 | 1.75 | 5.76 | 0 |
| `invert` | GREY -> GREY | 2.00 | 0.30 | 0.15 | 0.32 | - | 0.91 | 0.32 | 0.57 | 1.25 | 1.25 | 0.00 | 1 |
| `morphology` | GREY -> GREY | 2.00 | 3.80 | 1.71 | 3.75 | - | 13.90 | 4.82 | 1.88 | 1.80 | 1.75 | 4.94 | 1 |
| `morphology_dilate_rect_radius2` | GREY -> GREY | 2.00 | 2.95 | 1.08 | 2.35 | - | 11.46 | 3.14 | 1.07 | 1.75 | 1.75 | 1.82 | 1 |
| `morphology_erode_rect_radius2` | GREY -> GREY | 2.00 | 2.94 | 1.08 | 2.33 | - | 11.44 | 3.13 | 1.06 | 1.76 | 1.75 | 2.21 | 1 |
| `prepare_watershed` | GREY -> GREY | 2.00 | 82.45 | 82.45 | 48.42 | - | 47.40 | 77.82 | 25.88 | 65.98 | 2.20 | 48.82 | 0 |
| `prune_sparse` | GREY -> GREY | 2.00 | 13.63 | 5.16 | 8.36 | - | 36.20 | 11.84 | 5.69 | 1.25 | 1.25 | 35.00 | 0 |
| `reconstruct_morphology` | GREY -> GREY | 2.00 | 0.43 | 0.43 | 7.27 | - | 9.52 | 14.73 | 3.79 | 2.75 | 2.75 | 1.41 | 0 |
| `remove_small_holes` | GREY -> GREY | 2.00 | 10.14 | 10.21 | 10.08 | - | 9.14 | 17.15 | 4.49 | 1.30 | 1.33 | 0.67 | 0 |
| `remove_small_noise` | GREY -> GREY | 2.00 | 9.01 | 2.48 | 2.57 | - | 2.37 | 9.11 | 1.47 | 1.31 | 1.33 | 15.41 | 0 |
| `skeletonize` | GREY -> GREY | 2.00 | 376 | 289 | 274 | - | 623 | 412 | 129 | 52.03 | 52.29 | 886 | 9 |
| `skeletonize_zhang_suen` | GREY -> GREY | 2.00 | 211 | 41.38 | 44.66 | - | 114 | 59.69 | 18.54 | 3.29 | 3.29 | 12.35 | 1 |
| `threshold` | GREY -> GREY | 2.00 | 0.52 | 0.23 | 0.38 | 0.38 | 0.10 | 0.58 | 0.19 | 1.06 | 1.00 | 0.00 | 1 |
| `threshold_adaptive_gaussian` | GREY -> GREY | 2.00 | 21.84 | 15.84 | 10.46 | - | 89.94 | 14.36 | 6.53 | 3.05 | 1.76 | 15.48 | 0 |
| `threshold_adaptive_mean` | GREY -> GREY | 2.00 | 36.27 | 3.18 | 5.37 | 5.37 | 34.70 | 7.36 | 3.35 | 1.79 | 1.75 | 7.64 | 0 |
| `threshold_adaptive_mean_radius8` | GREY -> GREY | 2.00 | 29.69 | 21.25 | 34.76 | - | 163 | 39.59 | 15.22 | 2.74 | 1.75 | 162 | 0 |
| `threshold_bradley_roth` | GREY -> GREY | 2.00 | 106 | 20.89 | 30.92 | 30.92 | 161 | 31.78 | 15.40 | 2.75 | 1.75 | 162 | 0 |
| `threshold_hysteresis` | GREY -> GREY | 2.00 | 92.21 | 91.61 | 91.41 | - | 99.86 | 216 | 55.37 | 9.46 | 5.94 | 186 | 0 |
| `threshold_integral_niblack` | GREY -> GREY | 2.00 | 46.63 | 38.86 | 44.80 | - | 131 | 65.07 | 42.83 | 21.38 | 17.40 | 10.00 | 0 |
| `threshold_integral_sauvola` | GREY -> GREY | 2.00 | 49.70 | 39.54 | 45.70 | - | 139 | 66.22 | 42.87 | 21.40 | 17.40 | 10.01 | 0 |
| `threshold_mean_sauvola_cascade` | GREY -> GREY | 2.00 | 66.56 | 23.83 | 29.63 | - | 172 | 39.00 | 39.20 | 3.96 | 1.75 | 9.80 | 0 |
| `threshold_niblack` | GREY -> GREY | 2.00 | 25.92 | 20.59 | 24.76 | - | 120 | 37.73 | 36.72 | 3.67 | 1.75 | 10.78 | 0 |
| `threshold_otsu` | GREY -> GREY | 2.00 | 3.01 | 2.76 | 4.90 | - | 6.53 | 5.33 | 2.80 | 2.25 | 2.26 | 0.61 | 0 |
| `threshold_sauvola` | GREY -> GREY | 2.00 | 29.46 | 21.27 | 25.67 | - | 129 | 39.06 | 36.93 | 3.80 | 1.75 | 10.78 | 0 |
| `threshold_triangle` | GREY -> GREY | 2.00 | 2.65 | 2.66 | 4.58 | - | 6.67 | 4.83 | 2.73 | 1.75 | 1.76 | 0.00 | 0 |

### motion

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `absolute_difference` | GREY -> GREY | 3.00 | 0.40 | 0.12 | 0.38 | 0.38 | 1.42 | 0.77 | 0.32 | 3.32 | 3.50 | 0.00 | 1 |
| `dense_block_matching` | GREY -> R8 | 2.00 | 1.70 | 1.70 | 0.01 | - | 0.01 | 0.02 | 0.00 | 2.98 | 3.25 | 0.00 | 2 |
| `difference` | GREY -> GREY | 3.00 | 0.88 | 0.41 | 0.45 | 0.45 | 2.24 | 0.89 | 0.32 | 1.50 | 1.50 | 0.00 | 1 |
| `extract_regions` | GREY -> GREY | 2.00 | 6.53 | 2.13 | 2.83 | - | 2.19 | 8.62 | 2.33 | 4.10 | 4.45 | 20.33 | 1 |
| `heat_map_fade` | GREY -> GREY | 2.00 | 0.62 | 0.10 | 0.38 | - | 0.06 | 0.63 | 0.19 | 3.98 | 4.25 | 0.00 | 1 |
| `highlight_motion` | RG24 -> RG24 | 3.00 | 4.30 | 2.20 | 2.01 | - | 12.67 | 3.01 | 1.52 | 3.57 | 3.66 | 0.00 | 1 |
| `lucas_kanade_driver` | GREY pair -> flow | 0.00 | 120 | 86.29 | 50.18 | 40.09 | 45.25 | 62.18 | 25.18 | - | - | 420 | 0 |
| `running_average_background` | GREY -> GREY | 2.00 | 4.84 | 2.63 | 4.72 | - | 40.18 | 6.82 | 3.89 | 6.48 | 6.75 | 1.43 | 1 |
| `running_variance_background` | GREY -> GREY | 2.00 | 9.32 | 4.85 | 8.36 | - | 84.86 | 12.58 | 13.26 | 8.46 | 8.75 | 0.60 | 1 |
| `scene_change` | GREY -> R8 | 2.00 | 8.35 | 2.27 | 0.82 | 0.62 | 0.48 | 1.79 | 0.50 | 3.99 | 4.26 | 0.62 | 1 |
| `sparse_lucas_kanade` | GREY -> R8 | 2.00 | 1.70 | 1.70 | 0.01 | 0.01 | 0.01 | 0.02 | 0.00 | 2.98 | 3.25 | 0.00 | 2 |
| `threshold_difference` | GREY -> GREY | 3.00 | 4.08 | 3.13 | 2.65 | 2.65 | 23.07 | 3.39 | 1.25 | 3.34 | 3.50 | 1.01 | 1 |
| `trail_motion` | GREY -> GREY | 3.00 | 3.80 | 0.59 | 0.63 | - | 0.09 | 0.95 | 0.38 | 2.99 | 3.17 | 0.00 | 1 |

### sampling

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `extract_patch` | R8 -> R8 | 2.00 | 1.00 | 1.00 | 0.01 | - | 0.01 | 0.02 | 0.00 | 0.50 | 0.50 | 0.00 | 1 |
| `sample_cell_grid_direct` | R8 -> R8 | 2.00 | 3.17 | 2.69 | 1.62 | - | 4.54 | 2.59 | 0.94 | 1.01 | 1.00 | 1.75 | 1 |
| `sample_grid` | R8 -> R8 | 2.00 | 1.17 | 1.05 | 0.06 | - | 0.16 | 0.10 | 0.03 | 0.55 | 0.48 | 0.00 | 1 |
| `sample_grid_direct` | R8 -> R8 | 2.00 | 1.19 | 1.07 | 0.07 | - | 0.16 | 0.11 | 0.04 | 0.54 | 0.48 | 0.00 | 1 |
| `sample_homography_grid_direct` | R8 -> R8 | 2.00 | 1.36 | 1.24 | 0.22 | - | 0.46 | 0.57 | 0.17 | 0.55 | 0.48 | 0.00 | 1 |
| `sample_remap` | R8 -> R8 | 2.00 | 16.15 | 16.15 | 11.40 | - | 13.70 | 14.88 | 5.45 | 5.42 | 5.48 | 1.34 | 1 |
| `sample_remap_linear` | R8 -> R8 | 2.00 | 53.39 | 51.57 | 22.65 | - | 37.73 | 37.04 | 15.71 | 5.48 | 5.50 | 4.47 | 1 |

### temporal

| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fuse_observations` | R8 -> R8 | 2.00 | 0.00 | 0.00 | 0.00 | - | 0.00 | 0.01 | 0.00 | 0.00 | 0.00 | 0.00 | 6 |
| `predict` | R8 -> R8 | 2.00 | 0.00 | 0.00 | 0.00 | - | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 2 |
| `smooth_detections` | R8 -> R8 | 2.00 | 0.00 | 0.00 | 0.00 | - | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 |
| `smooth_observations` | R8 -> R8 | 2.00 | 0.00 | 0.00 | 0.00 | - | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 2 |
| `smooth_pose_observations` | R8 -> R8 | 2.00 | 0.00 | 0.00 | 0.00 | - | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 |
| `stabilize_tracks` | R8 -> R8 | 2.00 | 0.00 | 0.00 | 0.00 | - | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 2 |

## Host hardware counters, three sizes

This host (`x86,simd` build, one pinned core of a shared machine): ns and instructions per pixel, IPC, L1D fills and DRAM reads (Zen 3 events, as in [stage-metrics.md](stage-metrics.md)) over the floor, branch misses per 1000 px. Wall time is inflated by the load; the counts are the part to read.

### aruco

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `aruco_decode` | 1280x800 | 1.443 | 13.48 | 2.13 | - | - | 3.73 |
| `aruco_decode` | 1920x1080 | 1.278 | 12.39 | 2.21 | - | - | 2.87 |
| `aruco_decode` | 3840x2160 | 0.570 | 5.56 | 2.26 | - | - | 1.10 |
| `decode_quad` | 1280x800 | -0.000 | 0.00 | 393 | 0.00 | 0.00 | 0.00 |
| `decode_quad` | 1920x1080 | -0.000 | 0.00 | 393 | 0.00 | 0.00 | 0.00 |
| `decode_quad` | 3840x2160 | 0.000 | 0.00 | 0.28 | 0.00 | 0.00 | 0.00 |
| `detect_and_decode_quads` | 1280x800 | 0.003 | 0.03 | 2.54 | 0.00 | 0.00 | 0.00 |
| `detect_and_decode_quads` | 1920x1080 | 0.001 | 0.01 | 2.16 | 0.00 | 0.00 | 0.00 |
| `detect_and_decode_quads` | 3840x2160 | -0.001 | 0.00 | 27753 | 0.00 | 0.00 | 0.00 |
| `estimate_tag_pose` | 1280x800 | 0.006 | 0.06 | 1.99 | 0.00 | 0.00 | 0.00 |
| `estimate_tag_pose` | 1920x1080 | 0.003 | 0.03 | 2.37 | 0.00 | 0.00 | 0.00 |
| `estimate_tag_pose` | 3840x2160 | 0.001 | 0.01 | 2.11 | 0.00 | 0.00 | 0.00 |
| `sample_bit_grid` | 1280x800 | 0.001 | 0.01 | 2.96 | 0.00 | 0.00 | 0.00 |
| `sample_bit_grid` | 1920x1080 | 0.000 | 0.00 | 3.84 | 0.00 | 0.00 | 0.00 |
| `sample_bit_grid` | 3840x2160 | -0.000 | 0.00 | 8416 | 0.00 | 0.00 | 0.00 |

### calibration

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `calibrate_camera` | 1280x800 | 0.107 | 1.64 | 3.40 | 0.04 | 0.00 | 0.14 |
| `calibrate_camera` | 1920x1080 | 0.043 | 0.66 | 3.36 | 0.02 | 0.00 | 0.06 |
| `calibrate_camera` | 3840x2160 | 0.012 | 0.19 | 3.44 | 0.01 | 0.00 | 0.02 |
| `estimate_pose` | 1280x800 | 0.001 | 0.02 | 4.11 | 0.00 | 0.00 | 0.00 |
| `estimate_pose` | 1920x1080 | 0.001 | 0.01 | 2.43 | 0.00 | 0.00 | 0.00 |
| `estimate_pose` | 3840x2160 | 0.000 | 0.00 | 4.04 | 0.00 | 0.00 | 0.00 |
| `solve_fixed_intrinsics` | 1280x800 | 0.000 | 0.00 | 3.37 | 0.00 | 0.00 | 0.00 |
| `solve_fixed_intrinsics` | 1920x1080 | 0.000 | 0.00 | 3.39 | 0.00 | 0.00 | 0.00 |
| `solve_fixed_intrinsics` | 3840x2160 | 0.000 | 0.00 | 2.58 | 0.00 | 0.00 | 0.00 |
| `solve_stereo` | 1280x800 | 0.007 | 0.06 | 2.90 | 0.00 | 0.00 | 0.00 |
| `solve_stereo` | 1920x1080 | 0.002 | 0.03 | 2.91 | 0.00 | 0.00 | 0.00 |
| `solve_stereo` | 3840x2160 | 0.001 | 0.01 | 2.91 | 0.00 | 0.00 | 0.00 |
| `undistort_map` | 1280x800 | 0.433 | 6.47 | 3.28 | 0.26 | 0.00 | 0.25 |
| `undistort_map` | 1920x1080 | 0.214 | 3.19 | 3.28 | 0.13 | 0.00 | 0.12 |
| `undistort_map` | 3840x2160 | 0.053 | 0.80 | 3.28 | 0.03 | 0.00 | 0.03 |

### color

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `adjust_color` | 1280x800 | 0.267 | 2.68 | 2.22 | 0.50 | 0.00 | 0.79 |
| `adjust_color` | 1920x1080 | 0.265 | 2.63 | 2.19 | 0.50 | 0.00 | 0.52 |
| `adjust_color` | 3840x2160 | 0.297 | 2.58 | 1.91 | 0.51 | 0.06 | 0.26 |
| `alpha_premultiply` | 1280x800 | 0.261 | 3.27 | 2.79 | 0.50 | 0.00 | 0.47 |
| `alpha_premultiply` | 1920x1080 | 0.223 | 3.23 | 3.19 | 0.50 | 0.00 | 0.00 |
| `alpha_premultiply` | 3840x2160 | 0.301 | 3.19 | 2.37 | 0.51 | 0.32 | 0.00 |
| `alpha_unpremultiply` | 1280x800 | 0.524 | 6.55 | 2.77 | 0.50 | 0.00 | 0.00 |
| `alpha_unpremultiply` | 1920x1080 | 0.634 | 6.51 | 2.37 | 0.50 | 0.00 | 0.00 |
| `alpha_unpremultiply` | 3840x2160 | 0.652 | 6.47 | 2.24 | 0.51 | 0.42 | 0.24 |
| `apply_mask` | 1280x800 | 0.183 | 2.51 | 3.07 | 2.01 | 0.00 | 0.00 |
| `apply_mask` | 1920x1080 | 0.187 | 2.50 | 3.08 | 2.01 | 0.00 | 0.00 |
| `apply_mask` | 3840x2160 | 0.191 | 2.50 | 2.87 | 2.01 | 0.57 | 0.00 |
| `bayer_demosaic_bilinear_3x3_to_rgb` | 1280x800 | 0.610 | 7.76 | 2.86 | 2.27 | 0.00 | 0.09 |
| `bayer_demosaic_bilinear_3x3_to_rgb` | 1920x1080 | 0.556 | 7.21 | 2.90 | 2.43 | 0.00 | 0.63 |
| `bayer_demosaic_bilinear_3x3_to_rgb` | 3840x2160 | 0.519 | 6.61 | 2.87 | 2.90 | 1.41 | 0.33 |
| `bayer_demosaic_to_rgb` | 1280x800 | 0.687 | 8.62 | 2.81 | 2.37 | 0.00 | 0.13 |
| `bayer_demosaic_to_rgb` | 1920x1080 | 0.638 | 8.02 | 2.84 | 2.56 | 0.00 | 0.62 |
| `bayer_demosaic_to_rgb` | 3840x2160 | 0.583 | 7.37 | 2.84 | 3.01 | 1.27 | 0.36 |
| `bayer_to_luma` | 1280x800 | 0.018 | 0.10 | 1.23 | 1.00 | 0.00 | 0.00 |
| `bayer_to_luma` | 1920x1080 | 0.016 | 0.10 | 1.36 | 1.00 | 0.00 | 0.00 |
| `bayer_to_luma` | 3840x2160 | 0.018 | 0.09 | 1.18 | 1.00 | 0.00 | 0.00 |
| `channel_swap` | 1280x800 | 0.048 | 0.29 | 1.32 | 1.00 | 0.00 | 0.00 |
| `channel_swap` | 1920x1080 | 0.064 | 0.28 | 1.00 | 1.00 | 0.01 | 0.00 |
| `channel_swap` | 3840x2160 | 0.182 | 0.28 | 0.34 | 1.00 | 0.64 | 0.00 |
| `convert_to_luma` | 1280x800 | 0.098 | 1.94 | 4.44 | 1.01 | 0.00 | 0.00 |
| `convert_to_luma` | 1920x1080 | 0.091 | 1.94 | 4.72 | 1.01 | 0.00 | 0.00 |
| `convert_to_luma` | 3840x2160 | 0.126 | 1.94 | 3.41 | 1.01 | 0.29 | 0.00 |
| `histogram_color` | 1280x800 | 2.238 | 30.06 | 3.16 | 0.54 | 0.00 | 0.78 |
| `histogram_color` | 1920x1080 | 2.211 | 30.04 | 3.18 | 0.54 | 0.00 | 0.53 |
| `histogram_color` | 3840x2160 | 2.239 | 30.02 | 3.15 | 0.53 | 0.63 | 0.26 |
| `hls_to_rgb` | 1280x800 | 1.672 | 18.63 | 2.48 | 1.05 | 0.00 | 0.00 |
| `hls_to_rgb` | 1920x1080 | 1.684 | 18.63 | 2.47 | 1.03 | 0.07 | 0.00 |
| `hls_to_rgb` | 3840x2160 | 1.676 | 18.63 | 2.48 | 1.05 | 0.94 | 0.00 |
| `hsv_to_rgb` | 1280x800 | 1.083 | 11.79 | 2.58 | 1.04 | 0.00 | 0.00 |
| `hsv_to_rgb` | 1920x1080 | 1.063 | 11.78 | 2.58 | 1.02 | 0.03 | 0.00 |
| `hsv_to_rgb` | 3840x2160 | 1.082 | 11.78 | 2.56 | 1.04 | 0.84 | 0.01 |
| `in_place_channel_swap` | 1280x800 | 0.169 | 2.47 | 3.30 | 0.50 | 0.00 | 0.00 |
| `in_place_channel_swap` | 1920x1080 | 0.172 | 2.47 | 3.26 | 0.50 | 0.00 | 0.00 |
| `in_place_channel_swap` | 3840x2160 | 0.180 | 2.47 | 3.06 | 0.50 | 0.07 | 0.00 |
| `joint_histogram` | 1280x800 | 1.849 | 22.07 | 2.75 | 5.62 | 0.00 | 0.78 |
| `joint_histogram` | 1920x1080 | 1.871 | 22.04 | 2.73 | 5.29 | 0.09 | 0.53 |
| `joint_histogram` | 3840x2160 | 2.098 | 22.02 | 2.74 | 5.40 | 1.03 | 0.29 |
| `lab_to_rgb` | 1280x800 | 3.293 | 26.41 | 1.80 | 1.46 | 0.00 | 0.00 |
| `lab_to_rgb` | 1920x1080 | 3.286 | 26.41 | 1.80 | 1.39 | 0.06 | 0.00 |
| `lab_to_rgb` | 3840x2160 | 3.362 | 26.41 | 1.76 | 1.49 | 1.03 | 0.00 |
| `luv_to_rgb` | 1280x800 | 22.776 | 209 | 2.06 | 1.70 | 0.00 | 22.24 |
| `luv_to_rgb` | 1920x1080 | 22.839 | 209 | 2.06 | 1.51 | 0.77 | 16.09 |
| `luv_to_rgb` | 3840x2160 | 22.972 | 209 | 2.06 | 1.72 | 0.97 | 9.14 |
| `measure_color_percentiles` | 1280x800 | 2.894 | 35.07 | 3.02 | 1.09 | 0.00 | 0.88 |
| `measure_color_percentiles` | 1920x1080 | 2.897 | 35.04 | 3.05 | 1.10 | 0.00 | 0.59 |
| `measure_color_percentiles` | 3840x2160 | 2.925 | 35.02 | 3.05 | 1.10 | 0.81 | 0.29 |
| `measure_color_stats` | 1280x800 | 0.705 | 6.35 | 2.03 | 1.07 | 0.00 | 1.49 |
| `measure_color_stats` | 1920x1080 | 0.715 | 5.60 | 2.02 | 1.08 | 0.00 | 1.59 |
| `measure_color_stats` | 3840x2160 | 0.338 | 4.84 | 3.58 | 1.02 | 0.57 | 0.77 |
| `merge_masks` | 1280x800 | 0.020 | 0.16 | 1.80 | 1.51 | 0.00 | 0.00 |
| `merge_masks` | 1920x1080 | 0.022 | 0.16 | 1.58 | 1.51 | 0.00 | 0.00 |
| `merge_masks` | 3840x2160 | 0.036 | 0.16 | 0.94 | 1.53 | 0.11 | 0.00 |
| `rgb_to_hls` | 1280x800 | 1.626 | 16.10 | 2.21 | 1.04 | 0.00 | 0.01 |
| `rgb_to_hls` | 1920x1080 | 1.640 | 16.10 | 2.18 | 1.02 | 0.08 | 0.00 |
| `rgb_to_hls` | 3840x2160 | 1.647 | 16.09 | 2.17 | 1.04 | 0.99 | 0.00 |
| `rgb_to_hsv` | 1280x800 | 0.857 | 8.60 | 2.30 | 1.03 | 0.00 | 0.00 |
| `rgb_to_hsv` | 1920x1080 | 0.868 | 8.60 | 2.30 | 1.01 | 0.08 | 0.00 |
| `rgb_to_hsv` | 3840x2160 | 0.847 | 8.59 | 2.31 | 1.03 | 0.95 | 0.00 |
| `rgb_to_lab` | 1280x800 | 4.020 | 15.32 | 0.86 | 11.01 | 0.00 | 0.01 |
| `rgb_to_lab` | 1920x1080 | 4.034 | 15.32 | 0.85 | 10.63 | 0.19 | 0.00 |
| `rgb_to_lab` | 3840x2160 | 4.011 | 15.31 | 0.86 | 10.95 | 0.89 | 0.01 |
| `rgb_to_luv` | 1280x800 | 9.526 | 65.82 | 1.54 | 1.35 | 0.00 | 0.00 |
| `rgb_to_luv` | 1920x1080 | 9.618 | 65.82 | 1.53 | 1.17 | 0.60 | 0.00 |
| `rgb_to_luv` | 3840x2160 | 9.669 | 65.81 | 1.52 | 1.27 | 1.10 | 0.02 |
| `rgb_to_xyz` | 1280x800 | 0.579 | 7.85 | 3.09 | 1.03 | 0.00 | 0.00 |
| `rgb_to_xyz` | 1920x1080 | 0.579 | 7.85 | 3.07 | 1.01 | 0.02 | 0.00 |
| `rgb_to_xyz` | 3840x2160 | 0.579 | 7.84 | 2.99 | 1.03 | 0.86 | 0.00 |
| `rgb_to_ycbcr` | 1280x800 | 0.613 | 7.46 | 2.86 | 1.04 | 0.00 | 0.00 |
| `rgb_to_ycbcr` | 1920x1080 | 0.563 | 7.41 | 2.97 | 1.03 | 0.02 | 0.53 |
| `rgb_to_ycbcr` | 3840x2160 | 0.443 | 7.36 | 3.65 | 1.03 | 0.66 | 0.26 |
| `threshold_color` | 1280x800 | 0.156 | 2.14 | 3.14 | 2.02 | 0.00 | 0.01 |
| `threshold_color` | 1920x1080 | 0.114 | 2.08 | 4.48 | 2.02 | 0.00 | 0.01 |
| `threshold_color` | 3840x2160 | 0.225 | 2.02 | 2.39 | 2.05 | 1.17 | 0.17 |
| `xyz_to_rgb` | 1280x800 | 0.576 | 7.85 | 3.08 | 1.03 | 0.00 | 0.00 |
| `xyz_to_rgb` | 1920x1080 | 0.571 | 7.85 | 3.10 | 1.01 | 0.00 | 0.00 |
| `xyz_to_rgb` | 3840x2160 | 0.632 | 7.84 | 2.81 | 1.03 | 0.85 | 0.00 |
| `ycbcr_to_rgb` | 1280x800 | 0.459 | 6.06 | 2.97 | 1.04 | 0.00 | 0.45 |
| `ycbcr_to_rgb` | 1920x1080 | 0.443 | 6.01 | 3.05 | 1.03 | 0.00 | 0.01 |
| `ycbcr_to_rgb` | 3840x2160 | 0.490 | 5.96 | 2.74 | 1.05 | 0.68 | 0.00 |
| `yuv_to_rgb` | 1280x800 | 0.617 | 7.36 | 2.68 | 1.04 | 0.00 | 0.02 |
| `yuv_to_rgb` | 1920x1080 | 0.605 | 7.28 | 2.74 | 1.05 | 0.00 | 0.01 |
| `yuv_to_rgb` | 3840x2160 | 0.624 | 7.20 | 2.60 | 1.06 | 0.75 | 0.26 |

### contour

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `analyze_contours` | 1280x800 | 0.002 | 0.03 | 2.47 | 0.00 | 0.00 | 0.00 |
| `analyze_contours` | 1920x1080 | 0.001 | 0.01 | 4.25 | 0.00 | 0.00 | 0.00 |
| `analyze_contours` | 3840x2160 | 0.000 | 0.00 | 2.38 | 0.00 | 0.00 | 0.00 |
| `connected_component_boundaries` | 1280x800 | 3.943 | 78.06 | 4.39 | 10.67 | 0.00 | 51.71 |
| `connected_component_boundaries` | 1920x1080 | 4.003 | 77.95 | 4.30 | 11.70 | 0.00 | 48.29 |
| `connected_component_boundaries` | 3840x2160 | 9.626 | 77.84 | 1.81 | 13.64 | 6.78 | 44.63 |
| `connected_component_external_boundaries` | 1280x800 | 3.660 | 85.83 | 5.22 | 3.66 | 0.00 | 46.77 |
| `connected_component_external_boundaries` | 1920x1080 | 3.671 | 85.76 | 5.24 | 4.01 | 0.00 | 43.69 |
| `connected_component_external_boundaries` | 3840x2160 | 3.729 | 85.70 | 5.15 | 4.54 | 0.43 | 40.40 |
| `convex_hull` | 1280x800 | 0.006 | 0.06 | 2.27 | 0.00 | 0.00 | 0.00 |
| `convex_hull` | 1920x1080 | 0.003 | 0.03 | 2.24 | 0.00 | 0.00 | 0.00 |
| `convex_hull` | 3840x2160 | 0.001 | 0.01 | 2.26 | 0.00 | 0.00 | 0.00 |
| `convexity_defects` | 1280x800 | 0.005 | 0.12 | 4.76 | 0.00 | 0.00 | 0.00 |
| `convexity_defects` | 1920x1080 | 0.003 | 0.06 | 4.75 | 0.00 | 0.00 | 0.00 |
| `convexity_defects` | 3840x2160 | 0.001 | 0.01 | 4.73 | 0.00 | 0.00 | 0.00 |
| `enclosing_circle` | 1280x800 | 0.001 | 0.01 | 1.69 | 0.00 | 0.00 | 0.00 |
| `enclosing_circle` | 1920x1080 | 0.001 | 0.00 | 1.66 | 0.00 | 0.00 | 0.00 |
| `enclosing_circle` | 3840x2160 | 0.000 | 0.00 | 1.61 | 0.00 | 0.00 | 0.00 |
| `extract_quads` | 1280x800 | 0.005 | 0.08 | 3.68 | 0.00 | 0.00 | 0.00 |
| `extract_quads` | 1920x1080 | 0.003 | 0.04 | 3.14 | 0.00 | 0.00 | 0.00 |
| `extract_quads` | 3840x2160 | 0.001 | 0.01 | 3.82 | 0.00 | 0.00 | 0.00 |
| `filter_contours` | 1280x800 | 0.003 | 0.03 | 2.24 | 0.00 | 0.00 | 0.01 |
| `filter_contours` | 1920x1080 | 0.001 | 0.02 | 3.48 | 0.00 | 0.00 | 0.00 |
| `filter_contours` | 3840x2160 | 0.000 | 0.00 | 4.25 | 0.00 | 0.00 | 0.00 |
| `link_runs_ccomp_boundaries` | 1280x800 | 1.906 | 32.91 | 3.81 | 6.37 | 0.00 | 29.27 |
| `link_runs_ccomp_boundaries` | 1920x1080 | 1.889 | 33.60 | 3.92 | 6.42 | 0.00 | 32.20 |
| `link_runs_ccomp_boundaries` | 3840x2160 | 2.039 | 35.95 | 3.91 | 6.29 | 1.88 | 28.25 |
| `link_runs_external_boundaries` | 1280x800 | 1.139 | 20.99 | 4.07 | 2.75 | 0.00 | 21.38 |
| `link_runs_external_boundaries` | 1920x1080 | 1.194 | 21.02 | 3.89 | 2.70 | 0.00 | 22.64 |
| `link_runs_external_boundaries` | 3840x2160 | 1.223 | 21.38 | 3.86 | 2.66 | 0.00 | 20.82 |
| `measure_contours` | 1280x800 | 0.000 | 0.01 | 2.72 | 0.00 | 0.00 | 0.00 |
| `measure_contours` | 1920x1080 | 0.000 | 0.00 | 3.01 | 0.00 | 0.00 | 0.00 |
| `measure_contours` | 3840x2160 | 0.000 | 0.00 | 2.97 | 0.00 | 0.00 | 0.00 |
| `rank_contours` | 1280x800 | 0.004 | 0.07 | 4.00 | 0.00 | 0.00 | 0.00 |
| `rank_contours` | 1920x1080 | 0.002 | 0.03 | 3.47 | 0.00 | 0.00 | 0.00 |
| `rank_contours` | 3840x2160 | 0.000 | 0.01 | 4.07 | 0.00 | 0.00 | 0.00 |
| `raster_boundary_scan` | 1280x800 | 0.699 | 15.59 | 4.97 | 3.30 | 0.00 | 3.08 |
| `raster_boundary_scan` | 1920x1080 | 1.327 | 14.76 | 2.52 | 4.61 | 0.00 | 1.99 |
| `raster_boundary_scan` | 3840x2160 | 0.631 | 13.83 | 4.98 | 4.66 | 0.10 | 1.24 |
| `run_quad_tracer` | 1280x800 | 0.716 | 7.19 | 2.28 | - | - | 5.13 |
| `run_quad_tracer` | 1920x1080 | 0.582 | 5.80 | 2.27 | - | - | 4.89 |
| `run_quad_tracer` | 3840x2160 | 0.356 | 3.52 | 2.26 | - | - | 3.55 |
| `select_largest_contour` | 1280x800 | 0.005 | 0.05 | 2.39 | 0.00 | 0.00 | 0.00 |
| `select_largest_contour` | 1920x1080 | 0.002 | 0.03 | 3.85 | 0.00 | 0.00 | 0.00 |
| `select_largest_contour` | 3840x2160 | 0.000 | 0.01 | 3.99 | 0.00 | 0.00 | 0.00 |
| `shape_matching` | 1280x800 | 0.010 | 0.15 | 3.23 | 0.00 | 0.00 | 0.00 |
| `shape_matching` | 1920x1080 | 0.005 | 0.08 | 3.27 | 0.00 | 0.00 | 0.00 |
| `shape_matching` | 3840x2160 | 0.001 | 0.02 | 3.28 | 0.00 | 0.00 | 0.00 |
| `simplify_contours` | 1280x800 | 0.004 | 0.07 | 4.08 | 0.00 | 0.00 | 0.01 |
| `simplify_contours` | 1920x1080 | 0.002 | 0.03 | 4.04 | 0.00 | 0.00 | 0.01 |
| `simplify_contours` | 3840x2160 | 0.001 | 0.01 | 2.31 | 0.00 | 0.00 | 0.00 |
| `suzuki_abe_ccomp_border_following` | 1280x800 | 1.185 | 26.98 | 5.26 | 11.47 | 0.00 | 6.19 |
| `suzuki_abe_ccomp_border_following` | 1920x1080 | 2.277 | 26.33 | 2.77 | 11.50 | 0.00 | 5.53 |
| `suzuki_abe_ccomp_border_following` | 3840x2160 | 1.381 | 25.61 | 4.15 | 11.26 | 5.87 | 5.14 |
| `suzuki_abe_ccomp_border_following_release_scratch` | 1280x800 | 2.350 | 26.98 | 2.72 | 11.79 | 0.00 | 6.40 |
| `suzuki_abe_ccomp_border_following_release_scratch` | 1920x1080 | 1.143 | 26.33 | 5.20 | 11.30 | 0.17 | 5.40 |
| `suzuki_abe_ccomp_border_following_release_scratch` | 3840x2160 | 1.485 | 25.61 | 3.87 | 11.22 | 7.14 | 5.15 |
| `suzuki_abe_external_border_following` | 1280x800 | 0.521 | 8.18 | 3.48 | 2.10 | 0.00 | 4.78 |
| `suzuki_abe_external_border_following` | 1920x1080 | 0.540 | 7.90 | 3.26 | 1.96 | 0.00 | 4.44 |
| `suzuki_abe_external_border_following` | 3840x2160 | 0.498 | 7.55 | 3.44 | 1.67 | 0.00 | 4.19 |

### depth

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `stereo_block_matching` | 1280x800 | 277 | 2977 | 2.47 | 222 | 6.08 | 1803 |
| `stereo_block_matching` | 1920x1080 | 161 | 3057 | 4.27 | 202 | 5.49 | 1733 |
| `stereo_block_matching` | 3840x2160 | 164 | 3147 | 4.30 | 206 | 5.98 | 1799 |
| `stereo_sgbm` | 1280x800 | 155 | 3034 | 4.66 | 238 | 1.14 | 3453 |
| `stereo_sgbm` | 1920x1080 | 255 | 3045 | 2.76 | 249 | 4.51 | 3458 |
| `stereo_sgbm` | 3840x2160 | 255 | 3056 | 2.77 | 251 | 4.63 | 3473 |

### detectors

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `aruco_mask_prep` | 1280x800 | 0.318 | 3.12 | 2.29 | 1.49 | 0.00 | 0.03 |
| `aruco_mask_prep` | 1920x1080 | 0.277 | 2.63 | 2.21 | 1.93 | 0.00 | 0.54 |
| `aruco_mask_prep` | 3840x2160 | 0.244 | 2.11 | 2.04 | 2.22 | 0.09 | 0.27 |
| `detect_aruco` | 1280x800 | 1.875 | 20.55 | 2.57 | 7.19 | 0.00 | 2.24 |
| `detect_aruco` | 1920x1080 | 1.782 | 19.65 | 2.59 | 7.92 | 0.00 | 2.82 |
| `detect_aruco` | 3840x2160 | 1.779 | 18.74 | 2.47 | 9.10 | 2.16 | 1.78 |
| `find_candidate_quads` | 1280x800 | 0.370 | 4.57 | 2.89 | 1.61 | 0.00 | 1.79 |
| `find_candidate_quads` | 1920x1080 | 0.348 | 4.36 | 2.90 | 1.59 | 0.00 | 1.43 |
| `find_candidate_quads` | 3840x2160 | 0.330 | 4.12 | 2.86 | 1.56 | 0.09 | 0.83 |
| `run_pipeline` | 1280x800 | 1.049 | 11.15 | 2.49 | 4.22 | 0.00 | 1.90 |
| `run_pipeline` | 1920x1080 | 0.977 | 10.47 | 2.49 | 4.68 | 0.00 | 1.98 |
| `run_pipeline` | 3840x2160 | 0.988 | 9.74 | 2.31 | 5.34 | 0.73 | 1.38 |

### draw

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `draw_component_labels` | 1280x800 | 0.138 | 1.91 | 3.07 | 0.00 | 0.00 | 0.29 |
| `draw_component_labels` | 1920x1080 | 0.091 | 1.26 | 3.10 | 0.00 | 0.00 | 0.14 |
| `draw_component_labels` | 3840x2160 | 0.046 | 0.63 | 3.03 | 0.00 | 0.00 | 0.03 |
| `draw_contours` | 1280x800 | 5.878 | 79.27 | 3.04 | 0.30 | 0.00 | 13.40 |
| `draw_contours` | 1920x1080 | 5.174 | 69.82 | 3.04 | 0.19 | 0.00 | 8.77 |
| `draw_contours` | 3840x2160 | 5.117 | 68.90 | 3.03 | 0.09 | 0.02 | 4.29 |
| `draw_detections` | 1280x800 | 0.074 | 1.00 | 3.02 | 0.00 | 0.00 | 0.19 |
| `draw_detections` | 1920x1080 | 0.048 | 0.67 | 3.09 | 0.00 | 0.00 | 0.09 |
| `draw_detections` | 3840x2160 | 0.024 | 0.33 | 3.04 | 0.00 | 0.00 | 0.02 |
| `draw_flow_vectors` | 1280x800 | 0.019 | 0.27 | 3.10 | 0.00 | 0.00 | 0.04 |
| `draw_flow_vectors` | 1920x1080 | -0.001 | 0.18 | 363793 | 0.00 | 0.00 | 0.02 |
| `draw_flow_vectors` | 3840x2160 | 0.006 | 0.09 | 2.98 | 0.00 | 0.00 | 0.01 |
| `draw_heat_map` | 1280x800 | 0.155 | 2.03 | 2.94 | 2.04 | 0.00 | 0.41 |
| `draw_heat_map` | 1920x1080 | 0.156 | 1.94 | 2.87 | 2.04 | 0.00 | 0.00 |
| `draw_heat_map` | 3840x2160 | 0.216 | 1.86 | 1.93 | 2.05 | 1.53 | 0.00 |
| `draw_label_map` | 1280x800 | 0.671 | 11.82 | 3.90 | 3.61 | 0.00 | 3.14 |
| `draw_label_map` | 1920x1080 | 0.981 | 11.69 | 2.79 | 3.70 | 0.23 | 3.18 |
| `draw_label_map` | 3840x2160 | 0.977 | 11.63 | 2.75 | 3.73 | 3.11 | 3.70 |
| `draw_pose_axes` | 1280x800 | 0.351 | 4.81 | 3.08 | 0.02 | 0.00 | 0.80 |
| `draw_pose_axes` | 1920x1080 | 0.313 | 4.30 | 3.07 | 0.01 | 0.00 | 0.53 |
| `draw_pose_axes` | 3840x2160 | 0.309 | 4.26 | 3.08 | 0.01 | 0.00 | 0.26 |
| `draw_primitives` | 1280x800 | 2.035 | 27.57 | 3.04 | 0.14 | 0.00 | 4.32 |
| `draw_primitives` | 1920x1080 | 1.980 | 27.00 | 3.05 | 0.12 | 0.00 | 3.12 |
| `draw_primitives` | 3840x2160 | 1.991 | 26.86 | 3.05 | 0.09 | 0.00 | 1.55 |
| `overlay_frame` | 1280x800 | 0.050 | 0.29 | 1.26 | 3.02 | 0.00 | 0.00 |
| `overlay_frame` | 1920x1080 | 0.054 | 0.28 | 1.16 | 3.04 | 0.00 | 0.00 |
| `overlay_frame` | 3840x2160 | 0.237 | 0.28 | 0.26 | 3.01 | 2.22 | 0.01 |
| `overlay_frame_additive` | 1280x800 | 0.057 | 0.76 | 2.95 | 3.00 | 0.00 | 0.00 |
| `overlay_frame_additive` | 1920x1080 | 0.055 | 0.75 | 3.06 | 3.00 | 0.00 | 0.00 |
| `overlay_frame_additive` | 3840x2160 | 0.225 | 0.75 | 0.75 | 3.01 | 2.36 | 0.00 |
| `overlay_frame_replace` | 1280x800 | 0.051 | 0.29 | 1.23 | 3.03 | 0.00 | 0.00 |
| `overlay_frame_replace` | 1920x1080 | 0.053 | 0.28 | 1.17 | 3.04 | 0.00 | 0.00 |
| `overlay_frame_replace` | 3840x2160 | 0.245 | 0.28 | 0.26 | 3.01 | 1.95 | 0.00 |
| `overlay_frame_source_over` | 1280x800 | 0.054 | 0.29 | 1.19 | 3.01 | 0.00 | 0.00 |
| `overlay_frame_source_over` | 1920x1080 | 0.049 | 0.28 | 1.28 | 3.04 | 0.00 | 0.00 |
| `overlay_frame_source_over` | 3840x2160 | 0.268 | 0.28 | 0.23 | 3.02 | 2.34 | 0.00 |
| `overlay_mask` | 1280x800 | 0.191 | 2.42 | 2.87 | 2.05 | 0.00 | 0.01 |
| `overlay_mask` | 1920x1080 | 0.193 | 2.35 | 2.81 | 2.07 | 0.00 | 0.01 |
| `overlay_mask` | 3840x2160 | 0.184 | 2.28 | 2.53 | 2.09 | 1.37 | 0.26 |
| `overlay_mask_additive` | 1280x800 | 0.206 | 2.56 | 2.81 | 2.05 | 0.00 | 0.00 |
| `overlay_mask_additive` | 1920x1080 | 0.205 | 2.49 | 2.76 | 2.07 | 0.00 | 0.00 |
| `overlay_mask_additive` | 3840x2160 | 0.189 | 2.41 | 2.62 | 2.04 | 0.84 | 0.26 |
| `overlay_mask_replace` | 1280x800 | 0.196 | 2.42 | 2.79 | 2.05 | 0.00 | 0.01 |
| `overlay_mask_replace` | 1920x1080 | 0.188 | 2.35 | 2.82 | 2.07 | 0.00 | 0.01 |
| `overlay_mask_replace` | 3840x2160 | 0.215 | 2.28 | 2.37 | 2.10 | 0.93 | 0.26 |
| `overlay_mask_source_over` | 1280x800 | 0.335 | 4.23 | 2.85 | 2.08 | 0.00 | 0.01 |
| `overlay_mask_source_over` | 1920x1080 | 0.323 | 4.15 | 2.89 | 2.09 | 0.00 | 0.01 |
| `overlay_mask_source_over` | 3840x2160 | 0.342 | 4.08 | 2.70 | 2.11 | 1.33 | 0.00 |

### features

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `brief` | 1280x800 | 1.524 | 22.61 | 3.33 | - | - | 4.68 |
| `brief` | 1920x1080 | 1.597 | 22.92 | 3.22 | - | - | 5.52 |
| `brief` | 3840x2160 | 1.711 | 23.04 | 3.03 | - | - | 6.08 |
| `corner_subpix` | 1280x800 | 1.677 | 28.49 | 3.75 | - | - | 0.96 |
| `corner_subpix` | 1920x1080 | 0.754 | 13.23 | 3.80 | - | - | 0.48 |
| `corner_subpix` | 3840x2160 | 0.179 | 2.99 | 3.72 | - | - | 0.12 |
| `fast` | 1280x800 | 0.382 | 4.81 | 2.77 | 1.45 | 0.00 | 14.00 |
| `fast` | 1920x1080 | 0.545 | 4.33 | 1.78 | 4.49 | 0.00 | 20.07 |
| `fast` | 3840x2160 | 0.399 | 3.98 | 2.27 | 5.47 | 0.02 | 21.47 |
| `feature_pyramid` | 1280x800 | 3.533 | 48.62 | 3.08 | 37.57 | 1.13 | 4.38 |
| `feature_pyramid` | 1920x1080 | 5.689 | 45.57 | 1.81 | 64.36 | 6.57 | 5.61 |
| `feature_pyramid` | 3840x2160 | 6.204 | 42.76 | 2.21 | 69.29 | 15.06 | 4.62 |
| `good_features` | 1280x800 | 3.117 | 49.41 | 3.57 | 161 | 0.00 | 10.03 |
| `good_features` | 1920x1080 | 3.106 | 48.55 | 3.51 | 173 | 0.00 | 8.77 |
| `good_features` | 3840x2160 | 3.078 | 47.72 | 3.47 | 182 | 0.92 | 6.30 |
| `match` | 1280x800 | 0.867 | 11.63 | 3.15 | - | - | 3.14 |
| `match` | 1920x1080 | 0.405 | 5.74 | 3.24 | - | - | 1.73 |
| `match` | 3840x2160 | 0.038 | 1.44 | 8.64 | - | - | 0.42 |
| `orb` | 1280x800 | 4.918 | 57.89 | 2.61 | 26.37 | 0.00 | 187 |
| `orb` | 1920x1080 | 4.480 | 46.11 | 2.28 | 24.12 | 1.65 | 170 |
| `orb` | 3840x2160 | 4.115 | 34.92 | 1.89 | 39.14 | 8.44 | 161 |

### filter

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `apply_lut` | 1280x800 | 0.117 | 2.72 | 5.14 | 0.51 | 0.00 | 0.00 |
| `apply_lut` | 1920x1080 | 0.116 | 2.72 | 5.16 | 0.50 | 0.00 | 0.00 |
| `apply_lut` | 3840x2160 | 0.122 | 2.72 | 4.98 | 0.50 | 0.00 | 0.00 |
| `blur_box` | 1280x800 | 0.153 | 3.00 | 4.38 | 1.03 | 0.00 | 0.78 |
| `blur_box` | 1920x1080 | 0.140 | 2.75 | 4.37 | 1.05 | 0.00 | 0.52 |
| `blur_box` | 3840x2160 | 0.131 | 2.50 | 4.23 | 1.88 | 0.03 | 0.26 |
| `blur_gaussian` | 1280x800 | 0.111 | 1.99 | 4.01 | 1.04 | 0.00 | 0.00 |
| `blur_gaussian` | 1920x1080 | 0.079 | 1.78 | 5.03 | 1.07 | 0.00 | 0.00 |
| `blur_gaussian` | 3840x2160 | 0.094 | 1.58 | 3.62 | 1.93 | 0.12 | 0.52 |
| `blur_median` | 1280x800 | 0.085 | 1.54 | 4.03 | 1.02 | 0.00 | 0.00 |
| `blur_median` | 1920x1080 | 0.081 | 1.50 | 4.17 | 1.04 | 0.00 | 0.00 |
| `blur_median` | 3840x2160 | 0.074 | 1.49 | 4.19 | 1.03 | 0.13 | 0.26 |
| `blur_median_radius2` | 1280x800 | 0.297 | 4.83 | 3.60 | 1.37 | 0.00 | 0.00 |
| `blur_median_radius2` | 1920x1080 | 0.291 | 4.67 | 3.52 | 2.65 | 0.00 | 0.27 |
| `blur_median_radius2` | 3840x2160 | 0.337 | 4.51 | 2.97 | 6.57 | 0.20 | 0.25 |
| `build_pyramid` | 1280x800 | 0.048 | 0.81 | 3.74 | 1.35 | 0.00 | 0.01 |
| `build_pyramid` | 1920x1080 | 0.042 | 0.72 | 3.73 | 1.34 | 0.00 | 0.01 |
| `build_pyramid` | 3840x2160 | 0.036 | 0.57 | 3.18 | 1.35 | 0.04 | 0.00 |
| `canny` | 1280x800 | 3.972 | 43.74 | 2.49 | 14.54 | 0.00 | 13.56 |
| `canny` | 1920x1080 | 4.028 | 43.22 | 2.48 | 17.42 | 0.00 | 13.93 |
| `canny` | 3840x2160 | 2.015 | 42.70 | 4.76 | 17.65 | 1.22 | 13.17 |
| `clahe` | 1280x800 | 3.650 | 66.87 | 4.07 | 0.57 | 0.00 | 33.25 |
| `clahe` | 1920x1080 | 3.779 | 66.86 | 3.93 | 0.58 | 0.00 | 14.80 |
| `clahe` | 3840x2160 | 3.763 | 66.86 | 3.95 | 0.60 | 0.10 | 32.05 |
| `clahe_64bin` | 1280x800 | 1.716 | 35.75 | 4.62 | 0.54 | 0.00 | 3.54 |
| `clahe_64bin` | 1920x1080 | 1.680 | 35.76 | 4.78 | 0.54 | 0.00 | 3.59 |
| `clahe_64bin` | 3840x2160 | 1.716 | 35.76 | 4.70 | 0.55 | 0.09 | 3.61 |
| `compute_gradient` | 1280x800 | 5.643 | 126 | 4.98 | 1.60 | 0.00 | 17.29 |
| `compute_gradient` | 1920x1080 | 5.588 | 125 | 5.02 | 1.63 | 0.00 | 16.80 |
| `compute_gradient` | 3840x2160 | 5.476 | 125 | 5.17 | 1.54 | 2.01 | 16.24 |
| `contrast_stretch` | 1280x800 | 0.116 | 2.72 | 5.18 | 0.50 | 0.00 | 0.00 |
| `contrast_stretch` | 1920x1080 | 0.114 | 2.72 | 5.25 | 0.50 | 0.00 | 0.00 |
| `contrast_stretch` | 3840x2160 | 0.116 | 2.72 | 5.13 | 0.50 | 0.01 | 0.00 |
| `convolve_luma` | 1280x800 | 0.210 | 3.59 | 3.75 | 1.02 | 0.00 | 0.78 |
| `convolve_luma` | 1920x1080 | 0.189 | 3.35 | 4.15 | 1.02 | 0.00 | 0.53 |
| `convolve_luma` | 3840x2160 | 0.155 | 3.11 | 4.44 | 1.03 | 0.15 | 0.26 |
| `convolve_luma_f32` | 1280x800 | 0.205 | 3.60 | 3.89 | 1.02 | 0.00 | 0.78 |
| `convolve_luma_f32` | 1920x1080 | 0.165 | 3.36 | 4.50 | 1.02 | 0.00 | 0.52 |
| `convolve_luma_f32` | 3840x2160 | 0.155 | 3.12 | 4.36 | 1.03 | 0.11 | 0.26 |
| `denoise_speckles` | 1280x800 | 0.133 | 2.41 | 4.00 | 1.04 | 0.00 | 0.02 |
| `denoise_speckles` | 1920x1080 | 0.112 | 2.02 | 3.96 | 1.04 | 0.00 | 0.03 |
| `denoise_speckles` | 3840x2160 | 0.091 | 1.62 | 3.80 | 1.06 | 0.13 | 0.04 |
| `difference_of_gaussians` | 1280x800 | 0.287 | 5.50 | 4.30 | 1.74 | 0.00 | 0.00 |
| `difference_of_gaussians` | 1920x1080 | 0.292 | 4.92 | 3.76 | 6.71 | 0.00 | 1.05 |
| `difference_of_gaussians` | 3840x2160 | 0.264 | 4.33 | 3.60 | 12.05 | 0.16 | 0.78 |
| `edge_luma` | 1280x800 | 0.258 | 3.13 | 2.76 | 1.12 | 0.00 | 0.63 |
| `edge_luma` | 1920x1080 | 0.124 | 2.67 | 4.92 | 1.02 | 0.00 | 0.85 |
| `edge_luma` | 3840x2160 | 0.109 | 2.22 | 4.53 | 1.04 | 0.11 | 0.45 |
| `equalize_histogram` | 1280x800 | 0.354 | 5.16 | 3.23 | 0.70 | 0.00 | 0.79 |
| `equalize_histogram` | 1920x1080 | 0.339 | 5.13 | 3.35 | 0.69 | 0.00 | 0.52 |
| `equalize_histogram` | 3840x2160 | 0.311 | 5.11 | 3.28 | 0.67 | 0.07 | 0.26 |
| `filter_bilateral` | 1280x800 | 1.552 | 19.18 | 2.70 | 1.05 | 0.00 | 0.01 |
| `filter_bilateral` | 1920x1080 | 1.483 | 18.14 | 2.67 | 1.06 | 0.00 | 0.02 |
| `filter_bilateral` | 3840x2160 | 1.431 | 17.10 | 2.61 | 1.07 | 0.50 | 0.01 |
| `filter_fast_guided` | 1280x800 | 3.101 | 55.05 | 3.92 | 4.56 | 0.00 | 2.94 |
| `filter_fast_guided` | 1920x1080 | 4.680 | 54.92 | 2.67 | 10.33 | 0.00 | 1.99 |
| `filter_fast_guided` | 3840x2160 | 3.200 | 54.79 | 3.81 | 12.94 | 1.74 | 0.99 |
| `filter_local` | 1280x800 | 0.120 | 2.02 | 3.68 | 1.08 | 0.00 | 0.01 |
| `filter_local` | 1920x1080 | 0.100 | 1.83 | 4.14 | 1.08 | 0.00 | 0.01 |
| `filter_local` | 3840x2160 | 0.091 | 1.67 | 4.06 | 1.07 | 0.00 | 0.26 |
| `filter_local_range_radius2` | 1280x800 | 0.164 | 2.97 | 4.02 | 1.23 | 0.00 | 0.01 |
| `filter_local_range_radius2` | 1920x1080 | 0.144 | 2.66 | 4.11 | 2.20 | 0.00 | 0.79 |
| `filter_local_range_radius2` | 3840x2160 | 0.137 | 2.36 | 3.81 | 4.47 | 0.09 | 0.53 |
| `gamma_correction` | 1280x800 | 0.114 | 2.72 | 5.27 | 0.51 | 0.00 | 0.00 |
| `gamma_correction` | 1920x1080 | 0.117 | 2.72 | 5.16 | 0.50 | 0.00 | 0.00 |
| `gamma_correction` | 3840x2160 | 0.123 | 2.72 | 4.98 | 0.50 | 0.00 | 0.00 |
| `high_boost_sharpen` | 1280x800 | 0.237 | 4.84 | 4.50 | 0.52 | 0.00 | 1.55 |
| `high_boost_sharpen` | 1920x1080 | 0.197 | 4.29 | 4.82 | 0.52 | 0.00 | 1.05 |
| `high_boost_sharpen` | 3840x2160 | 0.172 | 3.75 | 4.72 | 0.54 | 0.06 | 0.69 |
| `integral_mean_stddev_normalize` | 1280x800 | 2.218 | 41.04 | 4.10 | 12.37 | 0.00 | 0.91 |
| `integral_mean_stddev_normalize` | 1920x1080 | 2.213 | 39.94 | 4.01 | 12.94 | 0.20 | 1.07 |
| `integral_mean_stddev_normalize` | 3840x2160 | 2.506 | 38.85 | 3.42 | 15.00 | 8.08 | 0.56 |
| `laplacian_of_gaussian` | 1280x800 | 0.261 | 5.56 | 4.79 | 1.06 | 0.00 | 0.79 |
| `laplacian_of_gaussian` | 1920x1080 | 0.221 | 4.91 | 4.86 | 1.13 | 0.00 | 0.52 |
| `laplacian_of_gaussian` | 3840x2160 | 0.364 | 4.26 | 2.61 | 4.37 | 0.52 | 0.52 |
| `log_intensity_correction` | 1280x800 | 0.120 | 2.72 | 5.03 | 0.50 | 0.00 | 0.00 |
| `log_intensity_correction` | 1920x1080 | 0.114 | 2.72 | 5.28 | 0.50 | 0.00 | 0.00 |
| `log_intensity_correction` | 3840x2160 | 0.122 | 2.72 | 5.01 | 0.50 | 0.00 | 0.00 |
| `min_max_normalize` | 1280x800 | 0.002 | 0.02 | 2.72 | 0.02 | 0.00 | 0.00 |
| `min_max_normalize` | 1920x1080 | -0.000 | 0.01 | 19051 | 0.01 | 0.00 | 0.00 |
| `min_max_normalize` | 3840x2160 | -0.005 | 0.00 | 19055 | 0.00 | 0.00 | 0.00 |
| `non_max_suppression` | 1280x800 | 0.405 | 4.00 | 2.32 | 0.62 | 0.00 | 2.33 |
| `non_max_suppression` | 1920x1080 | 0.329 | 3.30 | 2.35 | 0.64 | 0.00 | 1.58 |
| `non_max_suppression` | 3840x2160 | 0.256 | 2.54 | 2.28 | 0.75 | 0.21 | 0.80 |
| `prewitt_edges` | 1280x800 | 0.158 | 2.88 | 4.05 | 1.02 | 0.00 | 0.02 |
| `prewitt_edges` | 1920x1080 | 0.140 | 2.60 | 4.15 | 1.02 | 0.00 | 0.55 |
| `prewitt_edges` | 3840x2160 | 0.211 | 2.33 | 2.52 | 1.26 | 0.07 | 0.28 |
| `row_ring_mean_stddev_normalize` | 1280x800 | 1.582 | 22.99 | 3.22 | 3.42 | 0.00 | 3.15 |
| `row_ring_mean_stddev_normalize` | 1920x1080 | 1.499 | 21.96 | 3.24 | 8.71 | 0.00 | 2.09 |
| `row_ring_mean_stddev_normalize` | 3840x2160 | 2.358 | 20.93 | 2.12 | 21.37 | 0.30 | 1.05 |
| `scharr_edges` | 1280x800 | 0.208 | 3.68 | 3.95 | 1.02 | 0.00 | 0.82 |
| `scharr_edges` | 1920x1080 | 0.176 | 3.39 | 4.21 | 1.02 | 0.00 | 0.55 |
| `scharr_edges` | 3840x2160 | 0.156 | 3.10 | 4.24 | 1.03 | 0.16 | 0.27 |
| `sobel_edges` | 1280x800 | 0.259 | 2.92 | 2.59 | 1.06 | 0.00 | 0.84 |
| `sobel_edges` | 1920x1080 | 0.218 | 2.65 | 2.73 | 1.07 | 0.00 | 0.55 |
| `sobel_edges` | 3840x2160 | 0.133 | 2.39 | 3.92 | 1.03 | 0.00 | 0.27 |
| `tile_mean_gain_map_correction` | 1280x800 | 0.360 | 4.24 | 2.75 | 0.51 | 0.00 | 1.04 |
| `tile_mean_gain_map_correction` | 1920x1080 | 0.361 | 4.29 | 2.80 | 0.50 | 0.00 | 1.06 |
| `tile_mean_gain_map_correction` | 3840x2160 | 0.383 | 4.66 | 2.79 | 0.56 | 0.08 | 1.25 |
| `tile_mean_stddev_fixed_point_normalize` | 1280x800 | 0.459 | 9.51 | 4.56 | 0.77 | 0.00 | 1.02 |
| `tile_mean_stddev_fixed_point_normalize` | 1920x1080 | 0.456 | 9.47 | 4.58 | 0.80 | 0.00 | 1.02 |
| `tile_mean_stddev_fixed_point_normalize` | 3840x2160 | 0.811 | 9.43 | 2.59 | 0.96 | 0.19 | 1.28 |
| `tile_mean_stddev_normalize` | 1280x800 | 0.808 | 17.11 | 4.69 | 0.72 | 0.00 | 1.03 |
| `tile_mean_stddev_normalize` | 1920x1080 | 0.808 | 17.07 | 4.69 | 0.76 | 0.00 | 1.49 |
| `tile_mean_stddev_normalize` | 3840x2160 | 0.895 | 17.03 | 4.19 | 0.78 | 0.27 | 1.25 |
| `tile_percentile_contrast_stretch` | 1280x800 | 0.727 | 13.75 | 4.24 | 0.65 | 0.00 | 2.01 |
| `tile_percentile_contrast_stretch` | 1920x1080 | 0.715 | 13.72 | 4.27 | 0.69 | 0.00 | 2.11 |
| `tile_percentile_contrast_stretch` | 3840x2160 | 0.688 | 13.68 | 4.38 | 0.72 | 0.07 | 2.25 |
| `unsharp_mask` | 1280x800 | 0.262 | 5.14 | 4.33 | 0.52 | 0.00 | 2.55 |
| `unsharp_mask` | 1920x1080 | 0.224 | 4.57 | 4.51 | 0.52 | 0.00 | 1.86 |
| `unsharp_mask` | 3840x2160 | 0.188 | 4.02 | 4.66 | 0.54 | 0.00 | 0.68 |

### geometry

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `crop` | 1280x800 | 0.021 | 0.10 | 1.07 | 1.00 | 0.00 | 0.00 |
| `crop` | 1920x1080 | 0.019 | 0.10 | 1.11 | 1.00 | 0.00 | 0.00 |
| `flip` | 1280x800 | 0.027 | 0.18 | 1.52 | 1.00 | 0.00 | 0.00 |
| `flip` | 1920x1080 | 0.026 | 0.17 | 1.46 | 1.00 | 0.00 | 0.00 |
| `remap` | 1280x800 | 1.390 | 15.21 | 2.48 | 5.02 | 0.00 | 0.79 |
| `remap` | 1920x1080 | 0.696 | 15.17 | 4.77 | 5.01 | 0.30 | 0.52 |
| `remap_cubic` | 1280x800 | 170 | 1263 | 1.75 | 8.60 | 5.30 | 5.19 |
| `remap_cubic` | 1920x1080 | 170 | 1259 | 1.75 | 8.54 | 4.85 | 5.23 |
| `remap_general_nearest` | 1280x800 | 0.960 | 9.41 | 2.25 | 5.84 | 0.00 | 0.84 |
| `remap_general_nearest` | 1920x1080 | 0.920 | 9.32 | 2.29 | 6.15 | 0.04 | 0.57 |
| `remap_lanczos3` | 1280x800 | 349 | 2535 | 1.69 | 12.47 | 5.35 | 15.50 |
| `remap_lanczos3` | 1920x1080 | 232 | 2517 | 2.44 | 9.80 | 5.16 | 8.41 |
| `remap_linear` | 1280x800 | 3.029 | 32.09 | 2.39 | 5.82 | 0.84 | 0.79 |
| `remap_linear` | 1920x1080 | 2.974 | 31.60 | 2.38 | 5.78 | 2.64 | 0.54 |
| `remap_prepared_compact_fixed_point_linear` | 1280x800 | 2.909 | 34.09 | 2.64 | 3.60 | 0.00 | 0.79 |
| `remap_prepared_compact_fixed_point_linear` | 1920x1080 | 1.495 | 33.60 | 4.97 | 3.05 | 0.09 | 0.51 |
| `remap_prepared_fixed_point_linear` | 1280x800 | 2.800 | 32.09 | 2.59 | 5.84 | 0.01 | 0.80 |
| `remap_prepared_fixed_point_linear` | 1920x1080 | 2.738 | 31.60 | 2.58 | 5.79 | 0.81 | 0.53 |
| `remap_prepared_translation_nearest` | 1280x800 | 1.106 | 5.31 | 1.08 | 1.04 | 0.00 | 0.79 |
| `remap_prepared_translation_nearest` | 1920x1080 | 1.108 | 5.24 | 1.05 | 1.04 | 0.00 | 0.53 |
| `resize_area` | 1280x800 | 0.025 | 0.45 | 4.03 | 0.63 | 0.00 | 0.00 |
| `resize_area` | 1920x1080 | 0.023 | 0.41 | 3.98 | 0.63 | 0.00 | 0.00 |
| `resize_area` | 3840x2160 | 0.028 | 0.37 | 2.90 | 0.63 | 0.00 | 0.00 |
| `resize_cubic` | 1280x800 | 2.906 | 57.88 | 4.49 | 0.95 | 0.00 | 0.40 |
| `resize_cubic` | 1920x1080 | 4.738 | 57.76 | 2.84 | 4.50 | 0.00 | 0.28 |
| `resize_cubic` | 3840x2160 | 5.069 | 57.63 | 2.70 | 4.49 | 0.60 | 0.14 |
| `resize_lanczos3` | 1280x800 | 5.263 | 110 | 4.75 | 2.64 | 0.00 | 0.35 |
| `resize_lanczos3` | 1920x1080 | 5.417 | 110 | 4.58 | 6.07 | 0.00 | 0.27 |
| `resize_lanczos3` | 3840x2160 | 8.656 | 110 | 2.95 | 7.82 | 0.31 | 3.15 |
| `resize_linear` | 1280x800 | 0.038 | 0.45 | 2.65 | 0.63 | 0.00 | 0.00 |
| `resize_linear` | 1920x1080 | 0.034 | 0.41 | 2.69 | 0.63 | 0.00 | 0.00 |
| `resize_linear` | 3840x2160 | 0.011 | 0.37 | 7.17 | 0.63 | 0.00 | 0.00 |
| `resize_nearest` | 1280x800 | 0.015 | 0.18 | 2.58 | 0.47 | 0.00 | 0.00 |
| `resize_nearest` | 1920x1080 | 0.012 | 0.16 | 2.88 | 0.45 | 0.00 | 0.00 |
| `resize_nearest` | 3840x2160 | 0.009 | 0.14 | 3.36 | 0.41 | 0.00 | 0.00 |
| `rotate` | 1280x800 | 0.036 | 0.32 | 2.03 | 1.01 | 0.00 | 0.00 |
| `rotate` | 1920x1080 | 0.035 | 0.32 | 2.04 | 1.00 | 0.00 | 0.00 |
| `warp_affine_cubic` | 1280x800 | 168 | 1263 | 1.74 | 4.38 | 0.92 | 7.75 |
| `warp_affine_cubic` | 1920x1080 | 97.605 | 1259 | 2.88 | 1.92 | 0.75 | 1.23 |
| `warp_affine_identity_copy` | 1280x800 | 0.037 | 0.20 | 1.23 | 1.02 | 0.00 | 0.00 |
| `warp_affine_identity_copy` | 1920x1080 | 0.026 | 0.16 | 1.40 | 1.02 | 0.00 | 0.00 |
| `warp_affine_lanczos3` | 1280x800 | 234 | 2535 | 2.41 | 3.61 | 1.46 | 13.05 |
| `warp_affine_lanczos3` | 1920x1080 | 228 | 2517 | 2.46 | 4.03 | 0.93 | 8.22 |
| `warp_affine_linear` | 1280x800 | 0.235 | 3.14 | 3.06 | 1.03 | 0.00 | 0.01 |
| `warp_affine_linear` | 1920x1080 | 0.189 | 2.63 | 3.13 | 1.03 | 0.00 | 0.01 |
| `warp_affine_translation_nearest` | 1280x800 | 1.111 | 5.31 | 1.08 | 1.04 | 0.00 | 0.79 |
| `warp_affine_translation_nearest` | 1920x1080 | 1.097 | 5.24 | 1.06 | 1.04 | 0.08 | 0.53 |
| `warp_perspective_cubic` | 1280x800 | 165 | 1258 | 1.75 | 5.22 | 0.92 | 8.97 |
| `warp_perspective_cubic` | 1920x1080 | 165 | 1258 | 1.75 | 5.52 | 1.19 | 8.86 |
| `warp_perspective_lanczos3` | 1280x800 | 347 | 2494 | 1.65 | 16.93 | 1.01 | 309 |
| `warp_perspective_lanczos3` | 1920x1080 | 201 | 2493 | 2.92 | 7.60 | 0.28 | 464 |
| `warp_perspective_linear` | 1280x800 | 3.505 | 59.16 | 3.75 | 1.16 | 0.00 | 4.75 |
| `warp_perspective_linear` | 1920x1080 | 3.376 | 59.12 | 3.82 | 1.34 | 0.00 | 4.69 |

### mask

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `apply_luma_arithmetic` | 1280x800 | 0.031 | 0.32 | 2.35 | 1.00 | 0.00 | 0.00 |
| `apply_luma_arithmetic` | 1920x1080 | 0.027 | 0.32 | 2.70 | 1.00 | 0.00 | 0.00 |
| `apply_luma_arithmetic` | 3840x2160 | 0.051 | 0.31 | 1.32 | 1.02 | 0.18 | 0.00 |
| `apply_sparse` | 1280x800 | 0.031 | 0.73 | 5.37 | 1.01 | 0.00 | 0.00 |
| `apply_sparse` | 1920x1080 | 0.027 | 0.67 | 5.54 | 1.01 | 0.00 | 0.00 |
| `apply_sparse` | 3840x2160 | 0.033 | 0.62 | 3.88 | 1.00 | 0.15 | 0.26 |
| `clear_border` | 1280x800 | 0.003 | 0.17 | 7.05 | 0.04 | 0.00 | 0.00 |
| `clear_border` | 1920x1080 | 0.008 | 0.12 | 3.32 | 0.02 | 0.00 | 0.00 |
| `clear_border` | 3840x2160 | 0.003 | 0.06 | 5.06 | 0.01 | 0.00 | 0.00 |
| `combine` | 1280x800 | 0.035 | 0.23 | 1.50 | 1.00 | 0.00 | 0.00 |
| `combine` | 1920x1080 | 0.027 | 0.22 | 1.92 | 1.00 | 0.00 | 0.00 |
| `combine` | 3840x2160 | 0.046 | 0.22 | 0.99 | 1.01 | 0.15 | 0.00 |
| `component_stats_block2x2_run_length` | 1280x800 | 0.114 | 2.26 | 4.46 | 0.60 | 0.00 | 1.73 |
| `component_stats_block2x2_run_length` | 1920x1080 | 0.091 | 2.13 | 5.03 | 0.59 | 0.00 | 1.41 |
| `component_stats_block2x2_run_length` | 3840x2160 | 0.094 | 2.00 | 4.70 | 0.59 | 0.00 | 0.75 |
| `component_stats_quad_like_candidates` | 1280x800 | 0.067 | 1.30 | 4.35 | 0.50 | 0.00 | 1.70 |
| `component_stats_quad_like_candidates` | 1920x1080 | 0.057 | 1.21 | 4.68 | 0.50 | 0.00 | 1.17 |
| `component_stats_quad_like_candidates` | 3840x2160 | 0.047 | 1.11 | 5.17 | 0.50 | 0.00 | 0.58 |
| `component_stats_run_length` | 1280x800 | 0.067 | 1.30 | 4.29 | 0.51 | 0.00 | 1.70 |
| `component_stats_run_length` | 1920x1080 | 0.053 | 1.21 | 5.05 | 0.50 | 0.00 | 1.15 |
| `component_stats_run_length` | 3840x2160 | 0.049 | 1.11 | 4.96 | 0.50 | 0.00 | 0.58 |
| `component_stats_run_length_release_workspace` | 1280x800 | 0.066 | 1.30 | 4.36 | 0.51 | 0.00 | 1.58 |
| `component_stats_run_length_release_workspace` | 1920x1080 | 0.057 | 1.21 | 4.64 | 0.50 | 0.00 | 1.22 |
| `component_stats_run_length_release_workspace` | 3840x2160 | 0.050 | 1.11 | 4.92 | 0.50 | 0.00 | 0.57 |
| `connected_components` | 1280x800 | 0.071 | 1.30 | 4.41 | 0.51 | 0.00 | 1.56 |
| `connected_components` | 1920x1080 | 0.063 | 1.21 | 4.59 | 0.50 | 0.00 | 1.17 |
| `connected_components` | 3840x2160 | 0.105 | 1.11 | 2.35 | 0.51 | 0.00 | 0.58 |
| `copy` | 1280x800 | 0.017 | 0.10 | 1.29 | 1.01 | 0.00 | 0.00 |
| `copy` | 1920x1080 | 0.011 | 0.10 | 1.70 | 1.01 | 0.00 | 0.00 |
| `copy` | 3840x2160 | 0.016 | 0.09 | 1.28 | 1.01 | 0.00 | 0.00 |
| `distance_transform` | 1280x800 | 1.545 | 29.27 | 4.18 | 1.99 | 0.00 | 1.75 |
| `distance_transform` | 1920x1080 | 1.508 | 29.23 | 4.29 | 2.00 | 0.00 | 1.04 |
| `distance_transform` | 3840x2160 | 1.490 | 29.19 | 4.30 | 2.00 | 0.54 | 0.95 |
| `distance_transform_chessboard` | 1280x800 | 1.609 | 30.03 | 4.13 | 1.99 | 0.00 | 2.09 |
| `distance_transform_chessboard` | 1920x1080 | 1.472 | 29.90 | 4.49 | 2.00 | 0.00 | 1.15 |
| `distance_transform_chessboard` | 3840x2160 | 1.510 | 29.78 | 4.29 | 2.00 | 0.74 | 1.36 |
| `distance_transform_cityblock` | 1280x800 | 1.540 | 29.27 | 4.20 | 1.99 | 0.00 | 2.02 |
| `distance_transform_cityblock` | 1920x1080 | 1.545 | 29.23 | 4.17 | 2.00 | 0.00 | 1.09 |
| `distance_transform_cityblock` | 3840x2160 | 1.084 | 29.19 | 5.74 | 1.82 | 0.00 | 1.04 |
| `distance_transform_l2` | 1280x800 | 8.474 | 191 | 5.06 | 67.53 | 0.00 | 96.52 |
| `distance_transform_l2` | 1920x1080 | 15.836 | 190 | 2.76 | 69.39 | 0.00 | 102 |
| `distance_transform_l2` | 3840x2160 | 9.256 | 190 | 4.96 | 66.85 | 1.97 | 92.08 |
| `distance_transform_signed_l2_bias128` | 1280x800 | 14.309 | 368 | 5.35 | 143 | 0.00 | 116 |
| `distance_transform_signed_l2_bias128` | 1920x1080 | 16.885 | 367 | 5.25 | 148 | 0.65 | 111 |
| `distance_transform_signed_l2_bias128` | 3840x2160 | 17.463 | 367 | 5.13 | 157 | 7.01 | 113 |
| `downscale` | 1280x800 | 0.022 | 0.37 | 3.69 | 0.63 | 0.00 | 0.00 |
| `downscale` | 1920x1080 | 0.020 | 0.34 | 3.75 | 0.63 | 0.00 | 0.00 |
| `downscale` | 3840x2160 | 0.017 | 0.30 | 4.06 | 0.63 | 0.00 | 0.00 |
| `fill` | 1280x800 | 0.016 | 0.20 | 2.84 | 0.50 | 0.00 | 0.00 |
| `fill` | 1920x1080 | 0.013 | 0.16 | 2.64 | 0.50 | 0.00 | 0.00 |
| `fill` | 3840x2160 | 0.015 | 0.12 | 1.66 | 0.50 | 0.01 | 0.00 |
| `fill_holes` | 1280x800 | 0.068 | 1.28 | 4.23 | 1.64 | 0.00 | 0.02 |
| `fill_holes` | 1920x1080 | 0.053 | 1.14 | 4.72 | 1.54 | 0.00 | 0.53 |
| `fill_holes` | 3840x2160 | 0.046 | 0.97 | 4.66 | 1.53 | 0.00 | 0.27 |
| `filter_majority` | 1280x800 | 0.333 | 4.62 | 3.14 | 0.70 | 0.00 | 0.79 |
| `filter_majority` | 1920x1080 | 0.306 | 4.49 | 3.31 | 0.65 | 0.00 | 0.57 |
| `filter_majority` | 3840x2160 | 0.176 | 4.37 | 5.39 | 0.57 | 0.02 | 0.26 |
| `flood_fill_luma_tolerance` | 1280x800 | 0.047 | 0.80 | 3.78 | 0.57 | 0.00 | 0.15 |
| `flood_fill_luma_tolerance` | 1920x1080 | 0.029 | 0.56 | 3.83 | 0.54 | 0.00 | 0.09 |
| `flood_fill_luma_tolerance` | 3840x2160 | 0.024 | 0.31 | 2.77 | 0.52 | 0.00 | 0.00 |
| `flood_fill_seeded` | 1280x800 | 0.401 | 8.91 | 4.94 | 1.63 | 0.00 | 5.91 |
| `flood_fill_seeded` | 1920x1080 | 0.385 | 8.88 | 5.17 | 2.06 | 0.00 | 4.61 |
| `flood_fill_seeded` | 3840x2160 | 0.403 | 8.85 | 4.85 | 2.64 | 0.33 | 2.56 |
| `gate_by_gradient` | 1280x800 | 0.021 | 0.21 | 2.21 | 0.50 | 0.00 | 0.00 |
| `gate_by_gradient` | 1920x1080 | 0.015 | 0.17 | 2.43 | 0.50 | 0.00 | 0.00 |
| `gate_by_gradient` | 3840x2160 | 0.016 | 0.13 | 1.58 | 0.50 | 0.01 | 0.00 |
| `hit_or_miss` | 1280x800 | 0.110 | 3.12 | 6.01 | 1.02 | 0.00 | 0.02 |
| `hit_or_miss` | 1920x1080 | 0.098 | 2.82 | 6.53 | 1.02 | 0.00 | 0.01 |
| `hit_or_miss` | 3840x2160 | 0.091 | 2.52 | 6.20 | 1.07 | 0.14 | 0.27 |
| `invert` | 1280x800 | 0.013 | 0.09 | 1.48 | 0.50 | 0.00 | 0.00 |
| `invert` | 1920x1080 | 0.012 | 0.09 | 1.66 | 0.50 | 0.00 | 0.00 |
| `invert` | 3840x2160 | 0.015 | 0.09 | 1.33 | 0.50 | 0.00 | 0.00 |
| `morphology` | 1280x800 | 0.155 | 1.65 | 2.51 | 1.18 | 0.00 | 0.01 |
| `morphology` | 1920x1080 | 0.143 | 1.54 | 2.58 | 1.71 | 0.00 | 0.01 |
| `morphology` | 3840x2160 | 0.134 | 1.42 | 2.29 | 3.81 | 0.18 | 0.00 |
| `morphology_dilate_rect_radius2` | 1280x800 | 0.105 | 1.02 | 2.34 | 1.09 | 0.00 | 0.01 |
| `morphology_dilate_rect_radius2` | 1920x1080 | 0.058 | 0.95 | 3.89 | 1.13 | 0.00 | 0.01 |
| `morphology_dilate_rect_radius2` | 3840x2160 | 0.084 | 0.88 | 2.19 | 2.10 | 0.13 | 0.00 |
| `morphology_erode_rect_radius2` | 1280x800 | 0.092 | 1.01 | 2.46 | 1.07 | 0.00 | 0.00 |
| `morphology_erode_rect_radius2` | 1920x1080 | 0.090 | 0.95 | 2.46 | 1.21 | 0.00 | 0.00 |
| `morphology_erode_rect_radius2` | 3840x2160 | 0.085 | 0.88 | 2.18 | 2.14 | 0.09 | 0.00 |
| `prepare_watershed` | 1280x800 | 4.242 | 82.39 | 4.34 | 66.07 | 0.00 | 44.58 |
| `prepare_watershed` | 1920x1080 | 7.441 | 82.17 | 2.50 | 66.91 | 0.61 | 37.22 |
| `prepare_watershed` | 3840x2160 | 2.651 | 81.94 | 6.43 | 65.10 | 1.16 | 11.41 |
| `prune_sparse` | 1280x800 | 0.361 | 5.10 | 3.19 | 0.62 | 0.00 | 0.79 |
| `prune_sparse` | 1920x1080 | 0.365 | 4.98 | 3.21 | 0.76 | 0.00 | 0.59 |
| `prune_sparse` | 3840x2160 | 0.374 | 4.87 | 2.99 | 1.53 | 0.31 | 0.25 |
| `reconstruct_morphology` | 1280x800 | 0.041 | 0.37 | 2.13 | 2.02 | 0.00 | 0.01 |
| `reconstruct_morphology` | 1920x1080 | 0.029 | 0.32 | 2.53 | 2.02 | 0.00 | 0.00 |
| `reconstruct_morphology` | 3840x2160 | 0.066 | 0.27 | 0.99 | 2.02 | 0.23 | 0.01 |
| `remove_small_holes` | 1280x800 | 0.448 | 10.14 | 5.01 | 0.62 | 0.00 | 0.81 |
| `remove_small_holes` | 1920x1080 | 0.442 | 10.10 | 5.06 | 0.59 | 0.00 | 0.53 |
| `remove_small_holes` | 3840x2160 | 0.431 | 10.05 | 5.12 | 0.57 | 0.00 | 0.30 |
| `remove_small_noise` | 1280x800 | 0.134 | 2.51 | 4.60 | 0.64 | 0.00 | 1.77 |
| `remove_small_noise` | 1920x1080 | 0.140 | 2.36 | 3.90 | 0.63 | 0.00 | 1.38 |
| `remove_small_noise` | 3840x2160 | 0.108 | 2.21 | 4.55 | 0.62 | 0.03 | 0.85 |
| `skeletonize` | 1280x800 | 12.457 | 287 | 5.23 | 48.56 | 0.00 | 187 |
| `skeletonize` | 1920x1080 | 24.611 | 285 | 2.70 | 57.99 | 3.71 | 199 |
| `skeletonize` | 3840x2160 | 13.141 | 285 | 5.23 | 44.42 | 23.79 | 183 |
| `skeletonize_zhang_suen` | 1280x800 | 1.894 | 41.32 | 5.08 | 2.63 | 0.00 | 6.43 |
| `skeletonize_zhang_suen` | 1920x1080 | 3.465 | 41.10 | 2.77 | 2.82 | 0.44 | 6.60 |
| `skeletonize_zhang_suen` | 3840x2160 | 1.647 | 40.89 | 5.52 | 2.61 | 0.41 | 5.27 |
| `threshold` | 1280x800 | 0.020 | 0.12 | 1.11 | 1.01 | 0.00 | 0.00 |
| `threshold` | 1920x1080 | 0.017 | 0.12 | 1.53 | 1.01 | 0.00 | 0.00 |
| `threshold` | 3840x2160 | 0.021 | 0.12 | 1.23 | 1.01 | 0.02 | 0.00 |
| `threshold_adaptive_gaussian` | 1280x800 | 1.470 | 15.76 | 2.52 | 4.62 | 0.00 | 1.61 |
| `threshold_adaptive_gaussian` | 1920x1080 | 1.274 | 14.93 | 2.73 | 8.74 | 0.00 | 1.12 |
| `threshold_adaptive_gaussian` | 3840x2160 | 1.250 | 14.09 | 2.73 | 9.90 | 0.53 | 0.54 |
| `threshold_adaptive_mean` | 1280x800 | 0.198 | 3.12 | 3.56 | 1.31 | 0.00 | 0.03 |
| `threshold_adaptive_mean` | 1920x1080 | 0.294 | 2.63 | 2.15 | 1.89 | 0.00 | 0.54 |
| `threshold_adaptive_mean` | 3840x2160 | 0.256 | 2.11 | 1.96 | 2.39 | 0.13 | 0.27 |
| `threshold_adaptive_mean_radius8` | 1280x800 | 1.699 | 21.19 | 2.93 | 2.09 | 0.00 | 1.61 |
| `threshold_adaptive_mean_radius8` | 1920x1080 | 0.707 | 20.70 | 6.62 | 2.02 | 0.00 | 1.07 |
| `threshold_adaptive_mean_radius8` | 3840x2160 | 1.562 | 20.21 | 3.00 | 2.52 | 0.16 | 0.54 |
| `threshold_bradley_roth` | 1280x800 | 1.651 | 20.83 | 2.99 | 2.06 | 0.00 | 1.60 |
| `threshold_bradley_roth` | 1920x1080 | 1.530 | 20.42 | 3.18 | 2.09 | 0.00 | 1.06 |
| `threshold_bradley_roth` | 3840x2160 | 0.756 | 20.01 | 5.87 | 2.22 | 0.32 | 0.53 |
| `threshold_hysteresis` | 1280x800 | 4.563 | 91.51 | 4.50 | 6.63 | 0.00 | 36.90 |
| `threshold_hysteresis` | 1920x1080 | 4.494 | 91.25 | 4.55 | 6.57 | 0.00 | 30.29 |
| `threshold_hysteresis` | 3840x2160 | 4.493 | 90.45 | 4.53 | 6.59 | 0.51 | 28.27 |
| `threshold_integral_niblack` | 1280x800 | 1.892 | 38.75 | 4.50 | 18.80 | 0.00 | 0.79 |
| `threshold_integral_niblack` | 1920x1080 | 1.864 | 37.83 | 4.53 | 19.39 | 0.00 | 1.04 |
| `threshold_integral_niblack` | 3840x2160 | 2.247 | 36.92 | 3.64 | 22.13 | 13.20 | 0.53 |
| `threshold_integral_sauvola` | 1280x800 | 2.015 | 39.43 | 4.37 | 18.92 | 0.00 | 0.81 |
| `threshold_integral_sauvola` | 1920x1080 | 1.949 | 38.49 | 4.38 | 19.45 | 0.00 | 1.04 |
| `threshold_integral_sauvola` | 3840x2160 | 2.328 | 37.56 | 3.53 | 22.22 | 12.50 | 0.53 |
| `threshold_mean_sauvola_cascade` | 1280x800 | 1.440 | 23.76 | 3.66 | 3.16 | 0.00 | 3.30 |
| `threshold_mean_sauvola_cascade` | 1920x1080 | 1.402 | 22.89 | 3.62 | 8.80 | 0.00 | 2.20 |
| `threshold_mean_sauvola_cascade` | 3840x2160 | 1.374 | 22.02 | 3.56 | 20.61 | 0.00 | 1.10 |
| `threshold_niblack` | 1280x800 | 1.230 | 20.51 | 3.71 | 2.92 | 0.00 | 3.15 |
| `threshold_niblack` | 1920x1080 | 1.196 | 19.75 | 3.67 | 8.53 | 0.00 | 2.09 |
| `threshold_niblack` | 3840x2160 | 1.189 | 19.00 | 3.56 | 20.69 | 0.38 | 1.04 |
| `threshold_otsu` | 1280x800 | 0.423 | 2.70 | 1.47 | 1.54 | 0.00 | 0.01 |
| `threshold_otsu` | 1920x1080 | 0.395 | 2.62 | 1.58 | 1.54 | 0.00 | 0.02 |
| `threshold_otsu` | 3840x2160 | 0.415 | 2.55 | 1.43 | 1.57 | 0.22 | 0.01 |
| `threshold_sauvola` | 1280x800 | 1.329 | 21.19 | 3.54 | 3.18 | 0.00 | 3.14 |
| `threshold_sauvola` | 1920x1080 | 1.285 | 20.42 | 3.53 | 8.69 | 0.00 | 2.09 |
| `threshold_sauvola` | 3840x2160 | 1.241 | 19.65 | 3.51 | 20.86 | 0.45 | 1.04 |
| `threshold_triangle` | 1280x800 | 0.254 | 2.60 | 2.27 | 1.03 | 0.00 | 0.01 |
| `threshold_triangle` | 1920x1080 | 0.254 | 2.62 | 2.30 | 1.53 | 0.00 | 0.01 |
| `threshold_triangle` | 3840x2160 | 0.259 | 2.48 | 2.12 | 1.02 | 0.05 | 0.00 |

### motion

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `absolute_difference` | 1280x800 | 0.031 | 0.26 | 1.85 | 1.00 | 0.00 | 0.00 |
| `absolute_difference` | 1920x1080 | 0.020 | 0.25 | 2.74 | 1.00 | 0.00 | 0.00 |
| `absolute_difference` | 3840x2160 | 0.057 | 0.25 | 0.97 | 1.00 | 0.25 | 0.00 |
| `dense_block_matching` | 1280x800 | 0.000 | 0.00 | 4.14 | 0.00 | 0.00 | 0.00 |
| `dense_block_matching` | 1920x1080 | -0.000 | 0.00 | 5109 | 0.00 | 0.00 | 0.00 |
| `dense_block_matching` | 3840x2160 | -0.002 | 0.00 | 5110 | 0.00 | 0.00 | 0.00 |
| `difference` | 1280x800 | 0.029 | 0.35 | 2.74 | 1.00 | 0.00 | 0.00 |
| `difference` | 1920x1080 | 0.027 | 0.35 | 2.93 | 1.00 | 0.00 | 0.00 |
| `difference` | 3840x2160 | 0.042 | 0.34 | 1.83 | 1.00 | 0.12 | 0.00 |
| `extract_regions` | 1280x800 | 0.259 | 2.40 | 2.09 | 0.76 | 0.00 | 1.02 |
| `extract_regions` | 1920x1080 | 0.244 | 2.35 | 2.18 | 0.74 | 0.00 | 0.83 |
| `extract_regions` | 3840x2160 | 0.261 | 2.43 | 2.09 | 0.75 | 0.00 | 0.66 |
| `heat_map_fade` | 1280x800 | 0.020 | 0.24 | 2.62 | 0.50 | 0.00 | 0.00 |
| `heat_map_fade` | 1920x1080 | 0.016 | 0.24 | 3.28 | 0.50 | 0.00 | 0.00 |
| `heat_map_fade` | 3840x2160 | 0.020 | 0.23 | 2.71 | 0.50 | 0.00 | 0.00 |
| `highlight_motion` | 1280x800 | 0.080 | 1.16 | 3.22 | 1.34 | 0.00 | 0.00 |
| `highlight_motion` | 1920x1080 | 0.078 | 1.16 | 3.31 | 1.34 | 0.00 | 0.00 |
| `highlight_motion` | 3840x2160 | 0.176 | 1.16 | 1.45 | 1.34 | 0.79 | 0.00 |
| `lucas_kanade_driver` | 1280x800 | 3.921 | 86.59 | 4.92 | - | - | 23.27 |
| `lucas_kanade_driver` | 1920x1080 | 1.937 | 41.40 | 4.77 | - | - | 12.37 |
| `lucas_kanade_driver` | 3840x2160 | 0.908 | 11.99 | 2.90 | - | - | 3.34 |
| `running_average_background` | 1280x800 | 0.216 | 2.77 | 2.92 | 3.07 | 0.00 | 0.01 |
| `running_average_background` | 1920x1080 | 0.209 | 2.67 | 2.86 | 3.09 | 0.00 | 0.01 |
| `running_average_background` | 3840x2160 | 0.307 | 2.57 | 1.87 | 3.16 | 2.30 | 0.26 |
| `running_variance_background` | 1280x800 | 0.416 | 5.02 | 2.73 | 5.29 | 0.00 | 0.01 |
| `running_variance_background` | 1920x1080 | 0.411 | 4.91 | 2.73 | 5.31 | 0.06 | 0.01 |
| `running_variance_background` | 3840x2160 | 0.616 | 4.80 | 1.75 | 5.28 | 4.49 | 0.26 |
| `scene_change` | 1280x800 | 0.049 | 0.58 | 2.64 | 1.01 | 0.00 | 0.00 |
| `scene_change` | 1920x1080 | 0.039 | 0.48 | 2.79 | 1.01 | 0.00 | 0.00 |
| `scene_change` | 3840x2160 | 0.029 | 0.39 | 2.76 | 1.01 | 0.08 | 0.00 |
| `sparse_lucas_kanade` | 1280x800 | 0.000 | 0.01 | 18.37 | 0.00 | 0.00 | 0.00 |
| `sparse_lucas_kanade` | 1920x1080 | -0.001 | 0.00 | 5217 | 0.00 | 0.00 | 0.00 |
| `sparse_lucas_kanade` | 3840x2160 | -0.001 | 0.00 | 5217 | 0.00 | 0.00 | 0.00 |
| `threshold_difference` | 1280x800 | 0.248 | 3.27 | 3.00 | 1.18 | 0.00 | 0.01 |
| `threshold_difference` | 1920x1080 | 0.222 | 3.13 | 3.16 | 1.33 | 0.00 | 0.52 |
| `threshold_difference` | 3840x2160 | 0.237 | 2.99 | 2.80 | 1.83 | 0.37 | 0.39 |
| `trail_motion` | 1280x800 | 0.046 | 0.72 | 3.50 | 0.67 | 0.00 | 0.00 |
| `trail_motion` | 1920x1080 | 0.039 | 0.72 | 4.13 | 0.67 | 0.00 | 0.00 |
| `trail_motion` | 3840x2160 | 0.044 | 0.72 | 3.62 | 0.69 | 0.02 | 0.00 |

### sampling

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `extract_patch` | 1280x800 | 0.001 | 0.01 | 2.24 | 0.00 | 0.00 | 0.00 |
| `extract_patch` | 1920x1080 | 0.000 | 0.00 | 2.17 | 0.00 | 0.00 | 0.00 |
| `extract_patch` | 3840x2160 | -0.002 | 0.00 | 5656 | 0.00 | 0.00 | 0.00 |
| `sample_cell_grid_direct` | 1280x800 | 0.081 | 1.62 | 4.44 | 0.51 | 0.00 | 0.06 |
| `sample_cell_grid_direct` | 1920x1080 | 0.068 | 1.37 | 4.52 | 0.51 | 0.00 | 0.04 |
| `sample_cell_grid_direct` | 3840x2160 | 0.049 | 1.03 | 4.71 | 0.51 | 0.00 | 0.01 |
| `sample_grid` | 1280x800 | 0.003 | 0.06 | 3.63 | 0.06 | 0.00 | 0.00 |
| `sample_grid` | 1920x1080 | 0.002 | 0.03 | 3.20 | 0.04 | 0.00 | 0.00 |
| `sample_grid` | 3840x2160 | -0.000 | 0.01 | 5.99 | 0.01 | 0.00 | 0.00 |
| `sample_grid_direct` | 1280x800 | 0.004 | 0.07 | 4.01 | 0.05 | 0.00 | 0.00 |
| `sample_grid_direct` | 1920x1080 | 0.002 | 0.04 | 3.79 | 0.03 | 0.00 | 0.00 |
| `sample_grid_direct` | 3840x2160 | 0.001 | 0.01 | 3.29 | 0.01 | 0.00 | 0.00 |
| `sample_homography_grid_direct` | 1280x800 | 0.033 | 0.25 | 1.68 | 0.07 | 0.00 | 0.01 |
| `sample_homography_grid_direct` | 1920x1080 | 0.016 | 0.12 | 1.68 | 0.05 | 0.00 | 0.00 |
| `sample_homography_grid_direct` | 3840x2160 | 0.004 | 0.03 | 1.79 | 0.01 | 0.00 | 0.00 |
| `sample_remap` | 1280x800 | 0.711 | 15.28 | 4.78 | 5.06 | 0.00 | 0.79 |
| `sample_remap` | 1920x1080 | 0.773 | 15.22 | 4.36 | 5.07 | 1.10 | 0.52 |
| `sample_remap` | 3840x2160 | 0.840 | 15.15 | 3.98 | 5.19 | 5.31 | 0.30 |
| `sample_remap_linear` | 1280x800 | 2.482 | 50.70 | 4.60 | 5.17 | 0.06 | 1.57 |
| `sample_remap_linear` | 1920x1080 | 2.493 | 50.33 | 4.58 | 5.26 | 1.54 | 1.04 |
| `sample_remap_linear` | 3840x2160 | 2.497 | 49.96 | 4.53 | 6.50 | 4.55 | 0.76 |

### temporal

| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `fuse_observations` | 1280x800 | 0.000 | 0.00 | 3.88 | 0.00 | 0.00 | 0.00 |
| `fuse_observations` | 1920x1080 | 0.000 | 0.00 | 3.80 | 0.00 | 0.00 | 0.00 |
| `fuse_observations` | 3840x2160 | 0.000 | 0.00 | 4.16 | 0.00 | 0.00 | 0.00 |
| `predict` | 1280x800 | 0.000 | 0.00 | 6.69 | 0.00 | 0.00 | 0.00 |
| `predict` | 1920x1080 | 0.000 | 0.00 | 5.01 | 0.00 | 0.00 | 0.00 |
| `predict` | 3840x2160 | 0.000 | 0.00 | 5.23 | 0.00 | 0.00 | 0.00 |
| `smooth_detections` | 1280x800 | 0.000 | 0.00 | 5.01 | 0.00 | 0.00 | 0.00 |
| `smooth_detections` | 1920x1080 | 0.000 | 0.00 | 3.81 | 0.00 | 0.00 | 0.00 |
| `smooth_detections` | 3840x2160 | 0.000 | 0.00 | 4.05 | 0.00 | 0.00 | 0.00 |
| `smooth_observations` | 1280x800 | 0.000 | 0.00 | 4.26 | 0.00 | 0.00 | 0.00 |
| `smooth_observations` | 1920x1080 | 0.000 | 0.00 | 5.08 | 0.00 | 0.00 | 0.00 |
| `smooth_observations` | 3840x2160 | 0.000 | 0.00 | 3.89 | 0.00 | 0.00 | 0.00 |
| `smooth_pose_observations` | 1280x800 | 0.000 | 0.00 | 2.64 | 0.00 | 0.00 | 0.00 |
| `smooth_pose_observations` | 1920x1080 | 0.000 | 0.00 | 4.98 | 0.00 | 0.00 | 0.00 |
| `smooth_pose_observations` | 3840x2160 | 0.000 | 0.00 | 2.85 | 0.00 | 0.00 | 0.00 |
| `stabilize_tracks` | 1280x800 | 0.000 | 0.00 | 2.40 | 0.00 | 0.00 | 0.00 |
| `stabilize_tracks` | 1920x1080 | 0.000 | 0.00 | 4.78 | 0.00 | 0.00 | 0.00 |
| `stabilize_tracks` | 3840x2160 | 0.000 | 0.00 | 2.75 | 0.00 | 0.00 | 0.00 |

<!-- end of generated tables -->

## Ranked work-reduction targets

Ranked by the instructions a fix can remove per call, from the 1280x800
counts above (aarch64 Cortex-A76 qemu unless stated). Expected savings are
instruction counts against a measured reference in the same tables, not
times. Fixes keep the output byte-identical: conformance tests, the
detector per-frame gate where a detector path is touched, and an op-metrics
head-to-head over every op that keeps only the winners.

### Landed

| change | ops | instructions per call |
|---|---|---|
| Hot `ok_or(EidosError::..)` sites build the error only on failure (78 sites, `LumaRows::row` out of line) | 103 ops down, 118 unchanged | cubic warps and remap -23%, `aruco_decode` -21%, Lanczos3 -14%, tile normalizers -6 to -14%, `blur_box` -8% |
| Row slices sliced once, no index checks: `IntegralRows::push_row`, bounded skeleton erosion, run boundary points, scanline neighbour runs | integral thresholds, normalize, skeletonize, contour boundaries | niblack/sauvola -29%, `integral_mean_stddev_normalize` -28%, `link_runs_external_boundaries` -20%, `skeletonize` -19%, `connected_component_boundaries` -16% |
| L2 distance column envelope unchecked by a proven invariant | `distance_transform_l2`, `distance_transform_signed_l2_bias128` | -25% each |

Landed by other lanes on the same findings: one-channel cubic and Lanczos3
warps and remaps sum their taps on the vector layer (431a46e3:
`remap_cubic` 607.6M -> 137.6M aarch64 instructions); gradient orientation
from a 2 KB bucket table on every backend (5b33a110: `compute_gradient`
113.7M -> 21.3M).

Lost head to head, and not landed: `LumaRows::row` inlined into the decode
grid (`aruco_decode` -17% against -21% out of line, and four other ops
rose); the lazy error at `run_serial_rows`, `run_serial_rows_with_state` and
`box_window_rows` (register pressure raised `alpha_unpremultiply` and
`sauvola_cascade`). One accepted riser: `filter_fast_guided` +0.06%, a spill
in code the error change does not touch.

### Open, biggest first

1. **Lanczos3 warps and remap: per-pixel f64 weights.** Before the
   vector-layer taps, 169.5 ipx on NEON against 110.6 scalar and 18.0 on
   RVV. The taps now sum in lanes but the weights stay per pixel (f64
   sines); a per-row or per-phase weight table, as the separable resize
   uses, takes the sines out of the pixel loop.
2. **L2 distance transforms, the column pass.** After the envelope fix ~92
   (`distance_transform_l2`) and ~179 (signed) ipx, against 4.2 to 5.0 for
   L1 and chessboard. The column pass walks the frame `stride` apart: L1D
   misses 66x (L2) and 143x (signed) the floor. Running the envelope over a
   transposed tile of columns makes the reads sequential; the signed form
   also runs the transform twice (inside and outside).
3. **Luv conversions.** `luv_to_rgb` 263 ipx NEON, 209 x86; `rgb_to_luv` 421
   scalar: a scalar cube root and power per pixel. The other colour spaces
   run at 6 to 12 ipx; a vector cube root (polynomial plus one Newton step,
   checked bit-exact against the scalar one) would bring Luv near them.
4. **Skeletonize: 222 ipx, LL 52x the floor, 9 allocations (2 MB) per
   call.** The bounded erosion still tests nine bytes per pixel with early
   exits; the full-width route's vector erode, OR-ed into the destination
   with a separate survivor scan for the bounds, removes the per-pixel
   branch chain. The per-call planes belong in the op's scratch.
5. **Hysteresis threshold: 91 ipx on every backend (vector/scalar 1.01).**
   No backend speeds it up; the strong/weak classification is a byte
   compare per pixel that vectorises like the other thresholds (~5 ipx),
   leaving the connectivity walk.
6. **RVV gaps (RVV ipx / NEON ipx).** `draw_heat_map` 76x, `blur_median_radius2`
   39x, `canny` 34x, the mask overlays ~20x, `ycbcr`, `xyz` and `hsv`
   conversions ~18x: no RVV kernel, the portable loop runs. Each has a NEON
   route to port; the expected count is the NEON one scaled by vector width
   (VLEN 128: the same lanes).
7. **Per-call allocations.** `feature_pyramid` 31 per call (15 MB),
   `suzuki_abe_ccomp_border_following` 153 (1.4 MB), `convexity_defects` 256,
   `convex_hull` and `extract_quads` 192, `skeletonize` and
   `distance_transform_signed_l2_bias128` 8 to 9 (2 MB each). Every op at the
   summary metrics level also allocates 48 B per call: `CvMetricsState::reset`
   drops its events vector instead of clearing it (the fix keeps the
   capacity; it is in eidos-core, so it needs the full CI replica).
8. **Remaining bounds-check-heavy ops** (compare and branch to a panic
    block, share of instructions): `draw_heat_map` 28%, `joint_histogram` 25%,
    `non_max_suppression` 24%, `suzuki_abe_ccomp_border_following` 19%,
    `apply_mask` 19%, `prepare_watershed` 17%, `threshold_adaptive_mean_radius8`
    14%, `brief` 13%, `threshold_hysteresis` 13%. The share is an upper bound:
    a restructured loop removes the compare and branch, not the load. The
    detector's border walk stays checked.
