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

### Memory on long runs

The live mapper's memory stays bounded where the camera revisits ground:

- Points: a point no track holds and that has left the window adjustment
  settles into a cell of space. Cells are sized by depth (about 64 px at the
  distance of the first point settled in their 0.64 m region) and keep the
  points their first visit left (at most 16, at least 2); a later point
  settling into a full cell evicts the least-observed one nothing uses; a
  point settling more than 8 m from the camera is dropped. A loaded map's
  points are never evicted. Point ids stay stable
  (`PointRecord::id`, the deltas' ids) while the point table is closed up.
  `LiveMapper::sizes` reports what the mapper holds.
- Poses: the mapper keeps every frame's pose and covariance for the window's
  reach (160 frames), and after that only the keyframes' (and the few frames
  it still reads). The whole trajectory streams with
  `FrameOutput::trajectory`: each newly mapped pose once, and corrections
  `{from_seq, to_seq, transform, revision}` of the poses streamed before, a
  similarity per keyframe span for a loop closure, one frame for a window
  adjustment or the tag map, every frame for a new alignment.
  `StreamedTrajectory` applies them and holds the trajectory the mapper used
  to hold. `MapSnapshot` carries the keyframes' poses only.
  The `keyframe` flag of a frame only ever goes from plain to keyframe,
  never back, and a frame promoted to keyframe is re-sent under the same
  `frame` number. Today a map keyframe is chosen on the tick its frame is
  posed, so its first record already carries the flag.

## Front end (every frame, one core)

1. **Pyramid** once per frame, shared by tag detection, tracking and ORB
   (`track_chained_into` reuses the previous frame's levels).
2. **Tags** (the tracked ArUco path; whole frames on `next` until Styx row
   progress, B2) and **feature tracking** (about 250
   tracks spread on a grid), in two kinds:
   - **Mature tracks** (a map point and a reference patch) are tracked against
     the map. A few of them, the scouts (the longest-tracked three per cell of
     a 4x3 grid), are tracked by sparse LK only to refine the
     constant-velocity pose with the pose solve's gates. Every mature point is
     projected at that pose, and its reference patch is aligned there: the
     grey samples taken on levels 0 and 1 when the track matured, warped by
     the affine map the point's geometry predicts, aligned 8x8 by
     inverse-compositional translation steps on level 1 then level 0 (up to 3
     and 6 steps, until a step is under 0.03 px). The
     reference does not follow the track, so it does not drift; it is taken
     again when the warp's scale leaves 0.8 to 1.25 or its shape departs from
     a similarity. A match needs a correlation of 0.7 with the reference and
     at most 6 px from the projection; the pose's inlier gates are its second
     check. There is no backward pass. Without a prediction, or with too few
     mature tracks or scouts, every track is a candidate for the frame. So is
     every track of a fast frame, where the scouts' median motion is over 20 px:
     the map-guided search and the candidates' shorter pyramid are made for
     smaller steps (about one frame in ten on the test recording).
   - **Candidates** (not yet triangulated) are tracked by sparse LK (11x11
     windows) with the forward-backward check, started where the scouts'
     rotation moves them, on the three finest of the four levels (all four
     from the prediction's rotation when there is no scouts' pose).
   - **New corners** fill only the 32 px cells with room (fewer than three
     tracks; a cell holds about four at the 14 px spacing), against the response
     floor of the last full-frame detection (its weakest kept corner); a cell
     that gave nothing is skipped for 8 to 15 frames. A full-frame detection
     runs at the start, after a loss (under a quarter of the tracks), after a
     cell search that left under 80% of the tracks (the floor is stale: blur,
     a darker scene), or when relocalization detected the frame anyway.
   - **Shown points**: a point is shown when it was triangulated on a wide
     baseline (5 degrees, within 6 m), or once its track's sightings have
     spanned one since (a mature track lives on, so it is not triangulated
     again), unless a window adjustment found it 2 px off a sighting. A point
     promoted this way still weighs as a weak point in the pose.
3. **Pose**: start from the constant-velocity prediction (or the tags' pose),
   refine on every mapped tag corner and tracked point with a robust loss and
   staged gates, weighting each observation by its measured noise.
   After a relocalization, until a frame keeps 15 points or sees a second
   tag, a frame with one mapped tag in view and fewer than 15 kept points is
   fused with the last live pose (`fuse_prediction`: the linearised update
   with the pose's covariance and a motion allowance of 1 degree and 5 cm per
   frame; a pose more than 99% Mahalanobis away from the last one is kept as
   measured). A small tag's corners pin its bearing and distance but hardly
   its tilt: the two square-PnP branches lie at the ends of a valley that
   moves the corners by a fraction of a pixel. Along the valley the last pose
   decides, so the pose does not take the other branch or jitter with the
   corners' rounding; across it the corners lead. The last pose, not the
   constant-velocity prediction, is the prior: the corners hardly correct the
   valley, so a velocity carried along it would never die out.
   Every fifth posed frame is a window keyframe, and a window bundle
   adjustment refines the last 8 of them (16 in a feature-only stretch) with
   the oldest fixed. A window keyframe enters the map only when its view adds
   something: a tag the map has not placed, a place and view direction no map
   keyframe covers (0.5 m cubes, the optical axis rounded to halves), or a
   pose at least twice as tight as that bin's best; and at least one every 300
   frames. The others serve the window and are dropped once out of its reach
   (160 frames) and before the last tag view (a loop closure re-poses the
   keyframes after it). They are never announced, so revisits of a mapped
   place leave the keyframe count flat. A window keyframe that shares fewer than 6 points with the earlier
   ones and sees no mapped tag (the first keyframes after a relocalization,
   whose tracks are new) is fixed too: it anchors the keyframes after it rather
   than floating free with its few points.
   A monocular map's scale can drift without any image showing it: its points
   and poses drift together and still fit every sighting. A mapped tag in view
   measures its own distance from its size (whichever way an ambiguous tag
   tilts), so a pose resting on features is checked against it. A pose more
   than 6% off a tag's distance is not committed, the points made since the
   map last agreed with a tag (within 2%) are dropped, and until a tag agrees
   again a pose on features commits only while a tag in view agrees with it
   (a pose from the tags alone sets the scale again).
   Each committed pose says what it rests on (`PoseEstimate::pose_from`):
   `Tags` (mapped tag corners, no kept point), `TagsAndFeatures` or
   `Features` (no tag corner), from the correspondences the committed solve
   used, whatever its `source` label.
4. **Coasting**: with too little evidence for a pose, keep predicting for a
   few frames. A coasting frame outputs that prediction
   (`FrameOutput::predicted`: the frame's constant-velocity or pose-prior
   start in the reference frame, and the frames since the last pose), never
   as its pose. Past that, **relocalize**:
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
