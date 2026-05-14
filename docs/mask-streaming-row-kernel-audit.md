# Mask Streaming Row Kernel Audit

This audit closes the streaming-mask ownership pass. "Streaming" here means the
operation consumes source rows and writes at most one destination row without
frame-scale scratch. Local-window, topology, distance, and iterative state ops
remain tracked separately in `docs/mask-operation-classes.md`.

| Operation | Shared row owner | Scratch | Notes |
| --- | --- | --- | --- |
| Fixed threshold | `eidos-frame::threshold_luma_*_row` | `0 B` | Full-frame and ROI paths use the same native, YUYV, and packed-luma row kernels. |
| Otsu threshold | `eidos-frame::build_luma_histogram_rows`, then fixed threshold rows | Persistent 1 KiB histogram in op state | The reduction pass is intentionally histogram-owned, not a byte-row write kernel. The write pass is shared fixed threshold. |
| Triangle threshold | `eidos-frame::build_luma_histogram_rows`, then fixed threshold rows | Persistent 1 KiB histogram in op state | Same ownership as Otsu; level selection remains scalar and deterministic. |
| Invert mask | `eidos-frame::invert_mask_row` | `0 B` | In-place row mutation. |
| Mask copy | `eidos-frame::copy_u8_row` | `0 B` | ROI rows delegate to `copy_from_slice` through the shared row helper. |
| Mask fill | `eidos-frame::fill_u8_row` | `0 B` | ROI rows use the shared fill helper. |
| Sparse apply | `eidos-frame::sparse_apply_mask_row` | `0 B` | Shared row helper returns changed-pixel count. |
| Mask combine | `eidos-frame::combine_binary_mask_row` | `0 B` | Shared row helper owns `And`, `Or`, `Xor`, `Subtract`, and `Replace`. |
| Grayscale arithmetic | `eidos-frame::grayscale_arithmetic_*_row` | `0 B` | Native, strided, and packed-pair luma rows route through frame-owned arithmetic rows. |

Histogram/reduction thresholds are classified as `Streaming + Reduction`: they
do not allocate temporary full-frame luma images, but they require a reusable
histogram before the threshold-write pass. That histogram is persistent
operation state, not per-frame scratch.

Remaining non-streaming mask work is intentionally out of scope for this item:
adaptive/local thresholds, morphology, hit-or-miss, reconstruction,
connected-components, hole/border fill, distance, watershed, and skeletonization
still use local-window or topology/state plans.
