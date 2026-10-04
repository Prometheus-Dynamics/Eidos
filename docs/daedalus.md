# Eidos in Daedalus graphs

`eidos-daedalus` exposes Eidos operations as
[Daedalus](https://github.com/Prometheus-Dynamics/Daedalus) graph nodes. It is
optional: the `eidos` facade re-exports it as `eidos::daedalus` behind its
`daedalus` feature, and no other Eidos crate depends on Daedalus.

```toml
eidos = { version = "1", features = ["daedalus"] }
daedalus = { package = "daedalus-rs", version = "2", features = ["engine", "plugins"] }
```

Frames are Styx `FrameLease`s. `styx-core-rs` owns their Daedalus
integration (its `daedalus` feature, `styx_core::daedalus`):
`StyxFramesPlugin` registers the frame type `styx:framelease`, its descriptor
and inspection. Eidos turns that feature on and never registers frames
itself.

## Plugins

| Item | What it is |
| --- | --- |
| `EidosPlugin` (`"eidos"`) | Every node below, the hand-off types with their inspection serializers, and the detector node groups. Node ids are `eidos:<name>`. Declares its dependency on `styx.frames`. |
| `install(&mut registry)` | Installs `StyxFramesPlugin` (unless the registry already has it) and `EidosPlugin`. |
| `eidos-daedalus-plugin` | The same plugin as a `cdylib` (`export_plugin!`), for hosts that load plugins with `daedalus::PluginLibrary`. |

```rust
use daedalus::engine::{Engine, EngineConfig};
use daedalus::runtime::plugins::PluginRegistry;
use eidos::daedalus::templates::{DetectorTemplate, detector_document, ports};
use styx_core::daedalus::shared_frame_payload;

let mut registry = PluginRegistry::new();
eidos::daedalus::install(&mut registry)?;
let document = detector_document(&registry, &DetectorTemplate::apriltag())?;
let mut graph = Engine::new(EngineConfig::default())?.compile_document(&registry, document)?;
graph.set_latest_input(ports::FRAME)?;
graph.push_payload(ports::FRAME, shared_frame_payload(frame));
graph.tick()?;
let detections = graph.take_payload(ports::DETECTIONS);
```

**Native plugin library.** `cargo build -p eidos-daedalus-plugin --release`
builds `libeidos_daedalus_plugin.so`. A host installs `StyxFramesPlugin`, then
loads the library and calls `install_into`, which refuses to install before
`styx.frames` is there (the schema lists it under `dependencies`; the library
links Styx's frame plugin for its own schema extraction). Daedalus passes
Rust types across that boundary, so the library and the host must come from
one workspace,
lockfile and toolchain, and every crate whose types cross it must be built
with the same features on both sides: `FrameLease` changes with the features
of `styx-core-rs` *and* of everything it depends on, Daedalus included. A host
that enables Daedalus's `engine` builds the library with `daedalus/engine`
too. `install_into` checks the frame type and refuses a library whose
`FrameLease` differs. The Eidos hand-off types inside a loaded library are
the library's own Rust types: a host that does not link Eidos itself reads
them through the inspection serializers the library registers.
`crates/daedalus/tests/dylib_load.rs` builds, loads and runs it
(`cargo test -p eidos-daedalus --features dylib --test dylib_load -- --ignored`;
it is ignored by default because a workspace-wide build unifies other
members' features into the host's `styx-core-rs` dependencies, and the
separately built library then rightly fails the frame-type check).

## ArUco and AprilTag stages

One node per stage, in pipeline order. AprilTag families are dictionaries of
the same pipeline: every node and template takes them through `dictionary`.

| Node id | Inputs | Outputs | Stage |
| --- | --- | --- | --- |
| `eidos:aruco.mask_prep` | `frame` | `mask` | `ArucoMaskPrep::apply` |
| `eidos:aruco.mask_prep_runs` | `frame` | `runs` | `ArucoMaskPrep::apply_runs_into` |
| `eidos:aruco.quads` | `mask` | `quads` | `CandidateQuadFinder::apply` |
| `eidos:aruco.quads_from_runs` | `runs` | `quads` | `CandidateQuadFinder::apply_runs_into` |
| `eidos:aruco.decode` | `frame`, `quads` | `detections` | `QuadDetectionDecoder` with a `QuadDecodePolicy` |
| `eidos:aruco.validate` | `frame`, `detections` | `detections`, `rejected` | `MarkerValidator` |
| `eidos:aruco.refine` | `frame`, `detections` | `refined_corners` | `CornerRefiner` |
| `eidos:aruco.pose` | `detections`, `refined_corners` (optional) | `poses` | `TagPoseEstimator::apply_refined_into`, or `apply` on the decoded corners when `refined_corners` is unconnected |

**Pyramid levels.** The mask nodes threshold the frame's pyramid companion at
`pyramid_level` (default 1, the half-size level a Styx producer or ISP
attaches with `CompanionKind::Pyramid`). When the frame carries no companion
at that level, `downscale_missing` (default true) box-downscales it in the
node, exactly like `FrameLease::with_box_pyramid`; false thresholds the full
frame instead. The mask and runs record where they sit (`PyramidPlacement`),
and the quad nodes rescale their quads to the full frame with
`scale_coord_between_levels`, where decode, validation and refinement read
the pixels.

**Node state.** Each node keeps its stage object (rebuilt only when its
config changes), scratch and outputs in its node state. Outputs are pooled
`Arc`s that a node rewrites once the graph has dropped them, so a running
graph allocates nothing in Eidos code per frame;
`crates/daedalus/tests/zero_alloc.rs` checks it with a counting allocator.

### Parameters

Config ports, each with a typed schema, a default and, for numbers, a range
in the node metadata (`inputs.<port>.min`, `.max`, `.description`).
Out-of-range values are clamped. The configs derive Daedalus's
`NodeConfig`, so a node decodes them only when a constant or an incoming
value changes. Enum ports (`dictionary`, `sampler`) name their registered
enum type (`eidos:aruco_dictionary`, `eidos:aruco_sampler`, whose schemas list
the variants) and take a variant by name, case-insensitive, or by index.

`aruco.mask_prep`, `aruco.mask_prep_runs` (`MaskPrepConfig`):

| Port | Type | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| `radius` | int | 3 | 1..=15 | Mean window radius; the window is `2r+1` wide |
| `offset` | int | 7 | -255..=255 | Subtracted from the local mean |
| `invert` | bool | true | | Dark pixels (marker borders) are foreground |
| `pyramid_level` | int | 1 | 0..=3 | Level to threshold: 0 full frame, 1 half, 2 quarter |
| `downscale_missing` | bool | true | | Without a companion: downscale in the node, or use the full frame |

`aruco.quads`, `aruco.quads_from_runs` (`QuadConfig`), in pixels of the mask's level:

| Port | Type | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| `min_width`, `min_height` | int | 4 | 1..=4096 | Smallest candidate bounding box |
| `min_points` | int | 4 | 4..=100000 | Fewest contour points |
| `dp_fraction_x1000` | int | 50 | 1..=500 | Douglas-Peucker tolerance, thousandths of the perimeter |
| `dp_min_x100` | int | 100 | 0..=10000 | Smallest Douglas-Peucker tolerance, hundredths of a pixel |

`aruco.decode` (`DecodeConfig`):

| Port | Type | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| `dictionary` | enum | `aruco_4x4_50` | | `aruco_{4x4,5x5,6x6,7x7}_{50,100,250,1000}`, `aruco_original`, `aruco_mip_36h12`, `apriltag_16h5`, `apriltag_25h9`, `apriltag_36h10`, `apriltag_36h11` |
| `sampler` | enum | `mean3x3_otsu` | | `point`, `cross5_mean`, `mean3x3`, `mean3x3_otsu`, `mean3x3_border_adaptive`, `mean3x3_border_sweep3`, `mean3x3_minmax`, `mean3x3_threshold_sweep5`, `mean3x3_threshold_sweep7`, `mean3x3_best_hamming`, `mean3x3_best_hamming_perspective` |
| `threshold` | int | 128 | 0..=255 | Threshold of the fixed-threshold samplers, fallback of the adaptive ones |
| `max_correction_bits` | int | -1 | -1..=64 | Most corrected bits; -1 is the dictionary's own maximum |
| `validate` | bool | true | | Built-in validation with the default gates; turn off when `aruco.validate` follows |

`aruco.validate` (`ValidateConfig`, OpenCV-equivalent defaults):

| Port | Type | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| `dictionary` | enum | `aruco_4x4_50` | | As for decode |
| `require_convex` | bool | true | | Reject quads that are not strictly convex |
| `min_perimeter_permille` | int | 30 | 0..=4000 | Of the frame's larger side; 0 turns it off |
| `min_corner_distance_permille` | int | 50 | 0..=250 | Of the perimeter; 0 turns it off |
| `min_distance_to_border` | int | 3 | 0..=1000 | Pixels |
| `error_correction_percent` | int | 60 | 0..=100 | Of the dictionary's maximum correction |
| `max_border_error_percent` | int | 35 | 0..=100 | Border cells that may read bright |
| `min_contrast` | int | 20 | 0..=255 | Mean bright minus mean dark cell |

`aruco.refine` (`RefineConfig`):

| Port | Type | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| `search_rate` | float | 0.06 | 0..=0.5 | First-pass radius, fraction of the side |
| `min_radius`, `max_radius` | float | 3, 12 | 0.5..=15.75 | Bounds of the first-pass radius |
| `polish_radius` | float | 1.5 | 0..=15.75 | Second pass; 0 skips it |
| `min_step` | float | 4 | 0..=255 | Weakest accepted edge step |
| `max_side_samples` | int | 32 | 4..=64 | Edge points per side |

`aruco.pose` (`PoseConfig`): `tag_size_m` (metres, default 0.1), the pinhole
intrinsics `fx`, `fy`, `cx`, `cy` (pixels) and the Brown-Conrady
coefficients `k1`, `k2`, `k3`, `p1`, `p2`.

### Detector node groups

`eidos:detectors.aruco` (dictionary `aruco_4x4_50` by default) and
`eidos:detectors.apriltag` (`apriltag_36h11`) hold the whole detector as one
node: input `frame`; outputs `detections`, `rejected` and `refined_corners`;
and one config port for every parameter of mask prep, quads, decode,
validation and refinement (`dictionary` feeds decode and validation). Inside
is the run route (`mask_prep_runs`, `quads_from_runs`), decode with its own
validation off, `validate` and `refine`. The planner expands a group into its
stage nodes, so per-stage telemetry and the zero-copy hand-offs stay.
`detector_group_ports()` lists the ports.

## Op nodes

The broader op set, declared table-style (`op_nodes!` in
`crates/daedalus/src/ops`) over the typed op APIs: one row per node gives
its id, config ports, how to build the op from its config and how to apply
it, and the row's shape gives the ports and output. Frames out are R8
`FrameLease`s (or the source's format for geometry), masks out are
`eidos:mask`, so ops chain with each other and feed the ArUco nodes (a mask
op can replace `aruco.mask_prep` in front of `aruco.quads`). Inputs are any
luma source (R8, GREY, NV12, YUYV, packed RGB) unless noted.

| Node id | In | Out | Config ports (default) |
| --- | --- | --- | --- |
| `eidos:filter.gaussian_blur` | `frame` | `frame` | `radius` (2, 1..=31), `border` |
| `eidos:filter.box_blur` | `frame` | `frame` | `radius` (2, 1..=63), `border` |
| `eidos:filter.median_blur` | `frame` | `frame` | `radius` (1, 1..=15), `border` |
| `eidos:filter.bilateral` | `frame` | `frame` | `radius` (2), `spatial_sigma` (3), `range_sigma` (25), `disc` (true), `border` |
| `eidos:filter.recursive_gaussian` | `frame` | `frame` | `sigma` (2) |
| `eidos:filter.speckle_denoise` | `frame` | `frame` | `radius` (1, 1..=7), `threshold` (24), `border` |
| `eidos:filter.difference_of_gaussians` | `frame` | `frame` | `small_radius` (1), `large_radius` (3), `border` |
| `eidos:filter.gamma` | `frame` | `frame` | `gamma` (1) |
| `eidos:filter.equalize_histogram` | `frame` | `frame` | |
| `eidos:filter.contrast_stretch` | `frame` | `frame` | `low` (16), `high` (235) |
| `eidos:filter.min_max_normalize` | `frame` | `frame` | |
| `eidos:filter.clahe` | `frame` | `frame` | `tile_width`, `tile_height` (64 px), `clip_limit` (40) |
| `eidos:filter.unsharp_mask` | `frame` | `frame` | `radius` (2), `amount` (1), `border` |
| `eidos:filter.high_boost` | `frame` | `frame` | `radius` (2), `boost` (1.5), `border` |
| `eidos:filter.sobel` | `frame` | `frame` | |
| `eidos:filter.edges` | `frame` | `frame` | `operator` (`sobel`, `laplacian`, `scharr`, `prewitt`, `roberts`), `border` |
| `eidos:filter.laplacian_of_gaussian` | `frame` | `frame` | `radius` (2), `border` |
| `eidos:color.to_luma` | `frame` | `frame` | `weights` (`rec601`, `rec709`, `average`; packed RGB only) |
| `eidos:color.rgb_to_hsv` | `frame` (packed RGB) | `frame` | |
| `eidos:color.rgb_to_ycbcr` | `frame` (packed RGB) | `frame` | |
| `eidos:geometry.resize` | `frame` | `frame` | `width` (640), `height` (480), `interpolation` (`nearest`, `linear`, `area`) |
| `eidos:geometry.rotate` | `frame` | `frame` | `rotation` (`rotate90`, `rotate180`, `rotate270`) |
| `eidos:geometry.flip` | `frame` | `frame` | `axis` (`horizontal`, `vertical`, `both`) |
| `eidos:geometry.crop` | `frame` | `frame` | `x`, `y` (0), `width` (320), `height` (240), clipped to the frame |
| `eidos:mask.threshold` | `frame` | `mask` | `level` (128) |
| `eidos:mask.adaptive_mean_threshold` | `frame` | `mask` | `radius` (3), `offset` (7), `invert` (false) |
| `eidos:mask.adaptive_gaussian_threshold` | `frame` | `mask` | `radius` (3), `offset` (7) |
| `eidos:mask.bradley_roth_threshold` | `frame` | `mask` | `radius` (7), `sensitivity_milli` (150) |
| `eidos:mask.sauvola_threshold` | `frame` | `mask` | `radius` (7), `k_milli` (340) |
| `eidos:mask.niblack_threshold` | `frame` | `mask` | `radius` (7), `k_milli` (-200) |
| `eidos:mask.hysteresis_threshold` | `frame` | `mask` | `low` (64), `high` (128) |
| `eidos:mask.otsu_threshold` | `frame` | `mask` | |
| `eidos:mask.triangle_threshold` | `frame` | `mask` | |
| `eidos:mask.morphology` | `mask` | `mask` | `operation` (`erode`, `dilate`, `open`, `close`, `gradient`, `top_hat`, `black_hat`), `radius` (1) |
| `eidos:mask.skeletonize` | `mask` | `mask` | `algorithm` (`iterative_morphology`, `zhang_suen`) |
| `eidos:mask.invert` | `mask` | `mask` | |
| `eidos:mask.border_clear` | `mask` | `mask` | |
| `eidos:mask.hole_fill` | `mask` | `mask` | |
| `eidos:mask.majority` | `mask` | `mask` | `radius` (1), `threshold` (0: half the window plus one) |
| `eidos:mask.remove_small_noise` | `mask` | `mask` | `max_area` (16) |
| `eidos:mask.remove_small_holes` | `mask` | `mask` | `max_area` (16) |
| `eidos:motion.frame_difference` | `frame` | `mask` | `threshold` (16), `mode` (`absolute`, `current_brighter`, `current_darker`), `min_neighbors` (0) |
| `eidos:motion.threshold_difference` | `frame` | `mask` | `low` (16), `high` (32) |

`border` is `clamp`, `mirror`, `repeat` or `reflect101` (the default). Every
numeric port has a range in the node metadata. The motion nodes keep the
previous frame's luma in their state and difference against it; the first
frame (or the first after a size change) gives an empty mask.

Op nodes keep their op and pooled outputs in node state like the ArUco
nodes. `crates/daedalus/tests/ops.rs` runs every op node in a graph, checks
a blur and a threshold-plus-morphology chain against the ops called
directly, feeds an op mask into `aruco.quads`, and counts allocations per
warm call: zero for every node except four whose op allocates inside its
own `apply` (Difference of Gaussians twice per call, Laplacian of Gaussian,
Sauvola and Niblack once), which is op-crate work.

**Not yet exposed:** contour extraction and connected components (they
need list-typed hand-offs such as `eidos:contours`), the remaining colour
conversions (Bayer, Lab, HSV/YCbCr back to RGB, channel swaps), warps and
remaps (they need matrix or map inputs), image pyramids, flood fills, the
motion trail and heat-map ops, background models, and drawing. Each is a
row in an existing table or a new shape plus rows.

## Hand-off types

Stable type keys, a public contract stored in graph documents. Each type
wraps the Eidos value a stage reads or writes, so nodes hand them on without
converting.

| Key | Rust type | Schema | Holds |
| --- | --- | --- | --- |
| `eidos:mask` | `types::Mask` | opaque, inspected | A `MaskFrame` (255 foreground) and its `PyramidPlacement` |
| `eidos:runs` | `types::Runs` | opaque, inspected | A `CompactRunImage` of the same foreground and its placement |
| `eidos:quads` | `types::Quads` | structured | `ArucoQuads` in full-frame pixels, and the frame size |
| `eidos:detections` | `types::Detections` | structured | `ArucoDetections` (id, rotation, Hamming distance, corners) and the frame size |
| `eidos:rejected_markers` | `types::RejectedMarkers` | structured | Each rejected detection, its input index and gate |
| `eidos:refined_corners` | `types::RefinedCorners` | structured | `RefinedCorners`, parallel to the detections |
| `eidos:tag_poses` | `types::TagPoses` | structured | Id, translation and rotation quaternion per tag |
| `eidos:aruco_dictionary`, `eidos:aruco_sampler` | `aruco::Dictionary`, `aruco::Sampler` | enum | ArUco config enums |
| `eidos:border`, `eidos:edge_operator`, `eidos:morphology_op`, `eidos:skeleton_algorithm`, `eidos:luma_weights`, `eidos:resize_interpolation`, `eidos:rotation`, `eidos:flip_axis`, `eidos:motion_difference` | `ops::*` | enum | Op config enums |

Op nodes hand frames on as Styx frames (`styx:framelease`) and masks as
`eidos:mask`.

Structured types describe their fields in their `TypeExpr`, and host
inspection (`HostGraph::inspect_payload`, `inspect_outputs`) shows them field
by field. The opaque pixel types inspect as their placement plus the
foreground pixel count (`eidos:mask`) or run count (`eidos:runs`), never the
pixels.

## Templates

`eidos_daedalus::templates` builds ready-made graphs and their
`GraphDocument`s, with plugin requirements filled in:

| Builder | Graph |
| --- | --- |
| `detector_graph(&registry, &DetectorTemplate)` | The stage nodes. `DetectorTemplate` picks the dictionary, the mask route (`Runs` or `Mask`), the pyramid level, a separate validation stage or the decoder's own, refinement, and an optional pose stage. `DetectorTemplate::aruco(dictionary)` and `DetectorTemplate::apriltag()` are the full chain. |
| `detector_group_graph(&registry, dictionary)` | One detector group node. |
| `detector_document`, `detector_group_document` | The same as graph documents. |

Host ports (`templates::ports`): input `frame` (declared as `FrameLease`);
outputs `detections`, `rejected` (with a validation stage),
`refined_corners` (with refinement) and `poses` (with pose). A pose stage
reads the refined corners when the template refines, and the decoded corners
otherwise.

`crates/daedalus/tests/aruco_graph.rs` feeds the templates and groups frames
and checks they produce exactly what the stages produce when called
directly: synthetic 4x4_50 and 36h11 scenes, and the committed 16h5 camera
fixtures in `testing/aruco16h5_webcam_cases`.
