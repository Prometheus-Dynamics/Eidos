pub(crate) use super::*;
pub(crate) use crate::types::LabelPlane;
pub(crate) use crate::{
    Contour, ContourApproximationMode, ContourConnectivity, ContourFinder, ContourFinderArgs,
    ContourFinderConfig, ContourFinderMetricsOutput, ContourFinderOutput, ContourFinderRoiArgs,
    ContourHierarchyEntry, ContourMeasurement, ContourMeasurements, ContourTraceAlgorithm,
    Contours, EidosResult, PointI, RectI,
};
pub(crate) use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvOperationMetrics,
    CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
pub(crate) use eidos_frame::validate_mask_dst;
pub(crate) use smallvec::SmallVec;
pub(crate) use std::mem::size_of;
pub(crate) use std::time::Instant;

mod apply;
mod connected_components;
mod external_components;
mod hole_tracing;
mod instrumentation;
mod lifecycle;
mod link_runs;
mod path_metadata;
mod raster_boundary;
mod suzuki_abe_paths;

pub(crate) use path_metadata::{CONTOUR_FINDER_PATHS, contour_finder_kernel};

pub(crate) const BACKGROUND_VISITED_LABEL_U16: u32 = u16::MAX as u32;
pub(crate) const BACKGROUND_VISITED_LABEL_U32: u32 = u32::MAX;
pub(crate) const BACKGROUND_VISITED_LABEL_U8: u32 = u8::MAX as u32;
