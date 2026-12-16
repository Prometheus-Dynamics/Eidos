# multitag_3deg

Two AprilTag 36h11 tags (ids 9 and 10, 0.1651 m) on a field wall, rendered
at 640x400 through a distortion-free pinhole (fx = fy = 580, cx 320, cy 200)
from a camera at (14.1, 3.95, 0.92) m with roll, pitch, yaw (4, -6, 172)
degrees in the field frame (`truth.json`). Each tag is the AprilTag
library's `apriltag_to_image` bitmap, upright as printed (`upright.pgm`) or
drawn turned half a turn about its normal (`turned.pgm`). Rendered
for a 2026-12-09 multi-tag report (a pose 3 degrees off when
`multi_tag_pose` read `detections` without `refined_corners`); synthetic, no
camera image.

The PGMs are the original `.gray` payloads behind a `P5 640 400 255` header:

| File | sha256 of the `.gray` payload |
| --- | --- |
| `upright.pgm` | `273e5470087a6122fefc0e46b2d61acdef40d49ff2dd41f33045af2f1b8c7690` |
| `turned.pgm` | `cb48afef5a1925087612bd02f0b38c9481985c9f642cef99bb865a1fd6dbb6d2` |
| `truth.json` | `b930f5ed53b0ce937b434862d743812c97dc3be453444c3c164b91df3d51efcc` |

`truth.json`'s `errors` were measured before 2026-12-10, when Eidos's
AprilTag corner 0 was the printed bottom-right: they name `upright` as the
frame that failed. Since then `upright` passes and `turned` fails
(`crates/daedalus/tests/multitag_3deg.rs`).
