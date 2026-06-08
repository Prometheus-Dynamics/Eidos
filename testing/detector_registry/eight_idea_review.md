# Eight Idea Review

Date: 2026-06-02

This reviews eight proposed paths after the evidence-strategy sweep and adds
actual offline tests for proposal coverage, board geometry, and temporal reuse.
It is not a detector change.

Primary inputs:

```text
stills_strategy_sweep=/var/lib/helios/eidos-opencv-neon/eidos/metrics/evidence_strategy_sweep_fixed_20260523_031126/still_groups.csv
zero_root_cause=/var/lib/helios/eidos-opencv-neon/eidos/metrics/root_cause_zero_components_20260523_024805/zero_component_probe.csv
decode_root_cause=/var/lib/helios/eidos-opencv-neon/eidos/metrics/root_cause_decode_zero_20260523_024856/decode_zero_probe.csv
local_signal_probe=/tmp/eidos_8ideas_rCQ0Tj/signal_summary.csv
proposal_overlap_probe=/tmp/eidos_8ideas_rCQ0Tj/proposal_overlap_summary.csv
board_homography_probe=/tmp/eidos_8ideas_rCQ0Tj/board_homography_summary.csv
temporal_probe=/tmp/eidos_8ideas_rCQ0Tj/temporal_summary.txt
```

The local signal probe used 32x32 tiles with 16px stride over these groups:

- `zero_component`: `n18`, `n22`, `n23`, `n24`, `n25`
- `decode_zero`: `n17`, `n20`, `c8`, `cap017`
- `good_control`: `n16`, `n19`, `n21`, `cap003`, `cap006`, `c9`

## Result Matrix

| # | Idea | Result | Why |
| ---: | --- | --- | --- |
| 1 | local contrast only where suspicious | tested, survives with weak-CCL proposal | full minmax recovers failures; coarse weak-dark CCL covers most recovered target boxes |
| 2 | gradient instead of mask | tested, reject standalone | top-gradient proposals miss many targets and controls often score higher |
| 3 | board geometry projection | tested, survives for board-low only | homography fit is usable on `c3/c4/c6/c7/cap001/cap002`; not enough seeds for `j2/j3` |
| 4 | predicted ROI decode before full component | partially tested, survives behind proposal gate | proposal boxes cover many minmax targets, but direct local decode injection is not implemented yet |
| 5 | temporal source for realtime | tested, survives as video-only path | archived robot detections have 91.4% same-ID previous-frame continuity |
| 6 | downsampled search, full-res decode | tested as coarse weak CCL, survives in that form | downsampled weak-dark CCL covers recovered targets better than range/gradient tiles |
| 7 | integral/local stats for range/variance | tested, reject standalone | simple local range/std scores are not selective enough; keep only as features |
| 8 | bitpacked multi-threshold evidence | partially tested, survives as implementation direction | current weak modes fail, but coarse weak-threshold CCL supports preserving weak evidence |

## Actual Test Results

### Proposal Coverage Against Minmax-Recovered Targets

Target boxes are detections recovered by `minmax_stretch`. The question was
whether cheap bounded proposals put a candidate box over those targets.

| Case | Targets | Range Hits | Gradient Hits | Dark-Tail Hits | Combined Hits | Weak CCL Hits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `n18` | 2 | 1 | 2 | 2 | 2 | 2 |
| `n22` | 8 | 1 | 2 | 4 | 4 | 6 |
| `n23` | 4 | 1 | 2 | 2 | 2 | 4 |
| `n24` | 2 | 1 | 1 | 1 | 2 | 2 |
| `n17` | 2 | 1 | 2 | 2 | 2 | 2 |
| `c8` | 2 | 1 | 1 | 1 | 1 | 1 |

`n25`, `n20`, and `cap017` had no minmax targets in this sweep because minmax
did not recover them.

Result: plain local range/gradient is not enough. Coarse weak-dark CCL is the
best tested proposal source so far.

### Board Homography Fit

This tests whether decoded seeds are enough to fit planar board geometry.

| Case | Decoded Seeds | Mean Reprojection | Max Reprojection | Result |
| --- | ---: | ---: | ---: | --- |
| `j2` | 3 | n/a | n/a | not enough seeds |
| `j3` | 2 | n/a | n/a | not enough seeds |
| `c3` | 9 | 0.9 px | 2.6 px | usable |
| `c4` | 9 | 1.2 px | 2.4 px | usable |
| `c6` | 19 | 0.4 px | 0.9 px | usable |
| `c7` | 19 | 0.4 px | 0.9 px | usable |
| `cap001` | 10 | 0.9 px | 2.2 px | usable |
| `cap002` | 4 | 1.4 px | 2.3 px | usable |

Result: board projection is a real path for `c3/c4/c6/c7/cap001/cap002`. It is
not supported for `j2/j3` without a different seed strategy.

### Temporal Continuity

Input:

```text
/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_20260531_111551/robot_det.csv
```

Result:

```text
frames=2042
active_frames=1763
detections_with_centers=3000
same_id_previous_frame=2742
same_id_previous_frame_rate=0.914
displacement_p50_px=7.50
displacement_p90_px=24.60
displacement_p95_px=34.26
displacement_max_px=132.03
```

Temporal prediction is viable for video-only search windows. It does not solve
isolated still failures.

## Evidence

### 1. Local Contrast Only Where Suspicious

What worked:

- Full-frame minmax stretch recovered `n18`, `n22`, `n23`, `n24`, and `n17`.
- It partially recovered `c8`.

Why it worked:

- It restored contrast before the component/quad stage. That proves the pixels
  contain enough information for several failures, but the normal mask
  quantizes it away.

Why it is not enough:

- It costs 2.780-9.011ms on sampled stills.
- It still misses `n25`, `n20`, and `cap017`.

Next attempt:

- Run local contrast only inside bounded candidate boxes.
- Do not use full-frame minmax as deployable behavior.

### 2. Gradient Instead Of Mask

What worked:

- Gradient is cheap and may help some edge-rich cases.

What failed:

- The local signal probe shows zero-component failures are not consistently
  gradient-rich:
  - zero-component top tile gradient avg: 2.89
  - decode-zero top tile gradient avg: 6.48
  - good-control top tile gradient avg: 11.93

Why:

- The hard dim/blurred cases are exactly where edges are weak.
- A gradient trigger would fire harder on many controls than on the failures.

Next attempt:

- Do not use gradient as a standalone gate.
- Keep it only as one feature in a shape-aware weak-cluster score.

### 3. Board Geometry Projection

What worked:

- Board-low cases are not component-starved. They already have ROI, quad, and
  decoded-ID evidence.
- `c6` and `c7` decode contiguous IDs `0..18`, and user review says 19 appears
  right, so those should not guide low tuning.

Why it can work:

- Once several board IDs are decoded, the grid gives strong priors for missing
  tag positions.
- This can avoid bad min-area-rect fallback because predicted corners come from
  board geometry plus local refinement.

Limits:

- It does not help zero-component stills with no decoded seeds.
- `j2` has only 3 IDs and `j3` has only 2 IDs, so projection may need more
  robust seed handling or pairwise geometry.

Next attempt:

- Build a board-only diagnostic that fits grid geometry from decoded IDs and
  emits predicted missing tag boxes.
- Apply only to board-low class, not dim zero-component class.

### 4. Predicted ROI Decode Before Full Component

What worked:

- Minmax proves that some failures can decode if we can propose the right local
  region.
- Fixed-dark recovered `n18`, `n20`, and partial `cap017`, which shows some
  cases can be helped without a full component pipeline.

Why it can work:

- A few predicted quads per candidate region are bounded work.
- It may be cheaper than full local CCL/contour tracing.

Limits:

- Needs a reliable proposal source.
- Strict hamming/corner validation is mandatory to avoid false positives.

Next attempt:

- For top candidate boxes, test a tiny set of quads:
  - square bbox
  - expanded square bbox
  - locally edge-refined square
- Decode only if validation is clean.

### 5. Temporal Source For Realtime

What worked:

- Conceptually strong for video: previous detections can predict next-frame
  search windows.

What is missing:

- This does not apply to isolated still failures.
- The archived 3000-detection robot metrics lack artifact path and sha, and
  fresh reproductions with likely binaries did not match them.

Next attempt:

- Make a separate video-only test with recorded artifact path, sha, full args,
  per-frame detections, and previous-frame prediction windows.
- Do not use temporal evidence to explain still results.

### 6. Downsampled Search, Full-Res Decode

What worked:

- The idea is still plausible because search can be cheaper than full-res
  minmax.

What failed:

- The cheap local tile probe suggests naive range/std/gradient scores are not
  selective:
  - zero-component combined score avg: 54.20
  - decode-zero combined score avg: 127.64
  - good-control combined score avg: 157.76

Why:

- Downsampling a weak nonselective score does not make it selective.
- It may also erase the weakest tags.

Next attempt:

- Only test downsampled search if the score is shape-aware: row/column run
  structure, square support, and tag-like alternating bands.

### 7. Integral/Local Stats For Range/Variance

What worked:

- Local stats are cheap and can describe where contrast normalization might help.

What failed:

- As a standalone trigger, local range/std is not enough. Good controls often
  have higher local range and std than the failures.

Why:

- High contrast is not equivalent to "missed tag".
- The hard cases are often low-contrast, so a high-range-only trigger misses
  them.

Next attempt:

- Use integral/local stats as features:
  - low-light level
  - weak local range
  - dark-tail count
  - contrast relative to neighborhood
- Combine with shape/run evidence before spending rescue work.

### 8. Bitpacked Multi-Threshold Evidence

What worked:

- Full minmax proves that one hard mask threshold is throwing away useful weak
  signal.
- Compact evidence is still the right direction if it can preserve weak/medium
  structure cheaply.

What failed:

- Existing `full-weak-runs` recovered none of the zero/decode failures and
  regressed `cap003`.
- Existing `retry-frame-weak-if-no-quad` recovered none and created bad tails.

Why:

- Current weak modes are not the right representation or trigger. They are not
  shape-aware enough and can harm quad extraction.

Next attempt:

- During the existing mask pass, produce compact side-channel evidence:
  - strong dark
  - medium dark
  - weak dark
  - optional edge bit/count
- Score clusters from this compressed evidence before any local contrast rescue.

## Current Best Path

The surviving implementation path is:

```text
existing fast mask pass
  -> compact weak/medium/edge side-channel
  -> shape-aware candidate cluster scoring
  -> top N bounded local contrast/predicted ROI decode
  -> strict hamming/corner validation
```

Hard constraints:

- no filename logic
- no expected-count logic
- no resolution branching
- fixed max candidate boxes
- fixed max rescue pixels
- video metrics, still metrics, and worst offenders required for every report

Immediate next experiment:

1. Add diagnostic-only compact weak/medium/edge cluster CSV.
2. Run it on zero-component, decode-zero, board-low, good controls, and robot
   video with artifact path and sha recorded.
3. Only implement local rescue if the diagnostic boxes land on real missed tags
   without exploding on controls.
