use super::*;
pub(crate) fn run_detector_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let frame = build_frame(size, row.input_format)?;
    let mut mask = build_mask_frame(size, FourCc::R8)?;
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "aruco_mask_prep" => {
            let mut op = eidos_detectors::aruco::ArucoMaskPrep::new(
                eidos_detectors::aruco::ArucoMaskPrepConfig::default(),
            );
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(eidos_detectors::aruco::ArucoMaskPrepArgs {
                        src: (&frame).into(),
                        dst: &mut mask,
                    })?;
                    checksum = checksum.saturating_add(mask.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
        }
        "find_candidate_quads" => {
            let mut op = eidos_detectors::aruco::CandidateQuadFinder::new(
                eidos_detectors::aruco::CandidateQuadFinderConfig::default(),
            );
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    let (quads, _) =
                        op.apply(eidos_detectors::aruco::CandidateQuadFinderArgs { mask: &mask })?;
                    checksum = checksum.saturating_add(quads.items.len() as u64);
                }
                Ok(())
            })?;
        }
        "detect_aruco" | "run_pipeline" => {
            let mut op = eidos_detectors::aruco::ArucoDetector::new(
                eidos_detectors::aruco::ArucoDetectorConfig::default(),
            );
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    checksum =
                        checksum.saturating_add(
                            op.apply_with_report(&frame)?.detections.items.len() as u64,
                        );
                }
                Ok(())
            })?;
        }
        _ => return missing_runner("detectors", row.operation),
    }
    finish_report_with_scratch(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        0,
    )
}
