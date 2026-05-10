# Pre-Acceleration Pass: Mask Cleanup Reuse

Focused pass on video-frame memory churn in mask cleanup operations.

| Operation | 1080p R8 | 1080p GREY | Change |
| --- | ---: | ---: | --- |
| `remove_small_noise` | 3.82 ms | 3.78 ms | Reuses connected-component label storage and selected-label buffer across frames. |
| `remove_small_holes` | 5.22 ms | 5.32 ms | Reuses the inverted background mask, connected-component label storage, and selected-label buffer across frames. |

Notes:

- This keeps the same algorithms: run-length connected components for foreground noise cleanup, and background inversion plus component max-area hole fill for hole cleanup.
- Runtime is roughly neutral versus recent 1080p baselines; the intended win is avoiding repeated full-frame temporary mask and component-buffer allocation in steady-state video loops.
- The support-matrix table reports 0 B scratch because the reused background frame is owned operation state, not `Scratch`; the regression test now verifies same-size frame reuse directly.
