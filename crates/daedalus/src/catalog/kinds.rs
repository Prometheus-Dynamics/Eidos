//! How each catalog `IoKind` travels in a graph.
//!
//! A kind's values carry one Rust value, its carrier: the Eidos value
//! itself, or a wrapper from [`crate::types`] that adds what the graph needs
//! beside it (a mask's pyramid placement, the frame size quads and detections
//! refer to). A node reads an input as the Eidos value inside its carrier and
//! hands the op the Eidos value inside each output carrier.
//!
//! Every kind's key is `eidos:<kind name>` (`eidos:contours`), except frames,
//! which use [`styx_daedalus::FRAME_KEY`] (`"styx:frame"`). [`kind_spec`]
//! matches every kind, so a kind added to the catalog fails to build here
//! until it is mapped.

use std::any::Any;
use std::sync::Arc;

use daedalus::host::{HostValue, ValueSerializers};
use daedalus::layers::value::{Owner, Value};
use daedalus_abi::{SharedForeign, Slot as AbiSlot, SlotState, StepCx, retain_foreign};
use daedalus_registry::TypeRef;
use daedalus_runner::{
    InsideShelf, UNSTAMPED, hand_bytes, hand_inside, inside_view, is_inside, put_foreign,
    put_inline, put_shared, put_typed, typed_view,
};
use daedalus_types::{TypeKey, WireForm};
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

use crate::frames::{FrameRead, StyxFrame, read_frame, styx_frame};
use crate::support::frame_size;
use crate::types::{
    Bytes, Detections, DrawPrimitives, FRAME_TYPE_KEY, FrameStamp, LookupTable, Mask,
    PyramidPlacement, Quads, RefinedCorners, RejectedMarkers, Runs, TagPoses,
};

/// What a node's inputs tell its outputs: the frame size, where a mask or
/// run image sits in its pyramid, and the frame size coordinates refer to.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Context {
    frame: Option<(u32, u32)>,
    placement: Option<PyramidPlacement>,
    frame_dims: Option<(u32, u32)>,
    /// The first input frame's own stamp.
    frame_stamp: Option<FrameStamp>,
    /// The first stamped input's stamp.
    stamp: Option<FrameStamp>,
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

    /// Notes a stamped input's stamp; a zero stamp (not from a frame) tells
    /// nothing.
    fn note_stamp(&mut self, stamp: FrameStamp) {
        if stamp != FrameStamp::default() {
            self.stamp.get_or_insert(stamp);
        }
    }

    /// The stamp an output found from this node's inputs carries: an input
    /// frame's own, else the first stamped input's.
    fn stamp(&self) -> FrameStamp {
        self.frame_stamp.or(self.stamp).unwrap_or_default()
    }
}

/// An Eidos value of some kind, type-erased.
pub type AnyValue = Box<dyn Any + Send + Sync>;

/// The Eidos value a cell or [`Value`] carries, read in place: borrowed from
/// the carrier, owned (decoded from a plugin-boundary wire form), or a frame
/// (a `styx:frame` handle, [`FrameValue`]).
pub enum ValueRef<'a> {
    Borrowed(&'a dyn Any),
    Owned(AnyValue),
    Frame(FrameValue),
}

impl ValueRef<'_> {
    /// The Eidos value: the carrier's, or for a frame its [`FrameLease`]
    /// (a frame of this build with `()` metadata) or its [`StyxFrame`].
    pub fn get(&self) -> &dyn Any {
        match self {
            Self::Borrowed(value) => *value,
            Self::Owned(value) => &**value,
            Self::Frame(FrameValue::Lease(lease)) => lease,
            Self::Frame(FrameValue::Other(frame)) => frame,
        }
    }

    /// The frame, read in place for a call ([`FrameValue::read`]); `None`
    /// for a value of another kind.
    pub fn frame(&self) -> Option<Result<FrameRead<'_>, eidos_core::EidosError>> {
        match self {
            Self::Borrowed(_) | Self::Owned(_) => None,
            Self::Frame(frame) => Some(frame.read()),
        }
    }
}

/// A frame on a catalog node's input: a share of its lease (one atomic
/// increment) for a frame of this build with `()` metadata, else the frame
/// itself (one count), read through [`read_frame`]. Nothing is copied.
pub enum FrameValue {
    Lease(FrameLease),
    Other(StyxFrame),
}

impl FrameValue {
    /// The frame read in place for one call ([`read_frame`]): its
    /// [`FrameRead::frame_ref`] is what the op reads.
    pub fn read(&self) -> Result<FrameRead<'_>, eidos_core::EidosError> {
        match self {
            Self::Lease(lease) => Ok(FrameRead::of_lease(lease)),
            Self::Other(frame) => read_frame(frame),
        }
    }
}

/// A kind's carrier value.
pub(crate) trait Carrier: Send + Sync + Sized + 'static {
    /// The Eidos value ops read and write.
    type Inner: Any;

    /// An empty value an op fills.
    fn empty() -> EidosResult<Self>;
    /// `inner` on its own: a mask covering its whole frame, quads and
    /// detections of an unknown frame size.
    fn wrap(inner: Self::Inner) -> Self;
    fn into_inner(self) -> Self::Inner;
    fn inner(&self) -> &Self::Inner;
    fn inner_mut(&mut self) -> &mut Self::Inner;
    /// What an input of this kind tells the outputs.
    fn note(&self, _context: &mut Context) {}
    /// Completes an output after the op wrote it.
    fn finish(&mut self, _context: &Context) {}
    /// Wraps `carrier` as a typed Daedalus [`Value`].
    fn into_value(carrier: Arc<Self>) -> Value {
        Value {
            ty: UNSTAMPED.0,
            space: UNSTAMPED.1,
            owner: Owner::Typed(carrier),
        }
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

            fn into_inner(self) -> Self {
                self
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

fn full_frame(width: u32, height: u32) -> PyramidPlacement {
    PyramidPlacement {
        level: 0,
        width,
        height,
        frame_width: width,
        frame_height: height,
        ..PyramidPlacement::default()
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

    fn into_inner(self) -> Self::Inner {
        self.mask
    }

    fn inner(&self) -> &Self::Inner {
        &self.mask
    }

    fn inner_mut(&mut self) -> &mut Self::Inner {
        &mut self.mask
    }

    fn note(&self, context: &mut Context) {
        context.placement.get_or_insert(self.placement);
        context.note_stamp(self.placement.stamp);
    }

    /// A mask the size of an input mask keeps its placement; any other is a
    /// full-frame mask.
    fn finish(&mut self, context: &Context) {
        let (width, height) = frame_size(self.mask.as_frame());
        self.placement = match context.placement {
            Some(placement) if (placement.width, placement.height) == (width, height) => placement,
            _ => full_frame(width, height),
        };
        self.placement.stamp = context.stamp();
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

    fn into_inner(self) -> Self::Inner {
        self.runs
    }

    fn inner(&self) -> &Self::Inner {
        &self.runs
    }

    fn inner_mut(&mut self) -> &mut Self::Inner {
        &mut self.runs
    }

    fn note(&self, context: &mut Context) {
        context.placement.get_or_insert(self.placement);
        context.note_stamp(self.placement.stamp);
    }

    fn finish(&mut self, context: &Context) {
        self.placement = context
            .placement
            .or(context
                .frame
                .map(|(width, height)| full_frame(width, height)))
            .unwrap_or_default();
        self.placement.stamp = context.stamp();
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

            fn into_inner(self) -> Self::Inner {
                self.$field
            }

            fn inner(&self) -> &Self::Inner {
                &self.$field
            }

            fn inner_mut(&mut self) -> &mut Self::Inner {
                &mut self.$field
            }

            /// A zero size is unknown and tells nothing.
            fn note(&self, context: &mut Context) {
                context.note_stamp(self.stamp);
                if self.frame_width > 0 && self.frame_height > 0 {
                    context
                        .frame_dims
                        .get_or_insert((self.frame_width, self.frame_height));
                }
            }

            fn finish(&mut self, context: &Context) {
                (self.frame_width, self.frame_height) = context.frame_dims().unwrap_or_default();
                self.stamp = context.stamp();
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

            fn into_inner(self) -> Self::Inner {
                self.$field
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
        // Without covariances or metadata (the pose node sets them).
        Self {
            poses: inner,
            ..Self::default()
        }
    }

    fn into_inner(self) -> Self::Inner {
        self.poses
    }

    fn inner(&self) -> &Self::Inner {
        &self.poses
    }

    fn inner_mut(&mut self) -> &mut Self::Inner {
        &mut self.poses
    }

    fn note(&self, context: &mut Context) {
        context.note_stamp(self.stamp);
    }

    fn finish(&mut self, context: &Context) {
        self.stamp = context.stamp();
    }
}

/// A wrapper found on a frame: it carries the stamp of the frame the node's
/// inputs came from ([`FrameStamp`]).
macro_rules! stamped_carrier {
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

            fn into_inner(self) -> Self::Inner {
                self.$field
            }

            fn inner(&self) -> &Self::Inner {
                &self.$field
            }

            fn inner_mut(&mut self) -> &mut Self::Inner {
                &mut self.$field
            }

            fn note(&self, context: &mut Context) {
                context.note_stamp(self.stamp);
            }

            fn finish(&mut self, context: &Context) {
                self.stamp = context.stamp();
            }
        }
    )*};
}

stamped_carrier! {
    RejectedMarkers, items: Vec<eidos_aruco::RejectedMarker>;
    RefinedCorners, corners: eidos_aruco::RefinedCorners;
}

wrapper_carrier! {
    Bytes, bytes: Vec<u8>;
    LookupTable, table: [u8; 256];
    DrawPrimitives, primitives: Vec<eidos_draw::DrawPrimitive>;
}

/// Most outputs a node keeps for reuse; more in flight than this and the
/// oldest is replaced instead of kept.
const MAX_POOLED: usize = 4;

/// How a catalog step's output port writes its cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "dylib"), allow(dead_code))]
pub(crate) enum OutputMode {
    /// In-process `CpuBackend`: writes `Owner::Typed(Arc<C>)`.
    InProcess,
    /// Inside a `cdylib` plugin on an internal plugin-to-plugin edge: hands
    /// `Arc<C>` over via `daedalus_runner::hand_inside` with zero copy.
    PluginInside,
    /// Inside a `cdylib` plugin crossing the host boundary: encodes `WireForm`
    /// inline (<= 16 bytes) or via `daedalus_runner::hand_bytes`.
    PluginWire,
}

/// Packed wire encoder for carriers implementing [`WireForm`].
struct WireOps<C> {
    len: fn(&C) -> usize,
    write: fn(&C, &mut [u8]) -> usize,
}

impl<C> Clone for WireOps<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C> Copy for WireOps<C> {}

/// Encodes `value` into `cell` across the plugin boundary using its [`WireForm`]:
/// inline when `<= 16` bytes, else handed over through `wire_pool` (zero alloc
/// once warm, matching `daedalus-cpu`'s `write_wire` + `hand_wire`).
#[cfg(feature = "dylib")]
pub(crate) fn write_wire_to_cell<T: WireForm>(
    value: &T,
    wire_pool: &mut Vec<Arc<Vec<u8>>>,
    cx: &mut StepCx,
    output_index: usize,
    cell: &mut AbiSlot,
) {
    let ops = WireOps {
        len: T::cell_len,
        write: T::write_cell,
    };
    write_wire_ops(value, ops, wire_pool, cx, output_index, cell);
}

fn write_wire_ops<C>(
    value: &C,
    wire: WireOps<C>,
    wire_pool: &mut Vec<Arc<Vec<u8>>>,
    cx: &mut StepCx,
    output_index: usize,
    cell: &mut AbiSlot,
) {
    let len = (wire.len)(value);
    let mut inline = [0u8; 16];
    if let Some(room) = inline.get_mut(..len) {
        let written = (wire.write)(value, room);
        let _ = put_inline(cell, UNSTAMPED.0, UNSTAMPED.1, &inline[..written]);
        return;
    }
    let free = wire_pool
        .iter()
        .position(|held| held.len() == len && Arc::strong_count(held) == 1)
        .map(|at| wire_pool.swap_remove(at));
    let mut bytes = free.unwrap_or_else(|| Arc::new(vec![0u8; len]));
    let Some(room) = Arc::get_mut(&mut bytes) else {
        return;
    };
    room.resize(len, 0);
    let written = (wire.write)(value, room);
    room.truncate(written);
    wire_pool.push(Arc::clone(&bytes));
    if wire_pool.len() > MAX_POOLED {
        wire_pool.swap_remove(0);
    }
    if let Err(bytes) = hand_bytes(bytes, cx, output_index, cell) {
        put_shared(cell, UNSTAMPED.0, UNSTAMPED.1, Arc::from(bytes.as_slice()));
    }
}

/// One output port of a node: pooled carriers, rewritten in place once the
/// graph has dropped them.
pub(crate) trait OutputSlot: Send {
    /// A free carrier's Eidos value, for the op to write.
    fn prepare(&mut self) -> Result<&mut dyn Any, &'static str>;
    /// Completes the prepared carrier and writes it into `cell`.
    fn push(
        &mut self,
        cell: &mut AbiSlot,
        cx: &mut StepCx,
        output_index: usize,
        context: &Context,
    ) -> Result<(), &'static str>;
}

struct PooledSlot<C> {
    pooled: Vec<Arc<C>>,
    current: usize,
    next_replace: usize,
    mode: OutputMode,
    inside_shelf: InsideShelf<Arc<C>>,
    wire_pool: Vec<Arc<Vec<u8>>>,
    wire: Option<WireOps<C>>,
}

impl<C: Carrier> OutputSlot for PooledSlot<C> {
    fn prepare(&mut self) -> Result<&mut dyn Any, &'static str> {
        let index = match self
            .pooled
            .iter_mut()
            .position(|carrier| Arc::get_mut(carrier).is_some())
        {
            Some(index) => index,
            None if self.pooled.len() < MAX_POOLED => {
                let empty = C::empty().map_err(|_| "eidos output allocation failed")?;
                self.pooled.push(Arc::new(empty));
                self.pooled.len() - 1
            }
            None => {
                let index = self.next_replace % MAX_POOLED;
                self.next_replace = self.next_replace.wrapping_add(1);
                let empty = C::empty().map_err(|_| "eidos output allocation failed")?;
                self.pooled[index] = Arc::new(empty);
                index
            }
        };
        self.current = index;
        match Arc::get_mut(&mut self.pooled[index]) {
            Some(carrier) => Ok(carrier.inner_mut()),
            None => Err("pooled output is shared"),
        }
    }

    fn push(
        &mut self,
        cell: &mut AbiSlot,
        cx: &mut StepCx,
        output_index: usize,
        context: &Context,
    ) -> Result<(), &'static str> {
        let Some(carrier) = self.pooled.get_mut(self.current) else {
            return Err("eidos output was not prepared");
        };
        if let Some(value) = Arc::get_mut(carrier) {
            value.finish(context);
        }
        match self.mode {
            OutputMode::InProcess => {
                put_typed(cell, UNSTAMPED.0, UNSTAMPED.1, Arc::clone(carrier));
            }
            OutputMode::PluginInside => {
                hand_inside(
                    Arc::clone(carrier),
                    Some(&self.inside_shelf),
                    cx,
                    output_index,
                    cell,
                )
                .map_err(|_| "host lent no hand-over room for plugin output")?;
            }
            OutputMode::PluginWire => {
                let Some(wire) = self.wire else {
                    return Err(
                        "eidos catalog output has no wire form to cross the plugin boundary",
                    );
                };
                write_wire_ops(
                    &**carrier,
                    wire,
                    &mut self.wire_pool,
                    cx,
                    output_index,
                    cell,
                );
            }
        }
        Ok(())
    }
}

/// One frame output of a node in [`FrameSlot`]: a lease the op writes, or
/// the frame last pushed, while the graph may still hold it.
enum FrameOut {
    Free(FrameLease),
    Out(StyxFrame),
    /// Neither, for a moment (or for good when making a value of a lease
    /// failed): refilled with a new frame on the next prepare.
    Taken,
}

/// A frame output port: its own frames, refilled in place once the graph
/// has let them go ([`StyxFrame::try_reclaim`] gives the lease back,
/// writable and renewed, when this slot holds the frame's only count), so a
/// running node allocates nothing for its frames.
struct FrameSlot {
    pooled: Vec<FrameOut>,
    current: usize,
    next_replace: usize,
}

impl FrameSlot {
    fn empty() -> Result<FrameLease, &'static str> {
        eidos_frame::allocate(FourCc::R8, 1, 1).map_err(|_| "eidos output allocation failed")
    }

    /// Takes back every pushed frame the graph has let go.
    fn reclaim(&mut self) {
        for out in &mut self.pooled {
            if matches!(out, FrameOut::Out(_)) {
                let FrameOut::Out(frame) = core::mem::replace(out, FrameOut::Taken) else {
                    unreachable!("matched just above");
                };
                *out = match frame.try_reclaim::<()>() {
                    Ok(lease) => FrameOut::Free(lease),
                    Err(frame) => FrameOut::Out(frame),
                };
            }
        }
    }
}

impl OutputSlot for FrameSlot {
    fn prepare(&mut self) -> Result<&mut dyn Any, &'static str> {
        self.reclaim();
        let free = self
            .pooled
            .iter()
            .position(|out| !matches!(out, FrameOut::Out(_)));
        let index = match free {
            Some(index) => index,
            None if self.pooled.len() < MAX_POOLED => {
                self.pooled.push(FrameOut::Free(Self::empty()?));
                self.pooled.len() - 1
            }
            None => {
                let index = self.next_replace % MAX_POOLED;
                self.next_replace = self.next_replace.wrapping_add(1);
                self.pooled[index] = FrameOut::Free(Self::empty()?);
                index
            }
        };
        self.current = index;
        let out = &mut self.pooled[index];
        if matches!(out, FrameOut::Taken) {
            *out = FrameOut::Free(Self::empty()?);
        }
        match out {
            FrameOut::Free(lease) => Ok(lease),
            FrameOut::Out(_) | FrameOut::Taken => Err("pooled output frame is shared"),
        }
    }

    fn push(
        &mut self,
        cell: &mut AbiSlot,
        cx: &mut StepCx,
        output_index: usize,
        _context: &Context,
    ) -> Result<(), &'static str> {
        let Some(out) = self.pooled.get_mut(self.current) else {
            return Err("eidos output was not prepared");
        };
        let FrameOut::Free(lease) = core::mem::replace(out, FrameOut::Taken) else {
            return Err("eidos output frame was already pushed");
        };
        let frame = styx_frame(lease).ok_or("eidos output frame size overflowed")?;
        if daedalus_abi::foreign_made_here(frame.shared())
            && cx.foreign_room(output_index).is_some()
        {
            let handle = frame.handle();
            daedalus_runner::put(cell, AbiSlot::EMPTY);
            if daedalus_abi::output_foreign(cx, cell, output_index, handle).is_err() {
                return Err("host lent no foreign room for output frame");
            }
        } else {
            put_foreign(cell, UNSTAMPED.0, UNSTAMPED.1, frame.shared().clone());
        }
        *out = FrameOut::Out(frame);
        Ok(())
    }
}

/// How one kind travels: its key, how a cell or value reads as the Eidos
/// value, how outputs are pooled and pushed, and its serializer registration.
#[derive(Clone, Copy)]
pub(crate) struct KindSpec {
    pub key: &'static str,
    read_slot: for<'a> fn(&'a AbiSlot, &mut Context) -> Option<ValueRef<'a>>,
    read_wire_slot: for<'a> fn(&'a AbiSlot, &mut Context) -> Option<ValueRef<'a>>,
    read_value: for<'a> fn(&'a Value, &mut Context) -> Option<ValueRef<'a>>,
    wrap: fn(AnyValue) -> Result<Value, AnyValue>,
    share: fn(&Value) -> Option<Value>,
    feed_host: fn(&mut daedalus::host::Host<'_>, &str, &'static str, &Value) -> Result<(), String>,
    slot: fn(OutputMode) -> Box<dyn OutputSlot>,
    register_serializer: fn(&mut ValueSerializers, &'static str),
}

impl KindSpec {
    /// The port's type reference: the kind's key.
    pub fn type_ref(&self) -> TypeRef {
        TypeRef::Key(TypeKey::new(self.key))
    }

    /// The Eidos value `cell` carries (in-process typed or plugin-internal),
    /// noting what it tells the outputs; `None` when empty or wrong type.
    pub fn read_slot<'a>(&self, cell: &'a AbiSlot, context: &mut Context) -> Option<ValueRef<'a>> {
        (self.read_slot)(cell, context)
    }

    /// The Eidos value `cell` carries across a plugin boundary (foreign handle,
    /// plugin-internal hand-over, or packed `WireForm` bytes).
    pub fn read_wire_slot<'a>(
        &self,
        cell: &'a AbiSlot,
        context: &mut Context,
    ) -> Option<ValueRef<'a>> {
        (self.read_wire_slot)(cell, context)
    }

    /// The Eidos value `value` carries, noting what it tells the outputs;
    /// `None` when it carries another type.
    pub fn read_value<'a>(&self, value: &'a Value, context: &mut Context) -> Option<ValueRef<'a>> {
        (self.read_value)(value, context)
    }

    /// `value`, the kind's Eidos value, in a [`Value`] of its carrier; a
    /// value of another type comes back.
    pub fn wrap(&self, value: AnyValue) -> Result<Value, AnyValue> {
        (self.wrap)(value)
    }

    /// A new [`Value`] sharing `value`'s carrier; `None` when it carries
    /// another type.
    pub fn share(&self, value: &Value) -> Option<Value> {
        (self.share)(value)
    }

    /// Feeds `value` into `host` on input `port`: the carrier under this
    /// kind's key (`Host::feed_typed_as`), or for a frame the foreign feed
    /// (`Host::feed_foreign`).
    pub fn feed_host(
        &self,
        host: &mut daedalus::host::Host<'_>,
        port: &str,
        value: &Value,
    ) -> Result<(), String> {
        let spec = host
            .ports()
            .find(port)
            .ok_or_else(|| format!("port {port}: no such input"))?;
        if spec.key.as_str() != self.key {
            return Err(format!(
                "port {port}: takes `{}`, not `{}`",
                spec.key.as_str(),
                self.key
            ));
        }
        (self.feed_host)(host, port, self.key, value)
    }

    pub fn slot(&self, mode: OutputMode) -> Box<dyn OutputSlot> {
        (self.slot)(mode)
    }

    pub fn register_serializer(&self, serializers: &mut ValueSerializers) {
        (self.register_serializer)(serializers, self.key);
    }
}

fn read_slot<'a, C: Carrier>(cell: &'a AbiSlot, context: &mut Context) -> Option<ValueRef<'a>> {
    if cell.state != SlotState::Full as u32 {
        return None;
    }
    let carrier = if is_inside(cell) {
        inside_view::<C>(cell)?
    } else {
        typed_view::<C>(cell)?
    };
    carrier.note(context);
    Some(ValueRef::Borrowed(carrier.inner()))
}

fn read_wire_slot<'a, C: Carrier + WireForm>(
    cell: &'a AbiSlot,
    context: &mut Context,
) -> Option<ValueRef<'a>>
where
    C::Inner: Send + Sync + 'static,
{
    if cell.state != SlotState::Full as u32 {
        return None;
    }
    if is_inside(cell) {
        let carrier = inside_view::<C>(cell)?;
        carrier.note(context);
        return Some(ValueRef::Borrowed(carrier.inner()));
    }
    let bytes = cell.bytes()?;
    let carrier = C::read_cell(bytes)?;
    carrier.note(context);
    Some(ValueRef::Owned(Box::new(carrier.into_inner())))
}

/// The carrier a value holds as it is (`Owner::Typed`, as [`Carrier::into_value`]
/// makes it), borrowed: [`ValueRef::Borrowed`] outlives a [`Value::read`].
fn read_value<'a, C: Carrier>(value: &'a Value, context: &mut Context) -> Option<ValueRef<'a>> {
    let Owner::Typed(payload) = &value.owner else {
        return None;
    };
    let carrier = payload.downcast_ref::<C>()?;
    carrier.note(context);
    Some(ValueRef::Borrowed(carrier.inner()))
}

fn wrap<C: Carrier>(value: AnyValue) -> Result<Value, AnyValue> {
    let inner = value.downcast::<C::Inner>()?;
    Ok(C::into_value(Arc::new(C::wrap(*inner))))
}

fn share<C: Carrier>(value: &Value) -> Option<Value> {
    value.read(|_: &C| ())?;
    Some(value.clone_inline())
}

fn feed_host<C: Carrier>(
    host: &mut daedalus::host::Host<'_>,
    port: &str,
    key: &'static str,
    value: &Value,
) -> Result<(), String> {
    let Owner::Typed(payload) = &value.owner else {
        return Err(format!("port {port}: value is not typed"));
    };
    let payload: Arc<dyn core::any::Any + Send + Sync> = Arc::clone(payload);
    let carrier = payload
        .downcast::<C>()
        .map_err(|_| format!("port {port}: carrier type mismatch"))?;
    // The carrier is another crate's type with no `Typed` impl: it goes in
    // under this kind's key, which Daedalus checks against the port's.
    host.feed_typed_as(port, key, carrier)
        .map_err(|err| format!("{err:?}"))?;
    Ok(())
}

/// The frame a `styx:frame` handle names (a share of its lease when this
/// build made it with `()` metadata), noting its size; `None` for a handle
/// that is not a `styx:frame`. A frame this process cannot read faults when
/// the node reads it ([`FrameValue::read`]).
fn frame_value(shared: SharedForeign, context: &mut Context) -> Option<FrameValue> {
    let frame = StyxFrame::checked(shared).ok()?;
    context.frame_stamp.get_or_insert(FrameStamp::of(&frame));
    let lease = frame
        .lease()
        .filter(|lease| lease.is::<()>())
        .and_then(|lease| lease.share().downcast::<()>().ok());
    Some(match lease {
        Some(lease) => {
            context.frame.get_or_insert(frame_size(&lease));
            FrameValue::Lease(lease)
        }
        None => {
            let entry = frame.entry();
            context.frame.get_or_insert((entry.width, entry.height));
            FrameValue::Other(frame)
        }
    })
}

fn read_frame_slot<'a>(cell: &'a AbiSlot, context: &mut Context) -> Option<ValueRef<'a>> {
    if cell.state != SlotState::Full as u32 {
        return None;
    }
    frame_value(retain_foreign(cell)?, context).map(ValueRef::Frame)
}

fn read_frame_value<'a>(value: &'a Value, context: &mut Context) -> Option<ValueRef<'a>> {
    let Owner::Foreign(shared) = &value.owner else {
        return None;
    };
    frame_value(shared.clone(), context).map(ValueRef::Frame)
}

fn wrap_frame(value: AnyValue) -> Result<Value, AnyValue> {
    let lease = value.downcast::<FrameLease>()?;
    // A lease of a pool whose buffer size overflows is one no pool can make.
    let Some(frame) = styx_frame(*lease) else {
        unreachable!("an Eidos frame's pool has a representable buffer size");
    };
    Ok(Value {
        ty: UNSTAMPED.0,
        space: UNSTAMPED.1,
        owner: Owner::Foreign(frame.into_shared()),
    })
}

fn share_frame(value: &Value) -> Option<Value> {
    let Owner::Foreign(shared) = &value.owner else {
        return None;
    };
    StyxFrame::checked(shared.clone()).ok()?;
    Some(value.clone_inline())
}

fn feed_frame(
    host: &mut daedalus::host::Host<'_>,
    port: &str,
    _key: &'static str,
    value: &Value,
) -> Result<(), String> {
    let Owner::Foreign(shared) = &value.owner else {
        return Err(format!("port {port}: value is not a frame"));
    };
    let frame = StyxFrame::checked(shared.clone()).map_err(|err| format!("port {port}: {err}"))?;
    host.feed_foreign(port, frame.handle())
        .map_err(|err| format!("{err:?}"))?;
    Ok(())
}

fn frame_slot(_mode: OutputMode) -> Box<dyn OutputSlot> {
    Box::new(FrameSlot {
        pooled: Vec::new(),
        current: 0,
        next_replace: 0,
    })
}

fn slot<C: Carrier>(mode: OutputMode) -> Box<dyn OutputSlot> {
    Box::new(PooledSlot::<C> {
        pooled: Vec::new(),
        current: 0,
        next_replace: 0,
        mode,
        inside_shelf: InsideShelf::default(),
        wire_pool: Vec::new(),
        wire: None,
    })
}

fn slot_wire<C: Carrier + WireForm>(mode: OutputMode) -> Box<dyn OutputSlot> {
    Box::new(PooledSlot::<C> {
        pooled: Vec::new(),
        current: 0,
        next_replace: 0,
        mode,
        inside_shelf: InsideShelf::default(),
        wire_pool: Vec::new(),
        wire: Some(WireOps {
            len: C::cell_len,
            write: C::write_cell,
        }),
    })
}

/// Registers a bare carrier's inspection serializer under its key.
fn register_bare<C: Carrier + Inspect>(serializers: &mut ValueSerializers, key: &'static str) {
    serializers.insert_both_for_key(
        &TypeKey::new(key),
        Box::new(|value: &Value| value.read(C::inspect)),
        Box::new(|_| None),
    );
}

/// Wrapper kinds register their serializers in `crate::types::register_serializers`.
fn registered_elsewhere(_serializers: &mut ValueSerializers, _key: &'static str) {}

fn spec<C: Carrier>(
    key: &'static str,
    register_serializer: fn(&mut ValueSerializers, &'static str),
) -> KindSpec {
    KindSpec {
        key,
        read_slot: read_slot::<C>,
        read_wire_slot: read_slot::<C>,
        read_value: read_value::<C>,
        wrap: wrap::<C>,
        share: share::<C>,
        feed_host: feed_host::<C>,
        slot: slot::<C>,
        register_serializer,
    }
}

fn spec_wire<C: Carrier + WireForm>(
    key: &'static str,
    register_serializer: fn(&mut ValueSerializers, &'static str),
) -> KindSpec
where
    C::Inner: Send + Sync + 'static,
{
    KindSpec {
        key,
        read_slot: read_slot::<C>,
        read_wire_slot: read_wire_slot::<C>,
        read_value: read_value::<C>,
        wrap: wrap::<C>,
        share: share::<C>,
        feed_host: feed_host::<C>,
        slot: slot_wire::<C>,
        register_serializer,
    }
}

fn bare<C: Carrier + Inspect>(key: &'static str) -> KindSpec {
    spec::<C>(key, register_bare::<C>)
}

/// The graph mapping of `kind`.
pub(crate) fn kind_spec(kind: IoKind) -> KindSpec {
    match kind {
        IoKind::Frame => KindSpec {
            key: FRAME_TYPE_KEY,
            read_slot: read_frame_slot,
            read_wire_slot: read_frame_slot,
            read_value: read_frame_value,
            wrap: wrap_frame,
            share: share_frame,
            feed_host: feed_frame,
            slot: frame_slot,
            register_serializer: registered_elsewhere,
        },
        IoKind::Mask => spec_wire::<Mask>("eidos:mask", registered_elsewhere),
        IoKind::Runs => spec::<Runs>("eidos:runs", registered_elsewhere),
        IoKind::Quads => spec_wire::<Quads>("eidos:quads", registered_elsewhere),
        IoKind::Detections => spec_wire::<Detections>("eidos:detections", registered_elsewhere),
        IoKind::RejectedMarkers => {
            spec_wire::<RejectedMarkers>("eidos:rejected_markers", registered_elsewhere)
        }
        IoKind::RefinedCorners => {
            spec_wire::<RefinedCorners>("eidos:refined_corners", registered_elsewhere)
        }
        IoKind::TagPoses => spec_wire::<TagPoses>("eidos:tag_poses", registered_elsewhere),
        IoKind::Bytes => spec_wire::<Bytes>("eidos:bytes", registered_elsewhere),
        IoKind::Lut => spec_wire::<LookupTable>("eidos:lut", registered_elsewhere),
        IoKind::DrawPrimitives => {
            spec::<DrawPrimitives>("eidos:draw_primitives", registered_elsewhere)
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

/// How a bare carrier inspects: what it holds, as a structured [`HostValue`].
pub(crate) trait Inspect {
    fn inspect(&self) -> HostValue;
}

fn field(name: &str, value: HostValue) -> (String, HostValue) {
    (name.to_owned(), value)
}

fn record(fields: Vec<(String, HostValue)>) -> HostValue {
    HostValue::Struct(fields)
}

fn int(value: impl TryInto<i64>) -> HostValue {
    HostValue::Int(value.try_into().unwrap_or(i64::MAX))
}

fn float(value: impl Into<f64>) -> HostValue {
    HostValue::Float(value.into())
}

fn text(value: String) -> HostValue {
    HostValue::Text(value)
}

fn point_i(point: eidos_geometry::PointI) -> HostValue {
    record(vec![field("x", int(point.x)), field("y", int(point.y))])
}

fn point_f(point: eidos_geometry::PointF) -> HostValue {
    record(vec![field("x", float(point.x)), field("y", float(point.y))])
}

fn rect(rect: eidos_geometry::RectI) -> HostValue {
    record(vec![
        field("x", int(rect.x)),
        field("y", int(rect.y)),
        field("width", int(rect.width)),
        field("height", int(rect.height)),
    ])
}

fn list<T>(items: impl IntoIterator<Item = T>, each: impl Fn(T) -> HostValue) -> HostValue {
    HostValue::List(items.into_iter().map(each).collect())
}

impl Inspect for Contours {
    fn inspect(&self) -> HostValue {
        list(&self.items, |contour| {
            record(vec![field(
                "points",
                list(&contour.points, |point| point_i(*point)),
            )])
        })
    }
}

impl Inspect for ContourMeasurements {
    fn inspect(&self) -> HostValue {
        list(&self.items, |item| {
            record(vec![
                field("bounds", rect(item.bounds)),
                field("point_count", int(item.point_count)),
            ])
        })
    }
}

impl Inspect for ContourAnalyses {
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
        list(&self.items, |circle| match circle {
            Some(circle) => record(vec![
                field("center", point_f(circle.center)),
                field("radius", float(circle.radius)),
            ]),
            None => HostValue::Unit,
        })
    }
}

impl Inspect for QuadCandidates {
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
        list(self.m, |row| list(row, float))
    }
}

impl Inspect for DenseRemapMap {
    fn inspect(&self) -> HostValue {
        record(vec![
            field("width", int(self.width)),
            field("height", int(self.height)),
        ])
    }
}

impl Inspect for ColorHistogramResult {
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
        let channels = self.channel_count.min(4);
        record(vec![
            field("channel_count", int(self.channel_count)),
            field("p50", list(&self.p50[..channels], |value| int(*value))),
            field("p90", list(&self.p90[..channels], |value| int(*value))),
        ])
    }
}

impl Inspect for FlowObservations {
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
        list(&self.items, |k| {
            text(format!(
                "x {} y {} size {} angle {} response {} octave {}",
                k.x, k.y, k.size, k.angle, k.response, k.octave
            ))
        })
    }
}

impl Inspect for BinaryDescriptors {
    fn inspect(&self) -> HostValue {
        list(0..self.len(), |row| {
            let mut bytes = vec![0u8; self.bytes_per_row()];
            self.row_bytes(row, &mut bytes);
            text(bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
        })
    }
}

impl Inspect for Matches {
    fn inspect(&self) -> HostValue {
        list(&self.items, |m| {
            text(format!(
                "query {} train {} distance {}",
                m.query_index, m.train_index, m.distance
            ))
        })
    }
}

impl Inspect for SceneChangeScore {
    fn inspect(&self) -> HostValue {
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
    fn inspect(&self) -> HostValue {
        list(&self.items, |packed| list(packed, |byte| int(*byte)))
    }
}

impl Inspect for PointCorrespondences {
    fn inspect(&self) -> HostValue {
        record(vec![
            field("object_points", int(self.object.len())),
            field("image_points", int(self.image.len())),
        ])
    }
}

impl Inspect for ReprojectionResiduals {
    fn inspect(&self) -> HostValue {
        record(vec![
            field("rms", float(self.rms)),
            field(
                "residuals",
                list(&self.residuals, |(du, dv)| list([*du, *dv], float)),
            ),
        ])
    }
}

/// Inspection of the wrapper kinds registered in [`crate::types`].
pub(crate) fn bytes_inspection(bytes: &Bytes) -> HostValue {
    record(vec![field("len", int(bytes.bytes.len()))])
}

pub(crate) fn lut_inspection(lut: &LookupTable) -> HostValue {
    list(lut.table, int)
}

pub(crate) fn draw_primitives_inspection(primitives: &DrawPrimitives) -> HostValue {
    record(vec![field("count", int(primitives.primitives.len()))])
}
