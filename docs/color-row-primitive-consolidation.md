# Color Row Primitive Consolidation

Color operations should not duplicate packed byte-layout primitives that are shared with draw and motion. The ownership boundary is:

| Color operation | Shared primitive owner | Notes |
| --- | --- | --- |
| Channel swap | `eidos-frame::swap_rgb_bgr_packed_row` | Color now routes packed3 and packed4 RGB/BGR swaps through the frame-owned row helper. |
| Alpha premultiply/unpremultiply | `eidos-frame::alpha_premultiply_packed_row`, `eidos_frame::alpha_unpremultiply_packed_row` | Color alpha ops only validate format and iterate rows. |
| Apply mask | `eidos-frame::mask_clear_rgb_packed_row` | Color apply-mask validates mask/frame shape and delegates row writes to frame. |
| Draw mask/frame overlays | `eidos-frame` packed blend rows | Draw owns clipping/span generation and delegates packed blend math to frame rows. |

This keeps packed channel order, alpha semantics, and mask write behavior in one place before adding more x86/neon/rayon backends.
