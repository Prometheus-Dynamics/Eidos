# cap002 Crop Oracle And ROI Mask Probe - 2026-06-04

## Baseline

Accepted production-shaped baseline remains:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_universal_profile_link400_neon_20260604_codex_v71`
- profile: `cm5-universal-3000`
- audited gate: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v71_profile_only_audited_v2_gate_20260604_codex`
- remaining audited still miss: `cap002`, `24/30`, missing `0;3;4;6;7;10`

The failure remains corner/candidate quality, not no image evidence. Existing weak-trace candidates can decode several missing IDs, but with bad geometry.

## OpenCV Crop Oracle

Local Python/OpenCV probe on `/tmp/eidos_cap002_corner_probe/cap002_1280x720.raw` used weak-trace decoded candidate bboxes from:

`/tmp/eidos_cap002_corner_probe/cap002_source.csv`

Probe shape:

- candidate source: `weak_rescue_trace`
- target IDs: `0;3;4;6;7;10`
- crop pads: `16,32,64,96,128,192,256`
- preprocess variants: raw/equalize/stretch/CLAHE
- detector: OpenCV ArUco `DICT_APRILTAG_16h5`

Result:

- OpenCV crop detection found all missing IDs: `0;3;4;6;7;10`
- Several IDs were found directly from their own weak candidate crop, e.g. `3`, `4`, `10`
- ID `0` was found in wider neighboring crops

Interpretation:

The missing cap002 tags are visible in bounded raw grayscale neighborhoods. The Rust production path is not lacking pixels; it is failing to build valid local corners from those pixels.

## Directional Quad Diagnostic

Tried existing tile-stretch directional-line quad diagnostic on v71:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v71_cap002_directional_quad_probe_20260604_codex`

Result:

- production detection result stayed `24`
- directional diagnostic decoded no rows
- one-frame runtime jumped to `83.396 ms`
- top-k seed timing alone was expensive:
  - `prep_us=5218`
  - `plane_us=31763`
  - `scan_us=12787`
  - `select_us=1262`

Verdict: reject as production path. It neither recovers cap002 nor respects the timing budget.

## ROI Mask Mode Probe

Discovered that explicit `--weak-rescue-roi-only-mask-mode roi-minmax-dark` was being intercepted by the parallel compact-run ROI-only branch instead of reaching the serial minmax materializer. v74 changes that diagnostic path so explicit minmax/Otsu modes fall through to serial materialization.

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_roi_mask_mode_fix_neon_20260604_codex_v74`
- sha256: `6573fa4ccb5d7d7214936792a9b823be2957df6b1a7732e3b74db4d83333a14f`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v74_cap002_roi_only_mask_mode_probe_20260604_codex`

Focused `cap002` result:

| mode | total | detections | IDs |
| --- | ---: | ---: | --- |
| `frame-roi-threshold` | `14.711 ms` | 24 | `1;2;5;8;9;11;12;13;14;15;16;17;18;19;20;21;22;23;24;25;26;27;28;29` |
| `roi-minmax-dark` | `13.143 ms` | 24 | same |
| `roi-otsu-dark` | `13.748 ms` | 24 | same |

Earlier whole-path `--roi-mask-mode roi-minmax-dark` recovered `0;3;4` but lost other valid IDs, ending at `24` with `0;1;2;3;4;9;11;12;13;14;15;16;17;18;19;20;21;22;23;24;25;26;27;28`.

Verdict:

- Do not replace the main mask with minmax/Otsu; it trades IDs.
- Do not use ROI-only minmax/Otsu as-is; it adds no cap002 recoveries.
- Keep the v74 explicit-mask-mode fix because it makes diagnostics honest and does not affect `cm5-universal-3000` without opt-in flags.

## Next Useful Direction

The next quality probe should mimic the OpenCV crop behavior more directly:

- run only on a bounded set of bad-geometry exact weak decodes;
- use raw grayscale crop-local adaptive thresholding, not full-frame preprocessing;
- generate local contours/quads from that crop mask;
- merge only strict new IDs with good geometry;
- cap ROI count and area before any full gate.

The target is an additive local corner rescue, not a replacement mask and not a global seed scan.
