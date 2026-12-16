# Eidos in Daedalus graphs

`eidos-daedalus` exposes Eidos operations as
[Daedalus](https://github.com/Prometheus-Dynamics/Daedalus) graph nodes. It is
optional: the `eidos` facade re-exports it as `eidos::daedalus` behind its
`daedalus` feature, and no other Eidos crate depends on Daedalus.

```toml
eidos = { version = "1", features = ["daedalus"] }
```

Frames are Styx `FrameLease`s (`styx-frame`). Styx `next` owns their
Daedalus value in `styx-daedalus` (`StyxFrame`, type key `styx:frame`,
`styx_daedalus::FRAME_KEY`); Styx `next` has no umbrella crate and no
`StyxFramesPlugin` (Styx `docs/guide/dev-to-next.md`). Eidos's frame ports
take `styx:frame` (`crate::frames`, `types::FRAME_TYPE_KEY`), the key a Styx
camera graph delivers. A `StyxFrame` is a counted foreign handle: making one
from a lease (`frames::styx_frame`) copies nothing and, in steady state,
allocates nothing, and a host feeds it with
`Host::feed_foreign(port, frame.handle())`.

Every frame-reading node reads the frame in place, whoever made it
(`frames::read_frame`, a borrowed `eidos_core::FrameRef`): a frame of this
build with `()` metadata through its lease (one more share, one atomic
increment), a frame of this build whose pool carries other metadata
(`FrameLease<M>`) through its erased lease's entry and an open CPU read
window, and a frame of another build (a plugin's host), which has no lease
here, through its `styx:frame` entry and bytes (`StyxFrame::entry`,
`StyxFrame::bytes`). None of them copies or allocates. A frame this process
cannot map for the CPU faults the node with code 103
(`FrameNotReadable`), and a frame of another build whose entry is not a
frame's (no size, too many planes) with 107 and a named reason. The
catalog's op nodes read their frame inputs the same way. `mapping.live_map`
also holds each frame for the next tick, where its tracker reads it as the
previous frame: it hands the mapper an owned `eidos_mapping::MapFrame` (a
share of the lease, `()` or erased, or for a frame of another build its
`styx:frame` value in a reused `FrameHolder`), so nothing is copied for any
kind of frame either.

Frames of one pool buffer are told apart by their generation (styx:frame
v2), so the pyramid levels the mask stages share are keyed on (pool, buffer,
generation), the pool held. Only a frame of this build with `()` metadata
can be named so. The others are refused sharing by name
(`FrameRead::levels_not_shared`): a lease with other metadata gives no pool
to hold, so its buffer and generation would also name a later pool's frame
(`LEVELS_NOT_SHARED_METADATA`); a descriptor number of another build is
reused once closed, with generations from 1 again
(`LEVELS_NOT_SHARED_FOREIGN_FD`); a host-memory frame of another build has
no buffer identity at all (`LEVELS_NOT_SHARED_FOREIGN_HOST`). Each stage
then builds that frame's level itself, refilled in place frame after frame,
and never takes another frame's level
(`crates/daedalus/tests/plugin_frame_read_levels.rs`). The cost: for those
frames, each stage that reads a level pays its own downscale, one per stage
instead of one per graph (allocation-free once warm). Sharing them needs a
stable pool or buffer id from Styx, a later ask. A catalog
node's frame output is refilled in place once the graph lets it go
(`StyxFrame::try_reclaim`). Outside a graph the detectors take
`FrameLease<M>` directly.

## Registering the nodes

| Item | What it is |
| --- | --- |
| `register(&mut registry)` | Registers every hand-written `#[node]` record, the detector node groups, the copy nodes and every op-catalog node into a `daedalus_registry::Registry`. Node ids are `eidos:<name>`; `PLUGIN_ID` is `"eidos"`. |
| `register_serializers(&mut serializers)` | Host inspection serializers for every Eidos hand-off type and catalog kind, into a `daedalus::host::ValueSerializers`. |
| `eidos-daedalus-plugin` | A `cdylib` (`libeidos_daedalus_plugin.so`) for `daedalus_loader` (and `daedalusd`) exporting the full node set: every hand-written node, the copy conversions, the four detector groups and every catalog op (see [The loader plugin](#the-loader-plugin)). |

```rust
use daedalus::prelude::{Config, LoadOptions, LoadedHost, Registry, plan};
use daedalus_cpu::CpuBackend;
use eidos::daedalus::templates::{DetectorTemplate, detector_graph, ports};
use eidos::daedalus::types::Detections;

let mut registry = Registry::new();
eidos::daedalus::register(&mut registry)?;
let graph = detector_graph(&DetectorTemplate::apriltag())?;
let planned = plan(&graph, &registry, &[&CpuBackend], &Config::default())?;
let mut host = LoadedHost::load(planned, LoadOptions::default())?;
let value = eidos::daedalus::frames::styx_frame(frame.share()).expect("frame value");
host.host().feed_foreign(ports::FRAME, value.into_handle())?;
host.step()?;
let detections = host.host().take::<Detections>(ports::DETECTIONS)?;
```

(`crates/daedalus/tests/common/mod.rs` runs the same calls.)

### Static and shared build forms

Eidos ships in two Daedalus build forms (`A11`), both verified against the same
node tests (`crates/daedalus/tests/dylib_load.rs`, `scripts/check-dylib-load.sh`):

- **Static (in-process) form:** link `eidos` (`features = ["daedalus"]`) or
  `eidos-daedalus` directly and call `register(&mut registry)` with
  `daedalus_cpu::CpuBackend`. Every declaration (labels, config, rules, fire
  rule, metrics, node groups, and catalog ops) stays in process with zero
  boundary crossings.
- **Shared (loader plugin `cdylib`) form:** build `eidos-daedalus-plugin`
  (`cargo build -p eidos-daedalus-plugin --release [--features simd,x86|neon]`)
  to produce `libeidos_daedalus_plugin.so` (`.dylib`, `.dll`), exporting
  `daedalus_plugin_shapes` and `daedalus_plugin_describe` for the full node
  set (`eidos_daedalus::plugin::definition()`, exported with
  `daedalus_loader::export_plugin_spec!`): the hand-written nodes, the copy
  conversions, the four detector groups and every catalog op.

### The loader plugin

Daedalus `next` has no Rust-ABI plugin path, no plugin fingerprints and no
versioned plugin handshake; a plugin describes its layout and the host
checks it at load (Daedalus `docs/migration-from-dev.md`, "What has no
successor"; `docs/plugins.md`).

A host opens `libeidos_daedalus_plugin.so` with `daedalus_loader::Loader::open`,
joins its exported node declarations and conversions (including
`eidos:pyramid.build`) into a `Registry` via `Plugin::join`, and wraps its
`PluginBackend` with `styx_daedalus::with_plugin_frames`. A port on an edge
that crosses the boundary is read and written in its type's crossing form
(16 bytes or less of plain data in place, bytes by handle, anything else as
its `#[derive(WireForm)]` packed representation) or carried as a foreign value
(Daedalus `docs/plugins.md`, `docs/foreign-values.md`). A frame crosses as
Styx's `styx:frame` foreign value (`StyxFrame`), which the frame-reading
nodes read on either side through its entry and bytes with zero pixel copies.
Every input and output of a plugin node that no other node of the plugin
feeds or reads is on the boundary, so each port type needs a crossing form:
an unwired input, a constant's input and an unread output too. The plan
refuses the node otherwise.
`crates/daedalus/tests/dylib_load.rs` builds, opens, plans, and runs tag and
pose graphs through the loaded `cdylib`, asserting bit-identical outputs
against in-process `CpuBackend` execution, and plans and runs the calibration
document (`templates::calibration_document`) on it as a host does
(`scripts/check-dylib-load.sh`).

### Node declarations for palettes

Both the native registry and the loaded plugin expose the short title of
each public `eidos:` node in `NodeDecl::label`. The title comes from
`eidos_daedalus::palette`, for example "Gaussian blur", "Mask prep (runs)"
or "AprilTag detector (tracked)". Longer descriptions remain separate.
Internal `eidos_copy:` conversions have no palette entry.

- `palette::category(id)` returns a category from `palette::CATEGORIES`.
- `palette::stage_of(id)` lists the groups that contain each tracked stage
  (`eidos:detectors.aruco_tracked` and `eidos:detectors.apriltag_tracked`).
  A palette can show the stages under those groups.
- The limits of every numeric config input are its field's
  `PortDecl::rule` (`PortRule { min, max, step, odd, policy }`, Daedalus
  `daedalus-registry` `record.rs`), not node metadata.
  `palette::float_step` gives a float slider step: the power of ten that
  cuts the range into 100 to 1000 steps.

The detector groups' embedded graphs (`daedalus.embedded_graph`) leave out
the stages' summaries, input descriptions and ranges, which each stage's own
declaration carries.

### Stage records

The ArUco stage nodes' stage records (eidos-daedalus `stage-timing`) are
removed on `next` until Eidos wires them to Daedalus's per-node metrics (ask B10 landed in Daedalus; the wiring is TODO DO-2).
Library stage timing is unchanged; see [stage-timing.md](stage-timing.md).

### Node faults

A node that fails on an Eidos error reports it in `FaultReport`
(`LoadedHost::fault_reports`) with a stable code for the error's kind and a
reason, at the node that failed. The codes are in `eidos_daedalus::faults`
and keep their meaning across releases; they start at 101, clear of the
code 1 that node-specific faults (a reason of the node's own) use:

| Code | Error | Reason |
| --- | --- | --- |
| 101 | `InvalidId` | `invalid Eidos id` |
| 102 | `UnsupportedFormat` | `unsupported frame format` |
| 103 | `FrameNotReadable` | `frame is not host-readable` |
| 104 | `FrameNotWritable` | `frame is not writable` |
| 105 | `IncompatibleFrames` | the error's own (e.g. `magnitude and orientation sizes differ`) |
| 106 | `InvalidRasterRole` | `invalid raster role for the format` |
| 107 | `InvalidFrameDescriptor` | the error's own (e.g. mask prep's `level input is not the half-size level of the frame`) |
| 108 | `InvalidFrameLayout` | `invalid frame layout` |
| 109 | `InvalidOperationPort` | the error's own |
| 110 | `OperationFailed` | `operation failed` |
| 111 | `AllocationFailed` | `allocation failed` |
| 112 | `Io` | `IO error` |

A catalog node also writes the op's full error to the fault detail
(`LoadedHost::fault_detail`).

## ArUco and AprilTag stages

One node per stage, in pipeline order. AprilTag families are dictionaries of
the same pipeline: every node and template takes them through `dictionary`.

| Node id | Inputs | Outputs | Stage |
| --- | --- | --- | --- |
| `eidos:aruco.mask_prep` | `frame`, `level?` | `mask` | `ArucoMaskPrep::apply` |
| `eidos:aruco.mask_prep_runs` | `frame`, `level?` | `runs` | `ArucoMaskPrep::apply_runs_into` |
| `eidos:aruco.quads` | `mask` | `quads` | `CandidateQuadFinder::apply` |
| `eidos:aruco.quads_from_runs` | `runs` | `quads` | `CandidateQuadFinder::apply_runs_into` |
| `eidos:aruco.decode` | `frame`, `quads` | `detections` | `QuadDetectionDecoder` with a `QuadDecodePolicy` |
| `eidos:aruco.validate` | `frame`, `detections` | `detections`, `rejected` | `MarkerValidator` |
| `eidos:aruco.refine` | `frame`, `detections` | `refined_corners`, `detections` | `CornerRefiner`; `detections` out is the input with the refined corners in its `refined` |
| `eidos:aruco.pose` | `detections`, `refined_corners` (optional), `camera` (optional) | `poses`, `solutions` | `TagPoseEstimator::apply_solutions_into`, on the refined corners: `refined_corners` when connected, else the detections' own `refined`; on the decoded corners when there are neither |
| `eidos:aruco.multi_tag_pose` | `detections`, `refined_corners` (optional), `known_tags`, `camera` (optional), `extrinsics` (optional) | `camera_pose` | `MultiTagPoseEstimator::apply_into` on the best corners there are (`Detections::best_corners`: `refined_corners` when connected, else the detections' `refined`, else their sub-pixel, else the decoded corners); `camera_pose.corners` says which (`connected`, `refined`, `subpixel`, `integer`; `none` for a pose not solved from this frame's tags) |
| `eidos:detectors.track_plan` | `frame` | `track` (`eidos:track_state`), `full_frame` (conditional), `windows` (conditional, `eidos:track_windows`), `probation`, `search_frame`, `sliced_quads` (inactive on next until Styx row progress, B2; never written), `coarse_windows`, `band_windows` (conditional) | Tracked stage 1: the change cue and `TagTracker::plan_frame`; holds the tracker |
| `eidos:detectors.track_windows` | `frame`, `windows` (optional), `full_quads` (optional) | `quads` (conditional) | `TrackWindowSearch::apply_windows_into`: candidate quads inside the track windows; without windows it passes `full_quads` on |
| `eidos:detectors.track_loss` | `frame`, `track`, `windows`, `detections`, `refined_corners` | `second_frame`, `recovery_windows`, `full_frame` (all conditional) | A missed track: recovery windows (`recover`) or a full search of the same frame (`same_frame`) |
| `eidos:detectors.track_coarse` | `frame`, `track`, `windows` (from the plan's `coarse_windows`), `second_frame` (optional) | `detections`, `rejected`, `refined_corners` (all conditional) | The coarse pass (`TrackedTagDetector::coarse_detections_into`): the level below the mask's, on the first tracked frame after every full search whose planned windows leave room for it (`coarse_fits`) |
| `eidos:detectors.track_fine_windows` | `frame`, `track`, `windows` (optional), `full_frame` (optional), `detections`, `rejected`, `refined_corners` | `detections`, `rejected`, `refined_corners` | The full-resolution part of a pass: the windows of the tracks marked `TagTrack::full_res` on the frame itself, then on the level when they read nothing (`TrackedTagDetector::fine_tracked_into`); on a full search the predicted windows of the marked tracks it did not read (`fine_windows_into`) |
| `eidos:detectors.track_fine_band` | `frame`, `track`, `windows` (from the plan's `band_windows`), `second_frame` (optional) | `detections`, `rejected`, `refined_corners` (all conditional) | One full-resolution band of the frame (`TrackedTagDetector::fine_band_into`) on a light tracked frame (`fine_band_fits`) that runs no second pass and no coarse pass |
| `eidos:detectors.track_update` | `track`, `detections`, `rejected`, `refined_corners`, `second_*`, `coarse_*`, `band_*` (optional) | `detections`, `rejected`, `refined_corners` | The second pass, the coarse pass and the band joined in (`merge_new_detections`, `mark_unreadable_tracks`), then `TagTracker::update` and `TagTracker::mark_full_res_sightings` |

**Pose through the lens model.** Both pose nodes unproject the corners
through the configured lens model, `pinhole` (Brown-Conrady, OpenCV's
8-coefficient model) or `fisheye` (equidistant, `cv::fisheye`'s `k1` to
`k4`), inverting it by Newton's method, solve each tag's two IPPE poses
(Collins and Bartoli's planar solution), and refine both by
Levenberg-Marquardt against the corners in the distorted image through the
same model. `solutions` reports the better refined pose, the other
closed-form IPPE branch when distinct and projectable, and each pose's
RMS reprojection error in pixels. The [ambiguity score](pose.md) compares
the two initial fits with a corner noise floor and weights them by their
rotation separation. A score near 1 means two distinct poses fit the
corners about equally well. `poses` holds each best fit. The tag frame has its
origin at the marker centre, `x` along the top edge (corner 0 to 1), `y`
down the left edge (corner 0 to 3) and `z` into the marker; poses are
`camera_from_tag` in the optical frame (`x` right, `y` down, `z` forward);
see [`docs/pose.md`](pose.md#frames-and-naming).

**Camera input.** The camera is one structured value on the `camera`
input (`eidos:camera_calibration`, `types::CameraCalibration`): `lens`
(`pinhole` or `fisheye`), `fx`, `fy`, `cx`, `cy`, `skew` (pixels), `k1` to
`k6`, `p1`, `p2` (pinhole: Brown-Conrady, `k1`, `k2`, `k3` over `k4`, `k5`,
`k6`, tangential `p1`, `p2`; fisheye: equidistant `k1` to `k4`), and
`width`, `height`, the image size the intrinsics are for (0 accepts any).
Connect it to a held host input (the host pushes it once, and again when
it changes) or give it as a graph constant, for example `{"lens":
"fisheye", "fx": 430.0, "fy": 431.0, "cx": 641.5, "cy": 398.25, "k1":
-0.035, "k2": 0.006, "k3": -0.0021, "k4": 0.0003, "width": 1280,
"height": 800}` (omitted fields are 0, the lens `pinhole`). A camera whose
lens is not known sends `"lens": "unknown"`: it is not calibrated even with
`fx` and `fy` set, so the pose nodes solve nothing for it, and
`mapping.live_map`'s `auto` self-calibration takes no hint from it and
chooses the lens from the views. The node takes
it by value: it is a small `Copy` struct, so each frame copies it and
allocates nothing.

**Prior.** An uncalibrated camera (`fx` or `fy` 0) may carry a `prior`: a
camera of the same make and lens, for `mapping.live_map`'s self-calibration to
start from and be pulled toward. It is not this unit's calibration, so it is
never applied as one (the pose nodes still solve nothing for it). JSON:
`"prior": {"fx": 566.5, "fy": 565.4, "cx": 627.3, "cy": 351.8, "k1": -0.0156,
"k2": 0.0281, "k3": -0.0134, "k4": 0.0015, "width": 1280, "height": 800,
"sigma": 0.05, "sigma_principal": 0.02, "sigma_distortion": 0.05}`. Its
intrinsics and lens coefficients are at `width` x `height` (0: the frame's
size, no scaling) and use the camera's `lens`; the prior is scaled to the frame
(`fx` and `cx` with the width, `fy` and `cy` with the height). The sigmas are
1-sigma: `sigma` is relative, for `fx` and `fy` (default 0.05);
`sigma_principal` is a fraction of the image size, for `cx` and `cy` (default
0.02, 2 % of the width and the height); `sigma_distortion` is absolute, for each
lens coefficient (default 0.05). A prior with `fx` or `fy` 0, or with a sigma
not above 0, is an error (the node reports it). A calibrated camera ignores
it. Without a `prior` the self-calibration starts from Zhang's closed form and
has no pull.

**Uncalibrated.** The pose nodes never assume a camera: without a
`camera` input, with `fx` or `fy` 0, or with any non-finite camera value,
nothing is solved. `solutions.status` (and `camera_pose.status`) is then
`uncalibrated` instead of `calibrated` (`image_size_mismatch` for a camera
whose `width` and `height` are not the frame's), the `solutions` and
`poses` lists are empty, and `camera_pose.valid` is false.
There is no angle-only or relative output while uncalibrated: without the
intrinsics the corners give neither a metric translation nor a rotation.
The stage API reports the same through `CalibrationStatus`
(`CameraCalibration::status`): `TagPoseEstimator::apply_solutions_into` and
`MultiTagPoseEstimator::apply_into` set it on their outputs, while
`TagPoseEstimator::apply` and `apply_refined_into`, whose `TagPoses` have no
status, return an error.

**Camera pose from known tags.** `aruco.multi_tag_pose` takes
`known_tags` (`eidos:known_tag_poses`): a list of `{id, side,
reference_from_tag}`, each tag's id, edge length (in the reference frame's
length unit) and pose in a reference frame the caller defines
(`reference_from_tag: {translation: {x, y, z}, rotation: {w, x, y, z}}`,
tag frame as above). A tag may carry its placement error as well:
`placement_covariance` (36 values, row-major, the 6 x 6 left perturbation
`[rx, ry, rz, tx, ty, tz]` of `reference_from_tag` in the reference frame, as
the pose outputs), or the shorthand `placement_sigma_m` and
`placement_sigma_rad` (1 sigma, about the tag's own centre and in the tag's
axes: a rotation of the tag about its centre leaves the centre in place, and
a translation moves it along the tag's axes; the covariance is the tag's
adjoint applied to that local diagonal). A tag without either is exact.
The joint covariance (`covariance` of `eidos:multi_tag_pose`) includes each
tag's placement. Give it as a graph constant or build it in Rust
(`types::KnownTagPoses`, `KnownTagPoses::from_known_tags`). The node
solves every known tag on its own, scores each tag's two poses as camera
hypotheses against all tags, refines the best few on all tags with a
Cauchy loss, keeps the one that explains them best, then refines with a
Huber loss on the tags it explains: a tag whose corners stay off by more
than 4 px (root mean square) is an outlier.
`camera_pose` (`eidos:multi_tag_pose`) holds `camera_from_reference` and
`reference_from_camera`, `reference_from_rig` (with `has_rig`) when the
`extrinsics` input (`eidos:camera_extrinsics`, `{rig_from_camera:
{translation, rotation}}`, the camera's optical frame on the body it is
fixed to) is given, the inlier error and count, the ambiguity (with one
tag, that tag's own), unknown and unsolved tag counts, and per tag its own
pose, its pose implied by the joint solution, its error under it and
whether it was an inlier. The stage is rebuilt only when the known tags or
the config change.

**Coplanar tags and the mirror.** One or two tags far off, all in one
plane, fit two camera poses nearly equally: the plane's normal reflected
about the line of sight (for one tag, its two IPPE poses). The second may
be 2 to 5 m and 20 to 50 degrees from the first, and a plain refine from
the tags' hypotheses can settle on the worse of the two. When the inlier
tags lie in one plane (normals within 5 degrees, offsets within 5 % of
their extent) the node also refines from the mirrored start and keeps both
minima; the better fit is the pose. `camera_pose.mirror` says what came of
it: `unique` (no mirror, or the pose beats it by `mirror_odds` on the
corners: a likelihood ratio with the corner noise estimated from the fit,
`exp((1/r^2 - 1)(8k - 6)/2)` for `k` inlier tags and `mirror_ratio` `r` the
pose's RMS error over the mirror's), `disambiguated` (the up prior
decided, below), or `ambiguous` (neither decided: the pose is reported but
not valid; `export.apriltag_json` writes it with its mirror, below).
`mirror_ratio` and `alternative` (`camera_from_reference`,
`reference_from_camera`, `reference_from_rig`, `rms_px` of the other
minimum) are set whenever there was a mirror; a robot needs only `valid`
and `mirror`. A pose kept as `unique` with its mirror gets the two minima's
mixture as its covariance (as one tag's two poses do), so a pose that is
the mirror after all sits inside its own spread. An `ambiguous` pose gets
that mixture too, the only pose that is not valid and has a covariance.

The up prior: with `rig_level` set and the `extrinsics` input given, the
rig's +z is taken to be the known tags' +z to within `rig_tilt_sigma_deg`
(a robot on a flat field). Each branch's tilt (the angle between its rig
up and the reference's) gives the prior's log odds `(tilt_b^2 -
tilt_a^2)/(2 sigma^2)`, added to the corners'; the prior takes part only
when the two branches' ups are 6 sigma apart or more and the nearer is
within 3 sigma of level. A branch so chosen, or one the prior moved the
pose to, is `disambiguated` and valid. Only coplanar sets of 1 or 2 tags
(rarely 3) run the second solve. On a rendered 13 s drive's front camera
(784 frames, 461 posed, tags at up to 6 m): 24 frames that had settled on
the mirror (1.2 to 4.2 m off) come out 0.03 to 0.23 m off, the 22 left
ambiguous are refused without the prior and all decided with it, and the
68 frames of three or more tags are unchanged, bit for bit; the second
solve adds 4.9 us per posed frame on average (p95 17 us, max 31 us) to a
27 us solve.

**Up from an IMU.** The flat floor is an assumption about the field and the
mount; an IMU measures up. Both pose nodes (`aruco.multi_tag_pose` and
`detectors.apriltag_pose`) take an optional `up_prior` input
(`eidos:up_prior { timestamp_ns: u64, x, y, z, sigma_rad: f64, valid: bool }`:
world up in the rig's axes, or the camera's without extrinsics, its 1 sigma in
radians, and the time it is for). The IMU node `eidos:localization.imu_attitude`
makes it: one `HeadingEstimator` per board (run one node per board), inputs
`frame` (optional, only for its timestamp), `imu_batch` (`lemnos:imu_batch`) or
`imu`, and the mount config (`board_from_imu_{qw,qx,qy,qz}`,
`rig_from_board_{qw,qx,qy,qz}`, defaults identity; `rig_from_board` is the
camera's rig mount times the camera's place on its board,
`rig_from_camera * camera_from_board`). It outputs, at the frame's own timestamp
(without a frame, the newest reading's) and from one interpolation
(`HeadingEstimator::estimate_and_up`), `up` (`eidos:up_prior`, turned into the
rig's axes; `valid` false before the IMU has up or more than 50 ms past the
newest reading) and `heading` (`eidos:heading`, below). A pose node takes the
input when it
is valid, its sigma finite and its timestamp within `UP_PRIOR_MAX_SKEW_NS`
(50 ms) of the detections' stamp; the prior's sigma is then the input's and
`rig_tilt_sigma_deg` in quadrature (vision's own tilt error and the mount's).
Otherwise the flat floor (`rig_level` with extrinsics) is the fallback, else no
prior (`aruco::resolve_up_prior`). The IMU path needs no level mount or floor:
with the camera pitched on its robot and extrinsics that say it is level, the
pose node's rig tilts with the camera, and so does the IMU's up, turned by the
same assumed mount; the flat floor then judges by a wrong up.

**One IMU estimator, heading too.** `heading` is `eidos:heading
{ timestamp_ns: u64, heading_rad, yaw_rate_rad_s, sigma_rad: f64, ahead_ns: u64,
bias_learnt, valid, live: bool, lost, newest_ns: u64, newest_heading_rad: f64 }`:
the turn about up at the
time (continuous, from the estimator's first reading), its rate and 1 sigma, how
far past the newest gyro reading it was carried (`ahead_ns`, 0 inside), whether a
still window gave the gyro bias, whether the heading is usable (`valid`), whether
the IMU counts this tick (`live`: the newest batch was valid), the readings
reported lost, and the newest reading this tick brought (`newest_ns`, 0 without
one) with the heading there (`newest_heading_rad`, where `multi_pose_fuse`
coasts to). `localization.imu_fuse` and `localization.multi_pose_fuse` take optional
`heading` and `up` inputs: with `heading` wired they run on it and never feed or
query their own estimator (it stays idle), take up for flip rejection from `up`
only, and ignore their mount fields (`board_from_imu_*`, `rig_from_board_*`: the
IMU node's count). Unwired, they are as before. On the same readings and frames
the fused pose and status are the same, bit for bit (tests
`fusion_nodes_on_the_imu_nodes_heading_match_their_own_estimator_bit_for_bit`,
and the rendered drive's batch coasting run in lockstep both ways). Heading at
another time than the IMU node's (a `multi_pose_fuse` source on another clock) is
carried by `yaw_rate_rad_s`, within 50 ms; a tick without a `heading` keeps the
last one. Both fusion nodes keep a stamped `up` for frames within 50 ms
of it. An invalid reading clears it. An unstamped reading applies only on
its own tick. The IMU node costs one interpolation per frame (two when the frame is
not at the newest reading). Test `one_imu_node_feeds_the_pose_nodes_up_prior_and_imu_fuses_heading`
wires one IMU node to `aruco.multi_tag_pose`'s `up_prior` and `imu_fuse`'s
`heading` and `up` in one graph.

Up's sigma (`HeadingEstimator::up(t_ns)`, `UpEstimate { up_board, sigma_rad,
status }`): the low-pass of the gated accelerometer readings' noise
(`accel_noise_density`, 175 ug/sqrt(Hz)), or the gate's tilt (8.1 deg) from a
single reading, grown by the gyro's noise and the bias's spread over the time
since the last gated reading, plus two terms the readings cannot show: the
accelerometer's offset (`accel_bias`, 0.003 g, one sigma; an uncalibrated part
should use its datasheet offset) and the rig's own acceleration passed as
gravity (`accel_motion`, 0.01 g: a gentle speed-up passes the gate). On the
rendered drive's front board (1 kHz) up is 0.17 to 0.65 deg off the truth
(p50 0.33, p95 0.61), its sigma 0.60 to 0.61 deg from the seventh frame on
(about 8 deg on the first six, from single readings): every frame within 1.1
sigma. Through the pose node on that drive the IMU's up decides the same 22
frames as the flat floor, with the same poses. With the extrinsics wrong by a
pitch of 15 deg (the camera is level, the extrinsics say pitched, and
`rig_from_board` takes the same wrong mount) the flat floor keeps 16 poses over
1 m off and at 20 deg 90; the IMU's up keeps the right-mount result, 461 kept,
one over 1 m. The node costs 6 us per frame (p50; p95 13 us) for 17 ms of 1 kHz
readings.

**Pyramid levels.** The mask nodes threshold the frame's pyramid level at
`pyramid_level` (default 1, the half-size level a Styx ISP producer attaches as
`StyxFrame::second()`, or built in process by `eidos:pyramid.build`). When the
frame carries no prebuilt level at `pyramid_level`, `downscale_missing`
(default true) box-downscales it in the node; false thresholds the full frame
instead. The mask and runs record where they sit (`PyramidPlacement`),
and the quad nodes rescale their quads to the full frame with
`scale_coord_between_levels`, where decode, validation and refinement read
the pixels. They also hand on sub-pixel
corners (`rescale_quads_subpixel`: the contour's pixel-edge outline mapped
with the level's pixel centres), which decode samples at, and validation
and refinement start from; without them small markers found on the
half-size level are sampled about 1.5 px off.

**Corner order.** Every detection the graph outputs lists its corners in
marker order: corner 0 is the tag's top-left corner as printed, then
top-right, bottom-right and bottom-left, clockwise on screen (`y` down),
whatever the tag's rotation in the image (`docs/pose.md`, "Tag (object)
frame and corner order", with the mappings to the AprilTag library and
OpenCV). The quads from `aruco.quads*` start at whichever
corner the contour reached first and may run either way; `aruco.decode`
(and `aruco.decode_bit_grids`) makes each one clockwise, decodes it and
applies the decoded rotation to the integer and sub-pixel corners alike,
so `detections`, `refined_corners` and `poses` follow the same physical
corner from frame to frame. A detection's `rotation` is relative to its
reported corners and is therefore always 0. Before this, `detections`
carried the candidate quad's corner order and the decoded rotation
relative to it, and corner 0 moved between frames.

**Node state.** Each node keeps its stage object (rebuilt only when its
config changes), scratch and outputs in its node state. Outputs are pooled
`Arc`s that a node rewrites once the graph has dropped them, so a running
graph allocates nothing in Eidos code per frame;
`crates/daedalus/tests/zero_alloc.rs` checks it with a counting allocator.

### Parameters

Config ports, each with a typed schema, a default and, for numbers, a range
in the field's `PortDecl::rule` and a `PortDecl::description`. The
main nodes also declare a `label`, a `unit` (where a value has one), a
`group` (its stage or section) and an `advanced` flag, as the
`PortDecl` fields `label`, `unit`, `group` and `advanced` (a boolean). A UI
shows the ports with `advanced` false first and folds the rest. The nodes
are `eidos:detectors.track_plan` (groups: mask prep, candidate quads,
decode, validation, refinement, tracking), `eidos:mapping.live_map`,
`eidos:dense.map` and `eidos:calibration.camera`; the Daedalus port
attributes are in `docs/node-authoring.md`.
Out-of-range values are clamped. The configs derive Daedalus's
`NodeConfig`, so a node decodes them only when a constant or an incoming
value changes. Enum ports (`dictionary`, `sampler`) name their registered
enum type (`eidos:aruco_dictionary`, `eidos:aruco_sampler`, whose schemas list
the variants) and take a variant by name, case-insensitive, or by index.

`aruco.mask_prep`, `aruco.mask_prep_runs` (`MaskPrepConfig`). The optional
`level` input is the frame's half-size level, paired with the frame by the
host (Styx `next` frames carry no companions; an ISP output of the same job
shares the frame's entry id). It is read in place, must be half the frame's
size (either rounding), and a coarser `pyramid_level` is built from it.
Without it the node falls back to the frame itself:

| Port | Type | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| `radius` | int | 3 | 1..=15 | Mean window radius; the window is `2r+1` wide |
| `offset` | int | 7 | -255..=255 | Subtracted from the local mean |
| `invert` | bool | true | | Dark pixels (marker borders) are foreground |
| `pyramid_level` | int | 1 | 0..=3 | Level to threshold: 0 full frame, 1 half, 2 quarter |
| `downscale_missing` | bool | true | | When the level is not wired in: downscale in the node (from `level` when given), or use the closest level there is (`level`, else the full frame) |

`aruco.quads`, `aruco.quads_from_runs` (`QuadConfig`), in pixels of the mask's level:

| Port | Type | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| `min_width`, `min_height` | int | 4 | 1..=4096 | Smallest candidate bounding box |
| `min_points` | int | 4 | 4..=100000 | Fewest contour points |
| `dp_fraction_x1000` | int | 50 | 1..=500 | Douglas-Peucker tolerance, thousandths of the perimeter |
| `dp_min_x100` | int | 100 | 0..=10000 | Smallest Douglas-Peucker tolerance, hundredths of a pixel |
| `solid_max_side` | int | 12 | 0..=65535 | Runs route: components without a hole are skipped from this bounding-box side on; 0 traces all, like the mask route |
| `hull_fallback_min_side` | int | 12 | 0..=65535 | Contours from this bounding-box side on with 5 to 8 Douglas-Peucker vertices are retried on the hull of those vertices (below 16 px only when the contour encloses at least 88% of that quad); 0 turns it off |
| `min_side` | int | 0 | 0..=65535 | Runs route: components whose larger bounding-box side is under this are skipped; 0 keeps every component. The tracked groups fix it at 6 on their level searches (`TrackedTagDetector`'s level floor), so the group's searches trace the components `TrackedTagDetector` traces |

`aruco.decode` (`DecodeConfig`):

| Port | Type | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| `dictionary` | enum | `aruco_4x4_50` | | `aruco_{4x4,5x5,6x6,7x7}_{50,100,250,1000}`, `aruco_original`, `aruco_mip_36h12`, `apriltag_16h5`, `apriltag_25h9`, `apriltag_36h10`, `apriltag_36h11` |
| `sampler` | enum | `mean3x3_otsu` | | `point`, `cross5_mean`, `mean3x3`, `mean3x3_otsu`, `mean3x3_border_adaptive`, `mean3x3_border_sweep3`, `mean3x3_minmax`, `mean3x3_threshold_sweep5`, `mean3x3_threshold_sweep7`, `mean3x3_best_hamming`, `mean3x3_best_hamming_perspective` |
| `threshold` | int | 128 | 0..=255 | Threshold of the fixed-threshold samplers, fallback of the adaptive ones |
| `max_correction_bits` | int | -1 | -1..=64 | Most corrected bits; -1 is the dictionary's own maximum |
| `validate` | bool | true | | Built-in validation with the default gates; turn off when `aruco.validate` follows |
| `refine_weak` | bool | true | | Refine the corners of weak decodes (one bit past the correction limit, or more corrections than validation allows) and decode them again |
| `require_dark_border` | bool | true | | Reject quads whose sampled border is mostly bright at the Otsu level before the dictionary lookup |

`aruco.validate` (`ValidateConfig`, OpenCV-equivalent defaults):

| Port | Type | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| `dictionary` | enum | `aruco_4x4_50` | | As for decode |
| `require_convex` | bool | true | | Reject quads that are not strictly convex |
| `min_perimeter_permille` | int | 38 | 0..=4000 | Of the frame's larger side (48 px of perimeter at 1280 wide, a 12 px side); 0 turns it off |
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
| `polish_radius` | float | 3 | 0..=15.75 | Largest polishing radius; 0 skips polishing |
| `min_step` | float | 4 | 0..=255 | Weakest accepted edge step |
| `max_side_samples` | int | 32 | 4..=64 | Edge points per side |
| `input_transfer` | enum | `from_frame` | | `from_frame`, `linear`, `srgb`, `bt709`: the curve undone before edges are located |

**Input transfer.** The refiner locates each edge in linear light: blur
spreads light, so an edge read on gamma-encoded codes sits toward its dark
side (0.15 to 0.19 px on sRGB frames, tags 1 to 2% small). With
`from_frame` (the default) it reads the curve from the frame's colour space
and range: sRGB frames through the sRGB curve, BT.601/709/2020 frames
through the BT.709 one (limited range is folded in), and frames of unknown
colour space as they are, unchanged from before. `linear` reads codes as
light, and `srgb` and `bt709` force those curves whatever the frame says.
A camera whose frames are gamma-encoded but declare no colour space should
set `input_transfer`; a library caller can instead pass the camera's own
tone curve as a table (`eidos_aruco::InputTransfer::Table`, built with
`LinearizationTable::new` from 256 code levels or
`LinearizationTable::from_encode_knots` from the curve's knots, and checked
once when it is built). Thresholds, quads and decoding read codes either
way; only refinement changes. The detector groups and tracked groups have
the same port.

`aruco.pose` (`PoseConfig`): `tag_size_m` (float, 0.1, 0.000001..=1000,
the marker's black square, in the unit the translations come out in) and
`refine_iterations` (int, 20, 0..=1000; 0 keeps the IPPE poses). The
camera is the `camera` input, not a config port.

`aruco.multi_tag_pose` (`MultiTagPoseConfig`; the camera, extrinsics and
known tags are inputs). Its solver settings are fixed: 20 steps refining each
tag's own pose, 30 steps of each joint refinement, a Huber threshold of 2 px, a
tag is an outlier past 4 px root mean square, and a valid pose needs 1 inlier
tag. The ports are the calibration uncertainty (`calibration_uncertainty`) and
its sigmas (`focal_sigma_px`, `principal_sigma_px`, `distortion_sigma`), and
the coplanar mirror check: `mirror_odds` (float, 100, 1..=1000000; the odds
by which a pose must beat its mirror, 100 being a mirror RMS error at least
1/0.42 of the pose's with one tag, 1/0.72 with two, 1/0.81 with three),
`rig_level` (bool, false; the flat-floor up prior, needs the `extrinsics`
input; the fallback when the `up_prior` input is absent or not usable) and
`rig_tilt_sigma_deg` (float, 2, 0..=90; the flat floor's 1 sigma, and the
spread added in quadrature to the `up_prior` input's).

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

### Tracked detector groups

`eidos:detectors.aruco_tracked` (`aruco_4x4_50`) and
`eidos:detectors.apriltag_tracked` (`apriltag_36h11`) are the detector
groups with tag tracking: the same input, the same outputs, every config
port of the detector group (same names, defaults and meaning; decode's own
`validate` is always off, as in the group) plus the
tracking ports below. A host swaps one for the other without rewiring, or
picks with `templates::SearchMode`. Inside are stage nodes, one per stage,
which the planner expands the group into, so each stage has its own node
telemetry (`handler_duration` per stage at `MetricsLevel::Detailed`):

```text
track_plan --full_frame?--> mask_prep_runs --> quads_from_runs --full_quads--+
    |  +-----windows?-------------------------------------------------> track_windows
    |                                                                      | quads
    |                                         decode --> validate --> refine
    |                                                       |
    |                                                track_fine_windows
    |                                                       | detections, refined_corners
    +--track--> track_loss <--------------------------------+
    |             +--full_frame?--> mask_prep_runs --> quads_from_runs --full_quads--+
    |             +--second_frame?, recovery_windows?----------------------> track_windows
    |                                                                          | quads
    |                                         decode --> validate --> refine
    |                                                track_fine_windows (second_*)
    +--track--> track_coarse --> detections, rejected, refined_corners (coarse_*)
    +--track--> track_fine_band --> detections, rejected, refined_corners (band_*)
    +--track--> track_update <-- detections, rejected, refined_corners, second_*, coarse_*, band_*
                     +--> detections, rejected, refined_corners (the group's outputs)
```

Every stage that reads pixels also reads the group's `frame` input.


- **`detectors.track_plan`** (the group's config: its detector is the
  group's one `TrackedTagDetector`) runs the change cue and
  `TagTracker::plan_frame`. The cue reads native rows as slices (same
  samples and change values as before; about 20 us a frame less on the host,
  see `docs/stage-timing.md`). On a full search it outputs the frame
  (`full_frame`, and `search_frame`, which runs `aruco.mask_prep_runs` and
  `aruco.quads_from_runs` on the whole level); on a tracked frame it outputs
  the track windows (`windows`). It owns the tracker and hands it to the
  later stages on `track` (`eidos:track_state`, one shared value per group
  instance). Daedalus graphs are acyclic, so the update cannot hand the
  tracker back to the next frame's plan as a value of its own; the stages
  of one graph run one after the other, so the lock in `TrackState` is
  never contended. Changing a tracking port, `pyramid_level` or
  `downscale_missing` rebuilds the tracker and drops the tracks; the stage
  ports rebuild only their stage.
- **`detectors.track_windows`** (`MaskPrepConfig` and `QuadConfig`;
  sub-pixel corners are always on) runs `eidos_detectors::aruco::TrackWindowSearch`,
  mask prep and the quad search inside the windows, and outputs quads like
  `aruco.quads_from_runs`; on a full search it passes the full search's
  quads on unchanged. Then `aruco.decode` (its own validation off),
  `aruco.validate` and `aruco.refine`, as in the untracked group.
- **`detectors.track_loss`** runs on tracked frames only. When the tracked
  pass missed a track it starts the second pass: with `recover` the
  widened recovery windows (`recovery_windows`, and the frame on
  `second_frame`), searched by a second `track_windows`; with `same_frame`
  the frame on `full_frame` for a second `mask_prep_runs` and
  `quads_from_runs`, passed on by that second `track_windows`. A second
  decode, validate and refine follow.
- **`detectors.track_coarse`** runs the coarse pass (`eidos_detectors::aruco::CoarseSearch`, mask prep
  and the quad search on the level below the mask's) and decodes, validates
  and refines its quads with the group's stages, on the first tracked frame
  after every full search whose planned windows (`coarse_windows`, from the
  plan, which sends them only on the frames the pass can run) leave room for it (`coarse_fits`: their area at most a quarter of the
  level) and that runs no second pass (`second_frame` from
  `detectors.track_loss`); the due flag lives in `TrackState`. On other frames it outputs
  nothing.
- **`detectors.track_fine_windows`** follows each
  pass's refine. A track whose tag was read from a full-resolution quad the
  level did not read is marked `TagTrack::full_res` (until it grows to 32 px
  or ends); `detectors.track_windows` leaves its windows out (`TrackWindows::full_res`),
  and this node searches them on the frame itself, then on the level the
  ones that read nothing, and merges the new detections into the pass's.
  On a full search it searches the predicted windows of the marked tracks
  the full search did not read, within 8192 px in all. The frame's
  detections it adds are recorded in `TrackState` for the update.
- **`detectors.track_fine_band`** searches one
  112-row band of the frame at full resolution (12 bands cover 1280x800)
  on a tracked frame whose planned windows cover at most a sixteenth of the
  level (`fine_band_fits`) and that runs no second pass and no coarse pass;
  the next band is due after it.
- **`detectors.track_update`** joins the second pass in (the recovery's new
  detections, `merge_new_detections`, and the tracks whose recovery window
  held an unreadable quad, `mark_unreadable_tracks`; or the same-frame full
  search's detections in place of the first pass's), then the coarse pass's
  and the band's new detections, runs `TagTracker::update`, marks the tracks
  read from full-resolution quads (`TagTracker::mark_full_res_sightings`),
  and outputs the frame's detections.

Nodes on a path that does not run on a frame are skipped (conditional
outputs, required inputs): a tracked frame without a loss runs 8 nodes
(plan, window search, decode, validate, refine, full-resolution windows,
loss, update) and the band on a light frame, a full search 9. The group reports exactly what
`eidos_detectors::aruco::TrackedTagDetector` reports: the same
detections, sub-pixel and refined corners and rejections, in the same
order, on every frame (`tests/tracked_stages.rs`, on every loss policy, on
synthetic scenes, a tag too thin for the half-size level and the webcam
stills; `aruco_graph_overhead --graph
tracked` on the 36h11 test recording). That node stays registered for
graphs that use it directly. The track table is allocated for
`max_tracks` up front, so tracks starting and ending allocate nothing (the
zero-allocation test covers both forms).

**Frames are read whole.** On Styx `next` a frame is complete when it is
acquired: there is no row progress (`FrameLease::progress`, upstream ask B2),
so every Eidos node reads each frame whole. The tracked groups' sliced-frame
handling (the plan starting a frame on its first rows) was removed on `next`
and comes back with B2 (dev 66b14d66 `crates/daedalus/src/aruco/sliced.rs`,
`tests/sliced_frames.rs`). The `sliced_quads` ports (`detectors.track_plan`
output, `detectors.track_windows` input) and the plan-to-windows `track`
connection are kept so stored graphs keep their shape; they are inactive on
`next` until Styx row progress (B2), and `sliced_quads` is never written. The
library's sliced API (`TrackedTagSlices`, `begin_frame_with`, `rows_ready`)
stays, for a caller that drives it with its own row progress
(`aruco_slice_check`).

**Graphs with several groups.** Daedalus `dev` c927136 schedules node
instances along the edges and keeps each instance's state apart, so any
mix of full and tracked groups and ArUco stage nodes can share one graph,
each reporting what it reports alone (`tests/tracked_stages.rs`). Separate
graphs in an `ExecutionDomain` on one camera work too, and let flat
detectors share their mask prep and quads.

**Sharing (`shareable`).** Daedalus's `#[node(shareable)]`
(`daedalus.node.shareable`) marks a node deterministic and side-effect free:
equal inputs and constants give equal outputs, and running it fewer times
is unobservable. `ExecutionDomain::load_shared` then runs the node
subgraphs several graphs compute identically from the same host inputs
once, in a `shared` upstream graph; a node is shared only when every input
is a host input or a shared node, and the split runs on the graphs as
loaded, before groups are expanded, so it applies to the flat stage graphs
(`templates::detector_graph`), not to group nodes. The ArUco stages
(`aruco.mask_prep`, `.mask_prep_runs`, `.quads`, `.quads_from_runs`,
`.decode`, `.validate`, `.refine`, `.pose`, `.multi_tag_pose`) and
`detectors.track_windows` are `shareable`: their state is the stage object,
scratch and reused outputs. Two flat detector graphs on one camera share
their mask prep and quads (`tests/tracked_stages.rs`); decode differs by
dictionary. `detectors.track_plan`, `track_loss` and `track_update` are not: they hold or change the track table, which
outlives the frame. Every stage of a tracked detector sits behind its
plan, so nothing of it is shared, not even its full search's mask prep
(the plan gates it).

Each frame is either a **full search** (the whole level, exactly the
untracked chain) or a **tracked frame**: mask prep and the quad search run
only in one window per track around its predicted corners (constant
velocity in image space from the last two sightings), grown by the margins
and by a band of `radius + 2` level pixels, merged where windows overlap;
decode, validation and refinement then run on those quads. A frame is a full
search on the first frame, every `full_search_every` frames, after a missed
track (`loss_search`, below), when the sampled grey change from the previous frame
exceeds `change_threshold`, and when `full_search` is true.

| Port | Type | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| `full_search_every` | int | 8 | 1..=100000 | Full search at least every N frames; new tags are found at most N - 1 frames after they appear |
| `roi_margin` | float | 16 | 0..=4096 | Window margin, full-frame pixels, times one plus the frames the track has been missed |
| `roi_margin_side` | float | 0.5 | 0..=16 | Window margin, fraction of the tag's mean side |
| `roi_margin_velocity` | float | 0.75 | 0..=16 | Window margin, fraction of the predicted corner travel |
| `max_tracks` | int | 32 | 1..=4096 | Track capacity; tags past it are reported on full searches only |
| `max_missed_frames` | int | 12 | 0..=1000 | A track missed on more consecutive frames is dropped; until then (dormant) its window is searched every frame |
| `margin_growth_misses` | int | 3 | 0..=1000 | The window margin grows, and recovery's widened window applies, for at most this many misses |
| `prediction_horizon_frames` | int | 3 | 1..=1000 | Constant-velocity prediction extrapolates at most this many frames past the last sighting |
| `loss_search` | enum | `recover` | | `recover` (staged recovery, below), `off`, `next_frame` (the frame after a miss is a full search), `same_frame` (the frame is searched again in full) |
| `recovery_margin_scale` | float | 2 | 1..=64 | `recover`: the widened window's margin, times the track's normal margin |
| `loss_full_search_after` | int | 1 | 0..=1000 | `recover`: full search after this many consecutive blind misses of a track (0 never) |
| `end_tracks_leaving_frame` | bool | true | | `recover`: a missed track whose prediction leaves the frame ends without a search |
| `loss_escalation_change` | float | 12 | 0..=255 | `recover`: a blind miss brings on its full search only on a frame whose change measure reaches this (the scene moved); 0 escalates on every blind miss |
| `change_threshold` | float | 24 | 0..=255 | Mean absolute grey change of sampled pixels that makes a frame a full search; 0 turns the cue off |
| `change_step` | int | 8 | 1..=256 | Grid step of the change cue on the level, pixels |
| `constant_velocity` | bool | true | | Predict with constant velocity; false keeps the last corners |
| `full_search` | bool | false | | Search this frame in full (on demand), keeping the tracks |
| `window_threshold_offset` | int | 3 | -255..=255 | Adaptive-mean offset of the window searches (tracked passes, recovery, and the full-search window pass). Full search keeps the mask stage's offset (7 by default). A lower offset keeps low-contrast tags |

**Track loss.** With `loss_search` `recover` (the default) a track the
tracked pass misses is searched for again on the same frame in a widened
window (`recovery_margin_scale` times its margin) around that track only;
the found tracks keep their windows. A track still missed keeps the
widened window, growing per miss, and a full search follows the tracked
frame on which it reaches `loss_full_search_after` consecutive blind
misses. A miss is not blind when the recovery window held a candidate quad
at the prediction that did not decode (full search reads the same pixels
and fails on the same quad), nor when the frame was a full search, and a
blind miss escalates only on a frame whose change measure reaches
`loss_escalation_change` (the scene moved; on a still frame the tag cannot
have left its window, whose dormant search goes on). A missed track whose
prediction leaves the frame ends at once. On the 36h11
test recording this cuts the track-loss full searches by about 60% and the mean
cost per frame by 12–17% (`docs/stage-timing.md`).

**What a tracked frame guarantees against full search.** A window is
thresholded with the same kernels as the full level, at the window offset,
so a pixel at least the threshold radius inside every window edge that is
not a frame edge gets the same value as on the level at that offset; a quad
is kept only when its corners are outside the window's `radius + 2` band.
So:

- every detection of a tracked frame is an exact detection (same id,
  bit-identical corners) of a full search on that frame at the mask offset
  or at the window offset, decoded and validated on that frame (no state is
  carried over). The rule tests the quad corners, so a connected component
  reaching into the band past its quad corners is the one theoretical
  exception; the 36h11 test recording measures none. A tracked frame can
  report tags that a full search at the mask offset misses: those extras
  are counted, not an error. With `window_threshold_offset` equal to the
  mask offset the windows are a subset of full search again;
- a held tag that a full search at the window offset finds is not lost on a
  tracked frame when its motion stays within the window margin (a tag lost
  this way is only one the window offset's full search also misses, which
  the lower offset causes, not tracking);
- a tracked tag that stays inside its window is found; one that leaves it
  is found the same frame inside its recovery window (`recover`), and
  otherwise missed on that frame and found by the full search of the next
  (`recover` with `loss_full_search_after` 1, and `next_frame`: missed at
  most one frame) or of the same frame (`same_frame`: never missed). With
  `recover` the ways to a longer miss are a tag that jumped while an
  undecodable lookalike quad sat at its prediction, and a tag that left
  its recovery window on a frame whose change measure stayed below
  `loss_escalation_change` (it is then found by its dormant window or the
  next scheduled full search, within `full_search_every - 1` frames); with
  `loss_full_search_after` K > 1, a tag outside its recovery window can be
  missed up to K frames;
- a held tag whose tracked window gives no detection is retried in its window at the mask offset before it is missed (the recovery pass uses the mask offset);
  where both find a tag, the full search's corners stand;
- a new tag is found by the next full search, at most
  `full_search_every - 1` frames after it appears;
- at most `max_tracks` tags are tracked.

`docs/stage-timing.md` has the measurements against full search on the
36h11 test recording (`aruco_video_staged --track`).

### One-node tag pose with preview (`detectors.apriltag_pose`)

`eidos:detectors.apriltag_pose` is the detector, tag pose and preview in one
node, for a live pipeline that wants one box to drop in. Inputs: `frame`,
`camera` (`eidos:camera_calibration`), and optionally `known_tags`,
`extrinsics` and `up_prior` (an IMU's up, as for `aruco.multi_tag_pose`) for
the multi-tag camera pose. Outputs: `annotated_frame` (the
input frame itself when nothing is drawn), `detections`, `refined_corners`,
`poses`, `solutions` and `camera_pose`. It runs the same stages as the
detector groups (`tracked` picks the tracked or the full search) and the
closed-form `f32` square pose, in one pass over the frame.

| Config port | Default | Meaning |
| --- | --- | --- |
| `family` | `apriltag_36h11` | The tag family, a choice (`one_of`) a UI can show as a dropdown; short names (`36h11`, `16h5`, `25h9`, `36h10`, `4x4_50`, ...) are accepted. It can be patched while the graph runs. |
| `tracked` | `true` | Tracked search (full search every `full_search_every` frames, windows in between) or a full search every frame. |
| `pyramid_level` | `1` | The pyramid level the mask stage reads. |
| `full_search_every` | `12` | Frames between full searches in tracked mode. |
| `threads` | `1` | Band workers; 1 runs inline on the calling thread. |
| `tag_size_m` | `0.1651` | Edge length of the tag's black square, in metres. |
| `refine_iterations` | `0` | Levenberg-Marquardt iterations after the closed-form pose; 0 keeps the closed form. |
| `compute_covariance` | `false` | Pose covariance per tag (`poses`, `solutions`). A solved `camera_pose` carries its covariance when available, as `aruco.multi_tag_pose` gives it. |
| `rig_level`, `rig_tilt_sigma_deg` | `false`, `2.0` | The camera pose's up prior, as on `aruco.multi_tag_pose`. |
| `draw_overlay`, `draw_corner_indices`, `draw_tag_ids`, `draw_axes` | `true` | What the preview draws. |
| `axis_length_m`, `label_scale` | `0.08`, `2` | Size of the drawn pose axes and of the labels. |

`detections` and `poses` carry what a host shows per tag: `family`,
`corners`, the pose as translation, quaternion and Euler angles,
`reprojection_error`, `ambiguity` and `decision_margin`.

`eidos:draw.tag_overlay` is the drawing alone: inputs `frame`, `detections`,
`refined_corners`, `poses` and `camera`, output `frame`. It draws the tag
quads (the edge from corner 0 to 1 highlighted), the corner indices, a
`#<id>` label per tag and, with poses and a camera, the projected pose axes,
in one pass with a built-in 5x7 font.

`eidos:export.apriltag_json` turns `detections` and optional `poses` into one
JSON string on its `json` output, for a host that reads scalar values (for
example over the `daedalusd` peek):

```json
{"timestamp_ns":1764892800123456789,"sequence":4321,
 "frame_width":1280,"frame_height":800,"family":"apriltag_36h11",
 "detections":[{"id":3,"corners":[[x,y],[x,y],[x,y],[x,y]],"decision_margin":0.0,"hamming":0}],
 "poses":[{"id":3,"translation":[x,y,z],"quat":[w,x,y,z],"reprojection_error":0.0,"ambiguity":0.0}]}
```

`timestamp_ns` and `sequence` are the source frame's (see the frame stamps
under [Hand-off types](#hand-off-types)).

With `camera_pose` connected the JSON has a `robot_pose`. A valid one:
`{"valid":true,"frame":"rig","translation":[x,y,z],"quat":[w,x,y,z],
"rms_px":r,"ambiguity":a,"inlier_tags":n,"inlier_ids":[...],"outlier_ids":[...]}`
(`frame` is `camera` without extrinsics; `"mirror":"disambiguated"` when
the up prior chose it; `source` and `imu_fused` with a fusion status). An
ambiguous one (a coplanar pose whose mirror fits as well) keeps `valid`
false, so code reading `valid` alone skips it, and carries both candidates
for a viewer: `"status":"ambiguous"`, the chosen pose with the same keys as
a valid one (the real `inlier_tags`), `"mirror_ratio"`, `"alternative":
{"translation":[...],"quat":[...],"rms_px":r}` (in the same frame). A finite
covariance is included for both valid and ambiguous poses. The `covariance` array holds the 36 values of the 6 × 6 matrix in
row-major order, with axes `[rx, ry, rz, tx, ty, tz]`. The left perturbation
is in the reference frame, so the camera and rig have the same covariance
for fixed extrinsics. The numbers use the shortest round-trip decimals.
Other invalid poses carry only the calibration status and zero inliers
alongside `valid: false` and any fusion status.

`crates/benches/src/bin/apriltag_pose_bench.rs` times the node, and
`crates/daedalus/tests/dylib_load.rs` runs all three through the loaded
plugin.

## Calibration, tracking and pose graph nodes

Hand-written nodes for the stable estimation APIs. Their ids, ports and
types are the public contract; the catalog nodes above are generated from
the op crates' descriptors.

| Node id | Inputs | Outputs | Config |
| --- | --- | --- | --- |
| `eidos:calibration.pnp_square` | `corners`: `eidos:image_points` (4, in marker corner order), `camera`: `eidos:camera_calibration` (optional) | `pose`: `eidos:pnp_pose` | `side` (0.1 m), `refine_iterations` (20) |
| `eidos:calibration.pnp` | `object_points`: `eidos:object_points`, `image_points`: `eidos:image_points`, `camera` (optional) | `pose`: `eidos:pnp_pose` | `refine_iterations` (20); the solver is SQPnP (the global minimum for three or more points) |
| `eidos:calibration.pnp_ransac` | `object_points`, `image_points`, `camera` (optional) | `pose`: `eidos:pnp_pose` (inliers are the consensus set) | `max_iterations` (100), `refine_iterations` (20); the sample is three points (P3P), the inlier threshold 8 px, confidence 0.99 and seed 0 (fixed) |
| `eidos:calibration.pnp_refine` | `pose`: `eidos:pnp_pose`, `object_points`, `image_points`, `camera` (optional) | `pose`: `eidos:pnp_pose` | `refine_iterations` (20) |
| `eidos:estimation.sim3_pose_graph` | `graph`: `eidos:sim3_graph` | `solution`: `eidos:sim3_solution` | `max_iterations` (100); the tolerances (1e-10) and the initial damping (1e-4) are fixed |

PnP poses are `camera_from_object`. Without a `camera` the PnP nodes solve
nothing and output `valid: false`. `calibration.pnp_square` gives the
ambiguity of its two IPPE poses. `calibration.pnp_refine` passes its input
pose through unchanged when there is nothing to refine or the refinement finds
no solution.

The Sim(3) graph takes its nodes, edges and anchors as one value. Edge
`measurement` is node `to` seen from node `from` (`S_from^-1 S_to`); every
constraint is isotropic (one sigma each for translation, rotation and
log-scale) and plain least squares.

Types in the table above are in `crates/daedalus/src/types.rs`; `Pose3`
(`{translation, rotation}`) is the pose shape of `eidos:pnp_pose`.

### Pairing camera poses (`localization.multi_pose_fuse`)

Each pose input delivers the latest observation once. When a stamped frame
arrives, the node pairs it with other cameras' latest valid observations up
to `sync_window_ms` older. A missed detection clears that camera. An
unstamped pose counts only on arrival. A tick with only IMU data can coast
but cannot refresh the visual lock. The separate `max_age_ms` limit still
applies against the newest sensor timestamp.

The default `sync_window_ms = 0` follows the slowest active input. For each
camera the node records the last 16 delivery intervals, including frames
without a detection. It uses the upper quartile, capped at twice the
second-shortest interval, plus 10% for jitter. This accounts for regular
two-frame deliveries while ignoring isolated drops. The window starts at
35 ms per camera until three intervals are available. After half a second
of silence a camera stops contributing to the estimate. Four steady 120 fps
cameras use about 9.17 ms. A 30 fps source brings that to about 36.67 ms.
Set a positive window to override the estimate.

A held pose cannot independently confirm the lock it produced. When no
fresh pose agrees with the lock, fusion compares the available sources by
consensus and then by weight. A lone fresh jump still needs corroboration.
For a multi-tag solve the ambiguity is an RMS error ratio. Fusion weights
the source by the reciprocal of its squared ratio, capped at the previous
multi-tag factor of 20. This gives a clearer fit more influence when two
cameras agree on position but differ in how well they separate the rival
pose. An unresolved mirror remains invalid. The output keeps the selected
sources' weighted mean of the original ambiguity scores and newest stamp.

To compare automatic and fixed windows on a recorded four-camera drive,
set `EIDOS_FUSE_REPLAY_DIR` to a directory containing `score.results.jsonl`
and `drive.json` and run the `multi_pose_fuse_replay` test with `--nocapture`.

### Feature points and feature tracks

Hand-written nodes (`crates/daedalus/src/feature_tracks.rs`). Both take an
optional `mask` (an `eidos:mask` of the frame's full size) that keeps only the
corners on its foreground, which is how a region of interest is given.

| Node id | Inputs | Outputs | Config |
| --- | --- | --- | --- |
| `eidos:features.detect_points` | `frame`: `styx:frame`, `mask`: `eidos:mask` (optional) | `points`: `eidos:image_points` | none: Shi-Tomasi, 200 points at least 8 px apart, 32 px cells with 2 points each, quality 0.01, block 3 (fixed; `FeaturePointsConfig::default()`) |
| `eidos:features.track` | `frame`: `styx:frame`, `mask`: `eidos:mask` (optional) | `tracks`: `eidos:feature_tracks` | `window_radius` (7), `pyramid_levels` (4), `max_iterations` (10), `epsilon` (0.01), `min_eigenvalue` (0.001): the LK tracker's window and iteration limits, with a stricter threshold, see below. The detection and replenishment settings are fixed (the detection defaults above, replenish below 0.8 of 200 points, every 5 ticks, 48 cells a tick) |

`eidos:image_points` is `{points: [{x, y}], image: {width, height}}`. Detection
always sets `image` (the size of the frame the points are in). `image` is
optional on input: a graph constant may still be a plain list of `{x, y}`, as
the PnP nodes have always read it. `features.detect_points`
takes the detector's corners (Shi-Tomasi or Harris
through the features crate's `GoodFeatures`, or FAST 9/16 through
`FastDetector`), strongest first, and keeps them at least `min_distance` apart.
It then spreads them over a grid of `cell_size` pixel cells: a first pass
takes one per cell that has none, a second fills the cells up to
`max_per_cell`, and the output stops at `max_points`. The points come out in
that order. The features crate's catalog ops (`eidos:features.good_features`,
`eidos:features.fast`, ...) hand out keypoints (`eidos:keypoints`), which do not
chain into `features.track`; `detect_points` is the step that gives
`eidos:image_points`.

`features.track` keeps tracks across frames. Each tick it follows the previous
tick's points into the frame with the LK tracker (`FeatureLkConfig`), and
drops the ones that did not track, left the frame, or are not finite. When fewer
than `max_points` are left it detects corners and adds them, first in grid cells
with no track and then in cells below `max_per_cell`, each at least
`min_distance` from every live track. A track keeps its id for its whole life
and ids are never reused. The first frame, and a frame of another size, end
every track (ids go on counting). The node is stateful and not `shareable`.
Replenishing is paced: a tick detects when fewer than `replenish_below` of
`max_points` are alive, or when `replenish_every` ticks have passed since the
last detection (0 for never periodically). Detection runs only inside the empty
grid cells, as rectangles (runs of empty cells in a row, each widened by the
detector's margin), and at most `detect_cells` cells a tick: the empty cells are
taken round-robin from where the last tick stopped, so a tick's detection cost is
bounded and every empty cell comes up in turn. Strided grey frames are read in
place: the detector reads the frame's rows at its stride. The
quality level of Shi-Tomasi and Harris is relative to the strongest corner of
each rectangle, not of the frame. A full track set costs the tracker alone.

`features.track` follows its tracks with `FeatureLkConfig`. Its
`min_eigenvalue` of 1e-3 rejects the windows of sensor noise that 1e-4 followed:
on a noisy synthetic room a 1e-4 threshold drifts a median 82 px in 30 frames,
1e-3 0.6 px, with more tracks lost (replenishment makes up for them).

`eidos:feature_tracks` is `{tracks: [{id, x, y, age, status}], summary:
{count, tracked, new, lost}, image: {width, height}}`, where `image` is the
size of the frame the tracks are in. `status` is `new` (age 0, detected this tick)
or `tracked` (followed from the previous frame); `count` is the number of
tracks listed, `tracked` and `new` split it, and `lost` counts the previous
tick's tracks that did not follow.

### Compute backend

The GPU layer is deferred on this line (it lives on `dev` at 66b14d66; see
[`gpu.md`](gpu.md)), so every node runs on the CPU. `dense.map` still takes
`backend` (`eidos:compute_backend`: `auto`, `cpu` or `gpu`) and
`gpu_auto_off` so existing graphs load; `auto` and `cpu` run on the CPU, and
`gpu` runs on the CPU too and logs once that the build has no GPU
(`cpu_no_gpu_build`).

### Dense reconstruction (`dense.map`)

`dense.map` wraps `DenseMapper` (`crates/daedalus/src/dense.rs`), the keyframe
pipeline of `dense_map_replay`. Inputs: `frame` (GREY), `pose`
(`eidos:map_pose`, one per tick from `mapping.live_map`; posed when
`pose.valid`), `calibration` (`eidos:camera_calibration`, optional; without it
`timing.state` is `waiting`). Outputs:

- `timing` (`eidos:dense_timing`, every tick): `state`, `processed`,
  `keyframes`, `dropped_keyframes`, `pending`, `arrived` (keyframes accepted),
  `keyframe_rate` (keyframes finished per frame fed), `budget_ms` (the tick's
  budget in effect), `budget_steps` (the step budget in effect; with one,
  `cost_ms` counts steps), `spacing` (frames the spacing rule asks between
  keyframes), `cost_ms` (measured work per keyframe, EWMA), `sweep_ms`,
  `fill_ms`, `integrate_ms`, `mesh_ms`, `dropped_blocks`, `submaps`, `blocks`,
  `volume_bytes`.
- `depth` (`eidos:dense_depth`, optional, at most `depth_hz`, after a
  keyframe): `frame`, `width`, `height`, `depth_mm` (u16 millimetres, half the
  sweep size, 0 for none), `kind` `metric`, `scale` 1 and `shift` 0 (see
  [Monocular depth](#monocular-depth-mldepth) for relative depth). `dense.map`
  makes its depth from its own plane sweeps and takes no `eidos:dense_depth`
  in, so relative depth never reaches its fusion.
- `mesh_chunk` (`eidos:dense_mesh_chunks`, optional, on the ticks that have
  chunks, the whole mesh: a frozen submap's chunk at its freeze, the open
  volume's at most `mesh_hz` a second): `frame`, `t_ns`, `epoch`, and `chunks`,
  a list of the submap meshes these ticks produced. Each chunk has `submap` (a stable id: the freeze order,
  from 0), `revision`, `kind`, `vertices`, `triangles`, and `positions`,
  `normals`, `grey`, `indices` (f32 LE xyz and normals, u8 grey, u32 LE
  indices, three per triangle), in
  submap-local coordinates. A frozen submap is one chunk (`kind` `frozen`,
  `revision` 0), sent once, when it freezes; a frozen chunk supersedes the
  current chunk of its submap, whatever that chunk's revision. The volume's
  chunk (`kind` `current`, revision 1 and up for each update of the submap) comes
  at each `mesh_hz` update, and replaces the previous one. A chunk is
  `inverse(anchor) x world`: the chunks, moved to the world by their submap's
  transform, are the whole mesh.
  `removed` (a tombstone, empty geometry) is reserved: no submap is dropped or
  merged, so the node never sends one. A batch is only sent when it has chunks;
  a flush at the end of a stream can finish several keyframes in one tick.
- `transforms` (`eidos:dense_transforms`, optional, on the ticks that have
  one): `frame`, `t_ns`, `epoch`, and `entries`, each `submap`, `revision`,
  `pose` (the world-from-submap pose, `{translation, rotation: {w, x, y, z}}`
  as in `eidos:map_pose`). An entry comes when a submap is created (its anchor
  is the pose of its first keyframe, revision 0). Nothing corrects a submap's
  pose yet, so each is sent once. A correction (`DenseMapper::correct_submap`)
  sends the new pose at the next revision and no geometry.
- `status` (`eidos:dense_status`, every tick): `frame`, `t_ns`, `epoch`,
  `keyframes` (finished so far), `submaps` (frozen so far) and `bytes` (the
  mesh geometry the node holds: the volume's last piece, bounded by the
  current submap; not the TSDF, which is `timing.volume_bytes`),
  `backend_detail` (empty: kept for the GPU layer, which is deferred) and
  `lost_volumes` (always 0, for the same reason). Zero, with the last epoch,
  while the node waits.

Epoch: a run's identity. It changes when the node creates a mapper (the first
calibrated frame, or a new config, width or height) and when it drops one
(the calibration is lost). A refit keeps it. The first value is the start
time in nanoseconds (masked to 63 bits). A consumer drops every chunk and
transform it holds when the epoch changes. Within a run the epoch is stable.
`mapping.live_map` has no map generation to reuse, and no map load reaches
this node.

Bounded memory. The node keeps no frozen geometry: a frozen submap leaves as
its chunk, so the geometry it holds is the current submap's, and the whole
mesh is the consumer's (the chunks, moved by their transforms). There is no
whole-mesh output.

Config: `key_every`, `voxel_m`, `min_depth_m`, `max_depth_m`, `planes` (96),
`sweep_up` (the floor family), `sweep_opposite` (off: the ceiling family, a
third more sweep work), `mesh_hz`, `depth_hz`, `budget_ms`, `budget_steps`
(0: the time budget; else that many steps a tick, the same work on any
machine, for tests and replays), `end_frame`, `backend` (`auto`),
`gpu_auto_off` (false; no effect while the GPU layer is deferred).
Defaults are the bench's quality run (96 planes, the floor family alone; 48
planes and the ceiling family before), with the budget below. The other
settings are fixed constants of the node (`dense.rs`): the neighbour window
(`WINDOW` 45 frames, non-causal), 2 neighbour views, the frame downscale
(`HALVINGS` 2) and the coarse-to-fine sweep (`COARSE_*`: 24 planes at one
halving, a band of 4), census radius 3, the textureless fill, the fusion and
volume settings (`DEPTH_WEIGHT_M`, `MAX_WEIGHT`, `MIN_WEIGHT`,
`SUBMAP_KEYFRAMES` 20, `MAX_BLOCKS` 49152, `MIN_COMPONENT` 30), one keyframe
per tick, a queue of 16 (`MAX_PENDING`), and adaptive spacing (`ADAPTIVE_SPACING`).

Budget and keyframe spacing (one core). `dense.map` shares its core with the
tag detection and `mapping.live_map` of the same graph; it never runs on a core
of its own. Its default is a budget of `budget_ms` 2 per tick (one tick per
frame): about a quarter of an 8.3 ms frame at 120 fps, the rest for the tags
(0.3 to 0.6 ms on x86, 0.7 ms p50 and 1.5 ms p99 on the CM5) and `live_map`
(about 5 to 7.5 ms p50 on x86, and more in its window-adjustment spikes). A
keyframe's sweep, fill and integration, and the mesh emit, run in steps until
the tick's budget is spent.

The keyframes are spaced to fit the budget (`ADAPTIVE_SPACING`, always on with a budget). The
work of each keyframe is measured (its steps plus the mesh work since the last
keyframe, an EWMA with weight 0.25), and the next keyframe waits
`ceil(cost_ms / budget_ms)` frames, at least `key_every`. A keyframe needs a
new view (5 cm or 5 degrees from the last keyframe's) unless it has waited
twice the spacing. Until the first keyframe is measured one keyframe is queued
at a time. Keyframes are therefore queued only when the budget can finish them,
and the queue (`MAX_PENDING`, a safety net) should not drop. The sustained keyframe rate is
about `budget_ms / cost_ms` per frame.

Measured on the test video (x86, one core, `dense_map_node_bench --flush 1`,
2042 frames; a keyframe costs about 500 to 600 ms of work):

| mode | keyframes | dropped | tick p50 / p99 / max (ms) | triangles | vertices |
| --- | --- | --- | --- | --- | --- |
| `budget_ms` 0 (whole keyframes) | 331 | 0 | 0.36 / 779 / 1226 | 281,630 | 184,139 |
| adaptive, 2 ms (default) | 8 | 0 | 2.5 / 7.0 / 10.7 | 1,552 | 1,152 |
| adaptive, 4 ms | 17 | 0 | 4.5 / 8.3 / 29.2 | 8,614 | 5,996 |
| adaptive, 8 ms | 34 | 0 | 8.6 / 12.1 / 13.7 | 18,877 | 13,143 |
| 2 ms, `adaptive_spacing` off (a port until the knob cleanup; measured then) | 23 kept, 306 dropped | 306 | 2.6 / 5.5 / 8.4 | 12,619 | 8,835 |

The whole-keyframe run takes 177 s of CPU, the budgeted 2 ms run 10 s, and the
tick p99 includes work outside the budget (frame halving, the keyframe copies
and the mesh packing), so a tick can run a little over `budget_ms`.
One core at 120 fps cannot give meaningful coverage next to the tags and
`live_map`: at 2 ms the video gets 8 keyframes. Without adaptive spacing the
queue drops 306 of 329 keyframes at the same budget.

`budget_ms` 0 is the opt-out: whole keyframes. A keyframe's sweep, fill,
integration and the mesh emit run in one tick, so the tick blocks for a whole
keyframe (about 0.5 s on x86, more on the CM5), and keyframes come every
`key_every` posed frames, dropping the oldest from the queue (or, with a
budget, the most redundant). Use it only where
nothing else runs on the core. A budget with fixed spacing (the earlier
`adaptive_spacing` off) is no longer a setting.

Limits and costs. A keyframe's steps are sliced by the budget (see above);
with `budget_ms` 0 a keyframe is swept and integrated in one call (the depth
code has no slicing): on one x86 core about 375 ms sweep and 88 ms integration
(test video, 323 keyframes, 2042 frames, 237 s wall with 63 mesh emits; longest
tick 2.0 s). One keyframe runs per tick and the queue holds 16; non-causal keyframes wait
45 frames (`WINDOW`) for their neighbours;
`end_frame` (the stream's length, set by the host) flushes the tail with
earlier neighbours, but the keyframes still queued then need ticks to run, so
a host that ends the stream should keep ticking until `pending` is 0. `max_blocks` caps the TSDF
(default 49152, about 6.4 KB a block, so about 300 MB); integration past it
skips new blocks (`dropped_blocks`) and the volume is frozen as a submap, so
the next keyframe starts a fresh volume. The mesh grows with frozen submaps;
the TSDF does not. Peak RSS on the test video: 360 MB.

### Live mapper (`mapping.live_map`)

`mapping.live_map` wraps `eidos_mapping::LiveMapper`, the streaming pose and
map estimator (`crates/mapping/src/api.rs`). Each tick takes a grey frame and
gives the pose of that frame, the map changes since the last tick, a
rate-limited snapshot of the whole map, and the tick's timing.

| Port | Type | Notes |
| --- | --- | --- |
| `frame` | `styx:frame` | GREY luma, read in place |
| `calibration` | `eidos:camera_calibration` (optional) | absent: the node self-calibrates (the window closes on the views' diversity, see below) and reports no pose meanwhile |
| `detections`, `rejected`, `refined_corners` | `eidos:detections`, `eidos:rejected_markers`, `eidos:refined_corners` (optional) | the outputs of a tracked detector group (or the detector group), taken together; `detections` is required when either of the others is connected; without `refined_corners` the mapper reads the detections' own `refined` (else their sub-pixel corners) |
| `extrinsics` | `eidos:camera_extrinsics` (optional) | `rig_from_camera`; adds `rig` to the pose |
| `layout` | `eidos:known_tag_poses` (optional) | known tag poses; the map aligns to them once two placed tags match |
| `map` | `eidos:bytes` (optional) | a saved map (`docs/map-format.md`): the mapper starts from it, with the map's camera, and no self-calibration runs. A new buffer (not an equal one) is a new run |
| `save` | `bool` (optional) | a rising edge saves the map as it stands after that tick (see below) |
| `pose` | `eidos:map_pose` | the frame's `state` and `reason`; `valid` and `pose` when posed; `features`: the feature tracks followed in the frame, `{id, u, v}` with a stable track id and full-size image pixels; `pose_from`: what the pose rests on (`tags`, `tags_and_features`, `features`; `prediction` on a coasting frame; absent with neither); `predicted`: a coasting frame's motion prediction `{reference_from_camera, rig, frames_since_pose}` (absent on every other frame) |
| `delta` | `eidos:map_delta` | this tick's point changes, removed ids, keyframes, trajectory and tag records (`id`, `pose`, `placed`, `placement_covariance`), loop corrections |
| `snapshot` | `eidos:map_snapshot` | the whole map (points, tags, keyframes and their poses; the trajectory is the `trajectory` port), at most `snapshot_hz` times a second on the frame timestamps (absent between) |
| `timing` | `eidos:map_timing` | `frame_ms`, `map_ms` and the per-stage milliseconds of the tick |
| `delta_log` | `eidos:map_delta_log` | the deltas since the last snapshot, merged into one, every tick (see below) |
| `saved_map` | `eidos:bytes` | the map file of a save request, on the tick of the request (absent otherwise, and while the self-calibration runs) |
| `trajectory` | `eidos:map_trajectory` | the trajectory stream over the last 240 ticks (`from_seq ..= to_seq`): newly mapped poses `{frame, pose, sigma, keyframe, revision}` and corrections `{epoch, from_seq, to_seq, transform: {scale, rotation, translation}, revision}` of earlier ones (see below) |

Saved maps. A map is saved on the rising edge of `save`: the tick then gives
`saved_map`, the whole map in the format of `docs/map-format.md`. The same
bytes start a later run through `map`, so a camera can build a tag map in a
first session, keep the bytes, and localize at the start of the next before it
sees a tag. A
loaded run relocalizes on its first frames (a visible tag of the map, else the
frame's descriptors against the map's points); the pose is output once
independent evidence confirms it (see `docs/map-format.md`), so the first frame
is a candidate. Its first snapshot is
the loaded map. Its points refine from new sightings, held to their saved
covariances; its keyframes and the first new keyframe anchor it. Frame numbers
continue from the map's frame count. The host keeps the bytes (a file, say).

`pose.calibration` (`eidos:map_pose`) says where the camera came from and how
settled it is: `estimated` (the node self-calibrated it), `rms_px`, `views` and
`frames` (the tag views and opening frames of the first fit), `revision`,
`converged`, `width` and `height`:

- `width` and `height` are the image size the intrinsics are for: the size of
  the frames the mapper calibrated on and runs on (0 until the mapper has seen a
  frame). Store a calibration per frame size, as a downstream application does; a refit keeps the
  size of its frames, so `revision` and `converged` apply to that size only.

- `revision` counts the refits the self-calibration accepted. The first fit is
  revision 0; each accepted refit adds one, and the mapper switches to the
  refit's intrinsics with no pose jump (the window adjustments then solve the
  keyframes under them). A known `calibration` input is revision 0 with
  `estimated` false.
- `converged` is true once no further refit is expected: the refit cap of 1500
  views was reached, or the tags stopped after a passing fit, and the latest
  fit passed every check. It is never true for a fit that failed a check: a
  refused refit (or fit) makes it false again until a later fit passes. A
  converged calibration is safe to persist as the camera's calibration, so the
  next start can use it as a known `calibration` input.

Self-calibration timing: the first fit is made as soon as the tag views are
diverse (about 6 s of tags at 120 fps), so the node poses from then on. The
node keeps feeding the calibrator the tags while it may still refit, at 1000
views and at 1500, and whenever the tags stop after views were added. A refit
fits every view from Zhang's start (the same fit as the first, on more views),
and replaces the camera only when it passes the checks, its held-out error is no larger than the
current calibration's on the same views, and it moves some intrinsic by more
than that intrinsic's sigma. A refit that is kept leaves `revision` and the
camera unchanged. A refit whose fit fails (or fails a check) keeps its view
target and is tried again after a backoff of 250 ms, doubling to a cap of 8 s
of frame time: a failure never uses up a refit. Self-calibration refits run
only when no calibration is supplied: supply one to turn them off.

A mapper that fails past recovery (an internal error) is dropped and rebuilt
after the same capped backoff, never given up; meanwhile the node puts out a
waiting pose (`mapper failed: rebuilt after its backoff`), and each failure and
the recovery are one line on stderr.

`trajectory` is the whole trajectory as a stream. The mapper holds only the
recent frames' poses (the window's reach) and the keyframes'; the consumer keeps
the rest. A pose comes once, when the map first holds it, in the reference frame,
with its sigma then and the `revision` of the corrections it already includes. A
correction moves every held pose of frames `from_seq ..= to_seq` whose
`revision` is below its own: the camera position `p` goes to
`scale * R p + translation` and the orientation turns by `R`. A loop closure
gives one correction per keyframe span (the frames hang from their keyframe, so
one similarity per span is exact), a window adjustment, the tag map or the
online calibration one per moved keyframe, and a new alignment to the layout one
rigid correction of every frame. Each output repeats the last 240 ticks, so a
consumer that reads only the latest value applies it with
`eidos_mapping::StreamedTrajectory` (which skips the poses it has and the
corrections at or below the last revision it applied). A new `epoch` (the
mapper rebuilt, a map loaded) is a new trajectory. Consumers read the
trajectory from this port: the snapshot carries only the keyframes' poses
(`keyframe_poses`).

`delta_log` is for a consumer that reads only the latest value of each port,
so that it can miss ticks: the log holds every change since the snapshot it can
start from. Its `from_seq` and `to_seq` are the first and last delta sequence
numbers it covers, `count` the number of deltas merged, and `run_id` the run.
A snapshot starts a new log, so the consumer applies a log to the snapshot with
`seq` equal to `from_seq - 1`, and the result is the map at `to_seq`. The merge
is the same as applying the deltas in order: a point upserted and then removed
is dropped (its id stays in `removed_point_ids`), a point removed and then
upserted is shown with its latest values, and poses and tags keep their last
record. The `changes` fields have the same layout as `delta` (`points`,
`removed_point_ids`, `keyframes`, `poses`, `tags`, `loop_corrections`).

Once the log holds `delta_log_max_count` deltas or `delta_log_max_bytes`
bytes of records (the deltas' records, counted by size), it is `truncated`: it
holds no records and stays flagged until the next snapshot. The consumer then
takes that snapshot and ignores the log until the log is not truncated again.
A log that does not follow the previous delta (another run, or a gap in the
sequence) starts again at its own `from_seq`. With `snapshot_hz` 0 there is no
snapshot to restart from, so the log truncates for good once a cap is reached.

Config (each value a constant on its port): `tag_size_m` (0.1651),
`delta_log_max_count` (256) and `delta_log_max_bytes` (1048576), the caps of
`delta_log`, `online_calibration` (false) to refine the intrinsics and lens during the
map optimization (`MapperConfig::online_calibration`; a prototype, off by default),
`dictionary` (`apriltag_36h11`), `target_tracks` (250) and `snapshot_hz` (2.0).
The tracker's LK window (11 px), pyramid levels (4) and corners to top up (450)
are fixed, as are the caps of the self-calibration window (7200 frames and 60 s,
see below). The per-frame steps of the chain's random walk, `placement_step_m`
(0.002) and `placement_step_rad` (0.0006), are fixed too, at the mapper's
defaults. Their meaning, in the camera frame:
each frame's step is moved to the map frame by that frame's pose, and a tag
placed at frame `f` carries the walk up to `f` as its `placement_covariance` (in
the reference frame). The mapper cannot see its own drift; these are a
dead-reckoning model, fitted on the test video, and do not change the poses.

Without a `calibration` input the self-calibration window closes on the
diversity of the tag views, not on a frame count, so one viewpoint held for a
second cannot pass for a calibration. The window collects the tags it sees
(tags at least 40 px on a side; a tag seen again within 0.1 s adds no view)
and tries a fit once all of these hold, on frame timestamps: at least 30 views,
2 s of frames, tag centres in at least 8 of the 16 cells of a 4 by 4 image grid,
a tag tilted at least 30 degrees from the image plane, and the circular spread
of the tilt directions at least 20 degrees. The tilt is the foreshortening of
each tag's homography at its centre, which needs no focal length. The views kept
for the fit are chosen for their spread, not their size: greedily, each next view
is the candidate farthest from those chosen in image position, range, tilt and
in-plane rotation, so the corners reach the frame's edges, where the distortion
shows. After a refusal the next try comes after 25 more views. At
7200 frames or 60 s of frame timestamps, whichever comes first, the fit is
tried on the views so far whatever their diversity. The fit is accepted only if
it passes four checks: the focal lengths are plausible, the principal point is
within 20 % of the image size of the image centre, and no lens coefficient is at
its bound (1.0); fx and fy agree to 2 %; the covariance is positive definite and
the focal-length sigma from it is at most 2 % of the focal length; the held-out
error (every fourth view fitted out) is at most 1 px. A refused fit keeps
collecting; at a cap it starts a new window. The reason on each `pose` says the
window's state (`calibrating k/N frames, t/T s: ...`), and a refusal's check is
in it (`fit refused: ...`).

With a `prior` on the uncalibrated `calibration` input, the fit starts from the
prior's intrinsics and lens coefficients, each view's pose is refined under the
prior's camera (the closed-form pose of a homography is too rough to start
from), and Gaussian residuals pull fx, fy, cx, cy and each lens coefficient
toward the prior with the sigmas above, each residual scaled by the detector's
0.35 px corner noise. The covariance includes the prior (it is the data's
covariance with the prior's precision added), so the focal-length check
measures what the views and the prior together pin down. The window's diversity
gates are unchanged; the prior changes what the fit can conclude from them. A
prior of the other lens model is not used.

Measured on a simulated scene (true camera: OV9782 fisheye, 1280 x 800, fx
566.5, fy 565.4, cx 627.3, cy 351.8, 0.35 px corner noise, steep tilts; the
window closes at 6 s with 250 views). Without a prior: fx +3.2 %, fy +3.7 %, cx
-3.5 px, cy +7.9 px, and distortion up to 0.07 off the truth. With the nominal
prior (the truth): fx +2.0 %, fy +2.8 %, cx -8.0 px, cy +7.2 px, and the
distortion within 0.006 of the truth. With the prior set 3 % off in every
intrinsic and lens coefficient, the fit does not return the prior: it reaches
fx +3.6 %, cx -26 px, a local minimum with a higher cost than the nominal fit,
so a prior well off the unit can still find a worse solution than none. On real
video, the self-calibration without a prior gives fx 564.7, cy 340.5; with the
nominal prior fx 565.4, cy 343.4; with the 3 %-off prior fx 565.6, cy 342.6
(offline calibration: fx 566.5, cy 351.8). The tagless sim sequence (b)
is refused with and without a prior: without, on the
distortion bound; with, on the focal-length sigma (3.0 to 3.1 %, limit 2 %).

The points of a delta and of a snapshot are packed as byte arrays (`ids` u32,
`xyz` f32, `observations` u16, `grey` u8, all little-endian), with `count` and
the `min_xyz` and `max_xyz` bounds in front for inspection. A change of the
config, the frame size, the calibration, the layout or the extrinsics rebuilds
the mapper: the map starts over with a new `run_id`, and a consumer must drop
what it built from the old run. The node is stateful and not `shareable`.

### Map JSON (`export.map_json`)

`eidos:export.map_json` turns a `mapping.live_map` tick (`pose`, and the
optional `snapshot` and `delta`) into one compact JSON string on its `json`
output, for a host that streams the map over the `daedalusd` peek. Config:
`max_points` (2000) and `max_keyframes` (200), the subsampling caps. Each line
has these fields, in this order:

| Field | Value |
| --- | --- |
| `frame`, `t_ns`, `sequence`, `state` | the `eidos:map_pose` fields |
| `pose` | a posed frame: `{"valid":true,"frame":"camera"\|"rig","translation":[x,y,z],"quat":[w,x,y,z],"rms_px","points","sigma":{"x_m","y_m","z_m","yaw_rad"}}`; otherwise `{"valid":false,"state":...}` |
| `pose_from` | what the pose rests on: `"tags"`, `"tags_and_features"` or `"features"` (from the correspondences the mapper's solve used, `eidos_mapping::PoseFrom`); `"prediction"` on a coasting frame; `null` with neither |
| `predicted` | on a coasting frame, the mapper's motion prediction: `{"frame":"camera"\|"rig","translation","quat","frames_since_pose":N}`; `null` on every other frame |
| `points`, `keyframes`, `tags` | the snapshot's (else the delta's) points `[x,y,z]`, keyframe poses and tag poses, subsampled to the caps |

`pose.sigma` is the pose's standard deviation from its exported covariance
(reference frame, with the mapper's floors: 1 cm and 0.3 deg for the map's
rigid error, and 0.2 m more translation on a frame that sees no mapped tag):
`x_m`, `y_m`, `z_m` the camera position's sigma per reference axis in metres,
and `yaw_rad` the rotation sigma about the reference frame's `z` axis in
radians. The reference frame defines no up axis (it is the first reliable
tag's frame, or the layout's), so `yaw_rad` is about `z`; it is the yaw only
when the layout puts `z` up. A coasting frame's prediction is a guess carried
from the last two poses (or the newest pose prior), never a measurement: on
those frames `pose` stays `valid:false` and the prediction appears only in
`predicted`, with `frames_since_pose` counting from 1 on the first frame
without a pose. A lost frame has `pose_from` and `predicted` both `null`.
Three lines of a synthetic slide made with the helpers of
`crates/mapping/tests/synthetic.rs` (a camera sliding 3 cm a frame past one
tag over a textured view, map points from frame 10, the tag gone from frame
40, the view blank from frame 60; `max_points` and `max_keyframes` 0): a tag
frame, a features frame (with the 0.2 m floor) and a coasting frame:

```json
{"frame":5,"t_ns":166666665,"sequence":5,"state":"tracking","pose":{"valid":true,"frame":"camera","translation":[-0.3500,0.0000,-1.0000],"quat":[1.00000,0.00000,0.00000,0.00000],"rms_px":0.0000,"points":0,"sigma":{"x_m":0.01547,"y_m":0.01654,"z_m":0.01193,"yaw_rad":0.00578}},"pose_from":"tags","predicted":null,"points":[],"keyframes":[],"tags":[]}
{"frame":45,"t_ns":1499999985,"sequence":45,"state":"tracking","pose":{"valid":true,"frame":"camera","translation":[0.8500,0.0000,-1.0000],"quat":[1.00000,0.00000,0.00000,0.00000],"rms_px":0.0044,"points":263,"sigma":{"x_m":0.20414,"y_m":0.20435,"z_m":0.20320,"yaw_rad":0.00843}},"pose_from":"features","predicted":null,"points":[],"keyframes":[],"tags":[]}
{"frame":62,"t_ns":2066666646,"sequence":62,"state":"coasting","pose":{"valid":false,"state":"coasting"},"pose_from":"prediction","predicted":{"frame":"camera","translation":[1.3600,-0.0001,-1.0000],"quat":[1.00000,-0.00001,0.00000,0.00000],"frames_since_pose":3},"points":[],"keyframes":[],"tags":[]}
```

## Camera calibration from a target (`calibration.camera`)

`calibration.camera` calibrates a camera from frames of a planar target: a
chessboard, a ChArUco board, or tags (each tag its own square, or a planar
layout of tags). It judges the views of every frame, keeps the good ones
(each as it comes, or on a capture), reports what each frame gave, and on a
solve fits the lens and checks the fit, off the frame path. The node wraps
`eidos_calibration::TargetSession` (the views, their bounds and the checks) and
`eidos_detectors::calibration_target::TargetDetector` (the detection of each
target kind). `calibration.camera` is not `shareable`: it owns the kept views.
`templates::calibration_graph` gives it as a ready graph (below).

| Port | Type | Notes |
| --- | --- | --- |
| `frame` | `styx:frame` | the camera's frame, its luma read in place (GREY, R8, or the Y plane of NV12, NV21, I420, YV12); the node builds the half level itself (as `eidos:pyramid.build` does, or adopts the frame's hardware companion), so the planner places no conversion and the frame may come from a source in another plugin (`styx.source`): a conversion between two plugins' nodes would copy it, which `styx:frame` refuses |
| `target` | `eidos:calibration_target` (optional) | what to look for; without one the node keeps no views and `view.reason` is `no_target` |
| `prior` | `eidos:camera_prior` (optional) | a camera of the same make and lens (`fx`, `fy`, `cx`, `cy`, `k1` to `k4`, `p1`, `p2`, `width`, `height`, `sigma`, `sigma_principal`, `sigma_distortion`); used with a fixed `lens_model` only |
| `solve` | `int` (optional) | a counter: a new value starts a solve (see below) |
| `capture` | `int` (optional) | a counter: a new value keeps the frame's keepable views (`capture_mode` `manual`) |
| `reset` | `int` (optional) | a counter: a new value clears the kept views |
| `drop_views` | `eidos:calibration_view_ids` (optional) | `{"views": [3, 7]}`: removes those view ids |
| `view_id` | `int` (optional) | a kept view's id: that view's corners come out as `view_json` on the same tick (consumed: one answer per feed) |
| `view` | `eidos:calibration_view` | every tick: what the frame gave, with the frame's `timestamp_ns` and `sequence` (see below) |
| `coverage` | `eidos:calibration_coverage` | every tick: corners of the kept views on an 8 by 8 grid of the image |
| `views` | `int` | every tick: the kept views |
| `tilt_spread_deg` | `float` | every tick: the circular spread of the kept views' tilts, degrees |
| `solving` | `bool` | every tick: a solve is running or waiting to start |
| `calibration` | `eidos:camera_calibration` (optional) | when a solve that fitted ends: the camera at the frame size, `uncertainty.kind` `solved` (covariance and sigmas from the fit) |
| `report` | `eidos:calibration_report` (optional) | when a solve ends: the checks and their reasons, or `error` when there is no fit |
| `preview` | `styx:frame` (optional) | with `preview` set, every tick: the detected boards drawn on a copy of this very frame (its timestamp); the frame itself when nothing was detected |
| `frame_json` | `str` | every tick: the frame's state for a host, JSON (see below) |
| `result_json` | `str` (optional) | when a solve ends: `{"report": ..., "calibration": ...}`, JSON |
| `view_json` | `str` (optional) | for each `view_id`: that view's detected corners and where the last fitted solve reprojects them, JSON (see below) |

Settings (`calibration.camera` config): `lens_model` (`auto`, `pinhole` or
`fisheye`; default `auto`, chosen by held-out error from the kept views; a
`prior` is not used with `auto`), `capture_mode` (`auto`: every keepable view
is kept as it comes, the default; `manual`: views are kept only on a
`capture`), and `preview` (default off). Fixed, not settings: at most 400
views are kept (once the store is full a new view replaces the kept view
nearest another one, when it is more distinct, and is refused as `redundant`
otherwise), the smallest corner spacing is 40 px for tags and 20 px for boards,
and no view is refused for blur.

**Commands are counters.** `solve`, `capture` and `reset` act on the tick their
value changes; the node starts from 0, so a host that counts up from 1 has its
first command acted on even when it is set before the first frame. A press
between two ticks is never lost, and a held value acts once. On one tick,
`reset` and `drop_views` act first, then the frame is judged (and kept), then
the solve starts.

**The solve runs off the frame path.** A solve fits every kept view (twice
with `lens_model` `auto`), which takes far longer than a frame. The node runs
it on a thread of its own, on a snapshot of the kept views, and goes on
judging frames: `solving` is true from the tick that asked, and the result
(`calibration`, `report`, `result_json`) comes out on the first tick after the
fit ends, never on the asking tick. A solve asked for while one runs starts
when it ends, on the views kept by then. When the views start over while it
runs (`reset`, a new target or frame size), its report is an `error` saying so.

**No NaN.** Every float the node gives is finite: a fit that gives a
non-finite value fails its report with a reason naming the value (which is 0
or absent), the host values carry no non-finite float, and the JSON outputs
write one as `null`.

### Targets

```json
{"kind": "chessboard", "cols": 9, "rows": 6, "square_m": 0.025}
{"kind": "charuco", "squares_x": 7, "squares_y": 5, "square_m": 0.04, "marker_m": 0.03, "dictionary": "aruco_4x4_50"}
{"kind": "tags", "dictionary": "apriltag_36h11", "tag_size_m": 0.1651}
{"kind": "tags", "dictionary": "apriltag_36h11", "tag_size_m": 0.1651,
 "layout": [{"id": 1, "side": 0.1651, "reference_from_tag": {"translation": {"x": 0.0, "y": 0.0, "z": 0.0}, "rotation": {"w": 1.0, "x": 0.0, "y": 0.0, "z": 0.0}}}]}
```

- `chessboard`: `cols` and `rows` are inner corners; `square_m` the square's side.
- `charuco`: `squares_x` by `squares_y` squares, `square_m` and `marker_m`, the
  dictionary of its markers. One view per frame; partial boards are fine.
- `tags`: one view per tag (its own square, `tag_size_m` the side) without a
  `layout`. With a `layout` (the tags' poses, `eidos:known_tag_poses`) one view
  per frame of all the layout's visible tags, at their layout corners. The
  layout's tags must lie in one plane (a target view is planar), or the node
  errors. A layout is what makes tags fix the lens: one tag is four points, and
  its homography absorbs them (see the accuracy notes in the changelog).

### Frame output (`view`, `frame_json`)

```json
{"width": 1280, "height": 800, "capture_mode": "manual",
 "timestamp_ns": 1733400000000, "sequence": 4321,
 "detected": true, "targets": 1, "corner_count": 24,
 "accepted": false, "acceptable": true, "accepted_count": 0, "view_id": null,
 "cells_added": 0, "sharpness": 0.31, "reason": null, "views": 14,
 "coverage": {"grid": 8, "cells": 30, "counts": [[0, 3, 5, 2, 0, 0, 0, 0]]},
 "tilt_spread_deg": 38.2, "solving": false,
 "boards": [{"tag": 0, "acceptable": true,
             "corners": [[412.3, 220.8], [455.1, 221.0]],
             "outline": [[412.3, 220.8], [455.1, 221.0], [455.9, 263.7]]}],
 "kept": [{"view_id": 0, "tag": 0, "corner_count": 24, "tilt_deg": 31.4,
           "timestamp_ns": 1733366000000}]}
```

`view` is the part from `timestamp_ns` to `reason` (the frame's stamp, as on
every frame-derived output); `frame_json` adds the frame's size, the running
totals, `boards` and `kept` (every kept view in fit order: its corner count,
tilt from the image plane, and the capture time of the frame it was kept
from). `targets` counts the
detected views of the frame, the other fields are over them: `accepted` when
any was kept this tick (`view_id` is the first kept one), `acceptable` when any
would be kept now (with `capture_mode` `auto` it equals `accepted`). `reason`
is absent when a view was kept or would be, else the first refusal:
`too_few_corners`, `too_small` (corner spacing under 40 px for tags, 20 px for
boards), `blurry`, `degenerate`, `duplicate_pose` (a kept view has the same
pose: its centre, log scale, tilt and roll within 0.02 of a kept view's),
`redundant` (the store is full and the view is not more distinct), or
`not_detected`, or `no_target`. Each board gives its tag id (0 for a board),
whether its view is kept or would be, its corners and the outline around them
(their convex hull), in image pixels of the frame `timestamp_ns` names.

### Solve report (`report`, `result_json`)

```json
{"report": {"pass": true, "reasons": [], "error": null, "lens": "fisheye",
  "lens_source": "chosen", "width": 1280, "height": 800, "fx": 431.2,
  "fy": 431.0, "cx": 641.5, "cy": 398.2, "distortion": [-0.035, 0.004, -0.001, 0.0002],
  "fov_horizontal_deg": 172.4, "fov_vertical_deg": 107.6, "fov_diagonal_deg": 201.3,
  "views": 40, "rms_px": 0.1755, "mean_px": 0.169, "held_out_px": 0.191,
  "focal_sigma": 0.0063, "principal_sigma_px": [3.5, 3.5],
  "focal_asymmetry": 0.0005, "iterations": 35, "converged": true,
  "per_view": [{"view_id": 0, "tag": 0, "rms_px": 0.298,
                "camera_from_target": {"translation": {"x": 0.04, "y": -0.02, "z": 0.61},
                                       "rotation": {"w": 0.98, "x": 0.17, "y": -0.05, "z": 0.01}}}],
  "coverage": {"grid": 8, "cells": 40, "counts": [[0, 14, 24, 16, 7, 0, 0, 0]]},
  "tilt_max_deg": 64.05, "tilt_spread_deg": 41.73},
 "calibration": {"lens": "fisheye", "fx": 431.2, "fy": 431.0, "cx": 641.5,
  "cy": 398.2, "k1": -0.035, "k2": 0.004, "k3": -0.001, "k4": 0.0002,
  "width": 1280, "height": 800, "uncertainty": {"kind": "solved", "...": "..."}}}
```

`report` is the part under `"report"`. `lens_source` is `chosen` (by held-out
error) or `given`. `distortion` is in the lens model's order (`pinhole`: `k1`,
`k2`, `p1`, `p2`, `k3`; `fisheye`: `k1` to `k4`). The field of view goes
through the fitted lens model (`eidos_calibration::field_of_view`), so a
fisheye's can pass 180 degrees: `horizontal` spans the left and right edges on
the principal point's row, `vertical` the top and bottom on its column,
`diagonal` the top-left and bottom-right corners. `rms_px` is over every
corner, `mean_px` the mean of the views' RMS errors. `per_view[].camera_from_target`
is each kept view's target pose in the camera's optical frame (`x` right, `y`
down, `z` forward) from the fit: a target point `p` is at `rotation * p +
translation` in the camera, metres (a non-finite pose fails the report and is
the identity). `reasons` lists every
check that failed, and `pass` is true when none did. The checks are the
self-calibration's (`calibrate.rs`): the focal lengths and principal point
inside the image's range, the lens coefficients not at the bound (1.0), fx and
fy within 2 %, the focal sigma within 2 % of the focal length, and the held-out
error within 1 px; the covariance must be positive definite; and every value
finite. `error` is set, with no `calibration`, when there are fewer than 12
kept views, no lens fits the views, the solver fails, or the views started
over while it ran. A failing fit still gives its `calibration`: read
`report.pass` before using it. `principal_sigma_px` is the principal point's
sigma from the covariance, not a check. `calibration` is the
`eidos:camera_calibration` as it is stored and fed to the pose and mapping
graphs (their `camera` / `calibration` input), for the image size it names.

### One view's corners (`view_id`, `view_json`)

```json
{"view_id": 3, "tag": 0, "timestamp_ns": 1733366000000,
 "detected": [[412.3, 220.8], [455.1, 221.0]],
 "reprojected": [[412.5, 220.6], [454.9, 221.3]],
 "rms_px": 0.21, "error": null}
```

`detected` are the corners the view was kept with; `reprojected`, parallel to
them, puts each through the last solve of the kept views that fitted (its
calibration and the view's `camera_from_target`), `null` for a corner behind
the camera, and is empty (`rms_px` null) before such a solve, or for a view
kept after it. A `reset` or a new target or frame size forgets the solve with
the views. An id no kept view has gives `error` `not_kept` and empty lists.
The same text comes from `calibration::view_corners_json(session, view_id,
solution)`; `eidos_calibration::TargetSession::view_corners` gives it as a
struct, and `TargetSession::kept_views` the `kept` list. The input is
`view_id`, not `view`: the node has a `view` output, and a port name has one
type.

### The calibration graph (`templates::calibration_graph`)

`calibration_graph(&CalibrationTemplate)` (and `calibration_document` for the
graph document) is the node between a host and its camera:
`CalibrationTemplate::new(target)` is the interactive setting (`lens_model`
`auto`, `capture_mode` `manual`, `preview` on). Host inputs: `frame` (the
camera's `styx:frame`), the held counters `solve`, `capture`, `reset` (read
in place every tick) and `drop_views`, a `consume` input that each feed wakes
and the node reads once (held, the ids would go through a copy step that a
held input never wakes again), and `view_id`, consumed the same way. Host
outputs: `frame_json` every tick, `result_json` when a solve ends, `view_json`
for each `view_id`, `preview` with `preview` on. The graph is the one node: it
builds the frame's half level itself, and no converter node is wired. Every
edge is `LatestOnly`, so the node always takes the newest frame; frames that
arrive while it works are dropped, never queued. A session is this graph
loaded for one camera; ending the session unloads it. The host calls built on
it are in [`docs/calibration-session.md`](calibration-session.md).

### Running it: `calibrate_camera_cli`

`calibrate_camera_cli` (`eidos-benches`, with `--features graph`) runs the same
session over a source, and writes the `eidos:camera_calibration` JSON (`--out`)
and the report (`--report`):

```text
calibrate_camera_cli --raw A.raw,B.raw --size 1280x800 --target tags \
    --tag-size 0.1651 --dict apriltag_36h11 --lens auto \
    --out calibration.json --report report.json
calibrate_camera_cli --images DIR --size 1280x800 --target chessboard \
    --cols 9 --rows 6 --square 0.025
calibrate_camera_cli --corners tags.jsonl --size 1280x800 --target tags \
    --tag-size 0.1651 --lens fisheye
```

`--raw` is 8-bit grey frames back to back; `--images` a folder of PNG or JPEG
frames of `--size`, in name order; `--corners` one JSON object per frame,
`{"tags": [{"id": 1, "corners": [[u, v], ...]}]}` with the corners top-left,
top-right, bottom-right, bottom-left (detections from elsewhere). Other flags:
`--cols`, `--rows`, `--squares-x`, `--squares-y`, `--square`, `--marker`,
`--layout FILE.json` (a `eidos:known_tag_poses` list), `--prior FILE`,
`--max-views`, `--min-size`, `--min-sharpness`, `--frames`.

## ML nodes on an Edge TPU (`lemnos-npu`)

`eidos:ml.classify`, `eidos:ml.yolo_detect` and `eidos:ml.depth` run a `.tflite` model on the CPU, or, for a
model compiled for the Edge TPU (one `edgetpu-custom-op`), on a Lemnos `npu/1` device: the
Coral USB accelerator through Lemnos's `coral-edgetpu` driver. That needs `eidos-daedalus` (or
the plugin, `eidos-daedalus-plugin`) built with the `lemnos-npu` feature. It is off by
default, and without it an Edge TPU model is refused at load with a fault that says so.

| Config | Default | Meaning |
|---|---|---|
| `accelerator` | `auto` | `auto` runs an Edge TPU model on the NPU and any other model on the CPU; `npu` refuses a model that isn't compiled for the Edge TPU; `cpu` refuses one that is. |
| `npu_device` | empty | The Lemnos device name; empty takes the first `npu/1` device. |
| `lemnos_socket` | `/run/lemnos/lemnosd.sock` | The `lemnosd` that serves it. |

How a run goes (`eidos_daedalus::lemnos_npu`):

- The op's options are framed as an `LTPU` program by Lemnos's own framer
  (`lemnos-coral-edgetpu-frame`). Its slots are the model's inputs, then its outputs.
- The program is loaded from one buffer of the device's job stream. Slot `k` is attached to
  buffer `k`, and the buffer the program came from becomes the result buffer. The board file
  must give that stream at least slots + 1 buffers, each as large as the program (for
  example `buffers = 8, buffer_bytes = 8 MiB`).
- Each run writes the inputs straight from the interpreter's tensors into their buffers,
  posts one job, waits for its completion, and reads the outputs straight back. That is one
  copy each way, with no heap allocation once warm. `h2d_ns`, `invoke_ns` and `d2h_ns` time
  the three parts.
- Nothing gives up. The link to `lemnosd` is made at the first run, without waiting for a
  missing service. A link that can't be made, or that breaks, is made again no sooner than a
  backoff that doubles from 250 ms to 5 s; until then each frame faults at once.
- A run the device refuses (the program went with an earlier connection) loads the program
  again on the next run. A run the chip fails is reported, and the program stays loaded.
- A run that hasn't completed in 2 s is reported, and the next run first waits for that
  completion. If it still doesn't come, the link is dropped and made again.

## SSD-form detectors in `eidos:ml.yolo_detect`

Besides YOLO heads, `eidos:ml.yolo_detect` runs detectors that end in the
`TFLite_Detection_PostProcess` custom op (SSD MobileNet, EfficientDet-Lite). A model whose
outputs are that op's four (boxes, classes, scores, count) is taken as one:

- The frame is stretched to the input size (aspect not kept, no padding), as these models
  expect; boxes map back by the stretch (`x * width`, `y * height`).
- The detections are the op's: its box decode against the anchors and its NMS run in the
  interpreter on the CPU (with an Edge TPU build, after the accelerator op), with the model's
  own options. `confidence` drops those scoring below it; `iou_threshold` does not apply.
- Class ids are 0-based without the background. `labels_path` may be one name per line or
  `id  name` lines (`0  person`), which put each name at its id; an id with no name is
  labelled `class_<id>`.

The op's FlexBuffer options are read by `eidos_ml::flexbuffer`, and the op is
`eidos_ml::detection_postprocess` (fast and regular NMS, quantized inputs dequantized).

## Monocular depth (`ml.depth`)

`eidos:ml.depth` runs a monocular depth model (MiDaS style: one RGB image in, relative inverse
depth out) on one frame, on the CPU or, for its Edge TPU build, on a Lemnos `npu/1` device
like the other ML nodes ([above](#ml-nodes-on-an-edge-tpu-lemnos-npu)). The published MiDaS
v2.1 small 256 int8 builds run on both; on the CPU an Edge TPU build is refused at load.

| Port | Type | |
|---|---|---|
| `frame` (in) | `styx:frame` | Read in place: grey (`GREY`, `R8`, the Y plane of `NV12`), `RG24`/`RGB3`, `BGR3`, `RGBA`, `BGRA`, `YUYV`, `UYVY` |
| `calibration` (in, optional) | `eidos:camera_calibration` | The camera, for the pinhole view; scaled to the frame when its size differs |
| `depth` (out) | `eidos:dense_depth` | The model's output, `kind` `relative_inverse` |
| `preview` (out, optional) | `styx:frame` | RG24 false colour at the depth's size, near red, far blue (with `preview`) |

| Config | Default | Meaning |
|---|---|---|
| `model_path` | empty | The `.tflite` model; empty is standby (an empty depth). Its input size (NHWC) and output size (`[1, h, w, 1]` or alike) are read from the model |
| `accelerator`, `npu_device`, `lemnos_socket` | `auto`, empty, `/run/lemnos/lemnosd.sock` | As for the other ML nodes |
| `pinhole_fov_deg` | 0 | With a calibrated `calibration` wired and a value over 0 (up to 170): the model sees a pinhole view of the frame's centre with this horizontal field of view, not the whole frame |
| `preview` | false | Emit the `preview` frame |

Metrics: `infer_ns` (the whole run), `preprocess_ns` (the frame into the input tensor),
`h2d_ns`, `invoke_ns`, `d2h_ns` (the model; on the CPU `h2d_ns` and `d2h_ns` are 0), and
`postprocess_ns` (the output encoded into the depth), `total_ns`.

**Input.** The frame goes straight into the model's input tensor (a uint8 RGB input) with no
decoded copy: an area resize of the whole frame (each input pixel the mean of the frame area it
covers, exact integer arithmetic, `eidos_ml::AreaResize`), grey replicated to three channels.
The aspect is not kept: depth pixel `(x, y)` covers the frame area at `(x * width / w, y *
height / h)`. A model with another input type gets the same RGB through the other ML nodes'
packing (int8 quantized, or float `v / 255`).

**Pinhole view (fisheye cameras).** With `pinhole_fov_deg` set and a calibrated camera wired,
each input pixel is the mean of 2x2 bilinear samples of the frame through an undistort map
(`eidos_calibration::UndistortRemap`) into a virtual pinhole camera on the same optical axis:
square pixels, `fx = fy = (w / 2) / tan(fov / 2)`, centred at `((w - 1) / 2, (h - 1) / 2)`
at the model's `w` x `h`. The map is built once per calibration, frame size and field of view
(`eidos_ml::RemapTaps`, fixed-point taps), so a frame costs one pass over the input. On a
fisheye this keeps MiDaS off the strongly distorted rim (on a 1280x800 fisheye room replay,
MiDaS small int8, 90 degrees: AbsRel 0.10 against 0.22 for the whole frame, scale and shift
fitted per frame). The depth is then that pinhole
camera's, not the frame camera's. Without a calibration, an uncalibrated one, or 0, the whole
frame is resized.

**Output: relative inverse depth.** `eidos:dense_depth` carries `kind`, `scale` and `shift`
besides `frame`, `width`, `height` and `depth_mm` (u16, row-major, no padding):

- `kind` `metric` (the default, `dense.map` and `depth.stereo`): `depth_mm` is millimetres.
- `kind` `relative_inverse` (`ml.depth`): no metric scale. A value is `v = 1 + round(65534 *
  r / r_max)`, with `r` the model's inverse depth (dequantized; negative read as 0) and
  `r_max` the frame's largest `r`: `v` grows toward the camera, 65535 is the frame's nearest,
  1 is infinitely far, and `v - 1` is proportional to the model's output. 0 is still no
  depth (the node writes none). For a quantized output `r` is taken as `q - zero_point` (the
  positive scale cancels), so the values are exact integers.
- `scale` and `shift` hold a fit of a relative depth to metres from references (tags of known
  size, the floor plane), for a later node: inverse depth in 1/m is `scale * v + shift`. The
  identity (1 and 0, the default) means no fit, and `ml.depth` leaves it so.

`export.depth_json` writes `kind`, `scale` and `shift`; for `relative_inverse` its `grid_b64`
holds the relative values and `points` is empty (nothing to unproject in metres). `dense.map`
takes no depth in (its depth is its own plane sweep's), so relative depth never reaches its
TSDF.

## Catalog nodes

Every other operation is a node generated from the op crates' catalogs. Each
op crate lists its operations next to them (`eidos_filter::catalog::
operations()` and so on, built on `eidos_core::catalog`, which knows nothing
of Daedalus): a stable name, a summary, typed ports, parameters derived from
the op's own config struct (`#[derive(OpParams)]`), its format paths, and a
constructor behind one `apply`. `eidos_daedalus::catalog` turns every
descriptor into a node `eidos:<name>`, so a new op becomes a node as soon as
its crate lists it, with no code in `eidos-daedalus`.

A generated node has:

- its data inputs, then one optional port per parameter (a constant on it
  sets the value at setup, an unset one takes the op's default; enum
  parameters take a variant name, matched case-insensitively). The generated
  declaration (`catalog::node::owned_decl`, a Daedalus `OwnedDecl`) carries
  only the port names and types: parameter descriptions, ranges and the op's
  summary stay in the op crate's `OpDescriptor`, not in node metadata;
- its outputs, pooled in node state and rewritten in place once the graph
  drops them, so a running node allocates nothing in Eidos code per frame.

The node keeps the op in its state and rebuilds it only when a parameter
payload changes. Stateful ops (frame differences, background models, motion
trails) keep their history there; their first frame gives an empty output.

Ports carry one Eidos value per kind (`eidos_core::catalog::IoKind`), under
the type keys in [Hand-off types](#hand-off-types); `catalog::type_key`,
`catalog::payload` and `catalog::value` map a kind to its key and an Eidos
value to and from its payload for host code. Frames out are R8 unless the op
keeps the source format (geometry, colour). Masks out are `eidos:mask`, so a
mask op can replace `aruco.mask_prep` in front of `aruco.quads`.

The table below is the generated set, checked against the catalogs by
`crates/daedalus/tests/catalog_nodes.rs`. That test also checks that every
Eidos operation has a descriptor, that each node in a graph produces exactly
what its op called directly does, and that a warm node allocates the same per
frame as a do-nothing node with its declaration (`tests/catalog_ops.rs`
checks the ops themselves allocate nothing once warm). The ArUco stages and
the detector are in the catalogs too, with hand-written nodes (above).
`FrameLumaAccess`, the telemetry of a luma read, is the one operation id with
no node; the flow planners report under the ids of `motion.sparse_flow` and
`motion.block_flow`.

The catalog's detectors above hand out keypoints (`eidos:keypoints`). For image
points, see `eidos:features.detect_points`
below.

<!-- catalog:start -->

#### filter

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:filter.gaussian_blur` | `frame`: frame | `frame`: frame | `radius` (2, 1..=31), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.box_blur` | `frame`: frame | `frame`: frame | `radius` (2, 1..=63), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.median_blur` | `frame`: frame | `frame`: frame | `radius` (1, 1..=15), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.bilateral` | `frame`: frame | `frame`: frame | `radius` (2, 1..=15), `spatial_sigma` (3, 0.01..=100), `range_sigma` (25, 0.01..=255), `border` (`reflect101` of clamp/mirror/repeat/reflect101), `spatial_support` (`disc` of square/disc) |
| `eidos:filter.recursive_gaussian` | `frame`: frame | `frame`: frame | `sigma` (2, 0.1..=200), `border` (`clamp` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.fast_guided` | `frame`: frame | `frame`: frame | `radius` (4, 1..=63), `epsilon` (100, 0..=65025), `subsampling` (2, 1..=16) |
| `eidos:filter.local` | `frame`: frame | `frame`: frame | `radius` (1, 1..=15), `statistic` (`median` of min/max/median/mean/range/rank), `rank` (0, 0..=100), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.speckle_denoise` | `frame`: frame | `frame`: frame | `radius` (1, 1..=7), `threshold` (24, 0..=255), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.difference_of_gaussians` | `frame`: frame | `frame`: frame | `small_radius` (1, 1..=31), `large_radius` (3, 1..=31), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.convolve` | `frame`: frame | `frame`: frame | `kernel` (`gaussian` of identity/box/gaussian/sharpen/laplacian/emboss), `offset` (0, -255..=255), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.convolve_f32` | `frame`: frame, `kernel`: kernel | `frame`: frame |  |
| `eidos:filter.gamma` | `frame`: frame | `frame`: frame | `gamma` (1, 0.01..=10) |
| `eidos:filter.log_intensity` | `frame`: frame | `frame`: frame | `gain` (1, 0.001..=1000) |
| `eidos:filter.apply_lut` | `frame`: frame, `lut`: lut | `frame`: frame |  |
| `eidos:filter.equalize_histogram` | `frame`: frame | `frame`: frame |  |
| `eidos:filter.contrast_stretch` | `frame`: frame | `frame`: frame | `low` (16, 0..=255), `high` (235, 0..=255) |
| `eidos:filter.min_max_normalize` | `frame`: frame | `frame`: frame |  |
| `eidos:filter.tile_percentile_stretch` | `frame`: frame | `frame`: frame | `tile_width` (64, 1..=4096), `tile_height` (64, 1..=4096), `low_percentile_milli` (10, 0..=1000), `high_percentile_milli` (990, 0..=1000) |
| `eidos:filter.tile_mean_stddev_normalize` | `frame`: frame | `frame`: frame | `tile_width` (64, 1..=4096), `tile_height` (64, 1..=4096), `target_mean` (128, 0..=255), `target_stddev` (48, 0..=255), `min_stddev` (4, 0..=255) |
| `eidos:filter.tile_mean_stddev_normalize_fixed` | `frame`: frame | `frame`: frame | `tile_width` (64, 1..=4096), `tile_height` (64, 1..=4096), `target_mean` (128, 0..=255), `target_stddev` (48, 0..=255), `min_stddev` (4, 0..=255) |
| `eidos:filter.integral_mean_stddev_normalize` | `frame`: frame | `frame`: frame | `radius` (15, 1..=255), `target_mean` (128, 0..=255), `target_stddev` (48, 0..=255), `min_stddev` (4, 0..=255) |
| `eidos:filter.row_ring_mean_stddev_normalize` | `frame`: frame | `frame`: frame | `radius` (15, 1..=255), `target_mean` (128, 0..=255), `target_stddev` (48, 0..=255), `min_stddev` (4, 0..=255) |
| `eidos:filter.tile_gain_map` | `frame`: frame | `frame`: frame | `tile_width` (64, 1..=4096), `tile_height` (64, 1..=4096), `target_mean` (128, 0..=255), `min_mean` (8, 1..=255), `max_gain_milli` (4000, 1..=65535) |
| `eidos:filter.clahe` | `frame`: frame | `frame`: frame | `tile_width` (64, 8..=4096), `tile_height` (64, 8..=4096), `clip_limit` (40, 0..=65535) |
| `eidos:filter.clahe64` | `frame`: frame | `frame`: frame | `tile_width` (64, 8..=4096), `tile_height` (64, 8..=4096), `clip_limit` (40, 0..=65535) |
| `eidos:filter.unsharp_mask` | `frame`: frame | `frame`: frame | `radius` (2, 1..=31), `amount` (1, 0..=10), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.high_boost` | `frame`: frame | `frame`: frame | `radius` (2, 1..=31), `boost` (1.5, 1..=10), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.sobel` | `frame`: frame | `frame`: frame |  |
| `eidos:filter.edges` | `frame`: frame | `frame`: frame | `operator` (`sobel` of sobel/laplacian/scharr/prewitt/roberts), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.canny` | `frame`: frame | `frame`: frame | `low_threshold` (50, 0..=100000), `high_threshold` (150, 0..=100000), `aperture` (`sobel` of sobel/scharr), `l2_gradient` (false) |
| `eidos:filter.gradient` | `frame`: frame | `magnitude`: frame, `orientation`: frame | `operator` (`sobel` of sobel/laplacian/scharr/prewitt/roberts), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.non_max_suppression` | `magnitude`: frame, `orientation`: frame | `frame`: frame | `threshold` (32, 0..=255) |
| `eidos:filter.laplacian_of_gaussian` | `frame`: frame | `frame`: frame | `radius` (2, 1..=31), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |
| `eidos:filter.pyramid` | `frame`: frame | `pyramid`: pyramid | `levels` (3, 1..=16), `border` (`reflect101` of clamp/mirror/repeat/reflect101) |

#### mask

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:mask.threshold` | `frame`: frame | `mask`: mask | `level` (128, 0..=255) |
| `eidos:mask.adaptive_mean_threshold` | `frame`: frame | `mask`: mask | `radius` (3, 1..=63), `offset` (7, -255..=255), `invert` (false) |
| `eidos:mask.adaptive_gaussian_threshold` | `frame`: frame | `mask`: mask | `radius` (3, 1..=63), `offset` (7, -255..=255) |
| `eidos:mask.bradley_roth_threshold` | `frame`: frame | `mask`: mask | `radius` (7, 1..=255), `sensitivity_milli` (150, 0..=1000) |
| `eidos:mask.sauvola_threshold` | `frame`: frame | `mask`: mask | `radius` (7, 1..=255), `k_milli` (340, -2000..=2000) |
| `eidos:mask.niblack_threshold` | `frame`: frame | `mask`: mask | `radius` (7, 1..=255), `k_milli` (-200, -2000..=2000) |
| `eidos:mask.integral_sauvola_threshold` | `frame`: frame | `mask`: mask | `radius` (7, 1..=255), `k_milli` (340, -2000..=2000) |
| `eidos:mask.integral_niblack_threshold` | `frame`: frame | `mask`: mask | `radius` (7, 1..=255), `k_milli` (-200, -2000..=2000) |
| `eidos:mask.mean_sauvola_cascade_threshold` | `frame`: frame | `mask`: mask | `radius` (7, 1..=255), `mean_offset` (7, -255..=255), `sauvola_k_milli` (340, -2000..=2000), `confidence_margin` (8, 0..=255) |
| `eidos:mask.hysteresis_threshold` | `frame`: frame | `mask`: mask | `low` (64, 0..=255), `high` (128, 0..=255) |
| `eidos:mask.otsu_threshold` | `frame`: frame | `mask`: mask |  |
| `eidos:mask.triangle_threshold` | `frame`: frame | `mask`: mask |  |
| `eidos:mask.grayscale_arithmetic` | `lhs`: frame, `rhs`: frame | `mask`: mask | `op` (`abs_diff` of abs_diff/saturating_add/saturating_subtract/min/max), `binarize` (true), `threshold` (16, 0..=255) |
| `eidos:mask.combine` | `lhs`: mask, `rhs`: mask | `mask`: mask | `operation` (`and` of and/or/xor/subtract/replace) |
| `eidos:mask.morphology` | `mask`: mask | `mask`: mask | `operation` (`open` of erode/dilate/open/close/gradient/top_hat/black_hat), `radius` (1, 0..=63) |
| `eidos:mask.grayscale_morphology` | `frame`: frame | `frame`: frame | `operation` (`dilate` of erode/dilate/gradient) |
| `eidos:mask.hit_or_miss` | `mask`: mask | `mask`: mask | `k00` (`any` of any/foreground/background), `k01` (`any` of any/foreground/background), `k02` (`any` of any/foreground/background), `k10` (`any` of any/foreground/background), `k11` (`foreground` of any/foreground/background), `k12` (`any` of any/foreground/background), `k20` (`any` of any/foreground/background), `k21` (`any` of any/foreground/background), `k22` (`any` of any/foreground/background) |
| `eidos:mask.reconstruct` | `marker`: mask, `mask`: mask | `mask`: mask | `connectivity` (`eight` of four/eight) |
| `eidos:mask.connected_components` | `mask`: mask | `components`: components, `labels`: labels | `connectivity` (`eight` of four/eight) |
| `eidos:mask.downscale` | `mask`: mask | `mask`: mask | `factor` (2, 1..=64) |
| `eidos:mask.invert` | `mask`: mask | `mask`: mask |  |
| `eidos:mask.border_clear` | `mask`: mask | `mask`: mask |  |
| `eidos:mask.hole_fill` | `mask`: mask | `mask`: mask |  |
| `eidos:mask.majority` | `mask`: mask | `mask`: mask | `radius` (1, 0..=31), `threshold` (0, 0..=16129) |
| `eidos:mask.sparse_prune` | `mask`: mask | `mask`: mask | `radius` (1, 0..=31), `threshold` (0, 0..=16129) |
| `eidos:mask.remove_small_noise` | `mask`: mask | `mask`: mask | `max_area` (16, 0..=100000000) |
| `eidos:mask.remove_small_holes` | `mask`: mask | `mask`: mask | `max_area` (16, 0..=100000000) |
| `eidos:mask.skeletonize` | `mask`: mask | `mask`: mask | `algorithm` (`iterative_morphology` of iterative_morphology/zhang_suen) |
| `eidos:mask.distance_transform` | `mask`: mask | `mask`: mask | `metric` (`l2` of l1/chessboard/l2/signed_l2_bias128) |
| `eidos:mask.watershed_prep` | `mask`: mask | `mask`: mask | `min_seed_distance` (2, 0..=255), `algorithm` (`exact_l2` of exact_l2) |
| `eidos:mask.seeded_flood_fill` | `mask`: mask | `mask`: mask | `seed_x` (0, 0..=4294967295), `seed_y` (0, 0..=4294967295), `fill` (255, 0..=255) |
| `eidos:mask.luma_flood_fill` | `frame`: frame | `mask`: mask | `seed_x` (0, 0..=4294967295), `seed_y` (0, 0..=4294967295), `tolerance` (8, 0..=255), `output` (`mask` of mask/copy/fill), `fill_value` (255, 0..=255) |
| `eidos:mask.gradient_gate` | `mask`: mask, `frame`: frame | `mask`: mask | `radius` (1, 0..=15), `min_gradient` (16, 0..=255) |
| `eidos:mask.copy` | `mask`: mask | `mask`: mask |  |
| `eidos:mask.fill` | `mask`: mask | `mask`: mask | `value` (255, 0..=255) |
| `eidos:mask.sparse_apply` | `mask`: mask, `selection`: mask | `mask`: mask | `value` (255, 0..=255) |

#### color

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:color.to_luma` | `frame`: frame | `frame`: frame | `weights` (`rec601` of rec601/rec709/average) |
| `eidos:color.rgb_to_hsv` | `frame`: frame | `frame`: frame |  |
| `eidos:color.hsv_to_rgb` | `frame`: frame | `frame`: frame |  |
| `eidos:color.rgb_to_ycbcr` | `frame`: frame | `frame`: frame |  |
| `eidos:color.ycbcr_to_rgb` | `frame`: frame | `frame`: frame |  |
| `eidos:color.rgb_to_lab` | `frame`: frame | `frame`: frame |  |
| `eidos:color.lab_to_rgb` | `frame`: frame | `frame`: frame |  |
| `eidos:color.rgb_to_hls` | `frame`: frame | `frame`: frame |  |
| `eidos:color.hls_to_rgb` | `frame`: frame | `frame`: frame |  |
| `eidos:color.rgb_to_xyz` | `frame`: frame | `frame`: frame |  |
| `eidos:color.xyz_to_rgb` | `frame`: frame | `frame`: frame |  |
| `eidos:color.rgb_to_luv` | `frame`: frame | `frame`: frame |  |
| `eidos:color.luv_to_rgb` | `frame`: frame | `frame`: frame |  |
| `eidos:color.convert` | `frame`: frame | `frame`: frame | `algorithm` (`rgb_to_hsv` of rgb_to_hsv/hsv_to_rgb/rgb_to_ycbcr/ycbcr_to_rgb/rgb_to_lab/lab_to_rgb/rgb_to_hls/hls_to_rgb/rgb_to_xyz/xyz_to_rgb/rgb_to_luv/luv_to_rgb) |
| `eidos:color.channel_swap` | `frame`: frame | `frame`: frame | `format` (`bgr3` of rgb3/bgr3/rg24/bg24/rgba/bgra) |
| `eidos:color.swap_red_blue` | `frame`: frame | `frame`: frame |  |
| `eidos:color.bayer_to_luma` | `frame`: frame | `frame`: frame |  |
| `eidos:color.bayer_demosaic` | `frame`: frame | `frame`: frame | `format` (`rgb3` of rgb3/bgr3/rg24/bg24/rgba/bgra), `algorithm` (`bilinear` of bilinear/green_smoothed_bilinear) |
| `eidos:color.yuv_to_rgb` | `frame`: frame | `frame`: frame | `format` (`bgr3` of rgb3/bgr3/rg24/bg24/rgba/bgra), `matrix` (`bt601` of bt601/bt709), `range` (`limited` of limited/full) |
| `eidos:color.adjust` | `frame`: frame | `frame`: frame | `brightness` (0, -255..=255), `contrast` (1, 0..=10), `saturation` (1, 0..=10), `hue_degrees` (0, -360..=360) |
| `eidos:color.alpha_premultiply` | `frame`: frame | `frame`: frame |  |
| `eidos:color.alpha_unpremultiply` | `frame`: frame | `frame`: frame |  |
| `eidos:color.mask` | `frame`: frame | `mask`: mask | `mode` (`hsv` of rgb/hsv/hsl/luma/alpha), `min_r` (0, 0..=255), `min_g` (0, 0..=255), `min_b` (0, 0..=255), `max_r` (255, 0..=255), `max_g` (255, 0..=255), `max_b` (255, 0..=255), `min_h` (0, 0..=360), `max_h` (360, 0..=360), `min_s` (0, 0..=1), `max_s` (1, 0..=1), `min_v` (0, 0..=1), `max_v` (1, 0..=1), `min_level` (0, 0..=255), `max_level` (255, 0..=255) |
| `eidos:color.mask_apply` | `frame`: frame, `mask`: mask | `frame`: frame |  |
| `eidos:color.merge_masks` | `a`: mask, `b`: mask, `c`: mask (optional), `d`: mask (optional) | `mask`: mask |  |
| `eidos:color.histogram` | `frame`: frame | `histogram`: histogram |  |
| `eidos:color.joint_histogram` | `frame`: frame | `histogram`: joint_histogram | `bins_per_channel` (256, 1..=256) |
| `eidos:color.stats` | `frame`: frame, `mask`: mask (optional) | `stats`: color_stats |  |
| `eidos:color.percentiles` | `frame`: frame | `percentiles`: color_percentiles |  |

#### geometry

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:geometry.resize` | `frame`: frame | `frame`: frame | `width` (640, 1..=16384), `height` (480, 1..=16384), `interpolation` (`linear` of nearest/linear/linear_fixed_point/area/cubic/lanczos3) |
| `eidos:geometry.rotate` | `frame`: frame | `frame`: frame | `rotation` (`rotate90` of rotate90/rotate180/rotate270) |
| `eidos:geometry.flip` | `frame`: frame | `frame`: frame | `axis` (`horizontal` of horizontal/vertical/both) |
| `eidos:geometry.crop` | `frame`: frame | `frame`: frame | `x` (0, -16384..=16384), `y` (0, -16384..=16384), `width` (320, 1..=16384), `height` (240, 1..=16384) |
| `eidos:geometry.remap` | `frame`: frame, `grid`: remap_grid | `frame`: frame | `interpolation` (`linear` of nearest/linear/linear_fixed_point/area/cubic/lanczos3), `border` (`clamp` of clamp/mirror/repeat/reflect101) |
| `eidos:geometry.warp` | `frame`: frame, `transform`: transform | `frame`: frame | `width` (640, 1..=16384), `height` (480, 1..=16384), `interpolation` (`linear` of nearest/linear/linear_fixed_point/area/cubic/lanczos3), `border` (`clamp` of clamp/mirror/repeat/reflect101) |

#### motion

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:motion.frame_difference` | `frame`: frame | `mask`: mask | `threshold` (16, 0..=255), `mode` (`absolute` of absolute/current_brighter/current_darker), `min_neighbors` (0, 0..=8) |
| `eidos:motion.threshold_difference` | `frame`: frame | `mask`: mask | `low` (16, 0..=255), `high` (32, 0..=255) |
| `eidos:motion.absolute_difference` | `frame`: frame | `frame`: frame |  |
| `eidos:motion.scene_change` | `frame`: frame | `score`: scene_change | `threshold` (32, 0..=255), `mode` (`full_report` of sum_only/score_only/full_report) |
| `eidos:motion.running_average_background` | `frame`: frame | `mask`: mask | `alpha` (0.05, 0..=1), `threshold` (0, 0..=255), `update_policy` (`adapt_always` of adapt_always/freeze/adapt_unchanged_only), `shadow_policy` (`disabled` of disabled/conservative_darker) |
| `eidos:motion.running_variance_background` | `frame`: frame | `mask`: mask | `alpha` (0.05, 0..=1), `variance_alpha` (0.05, 0..=1), `threshold` (0, 0..=255), `sigma_threshold` (3, 0..=100), `initial_variance` (16, 0..=65025), `update_policy` (`adapt_always` of adapt_always/freeze/adapt_unchanged_only), `shadow_policy` (`disabled` of disabled/conservative_darker) |
| `eidos:motion.trail` | `mask`: mask | `frame`: frame | `active_increment` (32, 0..=255), `inactive_decay` (4, 0..=255) |
| `eidos:motion.heat_map_fade` | `frame`: frame | `frame`: frame | `decay` (8, 0..=255) |
| `eidos:motion.highlight` | `frame`: frame, `mask`: mask | `frame`: frame | `red` (255, 0..=255), `green` (0, 0..=255), `blue` (0, 0..=255), `blend` (`replace` of replace/source_over/additive) |
| `eidos:motion.regions` | `mask`: mask | `components`: components |  |
| `eidos:motion.sparse_flow` | `frame`: frame | `flow`: flow | `spacing` (16, 2..=1024), `window_radius` (7, 1..=63), `pyramid_levels` (3, 1..=8), `max_iterations` (10, 1..=1000), `epsilon` (0.01, 0.000001..=10), `min_eigenvalue` (0.0001, 0..=1) |
| `eidos:motion.block_flow` | `frame`: frame | `flow`: flow | `block_radius` (4, 1..=32), `search_radius` (8, 1..=64), `stride` (8, 1..=1024) |

#### features

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:features.fast` | `frame`: frame | `keypoints`: keypoints | `threshold` (10, 0..=255), `nonmax_suppression` (true), `kind` (`type9_16` of type5_8/type7_12/type9_16) |
| `eidos:features.good_features` | `frame`: frame | `keypoints`: keypoints | `max_corners` (1000, 0..=1000000), `quality_level` (0.01, 0.000001..=1), `min_distance` (1, 0..=4096), `block_size` (3, 1..=31), `use_harris` (false), `harris_k` (0.04, 0..=1) |
| `eidos:features.corner_subpix` | `frame`: frame, `keypoints`: keypoints | `keypoints`: keypoints | `half_window` (5, 1..=63), `zero_zone` (-1, -1..=62), `max_iterations` (40, 1..=100), `epsilon` (0.001, 0..=10) |
| `eidos:features.orb` | `frame`: frame | `descriptors`: descriptors, `keypoints`: keypoints | `n_features` (500, 1..=100000), `scale_factor` (1.2, 1.01..=4), `n_levels` (8, 1..=32), `edge_threshold` (31, 0..=4096), `patch_size` (31, 2..=255), `fast_threshold` (20, 0..=255), `score` (`harris` of harris/fast) |
| `eidos:features.brief` | `frame`: frame, `keypoints`: keypoints | `descriptors`: descriptors, `keypoints`: keypoints | `patch_size` (31, 2..=255) |
| `eidos:features.match` | `query`: descriptors, `train`: descriptors | `matches`: matches | `cross_check` (false), `ratio` (0, 0..=1) |

#### contour

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:contour.find` | `mask`: mask | `contours`: contours | `external_only` (false), `connectivity` (`eight` of four/eight), `algorithm` (`component_boundary` of component_boundary/suzuki_abe_external/suzuki_abe_ccomp/raster_boundary_scan/link_runs_external), `approximation` (`none` of none/chain_approx_simple/chain_approx_tc89_l1/chain_approx_tc89_kcos) |
| `eidos:contour.component_boundaries` | `mask`: mask | `contours`: contours |  |
| `eidos:contour.measure` | `contours`: contours | `measurements`: contour_measurements |  |
| `eidos:contour.analyze` | `contours`: contours | `analyses`: contour_analyses |  |
| `eidos:contour.filter` | `contours`: contours | `contours`: contours | `min_points` (0, 0..=9223372036854775807), `max_points` (0, 0..=9223372036854775807), `min_width` (0, 0..=4294967295), `min_height` (0, 0..=4294967295), `min_area` (0, 0..=1000000000000), `max_area` (0, 0..=1000000000000), `min_perimeter` (0, 0..=1000000000), `max_perimeter` (0, 0..=1000000000), `min_vertices` (0, 0..=9223372036854775807), `max_vertices` (0, 0..=9223372036854775807) |
| `eidos:contour.largest` | `contours`: contours | `contours`: contours | `metric` (`area` of point_count/bounds_area/area/perimeter/circularity/solidity/extent/aspect_ratio) |
| `eidos:contour.rank` | `contours`: contours | `contours`: contours | `metric` (`area` of point_count/bounds_area/area/perimeter/circularity/solidity/extent/aspect_ratio), `order` (`descending` of ascending/descending), `limit` (0, 0..=9223372036854775807) |
| `eidos:contour.simplify` | `contours`: contours | `contours`: contours | `epsilon` (1, 0..=1000), `closed` (true), `mode` (`douglas_peucker` of none/douglas_peucker) |
| `eidos:contour.convex_hull` | `contours`: contours | `contours`: contours |  |
| `eidos:contour.convexity_defects` | `contours`: contours | `defects`: contour_defects |  |
| `eidos:contour.enclosing_circle` | `contours`: contours | `circles`: circles |  |
| `eidos:contour.quads` | `contours`: contours | `quads`: quad_candidates | `min_width` (1, 1..=16384), `min_height` (1, 1..=16384), `min_points` (4, 4..=1000000) |

#### sampling

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:sampling.grid` | `frame`: frame | `frame`: frame | `origin_x` (0.5, -340282346638528860000000000000000000000..=340282346638528860000000000000000000000), `origin_y` (0.5, -340282346638528860000000000000000000000..=340282346638528860000000000000000000000), `step_x` (1, -340282346638528860000000000000000000000..=340282346638528860000000000000000000000), `step_y` (1, -340282346638528860000000000000000000000..=340282346638528860000000000000000000000), `cells_x` (16, 1..=16384), `cells_y` (16, 1..=16384), `interpolation` (`bilinear` of nearest/bilinear), `border` (`clamp` of clamp/mirror/repeat/reflect101) |
| `eidos:sampling.patch` | `frame`: frame | `frame`: frame | `x` (0, -16384..=16384), `y` (0, -16384..=16384), `width` (32, 1..=16384), `height` (32, 1..=16384), `border` (`clamp` of clamp/mirror/repeat/reflect101) |
| `eidos:sampling.remap` | `frame`: frame, `grid`: remap_grid | `frame`: frame | `interpolation` (`bilinear` of nearest/bilinear), `border` (`clamp` of clamp/mirror/repeat/reflect101) |

#### draw

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:draw.primitives` | `frame`: frame, `primitives`: draw_primitives | `frame`: frame | `blend` (`replace` of replace/source_over/additive), `thickness` (1, 1..=64), `line_type` (`connected8` of connected8/anti_aliased) |
| `eidos:draw.contours` | `frame`: frame, `contours`: contours | `frame`: frame | `red` (0, 0..=255), `green` (255, 0..=255), `blue` (0, 0..=255), `alpha` (255, 0..=255), `blend` (`replace` of replace/source_over/additive) |
| `eidos:draw.detections` | `frame`: frame, `detections`: detections | `frame`: frame | `red` (0, 0..=255), `green` (255, 0..=255), `blue` (0, 0..=255), `alpha` (255, 0..=255), `blend` (`replace` of replace/source_over/additive) |
| `eidos:draw.component_bounds` | `frame`: frame, `components`: components | `frame`: frame | `red` (0, 0..=255), `green` (255, 0..=255), `blue` (0, 0..=255), `alpha` (255, 0..=255), `blend` (`replace` of replace/source_over/additive) |
| `eidos:draw.pose_axes` | `frame`: frame, `poses`: tag_poses | `frame`: frame | `axis_length` (0.05, 0.000001..=1000), `head_len` (4, 0..=64), `fx` (1, 0.000001..=1000000), `fy` (1, 0.000001..=1000000), `cx` (0, -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000..=179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000), `cy` (0, -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000..=179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000) |
| `eidos:draw.flow_vectors` | `frame`: frame, `flow`: flow | `frame`: frame | `draw_rejected` (false), `scale` (1, 0..=1000), `head_len` (3, 0..=64) |
| `eidos:draw.heat_map` | `frame`: frame, `heat_map`: frame | `frame`: frame | `color_map` (`blue_red` of blue_red/grayscale), `min_value` (0, 0..=255), `max_value` (255, 0..=255), `alpha` (255, 0..=255) |
| `eidos:draw.label_map` | `frame`: frame, `labels`: labels | `frame`: frame | `alpha` (255, 0..=255), `fill_background` (false), `background_red` (0, 0..=255), `background_green` (0, 0..=255), `background_blue` (0, 0..=255) |
| `eidos:draw.mask_overlay.replace` | `frame`: frame, `mask`: mask | `frame`: frame | `red` (255, 0..=255), `green` (0, 0..=255), `blue` (0, 0..=255), `alpha` (128, 0..=255) |
| `eidos:draw.mask_overlay.source_over` | `frame`: frame, `mask`: mask | `frame`: frame | `red` (255, 0..=255), `green` (0, 0..=255), `blue` (0, 0..=255), `alpha` (128, 0..=255) |
| `eidos:draw.mask_overlay.additive` | `frame`: frame, `mask`: mask | `frame`: frame | `red` (255, 0..=255), `green` (0, 0..=255), `blue` (0, 0..=255), `alpha` (128, 0..=255) |
| `eidos:draw.frame_overlay.replace` | `frame`: frame, `overlay`: frame | `frame`: frame |  |
| `eidos:draw.frame_overlay.source_over` | `frame`: frame, `overlay`: frame | `frame`: frame |  |
| `eidos:draw.frame_overlay.additive` | `frame`: frame, `overlay`: frame | `frame`: frame |  |

#### calibration

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:calibration.reprojection_residuals` | `correspondences`: correspondences | `residuals`: residuals | `fx` (1, 0.000001..=1000000), `fy` (1, 0.000001..=1000000), `cx` (0, -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000..=179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000), `cy` (0, -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000..=179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000), `k1` (0, -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000..=179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000), `k2` (0, -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000..=179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000), `k3` (0, -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000..=179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000), `p1` (0, -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000..=179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000), `p2` (0, -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000..=179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000) |

#### io

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:io.decode_pgm` | `bytes`: bytes | `frame`: frame |  |
| `eidos:io.decode_ppm` | `bytes`: bytes | `frame`: frame |  |
| `eidos:io.raw_frame` | `bytes`: bytes | `frame`: frame | `format` (`r8` of r8/grey/yuyv/rgb3/bgr3/rgba/bgra), `width` (640, 1..=16384), `height` (480, 1..=16384), `stride` (0, 0..=1048576) |

#### aruco

| Node | Inputs | Outputs | Parameters |
| --- | --- | --- | --- |
| `eidos:aruco.sample_bit_grids` | `frame`: frame, `quads`: quads | `bit_grids`: bit_grids | `dictionary` (`aruco_4x4_50` of aruco_4x4_50/aruco_4x4_100/aruco_4x4_250/aruco_4x4_1000/aruco_5x5_50/aruco_5x5_100/aruco_5x5_250/aruco_5x5_1000/aruco_6x6_50/aruco_6x6_100/aruco_6x6_250/aruco_6x6_1000/aruco_7x7_50/aruco_7x7_100/aruco_7x7_250/aruco_7x7_1000/aruco_original/aruco_mip_36h12/apriltag_16h5/apriltag_25h9/apriltag_36h10/apriltag_36h11), `sampler` (`mean3x3_otsu` of point/cross5_mean/mean3x3/mean3x3_otsu/mean3x3_border_adaptive/mean3x3_border_sweep3/mean3x3_minmax/mean3x3_threshold_sweep5/mean3x3_threshold_sweep7/mean3x3_best_hamming/mean3x3_best_hamming_perspective), `threshold` (128, 0..=255) |
| `eidos:aruco.decode_bit_grids` | `bit_grids`: bit_grids, `quads`: quads | `detections`: detections | `dictionary` (`aruco_4x4_50` of aruco_4x4_50/aruco_4x4_100/aruco_4x4_250/aruco_4x4_1000/aruco_5x5_50/aruco_5x5_100/aruco_5x5_250/aruco_5x5_1000/aruco_6x6_50/aruco_6x6_100/aruco_6x6_250/aruco_6x6_1000/aruco_7x7_50/aruco_7x7_100/aruco_7x7_250/aruco_7x7_1000/aruco_original/aruco_mip_36h12/apriltag_16h5/apriltag_25h9/apriltag_36h10/apriltag_36h11), `max_correction_bits` (-1, -1..=64) |
<!-- catalog:end -->

## Hand-off types

Stable type keys, a public contract stored in graph documents. Each type
wraps the Eidos value a stage reads or writes, so nodes hand them on without
converting.

**Frame stamps: one rule.** Every detection or pose output that comes from a
frame carries that frame's stamp, `timestamp_ns` and `sequence`
(`types::FrameStamp`), as the first two fields of its type expression, its
wire form and its host value (`u64` each), and in its JSON. `timestamp_ns` is
the frame's capture time (`CLOCK_MONOTONIC` nanoseconds, the Styx frame
entry's): the key that pairs an output with its frame and with the other
outputs of that frame, by an exact match. `sequence` is the camera's frame
sequence (the entry's id, V4L2's sequence for a camera), for counting dropped
frames, not for pairing. A node takes the stamp of the frame it reads, or of
the stamped input it derives from (detections give it to poses, image points
to a PnP pose, a mask's placement to quads). The stamped types:
`eidos:mask` and `eidos:runs` (in their placement), `eidos:quads`,
`eidos:detections`, `eidos:rejected_markers` and `eidos:refined_corners`
(`{timestamp_ns, sequence, items}`), `eidos:tag_poses`
(`{timestamp_ns, sequence, poses}`), `eidos:tag_pose_solutions`,
`eidos:multi_tag_pose`, `eidos:image_points`, `eidos:pnp_pose`,
`eidos:feature_tracks`, `eidos:calibration_view`; `eidos:map_pose` keeps its
`t_ns` (the same capture time) and adds `sequence`. Annotated frames
(overlays, previews, colour conversions) carry the source frame's entry
`timestamp_ns` and id.

| Key | Rust type | Schema | Holds |
| --- | --- | --- | --- |
| `eidos:mask` | `types::Mask` | opaque, inspected | A `MaskFrame` (255 foreground) and its `PyramidPlacement` |
| `eidos:runs` | `types::Runs` | opaque, inspected | A `CompactRunImage` of the same foreground and its placement |
| `eidos:quads` | `types::Quads` | structured | `ArucoQuads` in full-frame pixels, their sub-pixel corners (or none), and the frame size |
| `eidos:detections` | `types::Detections` | structured | `ArucoDetections` (id, rotation, Hamming distance, corners in marker order), their sub-pixel corners (or none) and the detector's refined corners (`refined`, or none) in the same order, and the frame size. Every refining detector node (the detector groups, the tracked stages, `apriltag_pose`, `aruco.refine`'s `detections` out) fills `refined`, so a pose or map wired to `detections` alone solves from the refined corners |
| `eidos:rejected_markers` | `types::RejectedMarkers` | structured | Each rejected detection, its input index and gate |
| `eidos:refined_corners` | `types::RefinedCorners` | structured | `RefinedCorners`, parallel to the detections |
| `eidos:tag_poses` | `types::TagPoses` | structured | Per tag: id, translation `[x, y, z]` and rotation quaternion `[x, y, z, w]` (`f32`), the optional 6x6 covariance, corners, reprojection error, ambiguity and decision margin; the family |
| `eidos:tag_pose_solutions` | `types::TagPoseSolutions` | structured | `status` (enum `uncalibrated`, `calibrated`, `image_size_mismatch`), and per tag its corners, the better pose and the optional alternative (`{rotation: 3 rows of 3, translation: {x, y, z}}`) with their reprojection errors in pixels, the ambiguity, and the optional covariances |
| `eidos:camera_calibration` | `types::CameraCalibration` | structured | Lens model, intrinsics, distortion and image size; graph constants and host pushes |
| `eidos:camera_extrinsics` | `types::CameraExtrinsics` | structured | `rig_from_camera`, the camera's pose on its rig; graph constants and host pushes |
| `eidos:camera_prior` | `types::CameraPrior` | structured | The prior of an uncalibrated camera (`prior`, `calibration.camera`'s `prior` input) |
| `eidos:calibration_target` | `calibration::CalibrationTarget` | structured | The target `calibration.camera` looks for (`kind`, its sizes, `dictionary`, `layout`); graph constants deserialize into it |
| `eidos:calibration_view_ids` | `calibration::CalibrationViewIds` | structured | `views`: the ids `drop_views` removes |
| `eidos:calibration_view` | `calibration::CalibrationFrameView` | structured | One frame's stamp and views: `timestamp_ns`, `sequence`, `detected`, `targets`, `accepted`, `view_id`, `reason` |
| `eidos:calibration_coverage` | `calibration::CalibrationCoverage` | structured | The kept views' corners on the 8 by 8 grid (`counts[row][column]`), and the cells touched |
| `eidos:calibration_report` | `calibration::CalibrationReport` | structured | A solve's checks (`pass`, `reasons`), the fit's errors and sigmas, per-view errors and target poses (`camera_from_target`), the coverage and tilt, or `error` |
| `eidos:known_tag_poses` | `types::KnownTagPoses` | structured | A list of `{id, side, reference_from_tag}` with the optional `placement_covariance` (36 values) or `placement_sigma_m` and `placement_sigma_rad`; graph constants deserialize into it |
| `eidos:up_prior` | `localization::UpPrior` | structured | `timestamp_ns`, world up in the rig's axes (`x`, `y`, `z`), `sigma_rad`, `valid` |
| `eidos:heading` | `localization::Heading` | structured | `timestamp_ns`, `heading_rad`, `yaw_rate_rad_s`, `sigma_rad`, `ahead_ns`, `bias_learnt`, `valid`, `live`, `lost`, `newest_ns`, `newest_heading_rad` |
| `eidos:multi_tag_pose` | `types::MultiTagPose` | structured | `status` (enum), whether a pose was found, `camera_from_reference`, `reference_from_camera`, the optional `reference_from_rig`, inlier error and count, ambiguity, each seen tag's own and joint pose, the optional covariance, `corners` (which corners it was solved from), `mirror` (enum `unique`, `disambiguated`, `ambiguous`), `mirror_ratio` and the optional `alternative` (the coplanar mirror minimum: both poses, the optional rig pose, `rms_px`) |
| `eidos:feature_tracks` | `types::FeatureTracks` | structured | Live tracks with `id`, `x`, `y`, `age` (ticks, 0 when new) and `status` (`new` or `tracked`), the `summary` counts (`count`, `tracked`, `new`, `lost`) and the frame's `image` size |
| `eidos:image_points` | `types::ImagePoints` | structured | `points` (`{x, y}`) and `image` (`{width, height}`, optional on input; a plain list constant still parses) |
| `eidos:feature_detector` | `feature_tracks::FeatureDetector` | enum | `shi_tomasi`, `harris` or `fast` |
| `eidos:lens_model` | `aruco::Lens` | enum | `pinhole`, `fisheye` or `unknown` (read as `pinhole` by the solvers; no self-calibration hint) |
| `eidos:aruco_dictionary`, `eidos:aruco_sampler` | `aruco::Dictionary`, `aruco::Sampler` | enum | ArUco config enums |
| `eidos:bytes` | `types::Bytes` | opaque, inspected | Encoded bytes (PGM, PPM, raw pixels) |
| `eidos:lut` | `types::LookupTable` | opaque, inspected | A 256-entry byte lookup table |
| `eidos:draw_primitives` | `types::DrawPrimitives` | opaque, inspected | Rectangles, lines, circles and text to draw |
| `eidos:contours`, `eidos:contour_measurements`, `eidos:contour_analyses`, `eidos:contour_defects`, `eidos:circles`, `eidos:quad_candidates` | `eidos_contour` values | opaque, inspected | Contours and what is measured on them |
| `eidos:components`, `eidos:labels` | `eidos_mask::Components`, `LabelImage` | opaque, inspected | Connected components and their label image |
| `eidos:pyramid`, `eidos:kernel` | `eidos_filter::ImagePyramidOutput`, `F32KernelConfig` | opaque, inspected | Pyramid levels; a float convolution kernel |
| `eidos:transform`, `eidos:remap_grid` | `eidos_geometry::PerspectiveTransform`, `eidos_sampling::DenseRemapMap` | opaque, inspected | A 3x3 warp matrix; a source point per output pixel |
| `eidos:histogram`, `eidos:joint_histogram`, `eidos:color_stats`, `eidos:color_percentiles` | `eidos_color` results | opaque, inspected | Colour statistics |
| `eidos:flow`, `eidos:scene_change` | `eidos_motion::catalog::FlowObservations`, `SceneChangeScore` | opaque, inspected | Sparse flow vectors; a frame-change score |
| `eidos:bit_grids` | `eidos_aruco::catalog::PackedBitGrids` | opaque, inspected | Sampled marker bit grids |
| `eidos:correspondences`, `eidos:residuals` | `eidos_calibration` values | opaque, inspected | 3D-2D point pairs; reprojection residuals |

Catalog nodes hand frames on as Styx frames (`styx:frame`) and masks as
`eidos:mask`; their enum parameters are inline enum ports, not named types.
The Eidos values (`eidos:contours` and the others without a wrapper) are
registered as foreign types under their keys, each with an inspection
serializer that summarizes it.

Every structured type has a wire form, so any port of a plugin's node can
cross its boundary, and a `TypeExpr` that describes the form's bytes exactly,
field for field: numbers at their own width (`u32`, `f32`, `usize` as eight
bytes, ...), fixed arrays as tuples, `Vec`s as lists, `Option`s as optionals
and enums (lens, status, reject reason, uncertainty kind, track status) as
their `u32` index with named variants. The mapping and dense types carry the
whole value: the mapper's pose estimate and its hypotheses, the point buffer's
four columns, the mesh chunks' bytes. A name the nodes keep as a
`&'static str` (a state, a pose's source, a timing stage) is a string; read
back by the plugin it is interned, at most 1024 names of at most 256 bytes.
That is what a host's codec built from the expression (daedalusd's) writes and
reads, so a value a host feeds or takes is the plugin's own bytes.
`wire_forms::expression_codec`'s test checks it for every keyed type the
plugin declares. Host inspection (`HostGraph::inspect_payload`,
`inspect_outputs`) is a separate view of the same value, field by field, with
names for enums, derived angles and summaries (a map's point counts and
bounds rather than its points). The opaque pixel types inspect as their placement plus the
foreground pixel count (`eidos:mask`) or run count (`eidos:runs`), never the
pixels.

## Templates

`eidos_daedalus::templates` builds ready-made graphs and their
`GraphDoc`s (Daedalus `next`), with the `eidos` requirement filled in:

| Builder | Graph |
| --- | --- |
| `detector_graph(&DetectorTemplate)` | The stage nodes. `DetectorTemplate` picks the dictionary, the mask route (`Runs` or `Mask`), the pyramid level, a separate validation stage or the decoder's own, refinement, and the optional tails: a tag pose stage (`pose: Some(PoseConfig)`) and a multi-tag pose stage (`multi_tag_pose: Some(MultiTagPoseTemplate { config, known_tags, extrinsics })`, the known tags a graph constant), with the camera `camera: CameraInput`. `DetectorTemplate::aruco(dictionary)` and `DetectorTemplate::apriltag()` are the full chain without them. |
| `detector_group_graph(dictionary)` | One detector group node. |
| `tracked_detector_group_graph(dictionary, full_search_every)` | One tracked detector group node (`eidos:detectors.*_tracked`, expanded into the tracked stage nodes), same ports. |
| `tracked_detector_graph(&TrackedDetectorTemplate)` | The tracked group with the same optional `pose` and `multi_tag_pose` tails and `camera` as `DetectorTemplate`, reading the refined corners; outputs as the stage template with those tails. `tracking: TrackingOverrides` sets any of the group's tracking ports (each member is the port's name, `None` keeps its default), e.g. `loss_full_search_after: Some(0)` and `margin_growth_misses: Some(6)`. |
| `detector_group_graph_for(dictionary, SearchMode)` | `SearchMode::Full` or `SearchMode::Tracked { full_search_every }`: a host picks full or tracked search with one value. |
| `detector_document`, `detector_group_document`, `detector_group_document_for` | The same as graph documents. |

Host ports (`templates::ports`): input `frame` (declared as `FrameLease`);
outputs `detections`, `rejected` (with a validation stage),
`refined_corners` (with refinement), `poses` and `pose_solutions` (with
pose) and `multi_tag_pose` (with the multi-tag pose). The pose stages read
the refined corners when the template refines, and the decoded corners
otherwise.

The tracked template (`TrackedDetectorTemplate`) also takes the mapper tails,
so a host gets the same live mapper and dense reconstruction wiring from
Eidos instead of copying it:

- `with_live_map(MappingConfig)` adds `eidos:mapping.live_map` on the tracked
  detector's `detections`, `rejected` and `refined_corners`, and the frame.
  Its `calibration` is the template's `camera` (none means the node
  self-calibrates). `live_map: Some(LiveMapTemplate { config, layout,
  extrinsics })` also sets the known tag `layout` and the camera's
  `extrinsics`, each a `StructuredInput` (the host inputs are `layout` and
  `extrinsics`), and `delta_outputs: true` wires `map_delta` and
  `map_delta_log` to the host (off by default).
- `with_dense_map(DenseConfig)` adds `eidos:dense.map` on the frame, the live
  mapper's `pose` and the template's `camera`. It needs the live map:
  without one, `tracked_detector_graph` returns
  `TemplateError::DenseWithoutLiveMap`.

The mapper outputs are the host ports `map_pose`, `map_snapshot` and
`map_timing`, and the dense ones `dense_timing`, `dense_mesh_chunk`,
`dense_transforms` and `dense_status`. Two are
opt-in, off by default: `LiveMapTemplate { delta_outputs: true }` adds
`map_delta` and `map_delta_log` (the host keeps only the latest value per
port, so unread per-tick deltas are lost), and
`DenseMapTemplate { depth_output: true }` adds `dense_depth` (a per-tick
image copy on the shared core). An output that is not wired is not
computed for the host at all. The host inputs are `frame`,
plus `camera`, `extrinsics` and `layout` where a template sets them to
`GraphInput`.
`mapper_tails_wire_the_live_map_and_the_dense_map_to_the_tracked_tags` in
`crates/daedalus/tests/aruco_graph.rs` checks the node set and the edges of
each variant and compiles one with held inputs.

The camera and the extrinsics are `StructuredInput`s: `None` (the nodes
see none: no camera reports `uncalibrated`, no extrinsics gives no rig
pose), `Constant(value)` (a graph constant), or `GraphInput`, which adds a
held host input, `camera` (`eidos:camera_calibration`) or `extrinsics`
(`eidos:camera_extrinsics`): the host pushes the value once, and again when
it changes, and every frame sees the last one.

`crates/daedalus/tests/aruco_graph.rs` feeds the templates and groups frames
and checks they produce exactly what the stages produce when called
directly: synthetic 4x4_50 and 36h11 scenes, and the committed 16h5 camera
fixtures in `testing/aruco16h5_webcam_cases`. It also checks the corner
order of every output on markers drawn at a range of rotations, and that the
tracked group reports, frame by frame, exactly what the full group reports
on drifting markers. `crates/daedalus/tests/tracked_stages.rs` checks the
tracked group's stage nodes against `TrackedTagDetector`, bit for bit, and the `shareable` marks.
