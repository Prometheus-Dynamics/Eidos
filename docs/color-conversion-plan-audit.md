# Color Conversion Plan Audit

`eidos-color` now chooses packed conversion shape before row iteration through `PackedColorConversionPlan`.

## Cold-Path Split

| Mode | Covered layouts | Hot-path behavior |
| --- | --- | --- |
| `SameLayout` | `RGB->RGB`, `BGR->BGR`, `RGBA->RGBA`, `BGRA->BGRA` | Uses layout-specific loops with no per-pixel format map. |
| `AlphaChange` | `RGB->RGBA`, `RGBA->RGB`, `BGR->BGRA`, `BGRA->BGR` | Uses direct add/drop alpha loops and preserves the named color transform. |
| `RgbBgrSwap` | `RGB<->BGR`, `RGBA<->BGRA` | Uses direct channel swap rows; packed4 can route to frame-owned swap helpers. |
| `MixedLayout` | Remaining layout-change pairs such as `RGB->BGRA` | Uses precomputed source/destination offsets and byte widths from the plan. |

The plan is intentionally internal for now. It is the reusable setup point for video-stream conversion plans: future work can cache the selected operation, coefficients/tables, output layout, and backend without changing the per-pixel algorithm.

## Guardrails

- `packed_conversion_plan_classifies_layout_modes` pins every mode class.
- Existing alpha add/drop and HSV alpha-drop tests prove the refactor preserves output behavior.
- The previously rejected same-layout indexed-loop experiment remains rejected; this plan only removes repeated mode matching and keeps the existing accepted row loops.
