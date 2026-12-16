# Core classes

The NEON kernels distinguish two classes of Arm core, not individual chips
(`eidos_frame::arm_core::CoreClass`):

| Class | Cores | Kernels |
| --- | --- | --- |
| `OutOfOrder` | Cortex-A72, A76 and up, every core not known, every non-Arm target | the default kernels |
| `InOrder` | Cortex-A53, A55 (small in-order dual-issue cores) | the op's in-order variant where it has one, else the default |

## Selection

- The class is read once from the CPU's `MIDR_EL1` (kernel-emulated `mrs`,
  else `/proc/cpuinfo`) and cached (`arm_core()`, `core_class()`). A probe
  that could not read is retried with a backoff capped at 8 s, and meanwhile
  the class is `OutOfOrder`.
- An unknown core takes the default kernels. There is no measure-at-setup
  selection and no knob: the CPU decides.
- Dot products (`sdot`/`udot`, Armv8.2) are a separate runtime probe
  (`dotprod()`): the A55 has them, the A53 and A72 do not.
- A kernel with an in-order variant branches on `in_order()` at its dispatch
  point and keeps the variant next to the default. Today that is one op, the
  run quad tracer's neighbour codes (`contour/src/run_outer_contours/neon.rs`,
  in-order only: on the A76 model the scalar codes are as fast). Every other
  in-order cell runs the default kernel.
- On a big.LITTLE part (RK3588S, A733: A76 + A55) the class is the class of
  the core the first call ran on. Eidos runs on one pinned core, so that is
  the core it keeps.

## The override (tests and benches only)

`with_core_class(class, dotprod, || ...)` forces the class on the calling
thread for the length of the closure, and hides dot products unless `dotprod`
(it never shows dot products the CPU lacks). It nests and is undone on return
and on a panic. Tests use it to run every class's kernels on one machine and
check them against scalar (contour's `crate::accel::conform_in_order(op,
dotprod, check)` records the result as the `inorder` variant); benches use it
to time both variants on one core. Production code
never calls it.

## Matrix column

`neon64[inorder]` (and `neon64+dotprod[inorder]` for dot product variants) is
the in-order class's column, through the shared registry's
`Kernel::with_core("inorder")`. Every op with a default NEON kernel has a cell
there (`scripts/accel_inventory.py totals` prints the row):

- **own variant**: a `[[family.variants]]` entry with `variant = "inorder"`;
  its test forces the class (`conform_in_order`);
- **default kernel, assessed**: the op is in its family's `inorder_shared`
  list; the models found no variant that pays, so the default kernel is the
  class's kernel too. Its evidence comes from the in-order lanes of
  `scripts/ci-accel.sh` (`a53`, `a55`: qemu with the core's MIDR, every
  crate's tests, `ACCEL_CORE_CLASS` tagging each NEON64 record as the
  `inorder` variant's);
- **gap**: not assessed yet. Since 2026-11-11 there are none: the one own
  variant is the run quad tracer's, and every other op is `inorder_shared`
  (see "Every remaining op").

## Assessment without a board

No in-order board is on hand, so a variant is judged on models:
`llvm-mca` with the `cortex-a55` and `cortex-a53` scheduling models against
`cortex-a76` on each kernel's hot loop, plus qemu instruction counts. A
variant is kept only where the in-order models say it pays; where one version
is as good or better on both classes, it replaces the default instead.
Every in-order variant is written, untested on board.

### Ranking (2026-11-11)

Method: an aarch64 `neon,simd` release build of every NEON crate (no LTO,
line tables, `--emit=asm`); every innermost loop with no calls and at least
40% vector instructions, attributed to the source file most of its
instructions come from (`.loc`), fed to `llvm-mca` (LLVM 22) for
`cortex-a55`, `cortex-a53` and `cortex-a76`. The stall share is
`1 - resource bound / cycles per iteration`, summed over a file's loops: the
part of a loop's time the core spends waiting on latency rather than on
issue ports, so the ceiling a reschedule (more independent work in flight,
loads a step ahead) could take back. It is a ceiling, not a prediction: loops
whose order is fixed by exactness (the unfused f32 sums) or by a true
recurrence (distance transforms, run joins) cannot take it. Tools:
`$S/core-class/mca_rank.py`, `loopdump.py`, `labmca.py`.

The 25 NEON kernel files with the highest Cortex-A55 stall share:

| # | File | Ops | A55 | A53 | A76 |
| ---: | --- | --- | ---: | ---: | ---: |
| 1 | `features/src/pyramid/neon.rs` | feature_pyramid | 0.71 | 0.78 | 0.50 |
| 2 | `filter/src/convolution/f32_vector.rs` | (shared helper) | 0.71 | 0.69 | 0.58 |
| 3 | `filter/src/clahe/neon.rs` | apply_lut, clahe, clahe_64bin, contrast_stretch (+12) | 0.70 | 0.79 | 0.04 |
| 4 | `aruco/src/detect/decode_quad/grid_neon.rs` | (shared helper) | 0.69 | 0.80 | 0.46 |
| 5 | `depth/src/sweep/mod.rs` | census_transform, plane_sweep, sgm_aggregate | 0.69 | 0.77 | 0.21 |
| 6 | `contour/src/run_outer_contours/neon.rs` | run_quad_tracer | 0.68 | 0.83 | 0.07 |
| 7 | `frame/src/pixels/neon_draw.rs` | (shared helper) | 0.66 | 0.75 | 0.64 |
| 8 | `mask/src/filters/neon.rs` | apply_sparse, clear_border, distance_transform, distance_transform_chessboard (+14) | 0.65 | 0.77 | 0.14 |
| 9 | `sampling/src/luma_sampling/neon.rs` | sample_cell_grid_direct, sample_grid, sample_grid_direct, sample_homography_grid_direct (+2) | 0.65 | 0.74 | 0.19 |
| 10 | `features/src/distance/neon.rs` | match | 0.64 | 0.68 | 0.03 |
| 11 | `motion/src/background/baseline/average_variance/vector.rs` | (shared helper) | 0.63 | 0.69 | 0.17 |
| 12 | `draw/src/pixels/vector.rs` | (shared helper) | 0.61 | 0.72 | 0.48 |
| 13 | `frame/src/vector/neon.rs` | vector_layer | 0.60 | 0.68 | 0.07 |
| 14 | `frame/src/vector/mod.rs` | (shared helper) | 0.59 | 0.65 | 0.17 |
| 15 | `motion/src/lanes/mod.rs` | absolute_difference, difference, heat_map_fade, highlight_motion (+5) | 0.58 | 0.65 | 0.10 |
| 16 | `frame/src/row_kernels/simd.rs` | (shared helper) | 0.58 | 0.77 | 0.06 |
| 17 | `mask/src/threshold/baseline/neon_impl/gaussian_hysteresis.rs` | threshold_adaptive_gaussian | 0.58 | 0.75 | 0.53 |
| 18 | `filter/src/blur/recursive_gaussian_vector.rs` | (shared helper) | 0.56 | 0.74 | 0.26 |
| 19 | `filter/src/blur/baseline/neon.rs` | blur_box, blur_gaussian, blur_median, blur_median_radius2 (+5) | 0.55 | 0.71 | 0.10 |
| 20 | `filter/src/convolution/int3x3_vector.rs` | (shared helper) | 0.55 | 0.53 | 0.43 |
| 21 | `filter/src/lanes.rs` | (shared helper) | 0.55 | 0.74 | 0.03 |
| 22 | `mask/src/threshold/baseline/neon_impl/compact_core.rs` | (shared helper) | 0.55 | 0.67 | 0.34 |
| 23 | `frame/src/pixels/neon_impl/overlay_median.rs` | overlay_frame_replace | 0.53 | 0.66 | 0.46 |
| 24 | `features/src/orb/neon.rs` | brief, orb | 0.52 | 0.59 | 0.20 |
| 25 | `mask/src/threshold/baseline/neon_impl/foreground_helpers.rs` | (shared helper) | 0.52 | 0.66 | 0.32 |

What the models say in general: the in-order cores lose most where a
step's loads feed its arithmetic directly and the next step's loads sit
behind its store (the compiler will not move loads above a store it cannot
prove apart). The scheduling model alone barely helps: the pyramid row built
with `-C target-cpu=cortex-a55` gained 59 -> 56 cycles on the A55 model.
Restructuring the source so two steps' loads come before either step's
stores helped every core class where it applied, so those become the one
default kernel rather than an in-order variant.

### Results

| Op | Change | A55 | A53 | A76 | Kept |
| --- | --- | --- | --- | --- | --- |
| `features.feature_pyramid` (resize rows) | two planned blocks a step, both loads first | 59 -> 50.5 | 75 -> 57 | 31.1 -> 16.5 | default (all classes) |
| `features.feature_pyramid` | four blocks a step (lab) | 59 -> 46 | 75 -> 46 | 31.1 -> 16.5 | no: two blocks is within 10% on A55 and simpler |
| `sampling.sample_remap` (nearest, Clamp) | eight samples a step, `vld2` points, lane moves not a stack copy | 56 -> 42.5 | 68 -> 58 | 22.2 -> 20.6 | default (all classes) |
| `sampling.sample_remap` (nearest, Constant / Transparent) | the same, outside lanes by one select | 71-78 -> 49.5 | 99-108 -> 72.5 | 29-31.9 -> 23.2 | default (all classes) |
| `motion` pair lanes (`absolute_difference` and the other pair ops) | two registers a step, both loads before either store | 134 -> 124 | 162 -> 150 | 44.2 -> 41.1 (per two registers) | no: 4-8% for a trait change |
| `motion` pair lanes | two registers a step, each load-apply-store as before | no change | no change | no change | no: the second step's loads stayed behind the first store |
| `mask` distance transforms (raster scans: `distance_transform`, `_cityblock`, `_chessboard`, the L2 forms' first dimension) | two registers a step: both in-register scans first, the carry kept in a vector (`dup` from a lane, not through a general register) | 45 / 44 -> 29 / 28 | 89 / 92 -> 53.5 / 55 | 20.2 / 45.0 -> 9.1 / 9.1 (forward / backward, per 16 bytes) | default (all classes) |

Cycles are llvm-mca cycles per iteration of the hot loop, normalised to the
old loop's work (8 pyramid outputs, 4 remap samples, 16 distance bytes). The
kept changes are integer and bit-identical to scalar (the existing NEON-against-scalar tests
cover every route and tail) and are written, untested on board.

### The first in-order variants, re-modelled (2026-11-11)

The variants written before the models existed (LK windows, Hamming, the
row SAD sums) were built with their kernels out of line and modelled against
their defaults. Each was as fast or faster on all three models, so each
became the one default kernel and its `in_order()` branch and the old
default were deleted (the ops are now `inorder_shared`). Cycles per 16
loaded bytes for Hamming and SAD, per eight-lane chunk for LK:

| Op | Kernel | A55 default -> variant | A53 | A76 | Outcome |
| --- | --- | --- | --- | --- | --- |
| `features.match` | 32-byte rows (eight rows a step) | 9.25 -> 6.69 | 9.75 -> 6.06 | 2.26 -> 2.26 | variant is the default |
| `features.match` | top two (one `maxv` per eight rows) | 8.75 -> 7.25 | 10.0 -> 7.0 | 2.02 -> 1.95 | variant is the default |
| `features.match` | other widths (two byte accumulators, no byte-array copy) | 7.0 -> 5.25 | 13.0 -> 6.75 | 2.52 -> 1.77 | variant is the default |
| `features.match` | other widths, `udot` widening (A55) | 5.25 -> 5.25 | n/a | n/a | deleted: the same loop as `uadalp` |
| `motion.sparse_lucas_kanade` | pixel interpolation | 28-35.5 -> 18.5-24.5 | tracks A55 | 9.6-12.1 -> 8.3-9.3 | variant is the default |
| `motion.sparse_lucas_kanade` | derivative interpolation | 11-15 -> 6.1-9.25 | tracks A55 | 2.8-4.3 -> 2.3-2.6 | variant is the default |
| `motion.sparse_lucas_kanade` | residual window | 19.7-22.3 -> 13.3-16.3 | tracks A55 | 6.7-8.1 -> 5.7-6.4 | variant is the default |
| `motion.sparse_lucas_kanade` | Gram sums | 7.0 -> 6.25 | tracks A55 | 3.02 -> 3.02 | variant is the default |
| `motion.sparse_lucas_kanade` | two dot products | 5.0 -> 4.0 | tracks A55 | 1.68 -> 1.51 | variant is the default |
| `motion.sparse_lucas_kanade` | absolute sum | 10.0 -> 6.5 | tracks A55 | 5.03 -> 2.03 | variant is the default |
| `frame.luma_difference_rows` (row SAD, `luma_fill_threshold` dispatch) | contiguous rows (`uabd` + `uadalp`, one reduction a row) | 16.0 -> 4.75 | 25.0 -> 4.75 | 5.1 -> 1.51 | variant is the default |
| `frame.luma_difference_rows` | two-byte pixel rows (even bytes) | 14.0 -> 4.38 | 16.5 -> 4.00 | 4.05 -> 1.63 | variant is the default |
| `frame.luma_difference_rows` | `udot` against ones (A55) | 4.75 -> 4.75 | n/a | n/a | deleted: no gain over `uadalp` |

The LK ranges span the window sizes' loop shapes. The SAD defaults' figures
come from the lab copy of the old kernel (`$S/core-class/lab/src/sad.rs`).
The Armv7 build keeps the old per-16-byte SAD form (its `vpadalq_u16` and
`vaddvq_u32` are not in the Armv7 shim). `arm_core::in_order_dotprod()` lost
its last callers with the `udot` forms and was removed. All are integer
kernels, bit-identical to scalar, written, untested on board.

### Every remaining op (2026-11-11)

After the restructures above, every op with a default NEON kernel and no
change of its own was assessed per family (`inorder_shared` in
`docs/accel/eidos-ops.toml` names each op, with the reason as a comment).
Method, on the same asm build as the ranking:

- each innermost loop was modelled once as it is and once as two copies of
  its body on fresh registers, interleaved instruction by instruction (what an
  in-order schedule of two independent steps issues): llvm-mca cycles of the
  pair over two against one body is the most a "two steps, loads first"
  restructure could take back (`$S/core-class/interleave.py`; loops too large
  to rename without spilling are left out). The **ceiling** below is
  `1 - pair / (2 * one)` summed over a family's loops;
- the model is optimistic. Against the three restructures measured in tree it
  realised 0.63 (pyramid), 0.66 (remap) and 0.37 (motion pair lanes) of its
  modelled gain, so a ceiling under about 15% is under 10% in practice, and
  a streaming body (one load, a few lane ops, one store) realises the low
  end: the pair lanes modelled 20% and gave 4-8%;
- each family's top loops were then read: loops carried through ordered
  float sums (fixed by the bit-exact contract), true recurrences and scalar
  exit chains cannot be restructured; LLVM's vectorized scalar remainders
  (the 16-lane `data[2 * x]` gathers after a NEON prefix, which never reach
  16 elements) inflate several ceilings and were discounted.

| Family | Shared ops | Ceiling A55 / A53 / A76 | Verdict | Why |
| --- | ---: | --- | --- | --- |
| `aruco.decode` | 2 | 20% / 19% / 17% | order fixed (exactness) | corner refinement's lobe sums are ordered float sums (fp-carried, fixed by the bit-exact contract); the decode's NEON bilinear cell loop is 13 cycles on the A55 model with a 3-cycle ceiling |
| `calibration.pnp` | 2 | n/a | order fixed (exactness) | the normal equations and robust cost are ordered f64 sums checked bit-exact against scalar (`robust_cost_matches_scalar_exactly`) |
| `color.conversions` | 28 | 3% / 14% / 4% | model ceiling small | two-step ceiling 3% A55 / 15% A53 / 6% A76 on the kernel loops: the per-pixel conversion bodies already carry enough independent lanes, and the stats folds are ordered |
| `contour.analysis` | 3 | 18% / 27% / -9% | order fixed (exactness) | perimeter, area and Douglas-Peucker distances are ordered float sums (fp-carried) |
| `contour.tracing` | 8 | n/a | recurrence / scalar control | border following is a walk: each step's neighbour scan starts from the previous step's position; the vector part is a neighbour code per step |
| `depth.fill` | 1 | n/a | recurrence / scalar control | the plane fill advances along the scanline with each pixel's result feeding the next (A55 model 5.0 cycles per 16 bytes on the NEON loop, against 2.1 on the A76, with no independent step to interleave) |
| `depth.filters` | 6 | 12% / 33% / 11% | model ceiling small | two-step ceiling 17% A55 / 8% A76 on the NEON loops (stereo block cost rows); realised fraction 0.4-0.7 puts it under 10% |
| `depth.sweep` | 3 | 9% / 28% / 6% | recurrence / scalar control | SGM aggregation is a path recurrence (int-carried minimum along the scanline); census and the plane sweep cost rows have a 9% A55 ceiling |
| `detectors.tracked` | 1 | 13% / 30% / 18% | already multi-step | the tracked window masks run the threshold compact cores, already four blocks a step with all loads first; ceiling 13% A55 |
| `draw.overlays` | 14 | 24% / 30% / 8% | model ceiling small | kernel-loop ceiling 23% A55 / 21% A76, but its top loops are LLVM's vectorized scalar remainders of the stride-2 luma rows (under 16 elements, never run) and one-load-one-store streaming bodies, the shape whose two-step form realised 4-8% (motion pair lanes) |
| `estimation.solver` | 1 | 11% / 23% / -1% | order fixed (exactness) | the Schur elimination accumulates ordered f64 sums; ceiling 11% A55 and -1% A76 |
| `features.detect` | 8 | 21% / 31% / 6% | order fixed (exactness) | corner_subpix and the Shi-Tomasi/Harris column sums are ordered float sums; FAST, ORB and BRIEF kernel loops have a 20% A55 ceiling on short gather-bound bodies (realised under 10%) |
| `filter.adjustments` | 16 | 21% / 34% / 19% | model ceiling small | ceiling 20% A55; the top loop (tile maps, contrast stretch) is bound by the exact `fdiv` per lane, which an in-order core cannot hide either, and the rest are streaming LUT and blend bodies |
| `filter.blur` | 9 | 18% / 33% / 10% | recurrence / scalar control | box and median rows carry running column sums (int-carried) along the row; the remaining streaming rows have a 22% A55 / 4% A76 ceiling, the motion-pair-lane shape |
| `filter.convolution` | 2 | 25% / 36% / 37% | order fixed (exactness) | the f32 convolution's taps are an ordered scalar sum per pixel (fp-carried, unfused for the bit-exact contract) |
| `filter.edges` | 9 | 18% / 32% / 2% | model ceiling small | ceiling 19% A55 / 1% A76 on streaming gradient rows, the motion-pair-lane shape |
| `filter.pyramid` | 1 | n/a | model ceiling small | the 2x2 downsample row is 10-13 cycles per 16 bytes on the A55 model against 2.8-5.7 on the A76, bound by its widening adds, not by a chain an extra step would hide |
| `frame.row_kernels` | 8 | 24% / 30% / 8% | model ceiling small | kernel-loop ceiling 22% A55, inflated by LLVM's never-run stride-2 remainders; the NEON rows are one-load-one-store streaming bodies (the SAD rows were the exception and changed) |
| `frame.vector_layer` | 1 | 18% / 23% / 5% | model ceiling small | the generic vector layer's own loops have an 18% A55 / 5% A76 ceiling; its users' loops are assessed with their families |
| `geometry.resample` | 19 | 30% / 37% / 6% | model ceiling small | ceiling 30% A55, but the top loops are compiler-vectorized scalar gathers (the dynamic-factor nearest rows) and bounds-checked fall-through loops with stack reloads, not NEON kernels; the NEON half rows (`vld2`/`vld3` + store) are streaming |
| `mapping.guided` | 2 | 23% / 28% / 22% | order fixed (exactness) | the template window sums and the alignment's normal equations are ordered float sums (fp-carried) |
| `mask.components` | 5 | 1% / 22% / 20% | recurrence / scalar control | run-length labelling and component statistics follow run links (int-carried); ceiling 1% A55 |
| `mask.filters` | 18 | 33% / 41% / 15% | recurrence / scalar control | flood fill, border clear, hole fill and skeleton steps are run-extent searches with an early exit per register (a scalar exit chain) or neighbour recurrences; the distance transforms' raster scans changed (Results above) |
| `mask.ops` | 8 | 19% / 22% / 6% | model ceiling small | ceiling 19% A55 / 6% A76 on streaming arithmetic and morphology rows |
| `mask.threshold` | 13 | 13% / 29% / 18% | already multi-step | the adaptive threshold cores (compact runs, bitmasks) already take four blocks a step with all loads first; ceiling 13% A55 |
| `motion.flow` | 3 | 18% / 35% / 2% | model ceiling small | ceiling 12% A55 on the dense block matching and LK driver rows |
| `motion.pixels` | 10 | 21% / 33% / 5% | model ceiling small | measured: the two-step pair lanes realised 134 -> 124 (A55), 4-8% (logged above) |
| `reconstruction.tsdf` | 3 | 12% / 29% / 1% | model ceiling small | ceiling 12% A55 / 1% A76; integration and ray casting are per-voxel f32 bodies with branches |
| `sampling.grid` | 7 | 25% / 34% / 5% | model ceiling small | with the nearest remap rows changed, the remaining grid samplers' loops have a ceiling under 25% A55 on bilinear bodies that already interleave four taps |
| `scratch.bitset` | 1 | n/a | recurrence / scalar control | the bitset row scans stop at the first set word (a scalar exit chain); there is no step to overlap |

## Daedalus registry gaps (not changed here)

Two soft gaps in the pinned `daedalus_accel` (rev 5a1404c) shape the column;
Daedalus is frozen for this lane, so they are noted rather than fixed:

- `Op::could_use` cannot name a core column: it answers per backend and
  extension set, so "this op could take an in-order variant" is not
  expressible, and the in-order gaps are plain `Status::Gap` cells with a
  shared reason (`IN_ORDER_GAP`).
- There is no status for "this column runs the shared kernel". An
  `inorder_shared` cell is emitted as `Kernel::implemented(...)
  .with_core("inorder")` naming the default kernel's source and test, so it
  needs evidence of its own: the `a53`/`a55` lanes of `scripts/ci-accel.sh`
  run the default kernel's tests under the core's MIDR and tag the records.
