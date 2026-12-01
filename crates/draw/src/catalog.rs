//! The drawing operations as catalog entries (`eidos_core::catalog`).
//!
//! Each draws onto a copy of its `frame` input (luma or packed colour) and
//! outputs the copy, so the input frame stays as it is. Colours are RGBA
//! parameters; luma frames take their luma.

#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(feature = "aruco")]
use eidos_aruco::{ArucoDetections, TagPoses};
use eidos_calibration::{CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel};
#[cfg(feature = "aruco")]
use eidos_calibration::{Quaternion, Translation3, device_pose_from_quaternion};
use eidos_contour::Contours;
use eidos_core::catalog::{
    CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed,
};
use eidos_core::{CvOperationId, EidosError, FrameLease, HeatMapFrame, MaskFrame, Rgba8};
use eidos_frame::catalog::{Held, copy_frame, ensure_like, frame_size, stamp};
use eidos_mask::{Components, LabelImage};
use eidos_motion::catalog::FlowObservations;

use crate::{
    BlendMode, ClipMode, ComponentLabelDrawArgs, ComponentLabelDrawer, ComponentLabelStyle,
    ContourDrawArgs, ContourDrawer, DrawArgs, DrawConfig, DrawPrimitive, FlowVectorDrawArgs,
    FlowVectorDrawer, FlowVectorStyle, FrameOverlay, FrameOverlayArgs, HeatMapColorMap,
    HeatMapDrawArgs, HeatMapDrawer, HeatMapStyle, LabelMapDrawArgs, LabelMapDrawer, LabelMapStyle,
    LabelMapView, LineType, MaskOverlay, MaskOverlayArgs, OverlayFrame, PoseAxesStyle,
    PrimitiveDrawer, Stroke,
};
#[cfg(feature = "aruco")]
use crate::{DetectionDrawArgs, DetectionDrawer, PoseAxesDrawArgs, PoseAxesDrawer};

type EidosResult<T> = Result<T, EidosError>;

const FRAME_OUT: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];

/// A colour and blend mode, the parameters of most drawing ops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ColorParams {
    #[param(default = 0)]
    pub red: u8,
    #[param(default = 255)]
    pub green: u8,
    #[param(default = 0)]
    pub blue: u8,
    /// Opacity of `source_over` blending.
    #[param(default = 255)]
    pub alpha: u8,
    /// How the colour combines with the frame.
    #[param(default = BlendMode::Replace)]
    pub blend: BlendMode,
}

impl ColorParams {
    pub fn color(self) -> Rgba8 {
        Rgba8 {
            r: self.red,
            g: self.green,
            b: self.blue,
            a: self.alpha,
        }
    }

    pub fn config(self) -> DrawConfig {
        draw_config(self.blend)
    }
}

/// Parameters of `draw.primitives`: how the primitives combine with the
/// frame, and the stroke of their lines and outlines (each primitive has its
/// colour).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct PrimitiveParams {
    /// How the primitives combine with the frame.
    #[param(default = BlendMode::Replace)]
    pub blend: BlendMode,
    /// Width of lines and outlines in pixels; 1 draws single-pixel lines.
    #[param(default = 1, range(1, 64), unit = "px")]
    pub thickness: u32,
    /// Rasterization of lines and outlines; filled shapes stay aliased.
    #[param(default = LineType::Connected8)]
    pub line_type: LineType,
}

impl PrimitiveParams {
    pub fn config(self) -> DrawConfig {
        DrawConfig {
            stroke: Stroke {
                thickness: self.thickness,
                line_type: self.line_type,
            },
            ..draw_config(self.blend)
        }
    }
}

/// A colour, the parameters of the overlays whose blend mode is their op.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct OverlayColorParams {
    #[param(default = 255)]
    pub red: u8,
    #[param(default = 0)]
    pub green: u8,
    #[param(default = 0)]
    pub blue: u8,
    /// Opacity of `source_over` blending.
    #[param(default = 128)]
    pub alpha: u8,
}

impl OverlayColorParams {
    pub fn color(self) -> Rgba8 {
        Rgba8 {
            r: self.red,
            g: self.green,
            b: self.blue,
            a: self.alpha,
        }
    }
}

/// Parameters of `draw.pose_axes`: [`PoseAxesStyle`]'s geometry and a
/// pinhole camera without distortion.
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct PoseAxesParams {
    /// Axis length, in the pose's units (metres for tag poses).
    #[param(default = 0.05, range(0.000001, 1000.0))]
    pub axis_length: f64,
    /// Arrow head length in pixels.
    #[param(default = 4, range(0, 64), unit = "px")]
    pub head_len: u32,
    /// Focal length along x, in pixels.
    #[param(default = 1.0, range(0.000001, 1000000.0), unit = "px")]
    pub fx: f64,
    /// Focal length along y, in pixels.
    #[param(default = 1.0, range(0.000001, 1000000.0), unit = "px")]
    pub fy: f64,
    /// Principal point x, in pixels.
    #[param(default = 0.0, unit = "px")]
    pub cx: f64,
    /// Principal point y, in pixels.
    #[param(default = 0.0, unit = "px")]
    pub cy: f64,
}

impl PoseAxesParams {
    pub fn style(self) -> PoseAxesStyle {
        PoseAxesStyle {
            axis_length: self.axis_length,
            head_len: self.head_len,
            ..PoseAxesStyle::default()
        }
    }

    pub fn calibration(self) -> CameraCalibration {
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: self.fx,
                fy: self.fy,
                cx: self.cx,
                cy: self.cy,
                skew: 0.0,
            },
            distortion: DistortionCoefficients::default(),
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        }
    }
}

/// Parameters of `draw.flow_vectors` ([`FlowVectorStyle`]).
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct FlowVectorParams {
    /// Draw rejected tracks too, in red.
    #[param(default = false)]
    pub draw_rejected: bool,
    /// Vector length scale.
    #[param(default = 1.0, range(0.0, 1000.0))]
    pub scale: f32,
    /// Arrow head length in pixels.
    #[param(default = 3, range(0, 64), unit = "px")]
    pub head_len: u32,
}

impl FlowVectorParams {
    pub fn style(self) -> FlowVectorStyle {
        FlowVectorStyle {
            draw_rejected: self.draw_rejected,
            scale: self.scale,
            head_len: self.head_len,
            ..FlowVectorStyle::default()
        }
    }
}

/// Parameters of `draw.heat_map` ([`HeatMapStyle`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct HeatMapParams {
    /// Colour map.
    #[param(default = HeatMapColorMap::BlueRed)]
    pub color_map: HeatMapColorMap,
    /// Heat drawn as the first colour.
    #[param(default = 0)]
    pub min_value: u8,
    /// Heat drawn as the last colour.
    #[param(default = 255)]
    pub max_value: u8,
    /// Opacity.
    #[param(default = 255)]
    pub alpha: u8,
}

/// Parameters of `draw.label_map` ([`LabelMapStyle`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct LabelMapParams {
    /// Opacity of the label colours.
    #[param(default = 255)]
    pub alpha: u8,
    /// Paint label 0 (the background) in `background_*` instead of leaving it.
    #[param(default = false)]
    pub fill_background: bool,
    #[param(default = 0)]
    pub background_red: u8,
    #[param(default = 0)]
    pub background_green: u8,
    #[param(default = 0)]
    pub background_blue: u8,
}

impl LabelMapParams {
    pub fn style(self) -> LabelMapStyle {
        LabelMapStyle {
            background: self.fill_background.then_some(Rgba8 {
                r: self.background_red,
                g: self.background_green,
                b: self.background_blue,
                a: 255,
            }),
            alpha: self.alpha,
        }
    }
}

fn draw_config(blend: BlendMode) -> DrawConfig {
    DrawConfig {
        clip: ClipMode::Clip,
        blend,
        ..DrawConfig::default()
    }
}

/// A frame and one more input; the op draws the input onto a copy of the
/// frame.
struct DrawOnto<Op, T> {
    op: Op,
    apply: fn(&mut Op, &mut FrameLease, &T) -> EidosResult<()>,
}

impl<Op: Send, T: 'static> CatalogOp for DrawOnto<Op, T> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let what = inputs.get::<T>(1)?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_like(dst, src)?;
        stamp(dst, src);
        copy_frame(src, dst)?;
        (self.apply)(&mut self.op, dst, what)
    }
}

fn draw_onto<Op: Send + 'static, T: 'static>(
    op: Op,
    apply: fn(&mut Op, &mut FrameLease, &T) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    boxed(DrawOnto { op, apply })
}

/// `draw.pose_axes`: the axes of every tag pose.
#[cfg(feature = "aruco")]
struct PoseAxesOp {
    op: PoseAxesDrawer,
    calibration: CameraCalibration,
}

#[cfg(feature = "aruco")]
impl CatalogOp for PoseAxesOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let poses = inputs.get::<TagPoses>(1)?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_like(dst, src)?;
        stamp(dst, src);
        copy_frame(src, dst)?;
        for pose in &poses.items {
            let [x, y, z, w] = pose.rotation.map(f64::from);
            let [tx, ty, tz] = pose.translation.map(f64::from);
            let pose = device_pose_from_quaternion(
                Translation3 {
                    x: tx,
                    y: ty,
                    z: tz,
                },
                Quaternion { w, x, y, z },
            );
            self.op.apply(PoseAxesDrawArgs {
                frame: dst,
                pose,
                calibration: self.calibration,
            })?;
        }
        Ok(())
    }
}

/// The heat map and frame overlays read a raster wrapper; the input frame
/// is copied into one the op holds.
struct HeatMapOp {
    op: HeatMapDrawer,
    heat: Held<HeatMapFrame>,
}

impl CatalogOp for HeatMapOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let heatmap = self.heat.copy_of(inputs.frame(1)?)?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_like(dst, src)?;
        stamp(dst, src);
        copy_frame(src, dst)?;
        self.op.apply(HeatMapDrawArgs {
            frame: dst,
            heatmap,
        })
    }
}

struct FrameOverlayOp {
    op: FrameOverlay,
    overlay: Option<OverlayFrame>,
}

impl CatalogOp for FrameOverlayOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let overlay_in = inputs.frame(1)?;
        let overlay = match &mut self.overlay {
            Some(overlay) => overlay,
            empty => empty.insert(OverlayFrame::from_frame_unchecked(
                eidos_frame::allocate_resized_like(
                    overlay_in,
                    frame_size(&overlay_in).0,
                    frame_size(&overlay_in).1,
                )?,
            )),
        };
        ensure_like(overlay.as_frame_mut(), overlay_in)?;
        copy_frame(overlay_in, overlay.as_frame_mut())?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_like(dst, src)?;
        stamp(dst, src);
        copy_frame(src, dst)?;
        self.op.apply(FrameOverlayArgs { src: overlay, dst })
    }
}

macro_rules! mask_overlay {
    ($id:ident, $name:literal, $summary:literal, $blend:ident) => {
        OpDescriptor {
            id: CvOperationId::$id,
            name: $name,
            summary: $summary,
            inputs: &[
                OpPort::new("frame", IoKind::Frame),
                OpPort::new("mask", IoKind::Mask),
            ],
            outputs: FRAME_OUT,
            params: OverlayColorParams::PARAMS,
            paths: MaskOverlay::supported_paths,
            instantiate: |params| {
                draw_onto(
                    MaskOverlay::new(
                        OverlayColorParams::from_params(params).color(),
                        draw_config(BlendMode::$blend),
                    ),
                    |op, frame, mask: &MaskFrame| op.apply(MaskOverlayArgs { frame, mask }),
                )
            },
        }
    };
}

macro_rules! frame_overlay {
    ($id:ident, $name:literal, $summary:literal, $blend:ident) => {
        OpDescriptor {
            id: CvOperationId::$id,
            name: $name,
            summary: $summary,
            inputs: &[
                OpPort::new("frame", IoKind::Frame),
                OpPort::new("overlay", IoKind::Frame),
            ],
            outputs: FRAME_OUT,
            params: eidos_core::catalog::NoParams::PARAMS,
            paths: FrameOverlay::supported_paths,
            instantiate: |_| {
                boxed(FrameOverlayOp {
                    op: FrameOverlay::new(draw_config(BlendMode::$blend)),
                    overlay: None,
                })
            },
        }
    };
}

/// Every drawing operation.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::DrawPrimitives,
        name: "draw.primitives",
        summary: "Draws the primitives on the `primitives` input: points, lines, arrows, rectangles, circles, polygons, quads. Lines and outlines take a thickness and an anti-aliased line type.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("primitives", IoKind::DrawPrimitives),
        ],
        outputs: FRAME_OUT,
        params: PrimitiveParams::PARAMS,
        paths: PrimitiveDrawer::supported_paths,
        instantiate: |params| {
            draw_onto(
                PrimitiveDrawer::new(PrimitiveParams::from_params(params).config()),
                |op, frame, primitives: &Vec<DrawPrimitive>| {
                    op.apply(DrawArgs { frame, primitives })
                },
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::DrawContours,
        name: "draw.contours",
        summary: "Draws contours as closed polylines.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("contours", IoKind::Contours),
        ],
        outputs: FRAME_OUT,
        params: ColorParams::PARAMS,
        paths: ContourDrawer::supported_paths,
        instantiate: |params| {
            let params = ColorParams::from_params(params);
            draw_onto(
                ContourDrawer::new(params.color(), params.config()),
                |op, frame, contours: &Contours| op.apply(ContourDrawArgs { frame, contours }),
            )
        },
    },
    #[cfg(feature = "aruco")]
    OpDescriptor {
        id: CvOperationId::DrawDetections,
        name: "draw.detections",
        summary: "Draws decoded markers: their outline and corner order.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("detections", IoKind::Detections),
        ],
        outputs: FRAME_OUT,
        params: ColorParams::PARAMS,
        paths: DetectionDrawer::supported_paths,
        instantiate: |params| {
            let params = ColorParams::from_params(params);
            draw_onto(
                DetectionDrawer::new(params.color(), params.config()),
                |op, frame, detections: &ArucoDetections| {
                    op.apply(DetectionDrawArgs { frame, detections })
                },
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::DrawComponentLabels,
        name: "draw.component_bounds",
        summary: "Draws each connected component's bounding box.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("components", IoKind::Components),
        ],
        outputs: FRAME_OUT,
        params: ColorParams::PARAMS,
        paths: ComponentLabelDrawer::supported_paths,
        instantiate: |params| {
            let params = ColorParams::from_params(params);
            draw_onto(
                ComponentLabelDrawer::new(
                    ComponentLabelStyle {
                        bounds_color: params.color(),
                        ..ComponentLabelStyle::default()
                    },
                    params.config(),
                ),
                |op, frame, components: &Components| {
                    op.apply_bounds(ComponentLabelDrawArgs { frame, components })
                },
            )
        },
    },
    #[cfg(feature = "aruco")]
    OpDescriptor {
        id: CvOperationId::DrawPoseAxes,
        name: "draw.pose_axes",
        summary: "Draws the x, y and z axes (red, green, blue) of every tag pose, projected through a pinhole camera.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("poses", IoKind::TagPoses),
        ],
        outputs: FRAME_OUT,
        params: PoseAxesParams::PARAMS,
        paths: PoseAxesDrawer::supported_paths,
        instantiate: |params| {
            let params = PoseAxesParams::from_params(params);
            boxed(PoseAxesOp {
                op: PoseAxesDrawer::new(params.style(), draw_config(BlendMode::Replace)),
                calibration: params.calibration(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::DrawFlowVectors,
        name: "draw.flow_vectors",
        summary: "Draws sparse flow vectors as arrows: tracked in green, rejected in red.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("flow", IoKind::Flow),
        ],
        outputs: FRAME_OUT,
        params: FlowVectorParams::PARAMS,
        paths: FlowVectorDrawer::supported_paths,
        instantiate: |params| {
            draw_onto(
                FlowVectorDrawer::new(
                    FlowVectorParams::from_params(params).style(),
                    draw_config(BlendMode::Replace),
                ),
                |op, frame, flow: &FlowObservations| {
                    op.apply(FlowVectorDrawArgs {
                        frame,
                        observations: &flow.items,
                    })
                },
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::DrawHeatMap,
        name: "draw.heat_map",
        summary: "Draws an R8 heat map through a colour map.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("heat_map", IoKind::Frame),
        ],
        outputs: FRAME_OUT,
        params: HeatMapParams::PARAMS,
        paths: HeatMapDrawer::supported_paths,
        instantiate: |params| {
            let params = HeatMapParams::from_params(params);
            boxed(HeatMapOp {
                op: HeatMapDrawer::new(
                    HeatMapStyle {
                        color_map: params.color_map,
                        min_value: params.min_value,
                        max_value: params.max_value,
                        alpha: params.alpha,
                    },
                    draw_config(BlendMode::SourceOver),
                ),
                heat: Held::default(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::DrawLabelMap,
        name: "draw.label_map",
        summary: "Paints each label of a label image in its own colour.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("labels", IoKind::Labels),
        ],
        outputs: FRAME_OUT,
        params: LabelMapParams::PARAMS,
        paths: LabelMapDrawer::supported_paths,
        instantiate: |params| {
            draw_onto(
                LabelMapDrawer::new(
                    LabelMapParams::from_params(params).style(),
                    draw_config(BlendMode::SourceOver),
                ),
                |op, frame, labels: &LabelImage| {
                    op.apply(LabelMapDrawArgs {
                        frame,
                        labels: LabelMapView {
                            labels: &labels.labels,
                            width: labels.width,
                            height: labels.height,
                        },
                    })
                },
            )
        },
    },
    mask_overlay!(
        DrawMaskOverlayReplace,
        "draw.mask_overlay.replace",
        "Paints the mask's pixels in a colour.",
        Replace
    ),
    mask_overlay!(
        DrawMaskOverlaySourceOver,
        "draw.mask_overlay.source_over",
        "Blends a colour over the mask's pixels by its alpha.",
        SourceOver
    ),
    mask_overlay!(
        DrawMaskOverlayAdditive,
        "draw.mask_overlay.additive",
        "Adds a colour to the mask's pixels, saturating.",
        Additive
    ),
    frame_overlay!(
        DrawFrameOverlayReplace,
        "draw.frame_overlay.replace",
        "Copies an overlay frame of the same size over the frame.",
        Replace
    ),
    frame_overlay!(
        DrawFrameOverlaySourceOver,
        "draw.frame_overlay.source_over",
        "Blends an RGBA/BGRA overlay frame of the same size over the frame by its alpha.",
        SourceOver
    ),
    frame_overlay!(
        DrawFrameOverlayAdditive,
        "draw.frame_overlay.additive",
        "Adds an overlay frame of the same size to the frame, saturating.",
        Additive
    ),
];
