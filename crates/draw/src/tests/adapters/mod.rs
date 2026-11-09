use super::*;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

#[cfg(feature = "aruco")]
use eidos_aruco::{ArucoDetection2d, ArucoDetections};
use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DevicePose, DistortionCoefficients, LensModel, Rotation3,
    Translation3,
};
use eidos_contour::Contours;
use eidos_mask::{Component, Components};
use eidos_motion::{FlowVector, MotionPoint, SparseFlowObservation, SparseFlowStatus};

#[test]
fn contour_drawer_consumes_structured_contours() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    let contours = Contours {
        items: vec![eidos_contour::Contour {
            points: vec![
                PointI { x: 0, y: 0 },
                PointI { x: 2, y: 0 },
                PointI { x: 2, y: 2 },
            ],
        }],
    };

    ContourDrawer::new(Rgba8::GREEN, DrawConfig::default())
        .apply(ContourDrawArgs {
            frame: &mut frame,
            contours: &contours,
        })
        .expect("contours");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[0, 255, 0]);
    assert_eq!(&plane.data()[6..9], &[0, 255, 0]);
    assert_eq!(&plane.data()[24..27], &[0, 255, 0]);
}

#[test]
fn contour_drawer_draws_expected_luma_polyline_pixels() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::R8)
    .build()
    .expect("frame");
    let contours = Contours {
        items: vec![eidos_contour::Contour {
            points: vec![
                PointI { x: 0, y: 1 },
                PointI { x: 3, y: 1 },
                PointI { x: 3, y: 3 },
            ],
        }],
    };

    ContourDrawer::new(
        Rgba8 {
            r: 255,
            g: 255,
            b: 255,
            a: 255,
        },
        DrawConfig::default(),
    )
    .apply(ContourDrawArgs {
        frame: &mut frame,
        contours: &contours,
    })
    .expect("contours");

    let plane = frame.planes().pop().expect("plane");
    let expected = [
        0, 0, 0, 0, //
        255, 255, 255, 255, //
        0, 0, 0, 255, //
        0, 0, 0, 255,
    ];
    assert_eq!(plane.data(), &expected);
}

#[cfg(feature = "aruco")]
#[test]
fn detection_drawer_does_not_mutate_detection_structs() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    let detections = ArucoDetections {
        items: vec![ArucoDetection2d {
            id: 7,
            rotation: 0,
            hamming_distance: 0,
            quad: eidos_aruco::ArucoQuad {
                corners: [
                    PointI { x: 0, y: 0 },
                    PointI { x: 2, y: 0 },
                    PointI { x: 2, y: 2 },
                    PointI { x: 0, y: 2 },
                ],
            },
        }],
    };
    let before = detections.clone();

    DetectionDrawer::new(Rgba8::BLUE, DrawConfig::default())
        .apply(DetectionDrawArgs {
            frame: &mut frame,
            detections: &detections,
        })
        .expect("detections");

    assert_eq!(detections, before);
    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 255]);
    assert_eq!(&plane.data()[24..27], &[0, 0, 255]);
}

#[cfg(feature = "aruco")]
#[test]
fn detection_drawer_draws_full_quad_edges_without_filling_center() {
    crate::accel::conform_scalar(&["eidos.draw.draw_detections"], || {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .format(FixtureFormat::Rgb3)
        .build()
        .expect("frame");
        let detections = ArucoDetections {
            items: vec![ArucoDetection2d {
                id: 9,
                rotation: 0,
                hamming_distance: 0,
                quad: eidos_aruco::ArucoQuad {
                    corners: [
                        PointI { x: 0, y: 0 },
                        PointI { x: 3, y: 0 },
                        PointI { x: 3, y: 3 },
                        PointI { x: 0, y: 3 },
                    ],
                },
            }],
        };

        DetectionDrawer::new(Rgba8::BLUE, DrawConfig::default())
            .apply(DetectionDrawArgs {
                frame: &mut frame,
                detections: &detections,
            })
            .expect("detections");

        let plane = frame.planes().pop().expect("plane");
        for y in 0..4 {
            for x in 0..4 {
                let offset = ((y * 4 + x) * 3) as usize;
                let pixel = &plane.data()[offset..offset + 3];
                if x == 0 || x == 3 || y == 0 || y == 3 {
                    assert_eq!(pixel, &[0, 0, 255], "edge pixel ({x}, {y})");
                } else {
                    assert_eq!(pixel, &[0, 0, 0], "center pixel ({x}, {y})");
                }
            }
        }
    });
}

#[test]
fn component_label_drawer_draws_bounds_and_returns_labels() {
    crate::accel::conform_scalar(&["eidos.draw.draw_component_labels"], || {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 5,
            height: 4,
        })
        .format(FixtureFormat::Rgb3)
        .build()
        .expect("frame");
        let components = Components {
            items: vec![Component {
                label: 7,
                area: 6,
                min_x: 1,
                min_y: 1,
                max_x: 3,
                max_y: 3,
            }],
        };

        let labels = ComponentLabelDrawer::new(
            ComponentLabelStyle {
                bounds_color: Rgba8::RED,
                ..ComponentLabelStyle::default()
            },
            DrawConfig::default(),
        )
        .apply(ComponentLabelDrawArgs {
            frame: &mut frame,
            components: &components,
        })
        .expect("components");

        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].text, "#7 6px");
        assert_eq!(labels[0].position, PointI { x: 1, y: 1 });
        assert_eq!(labels[0].anchor, TextAnchor::BottomLeft);

        let plane = frame.planes().pop().expect("plane");
        assert_eq!(&plane.data()[18..21], &[255, 0, 0]);
        assert_eq!(&plane.data()[24..27], &[255, 0, 0]);
        assert_eq!(&plane.data()[48..51], &[255, 0, 0]);
        assert_eq!(&plane.data()[36..39], &[0, 0, 0]);
    });
}

#[test]
fn component_labels_can_hide_area() {
    let components = Components {
        items: vec![Component {
            label: 2,
            area: 10,
            min_x: 4,
            min_y: 5,
            max_x: 6,
            max_y: 8,
        }],
    };
    let drawer = ComponentLabelDrawer::new(
        ComponentLabelStyle {
            show_area: false,
            ..ComponentLabelStyle::default()
        },
        DrawConfig::default(),
    );

    let labels = drawer.component_labels(&components);
    let mut reused_labels = Vec::with_capacity(4);
    drawer.component_labels_into(&components, &mut reused_labels);
    let mut reused_primitives = Vec::with_capacity(4);
    drawer.component_primitives_into(&components, &mut reused_primitives);

    assert_eq!(labels[0].text, "#2");
    assert_eq!(labels[0].position, PointI { x: 4, y: 5 });
    assert_eq!(reused_labels, labels);
    assert!(reused_labels.capacity() >= 4);
    assert_eq!(reused_primitives, drawer.component_primitives(&components));
    assert!(reused_primitives.capacity() >= 4);
}

#[test]
fn draw_adapter_reuse_helpers_clear_outputs_for_empty_inputs() {
    let components = Components::default();
    let component_drawer =
        ComponentLabelDrawer::new(ComponentLabelStyle::default(), DrawConfig::default());
    let mut labels = vec![LabelText {
        text: "stale".to_owned(),
        position: PointI { x: 9, y: 9 },
        anchor: TextAnchor::TopLeft,
        style: TextStyle::default(),
    }];
    let labels_capacity = labels.capacity();
    let mut component_primitives = vec![DrawPrimitive::Rect {
        rect: RectI {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        },
        color: Rgba8::RED,
        filled: false,
    }];
    let component_capacity = component_primitives.capacity();

    component_drawer.component_labels_into(&components, &mut labels);
    component_drawer.component_primitives_into(&components, &mut component_primitives);

    assert!(labels.is_empty());
    assert!(labels.capacity() >= labels_capacity);
    assert!(component_primitives.is_empty());
    assert!(component_primitives.capacity() >= component_capacity);

    let flow_drawer = FlowVectorDrawer::new(FlowVectorStyle::default(), DrawConfig::default());
    let mut flow_primitives = vec![DrawPrimitive::Arrow {
        start: PointI { x: 0, y: 0 },
        end: PointI { x: 1, y: 1 },
        color: Rgba8::GREEN,
        head_len: 1,
    }];
    let flow_capacity = flow_primitives.capacity();

    flow_drawer.observation_primitives_into(&[], &mut flow_primitives);

    assert!(flow_primitives.is_empty());
    assert!(flow_primitives.capacity() >= flow_capacity);
}

#[test]
fn pose_axes_drawer_projects_pose_axes_to_arrows() {
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(10.0, 10.0, 2.0, 2.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 0,
        lens_model: LensModel::Pinhole,
    };
    let pose = DevicePose {
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 10.0,
        },
        rotation: Rotation3 {
            roll: 0.0,
            pitch: 0.0,
            yaw: 0.0,
        },
    };

    let drawer = PoseAxesDrawer::new(
        PoseAxesStyle {
            axis_length: 1.0,
            head_len: 0,
            ..PoseAxesStyle::default()
        },
        DrawConfig::default(),
    );
    let primitives = drawer.axes_primitives(pose, calibration);
    let mut reused_primitives = Vec::with_capacity(4);
    drawer.axes_primitives_into(pose, calibration, &mut reused_primitives);

    assert_eq!(primitives.len(), 3);
    assert_eq!(reused_primitives, primitives);
    assert!(reused_primitives.capacity() >= 4);
    assert_eq!(
        primitives[0],
        DrawPrimitive::Arrow {
            start: PointI { x: 2, y: 2 },
            end: PointI { x: 3, y: 2 },
            color: Rgba8::RED,
            head_len: 0
        }
    );
    assert_eq!(
        primitives[1],
        DrawPrimitive::Arrow {
            start: PointI { x: 2, y: 2 },
            end: PointI { x: 2, y: 3 },
            color: Rgba8::GREEN,
            head_len: 0
        }
    );
}

#[test]
fn pose_axes_drawer_draws_projected_axes() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(10.0, 10.0, 2.0, 2.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 0,
        lens_model: LensModel::Pinhole,
    };
    let pose = DevicePose {
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 10.0,
        },
        rotation: Rotation3 {
            roll: 0.0,
            pitch: 0.0,
            yaw: 0.0,
        },
    };

    PoseAxesDrawer::new(
        PoseAxesStyle {
            axis_length: 1.0,
            head_len: 0,
            ..PoseAxesStyle::default()
        },
        DrawConfig::default(),
    )
    .apply(PoseAxesDrawArgs {
        frame: &mut frame,
        pose,
        calibration,
    })
    .expect("pose axes");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[36..39], &[0, 0, 255]);
    assert_eq!(&plane.data()[39..42], &[255, 0, 0]);
    assert_eq!(&plane.data()[51..54], &[0, 255, 0]);
}

#[test]
fn flow_vector_drawer_converts_tracked_observations_to_arrows() {
    let observations = [
        SparseFlowObservation {
            flow: FlowVector {
                start: MotionPoint { x: 1.0, y: 1.0 },
                end: MotionPoint { x: 3.0, y: 1.0 },
                dx: 2.0,
                dy: 0.0,
            },
            status: SparseFlowStatus::Tracked,
            error: 0.1,
        },
        SparseFlowObservation {
            flow: FlowVector {
                start: MotionPoint { x: 2.0, y: 2.0 },
                end: MotionPoint { x: 4.0, y: 2.0 },
                dx: 2.0,
                dy: 0.0,
            },
            status: SparseFlowStatus::LowTexture,
            error: 1.0,
        },
    ];

    let drawer = FlowVectorDrawer::new(
        FlowVectorStyle {
            scale: 2.0,
            head_len: 0,
            ..FlowVectorStyle::default()
        },
        DrawConfig::default(),
    );
    let primitives = drawer.observation_primitives(&observations);
    let mut reused_primitives = Vec::with_capacity(4);
    drawer.observation_primitives_into(&observations, &mut reused_primitives);

    assert_eq!(reused_primitives, primitives);
    assert!(reused_primitives.capacity() >= 4);
    assert_eq!(
        primitives,
        vec![DrawPrimitive::Arrow {
            start: PointI { x: 1, y: 1 },
            end: PointI { x: 5, y: 1 },
            color: Rgba8::GREEN,
            head_len: 0,
        }]
    );
}

#[test]
fn flow_vector_drawer_can_show_rejected_observations() {
    let observations = [SparseFlowObservation {
        flow: FlowVector {
            start: MotionPoint { x: 1.0, y: 1.0 },
            end: MotionPoint { x: 2.0, y: 1.0 },
            dx: 1.0,
            dy: 0.0,
        },
        status: SparseFlowStatus::NotConverged,
        error: 9.0,
    }];

    let primitives = FlowVectorDrawer::new(
        FlowVectorStyle {
            draw_rejected: true,
            head_len: 0,
            ..FlowVectorStyle::default()
        },
        DrawConfig::default(),
    )
    .observation_primitives(&observations);

    assert_eq!(
        primitives,
        vec![DrawPrimitive::Arrow {
            start: PointI { x: 1, y: 1 },
            end: PointI { x: 2, y: 1 },
            color: Rgba8::RED,
            head_len: 0,
        }]
    );
}

/// A sloped vector takes the backend stroke runs: the Bresenham pixels are
/// the tracked colour and every other pixel is untouched.
#[test]
fn flow_vector_drawer_draws_sloped_vectors() {
    let (width, height) = (9usize, 5usize);
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    let observations = [SparseFlowObservation {
        flow: FlowVector {
            start: MotionPoint { x: 0.0, y: 0.0 },
            end: MotionPoint { x: 8.0, y: 4.0 },
            dx: 8.0,
            dy: 4.0,
        },
        status: SparseFlowStatus::Tracked,
        error: 0.0,
    }];
    let style = FlowVectorStyle {
        head_len: 0,
        ..FlowVectorStyle::default()
    };
    FlowVectorDrawer::new(style, DrawConfig::default())
        .apply(FlowVectorDrawArgs {
            frame: &mut frame,
            observations: &observations,
        })
        .expect("flow");
    let plane = frame.planes().pop().expect("plane");
    let c = style.tracked_color;
    // The Bresenham walk from (0, 0) to (8, 4).
    let (mut px, mut py, dx, dy) = (0i32, 0i32, 8i32, -4i32);
    let mut err = dx + dy;
    let mut line = vec![(0, 0)];
    while (px, py) != (8, 4) {
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            px += 1;
        }
        if e2 <= dx {
            err += dx;
            py += 1;
        }
        line.push((px, py));
    }
    for y in 0..height {
        for x in 0..width {
            let on_line = line.contains(&(x as i32, y as i32));
            let at = y * plane.stride() + x * 3;
            let want = if on_line { [c.r, c.g, c.b] } else { [0, 0, 0] };
            assert_eq!(&plane.data()[at..at + 3], &want, "({x}, {y})");
        }
    }
}

#[test]
fn flow_vector_drawer_draws_tracked_vectors() {
    crate::accel::conform_scalar(&["eidos.draw.draw_flow_vectors"], || {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 5,
            height: 3,
        })
        .format(FixtureFormat::Rgb3)
        .build()
        .expect("frame");
        let observations = [SparseFlowObservation {
            flow: FlowVector {
                start: MotionPoint { x: 0.0, y: 1.0 },
                end: MotionPoint { x: 4.0, y: 1.0 },
                dx: 4.0,
                dy: 0.0,
            },
            status: SparseFlowStatus::Tracked,
            error: 0.0,
        }];

        FlowVectorDrawer::new(
            FlowVectorStyle {
                head_len: 0,
                ..FlowVectorStyle::default()
            },
            DrawConfig::default(),
        )
        .apply(FlowVectorDrawArgs {
            frame: &mut frame,
            observations: &observations,
        })
        .expect("flow");

        let plane = frame.planes().pop().expect("plane");
        assert_eq!(&plane.data()[15..18], &[0, 255, 0]);
        assert_eq!(&plane.data()[27..30], &[0, 255, 0]);
        assert_eq!(&plane.data()[0..3], &[0, 0, 0]);
    });
}
