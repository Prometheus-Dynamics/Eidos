# Plugin link order

The plugin library's code is resident in 64 KB pieces, not 4 KB pages. A
fault maps the whole 64 KB around it (`fault_around_bytes`), and the kernel
reads executable files in 64 KB folios. On a CM5 (aarch64, erofs root,
`read_ahead_kb` 128) every run of resident plugin pages starts on a 64 KB
boundary and is a multiple of 16 pages.

Measured on a CM5 with a 36h11 tracked tag graph:

- **Today's layout.** The linker lays the code out by crate and codegen order,
  so the hot path is spread across the whole library.
  - The 380 KB frame path is spread over about 60 windows of 64 KB.
  - Load, registration and plan build touch about 100 of the 163 windows.
  - So 6.3 MB of the 10.4 MB RX segment is resident after startup.
  - 3.1 MB stays resident while the graph runs: after an `MADV_PAGEOUT` of
    the segment, only 49 windows came back.
- **What it costs.**
  - These pages are clean file pages, so the kernel can drop them, but they
    count in RSS and PSS.
  - The 380 KB of `.rela.dyn` (16 219 `R_AARCH64_RELATIVE`) is read once at
    load.
  - The 328 KB of `.data.rel.ro` the relocations write is the only part that
    is dirty, and ordering does not change it.

Two link options fix most of the clean part.

| | default link | ordered, `pack-relative-relocs` |
|---|---:|---:|
| frame-path code (376 KB) | 58 windows (3.7 MB) | 7 windows (448 KB) |
| setup code (1.2 MB) | 74 windows | 21 windows |
| `.rela.dyn` | 298 KB | 0.5 KB (+ 3.9 KB `.relr.dyn`) |
| library file | 14.26 MB | 13.96 MB |

The table is for `crates/daedalus-plugin/aarch64.order` applied to an
aarch64 `eidos-daedalus-plugin` (neon, simd, fat LTO), linked by lld. It was
measured on the dev-line Rust-ABI plugin, which carried every node; the
`next` loader plugin's node table is empty today (TODO A7), so the numbers
apply again once it carries the frame path. The
order file holds 343 frame-path functions (395 KB) and 667 setup functions
(1.1 MB). That build is older than the order file and had no GPU code,
so 90 % of the entries were in it. Expected on the board: about 6.3 → 2.1 MB
resident after startup and about 3.1 → 0.9 MB while the graph runs, all of
it clean. Private_Dirty is unchanged.

## The recipe

- **lld.** `-fuse-ld=lld`; GNU ld has no `--symbol-ordering-file`.
- **`-Wl,-z,pack-relative-relocs`.** Relative relocations as `DT_RELR`.
  - The loader must support it: glibc 2.36 or newer (the CM5 image has 2.41),
    or musl 1.2.4 or newer.
  - On an older glibc the library fails to load (`GLIBC_ABI_DT_RELR` not
    found), so leave the flag out there.
- **`tools/link-order/link.py` as the target's linker.**
  - It runs the real driver (`EIDOS_LINK_ORDER_CC`) with cargo's arguments.
  - For the plugin library only, it adds `--symbol-ordering-file` resolved
    from `EIDOS_LINK_ORDER` (the order file) against the link's own objects,
    plus `--no-warn-symbol-ordering`.
  - It needs `llvm-nm` on `PATH` (or `EIDOS_LINK_ORDER_NM`).
- **The order file, `crates/daedalus-plugin/aarch64.order`.**
  - It lists the frame path first, then setup.
  - It holds demangled names without crate disambiguators, because the
    mangled names (v0 or legacy) change with every build's metadata.

In a product workspace that builds its own plugin library
([The loader plugin](daedalus.md#the-loader-plugin)),
copy `tools/link-order/link.py` and the order file next to the leaf crate.
Then set, in the workspace's `.cargo/config.toml`:

```toml
[target.aarch64-unknown-linux-gnu]
linker = "crates/eidos-plugin/link-order/link.py"
rustflags = ["-C", "link-arg=-fuse-ld=lld", "-C", "link-arg=-Wl,-z,pack-relative-relocs"]

[env]
EIDOS_LINK_ORDER = { value = "crates/eidos-plugin/link-order/aarch64.order", relative = true }
# The driver the target used before (it must accept -fuse-ld=lld).
EIDOS_LINK_ORDER_CC = "aarch64-linux-gnu-gcc"
# Optional: which shared object gets the order (default "eidos", matched on the file name).
EIDOS_LINK_ORDER_MATCH = "eidos"
```

**How each setting applies.**

- The `rustflags` apply to every link for the target.
  - lld and RELR are safe for the engine binary too, on glibc 2.36 or newer.
  - Scope them to the plugin with `cargo rustc -p <leaf> -- -C link-arg=...`
    if the engine must stay on GNU ld.
- The wrapper orders only shared objects whose name matches.
- It passes every other link through unchanged.

**A stale order file only costs locality.**

- An entry that is no longer in the build is skipped, because lld runs with
  `--no-warn-symbol-ordering`.
- A link that is not on lld gets no order option.
- A missing order file or nm links without an order, with a `link-order:`
  warning on stderr.
- The wrapper's self-test covers a renamed function:
  `python3 -I tools/link-order/link.py --self-test`.
- A real plugin link with a deliberately renamed entry built, and ordered the
  911 of the other 1 010 entries that the build had.

## Checking and regenerating

`coverage.py` reports what a build still has of the order file:

```sh
python3 -I tools/link-order/coverage.py crates/daedalus-plugin/aarch64.order target/aarch64-unknown-linux-gnu/release/libeidos_daedalus_plugin.so
```

It prints, for the frame path and the setup:

- the share of entries present;
- their code size;
- the 64 KB windows they span, and how few they would span in order.

A build that was linked in order shows a span close to the "in order" count.
The script only reports, and it exits 0 for any readable input.
Regenerate the file when the share drops (a rename of hot code) or after a
large change to the frame path.

The order comes from a qemu trace of the frame-path tests. In it, a function
is on the frame path if it first ran after the first threshold kernel
(`--marker`). The setup holds the rest: registration, the node
declarations and the graph build.

```sh
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld CARGO_PROFILE_RELEASE_STRIP=none
cargo test --release --target aarch64-unknown-linux-musl -p eidos-daedalus \
    --features neon,simd --test aruco_graph --no-run
BIN=target/aarch64-unknown-linux-musl/release/deps/aruco_graph-<hash>
(cd crates/daedalus && for t in tracked_template_matches_the_default_detector_on_a_real_frame \
    tracked_template_takes_the_pose_tails; do
  qemu-aarch64-static -cpu cortex-a76 -d in_asm -D /tmp/$t.log $BIN --exact $t --test-threads=1
done)
llvm-nm -S --defined-only -C $BIN > /tmp/test.nm
llvm-nm -S --defined-only -C libeidos_daedalus_plugin.so > /tmp/plugin.nm   # any recent plugin build
python3 -I tools/link-order/gen_order.py --binary-nm /tmp/test.nm --plugin-nm /tmp/plugin.nm \
    --exclude '<the push check's word pattern>' --out crates/daedalus-plugin/aarch64.order /tmp/*.log
```

`--exclude` drops the few generic instantiations whose type names a
repository word check would refuse; they are setup code, so this costs nothing.

The trace runs on qemu, so it covers what the tests run: the tracked
detector, its group and the pose tails. A function that only a camera stream
reaches stays where the linker put it. The order makes that cost a little
locality and nothing else.
