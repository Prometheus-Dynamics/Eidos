# Zero-Copy And Borrow Capability Matrix

This matrix records where Eidos should borrow existing frame storage, stream row
views, reuse caller output, or allocate/materialize. The goal for video paths is
to make allocation and full-frame conversion an explicit policy choice instead
of an accidental side effect.

| Capability | Current Target | Preferred Path | Allocation Rule |
| --- | --- | --- | --- |
| Luma access from `R8`/`GREY` | Frame, mask, motion, filter | Borrow visible luma rows directly | `0 B`; no luma materialization. |
| Luma access from `NV12` | Frame, mask, motion, filter | Borrow Y plane rows directly | `0 B`; UV ignored unless operation needs chroma. |
| Luma access from `YUYV` | Frame, mask, motion, filter | Borrow packed rows and use stride-2 row kernels | `0 B`; no unpacked luma frame. |
| Luma access from RGB/BGR/RGBA/BGRA | Frame, mask, motion, filter | Borrow packed rows and use fused packed-luma kernels or row-ring fill | `0 B` for streaming; row-ring only for local-window reuse. |
| Bayer raw rows | Color, detectors | Borrow mosaic rows with explicit Bayer pattern | `0 B`; demosaic only when caller asks for color output. |
| Packed channel rows | Color hist/stats, draw | Borrow packed row and select channel through shared row helper | `0 B`; no channel plane materialization. |
| ROI luma rows | Mask, filter, geometry, detectors | Borrow ROI row views with bounds/chroma alignment validation | `0 B`; row offset only. |
| ROI packed rows | Color, draw, detectors | Borrow packed ROI row views preserving stride and channel order | `0 B`; row offset only. |
| Output masks | Mask threshold/filter/component ops | Prefer caller-borrowed `MaskFrame`; allocate only through explicit `MaskOutput::Alloc` | Borrowed output is hot-path default. |
| Output frames | Color/filter/geometry/motion | Prefer caller-owned destination frames matching exact dimensions/format | Allocation belongs to setup or explicit output policy. |
| Scratch row rings | Adaptive thresholds, filters, local windows | Persist in operation state or caller scratch | Retain capacity across frames; live bytes only for current operation. |
| Scratch topology state | Components, contours, flood fill, hysteresis | Use `eidos-scratch` typed bitsets, queues, row-runs, labels | Avoid ad hoc `Vec` maps unless documented. |
| Histograms | Otsu, Triangle, color stats, equalize | Reuse fixed hist arrays or scratch histograms | `0 B` per frame when operation object persists. |
| Conversion plans | Color and IO | Precompute coefficients/tables/layout dispatch once for stream | Setup allocation allowed; per-frame allocation should be `0 B`. |
| Geometry maps | Resize, remap, warp, aruco sampling | Borrow source/destination rows and reuse fixed/floating map plans | Map allocation belongs to plan setup. |
| Draw overlays | Draw, motion highlight | Borrow destination rows and source/mask rows | `0 B` scratch for simple blends; spans should stream. |
| Contour output vectors | Contour, detectors | Reuse contour storage owned by operation state | Vector capacity persists; per-frame clear only. |

## Rules

- A derived luma operation must row-stream unless the same derived row is reused by a local window or multi-stage operation.
- Materializing a full intermediate frame requires a metrics event and an explicit policy reason.
- Borrowed output APIs should remain available for video hot paths even when convenience `*_to_new` APIs allocate.
- ROI helpers must preserve source stride and padding; they should not compact rows unless the caller asks for a copied output.
- Persistent operation objects should own reusable scratch for video loops; one-shot helpers can allocate but must report it.
