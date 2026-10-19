# Changelog

All notable changes to this workspace should be documented in this file.

The format is based on Keep a Changelog and Eidos follows Semantic Versioning.

## [Unreleased]

- **Bench: `live_map_replay --intrinsics FILE`, a fixed camera instead of self-calibration.** The file holds `fx`, `fy`, `cx`, `cy` and four distortion terms `k` (a live output's `camera` object works too); no opening frames are read for calibration. On the synthetic `thin` scene with the known camera the mapper poses 70 % of 800 frames (median 9 cm, 90th percentile 22 cm), where its own calibration from tags gave 35 % and 92 cm. The lens model is still `--lens`.

- **Bench: `synth_scene`, synthetic ground-truth scenes for pose, depth and mesh.** It ray-casts a room (floor, walls, ceiling, boxes, a table, thin poles, 14 36h11 tags at known poses) through the test video's fisheye camera on one core, with mild motion blur, a lens blur, sensor noise and vignetting. It writes the frames in the format `live_map_replay` reads, the camera-to-world poses in its convention, quarter-size depth every sixth frame, a labelled ground-truth mesh and a scene description. The `room` scene has a strong floor texture and a 261-frame stretch with no tag in view; `thin` has a weak floor, twelve 1 to 3 cm poles 0.5 to 1 m from the walking path and a shorter trajectory. Measured on main's `live_map_replay` and `dense_map_replay`: on `room`, 1265 of 2000 frames posed with a 7 cm median and 24 cm 90th-percentile position error after rigid alignment, and a reconstruction whose floor is 4.4 cm median and 43 % complete, walls 11 % complete. On `thin` the mapper poses 35 % of 800 frames (a 92 cm error), so its dense numbers are not meaningful yet. The `room_weak` variant (same trajectory, weak floor) poses 50 % of frames. The scoring tool is `synth/eval_synth.py` in the session directory (numpy only).
- **Bench: `live_map_replay` and `dense_map_replay` report heap per stage and stream their JSON.** Under the `tools/heap_counter` preload each stage's steady-state allocation calls are printed. `live_map_replay` allocates 68 calls per frame instead of 260: its window bundle adjustment reuses one factor graph and its index tables, the pose refinement works in reused buffers, track sightings are stored as `f32` (exact, since every pixel is an `f32` detection or flow result), and new tracks presize their lists. Its JSON is written record by record. On the 2042-frame replay, peak RSS falls from about 66 MB to 46 to 48 MB, the output is unchanged (poses, tags, points, loop closures compare equal in all four standard runs), and user CPU is within noise. `dense_map_replay` streams its keyframe records and document through a sidecar file, and halves frames into recycled buffers. Its output is unchanged apart from timings. The dense peak (about 413 MB) is reached around keyframes 20 to 60, during TSDF volume growth in `integrate`, not in the JSON or mesh stages.
- **Bench: `live_map_replay` drops dead tracks.** A track that LK lost and whose last sighting has left the window bundle adjustment's eight keyframes (every 10 frames) is removed from the track list; the kept tracks keep their order. Peak RSS on the test video falls from 67 MB to 49 MB (all tags, two back-to-back pairs, one core); user CPU time is unchanged. The feature-only runs are not bit-identical to before (the drift stays at the rounding level, 1e-9 m at first, then grows), with accuracy at parity: after 300 frames 0.13 m median against 0.15 m. Measured and rejected on the way: re-finding lost map points by projection and BRIEF matching (all tags 1668 posed and 17 jumps over 25 cm, against 1981 and 2), and a forward-backward LK check at 1 px (all tags 1837 posed, 12 jumps, and twice the user CPU).
- **Features: ORB's scalar orientation moments and Harris sums read rows as slices.** The scalar build took one bounds-checked pixel read per tap; `ic_moments` now reads each patch row as one slice, and `harris_sums` reads each block row with its neighbours as one slice. The integer sums are unchanged, so keypoints, angles and descriptors are bit-identical. On `Orb::detect_and_compute` (500 points, one core, the real 1280x800 frame, minimum of 30 calls) the scalar build went from 18.2 ms to 10.4 ms; the `x86` build takes 4.2 ms.

- **Motion: sparse Lucas-Kanade has SSE2 window kernels on x86-64, and faster scalar ones.** With the `x86` feature, `SparseLucasKanade` runs its window kernels (bilinear taps, residuals, dot products, the Scharr pass, the 2x2 reduction) in SSE2 through `pmaddwd`, so the sums are the scalar kernels' integer sums and the tracks are bit-identical to the scalar build. The scalar kernels read their taps as equal-length slices and sum products in 32-bit blocks of eight, which the compiler vectorizes; the products stay exact for the kernels' scale (values up to 8192). On `lk_track_bench` (500 points, 11x11 window, one core, user CPU time) the scalar build takes about 0.78 of its former time and the `x86` build about 0.68; a `live_map_replay` run gives the same JSON except for the timings. The NEON kernels are unchanged.
- **Aruco: joint multi-tag pose covariance (`multi_tag_covariance`).** The covariance of the joint camera pose (`camera_from_reference`) is `sigma^2 (J^T J)^-1` over the corners of all inlier tags, with the same pose parameterisation as `pose_covariance`. Its Monte Carlo test passes on the wall of four tags at 0.5 px noise. The all-pixel band fit tried for corner refinement is test-only: on the synthetic sweep it wins only from about 28 px, and in the live mapper it gave 11 pose jumps over 25 cm against 2 on main, so it is not used.

- **Aruco: 6x6 pose covariance from the corners' noise (`pose_covariance`, `TagPoseSolution::covariance_best` / `covariance_alternative`, `residual_corner_sigma_px`).** The covariance of a tag's pose is `sigma^2 (J^T J)^-1` for the Jacobian of its eight projected corners with respect to the pose (rotation as a camera-frame rotation vector, then translation), by central differences through the calibration's lens model; `None` for a singular pose. On 300 synthetic solves with 0.5 px corner noise, the empirical spread of the solved x and z translations is within 25 % of the predicted one (test `pose_covariance_predicts_the_spread_of_noisy_solutions`).
- **Bench: `dense_map_replay` coarse pass with 12 planes by default (`--coarse-planes`, `--coarse-halvings`).** The coarse level of the coarse-to-fine sweep runs 12 planes at half the sweep's size (was 24). On the first 150 frames of the test video the band-4 result keeps the agreement (0.982 against the full search, 0.979 with 24 planes) and the valid share (0.501 against 0.514), with the fine sweep at 11 planes per pixel per family; CPU is about 5 % lower (min of three interleaved runs, 9.8 s against 10.4 s). A 1/16-size coarse pass (`--coarse-halvings 2`) drops agreement to 0.966 and is not the default. A coarse pass at 48 planes lowers agreement too (0.933), so the coarse depth is not the limit at band 4.

- **Depth: compressed-label semi-global aggregation over the band (tried, not kept).** Each pixel carried a window of labels around its coarse plane, with neighbour paths mapped through the base difference, so the SGM and the selection ran over the window instead of 48 planes. The windowed kernel matches the dense aggregation exactly when every window covers all planes, but a narrow window (band 4, 9 labels) changes the results: the dense band path, whose out-of-window labels cost 255 and still feed the paths, keeps agreement 0.979 and the windowed one 0.944. Per-tile windows that cover each tile's searched planes give 0.968 agreement and were not faster (13.5 s), as their windows are wide. Dropped; the dense band path stays.

- **Depth: coarse-to-fine plane sweep (`PlaneSweep::compute_coarse_to_fine`, `dense_map_replay --coarse-band N`), opt-in.** A sweep at half the resolution (half the planes) gives each pixel a depth; the sweep at full resolution then searches, per tile of 16 pixels and plane family, only the planes within `N` of the coarse depth of its pixels, and computes warps, census and costs for those tiles (and one tile around them, for the census windows). Pixels with no coarse depth are not searched, which is the one quality cost. On the first 150 frames of the test video (two views, `--sweep-dirs up --fill-planes`), a band of 4 searches 9.6 planes per pixel per family where the full search does 48 and keeps the valid share (0.51 against 0.49) with 98 % of the pairs both valid agreeing within 5 %, where the full search keeps 100 % of them. CPU time falls only from about 12.9 to 11.1 s (interleaved, min of two runs, whole run) since the dense SGM, aggregation and selection still run over every plane. Searching the coarse-invalid pixels in full (not run) recovers the agreement but leaves 31 planes per pixel and no time saved. The default stays the full search.

- **Bench: `dense_map_replay --views N`, neighbour views per keyframe, and the measured trade-off.** Two views (one before, one after) instead of four cut the whole-run user time on the 2042-frame test video from 228 s to 166 s (0.73x) and the median keyframe agreement error (`demo/agree.py`) from 6.1 % to 5.4 %, with the share of pairs within 5 % about the same (0.47 against 0.43, up); the surface grows from 87k to 101k voxels and the mesh from 155k to 185k triangles, which was not judged here. Fewer planes lose: 32 planes with two views cut the time only to 154 s and drop agreement to 0.39 (median 7.2 %). Two views are now the default (`dense_map_replay --views 4` restores four).

- **Depth: the plane sweep's census works on byte planes, and its merge and warp are leaner (`PlaneSweep`).** The census distance is the count of differing census bits per window offset, accumulated a byte per pixel from precomputed reference planes, so no packed census words are built per plane and view. The warp lands in the padded image the census reads, and the best-view merge runs as a gather plus vectorizable min/max passes. The outputs are unchanged: keyframe depth maps are byte-identical to before on the first 150 frames of the test video (quarter size, `--sweep-dirs up --fill-planes`). On one x86 core the sweep's per-keyframe CPU time falls from about 590 ms to about 540 ms per stage profile, and the whole `dense_map_replay` run from 25.4 s to 19.5 s user time (min of 3, interleaved). `dense_map_replay` gains `--sweep-repeat N`, which reports the fastest of N sweeps per keyframe for timing.
- **Estimation: pose covariance, max-mixture loop constraints and a hypothesis set.** `eidos-calibration` gains `refine_pose_covariance`: the covariance of a refined pose, `sigma^2 (J^T W J)^-1` from the solver's normal matrix, with the residual variance weighted by the robust weights. `eidos-estimation` maps it to a pose's own frame (`reference_pose_covariance`, `pose_sigma`: metres and degrees), gains `Sim3PoseGraph::add_mixture_constraint` and `optimize_max_mixture` (Olson and Agarwal's max-mixture: each loop edge is its Gaussian mixed with a broad null, the component chosen per round by its likelihood at the current values, and the wrong edge ends in its null component), and a generic `HypothesisSet` (log-weights, duplicate merging, pruning, the commit ratio). Tests cover the covariance against a hand-derived case, a wrong loop that is ignored while a right one is kept, and the set's commit and prune rules. `live_map_replay` writes `sigma_pos` and `sigma_rot_deg` for every pose, `hyps` (pose, weight, rms, kept points, source) with `chosen` and `why` when there are two or more hypotheses, and a top-level `loop_edges`. A shadow set re-scores the starts the committed pose did not take, with the frame's full evidence, and in feature-only stretches (no mapped tag in view for 5 frames, `TAKEOVER_TAG_GAP`) one takes over after 20 times the likelihood over three frames (`ALTERNATE_TAKEOVER`, on). The likelihood is bounded: each frame fits a Student-t inlier model by EM from its own residuals (inlier share from 0.8, at most 0.95), a tag's four corners count as one observation, and each frame adds at most 3 nats to an alternate's lead. `optimize_max_mixture` starts with every mixture real; starting from the null let a correct loop far from the drifted chain be rejected. `hyps` weights are normalised posteriors and `why` is a short reading ("tag_b rejected: 0.7 px vs 0.4 px"). Against the committed-pose-only mapper: tags-until-300 has 3 jumps over 25 cm instead of 36 and 1203 frames posed instead of 1123; all tags (1981 posed, 2 jumps) and tags-off 1200-1700 are unchanged; tags-off 400-1100 has 5 jumps instead of 3 (a takeover at frame 1309, after tags return). The synthetic room is unchanged (no takeover fires).

- **Depth: plane families along scene directions, and a plane fill for textureless regions (`PlaneSweep`, `PlaneFill`).** `PlaneSweepConfig::directions` sweeps planes along up to four given directions (both orientations, besides the fronto-parallel family), and `FamilyCombine` picks each pixel's plane across the families by least aggregated cost (`Cost`) or by largest margin (`Margin`); the default sweep is unchanged, bit for bit. `PlaneFill` fills the unfilled pixels of low-texture regions from a RANSAC plane fitted to the sweep's depths around them, only where the plane agrees with the neighbour views through its homography. On the first 560 frames of the test video, the baseline keeps 24 % of the bottom third with depth; three directions (seven families) raise it to 38 %, and with the fill 42 %, at about 5.5 times the sweep time. Tag depths improve (median error 1.9 % to 1.5 %). Consecutive-keyframe agreement within 5 % drops from 40 % to 36 % with the families. `dense_map_replay` gains `--sweep-dirs`, `--sweep-combine`, `--fill-planes`, `--halvings` and `--depth-dir`. Measurements in [docs/depth.md](docs/depth.md).

- **Bench: `dense_map_replay`, dense reconstruction of a recorded video from its camera poses.** It takes the poses and camera of a `live_map_replay` or `tag_map_replay` run and the video, halves the frames, and for every 6th posed frame computes depth with `eidos-depth`'s `PlaneSweep` against up to four posed frames 10 to 80 cm away (two before, two after; `--causal` for four before), then fuses it into an `eidos-reconstruction` TSDF with the frame's grey. Observations near depth edges keep full weight (`--silhouette-weight`), since multi-view depth is noisy at almost every pixel. Fusion runs in submaps of 20 keyframes (`--submap-keyframes`): a finished submap's surface and mesh are kept and a fresh volume starts, since one volume over the whole video lets views far apart in time overturn each other's surfaces until little is left (on the test video 15.5k surface voxels and 37.6k triangles in one volume, 86k and 154k in submaps, in a quarter of the memory). Nothing fused is final: the weight cap is 16 (`--max-weight`), so later views can overturn a surface, and free-space carving every 3rd keyframe is available (`--carving`, `--carve-every`), off by default since in submaps it revises no more than the weight cap does and costs 45 % of the fusion time; the surface's record keeps when each voxel appeared and when later views revised it away, and on the test video about two thirds of the surface voxels ever made are revised away again; surfaces are kept where at least three keyframes saw them (`--min-weight`). Every few keyframes it samples the surface and records each new surface voxel with the frame it appeared at, and at the end writes the mesh as binary PLY and the surface, mesh, quarter-size depth previews and timings as JSON. `--start`/`--end` split a long video into segments that run in parallel. On the 2042-frame test video with the offline poses (census radius 3, SGM P2 240, 96 planes to 12 m, margin 0.25): 287 keyframes, about 42,600 surface points and a 38,700-triangle mesh at 4 cm voxels; the sweep takes about 4.5 s and the integration 0.3 s per keyframe on one x86 core before any speed work.

- **Estimation: similarity pose graphs for loop correction (`Sim3PoseGraph`, `correct_loops`, `Sim3Transform`).** A monocular map's keyframes drift in scale as well as pose, so a loop closure now corrects a similarity. `eidos-calibration` gains `Sim3Transform` (rotation, translation and positive scale) next to `Se3Transform`, with `sim3_compose`, `sim3_inverse`, `sim3_act`, the closed-form `sim3_exp` and `sim3_log` on the tangent `[rho, phi, sigma]`, `sim3_adjoint` and `sim3_retract`. `eidos-estimation` gains `Sim3PoseGraph`: nodes with a similarity each (fixed whole, or scale only), relative `Sim3Constraint`s and `Sim3Prior`s with 7x7 information, robust losses, and a Levenberg-Marquardt solver on the block-sparse normal equations (7x7 blocks, minimum-degree ordering, analysis reused, warm solves allocate nothing). `correct_loops` is the common use: keyframe SE(3) poses, the chain's measured similarities, a chain noise model and loop closures in; corrected SE(3) poses and per-keyframe scales out, with `LoopCorrection::moved_point` for points tied to a keyframe. Jacobians are closed form and checked against central differences. On a synthetic 120-keyframe loop with 20 % scale drift and three loops it returns to the truth (translation to 1e-4 m, scale to 1e-3); a Cauchy loss rejects a false loop 3 m and 30 degrees off, where an L2 loss is pulled 16 m off; with rigid loops and rigid chains it matches `PoseGraph` to 1e-5 m on noisy data. `sim3_timing` (`crates/estimation/examples/`) solves 500 keyframes with three loops in about 11 ms warm on a host loaded by other jobs, and 2000 keyframes in about 61 ms. The model and its limits are in [docs/pose.md](docs/pose.md).

- **Bench: `dense_map_replay`, dense reconstruction of a recorded video from its camera poses.** It takes the poses and camera of a `live_map_replay` or `tag_map_replay` run and the video, halves the frames, and for every 6th posed frame computes depth with `eidos-depth`'s `PlaneSweep` against up to four posed frames 10 to 80 cm away (two before, two after; `--causal` for four before), then fuses it into an `eidos-reconstruction` TSDF with the frame's grey. Observations near depth edges keep full weight and free-space carving is off by default (`--silhouette-weight`, `--no-carving`), since multi-view depth is noisy at almost every pixel; surfaces are kept where at least three keyframes saw them (`--min-weight`). Every few keyframes it samples the surface and records each new surface voxel with the frame it appeared at, and at the end writes the mesh as binary PLY and the surface, mesh, quarter-size depth previews and timings as JSON. `--start`/`--end` split a long video into segments that run in parallel. On the 2042-frame test video with the offline poses (census radius 3, SGM P2 240, 96 planes to 12 m, margin 0.25): 287 keyframes, about 42,600 surface points and a 38,700-triangle mesh at 4 cm voxels; the sweep takes about 4.5 s and the integration 0.3 s per keyframe on one x86 core before any speed work.

- **Motion: sparse Lucas-Kanade, second pass.** A window that reaches past its pyramid level gathers its taps once (pixels reflected at the border, derivatives zero outside) instead of reading each pixel with reflect-101, and the window kernels take whole windows. The NEON dot products accumulate in 32-bit lanes flushed to 64 bits every 32 chunks, which is exact at the Scharr bound. The taps of each point are prefetched on every level (`prfm` on AArch64) while the previous point is tracked. `SparseLucasKanade::track_chained_into` takes a caller-named `FrameGeneration` and reuses the pyramid the previous call packed for its current frame; the reuse is refused on any other generation, size or level count. `SparseLucasKanade::stage_stats` reports the build, window prep, iteration and error work, with nanoseconds under the new `stage-timing` feature. Results are bit-identical to the previous pass on the frame pair of `lk_track_bench`. Its `--window` is the OpenCV window size, not the radius. Host x86 timings are not a measure of the NEON changes, which the board must show.
- **Motion: sparse Lucas-Kanade builds and samples its windows as integers, with NEON kernels.** `SparseLucasKanade` packs its own pyramid planes (the 2x2 reduction the filter's pyramid uses, bit-identical), runs the Scharr pass on interior rows without a per-pixel reflect-101, and samples windows with 14-bit bilinear weights and integer patch values, as OpenCV's `LKTrackerInvoker` does. The window kernels run in NEON under the `neon` feature on AArch64 and match the scalar kernels exactly (checked under qemu). On the 500-corner frame pair of the new `lk_track_bench` (1280x800, 21x21 window, 4 levels, 15 iterations) the host x86 median per call went from 30.7 ms to 14.5 ms with the scalar kernels; tracked points moved by at most 0.003 px. The NEON speedup on the CM5 is not measured yet. The crate's tests pass on x86 and under qemu with NEON.

- **Bench: `live_map_replay`, a live (causal) tag and feature mapper.** It replays a recorded single-camera video one frame at a time, using only that frame and the ones before it. The camera is calibrated once from the tags of the opening frames (fisheye by default) and then fixed. Each frame, it detects the tags, tracks corner features from the previous frame (`SparseLucasKanade`, topped up with `GoodFeatures`), starts from the tags' pose (`RigPoseSolver`) or the motion so far, and refines on every mapped tag corner and tracked 3D point (`refine_pose_lm`). The refinement goes in stages, from a wide outlier gate to a tight one. A new tag is placed from six posed sightings at once, by solving it as a rig whose cameras are the sightings. A tracked feature becomes a 3D point once two posed frames see it from 3 degrees apart. The last 8 keyframes are bundle-adjusted every 5th frame on `eidos-estimation`; afterwards a point that lands behind a camera of the window or more than 8 px off one of its sightings there is dropped. Only the well-fixed points are written out: at least 5 degrees of parallax, within 6 m, and within 2 px after each window adjustment; tracking uses them all. The whole tag map is re-optimized with every tag a rigid square (`calibrate_rig`) whenever a tag is placed, and every 150 frames; a tag that would move more than 15 cm keeps its pose until more sightings agree. It tracks with 11x11 Lucas-Kanade windows over 4 levels and keeps about 250 tracks alive (`--lk-window`, `--lk-levels`, `--tracks`, `--corners`), reusing the previous frame's pyramid (`track_chained_into`); on the test video that poses as many frames as 21x21 windows and 350 tracks, as close to the offline path, with the tracking in less than half the time. When the camera has no pose, the constant-velocity prediction carries it for up to 10 frames; past that, a lost camera matches the frame's corners (BRIEF) against a descriptor kept for every map point and solves its pose with `solve_pnp_ransac`, and the inliers become tracks again. A single tag seen nearly head-on fits two poses about equally, so both are starting guesses next to the tags' pose, the last pose and the prediction; among the fits within 4 px, the one keeping the most points wins, then the error plus 5 px per metre from the prediction. A pose more than 30 cm from the prediction on weak evidence (at most one tag, under 15 points) is held back until two more frames confirm it. On the test video that leaves 2 jumps over 25 cm (9 before, up to 1.6 m). Tags seen again after more than 60 frames without them close a loop before the frame is solved: the keyframes since the last tag view form a similarity pose graph (`Sim3PoseGraph`, scale free), each step held by its measured motion (looser over longer gaps, and where the pose snapped, the motion the camera was making instead), the frame's predicted pose tied to the tags' pose (the unambiguous one, or the candidate of an ambiguous single tag nearest the prediction), and the poses, points and tags made on the way move with their keyframes; the JSON gains `refined` (every pose after the corrections) and `loop_closures`. With tags ignored from frame 400 to 1100 (`--tags-off A-B`), the refined path is 0.54 m from the offline one at the median of that stretch (0.75 m live) and 0.69 m at worst (1.04 m); with all tags it is unchanged. `--tags-until N` stops using tags after frame `N`, to test tracking on features alone: with tags only in the first 300 frames, 869 of the remaining 1741 frames are posed (250 before) with the path 18 cm from the offline one at the median (0.69 m before the motion tiebreak), and up to about half a metre in the 90th percentile, since nothing yet corrects drift. It times every stage of every frame (frame and pyramid, tag detection, tracking, pose, map update, window adjustment, map optimization, new corners) and writes them with the platform to the JSON. On the recorded 2042-frame 1280x800 36h11 test video it poses 1981 frames (104 from features alone, where no mapped tag is in view) and maps all 12 tags, tracking with about 11,300 points and writing about 4,400, at about 32 ms per frame on one x86 core (31 ms of it Lucas-Kanade tracking) plus 3.5 s of map optimization in all. Against the offline `tag_map_replay` result, its nearer tags agree within 4 cm and its path within 6 cm at the median.

- **Reconstruction: block-cached surface extraction, incremental re-meshing.** `MeshExtractor` and the new `CloudExtractor` keep each block's mesh or points between calls and rebuild only the blocks integration changed since (and the blocks around them), so a live viewer's surface after a few views re-meshes a fraction of the volume; the output equals a fresh extraction exactly. A vertex belongs to the block holding its edge's lower voxel, so vertex numbering differs from the previous single-pass output (positions and triangles are the same, and the cloud keeps its order). Blocks read a copied 11x11x11 neighbourhood with per-row bitmasks instead of a hash lookup per edge and per corner, and `TsdfVolume` keeps a neighbour table per block and an identity per volume (its public API is unchanged). `extract_surface_points` allocates nothing once its cloud has the capacity. On a 3,465-block noisy-room volume at 4 cm (`surface_timing`, minimum of 15 runs, same machine): surface points about 3x faster, marching cubes 2-2.3x from scratch and 3-4x after a frame. Tests: the kernels against the previous revision on random volumes (mesh exact up to vertex order, cloud in order), incremental against full after integration, clears and a changed minimum weight, and the steady-state allocation test. Also fixes `floor_i32` overflowing in debug builds when a projection lands far outside the image (a grazing plane), which integration hit.

- **Bench: `live_map_replay`, a live (causal) tag and feature mapper.** It replays a recorded single-camera video one frame at a time, using only that frame and the ones before it. The camera is calibrated once from the tags of the opening frames (fisheye by default) and then fixed. Each frame, it detects the tags, tracks corner features from the previous frame (`SparseLucasKanade`, topped up with `GoodFeatures`), starts from the tags' pose (`RigPoseSolver`) or the motion so far, and refines on every mapped tag corner and tracked 3D point (`refine_pose_lm`). The refinement goes in stages, from a wide outlier gate to a tight one. A new tag is placed from six posed sightings at once, by solving it as a rig whose cameras are the sightings. A tracked feature becomes a 3D point once two posed frames see it from 3 degrees apart. The last 8 keyframes are bundle-adjusted every 5th frame on `eidos-estimation`; afterwards a point that lands behind a camera of the window or more than 8 px off one of its sightings there is dropped. Only the well-fixed points are written out: at least 5 degrees of parallax, within 6 m, and within 2 px after each window adjustment; tracking uses them all. The whole tag map is re-optimized with every tag a rigid square (`calibrate_rig`) whenever a tag is placed, and every 150 frames; a tag that would move more than 15 cm keeps its pose until more sightings agree. It times every stage of every frame (frame and pyramid, tag detection, tracking, pose, map update, window adjustment, map optimization, new corners) and writes them with the platform to the JSON. On the recorded 2042-frame 1280x800 36h11 test video it poses 1981 frames (104 from features alone, where no mapped tag is in view) and maps all 12 tags, tracking with about 11,300 points and writing about 4,400, at about 32 ms per frame on one x86 core (31 ms of it Lucas-Kanade tracking) plus 3.5 s of map optimization in all. Against the offline `tag_map_replay` result, its nearer tags agree within 4 cm and its path within 6 cm at the median.

- **Bench: `live_map_replay`, a live (causal) tag and feature mapper.** It replays a recorded single-camera video one frame at a time, using only that frame and the ones before it. The camera is calibrated once from the tags of the opening frames (fisheye by default) and then fixed. Each frame, it detects the tags, tracks corner features from the previous frame (`SparseLucasKanade`, topped up with `GoodFeatures`), starts from the tags' pose (`RigPoseSolver`) or the motion so far, and refines on every mapped tag corner and tracked 3D point (`refine_pose_lm`). The refinement goes in stages, from a wide outlier gate to a tight one. A new tag is placed from six posed sightings at once, by solving it as a rig whose cameras are the sightings. A tracked feature becomes a 3D point once two posed frames see it from 3 degrees apart. The last 8 keyframes are bundle-adjusted every 5th frame on `eidos-estimation`; afterwards a point that lands behind a camera of the window or more than 8 px off one of its sightings there is dropped. Only the well-fixed points are written out: at least 5 degrees of parallax, within 6 m, and within 2 px after each window adjustment; tracking uses them all. The whole tag map is re-optimized with every tag a rigid square (`calibrate_rig`) whenever a tag is placed, and every 150 frames; a tag that would move more than 15 cm keeps its pose until more sightings agree. It tracks with 11x11 Lucas-Kanade windows over 4 levels and keeps about 250 tracks alive (`--lk-window`, `--lk-levels`, `--tracks`, `--corners`), reusing the previous frame's pyramid (`track_chained_into`); on the test video that poses as many frames as 21x21 windows and 350 tracks, as close to the offline path, with the tracking in less than half the time. It times every stage of every frame (frame and pyramid, tag detection, tracking, pose, map update, window adjustment, map optimization, new corners) and writes them with the platform to the JSON. On the recorded 2042-frame 1280x800 36h11 test video it poses 1981 frames (104 from features alone, where no mapped tag is in view) and maps all 12 tags, tracking with about 11,300 points and writing about 4,400, at about 32 ms per frame on one x86 core (31 ms of it Lucas-Kanade tracking) plus 3.5 s of map optimization in all. Against the offline `tag_map_replay` result, its nearer tags agree within 4 cm and its path within 6 cm at the median.
- **Calibration: `refine_pose_lm` makes one pass fewer per call.** The cost pass at each candidate pose also sums the squared pixel errors, so the reported rms is its root and the separate rms passes at the start and end are gone (about 3 of the 13 lens-model passes a typical call makes). Results are bit-identical: `live_map_replay` on the 2042-frame video gives the same trajectory, tags and points. Its pose stage fell from 0.46-0.50 ms to 0.43-0.46 ms per frame on one x86 core (a shared host, so the spread is noisy). A fused candidate-and-normal-equations pass was tried and dropped: its projection rounds differently, and the rounding changes which frames pass the gates.

- **Bench: `tag_map_replay`, tag mapping and camera tracking from one video.** Given only a recorded single-camera video and the tag size, it detects the tags in every frame, calibrates the camera from the tags themselves (pinhole or fisheye), grows a tag map frame by frame, bundle-adjusts it with every tag a rigid square of the known size (`calibrate_rig` with static targets, refining the intrinsics), solves every frame's camera pose against the map, smooths the whole trajectory as one problem on `eidos-estimation` (each frame's tag corners plus a loose relative-pose constraint between consecutive frames), and builds a sparse point cloud from ORB matches chained across keyframes into tracks: a track becomes a point once three keyframes see it, its widest pair of views 3 degrees apart, in front of every view within 8 m and within 2 px of each. It writes the map, both trajectories, the cloud and optional 1/8-size PNG frames as JSON for a viewer. On the recorded 2042-frame 1280x800 36h11 test video with a fisheye lens: 10 tags, a calibration error of 0.11 px, a bundle-adjustment error of 0.30 px, camera poses on 1592 frames at 0.24 px, frame-to-frame jitter halved by the smoothing (9.8 mm at the median, from 21 mm), and about 8,000 points, 2 of them beyond 8 m.

- **Depth: multi-view plane-sweep stereo, semi-global matching, depth consistency, and rectified SGBM and BM (`eidos-depth`, `eidos::depth`).** A new `no_std` + `alloc` crate, the first step of dense reconstruction ([docs/depth.md](docs/depth.md)).
  - **Plane sweep.** `PlaneSweep` gives one image's depth from 1 to 16 neighbouring images of the same camera with known poses (`SweepView`: a `GreyImage` and its `reference_from_camera`). Fronto-parallel planes evenly spaced in inverse depth; each neighbour is warped through each plane with the calibration's lens model (`unproject_pixel`, `project_camera_point_checked`), so fisheye frames need no rectification, exactly on a grid of every 4th pixel and 4th plane and interpolated in between; census costs (5x5 or 7x7) summed over a small box; the mean of the best neighbours' costs (occlusion); semi-global aggregation over 4 or 8 paths; the winning plane refined by a parabola on the raw costs. `DepthMap` holds per-pixel depth, a confidence (the cost margin) and the number of neighbours that see the point. On ray-traced scenes (planes and a box, four neighbours 10-15 cm away) more than 98 % of depths fall within 3 % for a 320x240 pinhole camera and more than 95 % for the recorded fisheye camera at 640x400.
  - **Consistency.** `ConsistencyFilter` keeps the depths that other views' depth maps agree with (forward-backward reprojection within a pixel tolerance and a relative depth tolerance), the multi-view counterpart of the left-right check.
  - **Rectified stereo.** `StereoSgbm` (`MODE_SGBM` and `MODE_HH`) and `StereoBm` (x-Sobel and normalized-response pre-filters) follow OpenCV 4.13's `StereoSGBM` and `StereoBM` with OpenCV's parameter names, defaults and `CV_16S` output; against `cv2` on synthetic and recorded pairs at 640x400 and 1280x800, 35 of 36 parameter-set runs are bit-identical and the last differs in 4 of 256,000 pixels. `RectifiedStereo` rectifies a calibrated pair with the Bouguet rectification of `eidos-calibration` and `disparity_to_depth_map` reprojects disparities through `Q`. The SGM kernel is shared with the plane sweep and tested against the paper's recurrence.
  - **Bench.** `depth_replay` runs the sweep on keyframes of the recorded 1280x800 fisheye video with the poses from `tag_map_replay`, checks each keyframe against two neighbours' maps and writes 16-bit PGM depth and confidence: at half resolution, 96 planes and 4 neighbours, 89-95 % of pixels get a depth, 30 % on average pass the consistency check, about 1.9 s per keyframe on one desktop core. `depth_stereo` runs the rectified matchers on raw frames for the OpenCV comparison. The kernels are scalar (SGBM about 3x and BM about 4x OpenCV's AVX2 build); vector backends come next.

- **Reconstruction: TSDF fusion with voxel hashing, marching cubes, raycasting and mesh export (`eidos-reconstruction`, `eidos::reconstruction`).** A new `no_std` + `alloc` crate for the fusion and surface step of dense reconstruction, native throughout (KinectFusion, voxblox and Open3D as references only) and with no new dependencies; [docs/reconstruction.md](docs/reconstruction.md) has the conventions, the method, measurements and the web layout.
  - **Volume.** `TsdfVolume` is caller-owned: sparse blocks of 8x8x8 voxels behind an open-addressing hash table, with a configurable voxel size, truncation distance, weight cap, optional grey and block limit (`TsdfConfig`). Voxels hold the signed distance over the truncation, a weight and optionally a grey average and its weight.
  - **Integration.** `TsdfIntegrator::integrate` fuses a `DepthImage` (`z` depth in metres, optional per-pixel weight and grey) from a pinhole or fisheye `CameraCalibration` at `reference_from_camera`: blocks are allocated over each ray's truncation band, then every voxel of the listed blocks is projected with `project_camera_point_checked`, its depth interpolated bilinearly where the four pixels agree, and its distance along the ray folded into a weighted running average with the weight capped. Weights drop off behind the surface; free-space carving (`+1` at full weight) clears surfaces that moved away; observations beside silhouettes and convex corners, where a voxel's ray says little about the voxel, get a reduced `silhouette_weight` (0.2), which keeps convex shapes from eroding against a background and stray surface from forming beyond edges while still closing meshes there.
  - **Surfaces.** `MeshExtractor` runs marching cubes over the allocated blocks into a `TriangleMesh` with shared vertices (keyed by voxel edge), gradient normals, per-vertex grey and outward winding. Its case table is derived at compile time from one face rule (inside corners joined on each face, diagonal ones kept apart), so closed surfaces give closed meshes; `extract_surface_points` gives the surface voxels as a `PointCloud`. `Raycaster::render` renders depth, normal and grey images from any pose, walking the block grid.
  - **Export.** PLY in ASCII and binary little endian for meshes and clouds (`write_mesh_ply`, `write_cloud_ply`), and a compact little-endian layout for web viewers (`write_mesh_web`, `write_cloud_web`: `u16` positions over the bounding box, `i8` normals, grey bytes, `u32` indices, 4-byte-aligned sections). The writers append to a caller's byte vector.
  - **Tests.** Exact synthetic depth of planes, spheres, boxes and a furnished room from known poses through both lens models: vertex distance to the true surface (sphere mean 0.04-0.05 voxel, box faces 0.02-0.05 voxel at the median, edges within 0.45 voxel), completeness, closed and consistently wound meshes with Euler characteristic 2, normals, grey, raycast depth against the truth from a new pose (median under 0.01 voxel), carving of a wall that moved (and its survival without carving), the weight cap, zero-weight pixels, the block limit, PLY and web round trips, unit tests of the case table on every case and on random grids, and `tests/steady_state_allocations.rs` (warm integration, rendering and extraction allocate nothing).
  - **Speed.** `cargo run --release -p eidos-reconstruction --example integrate_timing` integrates 1280x800 depth at 3 cm voxels: 45 ms per frame for a pinhole camera and 119 ms for a fisheye (2.6 times the blocks in view) on one Ryzen 9 5900X core; marching cubes 18 / 42 ms, a 1280x800 raycast 0.74 / 0.62 s. Kernels are scalar in every build.

- **Bench: `tag_map_replay`, tag mapping and camera tracking from one video.** Given only a recorded single-camera video and the tag size, it detects the tags in every frame, calibrates the camera from the tags themselves (pinhole or fisheye), grows a tag map frame by frame, bundle-adjusts it with every tag a rigid square of the known size (`calibrate_rig` with static targets, refining the intrinsics), solves every frame's camera pose against the map, smooths the whole trajectory as one problem on `eidos-estimation` (each frame's tag corners plus a loose relative-pose constraint between consecutive frames), and triangulates ORB matches between nearby keyframes into a sparse point cloud. It writes the map, both trajectories, the cloud and optional 1/8-size PNG frames as JSON for a viewer. On the recorded 2042-frame 1280x800 36h11 test video with a fisheye lens: 10 tags, a calibration error of 0.11 px, a bundle-adjustment error of 0.30 px, camera poses on 1592 frames at 0.24 px, frame-to-frame jitter halved by the smoothing (9.8 mm at the median, from 21 mm), and about 81,000 points.

- **Features: FAST, Shi-Tomasi/Harris and sub-pixel corners, ORB and BRIEF descriptors, brute-force matching (`eidos-features`, `eidos::features`).** A new `no_std` + `alloc` crate, native throughout, with OpenCV 4.13 as the reference its tests check against (values generated by a script outside the repository on a deterministic synthetic scene the tests rebuild bit for bit).
  - **FAST.** `FastDetector` is `cv::FAST`/`FastFeatureDetector`: 9/16, 7/12 and 5/8 circles, OpenCV's threshold table and quick test (kept for 7/12 and 5/8, where it is stricter than the plain arc rule), `cornerScore`, 3x3 non-maximum suppression and OpenCV's keypoints (size 7, angle -1, the score as response). Counts and digests of all 48 reference configurations (two scenes, four thresholds, suppression on and off, three circles) are identical; corners of a quarter-turned scene are exactly the turned corners.
  - **Corners.** `GoodFeatures` is `goodFeaturesToTrack` (`GFTTDetector`): quality level, minimum distance (OpenCV's cell grid), block size, maximum count, minimum eigenvalue or Harris; `corner_min_eigen_val` and `corner_harris` give the maps. The maps follow OpenCV's generic operation order in plain `f32` (Sobel at OpenCV's scale, `f64` box sums, no fused multiply-add); OpenCV fuses multiply-adds on AVX2 and NEON hosts, and on this AVX2 host the maps agree within a few millionths of their scale. The five reference configurations return OpenCV's corners in OpenCV's order. `CornerSubPix` is `cornerSubPix` (window, dead zone, iteration and epsilon criteria, OpenCV's `getRectSubPix` weights) and lands within 0.002 px of OpenCV.
  - **ORB.** `Orb` is `cv::ORB` with its defaults (500 features, scale 1.2, 8 levels, edge 31, Harris score, patch 31, FAST 20): the pyramid with OpenCV's bit-exact `INTER_LINEAR_EXACT` resize and reflect-101 padding, FAST per level, the per-level feature budget, Harris ranking over a 7x7 block (as OpenCV ranks), ties at the cut kept, intensity-centroid angles with OpenCV's `fastAtan2`, and rotated BRIEF over the 7x7 sigma 2 Gaussian with OpenCV's learned 256-test pattern (read back from OpenCV by probing `ORB::compute`); `compute` describes given keypoints, other patch sizes use OpenCV's seeded random pattern, and `OrbScore::Fast` is `FAST_SCORE`. Against OpenCV on scenes up to 1280x800 and 2000 features, every keypoint has OpenCV's position, octave, size, response and angle, and 3,438 of 3,439 descriptors are bit-identical (one bit differs in the last, where OpenCV's fused-multiply-add Gaussian rounds a pixel the other way); the tests hold the four reference configurations to the same keypoints and at least 97 % identical descriptors. Documented differences: keypoints come out level by level, strongest first (OpenCV's order within a level is whatever `nth_element` leaves); only `WTA_K = 2`, first level 0, no mask. `Brief` is the same tests upright on the full-size smoothed image (OpenCV's contrib BRIEF pattern is not reproduced).
  - **Matching.** `BruteForceMatcher` is `BFMatcher` with `NORM_HAMMING` over descriptors packed in 64-bit words (`BinaryDescriptors`, OpenCV's byte layout on the way in and out) and `NORM_L2` over `FloatDescriptors`: `match`, mutual-nearest `crossCheck`, and `knnMatch` with OpenCV's tie order; `ratio_test` is Lowe's test. Hamming results equal OpenCV's, ties included; L2 distances agree within 4 ulps (a fixed 8-lane summation order).
  - **Backends.** `simd`, `x86` and `neon` kernels for the FAST row test (AVX2 and SSE2 on x86), the corner response rows (derivatives, column sums and the response formula), the pyramid Gaussian and the distances (SWAR popcount, x86 POPCNT, NEON `vcnt`); each computes exactly what the scalar code does, and tests compare every route with scalar on the reference data and on widths and heights around the lane counts (the NEON route under qemu). The default build has no intrinsics. Sub-pixel refinement and the descriptor sampling are scalar.
  - **Scratch.** Every operation keeps its buffers and writes caller-owned outputs; `tests/steady_state_allocations.rs` checks that warm calls allocate nothing.
  - **Catalog.** `features.fast`, `features.good_features`, `features.corner_subpix`, `features.orb`, `features.brief` and `features.match` (with a cross-check flag and an optional ratio), with the `keypoints`, `descriptors` and `matches` port kinds; they are Daedalus nodes like the other catalog ops. `docs/backend-coverage.csv` lists the six ops (rayon missing: they run serially; sub-pixel refinement inapplicable). `features_bench` (bench crate) times them on one frame.
  - **Speed.** On a Ryzen 9 5900X (one core, release, 1280x800 synthetic scene, best of 3 x 100 calls on a busy host), scalar / `simd` / `x86` against OpenCV 4.13 (one thread, same scene, same corners and keypoints): FAST 9/16 at threshold 20 4.76 / 2.51 / 1.33 ms (OpenCV 0.91); Shi-Tomasi, 1000 corners, 10.0 / 8.0 / 8.8 ms (7.2); sub-pixel refinement of those corners 6.0 ms on every build (5.7); ORB with 500 features 24.9 / 18.4 / 11.2 ms (7.5), 2000 features 28.8 / 23.5 / 15.5 ms (9.0); Hamming matching of 500 x 500 descriptors 0.76 / 0.69 / 0.47 ms (1.75), cross-checked 0.96 ms on `x86` (3.49).

- **Speed: camera, stereo and rig calibration, the estimation solver, and the feature operations, outputs unchanged.** Measured on `tag_map_replay` (a 2042-frame 1280x800 walkthrough: camera calibration from 300 tag views, `calibrate_rig` bundle adjustment of 717 keyframes, a 1592-pose smoother, ORB on 268 keyframes with 2-NN matching), which gains per-stage wall and CPU times and a `--cache-out` / `--cache-in` replay of everything after detection (with `--skip-solvers` for builds whose solvers are too slow to run), and on `features_bench` (now with 2-NN matching of 1500 descriptors). CM5 figures are one Cortex-A76 core.
  - **Calibration.** `calibrate_camera` and `stereo_calibrate` evaluate a pose parameter's forward difference on its own view's residuals and solve each damped step by eliminating the 6x6 view-pose blocks onto the shared parameters (the Jacobian and normal equations are the dense ones entry for entry); `calibrate_rig` eliminates the frame and moving-target poses block by block onto the cameras, static targets and intrinsics, covariances included. The dense solves stay as test-only references: tests run every scenario both ways and require the same steps and the same result to rounding (1e-7 relative for the rig and stereo; for the camera, within the dense solve's own spread under a reordering of the points, since its forward-difference Jacobian pins the lens coefficients only to about 1e-6), plus a direct step-equality test. Replay, x86 host: calibration 743 s -> 0.06 s, bundle adjustment 794 s -> 0.21 s (the dense runs on a heavily loaded host); CM5: 0.13 s and 0.52 s (the dense solves were not run there).
  - **Estimation.** The Schur complement finds its target blocks through a pose-pair slot table (up to 1024 blocks) and runs its 6x6 updates along transposed rows; whitening is specialised by residual size. Results are bit-identical (every `solve_timing` case's final cost and iteration count, and a slot-table test). `solve_timing` per step, x86 / CM5: BA 100 x 5000 291 -> 184 ms / 528 -> 494 ms, BA 30 x 1000 31 -> 20 ms / 55 -> 54 ms.
  - **Features.** Scalar: FAST tests eight pixels per 64-bit word (a SWAR quick test, then the exact 9-arc test in 16-bit lanes); the Harris block, the descriptor bits and the corner-response rows are restructured to vectorize; `good_features` finds peaks from row maxima and sorts packed keys; 2-NN Hamming matching keeps its two nearest in registers and counts ORB descriptors with `count_ones` where the target has a popcount (SWAR elsewhere). NEON: FAST with constant offsets, an unrolled two-sided arc loop and in-kernel scores; the pyramid's Gaussian, vertical and table-lookup horizontal resize passes; Harris sums, centroid moments and rotated descriptor offsets; 4-row Hamming; row-wide corner-response kernels. AVX2: corner-response kernels. Every output is bit-identical: an end-to-end dump of every feature op on 12 video frames matches the previous build byte for byte on the scalar, x86 and NEON (qemu) builds, and new tests compare the SWAR FAST and the popcounts with plain references. CM5, 1280x800 video frame, before -> after, scalar / `neon,simd`: FAST 6.2 -> 4.2 / 2.3 -> 1.8 ms; ORB 500 49.2 -> 26.5 / 34.4 -> 12.8 ms; ORB 2000 55.6 -> 32.9 / 40.8 -> 17.1 ms; BRIEF 8.7 -> 4.6 / 8.1 -> 3.5 ms; Shi-Tomasi 1000 corners 23.7 -> 14.8 / 23.4 -> 13.8 ms; Harris 20.9 -> 13.5 / 19.6 -> 12.6 ms; 2-NN 500 x 500 2.0 -> 1.3 / 1.9 -> 0.86 ms; sub-pixel refinement unchanged (19.6 ms). x86 host (`simd,x86` against OpenCV 4.13, one thread, same frame): FAST 0.44 ms (0.55), ORB 500 3.8 ms (6.4), ORB 2000 5.2 ms (7.7), Shi-Tomasi 4.5 ms (13.1), 2-NN 1500 x 1500 4.2 ms (15.3); sub-pixel refinement 8.1 ms (6.3).
  - **Replay stages, CM5.** ORB 14.8 -> 9.1 s scalar, 10.8 -> 4.8 s `neon,simd`; matching 8.3 -> 5.6 s / 8.2 -> 3.7 s; smoother, per-frame poses and the first map unchanged (0.37, 0.11, 0.11 s).

- **Calibration: camera pose from general 3D-2D correspondences (P3P, EPnP, SQPnP and RANSAC).** For visual odometry and relocalization, `eidos-calibration` gains OpenCV's `solvePnP` solvers on undistorted normalized points, so one solver serves pinhole and fisheye cameras: `p3p` (Lambda Twist, every pose of three points, up to four, all in front), `epnp` (four or more points; three control points for planar sets; the null space weights fitted to convergence by Levenberg-Marquardt where OpenCV takes five Gauss-Newton steps) and `sqpnp` (three or more points, the global minimum of the object-space error; SQP steps solved in the rotation's tangent space). `PnpSolver::solve` / `solve_pnp` unproject pixels through the lens model, run a `PnpMethod` (`P3p`, `Epnp`, `Sqpnp`; P3P picks among its poses with the remaining points) and refine with `refine_pose_lm`. `solve_pnp_ransac` / `PnpSolver::solve_ransac_into` is `solvePnPRansac` (`PnpRansacConfig`: pixel threshold, confidence, iteration cap and seed, OpenCV's defaults; `PnpRansacSample::P3p` or `Epnp { points }`): minimal samples on the stereo RANSAC's seedable generator, an adaptive count, then `refine_pose_lm` on the inliers, recounted until they settle; `PnpRansacResult` gives the pose, the sorted inlier indices, the iterations and the inlier RMS. The solvers allocate nothing and `PnpSolver` reuses its buffers. Synthetic tests on both lenses cover noise, 20 to 50 % outliers, planar and near-planar sets and distant small clouds, and agreement with OpenCV 4.13 on the same correspondences: P3P to 1e-9, noise-free EPnP and SQPnP to 1e-7, noisy SQPnP at or below OpenCV's error (whose SQP stops short), RANSAC with OpenCV's inliers and a lower pixel error. AP3P is not included (it solves the same three points as P3P), and the solvers are not in the catalog. Timing on one x86 core: P3P about 1.5 us, EPnP 26 to 154 us and SQPnP 26 to 69 us for 10 to 1,000 points, RANSAC on 100 points with 30 % outliers 86 to 141 us ([docs/pose.md](docs/pose.md)).

- **Features: FAST and ORB under OpenCV's time on x86.** Outputs are unchanged bit for bit on every route (the OpenCV reference tests pass as before); on the `x86` build (one core, 1280x800 synthetic scene, best of 5 x 100 calls on a busy host) FAST 9/16 at threshold 20 goes from 1.36 to 0.81 ms (OpenCV 4.13: 0.91), ORB with 500 features from 11.2 to 6.4 ms (7.4; detection only 8.0 to 4.6 ms, OpenCV 5.5), with 2000 features from 15.5 to 8.2 ms (9.0), and BRIEF on the FAST corners from 4.7 to 1.4 ms.
  - **FAST.** The AVX2 row test reads the circle through the seven row pointers (bounds checked once per row) with every offset a constant: the arc loop is unrolled (it took an offset-table lookup, a bounds check and a pointer reload per step), runs 24 steps (a run of 9 on the 16-point circle shows within them), skips a side no lane passes the quick test on, and counts both sides in one loop. The kernel scores its 9/16 corners itself, one corner at a time with the darker and brighter differences in the two 128-bit lanes and byte rotations walking the circle; non-maximum suppression compares without short-circuiting.
  - **ORB and BRIEF.** The descriptors' 7x7 Gaussian smooths only the pixels the tests can read (every route): the 8-column runs within the pattern's reach of each keypoint (the rotated points' distance, rounded up, plus one), each output pixel computed exactly as before. The pyramid's resize passes run on AVX2 (the vertical pass in 16-bit lanes, the horizontal one gathering each word pair and multiplying it by its weights with `madd`), the pyramid no longer clears its whole buffer per frame, and the reflected padding copies through a column table. On AVX2 the Gaussian's row pass widens the bytes once per chunk, the 256 tests run eight at a time (points rotated in `f32` lanes with separate multiplies and adds, pixels gathered), and the Harris sums and the intensity-centroid moments are vector integer sums. New tests check the pyramid resize and ORB and BRIEF against the scalar route on every route, and that a reused ORB or BRIEF (whose smoothed buffer holds the previous frame outside the keypoints) gives a fresh one's results.

- **Filters: colour output, Canny, and stroked and anti-aliased drawing.** Three OpenCV-compatible additions to `eidos-filter` and `eidos-draw`.
  - **Colour filters.** `BoxBlur`, `GaussianBlur`, `MedianBlur` and `BilateralFilter` take `apply_color(ColorFrameArgs { src, dst })` for packed RGB, BGR, RGBA and BGRA frames, writing the source's format. Box, Gaussian and median filter each channel through their luma routes (vector and Rayon rows included), split into retained R8 planes. The bilateral filter weighs every channel by the L1 sum of the R, G and B differences, as OpenCV's colour `bilateralFilter`. On a test frame with the replicated border, all four match OpenCV 4.13's `blur`, `GaussianBlur`, `medianBlur` and `bilateralFilter` byte for byte.
  - **Canny.** `Canny` / `CannyConfig` (`filter.canny` in the catalog and Daedalus) is OpenCV's `Canny`: 3x3 Sobel or Scharr derivatives with the replicated border, an L1 or L2 magnitude, non-maximum suppression in four directions, and hysteresis over 8-connected pixels. It writes a binary `EdgeFrame` from any luma source. The derivative and suppression rows run on the vector layer (portable SIMD, AVX2/SSE, NEON) over `i16` lanes in register order. Its output matches OpenCV 4.13 exactly for Sobel and Scharr with L1 and L2 at two frame sizes. The `CannyStage` / `CannyStageOwner` placeholders are removed.
  - **Strokes.** `DrawConfig` gains `stroke: Stroke { thickness, line_type }`. Lines, polylines, polygon, rectangle and circle outlines take a thickness (round-ended, as OpenCV's thick lines) and `LineType::AntiAliased` (distance coverage, blended over the pixel). `draw.primitives` gains `thickness` and `line_type` params. The default stroke draws exactly as before. `LineType` replaces `AntiAliasPolicy` and `anti_alias_policy()`.
  - **Borrowed points.** `PrimitiveDrawer::line`, `polyline` and `polygon` draw `&[PointI]` slices without building a `DrawPrimitive`, so a per-frame overlay need not allocate.

- **Calibration: camera rigs, rig extrinsic calibration, and rig pose from known tags.** A `Rig` is plain caller-owned data: `RigCamera`s with their calibration and `camera_from_rig` (serde behind the `serde` feature, `Rig::to_json_string` / `from_json_str`). `RigPoseSolver` estimates `reference_from_rig` at one timestamp from every tag every camera sees and a `KnownTagPoses` map: each tag's IPPE poses become rig hypotheses scored on every corner of every camera (one tag is a minimal sample, so the largest tags' hypotheses are all tried), the best are refined with an annealed Cauchy loss, then the winner jointly over all cameras with a Huber loss, dropping outlier tags. It returns a `RigPose` (timestamp, pose, 6x6 covariance over a body-frame perturbation, the hand-off to a caller's filter), per-tag corner residuals, the ambiguity and the cameras used, and allocates nothing once warm. `calibrate_rig` solves every camera's extrinsics, and optionally its intrinsics, from synchronised views of moving boards, static boards or a known tag map (`RigTargetView::from_calibration_view` / `from_tags`, `RigTarget`); cameras need not overlap, as static targets tie them across frames, with a hand-eye (`A X = X B`) start where views alone do not connect them. It reports RMS per camera and per view, each camera's extrinsic covariance, rig poses per frame and target poses, and drops points beyond an outlier threshold. Both solve per-corner residual blocks with analytic Jacobians. New errors `CalibrationSolveError::CameraOutOfRange` and `UnconnectedCamera`; `KnownTag`, `KnownTagPoses`, `CameraExtrinsics` and `TagCorners` derive serde under `serde`. Synthetic 2-4 camera tests check accuracy against truth and errors against the covariances; `rig_pose_timing` (eidos-benches) times a 4-camera, 8-tag frame: p50 116 us, p99 about 360 us on a Ryzen 9 5900X core ([docs/rig.md](docs/rig.md)).

- **Estimation: a native sparse least-squares solver, bundle adjustment and pose graphs (`eidos-estimation`).** A new crate (`eidos::estimation`, `no_std` + `alloc` like calibration) for estimating geometry from observations, written in Eidos with no new dependencies.
  - **Lie groups.** SO(3) and SE(3) `exp`/`log`, the adjoint, left and right Jacobians and their inverses (`so3_*`, `se3_*`; SE(3) tangents are `[rho, phi]`) live in `eidos-calibration` with the rotation and pose types, and `estimation` re-exports them. `rodrigues_to_matrix` and `matrix_to_rodrigues` are now `so3_exp` and `so3_log`, and the logarithm is accurate up to and at a half turn (it used to divide by `sin(theta)` there). Tests check round trips from 1e-12 rad to a half turn, and every Jacobian and the adjoint against finite differences.
  - **Factors and the handoff.** A `FactorGraph` holds rig poses (`reference_T_body`, updated as `T exp(d)`), landmarks, the rig's cameras (`RigCamera`: a pinhole or fisheye `CameraCalibration` with its `body_T_camera` extrinsics) and four factor types, each with an information matrix and timestamps as data: a `PixelObservation` of a landmark by one rig camera, a `RelativePoseConstraint` between two poses, a `PosePrior` and a `LandmarkPrior`. These are the generic constraints `docs/scope.md` names as the only way non-image information enters; `information_from_covariance` and the `isotropic` constructors build their uncertainties. Jacobians are analytic (reprojection through `project_camera_point_with_jacobian`) and checked against central differences for both lens models.
  - **Solver.** `Solver::solve` runs Gauss-Newton or Levenberg-Marquardt (Marquardt scaling, Nielsen's damping update) with robust losses as IRLS weights: `RobustLoss` gains `Tukey { c }` and `RobustLoss::evaluate` (rho and its derivative, Ceres' scaling), which PnP now uses too. The normal equations are block sparse; a block Cholesky factors them in a greedy minimum-degree (or natural) order with its fill-in laid out from the elimination tree, or densely for small systems. Landmarks are eliminated by Schur complement for bundle adjustment. `SolveReport` gives the termination reason, costs, sizes and fill, and `Solver::history` every step tried. The graph and the solver are the caller's: the solver keeps only scratch and the analysis of the last structure it saw, so repeated solves of a problem of the same shape allocate nothing. Gauss-Newton reports a free gauge or an unobservable variable as `LinearSolverFailed`; Levenberg-Marquardt damps through it.
  - **Pose graphs.** `PoseGraph` keeps a timestamp per pose, finds a constraint's poses by its times, seeds poses by composing constraints outward from an anchor, and holds the first pose fixed when nothing else anchors the graph.
  - **Accuracy.** On synthetic ground truth: a 60-pose 3D loop with 2 cm / 0.3 degree odometry and closures converges with every method and solver to the optimum reached from the truth (within 1 um), with chi-square near its degrees of freedom; false loop closures move the L2 solution over 1 m, Cauchy stays within 3 cm of the outlier-free solution and Tukey (started from Cauchy) within 2 cm; a 15-pose stereo rig over 300 landmarks (9,000 observations, 0.5 px noise) recovers landmarks to 1.1 cm RMS and poses to 3 mm, the same with a pinhole and fisheye rig; Schur, full, dense and sparse solves agree to 1e-8; 5 % gross pixel outliers are rejected by Huber and Cauchy. Degenerate and ill-conditioned cases (free gauge, a landmark seen once, landmarks behind the camera, information spanning twelve orders of magnitude, invalid input) have tests.
  - **Speed.** `cargo run --release -p eidos-estimation --example solve_timing` times representative sizes on one thread. On the x86 development host (minimum of five solves): one rig pose from 100 mapped landmarks (200 observations) 0.14 ms; pose graphs of 100, 1,000 and 5,000 poses 0.46, 16 and 112 ms; bundle adjustment of 10 poses x 200 landmarks 4.9 ms, 30 x 1,000 (51k observations) 109 ms and 100 x 5,000 (347k observations) 1.4 s, most of it the Schur complement's scalar 6x6 block products. Kernels are scalar in every build.

- **Calibration: two-view geometry, stereo calibration and Bouguet rectification.** The stereo module's placeholders are replaced by working solvers with OpenCV's conventions (`docs/stereo.md`). `estimate_fundamental_matrix` is the normalised 8-point algorithm (`findFundamentalMat(FM_8POINT)`; about 1e-5 relative from OpenCV 4.13 on the same matches) and `estimate_fundamental_ransac` wraps it in RANSAC with OpenCV's scoring and adaptive count plus local optimisation. `estimate_essential_matrix` (8-point on normalised rays, projected to the essential manifold, then Levenberg-Marquardt on the Sampson error) and `estimate_essential_ransac` (pixels of two calibrated pinhole or fisheye cameras) give `E`; `decompose_essential` and `recover_pose` (cheirality, OpenCV's 50-baseline limit) give `R` and a unit `t`; `estimate_relative_pose` chains them. RANSAC takes a seed (`EpipolarRansacConfig`): the same seed and input give the same result. On synthetic matches with 0.3 px noise and 30 % outliers the median rotation error is 0.09 degrees and the translation 0.7 degrees (OpenCV's 5-point `findEssentialMat` + `recoverPose`: 0.51 and 4.8). `stereo_calibrate` (`stereoCalibrate`) solves `R`, `T` and the board poses by Levenberg-Marquardt over both images, with fixed intrinsics (the default, `CALIB_FIX_INTRINSIC`) or refining both cameras from the given ones, and returns `E`, `F`, per-view and overall RMS. `stereo_rectify` is `stereoRectify` (`R1`, `R2`, `P1`, `P2`, `Q`, valid ROIs; `alpha`, output size, `CALIB_ZERO_DISPARITY`, vertical pairs), equal to OpenCV 4.13 to 1e-4 px; `stereo_rectify_maps` and `UndistortRemap::build_rectified` build the `initUndistortRectifyMap` maps, `rectify_points` is `undistortPoints` with `R` and `P`, and `StereoRectification::reproject` applies `Q`. `fundamental_from_stereo` replaces `estimate_fundamental_translation_only` (which ignored the rotation and intrinsics), `stereo_rectify` + `stereo_rectify_maps` replace `generate_stereo_rectify_maps` (which only undistorted), and `rectify_points` replaces `rectify_identity_points`. Removed, as they returned fixed values: `stereo_solve_plan`, `multi_camera_calibration_plan`, `camera_calibration_solve_plan`, `charuco_handoff_boundaries`, `default_stereo_camera_model`, `camera_to_camera_extrinsics`, `StereoSolvePlan`, `MultiCameraCalibrationPlan`, `CameraCalibrationSolvePlan`, `CharucoHandoffBoundary`, `StereoCalibrationPlan` and `StereoCalibrationStep`; `validate_stereo_calibration_problem` now takes a `StereoCalibrationConfig` and requires four points per view. The bench row `calibration/solve_stereo` now runs `stereo_rectify`.

- **Docs: the scope of Eidos.** `docs/scope.md` sets the rule every new capability is checked against: Eidos turns images into geometry and estimates geometry from observations, never knows about sensors, platforms or products, and takes anything that is not an image only as a generic constraint (relative pose, pose prior or landmark prior, with a covariance and a timestamp). Everything is implemented in Eidos; other libraries are references. It lists what is in and out of scope, the constraint handoff, examples, and how stateful pieces are built (the caller owns the state).

- **Mask: removed the unused sign-off dim-mask experiment.** `signedoff_dim_mask` and its component helpers (`signedoff_components`), about 4,900 lines that nothing in the workspace used once their bench tools were retired, are gone, with their re-exports from `eidos-mask`. The detectors and every other op are unchanged.

- **Small speed and memory fixes across the crates.** The PNM writers (`eidos-io`) buffer their output, so saving a 1280x800 image takes 9.8 ms (PGM) and 14 ms (PPM) instead of about 675 ms, which was a write call per pixel. `eidos-io`'s JSON reports, bundle manifests and serde derives sit behind a `json` feature, on by default, so a build without it pulls no serde. `MultiPlaneRoi::planes` holds its planes inline (up to three), so `multi_plane_roi` allocates nothing. `sample_cell_grid_luma_with_scratch` takes the caller's column-sum row. A stabilised track takes a new observation into its existing point buffer. The frame difference's cleanup pass reuses its mask copy between frames. Bundle adjustment and PnP share one 3x3 matrix product. Outputs are unchanged.

- **Repository cleanup.** The bench crate drops 32 retired bins (the FastEdge-era mask and video harnesses, the detector manager, the capture bench and the debug and dump comparers) with their `[[bin]]` entries and the dependencies only they used. The board scripts and tools take their names and settings from the aarch64 target: `EIDOS_AARCH64_HOST` and `EIDOS_OPENCV_ROOT` are required, no address or local path is built in, and the `cm5` scripts are renamed `aarch64`. The superseded reports, the prompt set and the version notes are gone from the tree (they stay in git history), and the webcam case manifest no longer names local source paths. Generated example PNGs are no longer tracked and are ignored.

- **Frames: NV21, I420/YU12, YV12 and UYVY sources; IO: PGM/PPM over readers, writers and bytes.** `FrameFormatClass` gains `Nv21`, `I420` (also `YU12`), `Yv12` and `Uyvy` (`is_yuv420` names the four 4:2:0 classes), with their row and frame sizes, chroma policy, ROI planes (`multi_plane_roi` halves both planar chroma planes) and layout checks: even dimensions, two planes for NV21 and three for I420/YV12, strides and lengths per chroma plane. `luma_source` reads the Y plane of every 4:2:0 frame as it reads NV12's (`LumaSourceKind::Nv12`, now documented as any 4:2:0 Y plane), and UYVY's odd bytes through the new `LumaSourceKind::Uyvy`. `sample_yuv_chroma` returns each format's U and V. The grey ops (filter, mask, motion and sampling) accept the new formats wherever they accept NV12 and YUYV: 4:2:0 frames run NV12's native luma routes and UYVY YUYV's derived-luma ones (row caches, `copy_luma_to` and the mask crate's vector layouts), as `eidos_frame::luma_layout_twin` maps them. The ops' declared paths and the bench matrices still list NV12 and YUYV only. Tests check that box, Gaussian, median, local, speckle, bilateral, DoG and edge filters, fixed, adaptive-mean, hysteresis and Otsu thresholds, grayscale arithmetic, frame difference and the running-average background give byte for byte what an R8 frame of the same luma gives, on scalar, `simd` and `simd,rayon,x86` builds; `eidos_test_fixtures::yuv_frame_with_luma` builds such frames. Colour ops (YUV colour masks) still take only NV12 and YUYV. In `eidos-io`, `decode_pnm`/`read_pnm` read P2, P3, P5 and P6 images with 8- or 16-bit samples from bytes or any `Read` (a reader stops at the end of one image, so concatenated images read one call at a time) into `R8`, `RGB3`, `R16` or `RG48` frames with the header's max value; samples keep their values. `encode_pnm`/`write_pnm` write grey, 8-bit packed RGB/BGR (alpha dropped) and 16-bit grey or RGB frames in either encoding, ASCII lines kept to 70 characters. The path loaders and writers are unchanged. Two optional features, off by default, add codecs: `png` (png 0.18.1) gives `decode_png`/`read_png`, which expand palettes, low-bit grey and transparency into `R8`, `R16`, `RGB3`, `RG48` or `RGBA` (grey with alpha as `RGBA`, 16-bit images with alpha cut to 8 bits), and `encode_png`/`write_png` for grey, 8-bit packed colour with or without alpha, and 16-bit grey or RGB frames. `jpeg` (zune-jpeg 0.5.15, decode only) gives `decode_jpeg`/`read_jpeg`, greyscale JPEGs as `R8` and the rest as `RGB3`; eidos-io's `x86` and `neon` features turn on that decoder's own SIMD kernels. Both crates were already in the lockfile through `image`.

- **Filters: non-Clamp borders run the Clamp kernels.** Box, Gaussian, local, median and convolution filters (3x3 and 5x5 integer, and f32) with `Constant`, `Transparent`, `Mirror`, `Repeat` or `Reflect101` borders used to sample every tap through the per-pixel border lookup. Each now builds a luma copy of the frame padded by the filter's reach, with every pad pixel holding the value its border gives, runs the Clamp kernels on it, and copies the frame's own pixels back, so the output is the per-tap result. `Skip` keeps the per-tap route, which reports its error. On 1280x800 grey on x86 (`--features simd`, release, min of nine) Reflect101 box 3x3 goes from 36.8 to 1.9 ms, Gaussian 5x5 from 90.6 to 2.0 ms, local min 5x5 from 441 to 1.8 ms, median 3x3 from 216 to 1.7 ms and convolution 3x3 from 159 to 3.5 ms; the default build's box 3x3 goes from 34.9 to 1.4 ms. Convolution 5x5 keeps the Clamp route's time (about 200 ms): the Clamp route has no fast 5x5 kernel of its own. The catalog defaults are unchanged. A test per filter compares every border mode, sizes from 1x1 up to 33x17, and kernels wider than the frame against the per-tap row routes. The default build still uses no intrinsics.
Gradient orientation lookup: the process-wide table shrinks from 4.2 MB (2041 x 2041 bytes) to about 1.2 MB. It now holds one quadrant (the negative-negative orientation per magnitude pair, one carry bit for the positive-positive one) and a short list of the few entries where rounding breaks the 255 complement of the mixed-sign values. Output is unchanged; a test checks every gradient pair in the table's domain against the four-quadrant evaluation.

- **Geometry: bicubic and Lanczos3 resize, warps and remaps; color: YUV, HLS, XYZ and Luv conversions.** `Interpolation::Cubic` and `Interpolation::Lanczos3` were declared but every resize, warp and remap rejected them.
  - **Resize.** Whole-frame and ROI resize take both. Cubic is OpenCV's `INTER_CUBIC` (Keys kernel, `A = -0.75`) in OpenCV's resize arithmetic: half-pixel `f32` source coordinates, edge-repeated taps, weights rounded to 11 bits, integer sums and `(sum + 2^21) >> 22`. It matches `cv2.resize(INTER_CUBIC)` (OpenCV 4.13) byte for byte on the test shapes, up and down, luma and RGB. Lanczos3 is the `a = 3` windowed sinc over 6x6 taps, normalized as OpenCV normalizes its `INTER_LANCZOS4` (`a = 4`, 8x8), in the same arithmetic; OpenCV has no three-lobe Lanczos. `Interpolation::sampling_kernel` now reports `Bicubic { a_milli: -750 }` for `Cubic` (was -500).
  - **Warps and remaps.** `warp_affine`, `warp_perspective`, their windows, and every remap (point, fixed-point and prepared maps, and windows) take both, with every border mode. As for `Linear`, the taps are weighted by the source point's exact `f32` fraction; OpenCV first rounds the point to 1/32 pixel and uses 15-bit weights, so on a smooth 40x30 frame `cv2.warpAffine(INTER_CUBIC)` lands within one level everywhere (72 % identical).
  - **YUV to RGB.** `YuvToRgbFrame` (`color.yuv_to_rgb`) converts NV12, NV21, YUYV and UYVY to RGB, BGR, RGBA or BGRA (alpha 255), in BT.601 or BT.709 and limited or full range (`YuvToRgbConfig`; the default is OpenCV's BT.601 limited range). Chroma is shared by its 2x2 block or pixel pair, as in OpenCV, and the arithmetic is OpenCV's 20-bit fixed point. BT.601 limited range is OpenCV's `COLOR_YUV2RGB_NV12` / `_NV21` / `_YUYV` / `_UYVY` byte for byte; the other matrix and range pairs, which OpenCV lacks for these layouts, use the same arithmetic with their standards' Kr/Kb.
  - **HLS, XYZ and Luv.** `RgbToHlsFrame`, `HlsToRgbFrame`, `RgbToXyzFrame`, `XyzToRgbFrame`, `RgbToLuvFrame` and `LuvToRgbFrame` (`color.rgb_to_hls` and the rest, and the matching `ColorConversionAlgorithm`s of `color.convert`) work in OpenCV's 8-bit encodings over every pair of the six packed layouts, with ROI and prepared forms like the other colour spaces. Over all 16.7 million colours against `cv2.cvtColor` (4.13): HLS to RGB and both XYZ directions are identical; RGB to HLS is identical for 99.97 % and one level off for the rest; RGB to Luv is within one level everywhere (47 % identical, since OpenCV interpolates tables there); Luv to RGB is identical for 92 % of the codes, within one level for 99.99 %, and at most 5 levels off on codes far outside the RGB gamut.
  - **Backends.** The new paths are scalar (rayon splits their rows on large frames); `docs/backend-coverage.csv` lists them, with `warp_perspective` rows it lacked, and marks the vector axes missing where no vector kernel runs. The no_std smoke set digests the cubic resizes and warp and the HLS, XYZ and YUV conversions, and compares Luv within tolerance (`docs/portability.md`). `eidos-test-fixtures` builds NV21 and UYVY frames.

- **Frames: NV21, I420/YU12, YV12 and UYVY sources; IO: PGM/PPM over readers, writers and bytes.** `FrameFormatClass` gains `Nv21`, `I420` (also `YU12`), `Yv12` and `Uyvy` (`is_yuv420` names the four 4:2:0 classes), with their row and frame sizes, chroma policy, ROI planes (`multi_plane_roi` halves both planar chroma planes) and layout checks: even dimensions, two planes for NV21 and three for I420/YV12, strides and lengths per chroma plane. `luma_source` reads the Y plane of every 4:2:0 frame as it reads NV12's (`LumaSourceKind::Nv12`, now documented as any 4:2:0 Y plane), and UYVY's odd bytes through the new `LumaSourceKind::Uyvy`. `sample_yuv_chroma` returns each format's U and V. The grey ops (filter, mask, motion and sampling) accept the new formats wherever they accept NV12 and YUYV: 4:2:0 frames run NV12's native luma routes and UYVY YUYV's derived-luma ones (row caches, `copy_luma_to` and the mask crate's vector layouts), as `eidos_frame::luma_layout_twin` maps them. The ops' declared paths and the bench matrices still list NV12 and YUYV only. Tests check that box, Gaussian, median, local, speckle, bilateral, DoG and edge filters, fixed, adaptive-mean, hysteresis and Otsu thresholds, grayscale arithmetic, frame difference and the running-average background give byte for byte what an R8 frame of the same luma gives, on scalar, `simd` and `simd,rayon,x86` builds; `eidos_test_fixtures::yuv_frame_with_luma` builds such frames. Colour ops (YUV colour masks) still take only NV12 and YUYV. In `eidos-io`, `decode_pnm`/`read_pnm` read P2, P3, P5 and P6 images with 8- or 16-bit samples from bytes or any `Read` (a reader stops at the end of one image, so concatenated images read one call at a time) into `R8`, `RGB3`, `R16` or `RG48` frames with the header's max value; samples keep their values. `encode_pnm`/`write_pnm` write grey, 8-bit packed RGB/BGR (alpha dropped) and 16-bit grey or RGB frames in either encoding, ASCII lines kept to 70 characters. The path loaders and writers are unchanged.

- **Optical flow and Kalman tracking.** The motion crate's flow planners now have the work they planned, and the temporal crate gains a Kalman filter and track association for any detector's points or boxes.
  - **Pyramidal Lucas-Kanade.** `SparseLucasKanade` (and `track_sparse_lucas_kanade`) tracks points between two frames with OpenCV `calcOpticalFlowPyrLK` semantics: the window, pyramid depth (`pyramid_levels` is `maxLevel + 1`; `SparseLucasKanadeConfig::opencv` maps a call's arguments), the criteria's step count and epsilon, `minEigThreshold`, and a `SparseFlowObservation` per point with OpenCV's status (`Tracked`, or `OutOfBounds` / `LowTexture` / `NotConverged`) and mean-absolute-difference error. `track_from_guesses_into` is `OPTFLOW_USE_INITIAL_FLOW`. The pyramid is `eidos_filter::ImagePyramid` (2x2 area levels, so results agree with OpenCV to sub-pixel noise, not bit for bit); derivatives are OpenCV's Scharr, in scalar `f32`. On synthetic textures it recovers sub-pixel shifts to 0.03 px and 24 px shifts with four levels, and a 2 degree rotation to 0.2 px at the corners.
  - **Dense block matching.** `DenseBlockMatcher` (and `dense_block_matching`) finds each grid point's least-SAD displacement within the search radius as a `DenseFlowField`.
  - **Kalman filter.** `KalmanFilter<N, M>` is a linear filter in `f64` with the Joseph-form update and a Mahalanobis distance for gating; `ConstantVelocityPoint` (`[x, y, vx, vy]`) and `ConstantVelocityBox` (centre and size with their velocities) are its constant-velocity models, with white-noise-acceleration process noise (`ConstantVelocityConfig`).
  - **Association.** `HungarianSolver` assigns rectangular cost matrices at least cost; `associate` gates them, matching as many allowed pairs as it can and then at least cost. `KalmanTracker<TrackPoint>` and `KalmanTracker<TrackBox>` predict, associate by distance or `1 - IoU` (optionally also by Mahalanobis distance), correct, coast missed tracks for `max_missing_frames` and confirm a track after `confirm_hits`. Tests cover crossing paths, occlusions and one-frame false positives.
  - **Catalog.** `motion.sparse_flow` (a grid of points tracked from the previous frame) and `motion.block_flow` are Daedalus nodes with `flow` outputs, under the ids the planners report. Both run scalar, so the backend coverage check lists them as holes.
  - **Removed.** `kalman_filter_decision` and `PredictionError::KalmanFilterNotSelected`, the placeholder for the missing filter.

- **Contours: OpenCV's retrieval modes, Teh-Chin approximation, ellipse and line fits, point-in-polygon.** `find_contours` (and the reusable `ContourRetriever`) is `cv::findContours`: it follows borders as OpenCV 4.x does, with exact Suzuki-Abe border numbers, and returns the contours of `ContourRetrievalMode::External`, `List`, `Ccomp` or `Tree` in OpenCV's order with OpenCV's `[next, prev, first_child, parent]` hierarchy (`ContourLinks`, -1 for none). `ContourApproximationMode` gains `Tc89L1` and `Tc89Kcos`, a port of OpenCV's Teh-Chin passes (`approximate_contour_teh_chin_into`); `ContourFinder` and `contour.find` apply them to borders traced as closed 8-neighbour chains and keep other tracers' point sets as traced. `fit_ellipse` is Fitzgibbon's direct least-squares fit (`fitEllipseDirect`, solved in Halir and Flusser's reduced form) with `fitEllipse`'s output convention, minor axis as width and its angle in [0, 180); unlike OpenCV it returns `None` rather than falling back to a general conic when no ellipse fits. `point_polygon_test` is `pointPolygonTest`, with the signed distance on request, and `fit_line` exposes the geometry crate's least-squares line (`DIST_L2`) for a contour. Tests compare `Tree` under all four approximations and the other modes under `ChainApproxSimple` on six masks (nested rings, frame-touching blobs, drawn shapes, random rings), eleven ellipse fits, thirteen polygon queries and three lines against values from OpenCV 4.13.0, plus hand-checked trees and an axis-aligned ellipse.

- **Daedalus: tracked detection that starts on a sliced frame's first rows.** A host can hand a graph a frame while its rows are still being written: a Styx sliced frame (`FrameLease::progress`), whose half-size companion fills with it. `eidos:detectors.tracked_detect` now starts on such a frame at once. The rows already final start the work they allow, each later slice the work it allows (`TrackedTagDetector::begin_frame` and `rows_ready`), and `finish` does the rest once the frame completes. The detections are exactly those of the complete frame. A frame that fails, or whose rows stop arriving for half a second, is an error and leaves the tracks as they were. Every other Eidos node that reads a frame (catalog nodes and the stage nodes) waits for it to complete first, so no node reads rows that are not final. `TrackedDetectorTemplate::single_node` builds the tracked template around the one node in place of the group of stage nodes, with the same ports and detections. On a Cortex-A76 (CM5), 100 recorded 1280x800 frames of 16h5 tags were delivered with their half level as a camera service does (552 of 800 rows, the rest 0.92 ms later). The single node's result comes 0.16 ms after the frame completes at the median (0.48 ms at worst), against 0.55 ms (1.10 ms at p99) for the group on the same frames. `tests/sliced_frames.rs` checks the single node and the group on frames that start as garbage and fill slice by slice, and a failed frame. Styx moves to dev 34af433 for the progress API.

- **Tag decode: one copy of a dictionary's lookup tables per process.** Every `QuadDecoder` built its own exact-code table, hash, one-bit lookup and correction index: 0.53 MB for 16h5 and 0.39 MB for 36h11. Decoders of the same dictionary now share them, and each correction depth shares its index. The tables are built by the first decoder and freed when the last one drops, so a second detector, stage node or camera pipeline costs nothing for them. The tracked 16h5 template holds 2.8 MB of heap after 100 frames, against 5.4 MB before, since its decode, coarse, band and full-resolution nodes each carried a decoder (the single detector holds 1.5 MB). Detections are the same, and on a Cortex-A76 (CM5) the template and the detector tick as before. A test checks that decoders share tables by dictionary and correction depth.

- **Daedalus: node declarations a palette can show.** Every Eidos node now has a short title as its `label` ("Gaussian blur", "Mask prep (runs)", "AprilTag detector (tracked)"). Catalog nodes used to carry their summary sentence there, and the stage nodes had none; the sentence stays in the `summary` metadata. Every node also has a `category` metadata key (`fiducials`, `calibration`, `color`, `contour`, `draw`, `filter`, `geometry`, `io`, `mask`, `motion` or `sampling`). The stages of the tracked detector groups (`detectors.track_*`) carry `stage_of`, the list of groups they make up, so a palette can tuck them under the groups. Float config inputs gain `inputs.<port>.step` beside their range; every numeric input already had `min` and `max`, and a test now keeps it so. The detector groups' embedded graphs drop the stages' summaries, descriptions and ranges, which each stage's own declaration carries: 75 KB instead of 156 KB per tracked group, and 10 KB instead of 19 KB per full one. The table lives in `eidos_daedalus::palette`, and tests check that every node is listed there and that the dylib plugin carries the same keys.

- **Daedalus: a missing pyramid level is built once per frame, not once per stage.** When a frame carries no companion at the requested level, every stage of the detector graphs that thresholds a level (the tracked plan's change measure, the window searches, the full-resolution fallbacks, the coarse pass, the band and the mask stages) used to box-downscale the frame for itself, four times per tick in the tracked template. The stages of one tick get the same frame, so the first one to need the level now builds it and the others reuse it. A shared table, holding each frame by a weak reference so a later frame cannot be taken for it, keeps the level; its buffers and `Arc`s are reused, so steady state still allocates nothing. The stages that build levels take the frame as `Arc<FrameLease>` (their ports are unchanged). Detections are the same. On a Cortex-A76 (CM5), the tracked 16h5 template on 1280x800 frames without a level ticks in 0.55-0.63 ms at the median (0.90-0.92 ms before), against 0.43-0.46 ms with the level attached.

- **Daedalus: the tracked template checked against the default detector on a real frame.** A new test runs the tracked detector template, with the tracking ports a camera host sets (`loss_full_search_after` 0, `margin_growth_misses` 6), on a real 1280x800 camera frame of 16h5 tags cropped to 512x256 (`testing/apriltag16h5_wall`). On a full search and the tracked frames after it, it reports exactly what `TrackedDetectorParams`' default detector reports, ids and refined corners, with tags 1, 3 and 5 found. On 100 recorded frames of that scene, as grey and as NV12, the template and the default detector agree on every frame. The template's defaults are unchanged. With the 36h11 family the same graph reports no detections and no rejections, which is what a family that differs from the printed tags looks like, so the templates' `dictionary` docs now say so.

- **Tracked tag detection on frames that arrive in row slices.** `TrackedTagDetector::begin_frame`, `rows_ready` and `finish` (and `abandon` for a dropped frame) take a frame whose buffers fill from the top while the sensor is still reading out. Each slice's rows start the work they allow, and `finish` on the complete frame gives exactly what `apply_into` gives for it. That is checked byte for byte on the recorded 36h11 test video, a static 16h5 capture and the 1392 webcam-still tags, with frames that start as garbage and fill slice by slice, and on a Cortex-A76 (CM5) with NEON.
  - **What runs during the slices.** The level's mask and run join advance row by row. A component is traced once no later row can reach it, and the quads are put back in the whole-frame order at the end. A frame that is a full search whatever its change measure (`TagTracker::full_search_due`) searches its level as it arrives. A frame planned as tracked searches each level window, the full-resolution band due, its frame windows and its coarse pass once the rows they read have landed; a result is used only if the final plan runs that search. The change measure is taken as the level's rows arrive (`FrameChangeCue::begin_slices`), and a frame whose measure passes the threshold mid-frame starts its full search then.
  - **The layers below.** `ArucoMaskPrep::begin_runs_slices` / `advance_runs_slices` and `CandidateQuadFinder::begin_runs_slices` / `advance_runs_slices` / `finish_runs_slices` run the same passes on a run image whose rows arrive (`CompactRunSlices`, `RunQuadSlices`).
  - **The whole-frame calls are unchanged.** They keep their own loops, and on the CM5 the video and the capture time the same as before.
  - **Latency.** Replayed on the CM5 at 1280x800@120 readout pace (7.6 ms), one core, with slices ending at rows 400, 688 and 800, the result comes after the last row in 0.16 ms at the median, 0.37 ms at p99 and at most 0.40 ms on the test video. Whole-frame detection started at the last row takes 0.43, 0.82 and 0.97 ms. On the 16h5 capture the figures are 0.055, 0.28 and 0.28 ms, against 0.35, 0.61 and 0.68 ms. The detector's busy time per frame is about 0.1 ms higher, most of it spent during readout.
  - **Tools.** `aruco_slice_check` checks the sliced passes against the whole-frame ones on recorded frames, and `aruco_slice_replay` times them at readout pace.

- **Marker validation: small cells checked on their centres when their 3x3 means blur.** The validator measured the contrast and border of a decoded marker on 3x3 means at its cell centres. Cells under 4 px reach into their neighbours there, which halves the contrast, so a small dim tag that decodes exactly was rejected as `LowContrast`: at 640x400 every 16h5 tag of the static test capture (10 px tags, 1.7-2 px cells) was. A grid of such cells that fails is now checked again on bilinear samples at the exact cell centres (`sample_full_grid_point_at`, as the decoder's retry reads them); a grid that passed on its means is unchanged. On the capture box-downscaled to 640x400 and tracked at the default level, one tag is now found on 92 of 100 frames and another on 58 (none before); AprilTag C decodes both on every frame but keeps the first on 84 frames and the second on none at a decision margin of 35. The full-resolution searches still carry most of it (without them the first tag is not found). At 1280x800 the 16h5 capture and the 1392 webcam stills tags are unchanged (982 found, no unmatched); on the recorded 36h11 test video tracked detection finds 3636 of 4103 reference tags (3629 before) and full search 3538 (3536), and the new unmatched detections (five tracked, three full search) are the tags the reference lists one to six frames away at the same place. A new test checks a dim 16h5 marker of 2 px cells.

- **Bench: captured half-size levels and cold-cache frames.** `aruco_video_staged --level-video RAW` reads each frame's half-size level from a tight GREY stream captured alongside the video (an ISP's own downscale) and attaches it as pyramid level 1, in place of the box downscale, so a bench sees the level a camera hands the detector. The bench now reads frames 16 ahead into a ring by default (`--cache cold`) and makes the box level as a frame is read, so a processed frame and its level were written 16 MB earlier and are out of a 2 MB last-level cache, as a camera's DMA leaves them; `--cache hot` keeps the old order (each frame processed just after it is read, its level made just before). Detections are the same either way. On a Cortex-A76 (CM5) cold and hot differ by at most 0.02 ms per frame on the 16h5 captures and the recorded test video. On a static 1280x800 capture of four 16h5 tags with the ISP's Lanczos level, full search takes 0.321 ms per frame at the median on x86 against 0.294 ms with the box level (16.6 candidate quads per frame against 16.1), and tracked frames 0.203 ms against 0.199 ms.

- **Tracked tag detection: full-resolution searches for tags too thin for the half-size level.** A distant oblique tag of 2 px cells (a 13 x 23 px 16h5 tag) has a black border one pixel wide on the half-size level, washed out by the downscale, so the level search never outlines it. `TrackedTagDetector` now also searches the frame itself (`TrackedTagConfig::fine_pass`, on), in two ways. On each tracked frame whose planned windows cover at most a sixteenth of the level (`fine_band_fits`) and that runs no second pass and no coarse pass, it searches one 112-row band of the frame (`fine_band`; neighbouring bands share 48 rows, so a tag under 32 px lies wholly in one). Twelve bands cover a 1280x800 frame. A track read from a frame quad the level did not read is marked `TagTrack::full_res` (`TagTracker::mark_full_res_sightings`, until the tag grows to 32 px or the track ends). Its windows are then searched on the frame rather than the level, and on the level too when the frame reads nothing; a window wider than 32768 px is shrunk to that area about its centre. On a full search, the marked tracks it does not read are searched in their predicted windows on the frame, within 8192 px in all. The bands' and frame windows' detections are exact detections of a full-resolution search of the frame (`TrackedTagDetector::fine_detections_into`, which the bench's `--track-check` now also accepts), and count as extra detections against full search. The Daedalus tracked groups run the same passes as the stage nodes `detectors.track_fine_windows` (after each pass's refine) and `detectors.track_fine_band` (merged by `detectors.track_update` after the coarse pass); `TrackWindows` carries the full-resolution marks. Measured on a static 1280x800 capture of four 16h5 tags, the 13 x 23 px tag that was never found is acquired on frame 4 and held on all 96 frames after it, with 0.09 px rms corner jitter, and there are no other ids. On the recorded 36h11 test video, tracked detection finds 3629 of 4103 reference tags (3597 before), with the track check passing and the same 2 unmatched detections (real tags the reference lacks). On a Cortex-A76 (CM5) the video's full-search p99 is 0.992 ms (0.996 without the passes), its tracked p99 0.915 ms (0.921), and 12.7 frames per pass take over 1 ms (14.3); tracked frames' median rises from 0.216 to 0.417 ms, the cost of the bands. On the 16h5 capture no frame exceeds 0.52 ms. Tests cover the detector on a rendered 13 x 23 px tag (found and kept, every detection exact) and the staged group against the single node on it on every loss policy.

- **Corner refinement: back within the CM5 frame budget.** The gradient-centroid polish made refinement about 3.4x slower on a Cortex-A76 (CM5) on a static 16h5 capture (0.021 to 0.072 ms per frame at the median). On the recorded test video it raised the tracked-frame p99 from 0.909 to 0.935 ms, and frames over 1 ms from 11 to 15 per pass. The stage's first pass now takes an edge point every four pixels of side (was two), since the polish corrects it, and the polishing passes one every two pixels (was one). The decoder's corner retry keeps a point every two pixels in its first pass, so detections are unchanged. On x86, refinement takes 0.021 ms per frame at the median on the test video (0.024 ms before the centroid polish) and 0.020 ms on the 16h5 capture (0.012 ms before, with fewer tags found). On that capture the rms jitter of the four tags is 0.045-0.058 px at the half-size level, against 0.046-0.072 px for AprilTag C on the same frames. On rendered 16-40 px tags the mean corner error stays at 0.02-0.05 px.

- **Tag decode: small 16h5 tags retry with refined corners and cell-centre samples.** The decoder retries a failed quad with refined corners only when its nearest code is close, and dictionaries correcting fewer than two bits had no measured distance, so a 16h5 quad never retried. Such a quad now measures its nearest code over every code and rotation, and retries when that is within 3 bits beyond the allowed corrections. A retried quad whose cells are under 4 px wide, and whose 3x3-mean grid still fails, is read once more with bilinear samples at the exact cell centres (`sample_full_grid_point_at`): a 3x3 mean of cells that narrow reaches into the neighbouring cells. A retry still decodes within the allowed corrections. On static 1280x800 captures of 20 px 16h5 tags at the half-size level, one tag goes from 1 % to 99 % of frames and another from 36 % to 100 %. At full resolution, an oblique 13x23 px tag goes from 5 % to 100 % (AprilTag C decodes it on 99 % of those frames, 45 % with a decision margin of at least 35). The 36h11 test video gains 2 tags with full search (3534 to 3536 of 4103, no unmatched detections) and 4 tracked (3593 to 3597); two tracked detections are of real tags in frames the reference does not list. The webcam stills gain 2 (980 to 982 of 1392), with no unmatched or wrong-id detections. Decode takes 0.01-0.025 ms more per frame at the median on x86 on those captures, about 3-4 retries per frame. Tests cover the 16h5 retry and the cell-centre sampler.

- **Corner refinement: gradient-centroid polish, about half the jitter on small tags.** The polishing step of `CornerRefiner` now works like AprilTag's edge refinement: it samples one point per pixel over the middle 90 % of each side (up to `max_side_samples`), takes the centroid of the positive gradient inside a window of a tenth of the side (1.5 to 3 px, on the profile grid so it is centred on the current line), and fits each side's line weighted by that gradient mass. It runs twice on quads under 32 px of side and once on larger ones. Before, the polish took the gradient peak of half as many points over 70 % of the side. `polish_radius` is now the window's largest radius, default 3 (was 1.5), and `0` still skips polishing. The decoder's corner retry keeps the single 1.5 px peak polish, so detections are unchanged: 3534 of 4103 tags on the recorded test video with full search and 3593 tracked, and 980 of the 1392 webcam stills tags, with no unmatched detections. Measured on two static 1280x800 captures of four 20 px 16h5 tags, the rms corner jitter falls from 0.04-0.09 px to 0.03-0.04 px on a clean image, and from about 0.25 px to about 0.15 px on a noisy one. On rendered 16-40 px tags the mean corner error falls from 0.05-0.12 px to 0.02-0.05 px. Refinement takes about 0.008 ms more per frame at the median on x86 (0.015 ms at p99). A new test checks a noisy 20 px tilted square to 0.1 px per corner and 0.03 px of jitter.

- **Calibration boards: any described chessboard or ChArUco board, validated with clear errors.** `ChessboardBoard::new` takes any `inner_rows x inner_cols` of at least 2 x 2 (square cells) and any square size; `CharucoBoard::new` takes any `squares_x x squares_y` of at least 2 x 2, rectangular, odd or even, with any square and marker size (marker smaller than square) and any `ArucoDictionaryKind`, the AprilTag families included. `with_layout(CharucoLayout::Legacy)` gives OpenCV's `setLegacyPattern(true)` colouring (checked against OpenCV 4.13), `with_first_marker_id` and `with_marker_ids` give other dictionary ids. Constructors return `Result<_, BoardError>` naming the problem. The board's data is private, read through accessors. Lengths are unit-free: intrinsics do not change with the unit and extrinsics come out in it. The ChArUco detector takes any ids, and refuses a detection whose decoded markers disagree with the described layout, so a wrong dictionary, first id, board size or layout gives no detection. Chessboard detection refuses a window that lies inside a larger board, and the square-size estimate uses the strongest candidates, which fixes the sub-pixel error of small boards under noise. Homography degeneracy uses the convex hull area, not the shoelace over the input order, so valid point sets listed in a self-intersecting order are no longer rejected. Tests cover seven ChArUco configurations (dictionaries 4x4_50, 5x5_100, 6x6_250 and AprilTag 36h11, odd and even sizes, both layouts, a first id of 20 and an explicit id list), three chessboards (3 x 4, 6 x 9, 4 x 11), wrong descriptions, unit independence, and end-to-end calibration (pinhole and fisheye) on a 12 x 9 and a legacy 5 x 6 ChArUco board and a 4 x 11 chessboard. Details and measurements are in `docs/calibration-boards.md`.

- **Calibration boards: chessboard and ChArUco detection, and camera calibration from views.** `eidos-detectors` gains `calibration_target`: `ChessboardBoard` and `CharucoBoard` (object points in metres, row-major ids), a `ChessboardDetector` that finds the full inner-corner grid from luma by saddle response, sub-pixel refinement, lattice growth and colour-checked orientation, and a `CharucoDetector` that decodes the board's markers with the ArUco detector and predicts, refines and checks the chessboard corners from them, masking marker edges out of its windows. `calibration_target::view` turns either detection into calibration views. `eidos-calibration` gains `calibrate_camera`, Zhang initialisation and Levenberg-Marquardt bundle adjustment of intrinsics, pinhole or fisheye lens coefficients and poses, with per-view and overall RMS. Method, measurements and limits are in `docs/calibration-boards.md`.
- **Retired the baseline camera solver and the old undistortion map.** Removed `eidos_calibration::solve_camera_calibration` (affine initialisation, zero distortion, no bundle adjustment), with `CameraCalibrationSolveConfig`, `CameraCalibrationSolveResult` and `CalibrationOutputReport`. Use `calibrate_camera`, which runs Zhang initialisation and Levenberg-Marquardt for pinhole or fisheye lenses. Removed `generate_undistort_map`, `UndistortMap` and `MapCoordinateKind`; use `UndistortRemap::build` (with `NewCamera::Same` for the old same-size map), then `eidos_geometry::undistort_remap_plan` and `undistort_frame`. `generate_stereo_rectify_maps` now returns two `UndistortRemap`s. Also removed the stub contracts `FrameUndistortArgs` and `FrameUndistortInterpolation` (calibration) and `UndistortArgs` (geometry), which nothing implemented. The bench row `solve_camera_calibration` is now `calibrate_camera`.

- **Calibration boards: chessboard and ChArUco detection, and camera calibration from views.** `eidos-detectors` gains `calibration_target`: `ChessboardBoard` and `CharucoBoard` (object points in metres, row-major ids), a `ChessboardDetector` that finds the full inner-corner grid from luma by saddle response, sub-pixel refinement, lattice growth and colour-checked orientation, and a `CharucoDetector` that decodes the board's markers with the ArUco detector and predicts, refines and checks the chessboard corners from them, masking marker edges out of its windows. `calibration_target::view` turns either detection into calibration views. `eidos-calibration` gains `calibrate_camera`, Zhang initialisation and Levenberg-Marquardt bundle adjustment of intrinsics, pinhole or fisheye lens coefficients and poses, with per-view and overall RMS. Method, measurements and limits are in `docs/calibration-boards.md`.

- **Undistortion maps for both lens models, on the existing remap.** `eidos_calibration::UndistortRemap::build` builds a whole-frame map with the `initUndistortRectifyMap` construction: each output pixel goes through the new camera's intrinsics, the forward lens model and the source intrinsics, so no per-pixel Newton inverse runs. `NewCamera` picks the output camera: `Same`, `Balanced { balance }` (0 keeps every output pixel inside the source, 1 keeps the whole source view, values between interpolate), or `Explicit`. `undistort_points` and `distort_points` convert pixel lists in both directions, for undistorting corners before a solve. `eidos_geometry::undistort_remap_plan` converts the map once into the float remap plan, and `undistort_frame` runs the existing `Remapper` on luma and packed colour with no new kernel. On a 1280x800 pinhole and fisheye map the inverse agrees with `undistort_norm` within 0.0003 px, and lines rendered through the forward model come out within 0.06 px of straight.

- **Tag pose outputs: corners, named frames and the FLU helpers.** `TagPoseSolution` now carries the four corners it was solved from, and reads its poses by frame: `camera_from_tag_best()` and `camera_from_tag_alternative()` return the two IPPE solutions as `Se3Transform`s, and `alternative_reprojection_error_px()` gives the second solution's RMS error next to the best's. `MultiTagPose::used_tag_ids()` lists the tags of the joint pose. The optical and forward-left-up camera conventions have their pose conversions: `optical_from_flu()`, `flu_pose_from_optical()` and `optical_pose_from_flu()`, next to `flu_from_optical()`. The crate docs state each output's frames and units, and that `TagPose::rotation` is stored as `[x, y, z, w]`. Both lens models already went through the calibration's lens model; new tests run per-tag and multi-tag solves on a pinhole with Brown-Conrady coefficients and on a 1280x800 equidistant fisheye, at strong angles and near the frame edge, noise-free and with 0.3 px corner noise, and check the frame helpers and quaternion order.

- **Edge-cut decode: vector-friendly codeword search.** The masked nearest-codeword search over the dictionary scans a plain key array kept with the decoder, as two reductions (the smallest masked distance, then the codes at it), and stops after the first when that distance is beyond the allowed corrections. A border candidate with every corner inside the frame (no cell can be off it; 96 % of them on the recorded test video) skips the off-frame cell map and looks its code up with the plain decoder's exact hash and correction index, which with every bit known finds the code the masked search would. Same detections; decode time back to what it was before border candidates were decoded.
- **ArUco border candidates: tags cut by the frame edge decode from the cells on the frame.** A quad with a corner within `min_distance_to_border` of the edge, or beyond it, used to fail the margin gate or never decode. Such a quad is now decoded with its off-frame cells unknown rather than counted as errors: the codeword is the unique nearest over the known payload cells, within the allowed corrections, found with one popcount per code. A grid with more than 25 % of its cells off the frame is not read. The `TooCloseToFrameBorder` reject reason is removed, since border candidates are judged by their grid; candidates away from the edge take the same gates as before. On the 78 webcam stills this recovers 14 of the 52 reference tags that touch the edge (966 to 980 of 1392), with no unmatched or wrong-id detections. The recorded test video gains 2 of 4092 tags (3531 to 3533), with one further detection pending review. Corners of cut tags are still the contour quad's; line-fit corner recovery is not done.

- **Tag detection: coarse pass on the quarter-size level.** At the half-size level the radius-3 threshold hollows out tags tens of pixels across, so their outlines break up. `eidos_detectors::aruco::CoarseSearch` runs the same mask prep and quad search on the level below (the frame's own pyramid level when it has one, else a 2x2 box downscale) and decodes its quads like any other pass. `TrackedTagDetector` runs it on the first tracked frame after every full search (the first frame's included) whose planned windows leave room for it (`coarse_fits`: their area at most a quarter of the level) and that runs no second pass, so no frame carries both a full search and the coarse pass and a heavy tracked frame does not carry it either, and `TrackedTagDetector::apply_still_into` runs it after the full search of a single image; `TrackedTagConfig::coarse_pass` (on) turns it off. On the 78 webcam stills it lifts the staged detector from 966 to 1120 of 1392 reference tags, and tracked detection on the recorded test video from 3587 to 3595 of 4092, with no false positives and the track check passing (the bench's check (i) also accepts the coarse pass's own detections, `TrackedTagDetector::coarse_detections_into`). The Daedalus tracked groups get the same pass as the stage node `detectors.track_coarse`, merged by `detectors.track_update`.
- **Sampling grid on packed colour and YUYV: direct sampling is the recorded route on x86.** At the default 16x16 bilinear grid, sampling packed rows directly takes 23-31 us per apply on 640x480 frames; decoding the whole frame to luma first costs about 205 us before any sampling. The coverage policy records these measurements for x86 only; the portable and NEON cells stay holes until measured there.

- **Radius-3 mask run rows report their backend.** The scalar bit route that cuts runs (the whole row for YUYV on x86, the edge columns elsewhere) recorded no backend, so the check showed YUYV as unreported. It now reports its pixels as scalar. No vector route exists for stride-2 rows on x86, so the output path is unchanged.

- **Coverage check: a by-design reason per input.** `alpha_unpremultiply` on three-byte RGB has no alpha, so it reports no pixels. The coverage harness now takes per-input by-design entries (`SCALAR_BY_DESIGN_INPUTS`) and marks that cell by design with the reason, rather than as a hole. No kernel or output changes.

- **Frame overlay source-over on three-byte rows: the policy states what the code does.** A same-layout three-byte source has no alpha, so the row is a whole-row copy (`copy_from_slice`), not a blend. The coverage policy now says so in its reason on every axis. No output changes.

- **Frame overlay source-over on portable SIMD: four-byte rows run on the lanes.** The `simd` build had no packed four-byte source-over kernel and ran the overlay row scalar. The portable kernel blends eight pixels per step in `u16` lanes and is bit-identical to the scalar rule, including the `/255` rounding. NEON and SSSE3 keep their own kernels. A new test compares the overlay row with the scalar rule over many widths, short rows and alpha 0, 255 and mixed.

- **NEON adaptive mean at radius 4: the box window had one extra tap.** The shared window sum added the radius-5 tap at radius 4, so the NEON row kernel summed ten values under a nine-by-nine count. Radius 4 is reached only from the test harness; radii 5 to 7 are unchanged. A new test checks the window sum lane by lane against a scalar sum at radii 4 to 7.

- **Webcam stills: id-labelled reference.** `testing/aruco16h5_webcam_cases/reference.csv` lists all 1392 tags of the 78 stills with ids and corners, reviewed by eye (tags cut by the frame edge and tags with approximate corners are flagged), and `false_positives.csv` the detections reviewed as not tags. The README gives the matching rule.
- **NEON: warp, remap and resize-double rows on the lanes.** The float bilinear rows of `geometry.warp` and `geometry.remap` and the linear-double resize rows were held on the scalar sampler and word rows on NEON until measured. On a Cortex-A76 at 1280x800 the lanes measured 1.6x to 2.3x for warps and remaps and 1.45x to 2.0x for resize-double (luma, three- and four-byte), with byte-identical output, so NEON now takes them as AVX2 does. Half-size luma resize (1.07x) stays as it was.
- **Motion absolute difference and frame difference: YUYV against a stored luma row runs on the vector lanes.** The previous luma is kept as an R8 copy, so a YUYV frame pairs with a native row; that mixed pair fell to the per-pixel route off `wide`. It now keeps the YUYV side on the lanes on every backend. Outputs are unchanged.

- **ArUco mask-prep runs: packed colour input on the window route at ArUco radius.** At radius 3 the x86 and NEON run path had no packed route and rejected RGB and RGBA input, while the portable build and the mask image path accepted it. Packed colour now takes the window route on every backend; outputs match the mask route at every width.

- **Color mask HSV range: vector kernel for packed colour on native lanes.** The default `color.mask` mode tested each pixel's HSV in a scalar loop on every backend. Packed RGB and RGBA now recompute the `f32` HSV in lanes with the scalar operation order and run the range test there, bit-identical to the scalar mask, on AVX2 and NEON. The portable arrays and SSE2 keep the scalar rows; YUYV and NV12 HSV still run scalar.

- **Color mask: scalar YUYV, NV12 and packed range rows report their output pixels.** These rows wrote the mask but noted no pixels, so the coverage check showed them as unreported. They now note their backend; the HSV range test itself is still a per-pixel scalar loop.
- **Warp packed translation rows run on the AVX2 lanes.** `geometry.warp` and `geometry.remap` with bilinear Clamp sampling sent integer-translation rows of RGB and RGBA frames to a scalar fill that has no packed vector kernel. On AVX2 those rows now take the lanes that already serve the rest of the row; luma keeps its vector translation kernel and the other backends are unchanged. A test compares warps of R8, RGB and RGBA frames by translation-row matrices, including sources of width 1 and fractional and out-of-frame offsets, against the Clamp bilinear oracle.

- **Dense bilinear remap of packed and YUYV sources runs on the native vector route.** `sampling.remap` decodes a packed or YUYV source's luma once into a reusable plane and samples that plane with the native rows route, instead of sampling each point from the derived rows. Output is unchanged; a test compares every RGB, RGBA and YUYV source against the per-sample bilinear over widths 2-65, odd widths for RGB, and maps that sample outside the frame.
- **Recursive Gaussian: vector vertical pass and rounding, with telemetry.** `filter.recursive_gaussian` never reported a backend. Its vertical recursion now runs on the vector layer: each column is an independent IIR, so lanes run across columns and perform the scalar operations in the scalar order without a fused multiply-add, and the output rounding uses the same exact round-half-away as the other filters. The horizontal recursion stays scalar (it is serial along each row). Every output row notes its backend, and the output is bit-identical to the scalar recursion, checked over widths 1-640 and three sigmas.

- **Convolve nodes: vector rows for the 3x3 clamp route.** `filter.convolve` had vector rows only for the sharpen kernel, so the default Gaussian and the box, Laplacian and emboss kernels ran scalar on every SIMD build. A generic 3x3 integer row now runs on the vector layer: f32 lanes hold every partial sum exactly (the route requires the sums below 2^24), the quotient truncates like the i32 division, and the result is clamped as before. Packed and YUYV luma use it on the decoded ring, and native luma and YUYV read their taps in place. `filter.convolve_f32` on YUYV reads its taps in place too (even bytes of each pair) instead of the scalar rows. Outputs are unchanged; the new kernels are tested against the scalar rows over widths 0-69, 257 and 1000 and the kernels the node uses.

- **x86 box blur: radius-1 vertical pass on SSE2.** The 3x3 box blur's vertical pass had NEON and portable-simd rows but no x86 row, so x86 builds ran it as scalar code and reported `ScalarSpecialized`. A new SSE2 row computes `(sum + 4) / 9` with the same exact `((sum + 4) * 7282) >> 16` as the scalar and NEON rows; outputs are unchanged, and the native luma route now reports `X86Sse2`.
- **Backend coverage check: per-axis policy.** `backend_coverage` reads `docs/backend-coverage-policy.csv` at test time and reports a scalar or unreported node as `by-policy` on an axis when the policy marks its operation inapplicable there for that input format; the policy reason is printed per node. `SCALAR_BY_DESIGN` keeps the axis-independent cases. `scripts/simd-coverage.sh` labels the cells and lists the reasons. The portable-simd, x86 and neon checks go from 90, 34 and 42 holes to 22, 20 and 23.

- **Adaptive thresholds: public-API reference test.** The adaptive mean and radius-1..=14 Gaussian thresholds are checked against a direct reference of their window rule over radii 1-15, widths 1-64 and the 639-1281 edges, heights at `1`, `2`, `2r+1`, `2r+2` and `40`, both polarities, offsets 0/3/7, and native and YUYV luma. An ignored test records a `u64` overflow in the generic Gaussian scalar rows at radius 15.

- **NEON radius-3 run kernels: no column-sum reads past the row.** The radius-3 runs and dark/bright run kernels built their window sums from loads that reached two column sums past the row end at some widths (`(width - 6) % 16` of 0 or 1). They now take the sums from seven unaligned loads per window, reading `x - 3 ..= x + 18`; outputs are unchanged.

- **NEON radius-3 bitmask kernels: no column-sum reads past the row.** The radius-3 bitmask rows (`bitmask_shrn`, stride 1 inverted and the generic 16-pixel block) had the same three-load window as the run kernels and now use the seven-load sums.

- **NEON radius-3 offset-5 row kernel: no column-sum reads past the row.** `adaptive_mean_radius3_offset5_threshold_row_u16` (and the `offset_threshold_row_u16` wrapper that routes to it) now uses the seven-load window sums too.

- **NEON radius-3 Gaussian row kernel: no source reads past the row.** `adaptive_gaussian_radius3_offset5_threshold_row_u16` loaded 16 source bytes where its loop only keeps eight in the row; it now loads eight.

- **Adaptive Gaussian threshold: exact at radii 15 to 63.** The generic Gaussian rows summed their window in `u64`, which overflows from radius 15 (a debug-build panic, silent wrap in release). Radii up to 14 are unchanged; larger radii sum in five 64-bit limbs with exact binomial weights. The reference test now covers radii 1 to 63 and offsets 0, 3, 7, 9 and 12.

- **NEON add/sub row kernels: no reads or writes past the row.** The radius-5 and box add/sub kernels loaded and stored column sums up to ten columns past the block they computed, so some widths read or wrote past the row end. Their vector loops now stop where every block ends inside the row; the scalar tail finishes the row as before.

- **NEON box row kernels: no column-sum reads past the row.** The box mask, compact and bitmask kernels at radius 4 to 7 loaded up to 32 column sums per block, past the row end at some widths. Loads past the row now read zeros for the missing entries, so outputs are unchanged.

- **Row kernels: guard-page bounds harness.** Test-only sweep (Unix) that runs every NEON and x86 row threshold wrapper over widths 1-300 and 640/1280 with buffers ending at a `PROT_NONE` page, and can dump per-case output digests for before/after checks.
- **Standalone names.** The bench bins and CM5 scripts no longer carry built-in
  board data paths or hosts: `color_space_mask_timing` takes `--root` or
  `EIDOS_STILLS_ROOT`, `detector_manager` takes `--base` or `CM5_BASE`, and the
  CM5 scripts take `CM5_ROOT`, `CM5_VIDEO_RAW` and `EIDOS_AARCH64_HOST`, each
  reporting a usage error when unset. Docs use `<board-data-root>` and
  `<report>.md` placeholders. `scripts/check-standalone-names.sh` (run by
  `scripts/ci.sh` and the lint job) fails if a downstream app, board or product
  name returns. The `package-surface` job is gone: Eidos is consumed as a git
  dependency and no crate is published, so packaging is not checked.
- **Faster CI.** Test and dev builds carry no debug info and test builds no
  thin local LTO (warm test steps 1101 s against 1303 s with it); the Rayon
  row tests and the inlined-intrinsics check run as their own jobs; and
  `scripts/check-nostd.sh` takes optional sections so its parts can run at
  the same time (no arguments runs everything, as before). Two Daedalus tests
  run their independent cases on threads. Local replica: about 26 minutes
  against 76 on the same cores; every former step still runs.
- **Tracked detector: cheaper frame change cue, outputs unchanged.** The change
  cue (`FrameChangeCue`), which runs on every frame, reads each native luma
  row as a slice instead of pixel by pixel. It was about 20 us a frame of the
  tracked detector's full-search cost on the host, the bulk of its overhead
  over the bare full pipeline. The change measures, plans and detections are
  byte-identical (`--dump-detections` compared on the recorded test video).

- **Tracked detector: a lower threshold offset in the tracked windows.**
  The tracked windows (tracked passes and recovery) threshold with
  `window_threshold_offset` (default 3, was the mask stage's 7); full search
  keeps the mask stage's offset. On the recorded test video (reference v4,
  N = 8, `--loss-full-after 0 --margin-growth-misses 6`) this finds more real
  low-contrast tags on tracked frames. Full-search frames also search the
  tracks whose sightings are window-offset only, at the window offset, when
  `full_window_pass` is on (opt-in: about a quarter more cost on a
  full-search frame on the host). A held track whose tracked window gives no
  detection is retried at the mask offset (recovery) before it is missed, so
  a tag full search finds is not lost to the lower offset. Full search itself
  is unchanged. `full_window_pass` is a detector option; the Daedalus group
  has no port for it. `TrackingOverrides` and the tracked group expose both ports;
  `window_threshold_offset = 7` with `full_window_pass = false` reproduces
  the former behaviour. The `--track-check` guarantee changed: tracked
  detections must be exact detections of a full search on their frame,
  full-search detections of held tags must not be lost on tracked frames,
  and extra detections are counted, not failures.
- **Quick backend coverage check for nodes.** `scripts/simd-coverage.sh`
  runs every Daedalus catalog node once per input in the `simd`, `x86` and
  (under qemu) `neon` builds and prints which backend each one actually ran,
  marking nodes that ran scalar or noted no pixels as holes. It warns by
  default; `STRICT=1` (or `EIDOS_BACKEND_COVERAGE_STRICT=1` on the test)
  fails on holes. The test is `crates/daedalus/tests/backend_coverage.rs`.
- **Examples: `eidos_detect_image` builds again.** `eidos-examples` enables the `aruco`, `detectors`, `temporal` and `io` features of `eidos` in its own dependency (the workspace entry keeps `default-features = false`), so `cargo build -p eidos-examples --bin eidos_detect_image --release --features csv,rayon` no longer fails on unresolved `eidos::aruco`, `draw` and `io` imports.
- **Daedalus:** locked to Daedalus `dev` 11753ba (the worker pool is warmed when it is created for Parallel and Adaptive runs, and adaptive dispatch overhead is measured from the busiest thread; plugin ABI 9 unchanged). No Eidos code change.
- **Daedalus:** locked to Daedalus `dev` 66659f7 (smaller `#[node]` expansions; plugin ABI 9 unchanged). No Eidos code change.
- **FastEdge 36h11: acceptance guards against false detections.** The 36h11
  path of `LiveFastedgeDetector` now rejects a quad whose mean side is over a
  quarter of the shorter frame side, a quad whose border does not stand out
  from its quiet zone or whose interior is flat, and any decode over 60% of
  the dictionary's correction limit (3 of 5 bits, as the staged detector's
  error-correction gate). On the recorded test video the detections go from
  4527 to 3534, the detections that match no reference tag from 991 to 7, and
  the reference tags found from 3536 to 3527 of 4092. The 16h5 path is
  unchanged; its webcam stills give the same detections as before.

- **Full search: faster mask rows and run-quad gather, outputs unchanged.**
  The radius-3 adaptive threshold cuts its runs without a branch per pixel
  in every build: the portable route thresholds 0/1 bytes in a vectorisable
  loop and packs them into 64-bit words (the default build's mask is about
  3.4 times faster on the host, 9.6 M to 2.6 M instructions a frame), and
  the x86 and NEON kernels finish each row with an overlapping block, so
  only the edge columns are left to scalar code. The NEON kernel packs its
  masks with pairwise adds and builds its window sums from unaligned loads,
  which also stops it reading up to two column sums past the row. The run
  quad search gates only each set's first run, points runs at their roots
  while gathering the traced ones and paints them by words (quads 213 to
  185 µs on the host). Detections, losses and every frame's candidate quads
  are byte-identical (`docs/stage-timing.md`).

- **Tracked detector template: tracking settings.** `TrackedDetectorTemplate`
  gains `tracking: TrackingOverrides`, one optional field per tracking port
  of the tracked group (`max_missed_frames`, `margin_growth_misses`,
  `loss_search`, `loss_full_search_after`, `loss_escalation_change`, the
  window margins, the change cue and the rest; `None` keeps the default), so
  a tracked graph's settings come from the template rather than hand-set
  constant inputs. `TrackingOverrides::PORTS` lists them; a test checks they
  are every tracking port. Code building the template with a struct literal
  adds `tracking: TrackingOverrides::default()` (or uses `..new(..)`).
- **Daedalus: the tracked groups as stage nodes.** `eidos:detectors.aruco_tracked`
  and `eidos:detectors.apriltag_tracked` no longer expand into the one
  `detectors.tracked_detect` node but into stage nodes, so every stage has
  its own node telemetry: `detectors.track_plan` (the change cue and the
  tracker's plan; it owns the tracker and hands it on as
  `eidos:track_state`), `aruco.mask_prep_runs` and `aruco.quads_from_runs`
  (full searches only), `detectors.track_windows` (the window search,
  `eidos:track_windows` in), `aruco.decode`, `aruco.validate`,
  `aruco.refine`, `detectors.track_loss` (recovery windows or a same-frame
  full search, through a second window search and chain) and
  `detectors.track_update`. Same group ids, input, outputs and config
  ports; the group reports exactly what `detectors.tracked_detect`
  reports, frame by frame (`tests/tracked_stages.rs` on every loss policy,
  and all 2042 frames of the 36h11 test recording), and makes no per-frame
  allocation in Eidos code. `detectors.tracked_detect` stays registered.
  `eidos_detectors::aruco` gains the stage pieces both use
  (`TrackWindowSearch`, `merge_new_detections`, `mark_unreadable_tracks`,
  `tracked_pairs`, `TrackedDetections`, `TrackedDetectionsMut`).
  Migration: changing a stage port of a tracked group now rebuilds only that
  stage and keeps the tracks (only the tracking ports, `pyramid_level` and
  `downscale_missing` drop them). Full and tracked groups can share one
  graph since Daedalus `dev` c927136 (locked here), which schedules node
  instances along the edges and keys their state per instance. On
  the host the stage nodes cost about 7 µs more graph overhead per frame
  than the single node (`aruco_graph_overhead --graph tracked`, new).
- **Daedalus: `shareable` stages.** The ArUco stage nodes
  (`aruco.mask_prep`, `.mask_prep_runs`, `.quads`, `.quads_from_runs`,
  `.decode`, `.validate`, `.refine`, `.pose`, `.multi_tag_pose`) and
  `detectors.track_windows` are `#[node(shareable)]`, so
  `ExecutionDomain::load_shared` runs what flat detector graphs on one
  camera compute alike once (mask prep and quads for two dictionaries). The
  tracker's stages and `tracked_detect` are not shareable.

- **Tag tracking: change-gated loss escalation.** A blind miss now brings
  on its full search only on a frame whose change measure reaches
  `loss_escalation_change` (12, new in `TagTrackerConfig` and the
  Daedalus tracked groups): on a still frame a lost tag cannot have left
  its window, and its dormant window keeps looking. On the 36h11 test
  recording this drops about three quarters of the track-loss full
  searches and dominates the former default at every N: 3012 → 3019,
  2988 → 2989 and 2966 → 2974 reference tags at N = 4 / 8 / 16, for 2%,
  6% and 9% less cost per frame, guarantees held. `aruco_video_staged
  --track` gains `--loss-escalation-change` and prints the effective
  full-search interval (`docs/stage-timing.md`).

- **Daedalus:** locked to Daedalus `dev` c927136 (node instances scheduled along the edges, and their state, resources and metrics kept per instance; plan metadata lists node indices; plugin ABI 9 unchanged), after 66659f7 (smaller `#[node]` expansions).
- **Tag tracking: reference score, miss breakdown and dormant tracks.**
  `aruco_video_staged --track --reference CSV` scores the tracked output
  against the reference tags like full search, and splits the tags
  tracking misses into new-tag latency, brief appearances (1–2 frames in
  full search) and other, against full search and against the reference
  (`--track-misses OUT.csv` lists them). On the 36h11 test recording the
  latency misses turned out to be tags full search itself lost for a few
  frames, coming back where they were. A missed track now stays dormant
  for `max_missed_frames` (12, was 2) with its window held
  (`margin_growth_misses`, `prediction_horizon_frames`, both 3, in
  `TagTrackerConfig` and the Daedalus tracked groups), recovery escalates
  to a full search once per loss, and the reference score at N = 4 / 8 /
  16 goes from 2981 / 2927 / 2811 to 3012 / 2988 / 2966 of 3149 (full
  search: 3034) for 5–21% more cost per frame; the guarantees hold
  (`docs/stage-timing.md`).

- **Tag tracking: staged track-loss recovery.** `LossSearch::Recover`, the
  new default, replaces the full search after every missed track: the
  missed track is re-searched the same frame in a widened window
  (`recovery_margin_scale`), the other tracks keeping theirs; it keeps the
  widened window, growing per miss; a full search follows only after
  `loss_full_search_after` (1) blind misses, where a miss with an
  undecodable candidate quad at the prediction is not blind (full search
  fails on the same quad); and a missed track leaving the frame ends at
  once (`end_tracks_leaving_frame`). `TagTracker::fill_recovery_rois`,
  `mark_unreadable`, `leaving_frame`, `TagTrack::blind`,
  `TrackUpdate::left_frame`, `TrackedFrameReport::{recovery_pass,
  recovery_rois, recovered, unreadable}`; the Daedalus tracked groups gain
  `recovery_margin_scale`, `loss_full_search_after`,
  `end_tracks_leaving_frame` and the `recover` value of `loss_search`. On
  the 36h11 test recording, against full search on every frame, the guarantees hold
  (0 extra, identical corners, no miss, new tags within N − 1, every motion
  regime) with 22–38% fewer full searches and a 12–17% lower mean cost per
  frame on the host at N = 4 / 8 / 16 (16–25% with K = 2;
  `docs/stage-timing.md`). `aruco_video_staged --track` reports recovery
  frames and takes `--loss-search recover`, `--recovery-scale`,
  `--loss-full-after` and `--end-leaving`.

- **Fisheye-aware tag pose and camera pose from known tags:** tag pose now
  goes through the camera's lens model. Before, `TagPoseEstimator`
  undistorted the corners with five fixed-point steps (more than 0.1 off in
  normalized units at 70 degrees off axis on a fisheye lens) and decomposed
  a homography, with no refinement and one of the two planar poses picked
  blindly; on synthetic fisheye corners its median rotation error was 0.8
  degrees noise-free and 24 degrees at 0.5 px noise.
  - `eidos-calibration`: `lens` (each model's Jacobian, `undistort_norm`
    and `unproject_pixel` solved by Newton's method to convergence,
    `project_camera_point_with_jacobian`), `pnp` (`solve_square_pnp`: both
    IPPE poses of a square from its unprojected corners, each refined by
    Levenberg-Marquardt against the corners in the distorted image through
    the same model, reported with their errors and the ambiguity ratio;
    `refine_pose_lm` with L2, Huber or Cauchy loss), and `tag_map`
    (`KnownTagPoses` of `KnownTag { id, side, reference_from_tag }`,
    `MultiTagPoseSolver`: one camera pose in the caller's reference frame
    from every seen known tag, with outlier tags and per-tag poses;
    optional `CameraExtrinsics { rig_from_camera }` add the rig's pose,
    `flu_from_optical` converts a forward-left-up camera convention).
    `CameraCalibration::status` is `Uncalibrated` without positive, finite
    focal lengths, and the solvers then report that instead of solving;
    `CalibrationStatus::ImageSizeMismatch` marks a camera for another image
    size.
  - `distort_norm_fisheye` reads `k4` for the `theta^8` term; it read `p1`.
  - `eidos-aruco`: `TagPoseEstimator` solves through `solve_square_pnp`
    (pinhole and fisheye), gains `with_refine` and `apply_solutions_into`
    (`TagPoseSolutions`: status, both poses, errors, ambiguity), and errors
    on an uncalibrated camera in `apply` / `apply_refined_into`.
    `MultiTagPoseEstimator` solves the camera pose from detections. Neither
    allocates per frame once warmed up (`tests/pose_allocations.rs`).
  - `eidos-daedalus`: the camera is one structured input,
    `eidos:camera_calibration` (`types::CameraCalibration`: lens model,
    intrinsics, distortion, image size), on `aruco.pose` and
    `aruco.multi_tag_pose`, replacing the scalar camera ports (`fx`, `fy`,
    `cx`, `cy`, `lens`, `k1` to `k6`, `p1`, `p2`, which are gone from the
    node configs). Without it the nodes report `uncalibrated` and solve
    nothing. `aruco.pose` gains `refine_iterations` and a `solutions`
    output (`eidos:tag_pose_solutions`). New `aruco.multi_tag_pose` node:
    `known_tags` (`eidos:known_tag_poses`), `camera`, `extrinsics`
    (`eidos:camera_extrinsics`, `{rig_from_camera}`) in, `camera_pose`
    (`eidos:multi_tag_pose`) out. Templates: `DetectorTemplate` and
    `TrackedDetectorTemplate` gain `multi_tag_pose:
    Option<MultiTagPoseTemplate>` and `camera: CameraInput`; the camera and
    extrinsics are `StructuredInput`s, a graph constant or a held host
    input (`camera`, `extrinsics`). `DetectorTemplate` is no longer `Copy`.
  - Accuracy against synthetic ground truth and OpenCV 5.0
    (`crates/calibration/examples/pnp_opencv_compare.rs`,
    `tools/opencv_pose_reference.cpp`, `docs/pose.md`): exact on
    noise-free corners for both lenses; with noise, Eidos matches
    `solvePnP(SOLVEPNP_IPPE_SQUARE)` + `solvePnPRefineLM` to 1e-5 degrees
    on the pinhole camera, and on the fisheye camera, where OpenCV refines
    in undistorted coordinates, it picks the wrong planar pose as often or
    less often. Host time per call: 7 to 11 us per tag (both poses
    refined), about 200 to 300 us for an eight-tag camera pose.
  - The multi-tag pose API briefly on main (853aa0d45–624cab4c3) is replaced by known tag poses → camera pose in the reference frame, with an optional rig extrinsic.

- **Tag tracking (tracked ArUco/AprilTag detection):** most frames of a
  stream no longer need a whole-frame search.
  `eidos_detectors::aruco::TrackedTagDetector` runs the staged chain on the
  whole frame on a schedule and, in between, only in windows around tags it
  tracks; `eidos_temporal::TagTracker` holds the capacity-bounded track
  table (constant-velocity prediction in image space) and plans each frame:
  full search on the first frame, every N frames (`full_search_every`),
  after a missed track (next frame, or the same frame again), on a cheap
  global change cue (`FrameChangeCue`) and on request. Windows are
  thresholded in place (`LumaRows::window`,
  `AdaptiveMeanThreshold::apply_compact_runs_roi_with_polarity`,
  `ArucoMaskPrep::apply_runs_roi_into`) and only quads clear of the window
  band are kept, so every tracked detection is the full-search one with
  bit-identical corners. On the 36h11 test recording, against full search on every
  frame: 0 extra detections, 0 corner error, no tracked tag missed, new tags
  found within N − 1 frames, for N = 4, 8, 16, in every motion regime
  (slow, medium and fast tag motion up to 133 px/frame); on the host a tracked frame
  costs about 13% of a full search and the mean per frame 37% at N = 8
  (`docs/stage-timing.md`). No per-frame allocation, also as tracks start
  and end. `aruco_video_staged --track --full-every N[,N...]` measures it
  (`--track-check` enforces the criteria; `--regime-px` sets the motion
  regimes it reports per). Daedalus: the
  `eidos:detectors.tracked_detect` node (track state in node state) behind the
  groups `eidos:detectors.aruco_tracked` and
  `eidos:detectors.apriltag_tracked`, with the detector group's ports plus
  `full_search_every`, `roi_margin*`, `max_tracks`, `max_missed_frames`,
  `loss_search`, `change_threshold` and an on-demand `full_search`;
  `templates::SearchMode` and `detector_group_graph_for` pick full or
  tracked, and `tracked_detector_graph(TrackedDetectorTemplate)` takes the
  same tag pose and multi-tag pose tails as `DetectorTemplate` (`docs/daedalus.md`).

- **Styx and Daedalus:** locked to Styx `dev` e27c690 and Daedalus `dev`
  c77c6ce, which moves `daedalus:frame` to v2 (v1 and v2 refuse each other)
  and halves Daedalus's per-tick cost.
  Eidos's nodes take `&FrameLease` and read planes through Eidos's own frame
  access, so nothing in Eidos changes beyond the lock; rebuild any
  `eidos-daedalus-plugin` leaf against this lock. `aruco_graph_overhead`
  rotates which graph runs first after the bare stages, so the cache state
  they leave falls on each graph equally.
- **ArUco/AprilTag quad stage on busy frames:** the run quad search and the
  NEON radius-3 mask kernel do less work per run, border step and contour
  point, with byte-identical candidate quads, runs and detections. Run gates
  and the gathering of traced runs are branch-free; the union-find joins a
  run to a root once and finds roots in two reads in the common case; the
  tracer reads its window as three two-byte loads, chain-compresses without
  a branch per step and walks out of line; Douglas-Peucker's extreme search
  vectorises, its chord scan runs in select lanes, and the hull fallback no
  longer divides per point or scans the contour per corner; the radius-3
  kernel emits 64 pixels' runs at once. On the CM5 (Cortex-A76, one thread,
  recorded test video) the pipeline goes from 0.96 / 1.20–1.24 ms (p50 / p99) to
  0.81–0.82 / 0.98–1.01 ms, quads from 0.48–0.49 / 0.67–0.71 to 0.38–0.39 /
  0.52–0.55 and mask from 0.36 / 0.40–0.43 to 0.31–0.32 / 0.35
  (`docs/stage-timing.md`). New bench tooling: `aruco_video_staged --quads`
  dumps every frame's candidate quads, and `aruco_quads_replay` times the
  quad search alone on stored runs (per-frame minima over interleaved
  passes, with a checksum of the quads).
- **Toolchain and dependencies:** Rust 1.99.0, pinned in
  `rust-toolchain.toml` (with the AArch64 Linux and bare-metal no_std
  targets); `rust-version` is 1.99. Every dependency is on its newest
  release, among them minifb 0.29, sha2 0.11, spin 0.12 and wide 1.7.1
  (still an exact pin; the portable SIMD backend uses its renamed
  `shuffle`, `shuffle_zeroing` and `select`, with unchanged outputs).
  Daedalus `dev` (b6be6d4, still 3.0.0) and Styx `dev` share one
  `daedalus-rs`. `eidos-daedalus-plugin` is rebuilt for plugin ABI 9,
  and `eidos-daedalus` registers its crate build (`crate_build`, from a
  build script), so a mismatched plugin build names the features that
  differ.
- **Stage timing (opt-in, `stage-timing` features):** sub-step timers of
  every ArUco/AprilTag stage, behind one umbrella feature per crate
  (`eidos-mask`, `eidos-contour`, `eidos-aruco`, `eidos-detectors`,
  `eidos-daedalus`, `eidos-daedalus-plugin`, `eidos`, `eidos-benches`),
  reusing `threshold-substage-timing` and `run-quads-substage-timing`. Mask
  prep reports box sums, threshold and run building
  (`ArucoMaskPrep::last_substage_ns`; `AdaptiveMeanThresholdDiagnostics`
  gains `runs_ns` and `threshold_runs_fused`); the run quad search adds
  Douglas-Peucker and the hull fallback to its phases
  (`RunQuadsSubstageNs::douglas_peucker`, `hull_fallback`; `extract` is now
  the rest of extraction); decode (`DecodeQuadsReport::substage_ns`:
  sample, Otsu, bit match, weak refine, emit) and refinement
  (`CornerRefineReport::substage_ns`: edges, fit, intersect, corners, sample
  loads) are new. Without the features the timers compile to nothing
  (zero-sized `eidos_core::stage_timing::NoLapClock`) and every output is
  byte-identical. `eidos_core::stage_timing` holds the clocks (raw
  `CLOCK_MONOTONIC` ns, `instant_ns`, `monotonic_ns`), the join key
  (`FrameKey`: sequence number and sensor timestamp from the `FrameLease`
  metadata), `ScratchUse` and `CopyStats`; `eidos_aruco::stage_record` the
  per-frame record (`FrameStageRecord`, JSONL v1, `docs/stage-timing.md`).
  `run-quads-substage-timing` no longer needs `std`. New non-allocating
  accessors: `AdaptiveMeanThreshold::scratch_bytes`,
  `ArucoMaskPrep::scratch_bytes`, `CandidateQuadFinder::runs_scratch_capacity_bytes`,
  `CompactRunImage::used_bytes`.
- **`aruco_video_staged --stage-detail OUT.jsonl`:** per-frame stage records
  (stage and sub-step times, plane bytes read and written, scratch in use,
  scratch capacity and growth events, the software pyramid copy) keyed by
  sequence number and timestamp, and a p50/p99 summary; `--fps F` stamps
  stream-relative timestamps. The bench's frames now carry their index as
  sequence number (native backend metadata); its other outputs are
  unchanged.
- **Daedalus node telemetry:** with `eidos-daedalus/stage-timing` the ArUco
  stage nodes record their stage records as custom node metrics
  (`eidos.stage` Json, `eidos.<stage>.<sub-step>` durations, byte counts,
  `eidos.copies`/`eidos.copy_bytes` for a pyramid level a mask node
  downscales itself). The stage node functions take the
  `ExecutionContext`; their ports are unchanged.
- **`aruco_graph_overhead` (`eidos-benches`, feature `graph`):** the
  detector node group and the per-stage template in Daedalus host graphs
  over a raw video, against the bare stages, from Daedalus's frame-path
  probe (`HostGraph::last_frame_tick`): push, tick split into inject,
  inputs, adapters, handlers, node io, drain and dispatch, take, graph
  overhead, queue wait, runtime copies and shared clones, and with
  `alloc-probe` runtime/node/host allocations; detections checked against
  the bare chain on every frame.
- **`eidos_daedalus::export_eidos_plugin!()`:** exports `EidosPlugin` with
  the Styx frames dependency from a `cdylib`, so a product's leaf plugin
  crate is one macro call; `eidos-daedalus-plugin` is now that call.
  `docs/daedalus.md` documents the leaf-crate template (forwarding
  `simd`/`neon`/`x86`) and the same-cargo-build rule.

- **Behaviour change, ArUco/AprilTag corner order (all callers of the
  decoders):** every detection now reports its corners in marker order,
  the ArUco/AprilTag and OpenCV convention: corner 0 is the marker's own
  top-left corner, then top-right, bottom-right and bottom-left, clockwise
  on screen, whatever the marker's rotation in the image. Before,
  `QuadDetectionDecoder` (all of `apply`, `apply_into`,
  `apply_subpixel_into`, serial and rayon) and `aruco.decode_bit_grids`
  reported the candidate quad's corner order, which starts wherever the
  contour trace began, together with the decoded rotation relative to it;
  nothing in the staged chain applied that rotation, so corner 0 of the
  integer quad, the sub-pixel corners, the refined corners and the poses
  moved between physical corners from frame to frame (235 of 3258
  consecutive same-id pairs on the 36h11 test recording; the decoded rotation
  itself was right in every frame). Now the decoders make each quad
  clockwise (`clockwise_corners`, `clockwise_quad`: hole contours come
  counter-clockwise from the quad search, and a counter-clockwise reading
  is the mirror image), decode, and apply the rotation once
  (`marker_order`) to the integer and sub-pixel corners alike. **The
  reported `rotation` is now always 0** for decoder outputs, since it is
  relative to the reported corners: callers that reordered corners with
  `RefinedQuad::marker_order(rotation)` or their own `rotation` shift get
  the same result as before (the identity now); callers that used the
  corners as reported now get marker order instead of the quad's order.
  `MarkerValidator`, `CornerRefiner` and `TagPoseEstimator` keep the order
  they are given; the Daedalus `Detections`/`RefinedCorners` outputs follow.
  The low-level `QuadDecoder`/`DecodedMarker` rotation is unchanged (relative
  to the grid as sampled). Which tags are detected does not change: 3034 of
  3149 found and 497 unmatched on the recorded test video, identical corners up to
  order, 0 false positives on the replay sets (whose truth corners now
  match at shift 0 for every detection), the negative fixture rejected.
  Counter-clockwise candidates now sample the right way round, which adds
  13 weak-decode retries over the video's 2042 frames (no new decodes).
  `aruco_video_staged` reports `corner_order` shift counts of tracked tags
  (and fails above `--max-order-shifts N`); unit, pipeline (integer,
  sub-pixel, weak refine, hull fallback, both mask routes) and Daedalus
  graph tests check the order on markers drawn at many rotations.

- `daedalus-rs` 3.0.0 (Daedalus `dev`, tag `v3.0.0`, locked at e7e88fc),
  with the same spec as Styx's; Styx `dev` is locked at 3ab3707, its own
  Daedalus 3.0.0 bump, so both share one `daedalus-rs`. `eidos-daedalus` needed no source changes: the 3.0 API was already
  in the `dev` commit it tracked. `eidos-daedalus-plugin` is rebuilt for
  plugin ABI 8; `install_into` now returns the `InstallPath`, and the
  library needs `InstallPath::RustAbi` (the stable path carries no Rust
  types, so neither `FrameLease` nor the hand-off types), which means
  building it in the host's own `cargo build`. The dylib load test checks
  that path; `docs/daedalus.md` and the README say so, and their snippets
  ask for `daedalus-rs` 3.
- **Default change, AprilTag 36h11:** the dictionary's `max_correction_bits`
  is 5 (was 0), what its 11-bit minimum distance allows (a test checks the
  distance), so decode corrects up to 5 bits and validation's
  `error_correction_percent` (60) allows 3. Every other dictionary is
  unchanged. On a 2042-frame 1280x800 recorded test video (half-size runs route)
  the staged chain finds 2654 of the 3149 reference tags instead of 2129;
  composited replay sets and the monitor-widget negative stay at 0 false
  positives.
- **Default change, decode:** `QuadDecodePolicy` has `refine_weak` (true in
  `ADAPTIVE`, false in `POINT_128`): a quad whose Otsu-grid decode needs
  more corrections than validation allows, or misses the dictionary by one
  bit more than the decoder corrects (dictionaries with at least 2
  correction bits), and whose sampled border is mostly dark
  (`WEAK_REFINE_MAX_BRIGHT_BORDER_PERCENT`), has its corners refined with
  `CornerRefinerConfig::DEFAULT` and is decoded again; the better decode is
  kept (`QuadDetectionDecoder::with_weak_decode_refine`, report counts
  `weak_refine_count`, `weak_refine_improved_count`). About 0.1 retries per
  frame on the recorded test video. `DecodeParams`, `DetectorParams` and the
  Daedalus `DecodeConfig` gain the matching `refine_weak` port.
- **Default change, run-based quad search:** `ContourCandidateQuadFinderConfig`
  (and `CandidateQuadFinderConfig`, the Daedalus `QuadConfig`) has
  `solid_max_side` (default 12): `apply_runs_quads_into` /
  `apply_runs_into` skip foreground components that enclose no hole once
  their larger bounding-box side reaches it. Holes come exactly from the
  run graph (`links - runs + 1`) during union-find. A marker's dark border
  encloses its bright cells; the skipped components are background
  texture. On the 36h11 test recording this drops two thirds of the traced
  contours, the run-route quad stage is about 35 % faster, and the
  detections are unchanged (also on the composited replay sets); the
  run route's quads are now a subset of the byte-mask route's, which is
  unchanged. `solid_max_side = 0` restores the old equality.
- **Default change, quad extraction (both routes):**
  `ContourQuadExtractionConfig::hull_fallback_min_side` (off by default
  there) and `ContourCandidateQuadFinderConfig::dp_hull_fallback_min_side`
  (default 16; Daedalus `QuadConfig::hull_fallback_min_side`): a contour at
  least that large whose Douglas-Peucker approximation has five to eight
  vertices is approximated again on the convex hull of those vertices, and
  a convex four-point result (in the contour's winding) becomes a
  candidate. Markers whose white margin touches a dark background keep
  their quad: on the recorded test video 3034 of the 3149 reference tags are found
  (was 2865), the 497 detections the reference lacks are real tags on
  inspection, and the replay sets and negatives stay at 0 false positives.
  About 7 more candidate quads per frame.
- The run-based border trace keeps a linear bit position, reads its 3x3
  window without branches and takes each step from a per-pitch table;
  `farthest_point_pair` (Douglas-Peucker's start split) tracks its extremes
  with selects; `polygon_perimeter` no longer divides per point; the
  Douglas-Peucker quad scratch no longer copies the contour; the indexed
  36h11 correction search scans contiguous keys and only looks up an id for
  a decode. Outputs are unchanged.
- `ContourCandidateQuadRunsReport::substage_ns` (`RunQuadsSubstageNs`):
  per-phase times of the run-based quad search (union-find, bounds,
  painting, tracing, quad extraction), filled with the new opt-in
  `run-quads-substage-timing` feature of eidos-contour (and eidos-benches),
  zero otherwise.
- `QuadDecoder` searches corrections of dictionaries with at least 2
  correction bits and 256 codes (36h11 now) with a multi-index table
  instead of scanning every code: the same decodes, about a fifth of the
  comparisons. A miss farther than `max_correction_bits + 1` reports a
  lower bound as its best distance.
- **Default change, decode:** `QuadDecodePolicy::require_dark_border` (true
  in `ADAPTIVE`, false in `POINT_128`; also on `DecodeParams`,
  `DetectorParams` and the Daedalus `DecodeConfig`): with the Otsu grid
  sampler a quad whose border reads more than `MAX_BRIGHT_BORDER_PERCENT`
  (50 %) bright at its Otsu level is rejected before the dictionary lookup,
  as the new `DecodeReject::BorderNotDark` (counted in
  `DecodeQuadsReport::border_reject_count`). Validation rejects such
  decodes anyway; on the recorded test video and the replay sets the detections
  are unchanged and about 40 % of the candidates stop there.
- Decode samples grid cells away from the frame edge without clamping, and
  Otsu's split is found with a counting sort; the same values, about a
  quarter of the decode time.
- NEON: the radius-3 adaptive-mean run kernel builds its seven-wide window
  sums from shared pair sums and folds the rounding half into one
  multiply-accumulate per pixel side (18 instead of 24 sum operations and 2
  instead of 8 for the scaled pixel per 16 pixels); the same runs.
- Sub-pixel corners between the stages: `rescale_quads_subpixel` maps
  quads found on a pyramid level to the full frame on their pixel-edge
  outline (`SUBPIXEL_QUAD_EDGE_OFFSET`, 0.5 level pixels outward) with the
  level's pixel centres (`x -> (x + 0.5) * scale - 0.5`), instead of the
  integer `x -> 2x`, which leaves small markers about 1.5 px inside their
  border. `QuadDetectionDecoder::apply_subpixel_into`
  (`DecodeSubpixelQuadsArgs`), `MarkerValidator::apply_subpixel_into`
  (`MarkerValidateSubpixelArgs`) and `CornerRefiner::apply_corners_into`
  (`CornerRefineCornersArgs`) take and pass on `RefinedCorners`; integer
  corners given as sub-pixel ones produce the integer stages' outputs. With
  them the recorded test video finds 2865 reference tags (and 327 real tags the
  reference misses; see `aruco_video_staged`).
- **Default change, Daedalus ArUco graph:** `eidos:quads` and
  `eidos:detections` (`types::Quads`, `types::Detections`) carry the
  sub-pixel corners (`subpixel`, empty when unknown); the quad nodes fill
  them (`QuadConfig::subpixel`, default true), decode samples at them and
  validation and refinement start from them. Detections and refined corners
  of the templates change accordingly; `subpixel = false` restores the
  integer chain.

- The op crates build without `std`, as `no_std` + `alloc`: eidos-core,
  -frame, -scratch, -sampling, -filter, -color, -geometry, -mask, -contour,
  -draw, -motion, -calibration and the `eidos` facade (see
  `docs/portability.md`). An application provides a global allocator and a
  panic handler, nothing else; a platform clock for stage timings and
  `critical-section` (targets without compare-and-swap) are optional. With
  `std` (default) builds and outputs are unchanged. Without it SIMD is
  chosen at compile time, environment knobs take their defaults, and the
  ops built on transcendental math (gamma, log, bilateral, recursive
  Gaussian, gradient orientation, Lab) can differ by one level. Proven on
  `thumbv7em-none-eabihf`, `aarch64-unknown-none` (linked images) and
  `riscv32imc-unknown-none-elf` (with `critical-section`) by
  `scripts/check-nostd.sh` and the `eidos-nostd-smoke` crate.
- New features: `std` on every crate above (in `default`); `aruco` on
  `eidos-draw` (marker and tag-pose drawing; in `default`, implies `std`);
  `aruco`, `detectors`, `temporal` and `io` on the facade (all in
  `default`, each implies `std`). `--no-default-features` now also drops
  `std` (and, on the facade, those four namespaces): a build that turned
  the defaults off to choose SIMD features adds `std` (and the namespaces
  it uses) back, e.g. `--no-default-features --features
  std,aruco,detectors,temporal,io,simd`. `rayon` implies `std`.
- `eidos_frame::frame_in_region` / `mask_in_region` (with
  `region_frame_bytes`) build an op's output over caller memory (a
  writable Styx `MemoryRegion`), which the op writes in place, with or
  without `std`; `validate_writable` accepts such frames. `eidos_core`
  re-exports `MemoryRegion` and `RegionHooks`.
- `eidos_core::math::Float` is Styx's float shim (`styx_core::math`), and
  eidos-core no longer depends on `libm` itself. `eidos_core::sync` adds
  `Weak`, every atomic width, `AtomicPtr`, `fence` and `compiler_fence`.
  Styx `styx-core-rs` 0bee9e4: region frames over writable memory are
  mutable, shared views are read-only. Styx 425eb87: `may_alias` compares
  region frames' memory, so ops take region frames next to owned ones (the
  smoke set reads its region source directly); the tests' host-memory
  backings report theirs (`ExternalBacking::host_spans`).
- `eidos-test-fixtures` builds without `std` (feature `std`, in `default`),
  so the op crates' host tests run their `no_std` paths;
  `install_test_clock` makes stage timings tick there.
- The draw overlays' Rayon test frames are large enough to clear the
  bandwidth-bound row gate, so on x86 it compares Rayon rows with serial
  rows again (it expected Rayon where the gate kept three-byte frames
  serial); CI runs the row-parallel tests with `rayon`.

- Added the optional `daedalus` feature of the `eidos` facade
  (`eidos-daedalus`, plus the `eidos-daedalus-plugin` cdylib): the ArUco and
  AprilTag stages, the detector node groups and 43 filter, colour, geometry,
  mask and motion ops as Daedalus nodes, with typed config ports, stable
  hand-off type keys and graph templates (see `docs/daedalus.md`).
- `daedalus-rs` now follows Styx's spec (`branch = "dev"`). The ArUco node
  configs derive Daedalus's `NodeConfig` and their enums `DaedalusTypeExpr`;
  `aruco.pose` takes `refined_corners` as an optional input and falls back to
  the decoded corners, so a pose template no longer adds refinement; the
  plugin declares its `styx.frames` dependency and the cdylib links Styx's
  frame plugin.
- Added the operation catalog (`eidos_core::catalog`): every op crate lists
  its operations (`<crate>::catalog::operations()`) with typed ports,
  parameters derived from its config structs (`#[derive(OpParams)]`,
  `#[derive(ParamEnum)]` in `eidos-macros`, replacing the unused
  `eidos_operation_metadata!`), format paths and a uniform constructor.
  `eidos-daedalus` generates its op nodes from it: 142 generated nodes now
  (every Eidos operation except the hand-written ArUco stages and detector
  and three planner-only ids), replacing the 43 `op_nodes!` rows; their ids
  are unchanged. Config enums of the generated nodes are inline enum ports
  (the `eidos:border`, `eidos:edge_operator`, ... type keys are gone), and
  `filter.bilateral`'s `disc` port is now `spatial_support`
  (`square`/`disc`). `CvOperationId` gains `ArucoMarkerValidator` and
  `ArucoCornerRefiner`.
- Difference of Gaussians, Laplacian of Gaussian, the fast guided filter,
  the tile contrast ops, the row-ring and window-statistics thresholds
  (Sauvola, Niblack) and `eidos-scratch`'s joined region names no longer
  allocate per call once warm; outputs are unchanged.

## [1.0.0] - 2026-04-19

- Established the Eidos workspace baseline.
- Added standardized docs, testing, CI, linting, and helper scripts.
- Added `scripts/repo-clean.sh` as the pre-commit cleanup and verification entrypoint.
