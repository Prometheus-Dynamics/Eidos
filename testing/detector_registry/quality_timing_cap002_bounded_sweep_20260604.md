# cap002 quality/timing bounded sweep - 2026-06-04

Goal: improve audited still quality without increasing the already-bad still tail.

Baseline production-shaped detector remains v71/v77 profile-only behavior on cap002:

- cap002 profile-only, production-comparable: 24 detections, missing `0;3;4;6;7;10`
- representative cap002 total: `13657us`
- diagnostic deep timing, same logical profile:
  - total: `13465us`
  - `weak_rescue`: `12.26ms`
  - `weak_rescue_trace`: `5.28ms`
  - `weak_rescue_decode`: `3.56ms`
  - full weak-rescue trace area: `921600` pixels in one ROI
  - weak-rescue quads/detections before final filters: `40 / 36`

The tail is therefore already in the full-frame weak rescue before any additive
crop-rescue experiment. The bright prefilter is not the problem on this still.

## Decoded Crop Rescue

Existing diagnostic path:

- recoverable signal: adds ID `0`
- not enough quality: still misses `3;4;6;7;10`
- not enough speed: best observed recovery case in this sweep was about `14388us`

Bounded cap002 sweep:

| Config | Result |
| --- | --- |
| pad 16, max_rois 1..8 | 24 detections, no ID `0` |
| pad 24, max_rois 1..8 | 24 detections, no ID `0` |
| pad 32, max_rois 8 | 25 detections, adds ID `0`, `14388us` in one run |
| pad 48, max_rois 8 | 25 detections, adds ID `0`, `14976us` in one run |
| pad 64, max_rois 8 | 25 detections, adds ID `0`, `15575us` in one run |

Conclusion: current crop rescue is a useful oracle/probe, not a production path.
The signal only appears when the crop budget is large enough to behave like a
small fallback contour detector.

## Large ROI Split

Tried `--large-roi-split-area` values `20000,40000,80000,120000,200000` with
tile sizes `96,128,192,256`.

- cap002 stayed at 24 detections in all cases.
- best timing samples were around `12934us` to `13035us`, a modest improvement
  over the observed baseline but not a quality improvement.

Combining large-ROI split with crop rescue still recovered only ID `0` and
stayed around `14700us+` for the best recovery cases.

## Bounded Candidate Replacement Sweep

Tried existing bounded candidate generators as possible full-weak-rescue
replacements using skip-full thresholds:

- component bbox
- component project
- perimeter
- PCA
- grid
- lattice presets 0/1
- neighbor project
- boundary extrema
- boundary line fit
- pretrace direct-grid decode
- pretrace direct-grid decode only

All tested cap002 cases remained at 24 detections with the same final IDs. They
did not skip or replace the full trace successfully for this still. Boundary
line fit was especially bad for timing (`29029us` sample).

## Current Direction

Do not enable decoded crop rescue in the production profile as-is.

The next useful implementation target is a bounded local quality refit that uses
the bad decoded seeds from the full weak rescue, but does not re-enter the full
serial ROI contour path. It needs to operate directly on small grayscale/mask
neighborhoods and produce good corners for the bad decoded IDs, then pass the
normal geometry/quality filters.

Promising constraints from the data:

- bad decoded seeds already carry the missing IDs (`3;4;6;7;10`) but bad corners
- crop oracle proves the pixels exist locally
- current failure is corner quality, not decode absence
- full-frame weak rescue remains the dominant tail and must be replaced or
bounded before any additive quality path can be accepted
