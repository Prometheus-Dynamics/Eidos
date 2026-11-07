# Dense reconstruction: fusion and surfaces

How Eidos fuses depth images from posed cameras into a truncated signed
distance function (TSDF) and gets surfaces back out. The code is in
`crates/reconstruction` (`eidos::reconstruction`); the tests, on analytic
scenes, are in `crates/reconstruction/tests`. Depth maps come from elsewhere
(stereo, multi-view depth, a depth sensor's driver in the caller's layer);
poses come from tracking or a solve. KinectFusion, voxblox and Open3D are
references for the method, not code used here.

## Conventions

| Item | Meaning |
| --- | --- |
| Reference frame | The caller's. Every pose is `reference_from_camera` (`Se3Transform`): `X_ref = R X_cam + t`. |
| Camera frame | The optical frame of `eidos-calibration`: `z` forward, `x` right, `y` down. |
| Lens models | Any `CameraCalibration`: pinhole with Brown-Conrady distortion, or equidistant fisheye. Voxels are projected with `project_camera_point_checked`; pixel rays come from `unproject_pixel`. Pixels the lens model cannot unproject (a fisheye's pixels beyond 90 degrees off axis) are skipped. |
| Pixels | Centre based: integer `(0, 0)` is the centre of the top-left pixel. |
| Depth | `z` in the camera frame, in metres, for both lens models. Zero, negative and non-finite values mean no measurement. |
| Voxel `(i, j, k)` | Global integer coordinates, centre at `((i + 0.5) s, (j + 0.5) s, (k + 0.5) s)` for voxel size `s`. |
| Block `(bx, by, bz)` | Voxels `8 bx .. 8 bx + 8` on each axis, stored `x + 8 y + 64 z`. Block coordinates are limited to `-65536 .. 65536` (about 15.7 km each way at 3 cm voxels). |
| Stored value | Signed distance over the truncation distance, in `[-1, 1]`: positive in front of the surface (towards the cameras), negative behind. |

## The volume

`TsdfVolume` is plain caller-owned data: a hash table from block coordinates
to block indices (open addressing, linear probing, growing at half load) and,
per block, 512 voxels stored quantity by quantity (value, weight, grey, grey
weight). `TsdfConfig` fixes the voxel size (2-5 cm is typical), the
truncation distance (default four voxels), the weight cap, whether grey is
kept, and an optional block limit. Blocks stay until `clear`, which keeps the
memory. At 3 cm voxels a block holds 24 cm of space in 8 KiB (4 KiB without
grey).

## Integration

`TsdfIntegrator::integrate(volume, depth, calibration, reference_from_camera)`
fuses one `DepthImage` (depth, optional per-pixel weight, optional 8-bit
grey). `IntegrationConfig` sets the depth range, the allocation stride,
free-space carving, the weight drop-off and the silhouette weight.

1. **Allocation.** Each pixel's ray is followed over the truncation band
   around its depth (`range ± truncation` along the ray), and every block it
   crosses is listed, allocated when missing. When the band's two ends lie
   in neighbouring blocks (the usual case), the box of blocks they span
   (at most 2x2x2) is listed instead of walking the ray, and a pixel whose
   band ends in the same two blocks as its left neighbour's adds nothing new;
   longer bands are walked block by block (Amanatides-Woo).
2. **Carving candidates.** With carving on, every other allocated block in
   view (a projected bounding sphere against the image, with a margin) is
   listed too.
3. **Voxel update.** Every voxel of every listed block is projected through
   the lens model. Its depth is read by bilinear interpolation of the four
   pixels around the projection when all four are measured and lie within
   half a truncation distance of each other (else from the nearest pixel).
   The signed distance is taken along the voxel's ray,
   `sdf = (depth - z) |p| / z`; voxels more than a truncation distance behind
   the surface are skipped. The value `min(sdf / truncation, 1)` goes into
   the voxel's weighted running average with the pixel's weight, and the
   accumulated weight is capped at `max_weight` (so the newest view always
   keeps at least `1 / (max_weight + 1)` of the average). Grey is averaged
   the same way, from voxels within two voxels of the surface only.

**Weight drop-off.** Behind the surface the weight falls linearly from one
voxel behind it to zero at the truncation distance, so noisy depth thickens
surfaces less.

**Silhouettes.** A voxel's ray tells nothing about what lies beside it. Two
cases are uncertain, and get their weight multiplied by `silhouette_weight`
(default 0.2):

- a voxel more than a truncation distance in front of the surface along its
  ray, with some surface within a truncation distance of it across the image
  (it may sit right beside a silhouette or a convex corner, and `+1`
  overstates its distance);
- a voxel behind the surface whose surroundings in the image show something
  more than a truncation distance farther (background, or no measurement):
  the ray may only have grazed an edge with the voxel outside it.

"Across the image" is a truncation distance at the voxel's depth in pixels,
looked up in a per-frame pyramid of the nearest and farthest depth over
4, 8, 16, ... pixel tiles and their neighbours. At full weight the first case
erodes convex objects seen against a background (a sphere of radius 35 cm
shrank by 0.25 voxel in the raycast test) and the second leaves stray surface
beyond edges; skipping them altogether leaves voxels just outside convex
corners unobserved, and the mesh open there. The reduced weight lets the
views that see such a voxel squarely decide it and still marks it observed.

**Free-space carving.** Voxels in clear free space (more than a truncation
distance in front of the surface along their ray, and of every surface
within a truncation distance across the image) take `+1` at full weight, so
a surface that has moved away is cleared within a few views. Carving never
allocates blocks, and never touches voxels the current image does not
measure.

## Surfaces

- `MeshExtractor::extract` runs marching cubes over every cube of eight
  neighbouring voxel centres whose corners are all observed (cubes on a
  block's far faces reach into the neighbouring blocks). A vertex lies on a
  cube edge where the linear interpolation of the two corner values crosses
  zero; it belongs to the block holding the edge's lower voxel, so every
  triangle on that edge shares it. Normals are interpolated from the corners' central
  differences of the TSDF, grey likewise. Triangles wind counter-clockwise
  seen from outside.
- **The case table** is not the classic hand-written one. It is derived at
  compile time from one rule: on each cube face the zero crossing joins the
  crossed edges around the face's inside corners, and two inside corners on
  a diagonal stay separate. Both cubes sharing a face see the same four
  values and draw the same segments, so the surface has no cracks; segments
  are oriented so the surface faces the outside corners; the loops they form
  are fanned from a vertex whose chords all cross the cube's interior (a
  chord lying on a face could be drawn by the neighbouring cube too). Unit
  tests check every case, and random grids give closed, consistently wound
  meshes.
- `extract_surface_points` gives the surface voxels as points: every
  observed voxel with a face neighbour of the other sign that is no nearer
  zero (about one point per voxel of surface), moved onto the zero level
  along the gradient as far as the linear crossing on the axis nearest the
  gradient puts it.
- **Blocks and incremental extraction.** The extraction is per block: a
  block's mesh (its owned vertices, and its triangles naming their owners by
  block and rank) or its surface points are kept by `MeshExtractor` and
  `CloudExtractor`. A call rebuilds only the blocks integration changed since
  its last call, found from the per-block stamp the integrator already
  writes, and the blocks around each of them (a block's output reads its 26
  neighbours); the flat mesh is then assembled from the blocks. The output is
  exactly a fresh extraction's, as the tests check, though vertex numbering
  differs from the earlier single-pass version (positions and triangles are
  the same). A block reads its neighbourhood through a 27-entry neighbour
  table that the volume keeps as blocks are allocated, copied into a padded
  11x11x11 array with per-row bitmasks of observed and negative voxels, so
  cubes and edges with a sign change are found by bit operations.
  `extract_surface_points` keeps its signature and order; a one-shot call
  allocates nothing once the cloud has its capacity.
- `Raycaster::render` renders depth (`z`), normal (camera frame) and grey
  images from any pose and calibration. Rays are clipped to the box the
  blocks span, walk the block grid skipping unallocated blocks, step through
  the TSDF by its value (at least half a voxel), and stop at the first
  positive-to-negative crossing, refined once by the secant method.

Pixel rays are cached per calibration and image size; the integrator,
extractor and raycaster keep their scratch, so once the blocks of a view
exist, integrating, rendering and extracting again allocate nothing
(`tests/steady_state_allocations.rs`).

## Accuracy

On exact synthetic depth (320x240, `tests/shapes.rs`), errors in voxels:

| Scene | Pinhole | Fisheye |
| --- | --- | --- |
| Plane, one view, 2 cm voxels: mean / p99 vertex distance | 0.0002 / 0.0009 | 0.004 / 0.09 |
| Sphere r = 40 cm, 32 views, 2 cm: mean / max | 0.043 / 0.25 | 0.052 / 0.37 |
| Box 79x60x41 cm, 42 views, 2.5 cm: faces (beyond the truncation distance from an edge) median / overall p95 / max | 0.017 / 0.26 / 0.39 | 0.047 / 0.25 / 0.44 |
| Room with a sphere and a box, 12 views, 3 cm, raycast from a new pose: depth error median / p90 | 0.008 / 0.15 | 0.004 / 0.06 |

The sphere and box meshes are closed and consistently wound (every edge in
exactly two triangles, Euler characteristic 2, one component), every point
of the true sphere has a vertex within a voxel, grey follows the scene's
pattern, and rendered back from its view the plane matches the truth to
within 0.1 voxel on all (pinhole) or 99.7 % (fisheye) of the pixels at least
10 px from the border.

Known limits, inherent to projective TSDF fusion:

- Within about a truncation distance of convex edges and corners, rays that
  reach a voxel through the neighbouring face count it as behind the surface,
  so edges round off by up to half a voxel.
- Distances along the ray exceed the true distance by one over the cosine of
  the viewing angle, differently per view, so the TSDF's gradient (and the
  normals taken from it) can tilt by up to about 25 degrees where voxels
  average different views (1 % of the sphere's vertices are off by more than
  about 17 degrees).
- Depth is taken as given: the integrator has no noise model, and limits
  depth only by `min_depth` and `max_depth` (in `z`; a fisheye's rays near 90
  degrees can reach far beyond that in range, so mask what the sensor cannot
  measure).

## Speed

`cargo run --release -p eidos-reconstruction --example integrate_timing`
integrates 1280x800 depth at 3 cm voxels (truncation 12 cm) into a 6x5x3 m
room holding a sphere and two boxes, the camera walking 1 cm per frame. On a
Ryzen 9 5900X core (busy host, median of 59 frames; the extraction rows are
the median of 5 runs, and the large-volume rows below the minimum of 15):

| | Pinhole (fx 900) | Fisheye (fx 400) |
| --- | --- | --- |
| Integration per frame | 45 ms (about 900 blocks in view) | 119 ms (about 2,350 blocks) |
| Building the pixel rays (once per calibration) | 125 ms | 235 ms |
| Raycast 1280x800 | 0.74 s | 0.62 s |
| Marching cubes, from scratch | 5.5 ms (62,500 triangles) | 18 ms (207,000) |
| Surface points, from scratch | 3.7 ms | 12 ms |
| Marching cubes, kept extractor after 5 frames | 5.3 ms (865 of 931 blocks rebuilt) | 17 ms (2,320 of 2,418) |
| Surface points, kept extractor after 5 frames | 3.7 ms | 12 ms |
| Binary PLY / web layout | 0.6 / 0.8 ms | 1.7 / 2.2 ms |

The walk changes nearly every block between keyframes, so a kept extractor
saves little there. `cargo run --release -p eidos-reconstruction --example
surface_timing` builds a larger volume (3,465 blocks at 4 cm, a room scanned
by noisy depth) and times the surface from scratch and after each further
frame. Against the previous single-pass kernels on the same machine: marching
cubes from scratch 30-42 ms against 70-74 ms (1.8-2.3x), surface points 23-25
ms against 70 ms (about 3x), and marching cubes after one frame 15-21 ms
against 67-71 ms (3-4x). The gap to 3x for marching cubes is the padded
gather and mask pass, about two thirds of it; the neighbour reads are a third of that.

Integration is about half allocation (per pixel) and half the voxel update
(per voxel; the fisheye's projection and wider view cost more there); a
raycast is about 0.7 us per ray. Every kernel is scalar.

### Integration update on the CM5 (2026-11-07)

`dense_map_node_bench` on the recorded live video (1280x800, 700 frames,
budget 0, 88 keyframes), one A76 core on Raze #2. Integrate totals 9.5 s,
of which the block update is about 8.9 s. Timers and the 54 MHz counter
(`cntvct_el0`) were put round the update's parts for this run, then removed.
The diagnostic patch is kept at `$S/wholegraph/diag-update2.patch`.

| Part | Time (88 keyframes) |
| --- | --- |
| Block centres (f64) | 0.69 s |
| Voxel projection (fisheye vector kernel) | 2.11 s |
| Per-voxel loop | 6.65 s |
| of it, near voxels: signed distance (bilinear depth, range sqrt) | 1.17 s |
| of it, near voxels: silhouette check | 0.82 s |
| of it, near voxels: TSDF and weight update | 1.18 s |
| of it, near voxels: grey average | 0.81 s |

Voxel counts: 160.6 M visited, 152.0 M inside the image, 55.8 M near the
surface, 46.1 M updated. No part dominates. A branchless prefilter of the
near test before the loop gave the identical mesh but ran about 1% slower
(9.60 s against 9.45-9.51 s), so it was dropped. The patch is kept at
`$S/wholegraph/near-prefilter.patch`. The sweep's warp (85 ms per
keyframe) was the next target; see "Warp sampling on the CM5" in
`docs/depth.md`.

## Export

`write_mesh_ply` / `write_cloud_ply` append PLY 1.0, ASCII or binary little
endian: `x y z` (float), `nx ny nz` (float) when every vertex has a normal,
`red green blue` (uchar, the grey) when every vertex has grey, and for
meshes `element face` with `property list uchar uint vertex_indices`.

`write_mesh_web` / `write_cloud_web` append the compact web layout, all
little endian, each section starting on a 4-byte boundary so a viewer can
view it as a typed array without copying:

| Offset | Size | Content |
| --- | --- | --- |
| 0 | 4 | magic: `EIDM` (mesh) or `EIDP` (points) |
| 4 | 2 | version `u16` = 1 |
| 6 | 2 | flags `u16`: bit 0 normals, bit 1 grey |
| 8 | 4 | vertex count `n` (`u32`) |
| 12 | 4 | triangle count `t` (`u32`; 0 for points) |
| 16 | 12 | bounding box minimum, 3 x `f32` |
| 28 | 12 | bounding box maximum, 3 x `f32` |
| 40 | `6n`, padded to 4 | positions, 3 x `u16` per vertex: `min + q / 65535 (max - min)` |
| | `4n` (if normals) | normals, 4 x `i8` per vertex: `x, y, z` times 127, then 0 |
| | `n`, padded to 4 (if grey) | grey, one byte per vertex |
| | `12t` | triangles, 3 x `u32` vertex indices |

Positions are quantised to 1/65535 of the box (0.15 mm across 10 m), about
half the bytes of `f32`. In JavaScript:

```js
const view = new DataView(buffer);
const n = view.getUint32(8, true), t = view.getUint32(12, true);
const flags = view.getUint16(6, true);
let at = 40;
const quantised = new Uint16Array(buffer, at, 3 * n);
at += Math.ceil((6 * n) / 4) * 4;
const normals = flags & 1 ? new Int8Array(buffer, at, 4 * n) : null;
if (flags & 1) at += 4 * n;
const grey = flags & 2 ? new Uint8Array(buffer, at, n) : null;
if (flags & 2) at += Math.ceil(n / 4) * 4;
const indices = new Uint32Array(buffer, at, 3 * t);
```
