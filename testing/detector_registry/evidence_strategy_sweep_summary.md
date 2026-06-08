# Evidence Strategy Sweep Summary

Date: 2026-06-02

This is a diagnostic sweep for four possible evidence strategies. It is not a
new deployable detector.

Detector/still args:

```text
artifact=/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_lattice_homography_guarded_20260531
artifact_sha=5a92bf5ad3b116f5836c5cd9c8df5f3294952b77f7b3bc2e31bec7fdb5610c1a
base_args=deployable-fast-candidate-v1 still-tested args
stills_csv=/var/lib/helios/eidos-opencv-neon/eidos/metrics/evidence_strategy_sweep_fixed_20260523_031126/still_groups.csv
```

## Still Summary

Groups:

- `zero_component`: `n18`, `n22`, `n23`, `n24`, `n25`
- `decode_zero`: `n17`, `n20`, `c8`, `cap017`
- `good_control`: `n16`, `n19`, `n21`, `cap003`, `cap006`, `c9`

| Strategy | Zero Components | Decode Zero | Good Controls | Timing Read |
| --- | --- | --- | --- | --- |
| baseline | 0/5 OK, 5 LOW, 0 det | 0/4 OK, 4 LOW, 0 det | 6/6 OK, 59 det | control |
| fixed-dark evidence | 1/5 OK, 4 LOW, 2 det | 1/4 OK, 3 LOW, 2 det | 6/6 OK, 59 det | +0.3ms to +1.1ms typical on this set |
| full weak runs | 0/5 OK, 5 LOW, 0 det | 0/4 OK, 4 LOW, 0 det | 5/6 OK, 1 LOW, 56 det | hurts controls and costs more |
| retry weak if no quad | 0/5 OK, 5 LOW, 0 det | 0/4 OK, 4 LOW, 0 det | 6/6 OK, 59 det | costly tails on controls, no recovery |
| minmax stretch | 4/5 OK, 1 LOW, 16 det | 1/4 OK, 3 LOW, 4 det | 6/6 OK, 59 det | 2.8-9.0ms on sampled stills |

## Per-Strategy Result

### Fixed-Dark Evidence

Result: narrow clue, not the fix.

- Recovers `n18`.
- Recovers `n20`.
- Partially recovers `cap017` with 1/2 detections.
- Does not recover `n22`, `n23`, `n24`, `n25`, `n17`, or `c8`.
- Keeps sampled good controls OK.

This supports the idea that alternate contrast evidence can help, but fixed-dark
alone is too brittle.

### Full Weak Runs

Result: reject current form.

- Recovers none of the zero-component failures.
- Recovers none of the decode-zero failures.
- Regresses `cap003` from OK to LOW.
- Adds cost without useful recovery.

This does not disprove weak side-channel evidence. It only says the existing
`full-weak-runs` path is not the right implementation.

### Retry Weak If No Quad

Result: reject current form.

- Recovers none of the zero-component failures.
- Recovers none of the decode-zero failures.
- Keeps sampled good controls OK, but creates large still tails:
  - `cap003`: 7.718ms
  - `c9`: 5.702ms

This is not acceptable as a deployable fallback shape.

### Minmax Stretch

Result: best diagnostic teacher, not deployable as-is.

- Recovers `n18`, `n22`, `n23`, and `n24`.
- Still misses `n25`.
- Recovers `n17`.
- Partially recovers `c8` with 2/30 detections.
- Still misses `n20` and `cap017`.
- Keeps sampled good controls OK.
- Costs 2.780-9.011ms on the sampled stills.

This is the strongest evidence that the zero-component class is recoverable
through better local contrast/evidence, but full-frame minmax is too expensive.

## Video Measurement

Known archived robot-video reference:

```text
source=/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_20260531_111551/robot.md
frames=2042
detections=3000
avg=0.956ms
p50=0.918ms
p95=1.402ms
max=3.117ms
```

Fresh attempts to reproduce this archived 3000-detection gate did not reproduce
it with currently identifiable likely binaries:

```text
/var/lib/helios/eidos-opencv-neon/eidos/metrics/video_repro_likely_bins_20260523_031512/summary.csv
video_aruco_component_prefilter: 62 detections, p50=1.175ms, p95=6.878ms
video_aruco_component_prefilter_lattice_homography_guarded_20260531: 62 detections, p50=1.157ms, p95=6.827ms
```

The archived metrics directory does not record detector artifact path or sha, so
it is video reference evidence but not reproducible provenance. Future reports
must include artifact path, sha, and full args for video and stills.

## Survivors

Survives as the next implementation attempt:

- collect weak/near-threshold evidence as a diagnostic side channel during the
  existing mask pass
- score compact weak run clusters
- run bounded local contrast only inside top weak clusters

Does not survive as deployable:

- global full-frame minmax stretch
- current `full-weak-runs`
- current `retry-frame-weak-if-no-quad`
- fixed-dark evidence alone
