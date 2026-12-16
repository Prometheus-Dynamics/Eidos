# Map file format (version 1)

A saved live map: the tags, the keyframes and the points that relocalization
matches, and the camera they were built with. `LiveMapper::save_map` writes it,
`LiveMapper::with_map` starts a mapper from it, and `mapping.live_map` takes and
returns it as bytes. The code is `crates/mapping/src/mapfile.rs`.

## Use

- **Save**: `mapper.save_map(&mut writer)` writes the map as it stands. Map work
  still queued by a frame budget (`FrameOutput::pending_map`) is not in it.
- **Load**: `LiveMapper::with_map(config, &mut reader)` reads a map and returns a
  mapper that starts from it. `config` must have the map's image size and tag
  size; the camera is the map's.
- **Round trip**: a save, a load and a save give identical bytes.

## Layout

Everything is little-endian. Floats are their IEEE 754 bits. Nothing is padded,
so the layout is the sum of its fields.

| Field | Type | Notes |
|---|---|---|
| magic | 8 bytes | `EIDMAP` then two zero bytes |
| version | u16 | 1. Any other value is refused |
| flags | u16 | 0. Bit 0 is reserved for compression; version 1 has none, so any set flag is refused |
| created | u64 | Nanoseconds since the Unix epoch when the map was created |
| creator | u16 length, bytes | UTF-8, at most 256 bytes, e.g. `eidos-mapping 1.0.1-dev` |
| width, height | u32, u32 | Image size the camera's intrinsics are for |
| tag size | f64 | Side of the tags, metres |
| camera | 13 f64, u8, u8 | `fx fy cx cy skew`, `k1 k2 k3 k4 k5 k6 p1 p2`, undistortion iterations, lens (0 pinhole, 1 fisheye) |
| calibration | u8, u8, f64, 5 x u32 | estimated, converged, rms px, views, frames, revision, width, height |
| reference_from_map | pose | 12 f64: the rotation (row-major 3x3), then the translation x y z |
| alignment | u8, u32, f64 | aligned, matched tags, residual metres |
| alignment covariance | 6x6 | f64, row-major |
| reference tag | u32 | The tag that defined the map frame, `u32::MAX` for none |
| walk | 6x6 | The chain's random walk covariance (see `MapperConfig::placement_step_m`) |
| frame count | u64 | Frames the map covers; a mapper started from it numbers its next frame here |
| tags | u32 count, then rows | id u32, placed u64 (frame that placed it), pose, covariance 6x6. Ids strictly ascending |
| keyframes | u32 count, then rows | frame u64, pose, covariance 6x6. Frames strictly ascending |
| points | u32 count, then rows | position 3 f64 (map frame), observations u16, grey u8, confident u8, created u64, covariance 3x3 f64 (row-major, m²), descriptor 32 bytes |

A pose is `reference_from_camera` for keyframes and `reference_from_tag` for
tags. A 6x6 covariance is the left perturbation, rotation radians first, then
translation metres (the convention of `PoseEstimate::covariance`).

Sizes: the header is about 880 bytes plus the creator. A tag is 396 bytes, a
keyframe 392, a point 140. A map of 400 keyframes and 5000 points is about
0.9 MB. Only map keyframes are saved (a revisit adds none, see
[mapping.md](mapping.md)), so a long run over one place stays near its first
pass's size.

## What a map holds, and what it leaves out

Held: everything above. Points are only written when they have a descriptor
(every point made by the mapper has one); points that were culled are not written.
Points are renumbered in creation order.

Not held, so a loaded run starts without them: the trajectory of frames that are
not keyframes, the window's keyframe sightings, the tag excess estimate, the
self-calibration's refit state, and the run's delta sequence. The loaded map is
the first snapshot of a run that loads it.

## Semantics of a loaded map

- **Frame.** The map is in its own frame: poses, points and tags are in it, and
  `reference_from_map` is kept. A run that loads it reports in that frame.
- **Frame numbers.** The run's first frame is numbered `frame count`, so a run
  started on the frame after the map's last keyframe continues the numbering.
- **Relocalization first.** With no pose yet, the first frames relocalize before
  any bootstrap: a visible tag of the map poses the camera from the map's
  layout; otherwise the frame's BRIEF descriptors are matched against the map's
  point descriptors (needs at least 50 of them) and the pose comes from
  PnP-RANSAC on at least 12 inliers. A feature attempt matches the 150 strongest
  corners of the frame, so its cost is 150 times the number of map points
  (about 9 ms on x86 for a 5000-point map, against 22 ms with every corner).
  The attempts back off as they fail (`RELOC_GAP_MIN_NS` to
  `RELOC_GAP_MAX_NS`), so at most ten a second once the map has failed for a
  while: the time share is bounded by the backoff, and the cost per attempt
  grows with the map.
- **A relocalized pose is confirmed by independent evidence before it commits.**
  The frame it is found in is a candidate: it is neither output as posed (its
  state reads `lost` with the reason `relocalization candidate, not verified
  yet`) nor mapped. The frames after it are checked against evidence that does
  not come from the candidate's own tracks:
  - **A tag candidate** is confirmed by guided matching at its pose. Each map
    point in view is paired with the detected corner, among all of them, whose
    descriptor best matches it within 10 px of its projection (the radius
    doubles per pyramid level), with at most 64 of 256 bits different and a
    ratio test among the corners in that radius. At least 12 matches confirm
    it. The pose is then refined once by PnP on those matches, and the refined
    pose is kept if it agrees with the candidate within 0.3 m. The match count is
    the discriminator. On the test recording a true candidate gives 17 matches
    at the median (29 at the tag return after the off-window, 56 at the 90th
    percentile), and a wrong room map at most 5. The RMS of the matches is about
    7 px at this radius, so it is only a sanity bound (8 px), not a test; the
    reported RMS is the refined one when the refinement is kept.
  - **On a map with no feature points** (fewer than 50 descriptors) a tag
    candidate is confirmed by two tags in view whose pose agrees with it.
  - **A feature candidate** is confirmed by a tag in view that agrees with it, or
    else by a fresh match of the frame's descriptors against the map (at least
    12 inliers, RMS below 3.5 px, agreeing within 0.3 m).
  - A candidate that no check confirms within `COAST` frames is dropped with
    its tracks (reason `relocalization candidate rejected`), and the search
    backs off as after a failed attempt.
  A confirmed frame reads as relocalized, with the reason `relocalization
  confirmed by guided features`, `relocalization confirmed by feature match`,
  `relocalization confirmed by tags` or `relocalization confirmed by two tags`.
  A lone tag confirms nothing by itself: one tag fits its own corners whatever
  the layout says.
- **Keyframes are fixed.** A loaded keyframe's pose is an anchor of the window
  adjustment and does not move. Loop corrections start at the run's own tag
  views, so they do not move it either.
- **Tags refine as live tags do.** The tag-map calibration can move a loaded
  tag's pose when it fits the tags again (within 15 cm of its value), as it does
  for a tag the run placed.
- **Points refine, with their prior.** A loaded point is a landmark of the
  window adjustment as soon as new keyframes see it. Its saved covariance is a
  Gaussian prior on its position (`LandmarkPrior`, information = inverse of the
  covariance). A point with no new sightings stays where it was saved.
- **Run points.** A point the run triangulates has the same covariance kept in
  the file, but no prior is applied to it, so a run without a loaded map is
  unchanged by this format.
- **Point covariance.** Made by triangulation from two views one pixel apart:
  lateral sigma `z / f` and sigma along the ray `z^2 / (f B)` (depth `z`, focal
  length `f`, baseline `B`). It is a model, not a fit, and it does not shrink
  with observations.

## Errors

A bad map is an error from `with_map`, never a panic, and is reported as
`MapError::InvalidInput` with the reason:

- not a map file (bad magic);
- an unknown version (`unsupported map file version N`);
- flags that version 1 does not have;
- a truncated file, or bytes after the map;
- a count the rest of the file cannot hold (checked before any allocation);
- a flag byte other than 0 or 1, an unknown lens, a non-UTF-8 creator;
- tag ids or keyframe frames not strictly ascending;
- an image size or tag size that differs from the config.

## Compression

Not in version 1: the flags word is reserved for it. A compressed version will
set bit 0, and readers of version 1 refuse it.
