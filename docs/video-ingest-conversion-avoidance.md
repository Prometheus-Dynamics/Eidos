# Video Ingest Conversion Avoidance

Camera and video ingest should preserve the source frame layout until an
operation explicitly needs a different representation. Packed/video formats can
be slower than native luma, but hidden conversion is worse: it adds allocation,
memory bandwidth, and benchmark ambiguity.

## Preferred Ingest Contract

| Input source | Preferred Eidos representation | Avoid |
| --- | --- | --- |
| Camera `R8` / `GREY` | Single-plane `FrameLease` with preserved stride | Copying into a new contiguous mask/luma frame just to satisfy row helpers. |
| Camera `NV12` | Two-plane `FrameLease`; use Y plane for luma-first ops | Premature RGB expansion when only threshold, scene-change, or filter luma is needed. |
| Camera `YUYV` | Single packed `YUYV` frame; use strided luma rows | Materializing a full luma image unless a local-window op reuses rows. |
| Camera `RGBA` / `BGRA` | Packed color frame with borrowed row access | Channel reorders before the downstream op declares RGB order is required. |
| Raw/debug captures | Raw plane bundle plus JSON sidecar | PNG/JPEG-style debug paths in benchmark or hot ingest loops. |

## Rules

- Preserve FourCC, stride, plane count, and padding through ingest. Raw plane
  bundles and fixture bundles already encode this metadata.
- Prefer borrowed luma, packed-color, Bayer, and ROI row views from `eidos-frame`
  over conversion into temporary frames.
- Use operation metrics `input_format`, `output_format`, `conversions`, and
  `materializations` to make any unavoidable conversion visible.
- Treat PGM/PPM writers as debug/inspection paths. They report channel reorder
  and alpha drop decisions, but they should not define hot-path ingest behavior.
- If a downstream pipeline repeatedly needs a converted format, add a named
  plan/cache object so the conversion is explicit and reusable across frames.

## Current Gaps

- External zero-copy wrapping still needs a public lifetime/ownership contract.
- Decode output format and conversion materialization should be emitted by any
  future encoded-video/image decoder, not inferred from debug writer reports.
- Plan objects for repeated color conversions are tracked under the color crate
  tasks and should carry coefficient/table/backend choices.
