# Decoded Crop Rescue Probe - 2026-06-04

## Scope

Diagnostic-only probe for cap002 quality. The accepted profile remains v71. This path is opt-in behind
`--weak-rescue-decoded-crop-rescue`.

## Change

The detector now can collect crop ROIs from weak-rescue decoded candidates that fail geometry, rerun ROI quad extraction
inside those crops, and append only IDs still missing after the normal detector completes. The final version keeps crop
rescue detections separate from weak-rescue postprocessing so it cannot perturb existing accepted detections.

## CM5 Binary

`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_decoded_crop_rescue_neon_20260604_codex_v75`

SHA256:

`cccf6b63641dabc1cc3922f28ea9ac50131a59e3bd7c36d207d925da87e65605`

## cap002 Result

Output:

`/var/lib/helios/eidos-opencv-neon/eidos/metrics/v75c_cap002_decoded_crop_additive_probe_20260604_codex`

Flags:

`--weak-rescue-decoded-crop-rescue --weak-rescue-decoded-crop-rescue-pad 64 --weak-rescue-decoded-crop-rescue-max-rois 8 --weak-rescue-decoded-crop-rescue-max-roi-area 80000`

| crop mask mode | total_us | detections | result |
| --- | ---: | ---: | --- |
| frame-roi-threshold | 19082 | 24 | no quality gain |
| roi-minmax-dark | 16280 | 25 | adds ID 0, preserves existing IDs |
| roi-otsu-dark | 15229 | 24 | no quality gain |

The source CSV shows `roi-minmax-dark` can generate decoded candidates for several missing IDs (`0,3,4,6,7,10`), but
after the normal quality filters only ID `0` survives with acceptable geometry.

## Decision

Do not promote this as-is. It is useful evidence but too expensive and too weak:

- Quality: +1 on cap002, still misses `3,4,6,7,10`.
- Timing: 15-19ms on a single still frame, already above the still max target.
- Architecture: bounded/additive after the merge fix, so it is safe as a diagnostic scaffold.

## Next Direction

The OpenCV crop oracle found all missing IDs in bounded grayscale neighborhoods, but this Rust path does not yet recover
their good corners. The next useful work is a tiny crop-local adaptive threshold/quad-refit path, not another global
fallback. It should operate only on decoded bad-geometry seeds and avoid the full serial ROI machinery used here.
