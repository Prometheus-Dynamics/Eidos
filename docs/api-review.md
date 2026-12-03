# Post-Port Public API Review (`A12`)

Public surface audit of the Eidos workspace on `next` (after the Daedalus `next` / Styx `next` / Lemnos `next` port, `FramePyramid` `A10`, static & shared `cdylib` build forms `A11`, and GPU deferral `E1`–`E7`) prior to freezing the C-ABI / `WireForm` plugin boundary.

## 1. Boundary & C-ABI Surface (`eidos-daedalus` + `eidos-daedalus-plugin`)

- **Plugin identity:** `PLUGIN_ID = "eidos"`, exported via `daedalus_cpu_plugin::export_nodes!(eidos_daedalus::PLUGIN_ID, eidos_daedalus::STATIC_NODES)` in `crates/daedalus-plugin/src/lib.rs` (deduplicated from the former 29-entry `PLUGIN_NODES` copy so static and `cdylib` tables share a single source of truth).
- **Hand-written nodes:** 29 `#[node]` records in `eidos_daedalus::STATIC_NODES`, every node id centralized as a `pub const` in `eidos_daedalus::ids` (`ids::ALL`, verified against the installed registry by `tests/catalog.rs`).
- **Host port names:** centralized in `eidos_daedalus::templates::ports` (`ports::PORTS`).
- **Frame crossing:** `styx:frame` (`StyxFrame`) foreign value via `styx_daedalus::with_plugin_frames`, zero pixel copies across the `cdylib` boundary, supporting `FrameLease<M>` of any metadata type and `StyxFrame::second()` for hardware-provided half-size levels (`eidos:pyramid.from_hardware`).
- **`WireForm` crossing types (18 structs/enums in `crates/daedalus`):** `Detections`, `RejectedMarkers`, `RefinedCorners`, `Quads`, `TagPoses`, `TagPoseSolutions`, `MultiTagPose`, `CameraCalibration`, `CameraExtrinsics`, `KnownTagPoses`, `MapPose`, `MapTiming`, `DenseTiming`, `DenseStatus`, and supporting payload mirrors.
- **Internal graph-only values (`CopyRule::Refused`):** `FramePyramid` (`eidos:frame_pyramid`) and detector stage hand-offs stay inside the plugin/graph and are never serialized across host ports.
- **GPU surface:** deferred (`E1`–`E7`); `ComputeBackend::Gpu` parses and executes on CPU (`cpu_no_gpu_build`), `0` `wgpu` crates in `Cargo.lock`.

## 2. Duplicate Audit (`N1`–`N12` + Post-Port Findings)

| Item | Scope | Status after review |
|---|---|---|
| `STATIC_NODES` vs `PLUGIN_NODES` | `daedalus` / `daedalus-plugin` | **Deduped (this commit):** `eidos-daedalus-plugin` exports `eidos_daedalus::STATIC_NODES` directly. |
| `N1` Ray tables | `depth::Rays` vs `reconstruction::RaysSoA` | **Kept distinct (`pub(crate)`):** not public API; AoS `[f64; 2]` for sweep projection vs SoA `f32` slices for SIMD TSDF raycasting. |
| `N2` Half downscale / halving | `depth::downsample_half` vs `frame::pyramid` | **Intentionally distinct:** `depth::downsample_half` operates on `BorrowedLuma` into a tight `Vec<u8>` (with dedicated aarch64 NEON / RVV row kernels and `half_calibration`), whereas `frame::pyramid` operates on pool-backed `FrameLease` planes. |
| `N3` Tight `BorrowedLuma` copy | `frame::BorrowedLuma::copy_tight_into` | **Resolved:** unified on `BorrowedLuma::copy_tight_into` (used by `depth::downsample_halvings` and callers). |
| `N4` Pyramid binomial weights | `filter` (`[1, 4, 6, 4, 1]`) | **Resolved / private:** private local constants inside `crates/filter`, not part of any public API. |
| `N5`, `N6`, `N11` | Breaking renames (`ReadState`, `CvBackendKind::label`, GPU structs) | **Resolved earlier** (`0fdee0dc`; GPU structs removed under `E1`). |
| `N7` Node ids & port names | `daedalus::{ids, templates::ports}` | **Resolved:** all 29 node ids in `ids::ALL` and all 21 host ports in `templates::ports`. |
| `N8` Test conform helpers | `accel-conform`, `frame/src/accel.rs`, `filter/src/accel.rs` | **Deduped (this commit):** `neon_backend()` and `conform_scalar_or_neon()` moved into `eidos-accel-conform`; `frame` and `filter` delegate to the shared helper. |
| `N9` `AT_HWCAP` readers | `frame/src/auxv.rs`, `scratch/src/{armv7,rvv}.rs` | **Deduped (this commit):** `eidos-scratch` (zero-dep leaf crate) now has a single `crates/scratch/src/auxv.rs::at_hwcap()` shared by `armv7.rs` and `rvv.rs`; all other crates share `eidos_frame::auxv::at_hwcap()`. |
| `N10` ARMv7 NEON shims | `frame/src/armv7/` | **Resolved:** shared through `eidos_frame::armv7`; `eidos-scratch` retains only its minimal 3-intrinsic `vld1q_u8` bitset helper to remain zero-dependency. |
| `N12` Grey invert | `frame::pixels` / `mask::ops` | **Resolved:** mask inversion routes through `eidos-frame`'s row kernels. |

## 3. Workspace Public Item Summary

Count of `pub` declarations (`const`, `fn`, `struct`, `enum`, `trait`, `type`, `mod`) across `crates/*/src/**` on `next`:

- Core & foundation: `eidos-core` (408), `eidos-frame` (749), `eidos-scratch` (129), `eidos-calibration` (560), `eidos-estimation` (153).
- Vision & geometry ops: `eidos-mask` (1,923), `eidos-geometry` (527), `eidos-aruco` (341), `eidos-filter` (302), `eidos-detectors` (253), `eidos-contour` (215), `eidos-motion` (186), `eidos-color` (183), `eidos-temporal` (183), `eidos-reconstruction` (158), `eidos-draw` (132), `eidos-mapping` (130), `eidos-depth` (117), `eidos-features` (103), `eidos-io` (101), `eidos-sampling` (79).
- Facade & graph integration: `eidos` (4 re-export facade), `eidos-daedalus` (547, 18 `WireForm` uses, 29 hand-written nodes + catalog), `eidos-daedalus-plugin` (0 Rust `pub` items — C-ABI `cdylib` entry points only).

## 4. Pre-Freeze Recommendations

1. **Keep `eidos-daedalus-plugin`'s C-ABI surface narrow:** export only `STATIC_NODES` and `WireForm` / `StyxFrame` crossings; keep internal `eidos-mask`/`eidos-frame` helpers Rust-only.
2. **Preserve `ids::ALL` and `templates::ports` as the canonical graph contract:** `tests/catalog.rs` and `tests/dylib_load.rs` enforce parity between static and `cdylib` registrations.
3. **No breaking renames required** before alpha freeze: every public type on the crossing boundary has stable `WireForm` encoding and zero downstream naming leaks (`scripts/check-standalone-names.sh`).
