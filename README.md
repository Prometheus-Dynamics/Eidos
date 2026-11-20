# Eidos

Rust workspace for Eidos.

## Workspace Layout

- `crates/eidos`: facade crate for end users
- `crates/core`: shared core types and errors (`eidos-core`)
- `crates/<area>`: implementation crates keep their `eidos-*` package names while using short folder names
- `examples/`: top-level examples package
- `docs/`: repository-level guides
- `scripts/`: local validation helpers
- `testing/`: validation notes and CI-facing test surfaces
- `.github/workflows/`: GitHub Actions pipelines

## Setup Checklist

1. Update `repository`, `homepage`, and authors in `Cargo.toml`.
2. Adjust feature flags and optional dependencies to fit the domain.
3. Expand `docs/README.md`, `docs/development.md`, `docs/testing.md`, and `testing/README.md`.

## Development

Common workspace commands:

```bash
./scripts/repo-clean.sh
cargo fmt --check
./scripts/check-file-sizes.sh
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps
```

## Embedding Eidos

- **Optimization level.** Eidos's kernels are tuned at `opt-level = 3`. A
  size-optimized build (`"z"` or `"s"`) of the Eidos crates measured about 4x
  slower. An app that builds for size should raise the Eidos crates back to 3:

  ```toml
  [profile.release.package.eidos-frame]
  opt-level = 3
  # ...and likewise eidos-core, eidos-mask, eidos-contour, eidos-aruco,
  # eidos-detectors, and any other eidos-* crate the app uses.
  ```

- **Styx frame types.** Frames are `styx_core::buffer::FrameLease` from
  `styx-core-rs`. An app that pins Styx another way (by path, or by another
  revision) should `[patch]` `styx-core-rs` from
  `https://github.com/Prometheus-Dynamics/Styx.git`. That way both sides share
  one `FrameLease` type. A mismatch gives two distinct `FrameLease` types, and
  apps that pass frames through type-erased graphs only see that at runtime.

- **Daedalus nodes (optional).** The `daedalus` feature of the `eidos` facade
  adds `eidos::daedalus` (the `eidos-daedalus` crate): Eidos operations as
  [Daedalus](https://github.com/Prometheus-Dynamics/Daedalus) graph nodes. It
  turns on `styx-core-rs`'s own `daedalus` feature, which registers the frame
  type; without the feature nothing in Eidos depends on Daedalus.

  ```toml
  eidos = { version = "1", features = ["daedalus"] }
  daedalus = { package = "daedalus-rs", version = "3", features = ["engine", "plugins"] }
  ```

  - **Plugin.** `eidos::daedalus::install(&mut registry)` installs Styx's
    `StyxFramesPlugin` (unless present) and `EidosPlugin` (plugin id
    `eidos`). The `eidos-daedalus-plugin` crate exports the same plugin as a
    `cdylib` for `daedalus::PluginLibrary` (plugin ABI 9, Daedalus 3). Its
    frame and hand-off types are Rust types, which only Daedalus's Rust-ABI
    install path carries: build it in the same `cargo build` as the host
    (workspace, lockfile, toolchain and Daedalus features), and expect
    `install_into` to return `InstallPath::RustAbi`; a library from another
    build would fall back to the stable path, which has no Rust types.
  - **Shipping the plugin in a product.** `eidos-daedalus-plugin` is
    `cdylib`-only, so a product workspace cannot build it as a member or
    forward `simd`/`neon` to it. Add a one-line leaf crate instead
    (`crate-type = ["cdylib"]`, depending on `eidos-daedalus` with `dylib`,
    with features `simd = ["eidos-daedalus/simd"]`,
    `neon = ["eidos-daedalus/neon"]`, `x86 = ["eidos-daedalus/x86"]`) whose
    `lib.rs` is `eidos_daedalus::export_eidos_plugin!();`, and build it in
    the same `cargo build` as the engine that loads it (one workspace,
    lockfile and toolchain, so the boundary types and features match). The
    template is in [docs/daedalus.md](docs/daedalus.md#shipping-the-plugin-from-a-product-workspace).
  - **Nodes.** One node per ArUco/AprilTag stage: `eidos:aruco.mask_prep`,
    `.mask_prep_runs`, `.quads`, `.quads_from_runs`, `.decode`, `.validate`,
    `.refine`, `.pose` (tag pose through the camera's pinhole or fisheye
    lens model, with both IPPE solutions and the ambiguity),
    `.multi_tag_pose` (one camera pose in the caller's reference frame from
    every tag whose pose is known); the camera comes in as one
    `eidos:camera_calibration` value; the
    detector node groups `eidos:detectors.aruco` and
    `eidos:detectors.apriltag`; their tracked variants
    `eidos:detectors.aruco_tracked` and `eidos:detectors.apriltag_tracked`
    (full search every N frames, on a lost track, a frame change or on
    demand, windows around predicted tags in between), which expand into
    stage nodes: `eidos:detectors.track_plan` (the tracker and its plan),
    `.track_windows` (the window search), the ArUco stages, `.track_loss`
    and `.track_update`, reporting exactly what `TrackedTagDetector`
    reports. The ArUco stages and the
    window search are `shareable` (Daedalus's structural sharing of flat
    graphs in an `ExecutionDomain`); the tracker's stages are not. Run a
    tracked group as its own graph: Daedalus schedules repeated node ids by
    index, not along the edges, so it does not mix with other groups in one
    graph ([docs/daedalus.md](docs/daedalus.md#tracked-detector-groups));
    and a node for every other operation
    (`eidos:filter.*`, `eidos:mask.*`, `eidos:color.*`, `eidos:contour.*`,
    `eidos:draw.*`, ...), generated from the op crates' catalogs
    (`eidos_core::catalog`), so a new op is a node without Daedalus code.
    Parameters are config ports with defaults and ranges, derived from the
    ops' config structs. Frames come in as Styx `FrameLease`s
    (`styx:framelease`); mask prep uses the frame's half-size pyramid
    companion when it has one.
  - **Type keys** (a stable contract): `eidos:mask`, `eidos:runs`,
    `eidos:quads`, `eidos:detections`, `eidos:rejected_markers`,
    `eidos:refined_corners`, `eidos:tag_poses`, `eidos:tag_pose_solutions`,
    `eidos:camera_calibration`, `eidos:camera_extrinsics`,
    `eidos:known_tag_poses`, `eidos:multi_tag_pose`, `eidos:track_state`,
    `eidos:track_windows`, and one per catalog port
    kind (`eidos:contours`, `eidos:components`, `eidos:histogram`, ...).
  - **Templates.** `eidos::daedalus::templates` builds the detector graph
    (`detector_graph`, `detector_document`) and the one-node group graph
    (`detector_group_graph`, `detector_group_document`) as Daedalus graphs or
    `GraphDocument`s; the detector graph takes optional tag pose and
    multi-tag pose tails, with the camera as a constant or a held host input; `detector_group_graph_for(registry, dictionary,
    SearchMode)` picks the full or the tracked group with one value.

  See [docs/daedalus.md](docs/daedalus.md) for the node catalog, parameters
  and templates.

- **One Daedalus for Styx and Eidos.** `daedalus-rs` is a git dependency
  with the same spec Styx uses: `branch = "dev"` of
  `https://github.com/Prometheus-Dynamics/Daedalus.git`. Cargo treats
  `branch` and `rev` as different sources, and two `daedalus` crates mean two
  incompatible type registries. An app must depend on Daedalus with that same
  spec, or patch Styx, Eidos and Daedalus all to one checkout. `Cargo.lock`
  records the commit each build used.

- **Developing against local checkouts.** To build against sibling Styx and
  Daedalus checkouts (for example unpushed changes), override the git sources
  locally; never commit it. Put this in `.cargo/config.toml` (ignored by git)
  or pass each entry with `--config`:

  ```toml
  [patch."https://github.com/Prometheus-Dynamics/Styx.git"]
  styx = { path = "../Styx/crates/styx" }
  styx-capture = { path = "../Styx/crates/capture" }
  styx-codec = { path = "../Styx/crates/codec" }
  styx-core-rs = { path = "../Styx/crates/core" }
  styx-kernel = { path = "../Styx/crates/kernel" }
  styx-v4l2 = { path = "../Styx/crates/v4l2" }

  [patch."https://github.com/Prometheus-Dynamics/Daedalus.git"]
  daedalus-rs = { path = "../Daedalus/crates/daedalus" }
  ```

  Paths are relative to the directory holding `.cargo`. Patch every Styx
  crate the lockfile has, so all of them come from one checkout; the local
  Styx's own Daedalus dependency then resolves to the patched Daedalus too.
  While the override is active Cargo rewrites those `Cargo.lock` entries to
  path sources (same packages and versions, no `source` line). Restore the
  committed lock (`git checkout Cargo.lock`) before committing: it pins
  Styx's `dev` branch and Daedalus's rev to exact commits. Dropping the
  override without restoring the lock makes Cargo re-resolve those entries
  from git, which takes the Styx branch's current head.

### Without `std`

The op crates (core, frame, scratch, sampling, filter, color, geometry,
mask, contour, draw, features, motion, calibration, depth) and the `eidos` facade build as
`no_std` + `alloc` with their default features off. The application
provides a `#[global_allocator]` and a `#[panic_handler]`, nothing else. A
platform clock for stage timings (`eidos::core::time::set_platform_clock`)
and `critical-section` (for targets without compare-and-swap) are optional.
The detectors (`aruco`, `detectors`, `temporal`), `io`, `daedalus` and
`rayon` need `std`.

```toml
[dependencies]
eidos = { version = "1", default-features = false, features = ["simd"] }
```

```rust
#![no_std]
extern crate alloc;

use eidos::core::{
    EidosResult, FourCc, FrameLease, FrameMeta, MediaFormat, MemoryRegion, PlaneLayout,
    Resolution,
};
use eidos::filter::{BlurConfig, BorderMode, FrameToFrameArgs, GaussianBlur, LumaFrame};

const WIDTH: u32 = 64;
const HEIGHT: u32 = 48;
static PIXELS: [u8; 64 * 48] = [128; 64 * 48];

/// Blurs the frame in flash into `out` (at least 64 x 48 bytes); the
/// result is the frame over `out`.
pub fn blur(out: &'static mut [u8]) -> EidosResult<LumaFrame> {
    // The input, read in place.
    let size = Resolution::new(WIDTH, HEIGHT).expect("non-zero size");
    let src = FrameLease::from_region(
        FrameMeta::new(MediaFormat::with_default_color(FourCc::R8, size), 0),
        core::iter::once(PlaneLayout { offset: 0, len: PIXELS.len(), stride: 64 }).collect(),
        MemoryRegion::from_static(&PIXELS),
    );
    // The output, written in place into the caller's buffer.
    let region = MemoryRegion::from_static_mut(out);
    let mut dst = LumaFrame::try_from_frame(eidos::frame::frame_in_region(
        FourCc::R8, WIDTH, HEIGHT, region,
    )?)?;
    let config = BlurConfig { radius: 2, border: BorderMode::Reflect101 };
    GaussianBlur::new(config).apply(FrameToFrameArgs { src: &src, dst: &mut dst })?;
    Ok(dst)
}
```

The same example runs as `crates/eidos/tests/no_std_readme.rs`, and the
firmware image in `crates/nostd-smoke` is a complete, linked one. See
[docs/portability.md](docs/portability.md) for the feature matrix, SIMD
selection without `std`, the ops whose last bits can differ, caller-memory
frames and the proven targets.

## Documentation Index

- [docs/portability.md](docs/portability.md): Eidos without `std`: what builds, what the app provides, the feature matrix, SIMD selection, math tolerances, caller-memory frames, proven targets

- [Image operations competitive parity work board](docs/image-ops-roadmap.md): authoritative OpenCV 5/image-rs scope, remaining counts, execution order, and benchmark evidence
- [docs/daedalus.md](docs/daedalus.md): Eidos as Daedalus graph nodes (optional `daedalus` feature): node catalog, type keys, parameters, templates
- [docs/scope.md](docs/scope.md): what belongs in Eidos and what does not, with examples
- [docs/depth.md](docs/depth.md): dense depth: plane-sweep stereo with SGM for a moving camera, depth consistency, and rectified SGBM and BM with OpenCV's semantics
- [docs/README.md](docs/README.md): repository documentation index
- [docs/development.md](docs/development.md): repo layout, commands, and validation conventions
- [docs/testing.md](docs/testing.md): default and extended validation surfaces
- [CHANGELOG.md](CHANGELOG.md): release history and notable workspace changes
- [testing/README.md](testing/README.md): local and CI validation entry points
- [scripts/ci.sh](scripts/ci.sh): shared local CI entry point
- [docs/gate.md](docs/gate.md): the landing gate (`scripts/gate.sh`): lanes, default selection, reuse, records
- [scripts/repo-clean.sh](scripts/repo-clean.sh): pre-commit cleanup and verification entry point
