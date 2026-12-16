# Benchmark bundle schema (version 1)

`scripts/benchmark-bundle.py` merges multi-pass Myra matrix runs (host and
aarch64 board) with the backend coverage ledger into one data set for reports:

    scripts/benchmark-bundle.py --run HOST_RUN --run BOARD_RUN --output-dir BUNDLE

It writes `bench-bundle.json` and three CSV views of it: `bench-rows.csv`,
`bench-coverage.csv` and `bench-platforms.csv`. Fields are only ever added
within a version. Renaming, removing or changing the meaning of a field bumps
`schema_version`, here and in the script together.

## Producing the runs

- Host: `scripts/bench-myra-opencv5-matrix.py --fresh-opencv-intent ... --sizes ...
  [--parallel-threads N] [--heap]`. Passing `--sizes` or `--parallel-threads`
  selects the multi-pass mode. Without them the orchestrator behaves exactly as
  before (one size, one thread) and writes no `platform.json`.
- aarch64 board: `scripts/bench-myra-opencv5-aarch64.py --inputs-from HOST_RUN/inputs ...`
  reuses the host's derived inputs, so both platforms measure byte-identical
  pixels.

Each size is derived once from the canonical Myra RGB. The derivation is a
centered crop to the target aspect ratio followed by a triangle resample
(`crates/benches/src/support/myra_sizes.rs`), and luma is taken from the
derived RGB. The canonical size passes through unchanged and matches the
single-size run's `canonical_rgb.ppm` and `canonical_luma.pgm` byte for byte.

## `bench-bundle.json`

| Key | Type | Meaning |
|---|---|---|
| `schema` | string | Always `eidos-benchmark-bundle`. |
| `schema_version` | int | `1`. |
| `row_fields` | string[] | Field order of `rows` (the columns of `bench-rows.csv`). |
| `platforms` | object[] | One per run; see *Platforms*. |
| `rows` | object[] | One per (platform, thread mode, size, cell); see *Rows*. |
| `summaries` | object[] | Per (platform, thread_mode, size_label, scope) win counts and the `opencv_over_eidos_geomean`. `scope` is `all_api_work` or `exact_semantic`. |
| `processes` | object[] | Every runner process: `platform, thread_mode, threads, size_label, canonical_size, side (eidos/opencv), pass_kind (timing/heap), scope (all or a category retry), returncode, max_rss_kb, wall_s, reason`. |
| `coverage` | object[] | Ledger rows for the operations in `rows`; see *Coverage*. |
| `coverage_source` | string | Ledger path used. |

## Rows

A row's identity is `(platform, thread_mode, size_label, category, operation,
input_format, output_format)`. The last four fields are the matrix cell and
stay the same across sizes, platforms and thread modes.

| Field | Meaning |
|---|---|
| `platform` | `x86_64-host` or `aarch64`. |
| `thread_mode` | `single` is the main comparison: OpenCV at `setNumThreads(1)`, Eidos built without rayon. `parallel` is OpenCV's default pthreads pool at `threads` threads against Eidos with `rayon` at `RAYON_NUM_THREADS=threads`. |
| `threads` | Thread count of the pass. |
| `size_label`, `input_width`, `input_height`, `input_pixels` | Input size (`WxH`). `canonical_size` is `true` for the native Myra size. |
| `status` | `measured`, or `skipped` when the cell could not run in this pass. `skip_reason` then holds `timing: <side>: <reason>`, for example `killed by signal 9 (SIGKILL: likely out of memory)`. Skipped rows have empty measurement fields. |
| `reference_kind`, `semantic_status`, `equivalence_status`, `output_checksum_match` | As in the single-size `cell_summary.csv`. Only `equivalence_status == exact_checksum` is output parity. The `*_differ` statuses are declared semantic differences, where speed compares API work rather than identical results. |
| `eidos_implementation` | Runner label, such as `eidos-scalar`, `eidos-rayon`, `eidos-neon` or `eidos-neon+rayon`. |
| `eidos_median_ns`, `opencv_median_ns` | Median ns per call over the samples. |
| `eidos_ns_per_pixel`, `opencv_ns_per_pixel` | The median divided by `input_pixels`. |
| `opencv_over_eidos_speedup` | `opencv_median_ns / eidos_median_ns`. Above 1 means Eidos is faster. |
| `winner` | `eidos`, `opencv` or `tie`. |
| `eidos_backend` | Backend that wrote the majority of the output pixels in one untimed probe call after the samples (`eidos_frame::backend_tally`): `scalar`, `scalar-specialized`, `x86-sse2`/`ssse3`/`sse4.1`/`avx2`, `neon` or `portable-simd`. `unreported` means the operation notes no backend. This is observed, never inferred from features. |
| `eidos_path` | Eidos route path(s) of the cell in the coverage ledger (`native`, `converted`, `derived-luma`, ...), joined by `|`. It is empty when the ledger has no row for the exact cell. |
| `support_crate`, `support_operation` | Support-catalog identity used to join the ledger. |
| `heap_status` | `measured`, `not_requested`, or `skipped: <reason>`. |
| `eidos_heap_*`, `opencv_heap_*` | From the separate untimed heap pass (LD_PRELOAD `tools/heap_counter`, one call). `allocs` and `alloc_bytes` are per call. `peak_extra_bytes` is the peak live heap above the live heap before the call. `retained_bytes` is live after minus live before. `setup_bytes` is the live-heap growth from construction and warmup (destinations, scratch). |
| `coverage_portable_simd`, `coverage_x86`, `coverage_neon`, `coverage_rayon` | Worst ledger status of the cell on that axis, in the order `missing` < `untelemetered` < `covered` < `inapplicable`. `not_in_ledger` means the ledger has no row. |
| `coverage_match` | `cell` when the ledger has the exact (operation, input, output) cell, `operation` when only other formats of the operation exist (axis statuses are then taken over all formats), or `none`. |

## Platforms

Each object carries `platform`, `cpu_model`, `kernel`, `machine`, `cxx`,
`rustc`, `eidos_commit`, `eidos_dirty`, `styx_revision` and `date_utc`, plus
`opencv_build_info` (the full `cv::getBuildInformation()` of the measured
OpenCV) and `opencv_reference_provenance` (how the install was built). It also
records the measurement settings (`samples`, `warmup`, `min_sample_ms`,
`max_batch`, `smoke`, `heap`, `filters`, `cpu_affinity`, `thread_modes`,
`sizes`), the build commands (`build_rust`, `compile_cpp`) and `run_dir`. aarch64 board
runs add `board` (governor, memory, glibc), `eidos_timing_build`
(`aarch64-unknown-linux-musl`) and `eidos_heap_build`
(`aarch64-unknown-linux-gnu`).

## Coverage

`bench-coverage.csv` holds the ledger rows (`docs/backend-coverage.csv`) of
every support operation that appears in `rows`: `support_crate,
support_operation, input_format, output_format, path, axis, status, reason`.

## Known asymmetries

- **Heap on the Cortex-A76.** The Eidos timing runner there is static musl, which an
  LD_PRELOAD shim cannot interpose. Heap numbers come from the same features
  built for aarch64 glibc. Allocation counts reflect Eidos code; byte figures
  use glibc's `malloc_usable_size`.
- **OpenCV links differently per platform.** On x86_64 OpenCV is shared
  libraries with IPP and AVX2 dispatch. On aarch64 it is static, with NEON and
  the stock aarch64 HALs, and has no IPP.
- **CPU affinity.** The host pins passes with `taskset` (`cpu_affinity`); the
  Cortex-A76 has no `taskset`, so its runs are unpinned.

## `aruco_video_staged --summary-json`

`aruco_video_staged --summary-json PATH` (`-` for standard output, where it
is the last line after the text report) writes one JSON object per run, so a
CI controller can collect a tag-detection timing without parsing the text
report. It is a separate schema from the bundle above
(`schema` = `eidos-aruco-video-staged-summary`, `schema_version` = `1`; fields
are only added within a version). The numbers are the report's own samples and
percentile rule; the flag changes nothing about how the run is measured.

| Key | Meaning |
|---|---|
| `eidos_rev` | Git revision given to the build in `EIDOS_GIT_REV` (the bin has no build script), else `"unknown"`. `version` is the crate version. |
| `profile` | `release` or `debug`. |
| `target` | `arch` and `os` the bin was compiled for (`std::env::consts`). |
| `backends` | Booleans as compiled: `neon`, `simd`, `rvv`, `x86`, `rayon`, and `scalar` (none of the first four: the portable build). On aarch64 the compiler still auto-vectorises a `scalar` build; it lacks only Eidos's own kernels. |
| `cpu_model` | `model name` from `/proc/cpuinfo`, else `uarch`, `Model`, `Hardware`, else `arm implementer I part P`; `null` if unreadable. |
| `cpufreq` | `{start_khz, end_khz}` from cpu0's `scaling_cur_freq` at the start and end of the run; `null` when not readable (not Linux, or no cpufreq). Pin the clock for a measurement; this records what it was. |
| `input` | `name` (file name only), `width`, `height`, `stride`, `frames` (timed per run), `runs`, `start`. |
| `dictionary` | For example `AprilTag36h11`. |
| `mode` | `level`, `cache` (`Cold`/`Hot`), `route`, `corners`, `predecode`, `weak_refine`, `stage_repeat`, `track`, `full_every` (list), `reference`. |
| `wall_s`, `detections` | Wall time of the timed loop and total detections of the full-search pipeline (all runs). |
| `timing_ms` | Per stage, in ms per frame: `{n, p50, p90, p99, max, mean}`. Stages: `pyramid`, `mask`, `quads`, `decode`, `validate`, `refine`, `pipeline` (mask to refine, the full-search pipeline), `pipeline+pyramid`, and the `*_min` stages with `--stage-repeat`. |
| `track` | With `--track`, one object per `--full-every N`: `full_every`, `frames`, `tracked_frames`, `full_frames`, `detections` (`matched`, `extra`) and `timing_ms` with `all`, `tracked`, `research` and `full` (same six fields; `null` when no frame of that kind). `all` is the tracked mode's per-frame cost, `full` its full-search frames. |
