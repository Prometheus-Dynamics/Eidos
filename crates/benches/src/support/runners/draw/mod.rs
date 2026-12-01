use super::*;
pub(crate) fn run_draw_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let mut frame = build_frame(size, row.input_format)?;
    let mask = build_mask_frame(size, FourCc::R8)?;
    let contours = synthetic_contours(size);
    let detections = synthetic_aruco_detections();
    let components = synthetic_components();
    let heatmap = build_heatmap_frame(size, FourCc::R8)?;
    let labels = vec![1u32; size.width as usize * size.height as usize];
    let overlay = build_frame(size, row.input_format)?;
    let overlay_window = eidos_draw::PreparedOverlayWindow::new(size.width, size.height);
    let calibration = synthetic_calibration(size);
    let flow = synthetic_flow_observations();
    let primitive_batch = eidos_draw::PreparedDrawBatch::new(synthetic_draw_primitives(size));
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;

    let operation_metrics = match row.operation {
        "draw_primitives" => {
            let mut op = eidos_draw::PrimitiveDrawer::new(eidos_draw::DrawConfig::default());
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply_batch(eidos_draw::PreparedDrawBatchArgs {
                        frame: &mut frame,
                        batch: &primitive_batch,
                    })?;
                    checksum = checksum.saturating_add(frame.descriptor().width as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "overlay_mask"
        | "overlay_mask_replace"
        | "overlay_mask_source_over"
        | "overlay_mask_additive" => {
            let blend = draw_blend_mode(row.operation);
            let mut op = eidos_draw::MaskOverlay::new(
                eidos_core::Rgba8 {
                    r: 255,
                    g: 0,
                    b: 0,
                    a: 128,
                },
                eidos_draw::DrawConfig {
                    blend,
                    ..eidos_draw::DrawConfig::default()
                },
            );
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply_prepared(eidos_draw::PreparedMaskOverlayArgs {
                        frame: &mut frame,
                        mask: &mask,
                        window: overlay_window,
                    })?;
                    checksum = checksum.saturating_add(frame.descriptor().width as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "draw_contours" => {
            let mut op = eidos_draw::ContourDrawer::new(
                eidos_core::Rgba8 {
                    r: 0,
                    g: 255,
                    b: 0,
                    a: 255,
                },
                eidos_draw::DrawConfig::default(),
            );
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(eidos_draw::ContourDrawArgs {
                        frame: &mut frame,
                        contours: &contours,
                    })?;
                    checksum = checksum.saturating_add(contours.items.len() as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "draw_detections" => {
            let mut op = eidos_draw::DetectionDrawer::new(
                eidos_core::Rgba8 {
                    r: 0,
                    g: 255,
                    b: 0,
                    a: 255,
                },
                eidos_draw::DrawConfig::default(),
            );
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(eidos_draw::DetectionDrawArgs {
                        frame: &mut frame,
                        detections: &detections,
                    })?;
                    checksum = checksum.saturating_add(detections.items.len() as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "draw_component_labels" => {
            let mut op = eidos_draw::ComponentLabelDrawer::new(
                eidos_draw::ComponentLabelStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(
                        op.apply(eidos_draw::ComponentLabelDrawArgs {
                            frame: &mut frame,
                            components: &components,
                        })?
                        .len() as u64,
                    );
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "draw_pose_axes" => {
            let mut op = eidos_draw::PoseAxesDrawer::new(
                eidos_draw::PoseAxesStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(eidos_draw::PoseAxesDrawArgs {
                        frame: &mut frame,
                        pose: synthetic_device_pose(),
                        calibration,
                    })?;
                    checksum = checksum.saturating_add(frame.descriptor().height as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "draw_flow_vectors" => {
            let mut op = eidos_draw::FlowVectorDrawer::new(
                eidos_draw::FlowVectorStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(eidos_draw::FlowVectorDrawArgs {
                        frame: &mut frame,
                        observations: &flow,
                    })?;
                    checksum = checksum.saturating_add(flow.len() as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "draw_heat_map" => {
            let mut op = eidos_draw::HeatMapDrawer::new(
                eidos_draw::HeatMapStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(eidos_draw::HeatMapDrawArgs {
                        frame: &mut frame,
                        heatmap: &heatmap,
                    })?;
                    checksum = checksum.saturating_add(frame.descriptor().width as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "draw_label_map" => {
            let mut op = eidos_draw::LabelMapDrawer::new(
                eidos_draw::LabelMapStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(eidos_draw::LabelMapDrawArgs {
                        frame: &mut frame,
                        labels: eidos_draw::LabelMapView {
                            labels: &labels,
                            width: size.width,
                            height: size.height,
                        },
                    })?;
                    checksum = checksum.saturating_add(labels.len() as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "overlay_frame"
        | "overlay_frame_replace"
        | "overlay_frame_source_over"
        | "overlay_frame_additive" => {
            let blend = draw_blend_mode(row.operation);
            let mut op = eidos_draw::FrameOverlay::new(eidos_draw::DrawConfig {
                blend,
                ..eidos_draw::DrawConfig::default()
            });
            let src = eidos_core::OverlayFrame::try_from_frame(overlay)?;
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply_prepared(eidos_draw::PreparedFrameOverlayArgs {
                        src: &src,
                        dst: &mut frame,
                        window: overlay_window,
                    })?;
                    checksum = checksum.saturating_add(frame.descriptor().width as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        _ => return missing_runner("draw", row.operation),
    };
    finish_report_with_optional_metrics_and_memory(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        operation_metrics,
        0,
        0,
    )
}

fn draw_blend_mode(operation: &str) -> eidos_draw::BlendMode {
    match operation {
        "overlay_mask_source_over" | "overlay_frame" | "overlay_frame_source_over" => {
            eidos_draw::BlendMode::SourceOver
        }
        "overlay_mask_additive" | "overlay_frame_additive" => eidos_draw::BlendMode::Additive,
        _ => eidos_draw::BlendMode::Replace,
    }
}
