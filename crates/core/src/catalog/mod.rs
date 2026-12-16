//! The operation catalog: every Eidos operation described in Eidos's own
//! terms, for integrations that expose operations generically (a graph
//! runtime, an editor, an inventory).
//!
//! Each op crate exports `pub fn operations() -> &'static [OpDescriptor]`,
//! declared next to its ops. A descriptor names the op (its
//! [`CvOperationId`] and a stable `crate.op` name), describes its ports by
//! [`IoKind`] and its parameters by [`ParamSpec`] (derived from the op's own
//! config struct, see [`params`]), lists its format paths, and builds the op
//! behind one uniform entry point, [`CatalogOp::apply`]. An integration maps
//! each `IoKind` to its own port types once and needs no per-op code; a new
//! op appears wherever the catalog is read as soon as its crate lists it.
//!
//! Descriptors are plain `const` data with function pointers: no linker
//! sections and no global registration, so a catalog is a `&'static` slice
//! that also works without `std`.

pub mod params;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::any::Any;

pub use eidos_macros::{OpParams, ParamEnum};
pub use params::{
    NoParams, OpParams, ParamEnum, ParamField, ParamKind, ParamSpec, ParamValue, ParamVariant,
};

use crate::{CvOperationId, CvPathDeclaration, EidosError, EidosResult, FrameLease, FrameRef};

/// Declares [`IoKind`] with each kind's stable name and Rust type.
macro_rules! io_kinds {
    ($($(#[doc = $doc:literal])* $kind:ident = $name:literal,)*) => {
        /// What an operation port carries.
        ///
        /// Each kind is one Rust type, which [`OpInputs`] and [`OpOutputs`]
        /// hand to the op (named on each variant). An integration maps every
        /// kind to its own port type once; adding a kind is a compile error
        /// in an integration that matches kinds exhaustively, until it maps
        /// the new one.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum IoKind {
            $($(#[doc = $doc])* $kind,)*
        }

        impl IoKind {
            /// Every kind.
            pub const ALL: &'static [IoKind] = &[$(Self::$kind),*];

            /// Stable snake-case name (`frame`, `remap_grid`).
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$kind => $name,)*
                }
            }
        }
    };
}

io_kinds! {
    /// `FrameLease`, in any format the op's paths accept.
    Frame = "frame",
    /// `MaskFrame`: a byte mask, 255 foreground and 0 background.
    Mask = "mask",
    /// `eidos_mask::CompactRunImage`: foreground runs per row.
    Runs = "runs",
    /// `eidos_contour::Contours`: traced contours (point lists).
    Contours = "contours",
    /// `eidos_contour::ContourMeasurements`: bounding box and point count per contour.
    ContourMeasurements = "contour_measurements",
    /// `eidos_contour::catalog::ContourAnalyses`: area, perimeter and shape per contour.
    ContourAnalyses = "contour_analyses",
    /// `eidos_contour::catalog::ContourDefects`: convexity defects per contour.
    ContourDefects = "contour_defects",
    /// `eidos_contour::catalog::EnclosingCircles`: enclosing circle per contour.
    Circles = "circles",
    /// `eidos_contour::QuadCandidates`: quadrilaterals with area, perimeter and score.
    QuadCandidates = "quad_candidates",
    /// `eidos_mask::Components`: label, area and bounding box per component.
    Components = "components",
    /// `eidos_mask::LabelImage`: a component label per pixel.
    Labels = "labels",
    /// `eidos_filter::ImagePyramidOutput`: luma levels, full size first.
    Pyramid = "pyramid",
    /// `eidos_filter::F32KernelConfig`: a floating-point convolution kernel.
    Kernel = "kernel",
    /// `[u8; 256]`: a lookup table.
    Lut = "lut",
    /// `eidos_geometry::PerspectiveTransform`: a 3x3 matrix; affine when its
    /// last row is 0, 0, 1.
    Transform = "transform",
    /// `eidos_sampling::DenseRemapMap`: a source point per destination pixel.
    RemapGrid = "remap_grid",
    /// `eidos_color::ColorHistogramResult`: 256 bins per channel.
    Histogram = "histogram",
    /// `eidos_color::JointHistogramResult`: 2D bins of two channels.
    JointHistogram = "joint_histogram",
    /// `eidos_color::ColorStatsResult`: per-channel mean, deviation and range.
    ColorStats = "color_stats",
    /// `eidos_color::ColorPercentiles`: per-channel percentiles.
    ColorPercentiles = "color_percentiles",
    /// `eidos_motion::catalog::FlowObservations`: sparse flow vectors.
    Flow = "flow",
    /// `eidos_motion::SceneChangeScore`: how much a frame changed.
    SceneChange = "scene_change",
    /// `alloc::vec::Vec<eidos_draw::DrawPrimitive>`: shapes to draw.
    DrawPrimitives = "draw_primitives",
    /// `alloc::vec::Vec<u8>`: an encoded file.
    Bytes = "bytes",
    /// `eidos_aruco::ArucoQuads`: candidate marker quads.
    Quads = "quads",
    /// `eidos_aruco::catalog::PackedBitGrids`: sampled marker bit grids.
    BitGrids = "bit_grids",
    /// `eidos_aruco::ArucoDetections`: decoded markers.
    Detections = "detections",
    /// `alloc::vec::Vec<eidos_aruco::RejectedMarker>`: detections a validation
    /// dropped, with the gate that dropped each.
    RejectedMarkers = "rejected_markers",
    /// `eidos_aruco::RefinedCorners`: sub-pixel corners, parallel to detections.
    RefinedCorners = "refined_corners",
    /// `eidos_aruco::TagPoses`: tag poses.
    TagPoses = "tag_poses",
    /// `eidos_calibration::catalog::PointCorrespondences`: object points and
    /// the image points they project to.
    Correspondences = "correspondences",
    /// `eidos_calibration::ReprojectionResiduals`: residual per point and RMS.
    Residuals = "residuals",
    /// `eidos_features::KeyPoints`: feature points with size, angle, response
    /// and pyramid level.
    Keypoints = "keypoints",
    /// `eidos_features::BinaryDescriptors`: packed binary descriptors, one per
    /// keypoint.
    Descriptors = "descriptors",
    /// `eidos_features::Matches`: descriptor matches (query, train, distance).
    Matches = "matches",
}

/// One input or output of an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpPort {
    /// Stable snake-case port name.
    pub name: &'static str,
    pub kind: IoKind,
    /// An input the op runs without.
    pub optional: bool,
}

impl OpPort {
    pub const fn new(name: &'static str, kind: IoKind) -> Self {
        Self {
            name,
            kind,
            optional: false,
        }
    }

    /// The same port, optional.
    pub const fn optional(mut self) -> Self {
        self.optional = true;
        self
    }
}

/// One operation of the catalog.
#[derive(Clone, Copy)]
pub struct OpDescriptor {
    /// The telemetry id the op reports.
    pub id: CvOperationId,
    /// Stable `crate.op` name (`filter.gaussian_blur`).
    pub name: &'static str,
    /// One line on what the op does.
    pub summary: &'static str,
    pub inputs: &'static [OpPort],
    pub outputs: &'static [OpPort],
    /// The op's parameters, from its config struct ([`OpParams::PARAMS`]).
    pub params: &'static [ParamSpec],
    /// The op's declared format paths.
    pub paths: fn() -> &'static [CvPathDeclaration],
    /// Builds the op from parameter values parallel to `params` (see
    /// [`OpParams::from_params`]). An integration builds it once per
    /// parameter change and keeps it, with its scratch, between calls.
    pub instantiate: fn(&[ParamValue]) -> EidosResult<Box<dyn CatalogOp>>,
}

impl core::fmt::Debug for OpDescriptor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("OpDescriptor")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("inputs", &self.inputs)
            .field("outputs", &self.outputs)
            .field("params", &self.params)
            .finish_non_exhaustive()
    }
}

impl OpDescriptor {
    /// The crate part of the name (`filter`).
    pub fn group(&self) -> &'static str {
        self.name
            .split_once('.')
            .map_or(self.name, |(group, _)| group)
    }

    /// The op built with every parameter at its default (this descriptor's
    /// default, which may differ from the config struct's).
    pub fn instantiate_default(&self) -> EidosResult<Box<dyn CatalogOp>> {
        let defaults: Vec<ParamValue> = self.params.iter().map(|spec| spec.default).collect();
        (self.instantiate)(&defaults)
    }
}

/// An operation built from a descriptor.
pub trait CatalogOp: Send {
    /// Runs the op: `inputs` parallel to the descriptor's inputs, `outputs`
    /// to its outputs. Outputs are caller-held values the op overwrites (and
    /// resizes when the shape changes), so a warm call allocates nothing.
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()>;
}

/// An operation's input values, parallel to its descriptor's inputs.
///
/// A frame input is read with [`OpInputs::frame`] as a borrowed
/// [`FrameRef`]: an integration that reads frames of any build (another
/// metadata type, another build's frame) passes them in the parallel
/// `frames` slice of [`OpInputs::with_frames`]; without one, a frame input is
/// a [`FrameLease`] among the values, viewed in place.
#[derive(Clone, Copy)]
pub struct OpInputs<'a> {
    values: &'a [Option<&'a dyn Any>],
    frames: &'a [Option<FrameRef<'a>>],
}

impl<'a> OpInputs<'a> {
    /// `None` is an optional input that has no value.
    pub fn new(values: &'a [Option<&'a dyn Any>]) -> Self {
        Self {
            values,
            frames: &[],
        }
    }

    /// Like [`OpInputs::new`], with `frames` parallel to `values`: a
    /// `Some` frame is what [`OpInputs::frame`] reads at that index (the
    /// value there may be anything, or `None`).
    pub fn with_frames(
        values: &'a [Option<&'a dyn Any>],
        frames: &'a [Option<FrameRef<'a>>],
    ) -> Self {
        Self { values, frames }
    }

    /// Input `index`, which must be present and of type `T`.
    pub fn get<T: Any>(&self, index: usize) -> EidosResult<&'a T> {
        self.optional(index)?
            .ok_or(EidosError::InvalidOperationPort {
                reason: "missing input",
            })
    }

    /// Optional input `index`: `None` without a value, an error when it holds
    /// another type than `T`.
    pub fn optional<T: Any>(&self, index: usize) -> EidosResult<Option<&'a T>> {
        match self.values.get(index).copied().flatten() {
            Some(value) => {
                value
                    .downcast_ref::<T>()
                    .map(Some)
                    .ok_or(EidosError::InvalidOperationPort {
                        reason: "input has another type than the op reads",
                    })
            }
            None => Ok(None),
        }
    }

    /// Frame input `index`, which must be present: the integration's frame
    /// at that index, else a [`FrameLease`] value viewed in place.
    #[inline]
    pub fn frame(&self, index: usize) -> EidosResult<FrameRef<'a>> {
        self.optional_frame(index)?
            .ok_or(EidosError::InvalidOperationPort {
                reason: "missing input",
            })
    }

    /// Optional frame input `index`: `None` without a value, an error when
    /// the value there is not a frame.
    #[inline]
    pub fn optional_frame(&self, index: usize) -> EidosResult<Option<FrameRef<'a>>> {
        if let Some(frame) = self.frames.get(index).copied().flatten() {
            return Ok(Some(frame));
        }
        Ok(self.optional::<FrameLease>(index)?.map(FrameRef::from))
    }
}

/// An operation's output values, parallel to its descriptor's outputs.
pub struct OpOutputs<'s, 'o> {
    values: &'s mut [&'o mut dyn Any],
}

impl<'s, 'o> OpOutputs<'s, 'o> {
    pub fn new(values: &'s mut [&'o mut dyn Any]) -> Self {
        Self { values }
    }

    /// Output `index`, of type `T`.
    pub fn get<T: Any>(&mut self, index: usize) -> EidosResult<&mut T> {
        self.values
            .get_mut(index)
            .and_then(|value| value.downcast_mut::<T>())
            .ok_or(EidosError::InvalidOperationPort {
                reason: "missing output, or of another type than the op writes",
            })
    }

    /// Outputs 0 and 1, of types `A` and `B`.
    pub fn pair<A: Any, B: Any>(&mut self) -> EidosResult<(&mut A, &mut B)> {
        let missing = EidosError::InvalidOperationPort {
            reason: "missing output, or of another type than the op writes",
        };
        match &mut self.values[..] {
            [first, second, ..] => match (first.downcast_mut::<A>(), second.downcast_mut::<B>()) {
                (Some(first), Some(second)) => Ok((first, second)),
                _ => Err(missing),
            },
            _ => Err(missing),
        }
    }
}

/// `paths` of a descriptor whose op declares none.
pub fn no_paths() -> &'static [CvPathDeclaration] {
    &[]
}

/// Boxes `op` as a [`CatalogOp`] (a descriptor's `instantiate` result).
pub fn boxed<T: CatalogOp + 'static>(op: T) -> EidosResult<Box<dyn CatalogOp>> {
    Ok(Box::new(op))
}

#[cfg(test)]
mod tests;
