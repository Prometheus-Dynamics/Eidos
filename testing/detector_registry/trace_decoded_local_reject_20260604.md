# Trace Decoded Local Trace Reject - 2026-06-04

## Context

Current accepted production-shaped baseline remains:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_universal_profile_link400_neon_20260604_codex_v71`
- sha256: `d8695a74fd6bcc8d62b875fd65850b632758e4e1aecb766c03fb2e86114d2e5d`
- profile: `cm5-universal-3000`
- audited gate: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v71_profile_only_audited_v2_gate_20260604_codex`
- result: robot `3018`, stills `67 OK / 1 LOW`
- remaining audited still miss: `cap002`, `24/30`, missing `0;3;4;6;7;10`

## Diagnostic Branch

Built and tested an opt-in diagnostic branch that applied decoded-local trace after full weak-rescue trace decode.

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_trace_decoded_local_neon_20260604_codex_v73`
- sha256: `cc5888645841431fe8644fe88dc251620cbe26c256faa9c8abd9b85409f16efe`
- focused output:
  - `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v73_cap002_trace_decoded_local_probe_20260604_codex`
  - `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v73_cap002_trace_decoded_local_wide_probe_20260604_codex`

The branch was not promoted to the profile and was removed from source after testing.

## Result

Focused `cap002` result:

| Variant | Total | Got | Local decoded rows | IDs |
| --- | ---: | ---: | ---: | --- |
| base | `16.420 ms` | 24 | 0 | `1;2;5;8;9;11;12;13;14;15;16;17;18;19;20;21;22;23;24;25;26;27;28;29` |
| trace local, pad 24 | `18.054 ms` | 24 | 0 | same |
| trace local, sliver quality gate, pad 24 | `16.299 ms` | 24 | 0 | same |
| trace local, sliver quality gate, pad 48 | `21.525 ms` | 24 | 0 | same |
| trace local, pad 80 | `13.401 ms` | 24 | 0 | same |
| trace local, pad 128 | `14.005 ms` | 24 | 0 | same |
| trace local, pad 192 | `13.713 ms` | 24 | 0 | same |
| trace local, sliver quality gate, pad 96 | `13.294 ms` | 24 | 0 | same |

The source CSVs contained only original `roi_only_trace` and `weak_rescue_trace` detections. No `trace_decoded_local_trace` detections were produced.

## Verdict

Reject.

The idea was aligned with the failure class because it attempted bounded local tracing around bad decoded weak-trace candidates. In practice, local retrace produced no decodable corrected quads for `cap002`, even with wide pads. This means the missing IDs are not fixed by simply rerunning the existing ROI quad extractor on smaller boxes around the sliver candidates.

## Next Direction

The next branch needs a different local corner model, not another invocation of the same ROI trace:

- operate on the weak compact-run evidence inside the candidate area;
- infer four real boundary sides from run support or edge profiles;
- reject if side support is incomplete;
- decode only after geometry is plausible;
- keep the work bounded by bad-geometry exact decodes.
