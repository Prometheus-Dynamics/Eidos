# Fastedge Hybrid Seedrun ROI Checkpoint - 2026-06-07

This checkpoint captures the current mask-to-ROI front end for the AprilTag16h5
still-image work. The reviewed visual output is the colored ROI region sheet:

`hybrid_seedrun_s160_split2stripe_cap20_h56_g3_p16_w128p112c08_colored_roi_regions_sheet.png`

The ROI logic is `hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08`; the
`split2stripe` suffix only changes how the mask/count stage is scheduled on the
CM5. It does not change the emitted ROI boxes.

## Current Mode

`tilecc_hybrid_seedrun_s160_split2stripe_cap20_h56_g3_p16_w128p112c08_fused`

Pipeline through ROI:

1. Build fastedge evidence from two overlapping 32x32 local-background grids.
2. Reduce mask evidence into 8x8 tile hit counts.
3. Connected-component active tiles with `count >= 24`.
4. Reject extreme aspect-ratio components.
5. Emit tight padded boxes for moderate components.
6. For oversized merged components, find stronger internal seed runs with
   `count >= 56`, require seed support, grow a few tiles, and emit smaller
   seed boxes instead of the whole blob.
7. Allow weak-but-real components only when they have enough support, a strong
   max tile, and pass the area cap.

## Quality

Full 78-frame oracle score:

| metric | value |
|---|---:|
| frames | 78 |
| tags_total | 1339 |
| tags_covered90 | 1338 |
| tag_misses90 | 1 |
| oracle_single_roi_misses90 | 1 |
| precision | 0.3573089792 |
| recall | 0.9997102122 |
| IoU | 0.3572719752 |
| F1 | 0.5264559819 |
| avg_roi_count | 28.4487 |
| max_roi_count | 90 |

The remaining quality issue is not recall; it is extra ROI area/noise in a few
frames. Visually, the current colored sheet is close enough to be a viable
handoff to candidate extraction.

## CM5 Timing

Fresh CM5 run, not x86:

- host: `root@172.31.250.1`
- arch: `aarch64`
- frames: 78
- repeats: 300
- main CPU: `--pin-cpu 3`
- grid worker CPU: `GRID_WORKER_CPU=2`
- scheduler: `chrt -f 50`
- memory: `--mlock`
- artifact: `cm5_local78_hybrid_seedrun_s160_split2stripe_mask_roi_timing.csv`

| stage | avg | p50 | p90 | p95 | p99 | max |
|---|---:|---:|---:|---:|---:|---:|
| mask counts | 0.206 ms | 0.142 ms | 0.339 ms | 0.367 ms | 0.479 ms | 1.008 ms |
| ROI regions | 0.063 ms | 0.047 ms | 0.108 ms | 0.133 ms | 0.235 ms | 0.290 ms |
| mask + ROI total | 0.269 ms | 0.181 ms | 0.445 ms | 0.511 ms | 0.622 ms | 1.166 ms |

This means the front end through ROI is roughly 0.51 ms p95 on CM5 for the
current 78-frame suite.

## Next Work

The next pipeline stage should consume these ROI boxes directly:

1. Restrict quad/candidate extraction to these ROI boxes.
2. Decode/refine only candidates produced inside the ROI boxes.
3. Add CM5 stage timing for `mask`, `roi`, `candidate/quad`, `decode/refine`,
   and final `total`.
4. Compare full detector quality against the current accepted/golden behavior.

