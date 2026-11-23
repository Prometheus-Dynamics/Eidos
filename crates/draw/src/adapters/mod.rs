use crate::pixels::{DrawRows, DrawTarget, measure_draw};
use crate::{
    ComponentLabelDrawArgs, ComponentLabelDrawer, ComponentLabelStyle, ContourDrawArgs,
    ContourDrawer, DrawConfig, DrawPrimitive, EidosResult, FlowVectorDrawArgs, FlowVectorDrawer,
    FlowVectorStyle, LabelText, PointI, PoseAxesDrawArgs, PoseAxesDrawer, PoseAxesStyle, RectI,
    Rgba8, TextAnchor,
};
#[cfg(feature = "aruco")]
use crate::{DetectionDrawArgs, DetectionDrawer};
use crate::{
    primitive::{RasterTarget, draw_arrow, draw_luma_line},
    raster::{draw_line, draw_rect},
};
#[cfg(feature = "aruco")]
use eidos_aruco::ArucoDetection2d;
use eidos_calibration::{
    CameraCalibration, DevicePose, Point3, Rotation3, Translation3, project_camera_point,
};
use eidos_core::FrameLeaseCompat as _;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind,
    CvRun,
};
use eidos_mask::{Component, Components};
use eidos_motion::{FlowVector, SparseFlowObservation, SparseFlowStatus};

impl ContourDrawer {
    pub fn new(color: Rgba8, config: DrawConfig) -> Self {
        Self {
            color,
            config,
            metrics: CvMetricsState::new(CvOperationId::DrawContours),
        }
    }

    pub fn apply(&mut self, args: ContourDrawArgs<'_>) -> EidosResult<()> {
        let (color, config) = (self.color, self.config);
        measure_draw(&mut self.metrics, args.frame, |target| {
            match target {
                DrawTarget::Packed(rows, channels, width, height) => {
                    for contour in &args.contours.items {
                        for segment in contour.points.windows(2) {
                            draw_line(
                                rows, channels, width, height, segment[0], segment[1], color,
                                config,
                            )?;
                        }
                    }
                }
                DrawTarget::Luma(rows, width, height) => {
                    for contour in &args.contours.items {
                        for segment in contour.points.windows(2) {
                            draw_luma_line(
                                rows, width, height, segment[0], segment[1], color, config,
                            )?;
                        }
                    }
                }
            }
            Ok(())
        })
    }
}

#[cfg(feature = "aruco")]
impl DetectionDrawer {
    pub fn new(color: Rgba8, config: DrawConfig) -> Self {
        Self {
            color,
            config,
            metrics: CvMetricsState::new(CvOperationId::DrawDetections),
        }
    }

    pub fn apply(&mut self, args: DetectionDrawArgs<'_>) -> EidosResult<()> {
        let (color, config) = (self.color, self.config);
        measure_draw(&mut self.metrics, args.frame, |target| {
            match target {
                DrawTarget::Packed(rows, channels, width, height) => {
                    for detection in &args.detections.items {
                        draw_detection_edges(
                            rows, channels, width, height, detection, color, config,
                        )?;
                    }
                }
                DrawTarget::Luma(rows, width, height) => {
                    for detection in &args.detections.items {
                        draw_luma_detection_edges(rows, width, height, detection, color, config)?;
                    }
                }
            }
            Ok(())
        })
    }
}

impl ComponentLabelDrawer {
    pub fn new(style: ComponentLabelStyle, config: DrawConfig) -> Self {
        Self {
            style,
            config,
            metrics: CvMetricsState::new(CvOperationId::DrawComponentLabels),
        }
    }

    pub fn style(&self) -> ComponentLabelStyle {
        self.style
    }

    pub fn component_primitives(&self, components: &Components) -> Vec<DrawPrimitive> {
        let mut primitives = Vec::with_capacity(components.items.len());
        self.component_primitives_into(components, &mut primitives);
        primitives
    }

    pub fn component_primitives_into(
        &self,
        components: &Components,
        primitives: &mut Vec<DrawPrimitive>,
    ) {
        primitives.clear();
        if primitives.capacity() < components.items.len() {
            primitives.reserve(components.items.len());
        }
        primitives.extend(
            components
                .items
                .iter()
                .map(|component| DrawPrimitive::Rect {
                    rect: component_rect(*component),
                    color: self.style.bounds_color,
                    filled: false,
                }),
        );
    }

    pub fn component_labels(&self, components: &Components) -> Vec<LabelText> {
        component_labels(components, self.style)
    }

    pub fn component_labels_into(&self, components: &Components, labels: &mut Vec<LabelText>) {
        component_labels_into(components, self.style, labels);
    }

    /// Draws each component's bounding box and returns the label texts to
    /// draw next to them.
    pub fn apply(&mut self, args: ComponentLabelDrawArgs<'_>) -> EidosResult<Vec<LabelText>> {
        let style = self.style;
        self.draw_bounds(args, |components| component_labels(components, style))
    }

    /// [`Self::apply`] without the label texts: draws the bounding boxes
    /// only, and allocates nothing.
    pub fn apply_bounds(&mut self, args: ComponentLabelDrawArgs<'_>) -> EidosResult<()> {
        self.draw_bounds(args, |_| ())
    }

    fn draw_bounds<R>(
        &mut self,
        args: ComponentLabelDrawArgs<'_>,
        finish: impl FnOnce(&Components) -> R,
    ) -> EidosResult<R> {
        let (style, config) = (self.style, self.config);
        measure_draw(&mut self.metrics, args.frame, |target| {
            match target {
                DrawTarget::Packed(rows, channels, width, height) => {
                    for component in &args.components.items {
                        draw_rect(
                            rows,
                            channels,
                            width,
                            height,
                            component_rect(*component),
                            style.bounds_color,
                            false,
                            config,
                        )?;
                    }
                }
                DrawTarget::Luma(rows, width, height) => {
                    for component in &args.components.items {
                        draw_luma_rect_outline(
                            rows,
                            width,
                            height,
                            component_rect(*component),
                            style.bounds_color,
                            config,
                        )?;
                    }
                }
            }
            Ok(finish(args.components))
        })
    }
}

fn component_labels(components: &Components, style: ComponentLabelStyle) -> Vec<LabelText> {
    let mut labels = Vec::with_capacity(components.items.len());
    component_labels_into(components, style, &mut labels);
    labels
}

fn component_labels_into(
    components: &Components,
    style: ComponentLabelStyle,
    labels: &mut Vec<LabelText>,
) {
    labels.clear();
    if labels.capacity() < components.items.len() {
        labels.reserve(components.items.len());
    }
    labels.extend(
        components
            .items
            .iter()
            .map(|component| component_label(*component, style)),
    );
}

impl PoseAxesDrawer {
    pub fn new(style: PoseAxesStyle, config: DrawConfig) -> Self {
        Self {
            style,
            config,
            metrics: CvMetricsState::new(CvOperationId::DrawPoseAxes),
        }
    }

    pub fn style(&self) -> PoseAxesStyle {
        self.style
    }

    pub fn axes_primitives(
        &self,
        pose: DevicePose,
        calibration: CameraCalibration,
    ) -> Vec<DrawPrimitive> {
        let mut primitives = Vec::with_capacity(3);
        self.axes_primitives_into(pose, calibration, &mut primitives);
        primitives
    }

    pub fn axes_primitives_into(
        &self,
        pose: DevicePose,
        calibration: CameraCalibration,
        primitives: &mut Vec<DrawPrimitive>,
    ) {
        pose_axes_primitives_into(pose, calibration, self.style, primitives);
    }

    pub fn apply(&mut self, args: PoseAxesDrawArgs<'_>) -> EidosResult<()> {
        let (style, config) = (self.style, self.config);
        let Some((origin, axes)) = pose_axes_segments(args.pose, args.calibration, style) else {
            // The origin does not project: the call writes nothing and, as
            // before, does not validate the frame.
            let descriptor = args.frame.descriptor();
            return self.metrics.measure(
                descriptor.fourcc,
                descriptor.fourcc,
                CvDimensions::from(&descriptor),
                || {
                    let run = CvRun::new(CvPathKind::Native, CvBackendKind::ScalarSpecialized);
                    Ok(((), run))
                },
            );
        };
        measure_draw(&mut self.metrics, args.frame, |target| {
            match target {
                DrawTarget::Packed(rows, channels, width, height) => {
                    let mut target = RasterTarget {
                        rows,
                        channels,
                        width,
                        height,
                        config,
                    };
                    for (end, color) in axes {
                        if let Some(end) = end {
                            draw_arrow(&mut target, origin, end, color, style.head_len)?;
                        }
                    }
                }
                DrawTarget::Luma(rows, width, height) => {
                    for (end, color) in axes {
                        if let Some(end) = end {
                            draw_luma_line(rows, width, height, origin, end, color, config)?;
                        }
                    }
                }
            }
            Ok(())
        })
    }
}

impl FlowVectorDrawer {
    pub fn new(style: FlowVectorStyle, config: DrawConfig) -> Self {
        Self {
            style,
            config,
            metrics: CvMetricsState::new(CvOperationId::DrawFlowVectors),
        }
    }

    pub fn style(&self) -> FlowVectorStyle {
        self.style
    }

    pub fn observation_primitives(
        &self,
        observations: &[SparseFlowObservation],
    ) -> Vec<DrawPrimitive> {
        let mut primitives = Vec::with_capacity(observations.len());
        self.observation_primitives_into(observations, &mut primitives);
        primitives
    }

    pub fn observation_primitives_into(
        &self,
        observations: &[SparseFlowObservation],
        primitives: &mut Vec<DrawPrimitive>,
    ) {
        primitives.clear();
        if primitives.capacity() < observations.len() {
            primitives.reserve(observations.len());
        }
        primitives.extend(
            observations
                .iter()
                .filter_map(|observation| flow_observation_primitive(*observation, self.style)),
        );
    }

    pub fn apply(&mut self, args: FlowVectorDrawArgs<'_>) -> EidosResult<()> {
        let (style, config) = (self.style, self.config);
        measure_draw(&mut self.metrics, args.frame, |target| {
            match target {
                DrawTarget::Packed(rows, channels, width, height) => {
                    let mut target = RasterTarget {
                        rows,
                        channels,
                        width,
                        height,
                        config,
                    };
                    for observation in args.observations {
                        let Some((start, end, color, head_len)) =
                            flow_observation_arrow(*observation, style)
                        else {
                            continue;
                        };
                        draw_arrow(&mut target, start, end, color, head_len)?;
                    }
                }
                DrawTarget::Luma(rows, width, height) => {
                    for observation in args.observations {
                        let Some((start, end, color, _head_len)) =
                            flow_observation_arrow(*observation, style)
                        else {
                            continue;
                        };
                        draw_luma_line(rows, width, height, start, end, color, config)?;
                    }
                }
            }
            Ok(())
        })
    }
}

eidos_core::impl_cv_instrumented_op!(
    ContourDrawer,
    CvOperationId::DrawContours,
    paths = &ADAPTER_PATHS[0]
);
#[cfg(feature = "aruco")]
eidos_core::impl_cv_instrumented_op!(
    DetectionDrawer,
    CvOperationId::DrawDetections,
    paths = &ADAPTER_PATHS[1]
);
eidos_core::impl_cv_instrumented_op!(
    ComponentLabelDrawer,
    CvOperationId::DrawComponentLabels,
    paths = &ADAPTER_PATHS[2]
);
eidos_core::impl_cv_instrumented_op!(
    PoseAxesDrawer,
    CvOperationId::DrawPoseAxes,
    paths = &ADAPTER_PATHS[3]
);
eidos_core::impl_cv_instrumented_op!(
    FlowVectorDrawer,
    CvOperationId::DrawFlowVectors,
    paths = &ADAPTER_PATHS[4]
);

/// One native path per drawable format for each adapter, in the order the
/// adapters register above.
const ADAPTER_PATHS: [[CvPathDeclaration; 8]; 5] = [
    CvPathDeclaration::native_for(CvOperationId::DrawContours, crate::DRAW_FORMATS, 1, 1),
    CvPathDeclaration::native_for(CvOperationId::DrawDetections, crate::DRAW_FORMATS, 1, 1),
    CvPathDeclaration::native_for(
        CvOperationId::DrawComponentLabels,
        crate::DRAW_FORMATS,
        1,
        1,
    ),
    CvPathDeclaration::native_for(CvOperationId::DrawPoseAxes, crate::DRAW_FORMATS, 1, 1),
    CvPathDeclaration::native_for(CvOperationId::DrawFlowVectors, crate::DRAW_FORMATS, 1, 1),
];

#[cfg(feature = "aruco")]
fn draw_detection_edges(
    rows: &mut DrawRows<'_>,
    channels: eidos_frame::PackedChannels,
    width: i32,
    height: i32,
    detection: &ArucoDetection2d,
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    let corners = detection.quad.corners;
    for index in 0..4 {
        draw_line(
            rows,
            channels,
            width,
            height,
            corners[index],
            corners[(index + 1) & 3],
            color,
            config,
        )?;
    }
    Ok(())
}

#[cfg(feature = "aruco")]
fn draw_luma_detection_edges(
    rows: &mut DrawRows<'_>,
    width: i32,
    height: i32,
    detection: &ArucoDetection2d,
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    let corners = detection.quad.corners;
    for index in 0..4 {
        draw_luma_line(
            rows,
            width,
            height,
            corners[index],
            corners[(index + 1) & 3],
            color,
            config,
        )?;
    }
    Ok(())
}

fn component_rect(component: Component) -> RectI {
    RectI {
        x: component.min_x as i32,
        y: component.min_y as i32,
        width: component.width(),
        height: component.height(),
    }
}

fn component_label(component: Component, style: ComponentLabelStyle) -> LabelText {
    let text = if style.show_area {
        format!("#{} {}px", component.label, component.area)
    } else {
        format!("#{}", component.label)
    };
    LabelText {
        text,
        position: PointI {
            x: component.min_x as i32,
            y: component.min_y as i32,
        },
        anchor: TextAnchor::BottomLeft,
        style: style.label_style,
    }
}

fn draw_luma_rect_outline(
    rows: &mut DrawRows<'_>,
    width: i32,
    height: i32,
    rect: RectI,
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    if rect.width == 0 || rect.height == 0 {
        return Ok(());
    }
    let x0 = rect.x;
    let y0 = rect.y;
    let x1 = rect.x.saturating_add(rect.width as i32).saturating_sub(1);
    let y1 = rect.y.saturating_add(rect.height as i32).saturating_sub(1);
    draw_luma_line(
        rows,
        width,
        height,
        PointI { x: x0, y: y0 },
        PointI { x: x1, y: y0 },
        color,
        config,
    )?;
    if y1 != y0 {
        draw_luma_line(
            rows,
            width,
            height,
            PointI { x: x0, y: y1 },
            PointI { x: x1, y: y1 },
            color,
            config,
        )?;
    }
    if y1 > y0.saturating_add(1) {
        draw_luma_line(
            rows,
            width,
            height,
            PointI {
                x: x0,
                y: y0.saturating_add(1),
            },
            PointI {
                x: x0,
                y: y1.saturating_sub(1),
            },
            color,
            config,
        )?;
        if x1 != x0 {
            draw_luma_line(
                rows,
                width,
                height,
                PointI {
                    x: x1,
                    y: y0.saturating_add(1),
                },
                PointI {
                    x: x1,
                    y: y1.saturating_sub(1),
                },
                color,
                config,
            )?;
        }
    }
    Ok(())
}

fn pose_axes_primitives_into(
    pose: DevicePose,
    calibration: CameraCalibration,
    style: PoseAxesStyle,
    primitives: &mut Vec<DrawPrimitive>,
) {
    primitives.clear();
    let Some((origin, axes)) = pose_axes_segments(pose, calibration, style) else {
        return;
    };
    if primitives.capacity() < 3 {
        primitives.reserve(3);
    }
    primitives.extend(axes.into_iter().filter_map(|(end, color)| {
        end.map(|end| DrawPrimitive::Arrow {
            start: origin,
            end,
            color,
            head_len: style.head_len,
        })
    }));
}

type PoseAxisSegment = (Option<PointI>, Rgba8);
type PoseAxesSegments = (PointI, [PoseAxisSegment; 3]);

fn pose_axes_segments(
    pose: DevicePose,
    calibration: CameraCalibration,
    style: PoseAxesStyle,
) -> Option<PoseAxesSegments> {
    let origin = project_pose_point(pose, calibration, Point3::default())?;
    let axes = [
        (
            Point3 {
                x: style.axis_length,
                y: 0.0,
                z: 0.0,
            },
            style.x_color,
        ),
        (
            Point3 {
                x: 0.0,
                y: style.axis_length,
                z: 0.0,
            },
            style.y_color,
        ),
        (
            Point3 {
                x: 0.0,
                y: 0.0,
                z: style.axis_length,
            },
            style.z_color,
        ),
    ];
    Some((
        origin,
        axes.map(|(point, color)| (project_pose_point(pose, calibration, point), color)),
    ))
}

fn project_pose_point(
    pose: DevicePose,
    calibration: CameraCalibration,
    point: Point3,
) -> Option<PointI> {
    let camera_point = transform_pose_point(pose.translation, pose.rotation, point);
    project_camera_point(camera_point, calibration).map(|pixel| PointI {
        x: pixel.u.round() as i32,
        y: pixel.v.round() as i32,
    })
}

fn transform_pose_point(translation: Translation3, rotation: Rotation3, point: Point3) -> Point3 {
    let (sr, cr) = rotation.roll.sin_cos();
    let (sp, cp) = rotation.pitch.sin_cos();
    let (sy, cy) = rotation.yaw.sin_cos();

    let x =
        cy * cp * point.x + (cy * sp * sr - sy * cr) * point.y + (cy * sp * cr + sy * sr) * point.z;
    let y =
        sy * cp * point.x + (sy * sp * sr + cy * cr) * point.y + (sy * sp * cr - cy * sr) * point.z;
    let z = -sp * point.x + cp * sr * point.y + cp * cr * point.z;

    Point3 {
        x: x + translation.x,
        y: y + translation.y,
        z: z + translation.z,
    }
}

fn flow_observation_primitive(
    observation: SparseFlowObservation,
    style: FlowVectorStyle,
) -> Option<DrawPrimitive> {
    let color = match observation.status {
        SparseFlowStatus::Tracked => style.tracked_color,
        _ if style.draw_rejected => style.rejected_color,
        _ => return None,
    };
    flow_vector_primitive(observation.flow, color, style.scale, style.head_len)
}

fn flow_observation_arrow(
    observation: SparseFlowObservation,
    style: FlowVectorStyle,
) -> Option<(PointI, PointI, Rgba8, u32)> {
    let color = match observation.status {
        SparseFlowStatus::Tracked => style.tracked_color,
        _ if style.draw_rejected => style.rejected_color,
        _ => return None,
    };
    flow_vector_arrow(observation.flow, color, style.scale, style.head_len)
}

fn flow_vector_primitive(
    flow: FlowVector,
    color: Rgba8,
    scale: f32,
    head_len: u32,
) -> Option<DrawPrimitive> {
    let (start, end, color, head_len) = flow_vector_arrow(flow, color, scale, head_len)?;
    Some(DrawPrimitive::Arrow {
        start,
        end,
        color,
        head_len,
    })
}

fn flow_vector_arrow(
    flow: FlowVector,
    color: Rgba8,
    scale: f32,
    head_len: u32,
) -> Option<(PointI, PointI, Rgba8, u32)> {
    if !flow.start.x.is_finite()
        || !flow.start.y.is_finite()
        || !flow.dx.is_finite()
        || !flow.dy.is_finite()
        || !scale.is_finite()
    {
        return None;
    }
    let start = PointI {
        x: flow.start.x.round() as i32,
        y: flow.start.y.round() as i32,
    };
    let end = PointI {
        x: (flow.start.x + flow.dx * scale).round() as i32,
        y: (flow.start.y + flow.dy * scale).round() as i32,
    };
    Some((start, end, color, head_len))
}
