# Decoded Crop Fast Contour Reject - 2026-06-04

## Scope

Diagnostic-only cap002 probe. This path was not promoted and was removed from source after measurement.

## Hypothesis

The previous decoded crop rescue recovered ID `0` on cap002 using crop-local minmax, but it routed through the full
serial ROI machinery. This probe tested whether the same decoded bad-geometry crop ROIs could be handled cheaper by
materializing the crop mask and invoking quad contour extraction directly.

## CM5 Binary

`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_decoded_crop_fast_contour_neon_20260604_codex_v77`

SHA256 after the proposal-mode version:

`0344020d9584955104d5d7c045ac5eea75929331f27cda3e6e8629927be29e1d`

## cap002 Result

Output:

`/var/lib/helios/eidos-opencv-neon/eidos/metrics/v77b_cap002_decoded_crop_fast_contour_probe_20260604_codex`

| mode | total_us | detections | result |
| --- | ---: | ---: | --- |
| fast crop minmax + proposal-mode extras | 17935 | 24 | no accepted decoded crop rows |
| full crop minmax reference | 16051 | 25 | same +ID0 as v75 |

Earlier v77 without proposal-mode extras was faster (`14745us`) but also produced no accepted rows.

## Decision

Rejected and removed from source. The useful crop-local minmax signal depends on more than direct contour extraction, and
the partially reconstructed fast path was slower than the full crop path once proposal-mode extras were added.

Next work should not keep layering the serial ROI pieces back in. The useful next probe is a genuinely small crop-local
threshold/contour implementation or a targeted analysis of exactly which full-path proposal mode produces ID `0`.
