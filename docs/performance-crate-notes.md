# Performance Crate Notes

This file is the shared status table for crate-level performance decisions. Fill each row from the current metrics run before and after a focused optimization pass. Keep/reject decisions must cite before/after time and scratch deltas, not benchmark-specific input shortcuts.

Reference run in the active task list:

- Eidos: `metrics/current-x86-rerun-after-gaussian-bayer-2026-05-13`
- OpenCV join: `metrics/opencv-eidos-x86-rerun-after-gaussian-bayer-2026-05-13.md`
- Resolution: `1920x1080`
- Fixtures: `gradient`, `random`, `sparse`, `dense`, `equal_rows`, `flat`, `camera_frame`

| Crate | Baseline To Watch | OpenCV Ratio Status | Scratch Status | Chosen Next Action | Keep/Reject Rule |
| --- | --- | --- | --- | --- | --- |
| `eidos-frame` | Shared row helpers, luma readers, byte math rows | Not usually compared directly | Target `0 B` for row helpers | Keep tightening parity and padded/odd-stride coverage | Keep only if all consumers can reuse without per-row allocation or hidden format conversion |
| `eidos-color` | Packed transforms, HSV/HSL/Lab, channel add/drop/swap | Watch any packed/common-video op above `1.5x` | Tables allowed only with documented size budget | Split conversion plans by layout and mode; remove closure-heavy pixel transforms | Keep if ratios improve on random and camera fixtures without regressing flat/gradient |
| `eidos-mask` | Threshold, adaptive thresholds, topology, distance/state ops | Threshold and adaptive should stay near OpenCV; topology needs explicit named-algorithm comparisons | Streaming `0 B`; state ops below `100 KiB` unless algorithmic | Move more ops onto byte rows, compact visited/label/candidate state, add operation counters | Keep only if named algorithm output remains exact and scratch drops or stays justified |
| `eidos-motion` | Scene change, absdiff, thresholded diff, highlight, background model | Packed luma-derived ops are main ratio risk | Streaming `0 B`; model ops record model footprint | Add fused packed diff/SAD kernels and byte IO accounting per source | Keep if current/previous/model byte metrics match expected frame traffic |
| `eidos-filter` | Gaussian family, median, bilateral, edge stencils | Watch any stencil family above `1.5x` | Prefer row-ring only; document full-frame scratch | Consolidate row rings and fuse exact combine passes | Keep if output matches separate-pass scalar oracle and scratch does not grow |
| `eidos-geometry` | Warp, remap, resize, interpolation rows | Compare optimized OpenCV on same fixtures and maps | Map scratch should be plan-owned/reusable | Build remap/warp/resize sampling plans with fixed-point/common affine modes | Keep if source-read/output-write bytes and border semantics are explicit |
| `eidos-draw` | Overlay, blend, contour drawing, fill primitives | Compare overlay/blend rows to OpenCV drawing where semantics match | Target `0 B` except span buffers | Emit spans, reuse frame fill/blend/mask rows, split blend modes at setup | Keep if primitive output is unchanged and row writers avoid per-pixel mode checks |
| `eidos-contour` | Suzuki-Abe external/CCOMP, connected components bridge | Compare same fixtures/masks against OpenCV contour retrieval modes | Labels/visited/points must be compact and reusable | Reduce label width, add occupancy scans, reuse contour point buffers | Keep if hierarchy/contour output matches OpenCV semantics for the chosen retrieval mode |
| `eidos-detectors` | Aruco preprocess, contour candidate filter, warp/sample/decode | Break down by upstream operation before comparing whole detector | Plan-owned scratch only | Route preprocessing through mask/filter/geometry kernels and add stage metrics | Keep if stage timings show the detector is not duplicating upstream work |
| `eidos-aruco` | Bit-grid sampling and decode | Compare after geometry sampling is settled | Zero scratch for decode; reusable grid storage for sampling | Share sampling kernels; defer Hamming vector work until decode is hot | Keep if marker ID fixtures and rejected candidates stay exact |
| `eidos-temporal` | Blend, decay, accumulator, history/model ops | Compare after byte/float row kernels are shared | Persistent model memory must be reported | Reuse byte/float row kernels and record model footprint | Keep if model bytes are stable and no per-frame model reallocations occur |
| `eidos-io` | Decode output format, zero-copy wrapping, conversion materialization | Not directly OpenCV-op comparable | Preserve external buffers and stride metadata | Prefer native downstream formats and record conversion materialization | Keep if downstream ops can borrow rows without forced conversion |
| `eidos-scratch` | Bitset, labels, row-runs, queues, generation marks | Not OpenCV comparable | Must report live and retained capacity per named region | Keep shrinking frame-scale state and exposing compact alternatives | Keep if named scratch reduces retained capacity or improves reuse without hidden clears |

## Decision Log Template

| Date | Crate | Operation/Area | Before | After | Scratch Delta | Decision | Reason |
| --- | --- | --- | ---: | ---: | ---: | --- | --- |
| TBD | TBD | TBD | TBD | TBD | TBD | keep/reject | TBD |
