//! How each catalog `IoKind` travels in a graph.
//!
//! A kind's payloads carry one Rust value, its carrier: the Eidos value
//! itself (registered under the kind's key as a foreign type), or a wrapper
//! from [`crate::types`] that adds what the graph needs beside it (a mask's
//! pyramid placement, the frame size quads and detections refer to). A node
//! reads an input as the Eidos value inside its carrier and hands the op the
//! Eidos value inside each output carrier.
//!
//! Every kind's key is `eidos:<kind name>` (`eidos:contours`), except frames,
//! which are Styx frames (`styx:framelease`). [`kind_spec`] matches every
//! kind, so a kind added to the catalog fails to build here until it is
//! mapped.

use std::any::Any;
use std::borrow::Cow;
use std::sync::Arc;

use daedalus::data::model::{StructFieldValue, TypeExpr, Value};
use daedalus::runtime::plugins::{PluginRegistry, PluginResult};
use daedalus::runtime::{NodeError, NodeIo};
use daedalus::transport::Payload;
use eidos_aruco::catalog::PackedBitGrids;
use eidos_calibration::ReprojectionResiduals;
use eidos_calibration::catalog::PointCorrespondences;
use eidos_color::{ColorHistogramResult, ColorPercentiles, ColorStatsResult, JointHistogramResult};
use eidos_contour::catalog::{ContourAnalyses, ContourDefects, EnclosingCircles};
use eidos_contour::{ContourMeasurements, Contours, QuadCandidates};
use eidos_core::catalog::IoKind;
use eidos_core::{EidosResult, FourCc, FrameLease};
use eidos_features::{BinaryDescriptors, KeyPoints, Matches};
use eidos_filter::{F32KernelConfig, ImagePyramidOutput};
use eidos_geometry::PerspectiveTransform;
use eidos_mask::{CompactRunImage, Components, LabelImage};
use eidos_motion::SceneChangeScore;
use eidos_motion::catalog::FlowObservations;
use eidos_sampling::{BorderMode, DenseRemapMap};
use styx_core::daedalus::{FRAME_TYPE_KEY, shared_frame_payload};

use crate::support::{frame_size, node_error};
use crate::types::{
    Bytes, Detections, DrawPrimitives, LookupTable, Mask, PyramidPlacement, Quads, RefinedCorners,
    RejectedMarkers, Runs, TagPoses,
};

/// What a node's inputs tell its outputs: the frame size, where a mask or
/// run image sits in its pyramid, and the frame size coordinates refer to.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Context {
    frame: Option<(u32, u32)>,
    placement: Option<PyramidPlacement>,
    frame_dims: Option<(u32, u32)>,
}

impl Context {
    /// The size of the full-resolution frame the node's data refers to.
    fn frame_dims(&self) -> Option<(u32, u32)> {
        self.frame_dims
            .or(self
                .placement
                .map(|placement| (placement.frame_width, placement.frame_height)))
            .or(self.frame)
    }
}

/// An Eidos value of some kind, type-erased.
pub type AnyValue = Box<dyn Any + Send + Sync>;

/// A kind's payload value.
pub(crate) trait Carrier: Send + Sync + Sized + 'static {
    /// The Eidos value ops read and write.
    type Inner: Any;

    /// An empty value an op fills.
    fn empty() -> EidosResult<Self>;
    /// `inner` on its own: a mask covering its whole frame, quads and
    /// detections of an unknown frame size.
    fn wrap(inner: Self::Inner) -> Self;
    fn inner(&self) -> &Self::Inner;
    fn inner_mut(&mut self) -> &mut Self::Inner;
    /// What an input of this kind tells the outputs.
    fn note(&self, _context: &mut Context) {}
    /// Completes an output after the op wrote it.
    fn finish(&mut self, _context: &Context) {}
    /// A payload sharing `carrier`.
    fn payload(key: &'static str, carrier: Arc<Self>) -> Payload {
        Payload::shared(key, carrier)
    }
}

/// Carriers that are the Eidos value itself.
macro_rules! bare_carrier {
    ($($ty:ty => $empty:expr;)*) => {$(
        impl Carrier for $ty {
            type Inner = Self;

            fn empty() -> EidosResult<Self> {
                Ok($empty)
            }

            fn wrap(inner: Self) -> Self {
                inner
            }

            fn inner(&self) -> &Self {
                self
            }

            fn inner_mut(&mut self) -> &mut Self {
                self
            }
        }
    )*};
}

bare_carrier! {
    Contours => Contours::default();
    ContourMeasurements => ContourMeasurements::default();
    ContourAnalyses => ContourAnalyses::default();
    ContourDefects => ContourDefects::default();
    EnclosingCircles => EnclosingCircles::default();
    QuadCandidates => QuadCandidates::default();
    Components => Components::default();
    LabelImage => LabelImage::default();
    ImagePyramidOutput => ImagePyramidOutput::default();
    F32KernelConfig => F32KernelConfig {
        kernel: vec![1.0],
        width: 1,
        height: 1,
        anchor_x: 0,
        anchor_y: 0,
        scale: 1.0,
        offset: 0.0,
        border: BorderMode::Clamp,
    };
    PerspectiveTransform => PerspectiveTransform {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };
    DenseRemapMap => DenseRemapMap {
        width: 0,
        height: 0,
        points: Vec::new(),
    };
    ColorHistogramResult => ColorHistogramResult {
        channel_count: 0,
        channels: [[0; 256]; 4],
    };
    JointHistogramResult => JointHistogramResult {
        first_channel: 0,
        second_channel: 1,
        bins: Vec::new(),
    };
    ColorStatsResult => ColorStatsResult {
        channel_count: 0,
        count: 0,
        mean: [0.0; 4],
        stddev: [0.0; 4],
        min: [0; 4],
        max: [0; 4],
    };
    ColorPercentiles => ColorPercentiles {
        channel_count: 0,
        p50: [0; 4],
        p90: [0; 4],
    };
    FlowObservations => FlowObservations::default();
    KeyPoints => KeyPoints::default();
    BinaryDescriptors => BinaryDescriptors::default();
    Matches => Matches::default();
    SceneChangeScore => SceneChangeScore {
        width: 0,
        height: 0,
        total_pixels: 0,
        changed_pixels: 0,
        changed_fraction: 0.0,
        mean_abs_delta: 0.0,
        normalized_score: 0.0,
        max_delta: 0,
        high_delta_pixels: 0,
    };
    PackedBitGrids => PackedBitGrids::default();
    PointCorrespondences => PointCorrespondences::default();
    ReprojectionResiduals => ReprojectionResiduals::default();
}

impl Carrier for FrameLease {
    type Inner = Self;

    fn empty() -> EidosResult<Self> {
        eidos_frame::allocate(FourCc::R8, 1, 1)
    }

    fn wrap(inner: Self) -> Self {
        inner
    }

    fn inner(&self) -> &Self {
        self
    }

    fn inner_mut(&mut self) -> &mut Self {
        self
    }

    fn note(&self, context: &mut Context) {
        context.frame.get_or_insert(frame_size(self));
    }

    /// A Styx frame payload, with its residency and size.
    fn payload(_key: &'static str, carrier: Arc<Self>) -> Payload {
        shared_frame_payload(carrier)
    }
}

fn full_frame(width: u32, height: u32) -> PyramidPlacement {
    PyramidPlacement {
        level: 0,
        width,
        height,
        frame_width: width,
        frame_height: height,
    }
}

impl Carrier for Mask {
    type Inner = eidos_core::MaskFrame;

    fn empty() -> EidosResult<Self> {
        Ok(Self {
            mask: eidos_frame::allocate_mask(1, 1)?,
            placement: full_frame(1, 1),
        })
    }

    fn wrap(mask: eidos_core::MaskFrame) -> Self {
        let (width, height) = frame_size(mask.as_frame());
        Self {
            mask,
            placement: full_frame(width, height),
        }
    }

    fn inner(&self) -> &Self::Inner {
        &self.mask
    }

    fn inner_mut(&mut self) -> &mut Self::Inner {
        &mut self.mask
    }

    fn note(&self, context: &mut Context) {
        context.placement.get_or_insert(self.placement);
    }

    /// A mask the size of an input mask keeps its placement; any other is a
    /// full-frame mask.
    fn finish(&mut self, context: &Context) {
        let (width, height) = frame_size(self.mask.as_frame());
        self.placement = match context.placement {
            Some(placement) if (placement.width, placement.height) == (width, height) => placement,
            _ => full_frame(width, height),
        };
    }
}

impl Carrier for Runs {
    type Inner = CompactRunImage;

    fn empty() -> EidosResult<Self> {
        Ok(Self::default())
    }

    fn wrap(runs: CompactRunImage) -> Self {
        let placement = full_frame(runs.width(), runs.height());
        Self { runs, placement }
    }

    fn inner(&self) -> &Self::Inner {
        &self.runs
    }

    fn inner_mut(&mut self) -> &mut Self::Inner {
        &mut self.runs
    }

    fn note(&self, context: &mut Context) {
        context.placement.get_or_insert(self.placement);
    }

    fn finish(&mut self, context: &Context) {
        self.placement = context
            .placement
            .or(context
                .frame
                .map(|(width, height)| full_frame(width, height)))
            .unwrap_or_default();
    }
}

macro_rules! framed_carrier {
    ($($ty:ty, $field:ident: $inner:ty;)*) => {$(
        impl Carrier for $ty {
            type Inner = $inner;

            fn empty() -> EidosResult<Self> {
                Ok(Self::default())
            }

            fn wrap(inner: $inner) -> Self {
                Self {
                    $field: inner,
                    ..Self::default()
                }
            }

            fn inner(&self) -> &Self::Inner {
                &self.$field
            }

            fn inner_mut(&mut self) -> &mut Self::Inner {
                &mut self.$field
            }

            /// A zero size is unknown and tells nothing.
            fn note(&self, context: &mut Context) {
                if self.frame_width > 0 && self.frame_height > 0 {
                    context
                        .frame_dims
                        .get_or_insert((self.frame_width, self.frame_height));
                }
            }

            fn finish(&mut self, context: &Context) {
                (self.frame_width, self.frame_height) = context.frame_dims().unwrap_or_default();
            }
        }
    )*};
}

framed_carrier! {
    Quads, quads: eidos_aruco::ArucoQuads;
    Detections, detections: eidos_aruco::ArucoDetections;
}

macro_rules! wrapper_carrier {
    ($($ty:ty, $field:ident: $inner:ty;)*) => {$(
        impl Carrier for $ty {
            type Inner = $inner;

            fn empty() -> EidosResult<Self> {
                Ok(Self::default())
            }

            fn wrap(inner: $inner) -> Self {
                Self { $field: inner }
            }

            fn inner(&self) -> &Self::Inner {
                &self.$field
            }

            fn inner_mut(&mut self) -> &mut Self::Inner {
                &mut self.$field
            }
        }
    )*};
}

impl Carrier for TagPoses {
    type Inner = eidos_aruco::TagPoses;

    fn empty() -> EidosResult<Self> {
        Ok(Self::default())
    }

    fn wrap(inner: eidos_aruco::TagPoses) -> Self {
        // Without covariances (the node sets them).
        Self {
            poses: inner,
            covariances: Vec::new(),
        }
    }

    fn inner(&self) -> &Self::Inner {
        &self.poses
    }

    fn inner_mut(&mut self) -> &mut Self::Inner {
        &mut self.poses
    }
}

wrapper_carrier! {
    RejectedMarkers, items: Vec<eidos_aruco::RejectedMarker>;
    RefinedCorners, corners: eidos_aruco::RefinedCorners;
    Bytes, bytes: Vec<u8>;
    LookupTable, table: [u8; 256];
    DrawPrimitives, primitives: Vec<eidos_draw::DrawPrimitive>;
}

/// Most outputs a node keeps for reuse; more in flight than this and the
/// oldest is replaced instead of kept.
const MAX_POOLED: usize = 4;

/// One output port of a node: pooled carriers, rewritten in place once the
/// graph has dropped them.
pub(crate) trait OutputSlot: Send {
    /// A free carrier's Eidos value, for the op to write.
    fn prepare(&mut self) -> Result<&mut dyn Any, NodeError>;
    /// Completes the prepared carrier and pushes it to `port`.
    fn push(&mut self, io: &mut NodeIo, port: &'static str, context: &Context);
}

struct Slot<C> {
    key: &'static str,
    pooled: Vec<Arc<C>>,
    current: usize,
    next_replace: usize,
}

impl<C: Carrier> OutputSlot for Slot<C> {
    fn prepare(&mut self) -> Result<&mut dyn Any, NodeError> {
        let index = match self
            .pooled
            .iter_mut()
            .position(|carrier| Arc::get_mut(carrier).is_some())
        {
            Some(index) => index,
            None if self.pooled.len() < MAX_POOLED => {
                self.pooled.push(Arc::new(C::empty().map_err(node_error)?));
                self.pooled.len() - 1
            }
            None => {
                let index = self.next_replace % MAX_POOLED;
                self.next_replace = self.next_replace.wrapping_add(1);
                self.pooled[index] = Arc::new(C::empty().map_err(node_error)?);
                index
            }
        };
        self.current = index;
        match Arc::get_mut(&mut self.pooled[index]) {
            Some(carrier) => Ok(carrier.inner_mut()),
            None => Err(NodeError::Handler("pooled output is shared".to_owned())),
        }
    }

    fn push(&mut self, io: &mut NodeIo, port: &'static str, context: &Context) {
        let Some(carrier) = self.pooled.get_mut(self.current) else {
            return;
        };
        if let Some(value) = Arc::get_mut(carrier) {
            value.finish(context);
        }
        io.push_payload(port, C::payload(self.key, Arc::clone(carrier)));
    }
}

/// How one kind travels: its key and schema, how a payload reads as the
/// Eidos value, how outputs are pooled and pushed, and its registration.
#[derive(Clone, Copy)]
pub(crate) struct KindSpec {
    pub key: &'static str,
    input: for<'a> fn(&'a Payload, &mut Context) -> Option<&'a dyn Any>,
    wrap: fn(&'static str, AnyValue) -> Result<Payload, AnyValue>,
    share: fn(&'static str, &Payload) -> Option<Payload>,
    slot: fn(&'static str) -> Box<dyn OutputSlot>,
    register: fn(&mut PluginRegistry, &'static str) -> PluginResult<()>,
}

impl KindSpec {
    /// The port schema: the kind's type, by key.
    pub fn schema(&self) -> TypeExpr {
        TypeExpr::Opaque(self.key.to_owned())
    }

    /// The Eidos value `payload` carries, noting what it tells the outputs;
    /// `None` when it carries another type.
    pub fn read<'a>(&self, payload: &'a Payload, context: &mut Context) -> Option<&'a dyn Any> {
        (self.input)(payload, context)
    }

    /// `value`, the kind's Eidos value, in a payload of its carrier; a
    /// value of another type comes back.
    pub fn wrap(&self, value: AnyValue) -> Result<Payload, AnyValue> {
        (self.wrap)(self.key, value)
    }

    /// A new payload sharing `payload`'s carrier, as a node re-emitting it
    /// pushes; `None` when it carries another type.
    pub fn share(&self, payload: &Payload) -> Option<Payload> {
        (self.share)(self.key, payload)
    }

    pub fn slot(&self) -> Box<dyn OutputSlot> {
        (self.slot)(self.key)
    }

    pub fn register(&self, registry: &mut PluginRegistry) -> PluginResult<()> {
        (self.register)(registry, self.key)
    }
}

fn read<'a, C: Carrier>(payload: &'a Payload, context: &mut Context) -> Option<&'a dyn Any> {
    let carrier = payload.get_ref::<C>()?;
    carrier.note(context);
    Some(carrier.inner())
}

fn wrap<C: Carrier>(key: &'static str, value: AnyValue) -> Result<Payload, AnyValue> {
    let inner = value.downcast::<C::Inner>()?;
    Ok(C::payload(key, Arc::new(C::wrap(*inner))))
}

fn share<C: Carrier>(key: &'static str, payload: &Payload) -> Option<Payload> {
    Some(C::payload(key, payload.get_arc::<C>()?))
}

fn slot<C: Carrier>(key: &'static str) -> Box<dyn OutputSlot> {
    Box::new(Slot::<C> {
        key,
        pooled: Vec::new(),
        current: 0,
        next_replace: 0,
    })
}

/// Registers a bare carrier under its key, with its inspection.
fn foreign<C: Carrier + Inspect>(
    registry: &mut PluginRegistry,
    key: &'static str,
) -> PluginResult<()> {
    registry.register_foreign_type::<C>(key)?;
    registry.register_value_serializer::<C, _>(C::inspect);
    Ok(())
}

/// Wrappers are registered by the plugin's `types`/`values` lists.
fn registered_by_plugin(_registry: &mut PluginRegistry, _key: &'static str) -> PluginResult<()> {
    Ok(())
}

fn spec<C: Carrier>(
    key: &'static str,
    register: fn(&mut PluginRegistry, &'static str) -> PluginResult<()>,
) -> KindSpec {
    KindSpec {
        key,
        input: read::<C>,
        wrap: wrap::<C>,
        share: share::<C>,
        slot: slot::<C>,
        register,
    }
}

fn bare<C: Carrier + Inspect>(key: &'static str) -> KindSpec {
    spec::<C>(key, foreign::<C>)
}

/// The graph mapping of `kind`.
pub(crate) fn kind_spec(kind: IoKind) -> KindSpec {
    match kind {
        IoKind::Frame => spec::<FrameLease>(FRAME_TYPE_KEY, registered_by_plugin),
        IoKind::Mask => spec::<Mask>("eidos:mask", registered_by_plugin),
        IoKind::Runs => spec::<Runs>("eidos:runs", registered_by_plugin),
        IoKind::Quads => spec::<Quads>("eidos:quads", registered_by_plugin),
        IoKind::Detections => spec::<Detections>("eidos:detections", registered_by_plugin),
        IoKind::RejectedMarkers => {
            spec::<RejectedMarkers>("eidos:rejected_markers", registered_by_plugin)
        }
        IoKind::RefinedCorners => {
            spec::<RefinedCorners>("eidos:refined_corners", registered_by_plugin)
        }
        IoKind::TagPoses => spec::<TagPoses>("eidos:tag_poses", registered_by_plugin),
        IoKind::Bytes => spec::<Bytes>("eidos:bytes", registered_by_plugin),
        IoKind::Lut => spec::<LookupTable>("eidos:lut", registered_by_plugin),
        IoKind::DrawPrimitives => {
            spec::<DrawPrimitives>("eidos:draw_primitives", registered_by_plugin)
        }
        IoKind::Contours => bare::<Contours>("eidos:contours"),
        IoKind::ContourMeasurements => bare::<ContourMeasurements>("eidos:contour_measurements"),
        IoKind::ContourAnalyses => bare::<ContourAnalyses>("eidos:contour_analyses"),
        IoKind::ContourDefects => bare::<ContourDefects>("eidos:contour_defects"),
        IoKind::Circles => bare::<EnclosingCircles>("eidos:circles"),
        IoKind::QuadCandidates => bare::<QuadCandidates>("eidos:quad_candidates"),
        IoKind::Components => bare::<Components>("eidos:components"),
        IoKind::Labels => bare::<LabelImage>("eidos:labels"),
        IoKind::Pyramid => bare::<ImagePyramidOutput>("eidos:pyramid"),
        IoKind::Kernel => bare::<F32KernelConfig>("eidos:kernel"),
        IoKind::Transform => bare::<PerspectiveTransform>("eidos:transform"),
        IoKind::RemapGrid => bare::<DenseRemapMap>("eidos:remap_grid"),
        IoKind::Histogram => bare::<ColorHistogramResult>("eidos:histogram"),
        IoKind::JointHistogram => bare::<JointHistogramResult>("eidos:joint_histogram"),
        IoKind::ColorStats => bare::<ColorStatsResult>("eidos:color_stats"),
        IoKind::ColorPercentiles => bare::<ColorPercentiles>("eidos:color_percentiles"),
        IoKind::Flow => bare::<FlowObservations>("eidos:flow"),
        IoKind::SceneChange => bare::<SceneChangeScore>("eidos:scene_change"),
        IoKind::BitGrids => bare::<PackedBitGrids>("eidos:bit_grids"),
        IoKind::Correspondences => bare::<PointCorrespondences>("eidos:correspondences"),
        IoKind::Residuals => bare::<ReprojectionResiduals>("eidos:residuals"),
        IoKind::Keypoints => bare::<KeyPoints>("eidos:keypoints"),
        IoKind::Descriptors => bare::<BinaryDescriptors>("eidos:descriptors"),
        IoKind::Matches => bare::<Matches>("eidos:matches"),
    }
}

/// How a bare carrier inspects: what it holds, as a structured value.
pub(crate) trait Inspect {
    fn inspect(&self) -> Value;
}

fn field(name: &str, value: Value) -> StructFieldValue {
    StructFieldValue {
        name: name.to_owned(),
        value,
    }
}

fn record(fields: Vec<StructFieldValue>) -> Value {
    Value::Struct(fields)
}

fn int(value: impl TryInto<i64>) -> Value {
    Value::Int(value.try_into().unwrap_or(i64::MAX))
}

fn float(value: impl Into<f64>) -> Value {
    Value::Float(value.into())
}

fn text(value: String) -> Value {
    Value::String(Cow::Owned(value))
}

fn point_i(point: eidos_geometry::PointI) -> Value {
    record(vec![field("x", int(point.x)), field("y", int(point.y))])
}

fn point_f(point: eidos_geometry::PointF) -> Value {
    record(vec![field("x", float(point.x)), field("y", float(point.y))])
}

fn rect(rect: eidos_geometry::RectI) -> Value {
    record(vec![
        field("x", int(rect.x)),
        field("y", int(rect.y)),
        field("width", int(rect.width)),
        field("height", int(rect.height)),
    ])
}

fn list<T>(items: impl IntoIterator<Item = T>, each: impl Fn(T) -> Value) -> Value {
    Value::List(items.into_iter().map(each).collect())
}

impl Inspect for Contours {
    fn inspect(&self) -> Value {
        list(&self.items, |contour| {
            record(vec![field(
                "points",
                list(&contour.points, |point| point_i(*point)),
            )])
        })
    }
}

impl Inspect for ContourMeasurements {
    fn inspect(&self) -> Value {
        list(&self.items, |item| {
            record(vec![
                field("bounds", rect(item.bounds)),
                field("point_count", int(item.point_count)),
            ])
        })
    }
}

impl Inspect for ContourAnalyses {
    fn inspect(&self) -> Value {
        list(&self.items, |item| {
            record(vec![
                field("bounds", rect(item.bounds)),
                field("point_count", int(item.point_count)),
                field("area", float(item.area)),
                field("perimeter", float(item.perimeter)),
                field("shape", text(format!("{:?}", item.shape))),
            ])
        })
    }
}

impl Inspect for ContourDefects {
    fn inspect(&self) -> Value {
        list(&self.items, |defects| {
            list(&defects.items, |defect| {
                record(vec![
                    field("start", point_i(defect.start)),
                    field("end", point_i(defect.end)),
                    field("farthest", point_i(defect.farthest)),
                    field("depth", float(defect.depth)),
                ])
            })
        })
    }
}

impl Inspect for EnclosingCircles {
    fn inspect(&self) -> Value {
        list(&self.items, |circle| match circle {
            Some(circle) => record(vec![
                field("center", point_f(circle.center)),
                field("radius", float(circle.radius)),
            ]),
            None => Value::Unit,
        })
    }
}

impl Inspect for QuadCandidates {
    fn inspect(&self) -> Value {
        list(&self.items, |candidate| {
            record(vec![
                field("corners", list(candidate.quad.corners, point_f)),
                field("area", float(candidate.area)),
                field("perimeter", float(candidate.perimeter)),
                field("score", float(candidate.score)),
            ])
        })
    }
}

impl Inspect for Components {
    fn inspect(&self) -> Value {
        list(&self.items, |component| {
            record(vec![
                field("label", int(component.label)),
                field("area", int(component.area)),
                field("min_x", int(component.min_x)),
                field("min_y", int(component.min_y)),
                field("max_x", int(component.max_x)),
                field("max_y", int(component.max_y)),
            ])
        })
    }
}

impl Inspect for LabelImage {
    fn inspect(&self) -> Value {
        record(vec![
            field("width", int(self.width)),
            field("height", int(self.height)),
            field(
                "label_count",
                int(self.labels.iter().copied().max().unwrap_or(0)),
            ),
        ])
    }
}

impl Inspect for ImagePyramidOutput {
    fn inspect(&self) -> Value {
        list(&self.levels, |level| {
            let (width, height) = frame_size(level.as_frame());
            record(vec![
                field("width", int(width)),
                field("height", int(height)),
            ])
        })
    }
}

impl Inspect for F32KernelConfig {
    fn inspect(&self) -> Value {
        record(vec![
            field("width", int(self.width)),
            field("height", int(self.height)),
            field("anchor_x", int(self.anchor_x)),
            field("anchor_y", int(self.anchor_y)),
            field("scale", float(self.scale)),
            field("offset", float(self.offset)),
            field("kernel", list(&self.kernel, |weight| float(*weight))),
        ])
    }
}

impl Inspect for PerspectiveTransform {
    fn inspect(&self) -> Value {
        list(self.m, |row| list(row, float))
    }
}

impl Inspect for DenseRemapMap {
    fn inspect(&self) -> Value {
        record(vec![
            field("width", int(self.width)),
            field("height", int(self.height)),
        ])
    }
}

impl Inspect for ColorHistogramResult {
    fn inspect(&self) -> Value {
        record(vec![
            field("channel_count", int(self.channel_count)),
            field(
                "channels",
                list(&self.channels[..self.channel_count.min(4)], |bins| {
                    list(bins, |count| int(*count))
                }),
            ),
        ])
    }
}

impl Inspect for JointHistogramResult {
    fn inspect(&self) -> Value {
        record(vec![
            field("first_channel", int(self.first_channel)),
            field("second_channel", int(self.second_channel)),
            field("bins", int(self.bins.len())),
            field(
                "total",
                int(self.bins.iter().map(|count| u64::from(*count)).sum::<u64>()),
            ),
        ])
    }
}

impl Inspect for ColorStatsResult {
    fn inspect(&self) -> Value {
        let channels = self.channel_count.min(4);
        record(vec![
            field("channel_count", int(self.channel_count)),
            field("count", int(self.count)),
            field("mean", list(&self.mean[..channels], |value| float(*value))),
            field(
                "stddev",
                list(&self.stddev[..channels], |value| float(*value)),
            ),
            field("min", list(&self.min[..channels], |value| int(*value))),
            field("max", list(&self.max[..channels], |value| int(*value))),
        ])
    }
}

impl Inspect for ColorPercentiles {
    fn inspect(&self) -> Value {
        let channels = self.channel_count.min(4);
        record(vec![
            field("channel_count", int(self.channel_count)),
            field("p50", list(&self.p50[..channels], |value| int(*value))),
            field("p90", list(&self.p90[..channels], |value| int(*value))),
        ])
    }
}

impl Inspect for FlowObservations {
    fn inspect(&self) -> Value {
        list(&self.items, |observation| {
            let flow = observation.flow;
            record(vec![
                field("x", float(flow.start.x)),
                field("y", float(flow.start.y)),
                field("dx", float(flow.dx)),
                field("dy", float(flow.dy)),
                field("status", text(format!("{:?}", observation.status))),
                field("error", float(observation.error)),
            ])
        })
    }
}

impl Inspect for KeyPoints {
    fn inspect(&self) -> Value {
        list(&self.items, |k| {
            text(format!(
                "x {} y {} size {} angle {} response {} octave {}",
                k.x, k.y, k.size, k.angle, k.response, k.octave
            ))
        })
    }
}

impl Inspect for BinaryDescriptors {
    fn inspect(&self) -> Value {
        list(0..self.len(), |row| {
            let mut bytes = vec![0u8; self.bytes_per_row()];
            self.row_bytes(row, &mut bytes);
            text(bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
        })
    }
}

impl Inspect for Matches {
    fn inspect(&self) -> Value {
        list(&self.items, |m| {
            text(format!(
                "query {} train {} distance {}",
                m.query_index, m.train_index, m.distance
            ))
        })
    }
}

impl Inspect for SceneChangeScore {
    fn inspect(&self) -> Value {
        record(vec![
            field("width", int(self.width)),
            field("height", int(self.height)),
            field("changed_pixels", int(self.changed_pixels)),
            field("changed_fraction", float(self.changed_fraction)),
            field("mean_abs_delta", float(self.mean_abs_delta)),
            field("normalized_score", float(self.normalized_score)),
            field("max_delta", int(self.max_delta)),
            field("high_delta_pixels", int(self.high_delta_pixels)),
        ])
    }
}

impl Inspect for PackedBitGrids {
    fn inspect(&self) -> Value {
        list(&self.items, |packed| list(packed, |byte| int(*byte)))
    }
}

impl Inspect for PointCorrespondences {
    fn inspect(&self) -> Value {
        record(vec![
            field("object_points", int(self.object.len())),
            field("image_points", int(self.image.len())),
        ])
    }
}

impl Inspect for ReprojectionResiduals {
    fn inspect(&self) -> Value {
        record(vec![
            field("rms", float(self.rms)),
            field(
                "residuals",
                list(&self.residuals, |(du, dv)| list([*du, *dv], float)),
            ),
        ])
    }
}

/// Inspection of the wrapper kinds the plugin registers without a
/// structured schema.
pub(crate) fn bytes_inspection(bytes: &Bytes) -> Value {
    record(vec![field("len", int(bytes.bytes.len()))])
}

pub(crate) fn lut_inspection(lut: &LookupTable) -> Value {
    list(lut.table, int)
}

pub(crate) fn draw_primitives_inspection(primitives: &DrawPrimitives) -> Value {
    record(vec![field("count", int(primitives.primitives.len()))])
}
