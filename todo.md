# Eidos: progress and what's left

Status as of 2026-10-02 (commit `dede412ec`, branch `image-ops-parity-checkpoint`, merged into `main`).

## Done

- **Backend coverage complete.** Every operation × format × axis cell in
  `docs/backend-coverage.csv` is either covered or a reviewed exception in
  `docs/backend-coverage-policy.csv` (0 missing, down from 800).
  - x86: 1,343 covered / 258 reviewed exceptions
  - NEON: 1,273 / 328 (verified under `qemu-aarch64-static`)
  - portable-simd (`wide`): 1,059 / 530
  - rayon: 1,392 / 209
- **Final optimization pass** (filter/mask, color/motion/draw, geometry/sampling/contour):
  - One shared Rayon scheduler in `eidos_frame::row_execution`: whole-row bands
    (~64 KiB, 4–16 per worker), backend tally once per task instead of per row,
    total-byte Auto gates (512 KiB) so small frames stay serial.
  - Parallel no longer slower than serial anywhere measured; large parallel wins
    (e.g. gaussian 7x7 1080p 783 → 216 µs, `resize_linear_double` 0.09–0.33 → 1.24–2.43 vs OpenCV).
  - Zero per-call heap allocations in every serial cell; parallel allocations limited to
    Rayon's own injector block (~1 per 63 calls).
  - Opt-in `Interpolation::LinearFixedPoint` (OpenCV `INTER_BITS`-style), proven against an
    independent OpenCV-table reference; default `Linear` unchanged and byte-identical.
  - New vector primitives: `I32x::gather_pairs`, `U8x::to_i32_bits`/`from_i32_bits`,
    tile transposes, byte casts.
  - Zhang-Suen skeleton dirty-row bug fixed (now checked against a textbook oracle);
    skeletonize runs on Rayon.
- CI replica (fmt, clippy, all feature combos, qemu NEON matrix) green on `f58831b66`.

## Final host benchmark (done 2026-10-02)

Run: `/run/media/sozo/25dc9f42-24e2-41ff-893a-14479e852b8d/eidos-bench-runs/host-20261002-final/`
(1,482 cells x 5 sizes x single/4-thread, heap counted). Report:
https://claude.ai/artifact/Um3jLnAezNx7RPgvFDsfPn

OpenCV-time / Eidos-time geomean (was = 2026-09-29):
- single-thread 1080p: 2.10 (was 1.91), Eidos faster in 1,403 / 1,482 cells
- 4-thread 1080p: 3.00 (was 2.40), 1,395 / 1,482
- 640x480 4-thread is the weakest: 2.45, OpenCV faster in 200 cells (Rayon hand-off cost)

## Still behind OpenCV (measured, explained)

- RGBA bilinear warps/remaps: f32 0.65–0.98, fixed-point 0.78–1.06 single-thread.
  The channel math dominates (byte-identical f32 contract costs ~5 ops/channel).
- RGBA `rotate_270` single-thread 0.84–1.05 (IPP transposes in cache; tiling variants lost).
- Light ops at 640x480 on 4 threads (threshold, channel_swap, R8 half resizes, nearest
  remap): Rayon's ~7 µs call hand-off vs OpenCV's ~1 µs pool. Needs a different executor.
- `local_min`/`local_max` radius 2 (~0.8), `fill_holes` (~0.85), bilateral at 640 (0.92).

## Last: helios (CM5) — waiting on power fix

- [ ] Do not load helios until its PSU is fixed.
- [ ] Then: CM5 benchmark (`scripts/bench-myra-opencv5-cm5.py`) and NEON timing.
- [ ] Settle the "kept scalar until timed on CM5 hardware" policy rows (NEON Lab,
      NEON 3-byte fill threshold, highlight spread kernel, `gather_pairs`, fixed-point
      bilinear lanes, flip/rotate tiles, 5x5 binomial rows, band executor gates on aarch64).

## Styx follow-up

- [ ] Once Styx `dev` is pushed with `1964e9c` (`CpuAccess`, `FrameLease::cpu_access()`), run
      `cargo update -p styx-core-rs`. Then reduce `cpu_readable` in `crates/frame/src/validation/mod.rs`
      to `frame.can_read_planes()`, dropping the `plane_data` probe fallback.
- [ ] Consider honouring `CpuAccess::Uncached` (readable but slow): copy once before multi-pass ops.

## Optional cleanups

- [x] Remove unused public `sparse_apply_mask_row(_with_backend)` in eidos-frame.
- [x] Audit superseded hand-written eidos-frame kernels.
- [x] Narrow op-level policy rows that the ledger flags as partly stale (178 warnings).
- [x] Check `I16x::mul_high_unsigned` lowering on AVX2 (measured 1.8x slower than signed+fix).
