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
