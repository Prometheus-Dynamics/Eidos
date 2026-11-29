use super::*;
pub(crate) fn run_connected_component_boundaries_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let mask = build_mask_frame(size, row.input_format)?;
    let config = eidos_contour::ContourFinderConfig {
        external_only: matches!(
            row.operation,
            "connected_component_external_boundaries" | "link_runs_external_boundaries"
        ),
        algorithm: match row.operation {
            "raster_boundary_scan" => ContourTraceAlgorithm::RasterBoundaryScan,
            "link_runs_external_boundaries" | "link_runs_ccomp_boundaries" => {
                ContourTraceAlgorithm::LinkRunsExternalBoundary
            }
            "suzuki_abe_external_border_following" => {
                ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing
            }
            "suzuki_abe_ccomp_border_following" => {
                ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing
            }
            "suzuki_abe_ccomp_border_following_release_scratch" => {
                ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing
            }
            _ => ContourTraceAlgorithm::ConnectedComponentBoundary,
        },
        ..eidos_contour::ContourFinderConfig::default()
    };
    let mut op = ContourFinder::new(config).with_metrics_level(CvMetricsLevel::Detailed);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    crate::case::counted(|| -> Result<(), EidosError> {
        for _ in 0..iterations {
            let contours = op.apply(ContourFinderArgs { mask: &mask })?;
            checksum = checksum.saturating_add(contours.items.len() as u64);
        }
        Ok(())
    })?;
    if row.operation == "suzuki_abe_ccomp_border_following_release_scratch" {
        let output = op.take_output_and_release_retained_scratch();
        checksum = checksum
            .saturating_add(output.contours.items.len() as u64)
            .saturating_add(output.hierarchy.len() as u64);
        return finish_report_with_retained_override(
            BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
            op.metrics(),
            op.scratch_capacity_bytes()
                .saturating_add(op.retained_point_capacity_bytes()),
        );
    }
    finish_report_with_extra_retained(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        op.metrics(),
        op.retained_point_capacity_bytes(),
    )
}

pub(crate) fn run_contour_analysis_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let contours = synthetic_contours(size);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "measure_contours" => {
            let mut op = eidos_contour::ContourMeasurer::new();
            crate::case::counted(|| {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(op.apply(&contours).items.len() as u64);
                }
            });
        }
        "filter_contours" => {
            let mut op = eidos_contour::ContourFilter::new(eidos_contour::ContourFilterConfig {
                min_points: Some(4),
                min_width: Some(2),
                min_height: Some(2),
                ..eidos_contour::ContourFilterConfig::default()
            });
            crate::case::counted(|| {
                for _ in 0..iterations {
                    let mut mutable_contours = contours.clone();
                    op.apply(&mut mutable_contours);
                    checksum = checksum.saturating_add(mutable_contours.items.len() as u64);
                }
            });
        }
        "select_largest_contour" => {
            let mut op =
                eidos_contour::LargestContour::new(eidos_contour::LargestContourMetric::Area);
            crate::case::counted(|| {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(op.apply(&contours).is_some() as u64);
                }
            });
        }
        "rank_contours" => {
            let mut op = eidos_contour::ContourRanker::new(eidos_contour::ContourRankConfig {
                metric: eidos_contour::LargestContourMetric::Area,
                limit: Some(16),
                ..eidos_contour::ContourRankConfig::default()
            });
            crate::case::counted(|| {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(op.apply(&contours).indices.len() as u64);
                }
            });
        }
        "analyze_contours" => {
            crate::case::counted(|| {
                for _ in 0..iterations {
                    for contour in &contours.items {
                        checksum = checksum.saturating_add(
                            eidos_contour::analyze_contour(contour).point_count as u64,
                        );
                    }
                }
            });
        }
        "convex_hull" => {
            crate::case::counted(|| {
                for _ in 0..iterations {
                    for contour in &contours.items {
                        checksum =
                            checksum.saturating_add(
                                eidos_contour::convex_hull(contour).points.len() as u64,
                            );
                    }
                }
            });
        }
        "convexity_defects" => {
            crate::case::counted(|| {
                for _ in 0..iterations {
                    for contour in &contours.items {
                        checksum = checksum.saturating_add(
                            eidos_contour::convexity_defects(contour).items.len() as u64,
                        );
                    }
                }
            });
        }
        "enclosing_circle" => {
            crate::case::counted(|| {
                for _ in 0..iterations {
                    for contour in &contours.items {
                        checksum = checksum.saturating_add(
                            eidos_contour::enclosing_circle(contour)
                                .map(|circle| circle.radius as u64)
                                .unwrap_or(0),
                        );
                    }
                }
            });
        }
        "simplify_contours" => {
            let mut op =
                eidos_contour::ContourSimplifier::new(eidos_contour::SimplifyConfig::default());
            crate::case::counted(|| {
                for _ in 0..iterations {
                    let mut mutable_contours = contours.clone();
                    op.apply(&mut mutable_contours);
                    checksum = checksum.saturating_add(
                        mutable_contours
                            .items
                            .iter()
                            .map(|contour| contour.points.len() as u64)
                            .sum(),
                    );
                }
            });
        }
        "extract_quads" => {
            crate::case::counted(|| {
                for _ in 0..iterations {
                    for contour in &contours.items {
                        checksum =
                            checksum.saturating_add(
                                eidos_contour::quad_candidate(contour).is_some() as u64,
                            );
                    }
                }
            });
        }
        "shape_matching" => {
            let reference = &contours.items[0];
            crate::case::counted(|| {
                for _ in 0..iterations {
                    for contour in &contours.items {
                        checksum = checksum.saturating_add(
                            eidos_contour::match_contour_shapes(
                                reference,
                                contour,
                                eidos_contour::ShapeMatchMetric::HuI2,
                            )
                            .score
                            .to_bits(),
                        );
                    }
                }
            });
        }
        _ => return missing_runner("contour", row.operation),
    }
    finish_report_with_scratch(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        0,
    )
}
