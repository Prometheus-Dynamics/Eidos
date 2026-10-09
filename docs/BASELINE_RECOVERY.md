# Baseline Recovery Note

Date: 2026-05-31

## Recovered Video Baseline

The known-good recorded-video recovery point is commit `b5ad531` rebuilt for CM5
as a separate binary:

`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_b5ad531_cross`

Full-video CM5 run:

`/var/lib/helios/eidos-opencv-neon/eidos/metrics/recover_b5ad531_cross_012207/robot.md`

| Source | Frames | Detections | Detection Frames | Max Detections/Frame | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `recording_7d7ca24f_1280x800_gray.raw` | 2042 | 3000 | 1763 | 3 | 1.00 ms | 955.48 us | 1.45 ms | 1.74 ms | 5.67 ms |

This is the clean recovery baseline for the recorded test video. It is not the same as
the later robust/still-image universal profile.

## Current Source Mismatch

Replaying the old video profile flags on current source did not reproduce the
recovered count. Current source with the same old-style settings landed at:

| Run | Detections | Detection Frames | P50 | Notes |
| --- | ---: | ---: | ---: | --- |
| `recover_promoted_golden_012550/robot.md` | 2989 | 1764 | 1.14 ms | Current source, old profile flags |

So the recovered baseline depends on code behavior from `b5ad531`, not just
CLI/profile values. Treat the `b5ad531` binary/report above as the video
recovery point until the code-path delta is isolated.

## Important Lesson

The performance floor is architectural, not value tuning. The fast detector
family pays a full-frame mask/ROI discovery cost before knowing where useful
work exists. Robust variants usually get slower because they replay mask/ROI
work or add expensive rescue paths.

The next serious direction is:

```text
raw luma frame
-> cheap coarse ROI proposal from tiles/transitions/subsampled structure
-> conservative padded ROIs
-> existing accurate mask/CCL/quad/decode inside those ROIs only
```

The first prototype should measure:

| Measurement | Pass Condition |
| --- | --- |
| ROI coverage | Every recovered baseline detection corner lands inside a proposed ROI |
| ROI area | Proposed ROI area is far below full frame on average |

If coverage is high and ROI area is low, optimize ROI-local masking. If not,
try transition-density tiles before changing detector thresholds.
