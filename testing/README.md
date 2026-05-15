# Testing

Keep testing surfaces explicit and documented.

## Default Surface

- `./scripts/check-file-sizes.sh`
- `cargo fmt --check`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`

## Extended Surface

Add Docker, perf, soak, or hardware-specific suites only when they cover real behavior that the default surface cannot.

## Additional Coverage

- File-size linting is warning-only, supports `FILE_SIZE_EXCLUDE_DIRS=path1:path2`, and tracks any current exceptions through `testing/ci/file-size-baseline.txt`

## Metrics Helpers

- `testing/compare_opencv_eidos.py` joins OpenCV quick-compare metrics with one or more Eidos support-matrix metrics directories.
- `testing/summarize_metrics.py` summarizes an Eidos metrics directory, optionally including an OpenCV join, and reports the slowest rows, scratch-heavy rows, fixture summaries, and operation-level OpenCV ratios.
- `cargo run -p eidos-benches --release --bin support_matrix -- --format-set common-video --metrics-dir metrics/current-common-video` runs only the common video-path formats: `R8`, `GREY`, `NV12`, `YUYV`, `RGBA`, and `BGRA`.
- `cargo run -p eidos-benches --release --bin support_matrix -- --format-set native-best --metrics-dir metrics/current-native-best` runs native paths on the common best-case formats so algorithm gaps can be separated from packed-format tax.
- `support_matrix` also accepts `--formats R8,GREY,NV12`, `--path-kind native,derived-luma`, `--operations ...`, and `--crates ...` for focused reruns.
- `support_matrix --cache-mode warm` adds one unrecorded row warmup before each measured support-matrix row; `--cache-mode cold` evicts a fixed `64 MiB` buffer before each measured row. The cold mode is a repeatable row-level cold-start probe, not a per-iteration cold-cache guarantee.
- `cargo run -p eidos-benches --release --bin operation_chains -- --chain mask-contour-draw --width 1920 --height 1080 --iterations 100 --fixture camera_frame --out metrics/current/operation_chains.md` runs an in-process video-style adaptive-threshold -> Suzuki-Abe contour -> contour-draw chain with reusable frame buffers and per-stage timing.
- `python testing/compare_metrics_runs.py --old metrics/baseline --new metrics/candidate --out metrics/noise-guard.md` compares matching rows and flags time or scratch regressions large enough to rerun before keeping or rejecting an optimization.
- `python testing/measure_command_memory.py --repeat 3 -- cargo run -p eidos-benches --release --bin operation_chains -- --chain mask-contour-draw --width 1920 --height 1080 --iterations 100 --fixture camera_frame` records wall time and process max RSS for long representative chain loops.
- `python testing/compare_visual_sanity.py --out metrics/current/visual-sanity-x86.md` runs the deterministic visual sanity fixture generator once through scalar code and once with `--features x86`, then compares per-output checksums for threshold+contour, warp, draw overlay, Bayer demosaic, HSV round-trip, and Lab round-trip.
- Support-matrix metrics include `Tag` and `Scratch Class` columns, plus an index-level `Scratch Warnings` section for streaming-tagged rows above `100 KiB`.
