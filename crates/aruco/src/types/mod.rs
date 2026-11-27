use crate::{PointF, PointI};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, eidos_core::ParamEnum)]
pub enum ArucoDictionaryKind {
    #[param(name = "aruco_4x4_50")]
    Aruco4x4_50,
    #[param(name = "aruco_4x4_100")]
    Aruco4x4_100,
    #[param(name = "aruco_4x4_250")]
    Aruco4x4_250,
    #[param(name = "aruco_4x4_1000")]
    Aruco4x4_1000,
    #[param(name = "aruco_5x5_50")]
    Aruco5x5_50,
    #[param(name = "aruco_5x5_100")]
    Aruco5x5_100,
    #[param(name = "aruco_5x5_250")]
    Aruco5x5_250,
    #[param(name = "aruco_5x5_1000")]
    Aruco5x5_1000,
    #[param(name = "aruco_6x6_50")]
    Aruco6x6_50,
    #[param(name = "aruco_6x6_100")]
    Aruco6x6_100,
    #[param(name = "aruco_6x6_250")]
    Aruco6x6_250,
    #[param(name = "aruco_6x6_1000")]
    Aruco6x6_1000,
    #[param(name = "aruco_7x7_50")]
    Aruco7x7_50,
    #[param(name = "aruco_7x7_100")]
    Aruco7x7_100,
    #[param(name = "aruco_7x7_250")]
    Aruco7x7_250,
    #[param(name = "aruco_7x7_1000")]
    Aruco7x7_1000,
    #[param(name = "aruco_original")]
    ArucoOriginal,
    #[param(name = "aruco_mip_36h12")]
    ArucoMip36h12,
    #[param(name = "apriltag_16h5")]
    AprilTag16h5,
    #[param(name = "apriltag_25h9")]
    AprilTag25h9,
    #[param(name = "apriltag_36h10")]
    AprilTag36h10,
    #[param(name = "apriltag_36h11")]
    AprilTag36h11,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArucoQuad {
    pub corners: [PointI; 4],
}

impl From<[PointI; 4]> for ArucoQuad {
    fn from(corners: [PointI; 4]) -> Self {
        Self { corners }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArucoQuads {
    pub items: Vec<ArucoQuad>,
}

/// One decoded marker.
///
/// The staged decoders ([`crate::QuadDetectionDecoder`] and the
/// `aruco.decode_bit_grids` catalog stage) report `quad` in marker order:
/// corner 0 is the marker's own top-left corner, then top-right,
/// bottom-right and bottom-left, clockwise on screen (`y` down), whatever
/// the marker's rotation in the image (see [`crate::marker_order`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArucoDetection2d {
    pub id: u32,
    /// Quarter turns between `quad`'s corner order and the marker's own:
    /// marker corner `i` is `quad.corners[(i + 4 - rotation) % 4]`. 0 for
    /// every staged decoder output, whose corners are already in marker
    /// order (earlier releases reported the candidate quad's order and the
    /// decoded rotation relative to it).
    pub rotation: u8,
    pub hamming_distance: u8,
    pub quad: ArucoQuad,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArucoDetections {
    pub items: Vec<ArucoDetection2d>,
}

/// Sub-pixel corners of one quad, pixel centres at integer coordinates, in
/// the order of the input quad's corners: marker order for the corners of
/// detections (decoder outputs and [`crate::CornerRefiner`] on detections),
/// the candidate quad's own order for quads that have not been decoded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefinedQuad {
    pub corners: [PointF; 4],
    /// `false` when refinement failed (weak edge, short side, or a corner
    /// moved too far) and `corners` are the input corners as `f32`.
    pub refined: bool,
}

impl RefinedQuad {
    /// The input corners unchanged, marked as not refined.
    pub fn unrefined(quad: &ArucoQuad) -> Self {
        Self {
            corners: quad.corners.map(|corner| PointF {
                x: corner.x as f32,
                y: corner.y as f32,
            }),
            refined: false,
        }
    }

    /// The corners starting at the marker's own first corner (the order
    /// OpenCV reports), given the detection's `rotation` relative to these
    /// corners: marker corner `i` is `corners[(i + 4 - rotation) % 4]`
    /// ([`crate::marker_order`]). Decoder outputs are already in marker
    /// order with rotation 0, so for them, and for corners refined from
    /// them, this returns `corners` unchanged; it reorders corners whose
    /// rotation is not 0, such as a candidate quad decoded with
    /// [`crate::QuadDecoder`]. The pose functions take corners in whatever
    /// order they are given.
    pub fn marker_order(&self, rotation: u8) -> [PointF; 4] {
        crate::marker_order(self.corners, rotation)
    }
}

/// Output of [`crate::CornerRefiner`]: `items[i]` refines the corners of
/// the `i`-th input detection or quad.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefinedCorners {
    pub items: Vec<RefinedQuad>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArucoDictionary {
    pub kind: ArucoDictionaryKind,
    pub marker_size: u8,
    pub marker_count: usize,
    pub max_correction_bits: u8,
    pub(crate) marker_chunks: &'static [&'static [ArucoMarker]],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArucoMarker {
    pub id: u32,
    pub rotations: [[u8; 7]; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkerMetadata {
    pub id: u32,
    pub marker_size: u8,
    pub payload_bits: u16,
    pub border_bits: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CorrectionPolicy {
    pub max_correction_bits: u8,
    pub inclusive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DictionaryValidationReport {
    pub kind: ArucoDictionaryKind,
    pub declared_marker_count: usize,
    pub actual_marker_count: usize,
    pub marker_size: u8,
    pub duplicate_ids: Vec<u32>,
    pub collisions: Vec<DictionaryCollision>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DictionaryCollision {
    pub lhs_id: u32,
    pub lhs_rotation: u8,
    pub rhs_id: u32,
    pub rhs_rotation: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DictionaryLookupTable {
    pub marker_size: u8,
    pub byte_count: usize,
    pub entries: Vec<DictionaryLookupEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DictionaryLookupEntry {
    pub id: u32,
    pub rotation: u8,
    pub bytes: [u8; 7],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CandidateQuad {
    pub quad: ArucoQuad,
    pub source_index: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampledGrid {
    pub candidate_index: usize,
    pub grid_size: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DecodedMarkerHandoff {
    pub candidate_index: usize,
    pub id: u32,
    pub rotation: u8,
    pub hamming_distance: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RejectedCandidate {
    pub candidate_index: usize,
    pub reason: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArucoDetectorBoundary {
    PrimitiveOnly,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatialMergeConfig {
    pub center_dist_px: f32,
    pub min_area_ratio: f32,
    pub max_corner_dist_px: f32,
}

#[derive(Debug, Default)]
pub struct SpatialMergeScratch {
    pub(crate) centers: Vec<(f32, f32)>,
    pub(crate) areas: Vec<f32>,
    pub(crate) grid: BTreeMap<(i32, i32), Vec<usize>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DetectionAreaFilterConfig {
    pub min_area: f32,
    pub max_area: Option<f32>,
    pub suppress_nested: bool,
    pub nested_area_ratio_max: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DetectionIdFilterConfig {
    pub min_id: Option<u32>,
    pub max_id: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectionSelectMode {
    LeftMost,
    RightMost,
    TopMost,
    BottomMost,
    Largest,
    Smallest,
}
