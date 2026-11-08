# Eidos without `std`

The Eidos operation crates build as `no_std` + `alloc`. An application
without an operating system (a microcontroller, a bare-metal AArch64 image)
uses them as it would with `std`: the same op types, the same catalog, Styx
`FrameLease`s for frames. It provides a global allocator and a panic
handler, nothing else.

Styx's own `no_std` frame path is described in Styx's `docs/portability.md`;
Eidos builds on it.

## What builds without `std`

Every crate below has a `std` feature, on by default. Without it the crate is
`#![no_std]` with `extern crate alloc`.

| Crate | Without `std` | Features (besides `std`) |
|---|---|---|
| `eidos-core` | values, errors, metrics, the operation catalog and its derives, and the shims: `math`, `sync`, `time`, `x86_feature_detected!` | `critical-section`, `metrics`, `labels`; `serde` implies `std` |
| `eidos-macros` | a proc macro (runs on the host); its generated code is `no_std`-clean | |
| `eidos-frame` | validation, allocation (owned and in caller memory), pixel access, row kernels, the vector layer | `simd`, `neon`, `x86`; `rayon` implies `std` |
| `eidos-scratch` | named scratch regions | `neon`, `x86` |
| `eidos-sampling` | grid and patch sampling | `simd`, `neon`, `x86`; `rayon` |
| `eidos-filter` | every filter op | `simd`, `neon`, `x86`, `metrics`; `rayon` |
| `eidos-color` | conversions, adjustments, Bayer, masks, histograms and statistics | `simd`, `neon`, `x86`, `metrics`; `rayon` |
| `eidos-geometry` | resize, rotate, flip, crop, remap, warps | `simd`, `neon`, `x86`, `metrics`; `rayon` |
| `eidos-mask` | thresholds, morphology, distance transform, components, runs | `simd`, `neon`, `x86`, `metrics`, the CCL diagnostics; `rayon` |
| `eidos-contour` | tracing, simplification, hulls, analysis, candidates | `simd`, `neon`, `x86`, `metrics`; `rayon` |
| `eidos-draw` | primitives, text, contours, components, label and heat maps, overlays | `simd`, `neon`, `x86`; `rayon`; `aruco` (marker and tag-pose drawing) implies `std` |
| `eidos-features` | FAST, good features, sub-pixel corners, ORB, BRIEF, matching | `simd`, `neon`, `x86`, `metrics` |
| `eidos-motion` | differences, backgrounds, heat map, trail, highlight, regions, scene change, flow | `simd`, `neon`, `x86`, `metrics`; `rayon` |
| `eidos-calibration` | residuals, homography, Rodrigues, SO(3)/SE(3) maps | `serde` implies `std` |
| `eidos-estimation` | factor graphs, sparse least squares, bundle adjustment, pose graphs | `serde` implies `std` |
| `eidos-depth` | plane-sweep depth, SGM, depth consistency, rectified SGBM and BM | |
| `eidos-reconstruction` | TSDF volume, integration, marching cubes, raycasting, PLY and web export | none |
| `eidos` (facade) | re-exports the crates above | `critical-section`, `simd`, `neon`, `x86`, `metrics`, ...; `aruco`, `detectors`, `temporal`, `io`, `daedalus`, `rayon`, `serde` imply `std` |

`std` is in `default` everywhere, and in the facade so are `aruco`,
`detectors`, `temporal` and `io`, so an ordinary dependency builds exactly
as before. For `no_std`, turn the defaults off:

```toml
[dependencies]
eidos = { version = "1", default-features = false }
# or the op crates directly:
eidos-filter = { version = "1", default-features = false, features = ["simd"] }
```

The SIMD defaults are unchanged: `simd`, `neon` and `x86` are opt-in with or
without `std`.

## What the application provides

A `#[global_allocator]` and a `#[panic_handler]`. Nothing else is required:
no platform hooks, no clock, no initialization call. The smoke crate's
firmware image (`crates/nostd-smoke/src/bin/firmware.rs`) is a complete
example: a bump allocator over a static array, a panic handler that spins,
and an entry point that runs the op set.

## Optional hooks

- **Clock.** Stage timings and metrics use `eidos_core::time::Instant`. With
  `std` it is `std::time::Instant`. Without it, it reads the platform clock
  the application gave Styx (`eidos_core::time::set_platform_clock`, which
  is Styx's `styx_core::buffer::set_platform_clock`: a function returning
  monotonic nanoseconds). With no clock set every timing is zero. Timings are
  diagnostics; no op reads the clock for its result.
- **`critical-section`.** Without `std`, Eidos's locks (once-cells, the few
  global tables, `eidos_core::thread_local!`) are spin locks over atomics.
  On a target without compare-and-swap (ARMv6-M, RISC-V without `a`), enable
  the `critical-section` feature (on `eidos-core`, or the facade): atomics,
  `Arc` and the locks then go through the platform's critical section, and
  the application links a `critical-section` implementation (as Styx
  requires there).

## Shared state without `std`

`eidos_core::sync` gives every crate one answer per build: `Arc` and `Weak`,
every atomic width plus `AtomicPtr`, `fence` and `compiler_fence` (core's
with `std`; Styx's `portable-atomic` types without it), `Mutex` and
`OnceLock` (std's, or spin-lock versions with std's API), and
`thread_local!` (std's, or one global value behind a spin lock). Without
`std` there are no threads: a "thread-local" is one value for the program,
and its `with` closure must not reach the same key again.

## SIMD selection

- With `std`, the x86 backends are chosen at run time
  (`is_x86_feature_detected!`, cached), as before.
- Without `std`, the choice is made at compile time from the target's
  features (`cfg!(target_feature = "avx2")`, ...): build with
  `-C target-feature=+avx2` or `-C target-cpu=...` to get the AVX2 kernels.
  `eidos_core::x86_feature_detected!` answers either way.
- NEON is the AArch64 baseline, so `neon` selects the NEON kernels on every
  AArch64 target, with or without `std`.
- On 32-bit ARM Linux (`armv7-unknown-linux-musleabihf`, Cortex-A7 class)
  the same `neon` feature selects the armv7 NEON kernels, chosen at run time:
  `eidos_frame::armv7::available()` reads `HWCAP_NEON` once and caches it,
  and that bit alone decides (the `backend-test-override` feature, for the
  CI fallback lanes only, adds `EIDOS_ARMV7_NEON=0` to keep them off). They are inline asm
  (the toolchain has no stable 32-bit NEON intrinsics); single precision
  runs on VFP, since ARMv7 NEON flushes subnormals. Bare-metal ARM targets
  (`thumbv7em-none-eabihf`) stay scalar with `neon` on. Link with `rust-lld`
  (`-C linker=rust-lld -C linker-flavor=ld.lld`); `scripts/qemu-arm.sh` runs
  the tests under qemu-user.
- On riscv64 Linux (`riscv64gc-unknown-linux-musl`) the `rvv` feature
  selects the RVV 1.0 kernels, chosen at run time:
  `eidos_frame::rvv::available()` reads the `V` bit of `AT_HWCAP` once and
  caches it. They are inline asm inside `.option arch, +v` (the toolchain
  has no RVV intrinsics) and run at any VLEN from 128 on. The vector layer's
  registers are 32 bytes in memory with one asm block per primitive; hot rows
  are strip-mined loops of their own. `scripts/qemu-riscv64.sh` runs the
  tests under qemu-user (`RVV_QEMU_CPU` picks the VLEN, or `v=false`).
  Every crate on the vector layer forwards `rvv`, and `rvv` implies the
  crate's `simd` (as AArch64 builds pair `neon` with `simd`), so without V
  the vector-layer routes fall back to `wide`.
- AArch64 Linux test binaries (`aarch64-unknown-linux-musl`) run natively on
  an aarch64 test board through `tools/ci/aarch64-native.sh`, which takes
  `cargo test` arguments in place of `cargo test --target ...`. It builds
  with `--no-run`, then in one ssh session takes the board's lock, unpacks
  the binaries and the data they read into a staging dir, runs each one from
  its package dir inside a chroot that mirrors the host paths (so
  `env!("CARGO_MANIFEST_DIR")` fixtures resolve as under qemu), pinned to
  the configured CPUs with a per-binary timeout (`tools/ci/runpin.rs`), and
  removes the staging dir. The board (ssh destination, staging dir, CPUs,
  lock) comes from a config file outside the repo (`EIDOS_NATIVE_CONFIG`).
  Without a config, an unreachable board, a lock not had in time or a
  session that breaks off, it runs the same binaries under
  `qemu-aarch64-static` and says why. `EIDOS_AARCH64_RUNNER=qemu` forces
  qemu. The ARMv7, in-order AArch64 (`-cpu cortex-a53/a55`) and RVV lanes
  stay on qemu.
- The vector layer inlines into the kernels the same way in both builds
  (`scripts/check-inlined-intrinsics.sh`).

## Float math: what can differ in the last bit

Without `std`, the float methods `core` lacks come from
`eidos_core::math::Float`, which is Styx's `styx_core::math::Float` over
`libm`, under std's names. With `std` the inherent methods run, unchanged.

- **Exact** (bit for bit the same as std): `sqrt`, `floor`, `ceil`, `round`,
  `round_ties_even`, `trunc`, `fract`, `mul_add`, `rem_euclid`,
  `div_euclid`, `powi`; and `abs`, `min`, `max`, `clamp`, `signum`,
  `copysign`, `recip` (core methods).
- **Within 1 ulp** (`tanh` 3): `exp`, `exp2`, `ln`, `ln_1p`, `log2`, `log10`,
  `powf`, `cbrt`, `hypot`, `sin`, `cos`, `tan`, `sin_cos`, `asin`, `acos`,
  `atan`, `atan2`, `tanh`.

Every op whose output depends only on exact math is byte-identical without
`std`. The ops that build tables or values from transcendental math can
differ by one quantization level:

| Op | Math |
|---|---|
| `filter.gamma` | `powf` |
| `filter.log_intensity` | `ln` / `ln_1p` |
| `filter.bilateral` | `exp` (range and space weights) |
| `filter.recursive_gaussian` | `exp` (coefficients) |
| `filter.gradient`, `filter.non_max_suppression` | `atan2` (orientation) |
| `color.rgb_to_lab`, `color.lab_to_rgb` | `powf` (sRGB transfer), `cbrt` |
| `color.rgb_to_luv`, `color.luv_to_rgb` | `powf` (sRGB transfer), `cbrt` |
| `geometry` Lanczos3 resize, warps and remaps | `sin_cos` (tap weights) |
| `calibration` Rodrigues rotation | `sin`, `cos` |
| motion flow planning | `atan2` (no image output) |

The smoke test (`crates/nostd-smoke`) checks this: every other output's
digest is the same in the `std` and `no_std` builds, and the outputs above
are compared with the `std` build's recorded outputs within **one level per
byte** and **4 ulp per `f64`** (relative to the value's magnitude). With
`std` they must match exactly.

## Environment knobs

`eidos-mask` reads tuning knobs from the environment (`FASTEDGE_*`, the
`EIDOS_RUN_SUPPORT_*`, `EIDOS_ISOLATED_*` and `EIDOS_LOW_CONTRAST_*` cell
filters, `EIDOS_MASK_ROW_LABEL_GEOMETRY_EVENTS`; one helper,
`crates/mask/src/env_knob.rs`), and `eidos-contour` one
(`CONTOUR_COMPACT_SPARSE_CLEAR`). With `std` they are read as before.
Without `std` there is no environment: every knob takes its default, which
is what an unset variable gives with `std`. They are experiment switches;
nothing an application needs is behind one.

## Frames in caller memory

Frames are Styx `FrameLease`s in both builds.

- **In.** `FrameLease::from_region` over a `MemoryRegion` reads the caller's
  buffer in place: `MemoryRegion::from_static` (flash, a `static`) or
  `from_raw` (DMA memory, with `RegionHooks` for cache maintenance and
  release). Such frames are read-only.
- **Out.** `eidos_frame::frame_in_region(fourcc, width, height, region)`
  and `mask_in_region(width, height, region)` build an op's output over a
  writable region (`MemoryRegion::from_static_mut` or `from_raw_mut`), in
  the layout `eidos_frame::allocate` gives (rows packed, planes one after
  another; `region_frame_bytes` is the size). Pass it as the op's output:
  the op keeps a frame of the right format and size, so it writes the
  caller's buffer directly, with no copy and no allocation for the pixels.
  Writes end (Styx's `RegionHooks::end_cpu_write`) when the frame is
  shared, dropped or `finish_cpu_write` is called.

```rust
use eidos_core::{FourCc, MemoryRegion};

let mut out = [0u8; 64 * 48];
// SAFETY: `out` outlives the frame, and nothing else touches it meanwhile.
let region = unsafe { MemoryRegion::from_raw_mut(out.as_mut_ptr(), out.len(), ()) };
let mut dst = eidos_frame::frame_in_region(FourCc::R8, 64, 48, region)?;
// ... op.apply(FrameToFrameArgs { src: &src, dst: &mut dst })?;
drop(dst); // `out` now holds the result
```

**Uncached frames.** Styx reports how fast the CPU reads a frame
(`FrameLease::cpu_access`): `Cached` for host memory and cached dma-bufs (a
soft ISP's dma-heap leases), `Uncached` for a buffer mapped uncached or
write-combined (Rockchip rkisp leases), `None` for one the CPU cannot read,
which validation refuses (`FrameNotReadable`). A consumer that reads a frame
more than once copies an uncached one first: `eidos_frame::ResidentLuma`
copies the luma plane once per frame into a host buffer it keeps (one
sequential pass of wide loads, 128 bytes a step on NEON64; the platform
memcpy otherwise), keeping the source's stride, and hands back the frame
itself for every other access, with no copy. For a frame still being
written (`FrameLease::progress`), `begin` and `copy_rows` copy the rows as
they become final. The live nodes stage what they read many times:
the tracked group's stages and `calibration.camera` the searched level (L1),
`mapping.live_map` the frame and its pyramid levels. `dense.map` reads the
frame once, halving it into its own buffer, so it reads in place. On x86 the
copy of a 1280x800 frame takes about 23 us and the check on a cached frame
about 7 ns; the gain on uncached memory is written, untested on board.

**Borrowed luma.** A host that holds a frame it does not own (a Daedalus
`FrameView` or `SharedFrame` plane, a DMA buffer it mapped) can read the
luma in place with `eidos_frame::BorrowedLuma`, with no copy and no
allocation. `BorrowedLuma::new(fourcc, bytes, width, height, stride)` checks
the plane: GREY or R8, or the Y plane of NV12, NV21, I420 and YV12 (one byte
a pixel); `stride >= width`; and `bytes` covers `(height - 1) * stride +
width` (the last row need not be padded). `BorrowedLuma::from_raw_parts` is
the `unsafe` form for foreign memory: the caller promises the bytes stay
valid, readable and unwritten for the view's lifetime, and a null pointer is
refused. The view gives `row`, `rows`, `pixel` and `data`, which the row
kernels and the detectors' grey-image types read. Nothing in it is `std`,
so it builds without `std` too.

```rust
use eidos_core::FourCc;
use eidos_frame::BorrowedLuma;

// `plane` is the Y plane of a host frame: 1280 pixels a row, 32 bytes of
// padding after each row, read in place.
let luma = BorrowedLuma::new(FourCc::NV12, plane, 1280, 800, 1312)?;
let first = luma.row(0).expect("row 0");
```

Styx's own `FrameLease` cannot borrow caller memory: its external backings
are `'static` and `external_backing_handle` hands out an owning `Arc`. So a
view stays a view; a detector that takes `&FrameLease` needs an owned frame
or a `MemoryRegion` the caller keeps alive (above).

**Aliasing.** Ops that check whether their input and output may overlap ask
Styx (`FrameLease::may_alias`), which compares the host memory both frames
occupy: owned and pooled buffers, and region frames (`MemoryRegion` reports
its range). Region frames therefore pair with owned frames and with each
other like any frames; overlapping ones are refused. An external backing
that does not report its memory (`ExternalBacking::host_spans`, default
none; e.g. device memory) paired with an owned frame is still
`AliasUnknown`, which those ops refuse.

## What stays `std`-only

- `eidos-aruco`, `eidos-detectors` and `eidos-temporal` (it depends on
  aruco): the detectors.
- `eidos-io`: files and reports.
- `eidos-daedalus` and `eidos-daedalus-plugin`: the Daedalus nodes.
- `eidos-benches`, `tools/fastedge-env` and `examples`.
- `rayon` on every crate: it implies `std`. Without it rows run serially.
- `eidos-draw`'s `aruco` feature (marker and tag-pose drawing) and the
  facade's `aruco`, `detectors`, `temporal`, `io` and `daedalus` features
  imply `std`.

`eidos-test-fixtures` builds without `std` too (feature `std`, on by
default) so the op crates' host tests can run their `no_std` paths.

## Proven targets

`scripts/check-nostd.sh` (part of the CI replica) checks, for every crate
in the table:

- `thumbv7em-none-eabihf` (Cortex-M4F/M7) and `aarch64-unknown-none`: clippy
  with `-D warnings` for scalar, `simd`, and `simd,neon,x86`, and a linked
  release firmware image (`eidos-nostd-smoke`, feature `firmware`), so every
  symbol (libm, compiler builtins) resolves;
- `riscv32imc-unknown-none-elf` (no compare-and-swap): clippy with
  `critical-section`;
- the host: every op crate's tests built without `std` (a guard fails the
  run if anything in the build turns an Eidos crate's or Styx's `std` on),
  scalar and `x86,simd`; and the smoke op set without `std` (scalar,
  `x86,simd`) and with `std`, against the same digests and references.

The NEON paths without `std` run under qemu
(`aarch64-unknown-linux-musl`, `--no-default-features --features neon` and
`simd,neon`) for core, scratch, frame and the smoke op set.
