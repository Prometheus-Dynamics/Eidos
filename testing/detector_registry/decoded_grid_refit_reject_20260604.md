# Decoded grid refit reject - 2026-06-04

Diagnostic binary:

- path: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_decoded_grid_refit_neon_20260604_codex_v78`
- sha256: `d834128cf00f874a285a61dc12947e29b68deabde6d8add285536d4ff1464676`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v78_cap002_decoded_grid_refit_probe_20260604_codex`

The diagnostic added an opt-in `--weak-rescue-decoded-grid-refit` path after
weak-rescue decode and before weak-rescue filtering. It tried to refit bad
decoded weak-rescue quads using the decoded marker grid for that ID/rotation as
the scoring objective, then required a same-ID direct-grid decode before
accepting the refit.

cap002 results:

| Case | Total | Detections | Refit rows |
| --- | ---: | ---: | ---: |
| base | `13892us` | 24 | none |
| refit, min improve 4.00 | `19440us` | 24 | `26/1` accepted |
| refit, min improve 1.00 | `18694us` | 24 | `26/2` accepted |
| refit, min improve 0.00 | `19513us` | 24 | `26/2` accepted |
| refit, min improve 0.00, search 24 | `19487us` | 24 | `26/2` accepted |

Final IDs did not change. The missing cap002 IDs remained
`0;3;4;6;7;10`.

Important finding: the bad missing-ID quads already have strong payload/grid
scores, so payload-grid score is the wrong objective for corner quality here.
For the known bad full weak-rescue candidates:

- ID `3`: grid score `105.768`, max angle error `38.873deg`
- ID `4`: grid score `94.407`, max angle error `49.739deg`
- ID `6`: grid score `107.679`, max angle error `20.505deg`
- ID `7`: grid score `101.296`, max angle error `34.526deg`
- ID `10`: grid score `99.767`, max angle error `11.781deg`

Rejected because it increases cap002 latency by roughly 4.8-5.6ms and recovers
nothing. The source implementation was removed after measurement so it does not
become another hidden fallback.

Next useful direction: corner/edge geometry must be optimized against boundary
alignment or local mask/edge evidence, not against decoded payload bits alone.
