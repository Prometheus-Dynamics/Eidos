# Pre-Acceleration Pass: Threshold Difference State Ring

Focused pass on `motion::threshold_difference`, the low/high hysteresis motion mask.

| Operation | Format Class | Before 1080p | After 1080p | Scratch |
| --- | --- | ---: | ---: | ---: |
| `threshold_difference` | native luma (`R8`, `GREY`, `NV12`) | ~21-22 ms | ~1.05-1.06 ms | 5.66 KiB |
| `threshold_difference` | `YUYV` derived luma | ~21-22 ms | 2.47 ms | 5.66 KiB |
| `threshold_difference` | packed RGB/BGR/RGBA/BGRA derived luma | ~35-37 ms | ~5.14-5.25 ms | 5.66 KiB |

Notes:

- Algorithm is unchanged: low/high luma delta state with weak pixels retained only when a 3x3 neighbor is strong.
- The old path materialized a full-frame state buffer and then scanned it again.
- The new path keeps a reusable three-row state ring in the operation instance, reducing video-frame memory pressure and cache traffic.
- OpenCV quick compare does not have a direct threshold-hysteresis motion row, but the resulting native timing is now in the same sub-2 ms class as several OpenCV single-thread frame-difference primitives.
