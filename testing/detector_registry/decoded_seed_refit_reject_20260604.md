# Decoded Seed Refit Reject - 2026-06-04

## Scope

Diagnostic-only probe for cap002. This was not promoted to the production profile and the source hook was removed after
measurement.

## Hypothesis

Weak rescue already decodes several missing cap002 IDs before quality filtering. If the decoded quads were close enough,
existing edge/side/corner refiners plus direct-grid decode might repair corners much cheaper than rerunning crop-local ROI
extraction.

## CM5 Binary

`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_decoded_seed_refit_neon_20260604_codex_v76`

SHA256:

`0d0cc08a81516de1d3c6fee802de19b3c660016aee88dcc4faef9d783ed9345c`

## cap002 Result

Output:

`/var/lib/helios/eidos-opencv-neon/eidos/metrics/v76_cap002_decoded_seed_refit_probe_20260604_codex`

| mode | total_us | detections | result |
| --- | ---: | ---: | --- |
| seed-refit search 16 | 13776 | 24 | no accepted refits |
| seed-refit search 32 | 13641 | 24 | no accepted refits |
| seed-refit search 48 | 14709 | 24 | no accepted refits |
| seed-refit 32 + minmax crop | 16341 | 25 | same +ID0 as crop rescue alone |

The source CSVs contain no `decoded_seed_refit` rows. Refit produced no accepted candidate before downstream filters.

## Decision

Rejected and removed from source. The decoded bad-geometry quads are not close enough for the existing edge/side/corner
refiners to repair. The next useful work is still a crop-local mask/contour or adaptive-threshold corner refit, but it
must be much cheaper than the full ROI machinery used by the previous crop-rescue probe.
