//! Real `no_std` ArUco / AprilTag detector smoke pipeline:
//! synthesizes bordered fiducial marker frames and runs both
//! [`eidos_detectors::aruco::ArucoDetector`] (`Aruco4x4_50`) and
//! [`eidos_detectors::aruco::TrackedTagDetector`] (`AprilTag36h11`, full-search
//! frame followed by a tracked ROI frame) completely without `std`.

use alloc::vec;

use eidos_aruco::{
    ArucoDetections, ArucoDictionary, ArucoMaskPrepConfig, BitGrid, CandidateQuadFinderConfig,
    CornerRefiner, MarkerValidationConfig, MarkerValidator, QuadDecodePolicy, QuadDetectionDecoder,
    SUBPIXEL_QUAD_EDGE_OFFSET,
    dictionaries::{DICT_4X4_50, DICT_APRILTAG_36H11},
};
use eidos_core::{EidosResult, FourCc, FrameLease};
use eidos_detectors::aruco::{
    ArucoDetector, ArucoDetectorConfig, TrackedTagConfig, TrackedTagDetector, TrackedTagOutput,
    TrackedTagStages,
};
use eidos_frame::from_bytes;

pub const WIDTH: u32 = 160;
pub const HEIGHT: u32 = 120;

/// Summary returned from [`run_aruco_smoke`] so both the bare-metal binary
/// (`black_box`) and host `no_std` tests confirm real detections.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArucoSmokeSummary {
    pub aruco_id: Option<u32>,
    pub tracked_full_id: Option<u32>,
    pub tracked_roi_id: Option<u32>,
    pub frame1_was_tracked: bool,
    pub frame1_level_pixels: u64,
    pub frame2_relock_hits: usize,
    pub frame2_level_pixels: u64,
    #[cfg(feature = "aruco-pose")]
    pub pose_z_mm: Option<i32>,
    #[cfg(feature = "aruco-pose-f32")]
    pub pose_f32_z_mm: Option<i32>,
    #[cfg(feature = "aruco-pose-f32")]
    pub pose_f32_axes: Option<[(f32, f32); 4]>,
    #[cfg(feature = "aruco-pose-f32")]
    pub pose_f32_cube: Option<[(f32, f32); 8]>,
    #[cfg(feature = "aruco-pose-f32")]
    pub multitag_f32_z_mm: Option<i32>,
    #[cfg(feature = "aruco-pose-f32")]
    pub multicam_f32_z_mm: Option<i32>,
    #[cfg(feature = "aruco-pose-f32")]
    pub ray_plane_x_mm: Option<i32>,
}

/// Renders a crisp synthetic `WIDTH x HEIGHT` `R8` frame containing a single
/// bordered fiducial marker centered at `(origin_x, origin_y)` with `cell_px`
/// pixels per cell.
pub fn render_synthetic_tag(
    dict: &'static ArucoDictionary,
    id: u32,
    origin_x: usize,
    origin_y: usize,
    cell_px: usize,
) -> EidosResult<FrameLease> {
    let grid = BitGrid::from_marker(dict, id, 0).expect("valid marker id");
    let total_cells = usize::from(dict.marker_size) + 2;
    let w = WIDTH as usize;
    let h = HEIGHT as usize;
    let mut pixels = vec![240u8; w * h];

    for cy in 0..total_cells {
        for cx in 0..total_cells {
            let is_border = cx == 0 || cy == 0 || cx + 1 == total_cells || cy + 1 == total_cells;
            let white = !is_border && grid.bit(cx - 1, cy - 1);
            let value = if white { 240u8 } else { 16u8 };
            for py in 0..cell_px {
                let y = origin_y + cy * cell_px + py;
                if y >= h {
                    continue;
                }
                let row = y * w;
                for px in 0..cell_px {
                    let x = origin_x + cx * cell_px + px;
                    if x < w {
                        pixels[row + x] = value;
                    }
                }
            }
        }
    }

    from_bytes(FourCc::R8, WIDTH, HEIGHT, &pixels)
}

/// Runs both [`ArucoDetector`] (`Aruco4x4_50`, ID 7) and [`TrackedTagDetector`]
/// (`AprilTag36h11`, ID 3, full search on frame 0 + tracked ROI on frame 1) in
/// `no_std` + `alloc`.
pub fn run_aruco_smoke() -> EidosResult<ArucoSmokeSummary> {
    // 1. Single-frame ArucoDetector on Aruco4x4_50 (exercises the zero-LUT
    //    no_std 4x4 Hamming-1 fallback and direct static dictionary reference
    //    so LTO dead-strips unused dictionary tables from `.rodata`).
    let dict4 = &DICT_4X4_50;
    let aruco_frame = render_synthetic_tag(dict4, 7, 50, 30, 10)?;
    let mut aruco_det = ArucoDetector::new_with_dictionary(
        dict4,
        ArucoDetectorConfig {
            dictionary: dict4.kind,
            max_correction_bits: dict4.max_correction_bits,
            mask: ArucoMaskPrepConfig::default(),
            quads: CandidateQuadFinderConfig::default(),
            decode: QuadDecodePolicy::ADAPTIVE,
        },
    );
    let mut aruco_out = ArucoDetections::default();
    aruco_det.apply_into(&aruco_frame, &mut aruco_out)?;
    let aruco_id = aruco_out.items.first().map(|d| d.id);

    // 2. TrackedTagDetector on AprilTag36h11 across two frames (frame 0 full
    //    search, frame 1 slight shift -> tracked ROI pass).
    let dict36 = &DICT_APRILTAG_36H11;
    let frame0 = render_synthetic_tag(dict36, 3, 40, 20, 10)?;
    let frame1 = render_synthetic_tag(dict36, 3, 42, 21, 10)?;
    let mut tracked = TrackedTagDetector::new(
        TrackedTagStages {
            mask: ArucoMaskPrepConfig::default(),
            quads: CandidateQuadFinderConfig::default(),
            decoder: QuadDetectionDecoder::new_with_policy(
                dict36,
                dict36.max_correction_bits,
                QuadDecodePolicy {
                    validation: None,
                    ..QuadDecodePolicy::ADAPTIVE
                },
            ),
            validator: MarkerValidator::new(dict36, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::default(),
            edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
        },
        TrackedTagConfig::default(),
    );
    let mut tracked_out = TrackedTagOutput::default();
    let _rep0 = tracked.apply_frame_into(&frame0, &mut tracked_out)?;
    let tracked_full_id = tracked_out.validated.kept.items.first().map(|d| d.id);

    let rep1 = tracked.apply_frame_into(&frame1, &mut tracked_out)?;
    let tracked_roi_id = tracked_out.validated.kept.items.first().map(|d| d.id);

    // Frame 2: enable direct corner-relock on the locked track so bare-metal
    // footprint and symbol audits exercise the direct-relock path too.
    let mut tracked = tracked.with_direct_relock(true);
    let rep2 = tracked.apply_frame_into(&frame1, &mut tracked_out)?;

    // Frame 3: exercise incremental band-sliced discovery in bare-metal ELF.
    let mut tracked = tracked.with_discovery_slices(4);
    let _rep3 = tracked.apply_frame_into(&frame1, &mut tracked_out)?;

    #[cfg(feature = "aruco-pose")]
    let pose_z_mm = tracked_out
        .validated
        .kept
        .items
        .first()
        .zip(tracked_out.refined.items.first())
        .and_then(|(det, quad)| {
            let cal = eidos_calibration::CameraCalibration {
                intrinsics: eidos_calibration::CameraIntrinsics::new(180.0, 180.0, 80.0, 60.0),
                distortion: eidos_calibration::DistortionCoefficients::default(),
                undistort_iters: 5,
                lens_model: eidos_calibration::LensModel::Pinhole,
            };
            let sol = eidos_aruco::estimate_tag_pose_solution(
                det.id,
                quad.corners,
                &cal,
                0.16,
                eidos_aruco::PnpRefineConfig::FAST,
            )?;
            Some((sol.solution.best.camera_from_object.translation.z * 1000.0) as i32)
        });

    #[cfg(feature = "aruco-pose-f32")]
    let (
        pose_f32_z_mm,
        pose_f32_axes,
        pose_f32_cube,
        multitag_f32_z_mm,
        multicam_f32_z_mm,
        ray_plane_x_mm,
    ) = {
        let cal = eidos_aruco::CameraCalibrationF32::pinhole(180.0, 180.0, 80.0, 60.0);
        let mut batch = alloc::vec::Vec::new();
        let _ = eidos_aruco::estimate_tag_poses_f32_with_executor(
            &tracked_out.validated.kept,
            Some(&tracked_out.refined),
            &cal,
            0.16,
            &eidos_core::InlineExecutor,
            &mut batch,
        );
        let (mt_z, mc_z, ray_x) = batch
            .first()
            .and_then(|sol| {
                let prep = eidos_aruco::PreparedCameraF32::new(&cal)?;
                let id_se3 = eidos_aruco::Se3F32 {
                    rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    translation: [0.0, 0.0, 0.0],
                };
                let fp = eidos_aruco::TagFieldPoseF32 {
                    tag_id: sol.id as u16,
                    tag_size_m: 0.16,
                    field_from_tag: id_se3,
                };
                let obs = [eidos_aruco::TagFieldObservationF32 {
                    field_pose: fp,
                    corners: sol.corners,
                }];
                let mt = eidos_aruco::estimate_multitag_pose_f32(
                    &obs,
                    &prep,
                    &eidos_aruco::MultiTagConfigF32::DEFAULT,
                )?;
                let cams = [eidos_aruco::CameraExtrinsicF32 {
                    camera_id: 0,
                    robot_from_camera: id_se3,
                    camera: prep,
                }];
                let mc_obs = [eidos_aruco::MultiCamTagObservationF32 {
                    camera_id: 0,
                    field_pose: fp,
                    corners: sol.corners,
                }];
                let mc = eidos_aruco::estimate_multicam_field_pose_f32(
                    &cams,
                    &mc_obs,
                    &eidos_aruco::MultiCamConfigF32::DEFAULT,
                )?;
                let mut pose_tracker = eidos_aruco::TemporalTagPoseTrackerF32::<4>::new(
                    eidos_aruco::TemporalTagPoseConfigF32::AR_ZERO_LAG,
                );
                pose_tracker.begin_frame();
                let (tracked_pose, _) = pose_tracker.update(sol.id, &sol.solution, 1.0 / 60.0);
                pose_tracker.begin_frame();
                let _ = pose_tracker.update(sol.id, &sol.solution, 1.0 / 60.0);
                let mut coplanar_out = [sol.solution.best; 2];
                let coplanar = eidos_aruco::disambiguate_coplanar_tag_poses_f32(
                    &batch,
                    None,
                    &eidos_aruco::CoplanarDisambiguationConfigF32::DEFAULT,
                    &mut coplanar_out,
                );
                let _refined_orientations = eidos_aruco::refine_coplanar_tag_orientations_f32(
                    &mut coplanar_out[..coplanar.count],
                    coplanar.consensus_normal,
                    0.90,
                );
                let board_layout = eidos_aruco::GridBoardLayoutF32::new(2, 2, sol.id, 0.16, 0.04);
                let board_obs = [eidos_aruco::BoardTagObservationF32 {
                    tag_id: sol.id,
                    corners: sol.corners,
                }];
                let _board_pose = eidos_aruco::estimate_grid_board_pose_from_detections_f32(
                    &board_layout,
                    &tracked_out.validated.kept,
                    Some(&tracked_out.refined),
                    &prep,
                    &eidos_aruco::MultiTagConfigF32::DEFAULT,
                );
                let mut board_tracker = eidos_aruco::TemporalGridBoardPoseTrackerF32::new(
                    board_layout,
                    eidos_aruco::TemporalBoardPoseConfigF32::DEFAULT,
                );
                let _ = board_tracker.update(&board_obs, &prep, 1.0 / 60.0);
                let _ = board_tracker.update(&board_obs, &prep, 1.0 / 60.0);
                let _focal_est = eidos_aruco::estimate_pinhole_focal_from_detections_f32(
                    &tracked_out.validated.kept,
                    Some(&tracked_out.refined),
                    80.0,
                    60.0,
                );
                let mut online_focal = eidos_aruco::OnlineFocalEstimatorF32::<8>::new(80.0, 60.0);
                let _ = online_focal.push_square(&sol.corners);
                let _ = online_focal.check_sanity(180.0, 0.20);
                let intr = eidos_aruco::PinholeIntrinsicsF32::new(180.0, 180.0, 80.0, 60.0);
                let dist = eidos_aruco::CameraDistortionF32::new(-0.35, 0.12, 0.002, -0.001, 0.0);
                let _d_pt = eidos_aruco::distort_point_brown_conrady_f32(
                    sol.corners[0][0],
                    sol.corners[0][1],
                    &intr,
                    &dist,
                );
                let _u_quad = eidos_aruco::undistort_quad_corners_f32(&sol.corners, &intr, &dist);
                let _f_dist = eidos_aruco::estimate_pinhole_focal_from_distorted_squares_f32(
                    &[sol.corners],
                    &intr,
                    &dist,
                );
                let obs_a = [
                    eidos_aruco::PlanarPointObsF32 {
                        object_xy: [-0.08, -0.08],
                        image_uv: sol.corners[0],
                    },
                    eidos_aruco::PlanarPointObsF32 {
                        object_xy: [0.08, -0.08],
                        image_uv: sol.corners[1],
                    },
                    eidos_aruco::PlanarPointObsF32 {
                        object_xy: [0.08, 0.08],
                        image_uv: sol.corners[2],
                    },
                    eidos_aruco::PlanarPointObsF32 {
                        object_xy: [-0.08, 0.08],
                        image_uv: sol.corners[3],
                    },
                ];
                let obs_b = [
                    eidos_aruco::PlanarPointObsF32 {
                        object_xy: [-0.08, -0.08],
                        image_uv: [sol.corners[0][0] + 4.0, sol.corners[0][1] - 2.0],
                    },
                    eidos_aruco::PlanarPointObsF32 {
                        object_xy: [0.08, -0.08],
                        image_uv: [sol.corners[1][0] + 2.0, sol.corners[1][1] + 1.0],
                    },
                    eidos_aruco::PlanarPointObsF32 {
                        object_xy: [0.08, 0.08],
                        image_uv: [sol.corners[2][0] + 3.0, sol.corners[2][1] + 2.0],
                    },
                    eidos_aruco::PlanarPointObsF32 {
                        object_xy: [-0.08, 0.08],
                        image_uv: [sol.corners[3][0] + 5.0, sol.corners[3][1] - 1.0],
                    },
                ];
                let calib_views = [
                    eidos_aruco::BoardViewF32 { points: &obs_a },
                    eidos_aruco::BoardViewF32 { points: &obs_b },
                ];
                let calib_cfg = eidos_aruco::CalibSolveConfigF32::new(WIDTH, HEIGHT);
                let _ = core::hint::black_box(eidos_aruco::calibrate_planar_intrinsics_f32(
                    &calib_views,
                    &calib_cfg,
                ));
                let rigid_tags = [eidos_aruco::RigidBoardTagObsF32::from_center_and_size(
                    [0.0, 0.0],
                    0.16,
                    sol.corners,
                )];
                let _ = core::hint::black_box(eidos_aruco::solve_rigid_board_pose_f32(
                    &rigid_tags,
                    &intr,
                    &eidos_aruco::BoardPoseConfigF32::DEFAULT,
                ));
                let _ = core::hint::black_box(eidos_aruco::solve_rigid_board_pose_distorted_f32(
                    &rigid_tags,
                    &intr,
                    &dist,
                    &eidos_aruco::BoardPoseConfigF32::DEFAULT,
                ));
                let mut filter = eidos_aruco::Se3OneEuroFilterF32::default();
                let _ = filter.update(mt.camera_from_field, 1.0 / 60.0);
                let _ = filter.update(tracked_pose, 1.0 / 60.0);
                let smoothed = filter.update(mc.robot_from_field, 1.0 / 60.0);
                let ray = eidos_aruco::unproject_pixel_ray_f32(
                    &prep,
                    sol.corners[0][0],
                    sol.corners[0][1],
                );
                let plane_hit =
                    eidos_aruco::intersect_ray_plane_f32(&mt.field_from_camera, ray, 0.0);
                Some((
                    (mt.camera_from_field.translation[2] * 1000.0) as i32,
                    (smoothed.translation[2] * 1000.0) as i32,
                    plane_hit.map(|p| (p[0] * 1000.0) as i32),
                ))
            })
            .map_or((None, None, None), |(a, b, c)| (Some(a), Some(b), c));
        batch
            .first()
            .and_then(|sol| {
                let pose = sol.best_tag_pose();
                let axes = eidos_aruco::project_tag_axes_f32(&pose, &cal, 0.08)?;
                let cube = eidos_aruco::project_tag_cube_f32(&pose, &cal, 0.16)?;
                Some(((pose.translation[2] * 1000.0) as i32, axes, cube))
            })
            .map_or((None, None, None, mt_z, mc_z, ray_x), |(z, a, c)| {
                (Some(z), Some(a), Some(c), mt_z, mc_z, ray_x)
            })
    };

    Ok(ArucoSmokeSummary {
        aruco_id,
        tracked_full_id,
        tracked_roi_id,
        frame1_was_tracked: rep1.tracked_pass && rep1.plan.full_search.is_none(),
        frame1_level_pixels: rep1.level_pixels,
        frame2_relock_hits: rep2.direct_relock_hits,
        frame2_level_pixels: rep2.level_pixels,
        #[cfg(feature = "aruco-pose")]
        pose_z_mm,
        #[cfg(feature = "aruco-pose-f32")]
        pose_f32_z_mm,
        #[cfg(feature = "aruco-pose-f32")]
        pose_f32_axes,
        #[cfg(feature = "aruco-pose-f32")]
        pose_f32_cube,
        #[cfg(feature = "aruco-pose-f32")]
        multitag_f32_z_mm,
        #[cfg(feature = "aruco-pose-f32")]
        multicam_f32_z_mm,
        #[cfg(feature = "aruco-pose-f32")]
        ray_plane_x_mm,
    })
}
