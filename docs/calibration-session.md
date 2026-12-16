# Calibration session: the host calls

A camera calibration session on a board, as a host offers it to a client (a
calibration page): the calls, their payloads, and how each maps onto the
Eidos calibration graph (`templates::calibration_graph`, the node
`calibration.camera`, [`docs/daedalus.md`](daedalus.md#camera-calibration-from-a-target-calibrationcamera)).
Eidos owns the graph and the payloads it gives; the host owns the calls, the
session table and where calibrations are stored. The names below are the
ones proposed to the host; the payloads are what the graph gives.

## The session in one picture

```text
client                host                                daedalusd + Eidos plugin
start  ────────────▶  load calibration_document(template)  ─▶ graph: camera frames ─▶ calibration.camera
frames ◀────────────  frame_json every tick (+ preview)    ◀─ host outputs
capture/solve/reset ▶ bump the held counter                ─▶ host input (int)
                      result_json when a solve ends        ◀─ host output
save   ────────────▶  store result_json.calibration for (camera, width x height)
stop   ────────────▶  unload the graph
```

One session per camera at a time. The graph takes the camera's frames as they
come, on `LatestOnly` edges: detection always runs on the newest frame and
never queues behind the stream. The solve runs off the frame path, so frames
keep flowing while it fits.

## Calls

### `calibration.start`

Starts a session for a camera: builds the graph from the template and loads it
next to the camera's other graphs, fed from the same frames (zero copy).

```json
{"camera": "front",
 "target": {"kind": "charuco", "squares_x": 7, "squares_y": 5, "square_m": 0.04,
            "marker_m": 0.03, "dictionary": "aruco_4x4_50"},
 "lens": "fisheye",
 "capture": "manual",
 "preview": true}
```

- `target`: an `eidos:calibration_target` (chessboard, ChArUco, tags, tags
  with a layout; see the node docs).
- `lens`: `auto` (chosen by held-out error), `pinhole` or `fisheye`; the
  template's `lens_model`.
- `capture`: `manual` (views kept on `calibration.capture`) or `auto` (every
  keepable view kept as it comes); the template's `capture`.
- `preview`: whether the graph gives the annotated frame.

Answer: `{"session": "<id>", "width": 1280, "height": 800}` (the camera's
current frame size; a calibration is for one size).

Host side: `CalibrationTemplate { target, lens_model, capture, preview }` →
`calibration_document` → load. The host keeps one counter per command, at 0.

### `calibration.frames` (stream)

One message per processed frame: the graph's `frame_json`, as it is.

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

- `boards[].corners` and `outline` are image pixels of the frame
  `timestamp_ns` names. A client that draws them over its own video matches
  them to the frame by that timestamp; the `preview` frame has them drawn
  already, on that very frame.
- `acceptable`: the view would be kept now (show "ready to capture");
  `reason` says why not (`too_small`, `duplicate_pose`, ...).
- `timestamp_ns` is the frame's capture time (`CLOCK_MONOTONIC`), the key
  that pairs any output with its frame (an exact match); `sequence` is the
  camera's frame sequence, for counting dropped frames, not for pairing.
- `kept`: every kept view, in fit order, with its corner count, its tilt from
  the image plane and the `timestamp_ns` of the frame it was kept from (the
  list a client shows to pick views to drop or inspect).
- `coverage.counts`: kept corners per cell of an 8 by 8 grid of the image.
- `solving`: a solve is running.

The `preview` frame (when on) streams the way the host streams any annotated
frame; its timestamp is the source frame's.

### `calibration.capture`

Keeps the views of the current frame that would be kept. Host side: add 1 to
the session's `capture` counter and set the held host input. The answer is the
next `calibration.frames` message: `accepted` with its `view_id`, or `reason`.

```json
{"session": "<id>"}
```

### `calibration.drop_views`

```json
{"session": "<id>", "views": [3, 7]}
```

Host side: feed the `drop_views` input `{"views": [3, 7]}`. It is a
`consume` input, not held: each feed wakes the node, which drops those ids on
its next frame. (A held input wakes nothing, and the ids would reach the node
only on its first run.)

### `calibration.view`

One kept view's corners, on demand (not in every message):

```json
{"session": "<id>", "view_id": 3}
```

Host side: feed the `view_id` input (`int`, a `consume` input like
`drop_views`). The answer is the graph's `view_json` of that tick:

```json
{"view_id": 3, "tag": 0, "timestamp_ns": 1733366000000,
 "detected": [[412.3, 220.8], [455.1, 221.0]],
 "reprojected": [[412.5, 220.6], [454.9, 221.3]],
 "rms_px": 0.21, "error": null}
```

- `detected`: the corners the view was kept with, image pixels of the frame
  `timestamp_ns` names.
- `reprojected`, parallel to `detected`: where the last solve of the kept
  views puts each corner (its calibration and the view's pose,
  `per_view[].camera_from_target`); `null` for a corner behind the camera.
  Empty, with `rms_px` null, before a solve that fitted the view (none yet,
  it failed, or the view was kept after it).
- An id no kept view has: `error` `not_kept` and empty lists.

In Rust the same is `calibration::view_corners_json(session, view_id,
solution)` over an `eidos_calibration::TargetSession`
(`TargetSession::view_corners` gives it as a struct). The input is named
`view_id`, apart from the node's `view` output: a port name has one type.

### `calibration.reset`

Drops every kept view. Host side: add 1 to the `reset` counter.

### `calibration.solve`

Fits the kept views (at least 12). Host side: add 1 to the `solve` counter;
the answer is the graph's next `result_json`:

```json
{"report": {"pass": true, "reasons": [], "error": null, "lens": "fisheye",
  "lens_source": "given", "width": 1280, "height": 800,
  "fx": 431.2, "fy": 431.0, "cx": 641.5, "cy": 398.2,
  "distortion": [-0.035, 0.004, -0.001, 0.0002],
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
  "width": 1280, "height": 800, "uncertainty": {"kind": "solved"}}}
```

- Per view and mean error: `per_view[].rms_px`, `mean_px` (and `rms_px` over
  every corner).
- Per view pose: `per_view[].camera_from_target`, the target's pose in the
  camera's optical frame (`x` right, `y` down, `z` forward) from the fit: a
  target point `p` is at `rotation * p + translation` in the camera, metres
  (the rotation a unit quaternion `w, x, y, z`).
- Intrinsics: `fx`, `fy`, `cx`, `cy`, `distortion` (the lens model's order).
- Field of view through the fitted lens: a fisheye's can pass 180 degrees.
- Uncertainty: `focal_sigma`, `principal_sigma_px`, and the full sigmas and
  covariance in `calibration.uncertainty`.
- `pass` and `reasons`: the checks. `error` (and no `calibration`) when there
  was no fit: too few views, no lens fits, or the views started over while it
  ran.
- No value is NaN or infinite; a non-finite value would be `null` and fail the
  report with a reason.

While it runs, `calibration.frames` keeps coming with `solving: true`.

### `calibration.save`

Stores the last solve's `calibration` on the board for the session's camera
and its `width` x `height`, and hands it to that camera's tag and mapping
graphs as their held `camera` / `calibration` input (`eidos:camera_calibration`,
the JSON as it is). A calibration whose report did not pass is stored only when
the client asks for it explicitly (`"force": true`).

```json
{"session": "<id>", "force": false}
```

### `calibration.get`

```json
{"camera": "front", "width": 1280, "height": 800}
```

Answer: the stored `eidos:camera_calibration` JSON, or none. A half-size
stream uses the same calibration halved (`CameraCalibration::halved`).

### `calibration.stop`

Ends the session: unloads the graph. Nothing of the session stays running.

```json
{"session": "<id>"}
```

## What the board needs

- From Eidos: the plugin (`eidos-daedalus-plugin`) and
  `templates::calibration_document`; nothing else.
- From Daedalus: loading and unloading a graph next to others on the same
  frames, held host inputs, host outputs, `LatestOnly` edges. All exist.
- From the host: the calls above, a counter per command per session, and the
  store of calibrations per camera and size.
