# Tag detection performance model

This model predicts how fast tag detection runs on a given CPU and clock. It comes from one measured CPU, a Raspberry Pi CM5 (Cortex-A76), swept over clock speed and backend.

## Method

- Board: CM5, Cortex-A76, 2026-10-30, Eidos dev `1782dc68`. Other camera and vision services were stopped for the runs.
- Clock: pinned with the cpufreq `userspace` governor on policy0 to 1.5, 2.0 and 2.4 GHz. 1.5 GHz is this board's lowest step.
- Workload: `aruco_video_staged --track` on the first 600 frames of the 1280x800 recorded test video `7d7ca24f`, AprilTag 36h11, one thread (no `rayon`). One `--track` run times both modes:
  - the full staged search on every frame;
  - the tracked detector (windows around predicted tags, with a full search every N frames).
- Builds: static aarch64-musl, `target-cpu=cortex-a76`.
  - **neon**: `--features neon,simd`.
  - **scalar**: no Eidos SIMD features.
- Caveat on the scalar build: NEON is part of the aarch64 base ISA, so the compiler still auto-vectorises it. "scalar" therefore means without Eidos's hand-written NEON kernels, not "no SIMD at all".
- Repeats: two rounds per cell, interleaved (scalar, neon, scalar, neon). The runs agree within 1%. CPU temperature stayed at 38-41 °C, so there was no throttling.

## Measured

Milliseconds per frame, mean of the two runs.

| Clock (GHz) | Build | Full search p50 / p99 | Tracked mode p50 / p99 | Mask / quads / decode p50 |
|---|---|---|---|---|
| 1.5 | neon   | 1.204 / 1.518 | 0.669 / 1.467 | 0.431 / 0.593 / 0.116 |
| 1.5 | scalar | 1.427 / 1.723 | 0.762 / 1.688 | 0.655 / 0.592 / 0.116 |
| 2.0 | neon   | 0.917 / 1.143 | 0.508 / 1.125 | 0.327 / 0.447 / 0.095 |
| 2.0 | scalar | 1.086 / 1.327 | 0.579 / 1.286 | 0.495 / 0.446 / 0.095 |
| 2.4 | neon   | 0.772 / 0.978 | 0.430 / 0.954 | 0.274 / 0.371 / 0.083 |
| 2.4 | scalar | 0.919 / 1.125 | 0.494 / 1.083 | 0.415 / 0.376 / 0.085 |

## Model

Across 1.5-2.4 GHz the time scales as 1/clock to within about 3%. A frame therefore costs a fixed number of cycles:

```
ms per frame ≈ C / (f_GHz × k)
```

- `f_GHz` is the clock.
- `k` is the core's throughput per clock relative to the A76 on this workload (A76 = 1).
- `C` is in millions of A76 cycles:

| Build | Full p50 | Full p99 | Tracked p50 | Tracked p99 |
|---|---|---|---|---|
| neon   | 1.83 | 2.30 | 1.02 | 2.25 |
| scalar | 2.17 | 2.60 | 1.16 | 2.55 |

- The NEON kernels save about 16% of a full search. The whole saving is in the mask stage, which drops from 0.66 to 0.43 Mcycles. Quads and decode are scalar in both builds, and they are now the largest share.
- The tracked mode's p99 is set by its full-search frames.
- For another resolution, scale the mask term by pixel count. Quads and decode follow the image's edge content and the number of tags.

## Applied to other cores

The `k` values below are **estimates** for this branchy integer workload. Measurements on each board replace them.

| Core (SoC) | Clock (GHz) | k (estimate) | Full p50 / p99 (ms) | Tracked p50 (ms) |
|---|---|---|---|---|
| A76 (CM5, RK3588S) | 2.4 | 1.0 | 0.77 / 0.96 | 0.43 |
| A72 (RK3576 big cores) | 2.2 | ~0.65 | ~1.3 / ~1.6 | ~0.7 |
| A55 (RK3566) | 1.8-2.0 | ~0.45 | ~2.0-2.3 / ~2.6-2.8 | ~1.1-1.3 |
| A53 (RK3562) | 2.0 | ~0.4 | ~2.3 / ~2.9 | ~1.3 |
| A53 | 1.5 | ~0.4 | ~3.1 / ~3.8 | ~1.7 |
| C908 with RVV (K230D) | 1.6 | ~0.4 | ~2.9 / ~3.6 | ~1.6 |
| A7 (RV1106G2), armv7 | ~1.2 | ~0.3 | ~5.1 (NEON) / ~6.0 (scalar) | ~2.8-3.2 |

- The A55 and A53 rows assume the A76 NEON kernels. Variants of the LK window kernels and the Hamming distances written for the in-order cores (`eidos_frame::arm_core`: picked from the MIDR, no knob) are written but not yet run on a board; time them there against the A76 kernels (`QEMU_CPU=cortex-a55` selects them under qemu for tests).
- The C908 row assumes the RVV kernels cover the mask as NEON does on the A76.
- The A7 row assumes the armv7 NEON kernels cover the mask; that backend is in progress.

By this model, tag detection alone at 1280x800 fits a 120 fps frame (8.33 ms) on every core listed. The A7 is the tightest at about 60-70% of the frame.

The live map and dense depth are not included here. A sweep of tags together with the live map follows the front-end change.

## Reproducing on another board

`k` for a board is the A76 cycle count `C` divided by the board's measured cycles per frame (`ms × f_GHz`). One command gives the per-frame milliseconds and the clock to compute it from; a CI controller can run it unattended and read the JSON (fields in `docs/benchmark-bundle-schema.md`).

Build on the host, with the revision recorded and the backend for the board (`neon,simd` on aarch64, `rvv` on RISC-V; none for the scalar row):

```
EIDOS_GIT_REV=$(git rev-parse --short=12 HEAD) cargo build --release -p eidos-benches \
    --bin aruco_video_staged --features neon,simd --target aarch64-unknown-linux-musl
```

Run it on the board, on one core with the clock pinned, on the first 600 frames of the recording:

```
taskset -c 3 ./aruco_video_staged --video recording_7d7ca24f_1280x800_gray.raw \
    --width 1280 --height 800 --frames 600 --track --summary-json result.json
```

Then, from `result.json`:

- `timing_ms.pipeline.p50` and `.p99` are the full-search row of the tables above, and `timing_ms.mask`, `quads` and `decode` their stage columns.
- `track[0].timing_ms.all.p50` and `.p99` are the tracked-mode row.
- `k = C / (f_GHz × ms)`, with `C` from the table for the build (for example 1.83 for neon, full p50) and `f_GHz` from `cpufreq` (`start_khz / 1e6`; use a pinned clock, and check `end_khz` matches).
- `backends`, `target`, `cpu_model` and `eidos_rev` identify the build and board.
