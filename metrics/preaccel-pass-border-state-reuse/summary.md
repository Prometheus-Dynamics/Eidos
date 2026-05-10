# Pre-Acceleration Pass: Border State Reuse

Focused pass on `clear_border` and the `remove_small_holes` border-clear subpath.

| Operation | 1080p R8 | 1080p GREY | Recent Reference | Result |
| --- | ---: | ---: | --- | --- |
| `clear_border` | 491.56 us | 469.63 us | `1080p-all-pass1`: 530.71 us / 505.42 us | Faster and no per-call RLE vector rebuild. |
| `remove_small_holes` | 4.90 ms | 4.85 ms | Previous pass: 5.22 ms / 5.32 ms | Faster after reusing border-clear state. |

Notes:

- Algorithm remains run-length four-connected border component removal.
- `RemoveSmallHoles` still uses background inversion plus component max-area hole fill; only temporary storage ownership changed.
- OpenCV comparison target for connected-component-style boundary extraction remains much faster, but this cleanup path is now comfortably under the 10 ms pre-acceleration target at 1080p.
