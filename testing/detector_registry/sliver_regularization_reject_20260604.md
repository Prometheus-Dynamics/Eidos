# Sliver Regularization Reject - 2026-06-04

## Context

Current accepted production-shaped baseline:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_universal_profile_link400_neon_20260604_codex_v71`
- sha256: `d8695a74fd6bcc8d62b875fd65850b632758e4e1aecb766c03fb2e86114d2e5d`
- profile: `cm5-universal-3000`
- audited gate: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v71_profile_only_audited_v2_gate_20260604_codex`
- result: robot `3018`, stills `67 OK / 1 LOW`
- remaining audited still miss: `cap002`, `24/30`, missing `0;3;4;6;7;10`

## Failure Class

`cap002` is a bad-corners / candidate-quality failure, not a no-evidence or decoder-threshold failure.

The weak rescue trace produces exact decoded candidates for several missing IDs, but the quads are badly distorted. Representative rows from:

`/var/lib/helios/eidos-opencv-neon/eidos/metrics/v71_cap002_source_profile_20260604_codex/cap002_source.csv`

- ID `3`: side ratio `2.973`, max angle error `38.873`
- ID `4`: side ratio `2.611`, max angle error `49.739`
- ID `6`: side ratio `3.550`, max angle error `20.505`
- ID `7`: side ratio `3.220`, max angle error `34.526`
- ID `10`: side ratio `3.422`, max angle error `11.781`

These candidates should not count as valid detections because the corners would poison downstream pose/control.

## Rejected Probe

Built diagnostic branch:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_sliver_regularize_neon_20260604_codex_v72`
- sha256: `bb16d09b3b877f29cfc9b4b81f3695a47cd58af87064fb220c942971e806e7f9`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v72_cap002_sliver_regularize_probe_20260604_codex`

Probe behavior:

- Added an opt-in postprocess experiment that tried to regularize exact-decoded high-aspect quads into square local quads and validate them with `direct_grid_decode_quad`.
- This was not promoted to the profile and was removed from source after testing.

Result on `cap002`:

| Variant | Total | Got | IDs |
| --- | ---: | ---: | --- |
| base | `13.510 ms` | 24 | `1;2;5;8;9;11;12;13;14;15;16;17;18;19;20;21;22;23;24;25;26;27;28;29` |
| sliver regularize | `49.487 ms` | 24 | same |

Verdict:

- Reject.
- It recovers no IDs.
- It adds unacceptable cost on the exact still it was meant to fix.

## Other Negative Probes From Same Failure Class

- Existing detection-lattice completion did not move `cap002`; all tested variants stayed at `24`.
- Full-frame equalize/CLAHE collapsed `cap002` to `2-3` detections.
- Full-frame minmax stayed at `24` and got slower.
- Decode sampler changes did not recover missing IDs; several modes collapsed to zero.
- Sampled-tag ROI probes recovered some missing IDs but lost other real IDs and cost `14-53 ms`, so they are diagnostic only.

## Next Direction

Do not loosen filters and do not add broad ROI/crop fallbacks.

The next useful branch should target component-local corner extraction before weak trace emits sliver quads:

- use local mask/run evidence around high-aspect exact decodes;
- search for four real boundary sides, not square guesses;
- validate with normal decode and strict corner geometry;
- cap work by candidate count and geometry class;
- measure first on `cap002`, then full audited still/video gate.
