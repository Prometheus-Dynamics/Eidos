# Frame Borrowed Row View Coverage

`eidos-frame` already owns the borrowed row/view types that other crates should
use instead of allocating converted frames or duplicating stride math.

| View | Scope | Notes |
| --- | --- | --- |
| `LumaSource` / `LumaRows` / `LumaRow` | Native luma, packed color as luma, NV12, YUYV | Presents row-wise luma access without materializing a luma frame. |
| `PackedColorSource` / `PackedColorRows` / `PackedColorRow` | Packed RGB/BGR/RGBA/BGRA reads | Preserves packed layout and visible width. |
| `PackedColorSink` / `PackedColorRowsMut` / `PackedColorRowMut` | Packed RGB/BGR/RGBA/BGRA writes | Lets color/draw paths write borrowed destination rows. |
| `BayerSource` / `BayerRows` / `BayerRow` | Bayer single-plane reads | Keeps raw Bayer access format-native for demosaic/luma paths. |
| `FrameRoiView` / `RoiLumaRows` / `RoiPackedColorRows` | Borrowed ROI rows | Clips rows to an explicit ROI while retaining source layout. |
| `MultiPlaneRoi` / `PlaneRoi` | Planar/semi-planar ROI descriptors | Preserves chroma alignment for NV12-style formats. |
| `VisibleRows` / `VisibleRowsMut` | Plane-level row slices | Core row iteration primitive used under frame-owned views. |

## Rule

New crate-local row loops should ask `eidos-frame` for one of these views first.
If a format cannot be represented by an existing borrowed view, add the view in
`eidos-frame` before adding operation-local conversion or stride handling.

