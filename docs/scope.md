# Scope

What belongs in Eidos, and what does not. Every new capability is checked
against this page before work starts.

## The rule

> **Eidos turns images into geometry, and estimates geometry from
> observations. It never knows about sensors, platforms or products. Anything
> that is not an image enters only as a generic geometric constraint, with an
> uncertainty and a timestamp.**

Everything Eidos does is implemented in Eidos. Other libraries (OpenCV,
published SLAM and odometry systems, solver libraries) are references to study
and to measure against, never code to wrap, bind or copy in.

## What that means

### In scope

- **Image operations:** filters, colour, geometry transforms, masks, contours,
  motion.
- **Perception:** fiducial markers, calibration targets, image features and
  their matching, optical flow.
- **Multi-view geometry:** camera models, PnP, homographies, essential and
  fundamental matrices, triangulation, stereo rectification, robust estimation
  (RANSAC).
- **Estimation from observations:**
  - camera and rig calibration;
  - the pose of a rig from landmarks with known poses;
  - building a map of landmarks from many observations (bundle adjustment);
  - visual odometry from images;
  - the general least-squares, factor-graph and pose-graph solvers these share.

### Out of scope

- **Sensor models and drivers:** IMU bias and noise models, IMU
  preintegration, wheel or leg kinematics, GPS, lidar, and reading any device.
  These live in the caller's sensor layer.
- **Platform policy:** when to trust which source, mode switches, mission
  logic, anything named after a product, vehicle, venue or competition.
- **Running systems:** background threads, event loops or services that own
  their state. Eidos provides functions; the caller runs them.

### The handoff

Information that does not come from an image reaches Eidos only as a
constraint on geometry:

- a **relative pose** between two times (a rotation and a translation of the
  rig, with a covariance), or
- a **pose prior** at one time (the rig's pose in a reference frame, with a
  covariance), or
- a **point or landmark prior** (a position with a covariance),

each carrying the timestamp(s) it applies to. Eidos does not know or care
what produced it: another camera, an inertial or wheel odometry source in the
caller, a survey, or a person.

## Examples

| Request | In Eidos? | Why |
|---|---|---|
| ORB features and a Hamming matcher | Yes | Image to geometry. |
| Pose of a camera rig from tags with surveyed poses | Yes | Estimation from image observations; the tag poses are landmark priors. |
| Build a map of tag poses from a walkthrough video | Yes | Bundle adjustment over observations. |
| A sparse factor-graph solver with robust losses | Yes | Geometry and least squares; it knows no sensors. |
| Fuse wheel odometry into the rig pose | The fusion, yes; the odometry, no | The caller turns wheel ticks into relative-pose constraints, and Eidos solves with them. |
| Preintegrate IMU samples between frames | No | Sensor model. The caller's sensor layer produces a relative-pose constraint from it. |
| Visual-inertial odometry | Only the visual part | Eidos tracks and estimates from images and accepts the caller's inertial relative-pose constraints. |
| Read frames from a camera, or synchronise cameras | No | Capture and hardware timing belong to the capture layer. Eidos takes timestamps. |
| A venue or arena layout format, or a competition's tag map | No | Platform-specific. Eidos offers a generic landmark map type in a caller-defined reference frame; converters live in the app. |
| A localization service that runs at 100 Hz | No | That is a running system. Eidos offers the per-frame functions it would call. |

## How it is built

- **The caller owns all state.** A map, a track table or an estimator is a
  plain data structure the caller holds and passes to Eidos functions, as with
  `TagTracker` today. Persistence is ordinary serialisation (behind the `json`
  feature where it uses serde).
- **Vocabulary:** *rig* (cameras fixed to one body, with their extrinsics),
  *landmark* (a point or tag with a pose or position), *reference frame* (the
  frame poses are expressed in, defined by the caller), *map* (landmarks in a
  reference frame), *observation* (a measurement from one image),
  *constraint* (a non-image measurement on poses or landmarks).
- **Time:** every observation and constraint carries a timestamp, and
  optionally an exposure time. Synchronising and stamping is the capture
  layer's job; Eidos uses the stamps it is given.
- **Validation:** as for the image operations and the marker detector,
  baselines first, then both pushed. Accuracy is measured against ground
  truth (synthetic scenes, then public datasets), and speed per frame on the
  target CPU, one core unless stated.

## Dependencies

Eidos stands alone: no application code, fixtures or domain file formats. An
application's need is a valid reason for a feature, but the feature is built
in its general form and named in computer-vision terms; the library crates
name no product (`scripts/check-standalone-names.sh`). Organisation crates
enter only at fixed points:

- **Styx:** only the `next` leaf crates for frames and their basics:
  `styx-frame` (zero-copy frames, buffer pools), `styx-format`,
  `styx-controls`, `styx-math`, `styx-simd`, and `styx-daedalus` (the
  `styx:frame` graph value) in `crates/daedalus`. Styx `next` has no
  umbrella crate, and its frames carry no pyramid companions: levels are
  Eidos's (`eidos_frame::pyramid`). Eidos does not depend on any other Styx crate.
- **Daedalus:** only in `crates/daedalus` and `crates/daedalus-plugin`, the
  graph nodes and the plugin. The other crates never depend on it.
- **Lemnos:** never directly; it comes in only through Styx's frame crates.

Where a dependency already provides something, Eidos uses it and sends
improvements upstream rather than keeping its own copy. Where it lacks an API
Eidos needs, the gap is named to its owners.
