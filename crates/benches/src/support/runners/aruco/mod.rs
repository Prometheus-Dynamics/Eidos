use super::*;
pub(crate) fn run_aruco_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    // Each operation builds only its own inputs: what one does not read
    // (a frame copy, the pose inputs) would be setup inside its measured
    // region all the same (op_metrics regions hold setup and iterations).
    let operation = row.operation;
    let frame = match operation {
        "sample_bit_grid" | "detect_and_decode_quads" => Some(build_frame(size, row.input_format)?),
        _ => None,
    };
    let quad = synthetic_aruco_quad(size);
    let quads = eidos_aruco::ArucoQuads {
        items: if operation == "detect_and_decode_quads" {
            vec![quad]
        } else {
            Vec::new()
        },
    };
    let dictionary = eidos_aruco::dictionary(eidos_aruco::ArucoDictionaryKind::Aruco4x4_50);
    let grid = if operation == "decode_quad" {
        Some(eidos_aruco::BitGrid::from_marker(dictionary, 0, 0).ok_or(
            EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: "synthetic ArUco marker is missing from dictionary".to_owned(),
            },
        )?)
    } else {
        None
    };
    let detections = if operation == "estimate_tag_pose" {
        synthetic_aruco_detections()
    } else {
        eidos_aruco::ArucoDetections { items: Vec::new() }
    };
    let calibration = synthetic_calibration(size);
    let input_missing = || EidosError::OperationFailed {
        context: "eidos-benches::support_matrix".to_owned(),
        reason: format!("aruco runner built no input for `{operation}`"),
    };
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
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(
                        op.apply(eidos_aruco::BitGridSamplerArgs {
                            frame: frame.as_ref().ok_or_else(input_missing)?.into(),
                            quad: &quad,
                        })?
                        .size() as u64,
                    );
                }
                Ok(())
            })?;
        }
        "detect_and_decode_quads" => {
            let mut op =
                eidos_aruco::QuadDetectionDecoder::new(dictionary, dictionary.max_correction_bits);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(
                        op.apply(eidos_aruco::DecodeQuadsArgs {
                            frame: frame.as_ref().ok_or_else(input_missing)?.into(),
                            quads: &quads,
                        })?
                        .items
                        .len() as u64,
                    );
                }
                Ok(())
            })?;
        }
        "decode_quad" => {
            let op = eidos_aruco::QuadDecoder::new(dictionary);
            let grid = grid.as_ref().ok_or_else(input_missing)?;
            crate::case::counted(|| {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(
                        op.decode_bits(grid)
                            .map(|marker| marker.id as u64)
                            .unwrap_or(0),
                    );
                }
            });
        }
        "estimate_tag_pose" => {
            let mut op = eidos_aruco::TagPoseEstimator::new(0.1);
            crate::case::counted(|| -> Result<(), EidosError> {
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
                Ok(())
            })?;
        }
        _ => return missing_runner("aruco", row.operation),
    }
    finish_report_with_scratch(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        0,
    )
}
