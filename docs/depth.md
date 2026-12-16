# Dense depth

`eidos-depth` (`eidos::depth`) turns images of known geometry into dense
per-pixel depth: the first step of dense reconstruction, before fusing depth
maps into a volume. It is `no_std` + `alloc`, native throughout, and every
operation keeps its scratch between calls and writes caller-owned outputs
(`tests/steady_state_allocations.rs` checks that warm calls allocate
nothing).

| Type | What it does |
|---|---|
| `PlaneSweep` | depth of one image from neighbouring images of the same moving camera with known poses (pinhole or fisheye, no rectification) |
| `ConsistencyFilter` | keeps the depths that other views' depth maps agree with |
| `StereoSgbm` | OpenCV's `StereoSGBM` on a rectified pair (`MODE_SGBM`, `MODE_HH`) |
| `StereoBm` | OpenCV's `StereoBM` on a rectified pair |
| `RectifiedStereo` | rectifies a calibrated pair with `eidos-calibration`'s Bouguet rectification; `disparity_to_depth_map` takes the disparities back to depth |
| `downsample_half`, `half_calibration`, `remap_bilinear` | the image steps around them |

A `DepthMap` holds, per pixel, the depth along the optical axis (the camera
`z`, in the poses' length unit; `0` for none), a confidence in `[0, 1]` and
the number of views behind it.

## Plane sweep

`PlaneSweep::compute(calibration, reference, neighbours, out)` takes a
`SweepView` (a `GreyImage` and its `reference_from_camera` pose) for the
reference and for each neighbour (1 to 16).

1. **Planes.** `planes` fronto-parallel planes of the reference camera,
   evenly spaced in inverse depth from `max_depth` (plane 0) to
   `min_depth`, so neighbouring planes are about equally far apart in
   disparity at every depth.
2. **Warps.** For each plane and neighbour, each reference pixel's ray
   (`unproject_pixel`) is cut by the plane and projected into the neighbour
   (`project_camera_point_checked`): the lens model is applied exactly, so
   fisheye frames need no rectification. Projecting every pixel at every
   plane would cost more than the matching, so the projection is exact on a
   grid of every `grid_step`-th pixel at every `plane_step`-th plane
   (default 4 and 4) and interpolated in between, bilinearly across the
   image and linearly in inverse depth. The test
   `interpolated_warps_match_exact_warps` holds the result to the exact
   warps (99 % of depths within 0.5 %).
3. **Cost.** The neighbour, sampled bilinearly at the warped positions, is
   census-transformed (`census_radius` 2 is 5x5, 24 bits, the default; 3 is
   7x7); the Hamming distance to the reference's census is summed over a
   `(2 cost_radius + 1)^2` box and scaled to 0..255.
4. **Best views.** Per pixel and plane, the costs of the `best_views` lowest
   neighbours (default 2) are averaged: a point hidden from some
   neighbours still matches in the others. Pixels seen by fewer than
   `min_views` neighbours get the highest cost.
5. **Aggregation.** Semi-global matching over the planes (`SgmPaths::Eight`
   by default, or `Four`, or `None` for the raw costs), penalties `p1` for a
   one-plane step and `p2` for more, in cost units.
6. **Depth.** Each pixel takes the plane of least aggregated cost, refined
   by the parabola through the raw costs around it when they bracket it
   (the aggregated costs flatten towards their minimum and would pull the
   estimate onto whole planes). The confidence is the cost margin
   `(S2 - S1) / S2` against the best cost more than one plane away;
   `min_margin` drops weak depths. Winners on the first or last plane are
   dropped (outside the range), as are pixels that fewer than `min_views`
   neighbours see at the chosen depth. `views` counts the neighbours that see
   the point at its depth.

### Plane families

`PlaneSweepConfig::directions` adds plane families along scene directions
(unit normals in the reference frame, normalized by the sweep; the bench's
`--sweep-dirs up,x,z` gives the map's up and the two horizontal axes). With
`opposite` (`PlaneSweepConfig::opposite`, default on) a direction is swept in
both orientations, so a floor and a ceiling are both covered; off, each
direction is one family (a third less sweep work with the up axis). The
dense node and `dense_map_replay` default to off. The fronto-parallel family
stays. The planes of a family have
normal `n` in the reference camera's frame (`R^T` of the reference pose) and
offsets `d` from the camera's centre, evenly spaced in `1/d` between
`min_depth` and `max_depth` as the fronto-parallel planes are in depth. A ray
meets the plane at depth `d / (n . r)`, so the inverse depth along each ray
is `(1/d) * (n . r)`: the warps, census costs and the aggregation are the
fronto-parallel ones, with each ray's dot product `n . r` scaling the plane
index's inverse depth. A ray that cannot meet a plane in front (`n . r <= 0`)
is unseen for that plane.

Every family is warped, costed and semi-global aggregated on its own, and
each pixel's plane is chosen across the families by `FamilyCombine`:

- `Cost` (the default): the plane of least aggregated cost over all
  families. The families share the penalties and cost scale, so their costs
  compare directly.
- `Margin`: each family picks its own plane, and the winner is the family
  with the largest cost margin.

With `directions` empty (the default) the sweep is the fronto-parallel one,
bit for bit. A direction equal to the reference's optical axis duplicates
the fronto-parallel family, whose costs win every tie
(`a_fronto_parallel_direction_changes_nothing`). The cost is one full sweep
per family: three directions are seven families.

### Textureless fill

`PlaneFill::fill` (opt-in, after a sweep) fills low-texture regions where the
sweep finds nothing. A pixel is textureless where the mean grey gradient
`(|dx| + |dy|) / 2` over its 5x5 window is below `max_gradient`; connected
textureless pixels form a region. The sweep's depths on a band around the
region (`band` pixels, past the 2-pixel rim the 5x5 window leaves out) are
fitted with a plane by RANSAC (128 deterministic three-point samples, inliers
within `tolerance` of the depth, the median offset of the inliers). The
region's unfilled pixels take the plane's depth where the plane meets the ray
in front and inside the sweep's range, but only if the plane passes the
photometric check through its homography: for each neighbour, the reference
grey at each filled pixel must match the neighbour's grey where the plane
sends it (mean absolute difference within `max_photometric` levels, over at
least half the region), in at least `min_views` neighbours. Filled depths get
`confidence`. The fill never overwrites a sweep depth.

The textureless test runs on integers: `|dx| + |dy|` per pixel in 16 bits,
5-row column sums, then 5-column sums against the smallest window sum that
fails `(sum / 2) / 25 < max_gradient` in `f32` (the test is monotone in the
sum, so one binary search per fill finds it; the decisions are the `f32`
test's, for every reachable sum). The band gather tests a band row segment
at a time and stamps the pixels it takes, so the points and their order are
the same however the segment is scanned. With the `neon` feature on aarch64
the gradient rows, the window sums and the segment tests run in NEON lanes
(`sweep/fill/neon.rs`); the RANSAC inlier count is already vectorised by
the compiler (`ld3` over eight points) in both builds.

## Semi-global aggregation

`sgm.rs` is the one SGM kernel the sweep and `StereoSgbm` share. Along each
direction,

```text
L(p, d) = C(p, d) + min(L(p-r, d), L(p-r, d±1) + P1, min_k L(p-r, k) + P2)
          - min_k L(p-r, k) - P2
```

the paper's recurrence minus `P2`, as OpenCV keeps it, so values stay below
the largest cost and fit `i16`. A pass computes four directions at once (along
the row and from the previous row's columns `x - 1`, `x`, `x + 1`); the
forward pass covers left, up-left, up and up-right, the backward pass the
mirror four. The test `aggregation_matches_the_recurrence` holds both path
sets to the paper's recurrence computed path by path.

## Multi-view consistency

`ConsistencyFilter::apply` checks a depth map against other views' maps: each
pixel's point goes into the other view, that view's depth at the nearest
pixel comes back, and the pair agrees when the reprojection lands within
`max_reprojection_px` and its depth within `max_relative_depth` (COLMAP's
geometric consistency). Depths agreed with by fewer than `min_views` maps are
removed, and the count per pixel is written out. It is the multi-view
counterpart of the left-right check.

## Rectified two-view stereo

`StereoSgbm` and `StereoBm` follow OpenCV 4.13's `StereoSGBM` and `StereoBM`
on grey images, parameters under OpenCV's names with OpenCV's defaults and
substitutions (`P1 = 0` means 2, `disp12MaxDiff <= 0` means 1 for SGBM, and
so on), and write OpenCV's `CV_16S` disparities: 16 times the disparity,
`(min_disparity - 1) * 16` where there is none.

- **SGBM.** Sampling-insensitive BT costs (`calcPixelCostBT`) on the
  clipped x-Sobel image and on the raw image (divided by 4), block sums
  with the border replicated, SGM over 5 directions in one pass
  (`SgbmMode::Sgbm`) or 8 in two (`SgbmMode::Hh`),
  the uniqueness test, the parabolic 1/16 pixel step, the left-right check
  against the right view's best disparities, a 3x3 median, and the speckle
  filter. OpenCV's uniqueness test compares the paper's sums (the offset
  form plus `P2` per path); so does this one. `MODE_HH4` and
  `MODE_SGBM_3WAY` are not implemented.
- **BM.** The x-Sobel or normalized-response pre-filter, sums of absolute
  differences over the block, the texture and uniqueness tests, OpenCV's
  sub-pixel formula, the valid region of `getValidDisparityROI`, then the
  left-right check of `validateDisparity` (with `disp12_max_diff >= 0`)
  and the speckle filter. `min_disparity` must not be negative.

`RectifiedStereo::new(&model, size, config)` runs `stereo_rectify` and
builds both maps (`stereo_rectify_maps`); `rectify` remaps a pair (bilinear,
black outside), and `disparity_to_depth_map` reprojects the disparities
through `Q` into depth in the rectified left camera.

### Against OpenCV

A script outside the repository (`compare_stereo.py`) runs both on a
synthetic pair (a recorded frame shifted by a smooth disparity map, with
noise) and on two real recorded frames, at 640x400 and 1280x800, for five
SGBM parameter sets (defaults; block 5 with uniqueness, speckles and the
left-right check; `MODE_HH` with block 7; negative `minDisparity`; block 1)
and four BM sets (defaults; block 15 with texture and uniqueness; the
normalized pre-filter; speckles, left-right check and `minDisparity` 4).
35 of the 36 runs are bit-identical to `cv2` 4.13. The last (BM with
speckles, left-right check and `minDisparity` 4 on the real 640x400 pair)
differs in 4 of 256,000 pixels, all within a pixel. OpenCV also leaves
stray values in the columns left of `minDisparity` where this code reports
none.

Speed, one core of a loaded Ryzen 9 5900X (release, default portable build;
OpenCV single-threaded with its AVX2 dispatch), on the real pair with 64
disparities: SGBM block 5 93 ms at 640x400 and 396 ms at 1280x800 (OpenCV
29 and 124 ms), `MODE_HH` 130 and 573 ms (44 and 186), BM block 21 34 and
139 ms (9 and 35). The kernels are scalar; vector backends are the next
step.

## Accuracy and speed

Synthetic scenes ray-traced with known geometry (`src/tests/scene.rs`: a
wall at 4 m, a floor and a box, smooth random texture, 4 samples per
pixel), the reference camera and four neighbours 10 to 15 cm away with small
rotations, 96 planes from 1 to 8 m:

| Camera | Coverage | Within 3 % | Median error |
|---|---|---|---|
| 320x240 pinhole with radial distortion | > 99 % | > 98 % | < 0.6 % |
| 640x400 fisheye (the recorded camera at half size, about 130 degrees) | > 99 % | > 95 % | < 0.8 % |

(the test thresholds). The consistency check on the pinhole scene leaves
more than 99.5 % of the depths within 3 %. SGBM on a rendered pinhole pair
(12 cm baseline) puts more than 90 % of its depths within 3 %, and a
rectified fisheye pair has no depth bias.

`depth_replay` (bench crate) runs the sweep on keyframes of the recorded
1280x800 fisheye video with the smoothed poses of `tag_map_replay`:

```text
depth_replay video_map_v2.json a.raw,b.raw --keyframes 6 --out DIR
```

It picks four neighbours per keyframe (baselines 3 to 40 cm, within 60
frames, optical axes within 25 degrees), takes the depth range from the
sparse cloud, matches at half resolution (640x400) with 96 planes and
8-path SGM, checks the keyframe's map against two neighbours' maps (2 px,
5 %), and writes 16-bit PGM depth (mm) and confidence maps. On six
keyframes: 89-95 % of pixels get a depth, 25-37 % (30 % on average) pass the
consistency check, and a sweep takes about 1.9 s on one loaded desktop core
(8.3 s at full resolution; 1.1 s at half resolution with 64 planes and 3
neighbours). The surviving depths follow the scene's surfaces; the large
blank walls and floor of the recording, with poses from a few tags, stay
noisy at the few-percent level, so the check removes most of them.

### Plane families and the textureless fill on the recorded video

`dense_map_replay` on the first 560 frames (86 keyframes, quarter size,
48 planes from 0.3 to 12 m, the census 2, 4 cm voxels), with the live poses,
each run against the same posed neighbours:

| Run | Depth, median (mean) | Bottom third | Tag pixels with depth | Tag error median / p90 | Consecutive keyframes within 5 % | Median difference | Surface voxels alive | Triangles | Floor |
|---|---|---|---|---|---|---|---|---|---|
| baseline (fronto-parallel) | 46 % (45 %) | 24 % | 89 % | 1.9 % / 6.7 % | 40 % | 7.1 % | 13,381 | 28,590 | 1.46 m^2 |
| up, x, z, cost | 59 % (58 %) | 38 % | 97 % | 1.5 % / 5.4 % | 36 % | 8.2 % | 13,954 | 32,325 | 1.66 m^2 |
| up, x, z, margin | 59 % (58 %) | 38 % | 97 % | 1.5 % / 5.5 % | 36 % | 8.3 % | 13,320 | 31,242 | 1.45 m^2 |
| baseline + fill | 48 % (49 %) | 27 % | 89 % | 1.9 % / 6.7 % | 43 % | 6.4 % | 13,816 | 30,453 | 1.62 m^2 |
| up, x, z, cost + fill | 62 % (62 %) | 42 % | 97 % | 1.5 % / 5.4 % | 38 % | 7.8 % | 14,103 | 32,936 | 1.69 m^2 |

The sweep takes 230 ms per keyframe for the baseline and 1,274 ms with the
three directions (seven families), the minimum of three runs of 120 frames
on a loaded x86 host; the fill is a few milliseconds more. The table's
bottom-third and tag columns come from the depth maps written by
`--depth-dir`; agreement is over all 85 consecutive keyframe pairs, with
the depth decoded at the sweep's 12 m range and the live poses. The floor is
the dominant horizontal plane below the cameras, its voxels at 4 cm.

## Census losers (2026-11-02, Arm, qemu-aarch64 instruction counts)

Measured on the release build, `-cpu max`, `-one-insn-per-tb -d exec` trace lines per executed instruction, with the harness's own instructions subtracted.

| Variant | Instructions | Verdict |
|---|---|---|
| Per-pixel `count_ones` census word cost (before) | 68.0 per blend pixel | kept |
| Batched: pairs gathered per span, one Hamming pass, per-pixel cost after | 170.5 per blend pixel | dropped (2.5x more) |
| Scalar `count_ones` batch (LLVM vectorises: `cnt` and `uaddlp` over 8 pairs) | 6.1 per pair | kept as the count |
| Hand NEON `udot` batch (`cnt`, `udot` against ones, `addp`, 4 pairs per step) | 7.0 per pair | dropped |

The batch restructure's x86 run (callgrind with cache simulation over six keyframes) was stopped before it finished; it does not change the verdict. The dropped patch is kept at `$S/arm/depth-census-batch.patch`.

## Plane fill on Arm (2026-11-02, qemu-aarch64 instruction counts)

Retired guest instructions in the fill's code (`sweep/fill.rs` and
`sweep/fill/neon.rs`, inlined stages included), two fills of the 320x240 synthetic textureless patch with two
neighbour views, release build. Output identical in every build (digest of the
depth map, and `dense_map_replay` JSON and PLY on the recorded video).

| Build | Instructions | Stages that moved |
|---|---|---|
| Before (scalar, `f32` window sums, a full 13x13 test per region pixel) | 83.4 M | gather 51.9 M, textureless 14.2 M, gradient 2.7 M |
| Scalar rows (integer sums, clipped segments) | 39.3 M | |
| NEON rows | 30.5 M | textureless 5.4 M, gradient 0.2 M |

Not done: the flood and the region-start scan (3.2 M) stay scalar; the
photometric check (3.6 M, and `project_camera_point_checked`, 1.8 M in the
calibration crate) runs per pixel through the lens model.

## Warp sampling on the CM5 (2026-11-07, no-go)

The census warp writes each plane's view samples with a bilinear tap per
pixel: the interior path (`sample_interior`) in each 4 px grid cell at sweep
size. It was the largest part of the sweep (about 85 ms of the 257 ms per
keyframe). Two vector forms were tried with identical output: differential
tests on x86 and simd, and the same mesh on the board. Neither was faster.
`dense_map_node_bench` on the recorded live video (1280x800, 700 frames,
budget 0, 88 keyframes), one A76 core on Raze #2, base dev 75b0ea8f, runs
alternating base, new, new, base:

| Variant | Sweep per keyframe | Against base |
| --- | --- | --- |
| Base (scalar, per cell) | 257.1-257.4 ms | |
| Vector bilinear inside each cell (`gather_pairs` taps, 4 lanes) | 256.5-256.7 ms | -0.6 ms (noise) |
| Positions pass, then one vector sampler per span | 263.3-264.4 ms | +6.8 ms |

The cells are 4 px, one NEON register, so the per-cell setup is what the
first form leaves; the second form spends more on its position buffers and
lane fix-ups than the gathers save. NEON has no gather, so the taps stay
per-lane loads either way. The patches are kept at
`$S/wholegraph/warp-span-v2.patch` and `$S/wholegraph/warp-diag.patch`
(the latter adds a tick split of positions against sampling, not yet run).
