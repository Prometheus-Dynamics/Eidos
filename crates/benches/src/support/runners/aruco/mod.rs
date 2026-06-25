use super::*;
pub(crate) fn run_aruco_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let frame = build_frame(size, row.input_format)?;
    let quad = synthetic_aruco_quad(size);
    let quads = eidos_aruco::ArucoQuads { items: vec![quad] };
    let dictionary = eidos_aruco::dictionary(eidos_aruco::ArucoDictionaryKind::Aruco4x4_50);
    let grid =
        eidos_aruco::BitGrid::from_marker(dictionary, 0, 0).ok_or(EidosError::OperationFailed {
            context: "eidos-benches::support_matrix".to_owned(),
            reason: "synthetic ArUco marker is missing from dictionary".to_owned(),
        })?;
    let detections = synthetic_aruco_detections();
    let calibration = synthetic_calibration(size);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "sample_bit_grid" => {
            let mut op = eidos_aruco::BitGridSampler::new(eidos_aruco::BitGridSamplerConfig {
                marker_size: dictionary.marker_size,
                threshold: 128,
                border_bits: 0,
                sample_mode: eidos_aruco::BitGridSampleMode::Point,
            });
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_aruco::BitGridSamplerArgs {
                        frame: &frame,
                        quad: &quad,
                    })?
                    .size() as u64,
                );
            }
        }
        "detect_and_decode_quads" => {
            let mut op =
                eidos_aruco::QuadDetectionDecoder::new(dictionary, dictionary.max_correction_bits);
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_aruco::DecodeQuadsArgs {
                        frame: &frame,
                        quads: &quads,
                    })?
                    .items
                    .len() as u64,
                );
            }
        }
        "decode_quad" => {
            let op = eidos_aruco::QuadDecoder::new(dictionary);
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.decode_bits(&grid)
                        .map(|marker| marker.id as u64)
                        .unwrap_or(0),
                );
            }
        }
        "estimate_tag_pose" => {
            let mut op = eidos_aruco::TagPoseEstimator::new(0.1);
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_aruco::PoseArgs {
                        detections: &detections,
                        calibration: &calibration,
                    })?
                    .items
                    .len() as u64,
                );
            }
        }
        _ => return missing_runner("aruco", row.operation),
    }
    finish_report_with_scratch(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        0,
    )
}
