//! The contour operations as catalog entries (`eidos_core::catalog`).
//!
//! `contour.find` traces a mask's contours; the other ops read contours
//! (`Contours`) and write contours, per-contour results parallel to them, or
//! quad candidates. Outputs keep their allocations across calls.

use eidos_core::catalog::{
    CatalogOp, IoKind, NoParams, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed,
    no_paths,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvOperationId, EidosError, MaskFrame};

use crate::{
    Contour, ContourAnalysis, ContourApproximationMode, ContourConnectivity, ContourFilter,
    ContourFilterConfig, ContourFinder, ContourFinderArgs, ContourFinderConfig,
    ContourMeasurements, ContourMeasurer, ContourQuadExtractionConfig, ContourQuadExtractor,
    ContourRankConfig, ContourRanker, ContourSimplifier, ContourSortOrder, ContourTraceAlgorithm,
    Contours, ConvexHullScratch, ConvexityDefects, EnclosingCircle, LargestContour,
    LargestContourMetric, PointI, QuadCandidates, SimplifyConfig, analyze_contour,
    convex_hull_into, convexity_defects_into, enclosing_circle,
};

type EidosResult<T> = Result<T, EidosError>;

const CONTOURS_IN: &[OpPort] = &[OpPort::new("contours", IoKind::Contours)];
const CONTOURS_OUT: &[OpPort] = &[OpPort::new("contours", IoKind::Contours)];

/// Per-contour analyses (`contour.analyze`), parallel to the contours.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContourAnalyses {
    pub items: Vec<ContourAnalysis>,
}

/// Per-contour minimum enclosing circles (`contour.enclosing_circle`),
/// parallel to the contours; `None` for an empty contour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnclosingCircles {
    pub items: Vec<Option<EnclosingCircle>>,
}

/// Per-contour convexity defects (`contour.convexity_defects`), parallel to
/// the contours.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContourDefects {
    pub items: Vec<ConvexityDefects>,
}

/// Copies `src` into `dst`, reusing `dst`'s point buffers.
pub fn copy_contours(src: &Contours, dst: &mut Contours) {
    copy_contours_from(src.items.iter(), dst);
}

fn copy_contours_from<'a>(src: impl Iterator<Item = &'a Contour>, dst: &mut Contours) {
    let mut count = 0;
    for contour in src {
        match dst.items.get_mut(count) {
            Some(slot) => {
                slot.points.clear();
                slot.points.extend_from_slice(&contour.points);
            }
            None => dst.items.push(contour.clone()),
        }
        count += 1;
    }
    dst.items.truncate(count);
}

/// Parameters of `contour.find` ([`ContourFinderConfig`] without the ROI
/// offset and output gate, which address sub-images).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct FindParams {
    /// Outer boundaries only, without holes.
    #[param(default = false)]
    pub external_only: bool,
    /// Foreground connectivity.
    #[param(default = ContourConnectivity::Eight)]
    pub connectivity: ContourConnectivity,
    /// Tracing algorithm.
    #[param(default = ContourTraceAlgorithm::ConnectedComponentBoundary)]
    pub algorithm: ContourTraceAlgorithm,
    /// Point storage.
    #[param(default = ContourApproximationMode::None)]
    pub approximation: ContourApproximationMode,
}

impl FindParams {
    pub fn config(self) -> ContourFinderConfig {
        ContourFinderConfig {
            external_only: self.external_only,
            roi_offset: PointI { x: 0, y: 0 },
            connectivity: self.connectivity,
            algorithm: self.algorithm,
            approximation: self.approximation,
            output_filter: None,
        }
    }
}

/// Parameters of `contour.filter` ([`ContourFilterConfig`]; a bound of 0
/// is no bound).
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct FilterParams {
    /// Fewest points; 0 is no bound.
    #[param(default = 0)]
    pub min_points: usize,
    /// Most points; 0 is no bound.
    #[param(default = 0)]
    pub max_points: usize,
    /// Smallest bounding-box width; 0 is no bound.
    #[param(default = 0)]
    pub min_width: u32,
    /// Smallest bounding-box height; 0 is no bound.
    #[param(default = 0)]
    pub min_height: u32,
    /// Smallest polygon area; 0 is no bound.
    #[param(default = 0.0, range(0.0, 1.0e12))]
    pub min_area: f32,
    /// Largest polygon area; 0 is no bound.
    #[param(default = 0.0, range(0.0, 1.0e12))]
    pub max_area: f32,
    /// Smallest perimeter; 0 is no bound.
    #[param(default = 0.0, range(0.0, 1.0e9))]
    pub min_perimeter: f32,
    /// Largest perimeter; 0 is no bound.
    #[param(default = 0.0, range(0.0, 1.0e9))]
    pub max_perimeter: f32,
    /// Fewest vertices after simplification; 0 is no bound.
    #[param(default = 0)]
    pub min_vertices: usize,
    /// Most vertices after simplification; 0 is no bound.
    #[param(default = 0)]
    pub max_vertices: usize,
}

impl FilterParams {
    pub fn config(self) -> ContourFilterConfig {
        let usize_bound = |value: usize| (value > 0).then_some(value);
        let u32_bound = |value: u32| (value > 0).then_some(value);
        let f32_bound = |value: f32| (value > 0.0).then_some(value);
        ContourFilterConfig {
            min_points: usize_bound(self.min_points),
            max_points: usize_bound(self.max_points),
            min_width: u32_bound(self.min_width),
            min_height: u32_bound(self.min_height),
            min_area: f32_bound(self.min_area),
            max_area: f32_bound(self.max_area),
            min_perimeter: f32_bound(self.min_perimeter),
            max_perimeter: f32_bound(self.max_perimeter),
            min_vertices: usize_bound(self.min_vertices),
            max_vertices: usize_bound(self.max_vertices),
        }
    }
}

/// Parameters of `contour.largest`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct LargestParams {
    /// What "largest" measures.
    #[param(default = LargestContourMetric::Area)]
    pub metric: LargestContourMetric,
}

/// Parameters of `contour.rank` ([`ContourRankConfig`]; a limit of 0 keeps
/// every contour).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct RankParams {
    /// Sort key.
    #[param(default = LargestContourMetric::Area)]
    pub metric: LargestContourMetric,
    /// Sort order.
    #[param(default = ContourSortOrder::Descending)]
    pub order: ContourSortOrder,
    /// Most contours kept; 0 keeps all.
    #[param(default = 0)]
    pub limit: usize,
}

impl RankParams {
    pub fn config(self) -> ContourRankConfig {
        ContourRankConfig {
            metric: self.metric,
            order: self.order,
            limit: (self.limit > 0).then_some(self.limit),
        }
    }
}

/// Parameters of `contour.quads` ([`ContourQuadExtractionConfig`] without
/// the optional Douglas-Peucker pre-pass).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct QuadParams {
    /// Smallest bounding-box width.
    #[param(default = 1, range(1, 16384))]
    pub min_width: u32,
    /// Smallest bounding-box height.
    #[param(default = 1, range(1, 16384))]
    pub min_height: u32,
    /// Fewest contour points.
    #[param(default = 4, range(4, 1000000))]
    pub min_points: usize,
}

impl QuadParams {
    pub fn config(self) -> ContourQuadExtractionConfig {
        ContourQuadExtractionConfig {
            min_width: self.min_width,
            min_height: self.min_height,
            min_points: self.min_points,
            douglas_peucker: None,
            hull_fallback_min_side: 0,
        }
    }
}

/// `contour.find` and `contour.component_boundaries`: a mask's contours.
struct FindOp {
    op: ContourFinder,
}

impl CatalogOp for FindOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let mask = inputs.get::<MaskFrame>(0)?;
        let contours = self.op.apply(ContourFinderArgs { mask })?;
        copy_contours(contours, outputs.get::<Contours>(0)?);
        Ok(())
    }
}

/// Contours in, contours out, through an op that rewrites them in place.
struct InPlaceOp<Op> {
    op: Op,
    apply: fn(&mut Op, &mut Contours),
}

impl<Op: Send> CatalogOp for InPlaceOp<Op> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<Contours>(0)?;
        let dst = outputs.get::<Contours>(0)?;
        copy_contours(src, dst);
        (self.apply)(&mut self.op, dst);
        Ok(())
    }
}

fn in_place<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, &mut Contours),
) -> EidosResult<Box<dyn CatalogOp>> {
    boxed(InPlaceOp { op, apply })
}

struct LargestOp {
    op: LargestContour,
}

impl CatalogOp for LargestOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<Contours>(0)?;
        let largest = self.op.apply(src);
        copy_contours_from(largest.into_iter(), outputs.get::<Contours>(0)?);
        Ok(())
    }
}

struct RankOp {
    op: ContourRanker,
}

impl CatalogOp for RankOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<Contours>(0)?;
        let rankings = self.op.apply(src);
        copy_contours_from(
            rankings
                .indices
                .iter()
                .filter_map(|index| src.items.get(*index)),
            outputs.get::<Contours>(0)?,
        );
        Ok(())
    }
}

struct MeasureOp {
    op: ContourMeasurer,
}

impl CatalogOp for MeasureOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let measurements = self.op.apply(inputs.get::<Contours>(0)?);
        let out = outputs.get::<ContourMeasurements>(0)?;
        out.items.clear();
        out.items.extend_from_slice(&measurements.items);
        Ok(())
    }
}

struct AnalyzeOp;

impl CatalogOp for AnalyzeOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<Contours>(0)?;
        let out = outputs.get::<ContourAnalyses>(0)?;
        out.items.clear();
        out.items.extend(src.items.iter().map(analyze_contour));
        Ok(())
    }
}

struct HullOp {
    scratch: ConvexHullScratch,
}

impl CatalogOp for HullOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<Contours>(0)?;
        let dst = outputs.get::<Contours>(0)?;
        dst.items.truncate(src.items.len());
        while dst.items.len() < src.items.len() {
            dst.items.push(Contour::default());
        }
        for (contour, hull) in src.items.iter().zip(&mut dst.items) {
            convex_hull_into(contour, &mut self.scratch, &mut hull.points);
        }
        Ok(())
    }
}

struct DefectsOp {
    scratch: ConvexHullScratch,
    hull: Vec<PointI>,
}

impl CatalogOp for DefectsOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<Contours>(0)?;
        let out = outputs.get::<ContourDefects>(0)?;
        out.items.truncate(src.items.len());
        while out.items.len() < src.items.len() {
            out.items.push(ConvexityDefects::default());
        }
        for (contour, defects) in src.items.iter().zip(&mut out.items) {
            convexity_defects_into(contour, &mut self.scratch, &mut self.hull, defects);
        }
        Ok(())
    }
}

struct CircleOp;

impl CatalogOp for CircleOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<Contours>(0)?;
        let out = outputs.get::<EnclosingCircles>(0)?;
        out.items.clear();
        out.items.extend(src.items.iter().map(enclosing_circle));
        Ok(())
    }
}

struct QuadsOp {
    op: ContourQuadExtractor,
}

impl CatalogOp for QuadsOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let (candidates, _) = self.op.apply(inputs.get::<Contours>(0)?);
        let out = outputs.get::<QuadCandidates>(0)?;
        out.items.clear();
        out.items.extend_from_slice(&candidates.items);
        Ok(())
    }
}

/// Every contour operation.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::ContourFinder,
        name: "contour.find",
        summary: "Traces a mask's contours: outer boundaries and, unless `external_only`, holes.",
        inputs: &[OpPort::new("mask", IoKind::Mask)],
        outputs: CONTOURS_OUT,
        params: FindParams::PARAMS,
        paths: ContourFinder::supported_paths,
        instantiate: |params| {
            boxed(FindOp {
                op: ContourFinder::new(FindParams::from_params(params).config()),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ContourConnectedComponents,
        name: "contour.component_boundaries",
        summary: "The boundary of each 8-connected component of a mask and of its holes.",
        inputs: &[OpPort::new("mask", IoKind::Mask)],
        outputs: CONTOURS_OUT,
        params: NoParams::PARAMS,
        paths: ContourFinder::supported_paths,
        instantiate: |_| {
            boxed(FindOp {
                op: ContourFinder::new(
                    FindParams {
                        external_only: false,
                        connectivity: ContourConnectivity::Eight,
                        algorithm: ContourTraceAlgorithm::ConnectedComponentBoundary,
                        approximation: ContourApproximationMode::None,
                    }
                    .config(),
                ),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ContourMeasurer,
        name: "contour.measure",
        summary: "Bounding box and point count of each contour.",
        inputs: CONTOURS_IN,
        outputs: &[OpPort::new("measurements", IoKind::ContourMeasurements)],
        params: NoParams::PARAMS,
        paths: no_paths,
        instantiate: |_| {
            boxed(MeasureOp {
                op: ContourMeasurer::new(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ContourAnalysis,
        name: "contour.analyze",
        summary: "Bounding box, point count, area, perimeter and polygon shape of each contour.",
        inputs: CONTOURS_IN,
        outputs: &[OpPort::new("analyses", IoKind::ContourAnalyses)],
        params: NoParams::PARAMS,
        paths: no_paths,
        instantiate: |_| boxed(AnalyzeOp),
    },
    OpDescriptor {
        id: CvOperationId::ContourFilter,
        name: "contour.filter",
        summary: "The contours within size, area, perimeter and vertex bounds.",
        inputs: CONTOURS_IN,
        outputs: CONTOURS_OUT,
        params: FilterParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            in_place(
                ContourFilter::new(FilterParams::from_params(params).config()),
                |op, contours| op.apply(contours),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::ContourLargest,
        name: "contour.largest",
        summary: "The largest contour by a metric (none for no contours).",
        inputs: CONTOURS_IN,
        outputs: CONTOURS_OUT,
        params: LargestParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            boxed(LargestOp {
                op: LargestContour::new(LargestParams::from_params(params).metric),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ContourRanker,
        name: "contour.rank",
        summary: "The contours sorted by a metric, optionally the first `limit`.",
        inputs: CONTOURS_IN,
        outputs: CONTOURS_OUT,
        params: RankParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            boxed(RankOp {
                op: ContourRanker::new(RankParams::from_params(params).config()),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ContourSimplifier,
        name: "contour.simplify",
        summary: "Each contour simplified to fewer points (Douglas-Peucker).",
        inputs: CONTOURS_IN,
        outputs: CONTOURS_OUT,
        params: SimplifyConfig::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            in_place(
                ContourSimplifier::new(SimplifyConfig::from_params(params)),
                |op, contours| op.apply(contours),
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::ContourConvexHull,
        name: "contour.convex_hull",
        summary: "The convex hull of each contour.",
        inputs: CONTOURS_IN,
        outputs: CONTOURS_OUT,
        params: NoParams::PARAMS,
        paths: no_paths,
        instantiate: |_| {
            boxed(HullOp {
                scratch: ConvexHullScratch::default(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ContourConvexityDefects,
        name: "contour.convexity_defects",
        summary: "The convexity defects of each contour: where it departs from its hull, and how deep.",
        inputs: CONTOURS_IN,
        outputs: &[OpPort::new("defects", IoKind::ContourDefects)],
        params: NoParams::PARAMS,
        paths: no_paths,
        instantiate: |_| {
            boxed(DefectsOp {
                scratch: ConvexHullScratch::default(),
                hull: Vec::new(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ContourEnclosingCircle,
        name: "contour.enclosing_circle",
        summary: "The minimum enclosing circle of each contour.",
        inputs: CONTOURS_IN,
        outputs: &[OpPort::new("circles", IoKind::Circles)],
        params: NoParams::PARAMS,
        paths: no_paths,
        instantiate: |_| boxed(CircleOp),
    },
    OpDescriptor {
        id: CvOperationId::ContourQuadExtraction,
        name: "contour.quads",
        summary: "Convex quadrilateral candidates among the contours, with area, perimeter and score.",
        inputs: CONTOURS_IN,
        outputs: &[OpPort::new("quads", IoKind::QuadCandidates)],
        params: QuadParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            boxed(QuadsOp {
                op: ContourQuadExtractor::new(QuadParams::from_params(params).config()),
            })
        },
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derived_defaults_match_the_config_defaults() {
        assert_eq!(SimplifyConfig::from_defaults(), SimplifyConfig::default());
        assert_eq!(
            QuadParams::from_defaults().config(),
            ContourQuadExtractionConfig::default()
        );
        assert_eq!(
            FilterParams::from_defaults().config(),
            ContourFilterConfig::default()
        );
    }

    #[test]
    fn copied_contours_reuse_their_buffers() {
        let contour = |n: i32| Contour {
            points: (0..n).map(|x| PointI { x, y: 0 }).collect(),
        };
        let src = Contours {
            items: vec![contour(3), contour(5)],
        };
        let mut dst = Contours {
            items: vec![contour(9), contour(1), contour(2)],
        };
        copy_contours(&src, &mut dst);
        assert_eq!(dst, src);
        assert!(dst.items[0].points.capacity() >= 9);
    }
}
