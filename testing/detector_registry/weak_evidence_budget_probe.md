# Weak Evidence Budget Probe

Date: 2026-06-02

This tests whether the surviving weak-evidence ideas can fit the detector time
budget. These probes are standalone kernels on the CM5, not detector behavior.

Probe source:

```text
testing/weak_evidence_probe.rs
testing/weak_evidence_probe.c
```

CM5 binary:

```text
/var/lib/helios/eidos-opencv-neon/eidos/bin/weak_evidence_probe_aarch64
```

Primary outputs:

```text
/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_evidence_cost_20260523_034001/summary.csv
/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_evidence_cost_reuse_20260523_034230
/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_evidence_cost_reuse2_20260523_034349
/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_weak_summary_cost_20260523_035055
/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_weak_fixed_cost_20260523_035227
```

## Kernels Tested

| Kernel | Meaning |
| --- | --- |
| `multithreshold_bitpack` | full-res strong/medium/weak absolute-threshold bitplanes |
| `gradient_bitpack` | full-res simple edge bitplane |
| `integral_stats` | full-res integral sum + sumsq for local stats |
| `coarse4_weak_ccl` | 4x block average, weak-dark threshold, connected components |
| `tile16_weak_summary` | 16x16 weak tile counts with global histogram threshold |
| `tile16_fixed_weak_summary` | 16x16 weak tile counts with fixed weak threshold |

The first run allocated buffers inside each timed call. The later runs reuse
buffers, which is the fairer cost model.

## Optimized-Buffer Numbers

### 640x480 Hard Still: `n22`

```text
source=/var/lib/helios/eidos-opencv-neon/eidos/stills/n22_640x480.raw
```

| Kernel | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| multithreshold bitpack | 0.962ms | 0.959ms | 0.982ms | 0.988ms |
| gradient bitpack | 0.966ms | 0.963ms | 0.979ms | 0.993ms |
| integral stats | 1.292ms | 1.213ms | 1.631ms | 2.314ms |
| coarse4 weak CCL | 0.331ms | 0.328ms | 0.350ms | 0.373ms |
| tile16 weak summary | 0.888ms | 0.876ms | 0.913ms | 1.376ms |
| tile16 fixed weak summary | 0.662ms | 0.660ms | 0.680ms | 0.694ms |

### 1280x720 Hard Still: `c8`

```text
source=/var/lib/helios/eidos-opencv-neon/eidos/stills/c8_1280x720.raw
```

| Kernel | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| multithreshold bitpack | 2.566ms | 2.560ms | 2.600ms | 2.611ms |
| gradient bitpack | 3.134ms | 3.128ms | 3.152ms | 3.169ms |
| integral stats | 4.302ms | 4.248ms | 4.943ms | 5.026ms |
| coarse4 weak CCL | 0.970ms | 0.960ms | 1.003ms | 1.058ms |
| tile16 weak summary | 2.682ms | 2.680ms | 2.711ms | 2.716ms |
| tile16 fixed weak summary | 1.626ms | 1.625ms | 1.647ms | 1.659ms |

### 1280x800 Robot Video

```text
source=/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw
frames=2042
```

| Kernel | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| multithreshold bitpack | 2.627ms | 2.603ms | 2.859ms | 7.442ms |
| gradient bitpack | 3.779ms | 3.772ms | 3.929ms | 4.152ms |
| integral stats | 5.012ms | 4.920ms | 5.823ms | 6.314ms |
| coarse4 weak CCL | 2.144ms | 2.018ms | 3.504ms | 5.345ms |
| tile16 weak summary | 3.004ms | 2.998ms | 3.149ms | 3.586ms |
| tile16 fixed weak summary | 1.400ms | 1.379ms | 1.667ms | 1.958ms |

## Coverage Check

For the faster fixed tile-summary shape, target boxes were the detections
recovered by `minmax_stretch`.

```text
local_probe=/tmp/eidos_8ideas_rCQ0Tj/tile_fixed_overlap_summary.csv
```

| Case | Minmax Targets | Fixed Tile Hits | Candidate Components |
| --- | ---: | ---: | ---: |
| `n18` | 2 | 2 | 3 |
| `n22` | 8 | 8 | 1 |
| `n23` | 4 | 4 | 1 |
| `n24` | 2 | 2 | 1 |
| `n17` | 2 | 2 | 3 |
| `c8` | 2 | 2 | 8 |

`n25`, `n20`, and `cap017` had no minmax targets in this specific target set.

This is the best functional signal so far: it covers all minmax-recovered
targets in the sampled failures with a small number of tile components.

## Existing Detector-Flag Evidence

From the prior strategy sweep:

```text
/var/lib/helios/eidos-opencv-neon/eidos/metrics/evidence_strategy_sweep_fixed_20260523_031126/still_groups.csv
```

- Current `full-weak-runs` recovered none of the zero/decode failures and
  regressed `cap003`.
- Current `retry-frame-weak-if-no-quad` recovered none and created still tails:
  `cap003=7.718ms`, `c9=5.702ms`.
- Full minmax recovered the most dim failures but cost 2.780-9.011ms on sampled
  stills.

## Budget Call

Reject as standalone always-on stages:

- full-res multi-threshold bitpack
- full-res gradient bitpack
- full-res integral stats
- coarse4 weak CCL as a separate pass
- tile16 weak summary as a separate pass
- tile16 fixed weak summary as a separate pass

Reason: even after buffer reuse, standalone costs are millisecond-scale on
1280x800 robot frames. This cannot fit a sub-ms/p95-tight detector if bolted on
as another pass.

Still plausible only if integrated into existing work:

- emit fixed-tile weak counts while the current optimized mask pass is already
  reading pixels
- avoid a separate full-frame pass
- avoid full CCL on weak evidence
- use fixed small summaries per tile or per row band
- run tile CCL only over tiny tile occupancy, not full pixels

The measured numbers make the constraint sharper: the tile-summary signal works
functionally, but it cannot be a second pass. It must fuse weak evidence into the
existing mask kernel or it is not budget-realistic.

## Next Testable Shape

The only viable next experiment is a diagnostic added inside the existing
detector mask path:

```text
current mask pass
  + count fixed-threshold weak pixels/runs per 16x16 tile
  + no second image pass
  + no second full CCL
  + tile-level CCL / top fixed-count weak evidence boxes
```

Acceptance gate for that diagnostic:

- added robot P50 no more than about 0.1-0.2ms
- added robot P95 no more than about 0.2-0.3ms
- still coverage must explain `n18`, `n22`, `n23`, `n24`, and `n17`
- no new high-count regressions on sampled controls
