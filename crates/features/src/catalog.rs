//! The feature operations as catalog entries (`eidos_core::catalog`).
//!
//! Detectors read a frame's luma plane (R8, GREY or the Y plane of the
//! 4:2:0 formats) and write keypoints; descriptors read a frame and
//! keypoints; the matcher reads two descriptor sets.

use alloc::vec::Vec;
use eidos_frame::BorrowedLuma;

use eidos_core::catalog::{
    CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvOperationId, FrameLease};

use crate::{
    BinaryDescriptors, Brief, BriefConfig, BruteForceMatcher, CornerSubPix, CornerSubPixConfig,
    EidosResult, FastConfig, FastDetector, FastType, GoodFeatures, GoodFeaturesConfig, KeyPoints,
    KnnMatches, Matches, Orb, OrbConfig, OrbScore, ratio_test,
};

const FRAME_IN: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];
const KEYPOINTS_OUT: &[OpPort] = &[OpPort::new("keypoints", IoKind::Keypoints)];
const FRAME_AND_KEYPOINTS_IN: &[OpPort] = &[
    OpPort::new("frame", IoKind::Frame),
    OpPort::new("keypoints", IoKind::Keypoints),
];
// Ports in name order, as graph declarations list them.
const DESCRIPTORS_AND_KEYPOINTS_OUT: &[OpPort] = &[
    OpPort::new("descriptors", IoKind::Descriptors),
    OpPort::new("keypoints", IoKind::Keypoints),
];

/// Parameters of `features.fast` ([`FastConfig`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct FastParams {
    /// Brightness difference a circle pixel needs.
    #[param(default = 10, range(0, 255))]
    pub threshold: u8,
    /// Keep only corners whose score beats their 8 neighbours'.
    #[param(default = true)]
    pub nonmax_suppression: bool,
    /// The circle the test runs on.
    #[param(default = FastType::Type9_16)]
    pub kind: FastType,
}

impl FastParams {
    pub fn config(self) -> FastConfig {
        FastConfig {
            threshold: self.threshold,
            nonmax_suppression: self.nonmax_suppression,
            kind: self.kind,
        }
    }
}

/// Parameters of `features.good_features` ([`GoodFeaturesConfig`]).
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct GoodFeaturesParams {
    /// Most corners to return, strongest first; 0 returns every corner.
    #[param(default = 1000, range(0, 1_000_000))]
    pub max_corners: u32,
    /// Fraction of the strongest response a corner needs.
    #[param(default = 0.01, range(0.000_001, 1.0))]
    pub quality_level: f64,
    /// Smallest distance between returned corners, in pixels.
    #[param(default = 1.0, range(0.0, 4096.0))]
    pub min_distance: f64,
    /// Side of the gradient-sum window.
    #[param(default = 3, range(1, 31))]
    pub block_size: u32,
    /// Rank with the Harris measure instead of the minimum eigenvalue.
    #[param(default = false)]
    pub use_harris: bool,
    /// Harris `k`.
    #[param(default = 0.04, range(0.0, 1.0))]
    pub harris_k: f32,
}

impl GoodFeaturesParams {
    pub fn config(self) -> GoodFeaturesConfig {
        GoodFeaturesConfig {
            max_corners: self.max_corners,
            quality_level: self.quality_level,
            min_distance: self.min_distance,
            block_size: self.block_size,
            use_harris: self.use_harris,
            harris_k: self.harris_k,
        }
    }
}

/// Parameters of `features.corner_subpix` ([`CornerSubPixConfig`] with a
/// square window).
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct CornerSubPixParams {
    /// Half the search window: it spans `2 * half_window + 1` pixels.
    #[param(default = 5, range(1, 63))]
    pub half_window: u32,
    /// Half the dead zone in the window centre; -1 for none.
    #[param(default = -1, range(-1, 62))]
    pub zero_zone: i32,
    /// Iteration limit.
    #[param(default = 40, range(1, 100))]
    pub max_iterations: u32,
    /// Stop when a step is at most this long, in pixels.
    #[param(default = 0.001, range(0.0, 10.0))]
    pub epsilon: f64,
}

impl CornerSubPixParams {
    pub fn config(self) -> CornerSubPixConfig {
        CornerSubPixConfig {
            half_window: (self.half_window, self.half_window),
            zero_zone: u32::try_from(self.zero_zone).ok().map(|z| (z, z)),
            max_iterations: Some(self.max_iterations),
            epsilon: Some(self.epsilon),
        }
    }
}

/// Parameters of `features.orb` ([`OrbConfig`]).
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct OrbParams {
    /// Keypoints to keep over all levels.
    #[param(default = 500, range(1, 100_000))]
    pub n_features: u32,
    /// Size ratio between consecutive pyramid levels.
    #[param(default = 1.2, range(1.01, 4.0))]
    pub scale_factor: f32,
    /// Pyramid levels, the full-size one included.
    #[param(default = 8, range(1, 32))]
    pub n_levels: u32,
    /// Points closer than this to a level's border are not detected.
    #[param(default = 31, range(0, 4096))]
    pub edge_threshold: u32,
    /// Side of the oriented patch.
    #[param(default = 31, range(2, 255))]
    pub patch_size: u32,
    /// FAST threshold of the detector.
    #[param(default = 20, range(0, 255))]
    pub fast_threshold: u8,
    /// How corners are ranked.
    #[param(default = OrbScore::Harris)]
    pub score: OrbScore,
}

impl OrbParams {
    pub fn config(self) -> OrbConfig {
        OrbConfig {
            n_features: self.n_features,
            scale_factor: self.scale_factor,
            n_levels: self.n_levels,
            edge_threshold: self.edge_threshold,
            patch_size: self.patch_size,
            fast_threshold: self.fast_threshold,
            score: self.score,
        }
    }
}

/// Parameters of `features.brief` ([`BriefConfig`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct BriefParams {
    /// Side of the test patch.
    #[param(default = 31, range(2, 255))]
    pub patch_size: u32,
}

/// Parameters of `features.match`.
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct MatchParams {
    /// Keep only mutual nearest pairs (ignored with a ratio test).
    #[param(default = false)]
    pub cross_check: bool,
    /// Lowe's ratio: keep a query's nearest match when it is closer than
    /// `ratio` times the second nearest; 0 keeps every nearest match.
    #[param(default = 0.0, range(0.0, 1.0))]
    pub ratio: f32,
}

struct FastOp(FastDetector);

impl CatalogOp for FastOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.get::<FrameLease>(0)?;
        self.0
            .detect_frame(frame, &mut outputs.get::<KeyPoints>(0)?.items)
    }
}

struct GoodFeaturesOp(GoodFeatures);

impl CatalogOp for GoodFeaturesOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.get::<FrameLease>(0)?;
        self.0
            .detect_frame(frame, &mut outputs.get::<KeyPoints>(0)?.items)
    }
}

/// `features.corner_subpix`: a refined copy of the input keypoints.
struct CornerSubPixOp(CornerSubPix);

impl CatalogOp for CornerSubPixOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let image = BorrowedLuma::from_frame(inputs.get::<FrameLease>(0)?)?;
        let input = inputs.get::<KeyPoints>(1)?;
        let out = outputs.get::<KeyPoints>(0)?;
        out.items.clear();
        out.items.extend_from_slice(&input.items);
        self.0.refine(image, &mut out.items)
    }
}

struct OrbOp(Orb);

impl CatalogOp for OrbOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.get::<FrameLease>(0)?;
        let (descriptors, keypoints) = outputs.pair::<BinaryDescriptors, KeyPoints>()?;
        self.0
            .detect_and_compute_frame(frame, &mut keypoints.items, descriptors)
    }
}

/// `features.brief`: the input keypoints BRIEF can describe, and their
/// descriptors.
struct BriefOp(Brief);

impl CatalogOp for BriefOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.get::<FrameLease>(0)?;
        let input = inputs.get::<KeyPoints>(1)?;
        let (descriptors, keypoints) = outputs.pair::<BinaryDescriptors, KeyPoints>()?;
        keypoints.items.clear();
        keypoints.items.extend_from_slice(&input.items);
        self.0
            .compute_frame(frame, &mut keypoints.items, descriptors)
    }
}

struct MatchOp {
    matcher: BruteForceMatcher,
    ratio: f32,
    knn: KnnMatches,
}

impl CatalogOp for MatchOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let query = inputs.get::<BinaryDescriptors>(0)?;
        let train = inputs.get::<BinaryDescriptors>(1)?;
        let out: &mut Vec<_> = &mut outputs.get::<Matches>(0)?.items;
        if self.ratio > 0.0 {
            self.matcher
                .knn_match_hamming(query, train, 2, &mut self.knn)?;
            ratio_test(&self.knn, self.ratio, out);
            Ok(())
        } else {
            self.matcher.match_hamming(query, train, out)
        }
    }
}

/// Every feature operation.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::FeaturesFast,
        name: "features.fast",
        summary: "FAST corners (9/16, 7/12 or 5/8 with OpenCV's score and non-maximum suppression).",
        inputs: FRAME_IN,
        outputs: KEYPOINTS_OUT,
        params: FastParams::PARAMS,
        paths: FastDetector::supported_paths,
        instantiate: |params| {
            boxed(FastOp(FastDetector::new(
                FastParams::from_params(params).config(),
            )))
        },
    },
    OpDescriptor {
        id: CvOperationId::FeaturesGoodFeatures,
        name: "features.good_features",
        summary: "Shi-Tomasi or Harris corners with goodFeaturesToTrack's quality level and minimum distance, strongest first.",
        inputs: FRAME_IN,
        outputs: KEYPOINTS_OUT,
        params: GoodFeaturesParams::PARAMS,
        paths: GoodFeatures::supported_paths,
        instantiate: |params| {
            boxed(GoodFeaturesOp(GoodFeatures::new(
                GoodFeaturesParams::from_params(params).config(),
            )))
        },
    },
    OpDescriptor {
        id: CvOperationId::FeaturesCornerSubPix,
        name: "features.corner_subpix",
        summary: "Sub-pixel refinement of corner keypoints (cornerSubPix).",
        inputs: FRAME_AND_KEYPOINTS_IN,
        outputs: KEYPOINTS_OUT,
        params: CornerSubPixParams::PARAMS,
        paths: CornerSubPix::supported_paths,
        instantiate: |params| {
            boxed(CornerSubPixOp(CornerSubPix::new(
                CornerSubPixParams::from_params(params).config(),
            )))
        },
    },
    OpDescriptor {
        id: CvOperationId::FeaturesOrb,
        name: "features.orb",
        summary: "ORB keypoints and 256-bit rotated BRIEF descriptors on a scale pyramid, as OpenCV's ORB.",
        inputs: FRAME_IN,
        outputs: DESCRIPTORS_AND_KEYPOINTS_OUT,
        params: OrbParams::PARAMS,
        paths: Orb::supported_paths,
        instantiate: |params| boxed(OrbOp(Orb::new(OrbParams::from_params(params).config()))),
    },
    OpDescriptor {
        id: CvOperationId::FeaturesBrief,
        name: "features.brief",
        summary: "Upright 256-bit BRIEF descriptors of given keypoints (ORB's tests without rotation); keypoints too near the border are dropped.",
        inputs: FRAME_AND_KEYPOINTS_IN,
        outputs: DESCRIPTORS_AND_KEYPOINTS_OUT,
        params: BriefParams::PARAMS,
        paths: Brief::supported_paths,
        instantiate: |params| {
            boxed(BriefOp(Brief::new(BriefConfig {
                patch_size: BriefParams::from_params(params).patch_size,
            })))
        },
    },
    OpDescriptor {
        id: CvOperationId::FeaturesMatch,
        name: "features.match",
        summary: "Brute-force Hamming matching of binary descriptors: the nearest train descriptor per query, cross-checked or filtered by Lowe's ratio test.",
        inputs: &[
            OpPort::new("query", IoKind::Descriptors),
            OpPort::new("train", IoKind::Descriptors),
        ],
        outputs: &[OpPort::new("matches", IoKind::Matches)],
        params: MatchParams::PARAMS,
        paths: BruteForceMatcher::supported_paths,
        instantiate: |params| {
            let params = MatchParams::from_params(params);
            boxed(MatchOp {
                matcher: BruteForceMatcher::new(params.cross_check),
                ratio: params.ratio,
                knn: KnnMatches::default(),
            })
        },
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derived_defaults_match_the_config_defaults() {
        assert_eq!(FastParams::from_defaults().config(), FastConfig::default());
        assert_eq!(
            GoodFeaturesParams::from_defaults().config(),
            GoodFeaturesConfig::default()
        );
        assert_eq!(OrbParams::from_defaults().config(), OrbConfig::default());
        assert_eq!(
            CornerSubPixParams::from_defaults().config(),
            CornerSubPixConfig {
                half_window: (5, 5),
                zero_zone: None,
                max_iterations: Some(40),
                epsilon: Some(0.001),
            }
        );
        assert_eq!(
            BriefParams::from_defaults().patch_size,
            BriefConfig::default().patch_size
        );
    }

    #[test]
    fn every_operation_instantiates_with_its_defaults() {
        for descriptor in operations() {
            assert_eq!(descriptor.group(), "features");
            descriptor.instantiate_default().unwrap();
        }
    }
}
