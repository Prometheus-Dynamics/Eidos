# Fast Candidate Failure Classification

Date: 2026-06-02

This classifies the clean fast deployable baseline, not the old hybrid. The old
hybrid/slow results are comparison data only; they are not treated as ground
truth.

## Detector Under Test

```text
DETECTOR_ID=deployable-fast-candidate-v1
artifact=/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_lattice_homography_guarded_20260531
artifact_sha=5a92bf5ad3b116f5836c5cd9c8df5f3294952b77f7b3bc2e31bec7fdb5610c1a
mode=SINGLE_ARTIFACT_UNIFORM_ARGS
```

Fast still manifest summary:

```text
stills=68
ok=44
low=20
high=4
detections=926
avg_ms=1.349
p50_ms=1.105
p95_ms=2.458
max_ms=3.788
summary_csv=/var/lib/helios/eidos-opencv-neon/eidos/metrics/detector_manager_1780396952/manifest_summary.csv
```

Deeper classification run:

```text
/var/lib/helios/eidos-opencv-neon/eidos/metrics/failure_classify_fast_20260523_022617/classify.csv
```

Robot-video evidence to keep in scope:

```text
recording_7d7ca24f_1280x800_gray.raw
robot frames=2042
robot detections=3000
robot avg=0.956 ms
robot p50=0.918 ms
robot p95=1.402 ms
robot max=3.117 ms
source=/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_20260531_111551/summary.md
```

## Classification Counts

| Class | Count | Cases |
| --- | ---: | --- |
| OK | 42 | `j1`, `j4`, `j5`, `n1`, `n10`, `n11`, `n12`, `n13`, `n14`, `n15`, `n16`, `n19`, `n2`, `n21`, `n3`, `n4`, `n5`, `n6`, `n7`, `n8`, `n9`, `m1`, `m2`, `m3`, `m4`, `m5`, `m6`, `m7`, `m8`, `c9`, `cap003`, `cap006`, `cap007`, `cap009`, `cap010`, `cap011`, `cap012`, `cap014`, `cap015`, `cap016`, `cap019`, `cap021` |
| Board completion low | 8 | `j2`, `j3`, `c3`, `c4`, `c6`, `c7`, `cap001`, `cap002` |
| Mask/ROI zero | 5 | `n18`, `n22`, `n23`, `n24`, `n25` |
| Decode zero after ROI | 4 | `n17`, `n20`, `c8`, `cap017` |
| High false positive or duplicate | 4 | `c1`, `c2`, `cap008`, `cap018` |
| Partial decode low | 3 | `cap013`, `cap020`, `cap022` |
| OK but timing tail | 2 | `cap004`, `cap005` |

## Failure Rows

| Case | Expected | Got | Time | ROI | Quad | Components | Class | Comparison data |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `j2` | 30-30 | 3 | 1.483 ms | 4 | 4 | 8 | Board completion low | oracle 30, slow 30 |
| `j3` | 30-30 | 2 | 1.926 ms | 15 | 14 | 16 | Board completion low | oracle 30, slow 2 |
| `n17` | 2-2 | 0 | 0.763 ms | 3 | 3 | 3 | Decode zero after ROI | oracle 2, slow 2 |
| `n18` | 2-2 | 0 | 0.401 ms | 0 | 0 | 0 | Mask/ROI zero | oracle 0, slow 2 |
| `n20` | 1-1 | 0 | 0.536 ms | 2 | 1 | 2 | Decode zero after ROI | oracle 0, slow 1 |
| `n22` | 6-9 | 0 | 0.332 ms | 0 | 0 | 0 | Mask/ROI zero | oracle 9, slow 9 |
| `n23` | 4-4 | 0 | 0.344 ms | 0 | 0 | 0 | Mask/ROI zero | oracle 4, slow 4 |
| `n24` | 2-2 | 0 | 0.354 ms | 0 | 0 | 0 | Mask/ROI zero | oracle 0, slow 2 |
| `n25` | 1-1 | 0 | 0.411 ms | 0 | 0 | 0 | Mask/ROI zero | oracle 0, slow 0 |
| `c1` | 13-14 | 20 | 1.871 ms | 17 | 19 | 32 | High false positive or duplicate | oracle 20, slow 16 |
| `c2` | 9-9 | 19 | 1.886 ms | 17 | 19 | 30 | High false positive or duplicate | oracle 19, slow 14 |
| `c3` | 30-30 | 9 | 2.264 ms | 18 | 17 | 40 | Board completion low | oracle 19, slow 14 |
| `c4` | 30-30 | 9 | 1.812 ms | 16 | 18 | 28 | Board completion low | oracle 19, slow 17 |
| `c6` | 30-30 | 19 | 1.787 ms | 17 | 17 | 26 | Board completion low | oracle 19, slow 15 |
| `c7` | 30-30 | 19 | 2.013 ms | 18 | 21 | 29 | Board completion low | oracle 19, slow 14 |
| `c8` | 30-30 | 0 | 1.109 ms | 8 | 8 | 8 | Decode zero after ROI | oracle 0, slow 18 |
| `cap001` | 30-30 | 10 | 3.788 ms | 26 | 22 | 27 | Board completion low | oracle 30, slow 30 |
| `cap002` | 30-30 | 4 | 1.901 ms | 19 | 15 | 19 | Board completion low | oracle 30, slow 30 |
| `cap004` | 14-18 | 18 | 3.210 ms | 33 | 44 | 72 | OK but timing tail | oracle 18, slow 18 |
| `cap005` | 4-4 | 4 | 5.011 ms | 10 | 8 | 13 | OK but timing tail | oracle 4, slow 4 |
| `cap008` | 20-20 | 21 | 2.579 ms | 29 | 32 | 48 | High false positive or duplicate | oracle 20, slow 21 |
| `cap013` | 9-14 | 8 | 2.086 ms | 16 | 21 | 29 | Partial decode low | oracle 13, slow 12 |
| `cap017` | 2-2 | 0 | 0.721 ms | 2 | 2 | 2 | Decode zero after ROI | oracle 2, slow 1 |
| `cap018` | 6-6 | 7 | 2.022 ms | 9 | 10 | 20 | High false positive or duplicate | oracle 6, slow 6 |
| `cap020` | 14-14 | 13 | 1.582 ms | 15 | 15 | 17 | Partial decode low | oracle 13, slow 13 |
| `cap022` | 19-19 | 17 | 2.004 ms | 22 | 23 | 29 | Partial decode low | oracle 17, slow 17 |

## What This Means

The fast detector is not one broken thing.

- The dim/live failures split into two classes:
  - `n18`, `n22`, `n23`, `n24`, `n25`: mask/ROI never finds usable evidence.
  - `n17`, `n20`, `cap017`: some ROI/quad evidence exists, but decode returns zero.
- The board failures are mostly not mask failures:
  - `c3`, `c4`, `c6`, `c7`, `cap001`, `cap002`, `j2`, `j3` all have ROI/quad/component evidence.
  - The problem is decode/corner quality/board completion, not simply "do more CCL".
- The high cases are separate:
  - `c1`, `c2`, `cap008`, `cap018` are count-high/duplicate/false-positive issues.
- Timing tails are separate:
  - `cap004`, `cap005` are count-OK but exceed the fast tail we want.

The next detector work should be split by class. A fix for zero-ROI dim frames is
not expected to fix board completion. A board completion fix is not expected to
fix high duplicates. Treating those as one problem caused the previous confusion.
