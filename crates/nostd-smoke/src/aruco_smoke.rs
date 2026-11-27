//! Real `no_std` ArUco / AprilTag detector smoke pipeline:
//! synthesizes bordered fiducial marker frames and runs both
//! [`eidos_detectors::aruco::ArucoDetector`] (`Aruco4x4_50`) and
//! [`eidos_detectors::aruco::TrackedTagDetector`] (`AprilTag36h11`, full-search
//! frame followed by a tracked ROI frame) completely without `std`.

use alloc::vec;

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoMaskPrepConfig, BitGrid, CandidateQuadFinderConfig,
    CornerRefiner, MarkerValidationConfig, MarkerValidator, QuadDecodePolicy, QuadDetectionDecoder,
    SUBPIXEL_QUAD_EDGE_OFFSET, dictionary,
};
use eidos_core::{EidosResult, FourCc, FrameLease};
use eidos_detectors::aruco::{
    ArucoDetector, ArucoDetectorConfig, TrackedTagConfig, TrackedTagDetector, TrackedTagOutput,
    TrackedTagStages,
};
use eidos_frame::from_bytes;

pub const WIDTH: u32 = 160;
pub const HEIGHT: u32 = 120;

/// Summary returned from [`run_aruco_smoke`] so both the bare-metal binary
/// (`black_box`) and host `no_std` tests confirm real detections.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArucoSmokeSummary {
    pub aruco_id: Option<u32>,
    pub tracked_full_id: Option<u32>,
    pub tracked_roi_id: Option<u32>,
    pub frame1_was_tracked: bool,
    pub frame1_level_pixels: u64,
}

/// Renders a crisp synthetic `WIDTH x HEIGHT` `R8` frame containing a single
/// bordered fiducial marker centered at `(origin_x, origin_y)` with `cell_px`
/// pixels per cell.
pub fn render_synthetic_tag(
    kind: ArucoDictionaryKind,
    id: u32,
    origin_x: usize,
    origin_y: usize,
    cell_px: usize,
) -> EidosResult<FrameLease> {
    let dict = dictionary(kind);
    let grid = BitGrid::from_marker(dict, id, 0).expect("valid marker id");
    let total_cells = usize::from(dict.marker_size) + 2;
    let w = WIDTH as usize;
    let h = HEIGHT as usize;
    let mut pixels = vec![240u8; w * h];

    for cy in 0..total_cells {
        for cx in 0..total_cells {
            let is_border = cx == 0 || cy == 0 || cx + 1 == total_cells || cy + 1 == total_cells;
            let white = !is_border && grid.bit(cx - 1, cy - 1);
            let value = if white { 240u8 } else { 16u8 };
            for py in 0..cell_px {
                let y = origin_y + cy * cell_px + py;
                if y >= h {
                    continue;
                }
                let row = y * w;
                for px in 0..cell_px {
                    let x = origin_x + cx * cell_px + px;
                    if x < w {
                        pixels[row + x] = value;
                    }
                }
            }
        }
    }

    from_bytes(FourCc::R8, WIDTH, HEIGHT, &pixels)
}

/// Runs both [`ArucoDetector`] (`Aruco4x4_50`, ID 7) and [`TrackedTagDetector`]
/// (`AprilTag36h11`, ID 3, full search on frame 0 + tracked ROI on frame 1) in
/// `no_std` + `alloc`.
pub fn run_aruco_smoke() -> EidosResult<ArucoSmokeSummary> {
    // 1. Single-frame ArucoDetector on Aruco4x4_50 (exercises the zero-LUT
    //    no_std 4x4 Hamming-1 fallback rather than allocating 512 KiB).
    let aruco_frame = render_synthetic_tag(ArucoDictionaryKind::Aruco4x4_50, 7, 50, 30, 10)?;
    let dict4 = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut aruco_det = ArucoDetector::new(ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::Aruco4x4_50,
        max_correction_bits: dict4.max_correction_bits,
        mask: ArucoMaskPrepConfig::default(),
        quads: CandidateQuadFinderConfig::default(),
        decode: QuadDecodePolicy::ADAPTIVE,
    });
    let mut aruco_out = ArucoDetections::default();
    aruco_det.apply_into(&aruco_frame, &mut aruco_out)?;
    let aruco_id = aruco_out.items.first().map(|d| d.id);

    // 2. TrackedTagDetector on AprilTag36h11 across two frames (frame 0 full
    //    search, frame 1 slight shift -> tracked ROI pass).
    let dict36 = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let frame0 = render_synthetic_tag(ArucoDictionaryKind::AprilTag36h11, 3, 40, 20, 10)?;
    let frame1 = render_synthetic_tag(ArucoDictionaryKind::AprilTag36h11, 3, 42, 21, 10)?;
    let mut tracked = TrackedTagDetector::new(
        TrackedTagStages {
            mask: ArucoMaskPrepConfig::default(),
            quads: CandidateQuadFinderConfig::default(),
            decoder: QuadDetectionDecoder::new_with_policy(
                dict36,
                dict36.max_correction_bits,
                QuadDecodePolicy {
                    validation: None,
                    ..QuadDecodePolicy::ADAPTIVE
                },
            ),
            validator: MarkerValidator::new(dict36, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::default(),
            edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
        },
        TrackedTagConfig::default(),
    );
    let mut tracked_out = TrackedTagOutput::default();
    let _rep0 = tracked.apply_frame_into(&frame0, &mut tracked_out)?;
    let tracked_full_id = tracked_out.validated.kept.items.first().map(|d| d.id);

    let rep1 = tracked.apply_frame_into(&frame1, &mut tracked_out)?;
    let tracked_roi_id = tracked_out.validated.kept.items.first().map(|d| d.id);

    Ok(ArucoSmokeSummary {
        aruco_id,
        tracked_full_id,
        tracked_roi_id,
        frame1_was_tracked: rep1.tracked_pass && rep1.plan.full_search.is_none(),
        frame1_level_pixels: rep1.level_pixels,
    })
}
