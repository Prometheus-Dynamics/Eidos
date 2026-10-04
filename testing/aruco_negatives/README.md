# ArUco Negative Cases

Real-world frames with no marker in them, kept to guard against false
positives. Tests embed each crop back at its origin in a flat frame of the
original size, so frame-relative gates (minimum perimeter, border margin)
see the original geometry.

| File | Source | Crop | Expected |
| --- | --- | --- | --- |
| `ov9782-monitor-ui-negative.pgm` | Live OV9782 capture, 1280x800 R8: a ceiling and a monitor showing a desktop UI. | 256x192 at (0, 144) | No marker. A small dark UI widget near (90, 242) decodes as 4x4_50 id 17 with a best-of-thresholds decode and no validation; OpenCV's default `ArucoDetector` finds nothing. |
