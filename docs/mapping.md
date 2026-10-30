# Mapping: one adaptive estimator for tags and features

Design of `eidos-mapping` (planned), Eidos's live mapper. It tracks one moving
camera (later a rig) and builds a map from everything the images give: fiducial
tags when they are in view, image features always. It never stays lost, and it
corrects itself when better information arrives. It follows the
[scope rule](scope.md): images and generic constraints in, geometry out. The map
is caller-owned data, and the caller decides the threads.

This replaces the bench prototype `live_map_replay` (crates/benches), which
proved the pieces on a recorded 2042-frame fisheye video. Its numbers below are
the baseline.

## Goals

| Goal | Measure (test video, 1280x800 fisheye, CM5 one A76 core unless noted) |
|---|---|
| Fast | front end ≤ 5 ms per frame; back end on a second core, never blocking the front end |
| Never lost | ≥ 97 % of frames posed, with tags in the first 300 frames only |
| Accurate | path within 5 cm (median) of the offline whole-video solve, tags or not |
| Self-correcting | after a loop (a tag or place seen again), the corrected path within 5 cm of offline |
| One system | no modes: tags and features are observations of one map, weighted by what they show |

Baseline (prototype, 2026-10-19):
- With all tags: 1975–1981 frames posed, 3.5 cm median from offline, CM5 20 ms per frame (12–13 ms expected with the 11x11 tracker).
- With tags only in the first 300 frames: 904 of 1741 frames posed after them, median drift 0.69 m, because nothing corrects drift.

## The map

Plain data the caller owns:

- **Keyframes**: pose (`reference_from_camera`) with its uncertainty, the frame
  time, the image pyramid's coarse levels (for re-tracking), and
  oriented multi-scale ORB keypoints with descriptors (for matching and
  relocalization).
- **Point landmarks**: position, a representative descriptor, the
  keyframes that observe them (pixel, scale, residual), creation time, and a
  quality state (`candidate`, `mapped`, `culled`).
- **Tag landmarks**: rigid squares of known side, with pose and uncertainty.
  One tag, or a pose prior, fixes the reference frame. Without either, the
  first keyframe fixes it, at unknown scale.
- **Covisibility graph**: keyframes linked by shared landmarks, weighted by the
  count. This decides what the local adjustment touches and where loop
  candidates are searched.
- **Sessions**: disjoint maps, each in its own reference frame with its own
  scale, until a link (a shared tag, a place match) merges them.

## Front end (every frame, one core)

1. **Pyramid** once per frame, shared by tag detection, tracking and ORB
   (`track_chained_into` reuses the previous frame's levels).
2. **Tags** (the row-sliced ArUco path) and **feature tracking** (sparse LK,
   11x11 windows, about 250 tracks spread on a grid).
3. **Pose**: start from the constant-velocity prediction (or the tags' pose),
   refine on every mapped tag corner and tracked point with a robust loss and
   staged gates, weighting each observation by its measured noise.
4. **Coasting**: with too little evidence for a pose, keep predicting for a
   few frames. Past that, **relocalize**:
   - re-track from the last keyframe's pyramid with a wide window;
   - else match the frame's ORB to the keyframes near the predicted pose;
   - else match against all keyframes, with PnP + RANSAC in every case.
   If none works, start a new session from two views (essential matrix).
   A relocalized pose is a candidate until independent evidence confirms it (see
   `docs/map-format.md`): it is not output or mapped before then.
5. **Keyframe decision** from tracked-point loss, parallax and time, and a
   new tag in view. The keyframe goes to the back end with its ORB, computed
   only on keyframes.

## Back end (second core)

1. **Local mapping**: triangulate candidate points from every pair of covisible
   keyframes with enough parallax, check them in a third view, and cull points
   that keep failing. Local bundle adjustment covers the keyframe and its
   covisible neighbours, with their neighbours' poses fixed, on
   `eidos-estimation` (Schur on points, robust loss). Tags are landmarks with
   their own factors, not fixed constants.
2. **Loop detection**:
   - a mapped tag seen again after a long gap is a loop for free;
   - in general, the keyframe's descriptors are matched to old keyframes within
     the pose uncertainty, then geometrically verified with PnP + RANSAC on
     their points.
3. **Loop correction**: pose graph over the keyframes (covisibility edges plus
   the loop edge; similarity transforms when the scale is unknown), then point
   positions follow their keyframes, then a global bundle adjustment
   in time slices that the front end never waits for. Sessions linked by a loop
   are merged and scaled.
4. **Publishing**: refined keyframe poses and map changes go out as versioned
   updates. The front end picks up the newest map between frames. Dense
   reconstruction re-integrates the blocks whose keyframes moved.

## API shape (to settle while building)

- `Map` (data), `FrontEnd::process(&mut self, frame, &MapView) -> FrameResult`
  (pose, source, uncertainty, keyframe or not), and
  `BackEnd::step(&mut self, &mut Map, budget) -> MapUpdate`. The caller runs the
  back end where and when it likes and passes the updated map to the
  front end: no threads or locks inside Eidos.
- Constraints from outside the images (a pose prior, a relative motion, a known
  landmark) come in through `eidos-estimation`'s factor types, each with an
  uncertainty and a timestamp.

## Order of work

1. Front-end extraction from the prototype into the crate: pose, coasting,
   relocalization, keyframes, with the prototype's tests as the bar.
2. Covisibility local mapping (triangulation across keyframes, local BA).
3. Loop detection and pose-graph correction (tags first, then places).
4. Sessions and two-view initialization (tag-free starts).
5. Back end on a second core, then the CM5 budget pass on every stage.

The offline whole-video solve (`tag_map_replay`) stays as the reference, and
as a fallback only if the live system cannot meet its speed.
