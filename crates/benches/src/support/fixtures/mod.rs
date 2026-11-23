use super::*;

fn copy_owned_frame(src: &eidos_core::FrameLease) -> Result<eidos_core::FrameLease, EidosError> {
    let layouts = *src.layouts();
    let span = layouts.span().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "cached fixture layout span overflowed",
    })?;
    let pool: eidos_core::FramePool<()> =
        eidos_core::FramePool::host(1, eidos_core::BufferSize::new(span.max(1), 0))?;
    let mut dst = pool.acquire(eidos_core::FrameEntry::new(
        src.id(),
        src.timestamp_ns(),
        *src.format(),
        layouts,
    ))?;
    src.copy_into(&mut dst)
        .map_err(|_| EidosError::IncompatibleFrames {
            reason: "failed to copy cached fixture frame",
        })?;
    Ok(dst)
}

pub(crate) fn build_frame(
    size: BenchFrameSize,
    fourcc: FourCc,
) -> Result<eidos_core::FrameLease, EidosError> {
    let format =
        fixture_format_for_fourcc(fourcc).ok_or(EidosError::UnsupportedFormat { fourcc })?;
    if !crate::fixture_cache_enabled() {
        return deterministic_frame_fixture(size, format, 0).build();
    }
    // `op_metrics` only: the patterns are generated once per key and every
    // later frame is a copy of the bytes (the same frame, at memcpy cost),
    // so the setup a qemu trace logs stays small next to the op.
    let key = (
        size.width,
        size.height,
        fourcc.to_u32(),
        crate::current_input_fixture(),
    );
    FIXTURE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(frame) = cache.iter().find(|(k, _)| *k == key).map(|(_, f)| f) {
            return copy_owned_frame(frame);
        }
        let frame = deterministic_frame_fixture(size, format, 0).build()?;
        let copy = copy_owned_frame(&frame)?;
        cache.push((key, frame));
        Ok(copy)
    })
}

type FixtureKey = (u32, u32, u32, BenchInputFixture);

thread_local! {
    static FIXTURE_CACHE: std::cell::RefCell<Vec<(FixtureKey, eidos_core::FrameLease)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

pub(crate) fn build_inverted_frame(
    size: BenchFrameSize,
    fourcc: FourCc,
) -> Result<eidos_core::FrameLease, EidosError> {
    let mut frame = build_frame(size, fourcc)?;
    let mut rows = frame.visible_rows_mut(0)?;
    rows.for_each_row_mut(|_, mut row| eidos_frame::invert_mask_row(row.data()));
    Ok(frame)
}

pub(crate) fn build_luma_frame(
    size: BenchFrameSize,
    fourcc: FourCc,
) -> Result<LumaFrame, EidosError> {
    LumaFrame::try_from_frame(build_frame(size, fourcc)?)
}

pub(crate) fn build_edge_frame(
    size: BenchFrameSize,
    fourcc: FourCc,
) -> Result<EdgeFrame, EidosError> {
    EdgeFrame::try_from_frame(build_frame(size, fourcc)?)
}

pub(crate) fn build_mask_frame(
    size: BenchFrameSize,
    fourcc: FourCc,
) -> Result<MaskFrame, EidosError> {
    MaskFrame::try_from_frame(build_frame(size, fourcc)?)
}

pub(crate) fn build_motion_mask(
    size: BenchFrameSize,
    fourcc: FourCc,
) -> Result<MotionMask, EidosError> {
    MotionMask::try_from_frame(build_frame(size, fourcc)?)
}

pub(crate) fn build_heatmap_frame(
    size: BenchFrameSize,
    fourcc: FourCc,
) -> Result<HeatMapFrame, EidosError> {
    HeatMapFrame::try_from_frame(build_frame(size, fourcc)?)
}

pub(crate) fn synthetic_contours(size: BenchFrameSize) -> eidos_contour::Contours {
    let width = size.width.max(8) as i32;
    let height = size.height.max(8) as i32;
    let mut items = Vec::with_capacity(64);
    let step_x = (width / 8).max(4);
    let step_y = (height / 8).max(4);
    for y in 0..8 {
        for x in 0..8 {
            let x0 = x * step_x;
            let y0 = y * step_y;
            let x1 = (x0 + step_x / 2).min(width - 1);
            let y1 = (y0 + step_y / 2).min(height - 1);
            items.push(eidos_contour::Contour {
                points: vec![
                    PointI { x: x0, y: y0 },
                    PointI { x: x1, y: y0 },
                    PointI { x: x1, y: y1 },
                    PointI { x: x0, y: y1 },
                    PointI { x: x0, y: y0 },
                ],
            });
        }
    }
    eidos_contour::Contours { items }
}

pub(crate) fn synthetic_draw_primitives(size: BenchFrameSize) -> Vec<eidos_draw::DrawPrimitive> {
    let w = size.width.max(2) as i32 - 1;
    let h = size.height.max(2) as i32 - 1;
    let color = eidos_core::Rgba8 {
        r: 255,
        g: 255,
        b: 0,
        a: 255,
    };
    vec![
        eidos_draw::DrawPrimitive::Line {
            start: PointI { x: 0, y: 0 },
            end: PointI { x: w, y: h },
            color,
        },
        eidos_draw::DrawPrimitive::Rect {
            rect: RectI {
                x: 1,
                y: 1,
                width: (w / 4).max(1) as u32,
                height: (h / 4).max(1) as u32,
            },
            color,
            filled: false,
        },
        eidos_draw::DrawPrimitive::Rect {
            rect: RectI {
                x: (w / 2).max(1),
                y: (h / 2).max(1),
                width: (w / 5).max(1) as u32,
                height: (h / 5).max(1) as u32,
            },
            color,
            filled: true,
        },
    ]
}

pub(crate) fn synthetic_aruco_quad(size: BenchFrameSize) -> eidos_aruco::ArucoQuad {
    let w = size.width.max(8) as i32;
    let h = size.height.max(8) as i32;
    eidos_aruco::ArucoQuad {
        corners: [
            PointI { x: 1, y: 1 },
            PointI {
                x: (w / 4).max(2),
                y: 1,
            },
            PointI {
                x: (w / 4).max(2),
                y: (h / 4).max(2),
            },
            PointI {
                x: 1,
                y: (h / 4).max(2),
            },
        ],
    }
}

pub(crate) fn synthetic_aruco_detections() -> eidos_aruco::ArucoDetections {
    eidos_aruco::ArucoDetections {
        items: vec![eidos_aruco::ArucoDetection2d {
            id: 1,
            rotation: 0,
            hamming_distance: 0,
            quad: eidos_aruco::ArucoQuad {
                corners: [
                    PointI { x: 10, y: 10 },
                    PointI { x: 50, y: 10 },
                    PointI { x: 50, y: 50 },
                    PointI { x: 10, y: 50 },
                ],
            },
        }],
    }
}

pub(crate) fn synthetic_components() -> Components {
    Components {
        items: vec![Component {
            label: 1,
            area: 1600,
            min_x: 10,
            min_y: 10,
            max_x: 50,
            max_y: 50,
        }],
    }
}

pub(crate) fn synthetic_flow_observations() -> Vec<SparseFlowObservation> {
    vec![SparseFlowObservation {
        flow: FlowVector {
            start: MotionPoint { x: 8.0, y: 8.0 },
            end: MotionPoint { x: 24.0, y: 16.0 },
            dx: 16.0,
            dy: 8.0,
        },
        status: SparseFlowStatus::Tracked,
        error: 0.0,
    }]
}

pub(crate) fn synthetic_calibration(size: BenchFrameSize) -> eidos_calibration::CameraCalibration {
    eidos_calibration::CameraCalibration {
        intrinsics: eidos_calibration::CameraIntrinsics::new(
            size.width.max(1) as f64,
            size.height.max(1) as f64,
            size.width as f64 * 0.5,
            size.height as f64 * 0.5,
        ),
        distortion: eidos_calibration::DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: eidos_calibration::LensModel::Pinhole,
    }
}

pub(crate) fn synthetic_device_pose() -> eidos_calibration::DevicePose {
    eidos_calibration::DevicePose {
        translation: eidos_calibration::Translation3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        rotation: eidos_calibration::Rotation3 {
            roll: 0.0,
            pitch: 0.0,
            yaw: 0.0,
        },
    }
}

pub(crate) fn synthetic_calibration_points() -> (
    Vec<eidos_calibration::Point3>,
    Vec<eidos_calibration::PixelCoordinate>,
) {
    (
        vec![
            eidos_calibration::Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            eidos_calibration::Point3 {
                x: 1.0,
                y: 0.0,
                z: 1.0,
            },
            eidos_calibration::Point3 {
                x: 0.0,
                y: 1.0,
                z: 1.0,
            },
            eidos_calibration::Point3 {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            },
        ],
        vec![
            eidos_calibration::PixelCoordinate { u: 10.0, v: 20.0 },
            eidos_calibration::PixelCoordinate { u: 110.0, v: 20.0 },
            eidos_calibration::PixelCoordinate { u: 10.0, v: 120.0 },
            eidos_calibration::PixelCoordinate { u: 110.0, v: 120.0 },
        ],
    )
}

pub(crate) fn synthetic_planar_pairs() -> Vec<eidos_calibration::CalibrationPointPair> {
    (0..4)
        .map(|i| eidos_calibration::CalibrationPointPair {
            object: eidos_calibration::Point2 {
                x: (i % 2) as f64,
                y: (i / 2) as f64,
            },
            image: eidos_calibration::Point2 {
                x: 10.0 + (i % 2) as f64 * 100.0,
                y: 20.0 + (i / 2) as f64 * 100.0,
            },
        })
        .collect()
}

/// Three planar views of a 4 x 4 grid (25 mm spacing) rendered through the
/// synthetic camera from three poses, enough for `calibrate_camera`.
pub(crate) fn synthetic_calibration_views(
    size: BenchFrameSize,
) -> Vec<eidos_calibration::CalibrationView> {
    let calibration = synthetic_calibration(size);
    let grid: Vec<eidos_calibration::Point2> = (0..16)
        .map(|i| eidos_calibration::Point2 {
            x: (i % 4) as f64 * 0.025,
            y: (i / 4) as f64 * 0.025,
        })
        .collect();
    let poses = [
        (
            eidos_calibration::RodriguesVector {
                x: 0.10,
                y: 0.00,
                z: 0.00,
            },
            eidos_calibration::Translation3 {
                x: -0.03,
                y: -0.03,
                z: 0.50,
            },
        ),
        (
            eidos_calibration::RodriguesVector {
                x: 0.00,
                y: -0.15,
                z: 0.05,
            },
            eidos_calibration::Translation3 {
                x: -0.02,
                y: -0.01,
                z: 0.60,
            },
        ),
        (
            eidos_calibration::RodriguesVector {
                x: 0.12,
                y: 0.08,
                z: -0.10,
            },
            eidos_calibration::Translation3 {
                x: -0.01,
                y: -0.02,
                z: 0.55,
            },
        ),
    ];
    poses
        .into_iter()
        .map(|(rvec, t)| {
            let r = eidos_calibration::rodrigues_to_matrix(rvec).m;
            let points = grid
                .iter()
                .filter_map(|&object| {
                    let cam = eidos_calibration::Point3 {
                        x: r[0][0] * object.x + r[0][1] * object.y + t.x,
                        y: r[1][0] * object.x + r[1][1] * object.y + t.y,
                        z: r[2][0] * object.x + r[2][1] * object.y + t.z,
                    };
                    let px = eidos_calibration::project_camera_point(cam, calibration)?;
                    Some(eidos_calibration::CalibrationPointPair {
                        object,
                        image: eidos_calibration::Point2 { x: px.u, y: px.v },
                    })
                })
                .collect();
            eidos_calibration::CalibrationView::new(points)
        })
        .collect()
}

pub(crate) fn synthetic_observations() -> Vec<eidos_temporal::StructuredObservation> {
    vec![
        eidos_temporal::StructuredObservation::new(
            1,
            vec![eidos_temporal::ObservationPoint { x: 10.0, y: 10.0 }],
        )
        .with_confidence(0.9),
        eidos_temporal::StructuredObservation::new(
            1,
            vec![eidos_temporal::ObservationPoint { x: 12.0, y: 11.0 }],
        )
        .with_confidence(0.9),
    ]
}

pub(crate) fn synthetic_pose_observations() -> Vec<eidos_temporal::PoseObservation> {
    vec![eidos_temporal::PoseObservation {
        id: 1,
        position: [0.0, 0.0, 1.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        confidence: 1.0,
    }]
}

pub(crate) fn missing_runner<T>(crate_name: &str, operation: &str) -> Result<T, EidosError> {
    Err(EidosError::OperationFailed {
        context: "eidos-benches::support_matrix".to_owned(),
        reason: format!("{crate_name} operation `{operation}` has no benchmark runner"),
    })
}
