# Profile-guided builds and codegen settings

Profile-guided optimisation (PGO) builds the detector twice. The first build
counts how often each branch and block runs on representative frames. The
second build uses those counts to lay out code, choose inlining and order
branches. Eidos is a library, so the consuming application does the final
build. This page has the measured gains, what the codegen settings are worth,
the instruction-cache footprint, and the recipe a consumer follows.

## Summary

- **PGO cuts the tag detector by about 5.5% of retired instructions on
  aarch64 (NEON build), and by 6 to 12% of estimated cycles.** The detections
  are bit-identical on every held-out frame. Quads and decode, the branchy
  scalar stages, gain the most.
- **The profile has to come from the consumer's own build.** It is keyed by
  symbol names that carry each crate's build hash. A profile from Eidos's
  workspace applied to a build with other crate hashes leaves most functions
  unmatched and keeps about a third of the gain.
- **Keep the release profile as it is:** fat LTO and one codegen unit. Without
  LTO, a frame retires 9% more instructions. `panic = "abort"` is worth about
  1%, but the Daedalus plugin boundary catches panics, so it stays `unwind`.
  `target-cpu` is worth 5 to 7% of estimated cycles on the in-order cores
  (A55, A53) and about 1% on the A76.
- **Instruction cache:** one full search touches about 90-100 KB of code. 99%
  of its instructions sit in about 33-45 KB, a little over the 32 KB I-cache
  of an A53 or A55. Each stage on its own fits.
- **BOLT is not usable on this machine**: `llvm-bolt` is not installed, and
  rustup does not ship it.

## How it was measured

No board ran. There are three signals, all on the same held-out frames:

- **Retired instructions under qemu-user.** These come from a `-d exec,nochain,in_asm`
  trace and are deterministic, so the same binary gives the same count. They
  were taken for the aarch64 (`-cpu cortex-a76`, and `cortex-a55`, which picks
  the in-order kernel variants) and riscv64 (`rv64,v=true,vlen=128`) builds.
- **llvm-mca cycle estimates.** The executed basic blocks holding 97% of the
  instructions are weighted by how often they ran. Each block's
  steady-state cycles come from the `cortex-a76` (Neoverse N1 model),
  `cortex-a55` and `cortex-a53` models. Branch mispredictions and cache misses
  are not in these estimates, and those are where PGO's layout changes help
  most.
- **x86.** `perf stat` instructions, and wall time and per-stage cycles from
  `tag_compare_bench --stage-metrics`, on one pinned core.

The training and evaluation frames are disjoint:

- **Training:** every 8th frame of NAPA's 1920x1080 corpus, plus slices of its
  1280x720, 640x480 range and 4K corpora, the real 1920x1080 set, the gate set,
  two locus sets, and the first 1000 frames of the 1280x800 recording
  (`7d7ca24f`) in full, search and tracked mode. Two 640x360 flying-tag
  sequences are added in tracked mode.
- **Evaluation:** the frames halfway between the training frames of the
  1080p and 720p corpora, plus groups never trained on: real 1280x720, the
  1080p range corpus, the brown-conrady AprilGrid set and the 4K range corpus.
  The recording's frames 1200-2041 are used in full, search and tracked mode.

The build is `tag_compare_bench`, the shipping tracked detector's default,
static `aarch64-unknown-linux-musl`, built with the workspace release profile
(fat LTO, `codegen-units = 1`).

## PGO: measured

Retired instructions, PGO build against the same build without a profile.
Every row's detections are identical to the base build's.

| Build (qemu CPU) | 1080p corpus | 1080p range (unseen) | Recording, tracked | All held-out frames |
| --- | ---: | ---: | ---: | ---: |
| aarch64 `neon,simd` (A76) | -4.8% | -7.2% | -7.2% | -5.5% |
| aarch64 `neon,simd` (A55 kernels) | -4.0% | -7.0% | -6.2% | -4.7% |
| aarch64 portable scalar (A76) | -1.9% | -2.8% | -3.3% | -2.1% |
| x86_64 portable scalar | -1.0% | -2.9% | -2.8% | -1.5% |
| riscv64 `rvv` (VLEN 128) | -3.0% | -2.4% | -2.1% | -2.7% |

The NEON rows use the profile trained on A76 and A55 together
(`--cpu cortex-a76 --cpu cortex-a55`). Each held-out entry gains between
4.2% and 7.2% (A76) and between 3.5% and 7.0% (A55 kernels). A profile
trained on the A76 alone gives the same A76 numbers (-5.6%) and slightly less
on the A55 kernels (-4.4%).

llvm-mca estimated cycles, NEON build, held-out 1080p corpus and the recording
in tracked mode:

| Model | 1080p corpus | Recording, tracked | Quads (1080p) | Decode and refine (1080p) |
| --- | ---: | ---: | ---: | ---: |
| cortex-a76 | -6.1% | -9.2% | -4.2% | -6.4% |
| cortex-a55 (A55 kernels) | -8.3% | -12.0% | -2.7% | -10.7% |
| cortex-a53 (A55 kernels) | -8.0% | -11.2% | -3.6% | -9.3% |

- **Where it comes from.** Inlining and branch layout follow the profile.
  - The per-frame `EidosError` drop glue all but disappears (4.8 M to 0.1 M
    instructions over the 1080p frames).
  - Frame format checks (`FourCc::layout_info`) retire 16% fewer.
  - The contour tracer's inner chain (`trace_chain`) retires 14% fewer.
- **Per-frame I-cache lines.** The PGO build touches about 9% fewer per frame
  (median 98.5 to 89.3 KB at 1080p). The set holding 99% of instructions is
  unchanged.
- **What lost.**
  - Some functions took in more inlined code and retire more themselves: corner
    refinement's `refine_pass_timed` and the decode grid sampler roughly double,
    and `lobe_pass` is +8%. The decode and refine group as a whole is still
    -1.5% at 1080p.
  - The A55 quads gain is smaller than the A76's.
  - On x86 the per-stage cycles are noisy on this shared machine. In the run
    before the fix below, the decode stage's cycles rose 15% at an unchanged
    instruction count (min of 5 runs). That number is not usable either way.

### The column-sum loop

The first PGO builds of the portable scalar path got much slower: +57% retired
instructions on aarch64 and +54% on x86. The cause was one loop. The adaptive
threshold's column-sum update (`add_sub_strided_rows_u16` and its add-only and
subtract-only siblings) was an indexed loop over the row:

- the plain release build auto-vectorised it;
- under `-Cprofile-use` it stayed scalar, at about 14 times the instructions.

Turning off profile-guided size optimisation (`-Cllvm-args=-pgso=false`) only
recovered a fifth of the loss.

- **The fix.** The loop now runs in fixed blocks of 32 sums, then blocks of 8,
  with one bounds check per block. That shape vectorises (SLP) whatever the
  profile says.
- **Effect without a profile.** The portable builds also gain: -0.9% (x86) and
  -0.3% (aarch64) of retired instructions. The aarch64 4K range rows are the
  one exception, at +0.6%.
- **Backend builds keep the indexed loop.** Builds with a column-sum kernel
  (`neon`, `x86`, `rvv`) keep it for the under-16 remainder their kernel
  leaves. Blocks there cost +0.1% to +0.4%.
- **Blocks of 8 or 16 alone** made the plain x86 build 5.7% or 1.9% slower on
  4K, so they were not kept.

## Codegen settings

Each setting is measured against the workspace release profile (fat LTO,
`codegen-units = 1`, `panic = "unwind"`, no `target-cpu`), on the NEON build.
Instructions are retired instructions over all held-out frames. Cycles are
llvm-mca estimates on the held-out 1080p corpus and the tracked recording.

| Setting | Instructions | Est. cycles A76 | Est. cycles A55 | Est. cycles A53 | Keep |
| --- | ---: | ---: | ---: | ---: | --- |
| `lto = "off"`, 16 codegen units | +9.1% | | | | no: fat LTO stays |
| `lto = "thin"` | +0.1% | -0.6% / -0.9% | | | no gain over fat |
| `codegen-units = 16` (fat LTO) | +0.4% | | | | no: 1 stays |
| `panic = "abort"` | -1.4% | -0.8% / -0.7% | -1.2% / -0.9%¹ | | no: see below |
| `-Ctarget-cpu=cortex-a76` | +0.8% | -1.0% / -0.1% | | | optional, A76-only builds |
| `-Ctarget-cpu=cortex-a55` | -0.8%² | | -7.0% / -5.4% | | yes, for A55 builds |
| `-Ctarget-cpu=cortex-a53` | -0.7%² | | | -6.4% / -5.0% | yes, for A53 builds |
| PGO (A76 + A55 profile) | -5.5% | -6.1% / -9.2% | -8.3% / -12.0% | -8.0% / -11.2% | yes, see recipe |
| PGO with `-Ctarget-cpu=cortex-a76` | -6.0%³ | | | | yes |
| PGO with `-Ctarget-cpu=cortex-a55` | -5.8%³ (A55 kernels) | | | | yes |

¹ Measured with the A76 kernels, against the base build on the same kernels.
² Measured with the A55 kernels.
³ Against the same `target-cpu` build without a profile. Against the plain
base build, the A55 combination is -6.6%.

- **`panic = "abort"`.** Every panic path becomes a plain abort, which saves
  about 1%. The Daedalus plugin host catches panics at the plugin boundary, so a
  plugin build must keep `unwind`. A standalone binary that never catches a
  panic can take it.
- **`target-cpu`.**
  - It changes the instruction count a little (A76: +0.8%). Its gain is in
    scheduling for the in-order cores, which is why the A55 and A53 estimates
    move and the A76's barely does.
  - A build for a single core class should set it. A build for mixed cores
    should leave it out.
  - The NEON kernels pick their in-order variants at run time from the CPU,
    whatever `target-cpu` says.
- **LTO and codegen units.** The workspace release profile stays as it is.
  Profiles of dependency crates do not reach a consumer's build, so a consumer
  sets these in its own workspace.

## Instruction-cache footprint

Measured from the qemu trace. Each frame's executed blocks are mapped to 64 B
lines, on the NEON build with the A76 kernels:

| | Lines touched | Lines holding 90% | Lines holding 99% |
| --- | ---: | ---: | ---: |
| 1080p corpus, one full search (median / p90) | 98.5 / 106 KB | 8.8 / 13.5 KB | 34.5 / 41.5 KB |
| 4K range corpus, one full search (median) | 81 KB | 2.1 KB | 11.4 KB |
| Recording, one tracked frame (median / p90) | 95.7 / 103 KB | 9.8 / 11.8 KB | 39.1 / 43.8 KB |

By stage, over the whole 1080p run, using the lines that hold 99% of each
stage's instructions:

| Stage | Lines holding 99% | Lines touched |
| --- | ---: | ---: |
| Mask and levels | 5.0 KB | 15.9 KB |
| Quads | 8.3 KB | 19.2 KB |
| Decode and refine | 24.4 KB | 53.9 KB |
| Other (tracking, plan, harness) | 14.4 KB | 93.6 KB |

- **Each stage fits a 32 KB I-cache.** Decode and refine is the largest at
  24 KB. The stages run one after another, so a frame refills the cache about
  once per stage.
- **The capacity cost per frame is small.** Lines touched less often are
  first-touch misses. That is roughly 1500 lines × 10-20 cycles, about 20 to
  30 thousand cycles. Against 5 to 10 million cycles per frame on an A55,
  that is well under 1%.
- **Perfect packing would save little.** The instructions themselves need
  35 KB for 99% at 1080p, where 64 B lines need 43 KB.
- **Monomorphisation is not the problem.**
  - The Eidos crates hold about 280 KB of the bench's 700 KB of code.
  - The only duplicated generic on the detector path is
    `radius3_row_bits_into_runs` (`<1>` and `<2>`, 8 KB together), and only
    `<1>` runs per frame.
  - PGO inlines more and does not shrink the 99% set.

Nothing was shrunk. No change found here cuts the working set without costing
instructions.

## Consumer recipe

The profile only fits a build with the same crate graph as the one it was
recorded from. That means the same sources, features, lockfile, toolchain and
flags. The symbol names in it carry each crate's build hash. Cargo leaves
`RUSTFLAGS` out of that hash, so the instrumented build and the PGO build
match.

A product workspace that builds the plugin (see
[daedalus.md](daedalus.md#shipping-the-plugin-from-a-product-workspace)) records
its own profile:

1. **Instrumented build.** Run the same `cargo build` as the release, with
   `RUSTFLAGS="-Cprofile-generate=/path/profraw"` added. Use one directory per
   run, for example:

   ```sh
   RUSTFLAGS="-Cprofile-generate=$PWD/pgo/raw" cargo build --release \
       --target aarch64-unknown-linux-gnu -p my-engine -p my-product-eidos-plugin --features neon,simd
   ```

2. **Training run.** Run the engine with the instrumented plugin on recorded
   frames that look like production. The frames should cover full search and
   tracked mode, and noisy, textured and many-tag scenes. The run can be on the
   board or under `qemu-aarch64`.
   - The profile is written when the process exits normally. A process killed
     by a signal writes nothing.
   - On a big.LITTLE or A55-class product, train on both core classes. The
     NEON code picks its in-order variants from the core it runs on, and code
     no training run reaches is optimised as cold.
3. **Merge.** Use the toolchain's own `llvm-profdata`, because the raw format
   follows rustc's LLVM:

   ```sh
   rustup component add llvm-tools
   $(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/llvm-profdata \
       merge -o pgo/eidos.profdata pgo/raw/*.profraw
   ```

   A system `llvm-profdata` is too old if its major version is below rustc's
   LLVM (`rustc -vV`). Here the system has 22 and rustc has 23.
4. **PGO build.** Run the same command with
   `RUSTFLAGS="-Cprofile-use=$PWD/pgo/eidos.profdata"` and any `target-cpu`.
   Record the profile again after a toolchain, lockfile or Eidos update.
   - A stale profile does not change behaviour; it only loses gain.
   - `-Cllvm-args=-pgo-warn-missing-function` lists the functions it no
     longer covers.

Applying Eidos's own profile instead does not carry over. On a build whose
Eidos crates had other hashes (one extra feature), 14 420 functions had no
profile data and the gain fell from -5.5% to -2.1% of instructions.

### Eidos's own profile and bench binary

`scripts/pgo-bench.sh` does all four steps for `tag_compare_bench`. It is
how the numbers above were made, and it gives a quick A/B for a code change:

```sh
scripts/pgo-bench.sh --target aarch64-unknown-linux-musl --features graph,neon,simd \
    --cpu cortex-a76 --cpu cortex-a55 --train train.txt --out pgo-a64 --base
```

- `train.txt` lists one run per line: `RAW WIDTH HEIGHT MODE [FRAMES]`.
- The script writes `pgo-a64/eidos.profdata`, the PGO-built
  `pgo-a64/tag_compare_bench` and, with `--base`, the same build without the
  profile.
- Training for a foreign target runs under `qemu-<arch>-static`.
- **riscv64 musl.** The target links `libgcc_s`, which rust-lld cannot find
  there. Use a C linker that has it (for example `zig cc -target
  riscv64-linux-musl`). That linker must accept rustc's `-u
  __llvm_profile_runtime` argument (pass it on as `-Wl,-u,...`).

## BOLT

BOLT (post-link layout from a profile) would be the next step after PGO for
the I-cache numbers above. It was not tried:

- **The tool is missing.** `llvm-bolt` is not on this machine, and rustup's
  `llvm-tools` does not include it.
- **What it would take.**
  - Install LLVM's BOLT (the distribution's `llvm-bolt` package, or a source
    build of LLVM with `-DLLVM_ENABLE_PROJECTS=bolt`).
  - Link with `-Wl,--emit-relocs`.
  - Collect a profile with `llvm-bolt -instrument`. On AArch64, instrumentation
    mode needs no branch-record hardware and can also run under qemu-user.
- **riscv64 is not ready.** BOLT's RISC-V support is still experimental.
