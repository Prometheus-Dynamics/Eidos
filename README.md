# Eidos

Eidos is a computer-vision library in Rust: it turns images into geometry and
estimates geometry from observations ([docs/scope.md](docs/scope.md)).

- **Image operations:** filter, colour, geometry, mask, contour, draw,
  sampling, motion and features, with scalar code by default and opt-in
  SSE2/AVX2, NEON (AArch64 and ARMv7) and RVV kernels.
- **Tags and calibration targets:** the staged ArUco/AprilTag detector and
  its tracked form, ChArUco and chessboard detection, tag pose and multi-tag
  camera pose.
- **Estimation:** camera and rig calibration, PnP, least-squares solvers, a
  live tag-and-feature mapper, dense depth and TSDF meshing.
- **Daedalus nodes:** every operation as a
  [Daedalus](https://github.com/Prometheus-Dynamics/Daedalus) graph node,
  linked in process (`eidos-daedalus`) or loaded as a plugin
  (`eidos-daedalus-plugin`, a `cdylib`).
- **Without `std`:** the op crates, the tag detector and the `eidos` facade
  build as `no_std` + `alloc` for microcontrollers.

## Workspace Layout

- `crates/eidos`: facade crate for end users
- `crates/core`: shared core types and errors (`eidos-core`)
- `crates/<area>`: implementation crates keep their `eidos-*` package names while using short folder names
- `crates/daedalus`, `crates/daedalus-plugin`: the Daedalus nodes and the loader plugin
- `crates/accel*`: the acceleration inventory (which op has which backend)
- `crates/benches`, `benches/`: benchmarks, replay tools and the mapper gate
- `examples/`: top-level examples package
- `docs/`: guides, one page per area (see the index below)
- `scripts/`: the landing gate and local validation helpers
- `testing/`: test images and CI data

## Development

`scripts/setup-workarea.sh` sets up the working area (build output, caches
and logs outside the checkout). The landing gate runs the checks a change
needs and records what ran ([docs/gate.md](docs/gate.md)):

```bash
scripts/gate.sh --dry-run        # which lanes this change selects
scripts/nice-run.sh scripts/gate.sh
scripts/gate.sh --only host      # the host lanes only; the rest are recorded as behind
```

The single commands behind it:

```bash
cargo fmt --check
./scripts/ci.sh checks           # text checks: formatting, file sizes, names, inventory
./scripts/ci.sh                  # all host checks: clippy, tests
./scripts/check-nostd.sh         # the no_std builds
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

- **SIMD features.** The default build is portable scalar Rust, so a plain
  dependency runs none of the NEON kernels. On aarch64 ask for them in the
  consumer's own manifest:

  ```toml
  eidos = { git = "...", features = ["neon", "simd"] }
  ```

  Then check that they reached the final binary with a test of the
  consumer's own, which fails on a build that has the portable path where
  the target has kernels:

  ```rust
  #[test]
  fn eidos_has_its_fast_paths() {
      assert!(eidos::detectors::tag_simd_complete(), "{:?}", eidos::detectors::TAG_SIMD_PATHS);
  }
  ```

  Every crate of the tag detector also has `SIMD_PATH`
  (`eidos_core::SimdPath`).

  The published board figures for the tag detector come from:

  | Setting | Value |
  |---|---|
  | Features | `graph`, `simd`, `neon` |
  | Profile | release: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "unwind"` |
  | `RUSTFLAGS` | `-C target-cpu=cortex-a76` |
  | Target | `aarch64-unknown-linux-musl` |
  | Search | full, at half size (the default): `TrackedTagDetector::apply_still_frame_into` |

  A profile is the final binary's, so a consumer sets its own. LTO is worth
  about 9% of a frame's instructions and the CPU flag about 1% on a
  Cortex-A76 ([docs/pgo.md](docs/pgo.md)). A search at full size reads four
  times the pixels and is not what the figures show.

- **Reproducible results.** For one compiler, target and feature set,
  the detector gives the same output for the same frames, bit for bit.
  Another compiler version can move corners slightly. Rust 1.99.0 and
  1.100.1 building the same source changed corner coordinates on most
  frames of a test set: by 0.0001 px typically, by 0.34 px at the 99th
  percentile. On two frames it changed which tags were found. Corner
  error against rendered truth stays within the bounds that
  `crates/detectors/tests/corner_truth.rs` checks on every compiler the
  gate uses. A toolchain bump goes through the gate's detections-identical
  check as an output change ([docs/gate.md](docs/gate.md)).

- **Styx frame types.** Frames are `styx_frame::FrameLease` from the Styx
  `next` leaf crate `styx-frame` (re-exported as `eidos_core::FrameLease`).
  Styx `next` has no umbrella crate (`styx-core-rs` and the `styx` facade are
  gone; Styx `docs/guide/dev-to-next.md`). An app that pins Styx another way
  (by path, or by another revision) should `[patch]` every Styx crate Eidos
  uses from `https://github.com/Prometheus-Dynamics/Styx.git`, so both sides
  share one `FrameLease` type.
  The detector entry points (`ArucoDetector::apply`, `apply_with_report`,
  `apply_into`, `CharucoDetector::detect`, `ChessboardDetector::detect_frame`,
  `TrackedTagDetector::apply_frame_into`, `apply_still_frame_into`,
  `measure_change`) take `&FrameLease<M>` for any pool metadata `M`, so a
  host's own pool hands frames over without a copy; the read window is open
  for the call. Their `*_ref` forms and the stage argument structs take
  `eidos_core::FrameRef`, a borrowed view (`FrameRef::new(entry, read.bytes(),
  kind)` over a read the caller holds, or `lease.frame_ref()`). API change:
  code that builds a stage argument struct from an Eidos lease now writes
  `frame.into()`; the structs hold only the borrowed view, so the copy-free
  path is the only one.

- **Daedalus nodes (optional).** The `daedalus` feature of the `eidos` facade
  adds `eidos::daedalus` (the `eidos-daedalus` crate): Eidos operations as
  [Daedalus](https://github.com/Prometheus-Dynamics/Daedalus) `next` graph
  nodes. Without the feature nothing in Eidos depends on Daedalus.

  ```toml
  eidos = { version = "1", features = ["daedalus"] }
  ```

  - **In-process (the full node set).** `eidos::daedalus::register(&mut registry)`
    registers every hand-written `#[node]` record, the detector node groups
    and every op-catalog node into a `daedalus_registry::Registry`;
    `register_serializers` adds the host inspection serializers. Node ids
    are `eidos:<name>` (`PLUGIN_ID` is `eidos`). Daedalus `next` has no
    Rust-ABI plugin path and no plugin fingerprints: a Rust host that wants
    Eidos's nodes links the crate and registers them (Daedalus
    `docs/migration-from-dev.md`, "Plugins that were built with their host").
  - **Loader plugin.** `eidos-daedalus-plugin` is a `cdylib`
    (`libeidos_daedalus_plugin.so`) with the C-ABI entry points
    `daedalus_plugin_shapes` and `daedalus_plugin_describe`, opened with
    `daedalus_loader::Loader` (or by `daedalusd`) and joined into a registry.
    It exports the full node set: every hand-written node, the copy
    conversions, the four detector groups and every catalog operation. A
    frame crosses the boundary as Styx's `styx:frame` foreign value with no
    pixel copy (wrap the plugin's backend with
    `styx_daedalus::with_plugin_frames`); the other host-facing types cross
    in their packed `WireForm`.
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
    One-node forms for a live pipeline: `eidos:detectors.apriltag_pose`
    (detection, tag poses, optional multi-tag camera pose and an annotated
    preview frame in one pass, with a live `family` choice),
    `eidos:draw.tag_overlay` (the preview drawing alone) and
    `eidos:export.apriltag_json` (detections and poses as one JSON string);
    and a node for every other operation
    (`eidos:filter.*`, `eidos:mask.*`, `eidos:color.*`, `eidos:contour.*`,
    `eidos:draw.*`, ...), generated from the op crates' catalogs
    (`eidos_core::catalog`), so a new op is a node without Daedalus code.
    Parameters are config ports with defaults and ranges, derived from the
    ops' config structs. Frames come in as Styx frames
    (`styx:frame`, `StyxFrame`, read in place through their lease); mask prep takes the frame's half-size level as an
    optional `level` input the host pairs with the frame (e.g. an ISP output
    by entry id), and falls back to the frame itself without it.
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
    `GraphDoc`s; the detector graph takes optional tag pose and
    multi-tag pose tails, with the camera as a constant or a held host input; `detector_group_graph_for(dictionary,
    SearchMode)` picks the full or the tracked group with one value.

  See [docs/daedalus.md](docs/daedalus.md) for the node catalog, parameters
  and templates.

- **One Daedalus for Styx and Eidos.** Eidos pins the Daedalus `next`
  crates (`daedalus`, `daedalus-registry`, `daedalus-cpu`, `daedalus-loader`
  and the rest) by `rev`, at the rev Styx pins, and the two pins move as a
  pair (TODO DO-2). Two `daedalus` crates mean two incompatible type
  registries. An app must depend on Daedalus with that same spec, or patch
  Styx, Eidos and Daedalus all to one checkout. `Cargo.lock` records the
  commit each build used.

- **Developing against local checkouts.** To build against sibling Styx and
  Daedalus checkouts (for example unpushed changes), override the git sources
  locally; never commit it. Put this in `.cargo/config.toml` (ignored by git)
  or pass each entry with `--config`:

  ```toml
  [patch."https://github.com/Prometheus-Dynamics/Styx.git"]
  styx-controls = { path = "../Styx/crates/core/controls" }
  styx-daedalus = { path = "../Styx/crates/out/daedalus" }
  styx-format = { path = "../Styx/crates/core/format" }
  styx-frame = { path = "../Styx/crates/core/frame" }
  styx-math = { path = "../Styx/crates/core/math" }
  styx-simd = { path = "../Styx/crates/core/simd" }

  [patch."https://github.com/Prometheus-Dynamics/Daedalus.git"]
  daedalus = { path = "../Daedalus/core/daedalus" }
  daedalus-abi = { path = "../Daedalus/core/abi" }
  daedalus-cpu = { path = "../Daedalus/backends/cpu" }
  daedalus-cpu-author = { path = "../Daedalus/backends/cpu-author" }
  daedalus-dmabuf = { path = "../Daedalus/backends/dmabuf" }
  daedalus-loader = { path = "../Daedalus/core/loader" }
  daedalus-registry = { path = "../Daedalus/core/registry" }
  daedalus-runner = { path = "../Daedalus/core/runner" }
  daedalus-types = { path = "../Daedalus/core/types" }
  ```

  Paths are relative to the directory holding `.cargo`. Patch every Styx
  and Daedalus crate the lockfile has, so all of them come from one
  checkout. While the override is active Cargo rewrites those `Cargo.lock`
  entries to path sources (same packages and versions, no `source` line).
  Restore the committed lock (`git checkout Cargo.lock`) before committing:
  it pins Styx and Daedalus to exact revs.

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
        FrameMeta::new(MediaFormat::with_defaults(FourCc::R8, size), 0),
        core::iter::once(PlaneLayout { offset: 0, len: PIXELS.len(), stride: 64 }).collect(),
        MemoryRegion::from_static(&PIXELS),
    );
    // The output, written in place into the caller's buffer.
    let region = MemoryRegion::from_static_mut(out);
    let mut dst = LumaFrame::try_from_frame(eidos::frame::frame_in_region(
        FourCc::R8, WIDTH, HEIGHT, region,
    )?)?;
    let config = BlurConfig { radius: 2, border: BorderMode::Reflect101 };
    GaussianBlur::new(config).apply(FrameToFrameArgs { src: (&src).into(), dst: &mut dst })?;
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
- [docs/calibration-session.md](docs/calibration-session.md): a camera calibration session on a board: the host calls and payloads over the calibration graph
- [docs/scope.md](docs/scope.md): what belongs in Eidos and what does not, with examples
- [docs/depth.md](docs/depth.md): dense depth: plane-sweep stereo with SGM for a moving camera, depth consistency, and rectified SGBM and BM with OpenCV's semantics
- [docs/mapping.md](docs/mapping.md), [docs/reconstruction.md](docs/reconstruction.md), [docs/pose.md](docs/pose.md), [docs/stereo.md](docs/stereo.md), [docs/rig.md](docs/rig.md), [docs/calibration-boards.md](docs/calibration-boards.md): the mapper, TSDF meshing, tag pose, stereo, rigs and calibration targets
- [docs/backend-matrix.md](docs/backend-matrix.md), [docs/backend-coverage.md](docs/backend-coverage.md): which operation has which backend
- [docs/cm5-backlog.md](docs/cm5-backlog.md): board timings on one Cortex-A76 core
- [TODO.md](TODO.md): the work list
- [CHANGELOG.md](CHANGELOG.md): release history and notable workspace changes
- [scripts/ci.sh](scripts/ci.sh): shared local CI entry point
- [docs/gate.md](docs/gate.md): the landing gate (`scripts/gate.sh`): lanes, default selection, reuse, records
- [scripts/repo-clean.sh](scripts/repo-clean.sh): pre-commit cleanup and verification entry point
- [docs/api-review.md](docs/api-review.md): the public surface after the port to Styx and Daedalus `next`

## Licence

Eidos is licensed under the GNU General Public License, version 2 or (at your
option) any later version (`GPL-2.0-or-later`); see [LICENSE](LICENSE).
Third-party code keeps its own licence.
