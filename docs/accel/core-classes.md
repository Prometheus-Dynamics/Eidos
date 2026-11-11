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
  (`dotprod()`): the A55 has them, the A53 and A72 do not. A variant that uses
  them asks `in_order_dotprod()`.
- Kernels branch on `in_order()` / `in_order_dotprod()` at their dispatch
  point; the in-order variant lives next to the default (for example
  `features/src/distance/inorder.rs`, `motion/src/flow/lucas_kanade/inorder.rs`,
  `frame/src/pixels/neon_sad.rs`).
- On a big.LITTLE part (RK3588S, A733: A76 + A55) the class is the class of
  the core the first call ran on. Eidos runs on one pinned core, so that is
  the core it keeps.

## The override (tests and benches only)

`with_core_class(class, dotprod, || ...)` forces the class on the calling
thread for the length of the closure, and hides dot products unless `dotprod`
(it never shows dot products the CPU lacks). It nests and is undone on return
and on a panic. Tests use it to run every class's kernels on one machine and
check them against scalar (`crate::accel::conform_in_order(op, dotprod, check)`
in frame, features, motion and contour records the result as the `inorder`
variant); benches use it to time both variants on one core. Production code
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
- **gap**: not assessed yet.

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

Cycles are llvm-mca cycles per iteration of the hot loop, normalised to the
old loop's work (8 pyramid outputs, 4 remap samples). Both kept changes are
integer and bit-identical to scalar (the existing NEON-against-scalar tests
cover every route and tail) and are written, untested on board.
