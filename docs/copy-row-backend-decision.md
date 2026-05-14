# Copy Row Backend Decision

`eidos-frame` deliberately delegates shared copy rows to Rust slice copies rather
than adding a custom x86 copy kernel.

| Helper | Backend decision | Reason |
| --- | --- | --- |
| `copy_u8_row` | `copy_from_slice` | The standard library lowers slice copies to optimized memcpy-style code for the target. A custom x86 row loop would duplicate the compiler/runtime copy path and add dispatch overhead. |
| `copy_packed_row` | `copy_from_slice` over the checked packed byte span | Packed3 and packed4 copies are contiguous byte copies once visible byte width is validated. |

Benchmark evidence from the focused overlay/copy-like passes supports keeping the
standard path:

| Evidence | Result |
| --- | --- |
| `metrics/current-draw-frame-overlay-copy-x86-2026-05-14` | Copy-like frame overlay rows stayed in the low hundreds of microseconds at 1080p with `0 B` scratch. |
| `metrics/current-draw-additive-opaque-row-2026-05-14` | Same-layout opaque packed rows that reduce to row copies measured roughly `142-159 us` at 1080p with `0 B` scratch. |
| `docs/performance-gap-task-list.md` draw entries | Same-layout packed3 SourceOver is explicitly treated as an exact copy because implicit source alpha is `255`; focused reruns kept those rows around `130-159 us`. |

The current rule is: keep checked row slicing in Eidos, keep raw movement in
`copy_from_slice`, and only add an x86 copy row if a future dedicated copy
benchmark shows a repeatable regression against OpenCV or the standard path.
