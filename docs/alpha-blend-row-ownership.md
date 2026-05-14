# Alpha And Blend Row Ownership

`eidos-frame` owns the shared packed alpha and blend row helpers. Draw, color,
and motion should call these rows instead of duplicating packed channel and alpha
math.

| Behavior | Frame helper | Current consumers |
| --- | --- | --- |
| Read/write packed RGBA semantics | `read_rgba8`, `write_rgba8`, `fill_rgba8_row` | Draw primitives, color conversion helpers, tests/oracles. |
| Alpha policy metadata | `alpha_policy`, `PackedChannels::alpha_info` | Frame validation and format policy reports. |
| Alpha premultiply/unpremultiply | `alpha_premultiply_packed_row`, `alpha_unpremultiply_packed_row` | Color alpha operations. |
| Masked replace | `mask_apply_rgba_replace_packed_row` | Draw mask overlay; color/motion mask-style writers can reuse it where semantics match. |
| Masked source-over/additive | `mask_apply_rgba_source_over_packed_row`, `mask_apply_rgba_additive_packed_row` | Draw mask overlay. |
| Unmasked source-over/additive constant color spans | `source_over_rgba_packed_row`, `additive_rgba_packed_row` | Draw primitive spans. |
| Frame overlay with per-source alpha | `source_over_packed4_row`, `additive_packed4_row` | Draw frame overlay. |

The remaining draw-specific responsibility is primitive/span generation and
clipping. Once a concrete row span exists, packed channel order and alpha math
should be delegated to frame-owned helpers.
