use crate::{
    EidosResult,
    signedoff_components::{self, SignedOffComponentsScratch},
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignedOffDimMaskArgs<'a> {
    pub luma: &'a [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignedOffDimEvidence {
    pub dark: Vec<u8>,
    pub sau20_closed: Vec<u8>,
    pub sau6_closed: Vec<u8>,
    pub wolf12_closed: Vec<u8>,
    pub cell: Vec<u8>,
    pub grad8: Vec<u8>,
    pub grad10: Vec<u8>,
    pub abs5: Vec<u8>,
    pub abs6: Vec<u8>,
    pub tb7: Vec<u8>,
    pub tb9: Vec<u8>,
    pub edge12: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignedOffDimMaskScratch {
    sau20: Vec<u8>,
    sau6: Vec<u8>,
    wolf12: Vec<u8>,
    tmp_a: Vec<u8>,
    tmp_b: Vec<u8>,
    tmp_c: Vec<u8>,
    mean: Vec<f32>,
    std: Vec<f32>,
    min_u8: Vec<u8>,
    max_u8: Vec<u8>,
    gray_tmp_a: Vec<u8>,
    gray_tmp_b: Vec<u8>,
    f32_tmp_a: Vec<f32>,
    f32_tmp_b: Vec<f32>,
    cell_active: Vec<u8>,
    components: SignedOffComponentsScratch,
}

pub struct SignedOffDimMaskBuilder;

impl SignedOffDimMaskBuilder {
    pub fn build_evidence(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &mut SignedOffDimEvidence,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        resize_zero(&mut evidence.dark, pixels);
        resize_zero(&mut evidence.sau20_closed, pixels);
        resize_zero(&mut evidence.sau6_closed, pixels);
        resize_zero(&mut evidence.wolf12_closed, pixels);
        resize_zero(&mut evidence.cell, pixels);
        resize_zero(&mut evidence.grad8, pixels);
        resize_zero(&mut evidence.grad10, pixels);
        resize_zero(&mut evidence.abs5, pixels);
        resize_zero(&mut evidence.abs6, pixels);
        resize_zero(&mut evidence.tb7, pixels);
        resize_zero(&mut evidence.tb9, pixels);
        resize_zero(&mut evidence.edge12, pixels);
        resize_zero(&mut scratch.sau20, pixels);
        resize_zero(&mut scratch.sau6, pixels);
        resize_zero(&mut scratch.wolf12, pixels);
        resize_zero(&mut scratch.tmp_a, pixels);
        resize_zero(&mut scratch.tmp_b, pixels);
        resize_zero(&mut scratch.tmp_c, pixels);
        scratch.mean.clear();
        scratch.mean.resize(pixels, 0.0);
        scratch.std.clear();
        scratch.std.resize(pixels, 0.0);
        scratch.f32_tmp_a.clear();
        scratch.f32_tmp_a.resize(pixels, 0.0);
        scratch.f32_tmp_b.clear();
        scratch.f32_tmp_b.resize(pixels, 0.0);
        resize_zero(&mut scratch.min_u8, pixels);
        resize_zero(&mut scratch.max_u8, pixels);
        resize_zero(&mut scratch.gray_tmp_a, pixels);
        resize_zero(&mut scratch.gray_tmp_b, pixels);

        dark_sauvola_mask(
            args.width,
            args.height,
            args.luma,
            20,
            0.15,
            3.0,
            &mut scratch.mean,
            &mut scratch.std,
            &mut scratch.f32_tmp_a,
            &mut scratch.f32_tmp_b,
            &mut scratch.tmp_a,
        );
        close_bool(
            args.width,
            args.height,
            &scratch.tmp_a,
            3,
            &mut scratch.tmp_b,
            &mut scratch.sau20,
        );
        evidence.sau20_closed.copy_from_slice(&scratch.sau20);

        dark_sauvola_mask(
            args.width,
            args.height,
            args.luma,
            6,
            0.35,
            0.0,
            &mut scratch.mean,
            &mut scratch.std,
            &mut scratch.f32_tmp_a,
            &mut scratch.f32_tmp_b,
            &mut scratch.tmp_a,
        );
        close_bool(
            args.width,
            args.height,
            &scratch.tmp_a,
            3,
            &mut scratch.tmp_b,
            &mut scratch.sau6,
        );
        evidence.sau6_closed.copy_from_slice(&scratch.sau6);

        dark_wolf_mask(
            args.width,
            args.height,
            args.luma,
            12,
            0.20,
            3.0,
            &mut scratch.mean,
            &mut scratch.std,
            &mut scratch.f32_tmp_a,
            &mut scratch.f32_tmp_b,
            &mut scratch.tmp_a,
        );
        close_bool(
            args.width,
            args.height,
            &scratch.tmp_a,
            3,
            &mut scratch.tmp_b,
            &mut scratch.wolf12,
        );
        evidence.wolf12_closed.copy_from_slice(&scratch.wolf12);

        for i in 0..pixels {
            evidence.dark[i] =
                active(scratch.sau20[i] != 0 || scratch.sau6[i] != 0 || scratch.wolf12[i] != 0);
        }

        cell_active_bright16(
            args.width,
            args.height,
            args.luma,
            16,
            8,
            10,
            &mut scratch.cell_active,
        );
        expand_cells(
            args.width,
            args.height,
            16,
            8,
            &scratch.cell_active,
            &mut evidence.cell,
        );

        local_gradient_mask(
            args.width,
            args.height,
            args.luma,
            8,
            8,
            &mut scratch.min_u8,
            &mut scratch.max_u8,
            &mut evidence.grad8,
        );
        local_gradient_mask(
            args.width,
            args.height,
            args.luma,
            8,
            10,
            &mut scratch.min_u8,
            &mut scratch.max_u8,
            &mut evidence.grad10,
        );
        local_absmean_mask(
            args.width,
            args.height,
            args.luma,
            8,
            5,
            &mut scratch.mean,
            &mut evidence.abs5,
        );
        local_absmean_mask(
            args.width,
            args.height,
            args.luma,
            8,
            6,
            &mut scratch.mean,
            &mut evidence.abs6,
        );
        local_tophat_blackhat_mask(
            args.width,
            args.height,
            args.luma,
            8,
            7,
            &mut scratch.min_u8,
            &mut scratch.max_u8,
            &mut scratch.gray_tmp_a,
            &mut scratch.gray_tmp_b,
            &mut evidence.tb7,
        );
        local_tophat_blackhat_mask(
            args.width,
            args.height,
            args.luma,
            8,
            9,
            &mut scratch.min_u8,
            &mut scratch.max_u8,
            &mut scratch.gray_tmp_a,
            &mut scratch.gray_tmp_b,
            &mut evidence.tb9,
        );
        pixel_edge_mask(args.width, args.height, args.luma, 12, &mut evidence.edge12);
        Ok(())
    }

    pub fn build_initial_current_boxes(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        sau20_box: &mut Vec<u8>,
        sau6_box: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        signedoff_components::fill_component_boxes(
            &evidence.sau20_closed,
            args.width,
            args.height,
            40,
            0.08,
            2,
            &mut scratch.components,
            sau20_box,
        )?;
        signedoff_components::fill_component_boxes(
            &evidence.sau6_closed,
            args.width,
            args.height,
            40,
            0.08,
            2,
            &mut scratch.components,
            sau6_box,
        )?;
        Ok(())
    }

    pub fn build_current_initial_masks(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        cell_b16_d12: &mut Vec<u8>,
        raw_evidence: &mut Vec<u8>,
        support_g8: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        resize_zero(cell_b16_d12, pixels);
        resize_zero(raw_evidence, pixels);
        resize_zero(support_g8, pixels);
        resize_zero(&mut scratch.tmp_a, pixels);
        dilate_bool(args.width, args.height, &evidence.cell, 12, cell_b16_d12);
        for i in 0..pixels {
            raw_evidence[i] = evidence.dark[i] | evidence.cell[i];
        }
        dilate_bool(args.width, args.height, raw_evidence, 8, support_g8);
        Ok(())
    }

    pub fn build_current_wolf20_grow(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        resize_zero(dst, pixels);
        resize_zero(&mut scratch.tmp_a, pixels);
        resize_zero(&mut scratch.tmp_b, pixels);
        scratch.mean.clear();
        scratch.mean.resize(pixels, 0.0);
        scratch.std.clear();
        scratch.std.resize(pixels, 0.0);
        scratch.f32_tmp_a.clear();
        scratch.f32_tmp_a.resize(pixels, 0.0);
        scratch.f32_tmp_b.clear();
        scratch.f32_tmp_b.resize(pixels, 0.0);
        dark_wolf_mask(
            args.width,
            args.height,
            args.luma,
            20,
            0.40,
            3.0,
            &mut scratch.mean,
            &mut scratch.std,
            &mut scratch.f32_tmp_a,
            &mut scratch.f32_tmp_b,
            &mut scratch.tmp_a,
        );
        dilate_bool(args.width, args.height, &scratch.tmp_a, 8, dst);
        Ok(())
    }

    pub fn build_current_sau20_tail_rescue(
        args: SignedOffDimMaskArgs<'_>,
        sau20_box: &[u8],
        wolf20_grow: &[u8],
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        if sau20_box.len() < pixels || wolf20_grow.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off current tail rescue source is smaller than dimensions",
            });
        }
        resize_zero(dst, pixels);
        let sau20_count = count_nonzero(&sau20_box[..pixels]);
        let sau20_frac = sau20_count as f64 / pixels.max(1) as f64;
        if !!(0.05..=0.50).contains(&sau20_frac) {
            return Ok(());
        }
        let low_rescue = if (sau20_count as f64) < pixels as f64 * 0.04 {
            wolf20_grow
        } else {
            sau20_box
        };
        dst[..pixels].copy_from_slice(&low_rescue[..pixels]);
        Ok(())
    }

    pub fn build_current_wolf_box_seed_guarded(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        signedoff_components::fill_component_boxes_seed_partition_guarded(
            &evidence.wolf12_closed,
            args.width,
            args.height,
            40,
            0.08,
            2,
            0.32,
            3,
            &mut scratch.components,
            dst,
        )
    }

    pub fn build_current_wolf_box_shadowclip(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        wolf_box: &[u8],
        raw_evidence: &[u8],
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        if wolf_box.len() < pixels || raw_evidence.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off shadowclip source is smaller than dimensions",
            });
        }
        resize_zero(&mut scratch.tmp_a, pixels);
        resize_zero(&mut scratch.tmp_b, pixels);
        resize_zero(&mut scratch.tmp_c, pixels);
        pixel_axis_edge_masks(
            args.width,
            args.height,
            args.luma,
            12,
            &mut scratch.tmp_a,
            &mut scratch.tmp_b,
        );
        dilate_bool(
            args.width,
            args.height,
            raw_evidence,
            12,
            &mut scratch.tmp_c,
        );
        dst.clear();
        dst.extend_from_slice(&wolf_box[..pixels]);

        signedoff_components::connected_components_8(
            wolf_box,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let frame_area = pixels as f64;
        let labels = scratch.components.labels.clone();
        let stats = scratch.components.stats.clone();
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            let x = stats.left as usize;
            let y = stats.top as usize;
            let w = stats.width as usize;
            let h = stats.height as usize;
            let area = stats.area as usize;
            let bbox_ratio = (w.saturating_mul(h) as f64) / frame_area;
            let touches_frame = x == 0 || y == 0 || x + w == args.width || y + h == args.height;
            if !touches_frame || area < 10000 || bbox_ratio < 0.018 {
                continue;
            }
            let label = label as u32;
            let mut h_count = 0usize;
            let mut v_count = 0usize;
            let mut abs_count = 0usize;
            let mut tb_count = 0usize;
            let mut cell_count = 0usize;
            let mut clipped_count = 0usize;
            for yy in y..y + h {
                let row = yy * args.width;
                for xx in x..x + w {
                    let idx = row + xx;
                    if labels[idx] != label {
                        continue;
                    }
                    h_count += usize::from(scratch.tmp_a[idx] != 0);
                    v_count += usize::from(scratch.tmp_b[idx] != 0);
                    abs_count += usize::from(evidence.abs6[idx] != 0);
                    tb_count += usize::from(evidence.tb9[idx] != 0);
                    cell_count += usize::from(evidence.cell[idx] != 0);
                    clipped_count += usize::from(scratch.tmp_c[idx] != 0);
                }
            }
            let area_f = area.max(1) as f64;
            let h_density = h_count as f64 / area_f;
            let v_density = v_count as f64 / area_f;
            if h_density.min(v_density) > 0.080 {
                continue;
            }
            let abs_density = abs_count as f64 / area_f;
            let tb_density = tb_count as f64 / area_f;
            let cell_density = cell_count as f64 / area_f;
            if tb_density >= 0.75 && cell_density >= 0.40 {
                continue;
            }
            if abs_density < 0.18 || tb_density < 0.20 {
                continue;
            }
            if clipped_count < 256 {
                continue;
            }
            for yy in y..y + h {
                let row = yy * args.width;
                for xx in x..x + w {
                    let idx = row + xx;
                    if labels[idx] == label {
                        dst[idx] = if scratch.tmp_c[idx] != 0 { 255 } else { 0 };
                    }
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_current_source_gated_cleaned(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        wolf_box: &[u8],
        cell_b16_d12: &[u8],
        support_g8: &[u8],
        sau20_tail_rescue: &[u8],
        sau6_box: &[u8],
        source: &mut Vec<u8>,
        noisemid: &mut Vec<u8>,
        gated: &mut Vec<u8>,
        cleaned: &mut Vec<u8>,
    ) -> EidosResult<()> {
        Self::build_current_source_gated_cleaned_with_options(
            args,
            scratch,
            wolf_box,
            cell_b16_d12,
            support_g8,
            sau20_tail_rescue,
            sau6_box,
            0.36,
            0.20,
            0.24,
            source,
            noisemid,
            gated,
            cleaned,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_current_source_gated_cleaned_with_options(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        wolf_box: &[u8],
        cell_b16_d12: &[u8],
        support_g8: &[u8],
        sau20_tail_rescue: &[u8],
        sau6_box: &[u8],
        cell_safe_area: f64,
        feature_b_cell_frac: f64,
        noisy_mid_cell_frac: f64,
        source: &mut Vec<u8>,
        noisemid: &mut Vec<u8>,
        gated: &mut Vec<u8>,
        cleaned: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        for (name, bytes) in [
            ("wolf_box", wolf_box),
            ("cell_b16_d12", cell_b16_d12),
            ("support_g8", support_g8),
            ("sau20_tail_rescue", sau20_tail_rescue),
            ("sau6_box", sau6_box),
        ] {
            if bytes.len() < pixels {
                return Err(EidosError::InvalidFrameDescriptor { reason: name });
            }
        }

        let cell_max_area_ratio = max_component_area_ratio(
            cell_b16_d12,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let cell_safe = cell_max_area_ratio < cell_safe_area;
        let cell_active_frac =
            cell_active_fraction_from_expanded(args.width, args.height, 16, 8, cell_b16_d12);

        signedoff_components::connected_components_8(
            wolf_box,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let wolf_components = scratch.components.stats.len().saturating_sub(1);
        let wolf_area = count_nonzero(&wolf_box[..pixels]);
        let wolf_frac = wolf_area as f64 / pixels.max(1) as f64;
        let wolf_max_area = scratch
            .components
            .stats
            .iter()
            .skip(1)
            .map(|stats| stats.area)
            .max()
            .unwrap_or(0);
        let wolf_row_runs = signedoff_components::row_run_count(wolf_box, args.width, args.height)?;
        let feature_a = wolf_frac < 0.010
            || (wolf_components > 0 && wolf_components <= 10 && wolf_max_area < 50000)
            || (wolf_row_runs > 2000 && wolf_max_area < 30000);
        let feature_b =
            feature_a || (wolf_components <= 12 && cell_active_frac < feature_b_cell_frac);
        let noisy_mid_component = (0.14..=0.27).contains(&wolf_frac)
            && wolf_max_area >= 50000
            && cell_active_frac < noisy_mid_cell_frac
            && wolf_row_runs < 2000;

        resize_zero(source, pixels);
        resize_zero(noisemid, pixels);
        resize_zero(gated, pixels);
        resize_zero(cleaned, pixels);
        for i in 0..pixels {
            let base = if feature_b {
                wolf_box[i] | if cell_safe { cell_b16_d12[i] } else { 0 }
            } else {
                wolf_box[i]
            };
            source[i] = base | sau20_tail_rescue[i];
            noisemid[i] = if noisy_mid_component {
                sau6_box[i]
            } else {
                source[i]
            };
        }
        gated_shrink_large_components_broad(
            noisemid,
            support_g8,
            args.width,
            args.height,
            &mut scratch.components,
            gated,
        )?;
        cleaned.copy_from_slice(gated);
        signedoff_components::remove_small_components(
            cleaned,
            args.width,
            args.height,
            256,
            &mut scratch.components,
        )?;
        Ok(())
    }

    pub fn prune_small_low_evidence_components(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        base: &[u8],
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        if base.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off small-low-evidence base is smaller than dimensions",
            });
        }
        dst.clear();
        dst.extend_from_slice(&base[..pixels]);
        signedoff_components::connected_components_8(
            base,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let labels = scratch.components.labels.clone();
        let stats = scratch.components.stats.clone();
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            if stats.area >= 1600 {
                continue;
            }
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let x1 = x0 + stats.width as usize;
            let y1 = y0 + stats.height as usize;
            let label = label as u32;
            let mut dark = 0usize;
            let mut abs = 0usize;
            let mut tb = 0usize;
            let mut cell = 0usize;
            for y in y0..y1 {
                let row = y * args.width;
                for x in x0..x1 {
                    let idx = row + x;
                    if labels[idx] != label {
                        continue;
                    }
                    dark += usize::from(evidence.dark[idx] != 0);
                    abs += usize::from(evidence.abs6[idx] != 0);
                    tb += usize::from(evidence.tb9[idx] != 0);
                    cell += usize::from(evidence.cell[idx] != 0);
                }
            }
            let area = stats.area.max(1) as f64;
            if dark as f64 / area < 0.36
                && abs as f64 / area < 0.45
                && tb as f64 / area < 0.30
                && cell as f64 / area < 0.50
            {
                for y in y0..y1 {
                    let row = y * args.width;
                    for x in x0..x1 {
                        let idx = row + x;
                        if labels[idx] == label {
                            dst[idx] = 0;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn selected_core_cleanup(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        base: &[u8],
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        if base.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off selected-core base is smaller than dimensions",
            });
        }
        dst.clear();
        dst.extend_from_slice(&base[..pixels]);
        signedoff_components::connected_components_8(
            base,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let labels = scratch.components.labels.clone();
        let stats = scratch.components.stats.clone();
        let frame_area = pixels.max(1) as f64;
        resize_zero(&mut scratch.tmp_a, pixels);
        resize_zero(&mut scratch.tmp_b, pixels);
        scratch.f32_tmp_a.clear();
        scratch.f32_tmp_a.resize(pixels, 0.0);
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let w = stats.width as usize;
            let h = stats.height as usize;
            let touches = x0 == 0 || y0 == 0 || x0 + w == args.width || y0 + h == args.height;
            if !touches || stats.area < 50000 || (w.saturating_mul(h) as f64) / frame_area < 0.18 {
                continue;
            }
            let label = label as u32;
            let x1 = x0 + w;
            let y1 = y0 + h;
            let core_count = distance_transform_l2_mask3_core_crop(
                &labels,
                args.width,
                args.height,
                label,
                x0,
                y0,
                x1,
                y1,
                3.5,
                &mut scratch.f32_tmp_a,
                &mut scratch.tmp_a,
            );
            if core_count < 256 {
                continue;
            }
            dilate_crop(
                args.width,
                args.height,
                &scratch.tmp_a,
                1,
                x0,
                y0,
                x1,
                y1,
                &mut scratch.tmp_b,
            );
            let mut kept = 0usize;
            for y in y0..y1 {
                let row = y * args.width;
                for x in x0..x1 {
                    let idx = row + x;
                    if labels[idx] == label && scratch.tmp_b[idx] != 0 {
                        kept += 1;
                    }
                }
            }
            if kept < 256 {
                continue;
            }
            for y in y0..y1 {
                let row = y * args.width;
                for x in x0..x1 {
                    let idx = row + x;
                    if labels[idx] == label {
                        dst[idx] = if scratch.tmp_b[idx] != 0 { 255 } else { 0 };
                    }
                }
            }
        }
        Ok(())
    }

    pub fn build_core_from_current_final(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        current_final: &[u8],
        small: &mut Vec<u8>,
        core: &mut Vec<u8>,
    ) -> EidosResult<()> {
        Self::prune_small_low_evidence_components(args, scratch, evidence, current_final, small)?;
        signedoff_components::remove_small_components(
            small,
            args.width,
            args.height,
            256,
            &mut scratch.components,
        )?;
        Self::selected_core_cleanup(args, scratch, small, core)?;
        signedoff_components::remove_small_components(
            core,
            args.width,
            args.height,
            256,
            &mut scratch.components,
        )?;
        Ok(())
    }

    #[allow(clippy::too_many_lines)]
    pub fn build_current_final_pipeline_with_options(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        cell_safe_area: f64,
        feature_b_cell_frac: f64,
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        let mut sau20_box = Vec::new();
        let mut sau6_box = Vec::new();
        let mut cell_b16_d12 = Vec::new();
        let mut raw_evidence = Vec::new();
        let mut support_g8 = Vec::new();
        let mut wolf20_grow = Vec::new();
        let mut sau20_tail_rescue = Vec::new();
        let mut wolf_box_seed_guarded = Vec::new();
        let mut wolf_box_shadowclip = Vec::new();
        let mut source = Vec::new();
        let mut noisemid = Vec::new();
        let mut gated = Vec::new();
        let mut cleaned = Vec::new();
        let mut sparse = Vec::new();
        let mut strip = Vec::new();
        let mut strip_edge = Vec::new();
        let mut large_split = Vec::new();
        let mut small_nonedge = Vec::new();
        let mut m8_split = Vec::new();
        let mut m8_clean = Vec::new();
        let mut anchored = Vec::new();
        let mut touch_split_b10 = Vec::new();
        let mut two_stage_border_split = Vec::new();
        let mut support_touch_split = Vec::new();
        let mut delta_hybrid = Vec::new();
        let mut delta_hybrid_elongated = Vec::new();
        let mut edge_repair_source = Vec::new();
        let mut edge_repaired = Vec::new();
        let mut dark_grad_refined = Vec::new();
        let mut mild_source = Vec::new();
        let mut dark_grad_mild = Vec::new();
        let mut mild_support = Vec::new();
        let mut final_touch_split = Vec::new();
        let mut low_dark_grad_fill = Vec::new();
        let mut edge_fill = Vec::new();
        let mut strip_fill = Vec::new();

        Self::build_initial_current_boxes(args, scratch, evidence, &mut sau20_box, &mut sau6_box)?;
        Self::build_current_initial_masks(
            args,
            scratch,
            evidence,
            &mut cell_b16_d12,
            &mut raw_evidence,
            &mut support_g8,
        )?;
        Self::build_current_wolf20_grow(args, scratch, &mut wolf20_grow)?;
        Self::build_current_sau20_tail_rescue(
            args,
            &sau20_box,
            &wolf20_grow,
            &mut sau20_tail_rescue,
        )?;
        Self::build_current_wolf_box_seed_guarded(
            args,
            scratch,
            evidence,
            &mut wolf_box_seed_guarded,
        )?;
        Self::build_current_wolf_box_shadowclip(
            args,
            scratch,
            evidence,
            &wolf_box_seed_guarded,
            &raw_evidence,
            &mut wolf_box_shadowclip,
        )?;
        Self::build_current_source_gated_cleaned_with_options(
            args,
            scratch,
            &wolf_box_shadowclip,
            &cell_b16_d12,
            &support_g8,
            &sau20_tail_rescue,
            &sau6_box,
            cell_safe_area,
            feature_b_cell_frac,
            0.24,
            &mut source,
            &mut noisemid,
            &mut gated,
            &mut cleaned,
        )?;
        Self::build_current_sparse_and_strip(
            args,
            scratch,
            evidence,
            &cleaned,
            &mut sparse,
            &mut strip,
            &mut strip_edge,
        )?;
        Self::build_current_large_split(args, scratch, &strip_edge, &support_g8, &mut large_split)?;
        Self::build_current_small_nonedge(
            args,
            scratch,
            &large_split,
            &support_g8,
            &mut small_nonedge,
        )?;
        Self::build_current_m8_split_clean(
            args,
            scratch,
            evidence,
            &small_nonedge,
            &mut m8_split,
            &mut m8_clean,
        )?;
        Self::build_current_anchored(args, scratch, evidence, &m8_clean, &mut anchored)?;
        Self::build_current_touch_splits(
            args,
            scratch,
            &anchored,
            &support_g8,
            &mut touch_split_b10,
            &mut two_stage_border_split,
            &mut support_touch_split,
        )?;
        Self::build_current_delta_hybrid(
            args,
            scratch,
            evidence,
            &two_stage_border_split,
            &support_touch_split,
            &mut delta_hybrid,
            &mut delta_hybrid_elongated,
        )?;
        Self::build_current_edge_repaired(
            args,
            scratch,
            evidence,
            &delta_hybrid_elongated,
            &mut edge_repair_source,
            &mut edge_repaired,
        )?;
        Self::build_current_refined_and_mild(
            args,
            scratch,
            evidence,
            &edge_repaired,
            &edge_repair_source,
            &mut dark_grad_refined,
            &mut mild_source,
            &mut dark_grad_mild,
        )?;
        Self::build_current_final(
            args,
            scratch,
            evidence,
            &dark_grad_mild,
            &mut mild_support,
            &mut final_touch_split,
            &mut low_dark_grad_fill,
            &mut edge_fill,
            &mut strip_fill,
            dst,
        )
    }

    pub fn build_current_core_with_options(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        cell_safe_area: f64,
        feature_b_cell_frac: f64,
        small: &mut Vec<u8>,
        core: &mut Vec<u8>,
    ) -> EidosResult<()> {
        let mut current_final = Vec::new();
        Self::build_current_final_pipeline_with_options(
            args,
            scratch,
            evidence,
            cell_safe_area,
            feature_b_cell_frac,
            &mut current_final,
        )?;
        Self::build_core_from_current_final(args, scratch, evidence, &current_final, small, core)
    }

    pub fn build_current_sparse_and_strip(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        cleaned: &[u8],
        sparse: &mut Vec<u8>,
        strip: &mut Vec<u8>,
        strip_edge: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        if cleaned.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off sparse source is smaller than dimensions",
            });
        }
        resize_zero(&mut scratch.tmp_a, pixels);
        dilate_bool(
            args.width,
            args.height,
            &evidence.dark,
            8,
            &mut scratch.tmp_a,
        );
        sparse.clear();
        sparse.extend_from_slice(&cleaned[..pixels]);
        signedoff_components::connected_components_8(
            cleaned,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let labels = scratch.components.labels.clone();
        let stats = scratch.components.stats.clone();
        let frame_area = pixels.max(1) as f64;
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            let bbox_ratio = stats.width.saturating_mul(stats.height) as f64 / frame_area;
            if stats.area < 2048 || bbox_ratio < 0.005 {
                continue;
            }
            let label = label as u32;
            let mut dark_pixels = 0usize;
            let mut dark_row_runs = 0usize;
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let x1 = x0 + stats.width as usize;
            let y1 = y0 + stats.height as usize;
            for y in y0..y1 {
                let row = y * args.width;
                let mut was_dark = false;
                for x in x0..x1 {
                    let idx = row + x;
                    let is_dark = labels[idx] == label && evidence.dark[idx] != 0;
                    dark_pixels += usize::from(is_dark);
                    if is_dark && !was_dark {
                        dark_row_runs += 1;
                    }
                    was_dark = is_dark;
                }
            }
            let dark_density = dark_pixels as f64 / (stats.area.max(1) as f64);
            let dark_row_runs_per_kpx = if dark_pixels == 0 {
                f64::INFINITY
            } else {
                dark_row_runs as f64 / dark_pixels as f64 * 1000.0
            };
            if dark_density > 0.15 || dark_row_runs_per_kpx < 140.0 {
                continue;
            }
            for y in y0..y1 {
                let row = y * args.width;
                for x in x0..x1 {
                    let idx = row + x;
                    if labels[idx] == label {
                        sparse[idx] = if scratch.tmp_a[idx] != 0 { 255 } else { 0 };
                    }
                }
            }
        }

        strip.clear();
        strip.extend_from_slice(sparse);
        signedoff_components::connected_components_8(
            sparse,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let labels = scratch.components.labels.clone();
        let stats = scratch.components.stats.clone();
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            let bbox_ratio = stats.width.saturating_mul(stats.height) as f64 / frame_area;
            let aspect = (stats.width as f64 / stats.height.max(1) as f64)
                .max(stats.height as f64 / stats.width.max(1) as f64);
            if stats.area < 2048 || bbox_ratio < 0.050 || aspect < 3.0 {
                continue;
            }
            let label = label as u32;
            let mut dark_pixels = 0usize;
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let x1 = x0 + stats.width as usize;
            let y1 = y0 + stats.height as usize;
            for y in y0..y1 {
                let row = y * args.width;
                for x in x0..x1 {
                    let idx = row + x;
                    if labels[idx] == label && evidence.dark[idx] != 0 {
                        dark_pixels += 1;
                    }
                }
            }
            let dark_density = dark_pixels as f64 / stats.area.max(1) as f64;
            if dark_density <= 0.35 {
                for y in y0..y1 {
                    let row = y * args.width;
                    for x in x0..x1 {
                        let idx = row + x;
                        if labels[idx] == label {
                            strip[idx] = 0;
                        }
                    }
                }
            }
        }
        strip_edge.clear();
        strip_edge.extend_from_slice(strip);
        signedoff_components::connected_components_8(
            strip,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        if scratch.components.stats.len().saturating_sub(1) < 46 {
            return Ok(());
        }
        resize_zero(&mut scratch.tmp_a, pixels);
        dilate_bool(
            args.width,
            args.height,
            &evidence.edge12,
            2,
            &mut scratch.tmp_a,
        );
        for i in 0..pixels {
            scratch.tmp_a[i] |= evidence.dark[i];
        }
        let labels = scratch.components.labels.clone();
        let stats = scratch.components.stats.clone();
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            let bbox_ratio = stats.width.saturating_mul(stats.height) as f64 / frame_area;
            if stats.area < 10000 || bbox_ratio < 0.012 {
                continue;
            }
            let label = label as u32;
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let x1 = x0 + stats.width as usize;
            let y1 = y0 + stats.height as usize;
            let mut dark_pixels = 0usize;
            let mut edge_pixels = 0usize;
            let mut interior_pixels = 0usize;
            let mut weak_interior_pixels = 0usize;
            for y in y0..y1 {
                let row = y * args.width;
                for x in x0..x1 {
                    let idx = row + x;
                    if labels[idx] != label {
                        continue;
                    }
                    dark_pixels += usize::from(evidence.dark[idx] != 0);
                    edge_pixels += usize::from(evidence.edge12[idx] != 0);
                    if component_pixel_has_full_window(
                        &labels,
                        args.width,
                        args.height,
                        x,
                        y,
                        label,
                        2,
                    ) {
                        interior_pixels += 1;
                        weak_interior_pixels += usize::from(scratch.tmp_a[idx] == 0);
                    }
                }
            }
            let area = stats.area.max(1) as f64;
            let edge_density = edge_pixels as f64 / area;
            let dark_density = dark_pixels as f64 / area;
            let edge_to_dark = edge_pixels as f64 / dark_pixels.max(1) as f64;
            let weak_interior = weak_interior_pixels as f64 / interior_pixels.max(1) as f64;
            if edge_density <= 0.08
                && dark_density <= 0.28
                && weak_interior >= 0.12
                && edge_to_dark <= 0.40
            {
                for y in y0..y1 {
                    let row = y * args.width;
                    for x in x0..x1 {
                        let idx = row + x;
                        if labels[idx] == label {
                            strip_edge[idx] = 0;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn build_current_large_split(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        strip_edge: &[u8],
        support_g8: &[u8],
        large_split: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        projection_grid_split_evidence_gated(
            strip_edge,
            support_g8,
            args.width,
            args.height,
            4096,
            96,
            0.150,
            3,
            0.35,
            0.30,
            2,
            0.12,
            false,
            &mut scratch.components,
            large_split,
        )
    }

    pub fn build_current_small_nonedge(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        large_split: &[u8],
        support_g8: &[u8],
        small_nonedge: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        projection_grid_split_evidence_windowed(
            large_split,
            support_g8,
            args.width,
            args.height,
            2048,
            64,
            0.025,
            0.080,
            0.75,
            1.0,
            0.85,
            false,
            3,
            0.30,
            0.30,
            1,
            0.12,
            &mut scratch.components,
            small_nonedge,
        )
    }

    pub fn build_current_m8_split_clean(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        small_nonedge: &[u8],
        m8_split: &mut Vec<u8>,
        m8_clean: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        seed_partition_windowed_components(
            small_nonedge,
            &evidence.dark,
            args.width,
            args.height,
            2048,
            0.085,
            0.110,
            0.80,
            0.90,
            0.20,
            false,
            3,
            1,
            &mut scratch.components,
            m8_split,
        )?;
        m8_clean.clear();
        m8_clean.extend_from_slice(m8_split);
        signedoff_components::remove_small_components(
            m8_clean,
            args.width,
            args.height,
            256,
            &mut scratch.components,
        )?;
        resize_zero(&mut scratch.tmp_a, args.width.saturating_mul(args.height));
        resize_zero(&mut scratch.tmp_b, args.width.saturating_mul(args.height));
        open_bool(
            args.width,
            args.height,
            m8_clean,
            2,
            &mut scratch.tmp_a,
            &mut scratch.tmp_b,
        );
        m8_clean.copy_from_slice(&scratch.tmp_b[..args.width.saturating_mul(args.height)]);
        signedoff_components::remove_small_components(
            m8_clean,
            args.width,
            args.height,
            256,
            &mut scratch.components,
        )?;
        Ok(())
    }

    pub fn build_current_anchored(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        m8_clean: &[u8],
        anchored: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        if m8_clean.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off anchored base is smaller than dimensions",
            });
        }
        resize_zero(&mut scratch.tmp_a, pixels);
        for i in 0..pixels {
            scratch.tmp_a[i] = evidence.cell[i] & evidence.tb9[i];
        }
        anchored.clear();
        anchored.extend_from_slice(&m8_clean[..pixels]);
        signedoff_components::connected_components_8(
            &scratch.tmp_a,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let labels = scratch.components.labels.clone();
        let stats = scratch.components.stats.clone();
        let frame_area = pixels.max(1) as f64;
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let w = stats.width as usize;
            let h = stats.height as usize;
            let bbox_area = w.saturating_mul(h).max(1);
            if stats.area < 2048 || bbox_area as f64 / frame_area > 0.015 {
                continue;
            }
            let fill = stats.area as f64 / bbox_area as f64;
            let aspect = w as f64 / h.max(1) as f64;
            if !(0.35..=0.90).contains(&fill) || !(0.60..=1.80).contains(&aspect) {
                continue;
            }
            let run_density =
                row_run_count_mask_crop(&evidence.dark, args.width, x0, y0, w, h) as f64 * 1000.0
                    / bbox_area as f64;
            if run_density > 30.0 {
                continue;
            }
            let label = label as u32;
            let mut overlap = 0usize;
            for y in y0..y0 + h {
                let row = y * args.width;
                for x in x0..x0 + w {
                    let idx = row + x;
                    if labels[idx] == label && m8_clean[idx] != 0 {
                        overlap += 1;
                    }
                }
            }
            if overlap < 32 || overlap as f64 / stats.area.max(1) as f64 > 0.60 {
                continue;
            }
            for y in y0..y0 + h {
                let row = y * args.width;
                for x in x0..x0 + w {
                    let idx = row + x;
                    if labels[idx] == label {
                        anchored[idx] = 255;
                    }
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_current_touch_splits(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        anchored: &[u8],
        support_g8: &[u8],
        touch_split_b10: &mut Vec<u8>,
        two_stage_border_split: &mut Vec<u8>,
        support_touch_split: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        projection_grid_split_plain(
            anchored,
            args.width,
            args.height,
            4096,
            96,
            0.015,
            10,
            0.28,
            3,
            0.12,
            true,
            &mut scratch.components,
            touch_split_b10,
        )?;
        projection_grid_split_plain(
            touch_split_b10,
            args.width,
            args.height,
            4096,
            96,
            0.015,
            10,
            0.35,
            2,
            0.02,
            true,
            &mut scratch.components,
            two_stage_border_split,
        )?;
        projection_grid_split_evidence_gated(
            touch_split_b10,
            support_g8,
            args.width,
            args.height,
            4096,
            96,
            0.015,
            10,
            0.35,
            0.55,
            2,
            0.02,
            true,
            &mut scratch.components,
            support_touch_split,
        )
    }

    pub fn build_current_delta_hybrid(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        two_stage_border_split: &[u8],
        support_touch_split: &[u8],
        delta_hybrid: &mut Vec<u8>,
        delta_hybrid_elongated: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        add_delta_components_by_shape(
            two_stage_border_split,
            support_touch_split,
            &evidence.grad10,
            &evidence.abs6,
            args.width,
            args.height,
            300,
            1800,
            0.70,
            0.98,
            5.0,
            0.94,
            0.40,
            false,
            &mut scratch.components,
            delta_hybrid,
        )?;
        add_elongated_repair_components(
            delta_hybrid,
            &evidence.dark,
            &evidence.dark,
            &evidence.abs6,
            &evidence.grad10,
            args.width,
            args.height,
            512,
            6000,
            0.0085,
            0.65,
            2.5,
            0.45,
            0.0,
            0.75,
            16,
            24,
            &mut scratch.components,
            &mut scratch.tmp_a,
            delta_hybrid_elongated,
        )
    }

    pub fn build_current_edge_repaired(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        delta_hybrid_elongated: &[u8],
        edge_repair_source: &mut Vec<u8>,
        edge_repaired: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        resize_zero(edge_repair_source, pixels);
        for i in 0..pixels {
            edge_repair_source[i] = evidence.dark[i] & evidence.grad10[i];
        }
        add_touching_elongated_components(
            delta_hybrid_elongated,
            edge_repair_source,
            &evidence.dark,
            &evidence.abs6,
            &evidence.grad10,
            args.width,
            args.height,
            512,
            7000,
            0.0002,
            0.0120,
            0.65,
            2.0,
            8.5,
            0.20,
            0.35,
            0.75,
            &mut scratch.components,
            edge_repaired,
        )
    }

    pub fn build_current_refined_and_mild(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        edge_repaired: &[u8],
        edge_repair_source: &[u8],
        dark_grad_refined: &mut Vec<u8>,
        mild_source: &mut Vec<u8>,
        dark_grad_mild: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        add_refined_dark_gradient_repair(
            edge_repaired,
            edge_repair_source,
            evidence,
            args.width,
            args.height,
            &mut scratch.components,
            dark_grad_refined,
        )?;
        let pixels = args.width.saturating_mul(args.height);
        resize_zero(mild_source, pixels);
        for i in 0..pixels {
            mild_source[i] = evidence.grad10[i]
                & evidence.abs6[i]
                & (evidence.tb9[i] | evidence.cell[i] | evidence.dark[i]);
        }
        add_mild_local_contrast_repair(
            dark_grad_refined,
            mild_source,
            &evidence.abs6,
            &evidence.grad10,
            &evidence.tb9,
            &evidence.cell,
            args.width,
            args.height,
            &mut scratch.components,
            dark_grad_mild,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_current_final(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        dark_grad_mild: &[u8],
        mild_support: &mut Vec<u8>,
        final_touch_split: &mut Vec<u8>,
        low_dark_grad_fill: &mut Vec<u8>,
        edge_fill: &mut Vec<u8>,
        strip_fill: &mut Vec<u8>,
        current_final: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        resize_zero(mild_support, pixels);
        for i in 0..pixels {
            mild_support[i] = evidence.dark[i]
                | evidence.cell[i]
                | (evidence.grad10[i] & (evidence.abs6[i] | evidence.tb9[i]));
        }
        projection_grid_split_evidence_gated(
            dark_grad_mild,
            mild_support,
            args.width,
            args.height,
            12000,
            96,
            0.020,
            6,
            0.28,
            0.35,
            1,
            0.03,
            true,
            &mut scratch.components,
            final_touch_split,
        )?;
        fill_low_dark_high_gradient_taglike_components(
            final_touch_split,
            evidence,
            args.width,
            args.height,
            &mut scratch.components,
            low_dark_grad_fill,
        )?;
        fill_frame_touching_elongated_tag_strips(
            low_dark_grad_fill,
            evidence,
            args.width,
            args.height,
            &mut scratch.components,
            edge_fill,
        )?;
        fill_internal_elongated_tag_strips(
            edge_fill,
            evidence,
            args.width,
            args.height,
            &mut scratch.components,
            strip_fill,
        )?;
        resize_zero(&mut scratch.tmp_a, pixels);
        resize_zero(&mut scratch.tmp_b, pixels);
        open_bool(
            args.width,
            args.height,
            strip_fill,
            1,
            &mut scratch.tmp_a,
            &mut scratch.tmp_b,
        );
        current_final.clear();
        current_final.extend_from_slice(&scratch.tmp_b[..pixels]);
        signedoff_components::remove_small_components(
            current_final,
            args.width,
            args.height,
            256,
            &mut scratch.components,
        )?;
        Ok(())
    }

    pub fn build_support_dark_grad_abs(
        evidence: &SignedOffDimEvidence,
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        let pixels = evidence.dark.len();
        if evidence.grad8.len() != pixels || evidence.abs5.len() != pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off dim mask evidence plane sizes differ",
            });
        }
        resize_zero(dst, pixels);
        for (i, out) in dst.iter_mut().enumerate() {
            *out = evidence.dark[i] & evidence.grad8[i] & evidence.abs5[i];
        }
        Ok(())
    }

    pub fn build_marker_core(
        evidence: &SignedOffDimEvidence,
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        let pixels = evidence.dark.len();
        if evidence.cell.len() != pixels
            || evidence.grad8.len() != pixels
            || evidence.grad10.len() != pixels
            || evidence.abs5.len() != pixels
            || evidence.tb7.len() != pixels
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off dim mask evidence plane sizes differ",
            });
        }
        resize_zero(dst, pixels);
        for (i, out) in dst.iter_mut().enumerate() {
            *out = (evidence.dark[i] & evidence.grad8[i] & evidence.abs5[i])
                | (evidence.cell[i] & evidence.grad10[i] & evidence.tb7[i])
                | (evidence.dark[i] & evidence.cell[i]);
        }
        Ok(())
    }

    pub fn selective_tight_component_replacement(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        mask: &[u8],
        tight_mask: &[u8],
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        if mask.len() < pixels || tight_mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off tight replacement source is smaller than dimensions",
            });
        }
        dst.clear();
        dst.extend_from_slice(&mask[..pixels]);
        resize_zero(&mut scratch.tmp_a, pixels);
        dilate_bool(args.width, args.height, tight_mask, 4, &mut scratch.tmp_a);
        signedoff_components::connected_components_8(
            mask,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let labels = scratch.components.labels.clone();
        let stats = scratch.components.stats.clone();
        let frame_area = pixels.max(1) as f64;
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            let bbox_ratio = stats.width.saturating_mul(stats.height) as f64 / frame_area;
            if stats.area < 50000 || bbox_ratio < 0.05 {
                continue;
            }
            let label = label as u32;
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let x1 = x0 + stats.width as usize;
            let y1 = y0 + stats.height as usize;
            let mut kept = 0usize;
            for y in y0..y1 {
                let row = y * args.width;
                for x in x0..x1 {
                    let idx = row + x;
                    if labels[idx] == label && scratch.tmp_a[idx] != 0 {
                        kept += 1;
                    }
                }
            }
            if kept as f64 / (stats.area.max(1) as f64) < 0.35 {
                continue;
            }
            for y in y0..y1 {
                let row = y * args.width;
                for x in x0..x1 {
                    let idx = row + x;
                    if labels[idx] == label {
                        dst[idx] = if scratch.tmp_a[idx] != 0 { 255 } else { 0 };
                    }
                }
            }
        }
        signedoff_components::remove_small_components(
            dst,
            args.width,
            args.height,
            256,
            &mut scratch.components,
        )?;
        Ok(())
    }

    pub fn elongated_repair_soft_body(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        base: &[u8],
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        if base.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off elongated repair base is smaller than dimensions",
            });
        }
        resize_zero(&mut scratch.tmp_a, pixels);
        resize_zero(&mut scratch.tmp_b, pixels);
        resize_zero(&mut scratch.tmp_c, pixels);
        for i in 0..pixels {
            scratch.tmp_a[i] = (evidence.dark[i] & (evidence.grad8[i] | evidence.abs5[i]))
                | (evidence.grad8[i] & evidence.abs5[i] & (evidence.tb7[i] | evidence.cell[i]));
        }
        close_bool(
            args.width,
            args.height,
            &scratch.tmp_a,
            1,
            &mut scratch.tmp_b,
            &mut scratch.tmp_c,
        );
        scratch.tmp_a.copy_from_slice(&scratch.tmp_c[..pixels]);
        signedoff_components::remove_small_components(
            &mut scratch.tmp_a,
            args.width,
            args.height,
            64,
            &mut scratch.components,
        )?;
        add_elongated_repair_components(
            base,
            &scratch.tmp_a,
            &evidence.dark,
            &evidence.abs5,
            &evidence.grad8,
            args.width,
            args.height,
            512,
            6000,
            0.006,
            0.70,
            2.5,
            0.45,
            0.0,
            0.75,
            16,
            24,
            &mut scratch.components,
            &mut scratch.tmp_b,
            dst,
        )?;
        signedoff_components::remove_small_components(
            dst,
            args.width,
            args.height,
            256,
            &mut scratch.components,
        )?;
        Ok(())
    }

    pub fn prune_low_marker_support_components(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        mask: &[u8],
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        if mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off low-marker prune source is smaller than dimensions",
            });
        }
        let mut marker = Vec::new();
        Self::build_marker_core(evidence, &mut marker)?;
        dst.clear();
        dst.extend_from_slice(&mask[..pixels]);
        signedoff_components::connected_components_8(
            mask,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let labels = scratch.components.labels.clone();
        let stats = scratch.components.stats.clone();
        let frame_area = pixels.max(1) as f64;
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            let bbox_ratio = stats.width.saturating_mul(stats.height) as f64 / frame_area;
            if stats.area < 1024 || bbox_ratio > 0.060 {
                continue;
            }
            let label = label as u32;
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let x1 = x0 + stats.width as usize;
            let y1 = y0 + stats.height as usize;
            let marker_density = density_in_label(
                &marker, &labels, args.width, label, x0, y0, x1, y1, stats.area,
            );
            let dark_density = density_in_label(
                &evidence.dark,
                &labels,
                args.width,
                label,
                x0,
                y0,
                x1,
                y1,
                stats.area,
            );
            let cell_density = density_in_label(
                &evidence.cell,
                &labels,
                args.width,
                label,
                x0,
                y0,
                x1,
                y1,
                stats.area,
            );
            if marker_density <= 0.08 && dark_density <= 0.20 && cell_density <= 0.20 {
                for y in y0..y1 {
                    let row = y * args.width;
                    for x in x0..x1 {
                        let idx = row + x;
                        if labels[idx] == label {
                            dst[idx] = 0;
                        }
                    }
                }
            }
        }
        signedoff_components::remove_small_components(
            dst,
            args.width,
            args.height,
            256,
            &mut scratch.components,
        )?;
        Ok(())
    }

    pub fn large_anchor_box_replace(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        mask: &[u8],
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        if mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off large-anchor-box source is smaller than dimensions",
            });
        }
        let mut marker = Vec::new();
        Self::build_marker_core(evidence, &mut marker)?;
        dst.clear();
        dst.extend_from_slice(&mask[..pixels]);
        signedoff_components::connected_components_8(
            mask,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let comp_labels = scratch.components.labels.clone();
        let comp_stats = scratch.components.stats.clone();
        let frame_area = pixels.max(1) as f64;
        let mut seed = Vec::new();
        let mut seed_tmp = Vec::new();
        let mut replacement = Vec::new();
        resize_zero(&mut seed, pixels);
        resize_zero(&mut seed_tmp, pixels);
        resize_zero(&mut replacement, pixels);
        for (label, stats) in comp_stats.iter().copied().enumerate().skip(1) {
            let bbox_ratio = stats.width.saturating_mul(stats.height) as f64 / frame_area;
            if stats.area < 50000 || bbox_ratio < 0.15 {
                continue;
            }
            let label = label as u32;
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let x1 = x0 + stats.width as usize;
            let y1 = y0 + stats.height as usize;
            for y in y0..y1 {
                let row = y * args.width;
                seed[row + x0..row + x1].fill(0);
                seed_tmp[row + x0..row + x1].fill(0);
                replacement[row + x0..row + x1].fill(0);
                for x in x0..x1 {
                    let idx = row + x;
                    if comp_labels[idx] == label && marker[idx] != 0 {
                        seed[idx] = 255;
                    }
                }
            }
            close_bool(
                args.width,
                args.height,
                &seed,
                16,
                &mut seed_tmp,
                &mut replacement,
            );
            seed.copy_from_slice(&replacement[..pixels]);
            signedoff_components::connected_components_8(
                &seed,
                args.width,
                args.height,
                &mut scratch.components,
            )?;
            let seed_labels = scratch.components.labels.clone();
            let seed_stats = scratch.components.stats.clone();
            replacement.fill(0);
            for (seed_label, seed_stats) in seed_stats.iter().copied().enumerate().skip(1) {
                let sx = seed_stats.left as usize;
                let sy = seed_stats.top as usize;
                let sw = seed_stats.width as usize;
                let sh = seed_stats.height as usize;
                if sx < x0 || sy < y0 || sx + sw > x1 || sy + sh > y1 {
                    continue;
                }
                let seed_bbox_area = sw.saturating_mul(sh).max(1);
                if seed_stats.area < 64 {
                    continue;
                }
                let seed_fill = seed_stats.area as f64 / seed_bbox_area as f64;
                let seed_aspect = (sw as f64 / sh.max(1) as f64).max(sh as f64 / sw.max(1) as f64);
                if seed_fill < 0.10
                    || seed_aspect > 7.0
                    || seed_bbox_area as f64 / frame_area > 0.12
                {
                    continue;
                }
                let pad = 4usize.max((sw.max(sh) as f64 * 1.50).round() as usize);
                let bx0 = sx.saturating_sub(pad).max(x0);
                let by0 = sy.saturating_sub(pad).max(y0);
                let bx1 = sx.saturating_add(sw).saturating_add(pad).min(x1);
                let by1 = sy.saturating_add(sh).saturating_add(pad).min(y1);
                let _ = seed_label;
                let _ = &seed_labels;
                for yy in by0..by1 {
                    replacement[yy * args.width + bx0..yy * args.width + bx1].fill(255);
                }
            }
            let mut kept = 0usize;
            for y in y0..y1 {
                let row = y * args.width;
                for x in x0..x1 {
                    let idx = row + x;
                    kept += usize::from(comp_labels[idx] == label && replacement[idx] != 0);
                }
            }
            if kept >= 256 && (kept as f64) < stats.area as f64 * 0.98 {
                for y in y0..y1 {
                    let row = y * args.width;
                    for x in x0..x1 {
                        let idx = row + x;
                        if comp_labels[idx] == label {
                            dst[idx] = if replacement[idx] != 0 { 255 } else { 0 };
                        }
                    }
                }
            }
        }
        signedoff_components::remove_small_components(
            dst,
            args.width,
            args.height,
            256,
            &mut scratch.components,
        )?;
        Ok(())
    }

    pub fn anchorbox_seed_grow_replace_r14(
        args: SignedOffDimMaskArgs<'_>,
        scratch: &mut SignedOffDimMaskScratch,
        evidence: &SignedOffDimEvidence,
        mask: &[u8],
        dst: &mut Vec<u8>,
    ) -> EidosResult<()> {
        validate_luma(args)?;
        let pixels = args.width.saturating_mul(args.height);
        if mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "signed-off seed-grow source is smaller than dimensions",
            });
        }
        let mut marker = Vec::new();
        Self::build_marker_core(evidence, &mut marker)?;
        dst.clear();
        dst.extend_from_slice(&mask[..pixels]);
        signedoff_components::connected_components_8(
            mask,
            args.width,
            args.height,
            &mut scratch.components,
        )?;
        let comp_labels = scratch.components.labels.clone();
        let comp_stats = scratch.components.stats.clone();
        let frame_area = pixels.max(1) as f64;
        let mut seed = vec![0; pixels];
        let mut seed_tmp = vec![0; pixels];
        let mut seed_closed = vec![0; pixels];
        let mut grown = vec![0; pixels];
        let mut replacement = vec![0; pixels];
        for (label, stats) in comp_stats.iter().copied().enumerate().skip(1) {
            let bbox_ratio = stats.width.saturating_mul(stats.height) as f64 / frame_area;
            if stats.area < 50000 || bbox_ratio < 0.15 {
                continue;
            }
            let label = label as u32;
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let x1 = x0 + stats.width as usize;
            let y1 = y0 + stats.height as usize;
            for y in y0..y1 {
                let row = y * args.width;
                seed[row + x0..row + x1].fill(0);
                seed_tmp[row + x0..row + x1].fill(0);
                seed_closed[row + x0..row + x1].fill(0);
                replacement[row + x0..row + x1].fill(0);
                for x in x0..x1 {
                    let idx = row + x;
                    if comp_labels[idx] == label && marker[idx] != 0 {
                        seed[idx] = 255;
                    }
                }
            }
            close_bool(
                args.width,
                args.height,
                &seed,
                16,
                &mut seed_tmp,
                &mut seed_closed,
            );
            signedoff_components::connected_components_8(
                &seed_closed,
                args.width,
                args.height,
                &mut scratch.components,
            )?;
            let seed_labels = scratch.components.labels.clone();
            let seed_stats = scratch.components.stats.clone();
            for (seed_label, seed_stats) in seed_stats.iter().copied().enumerate().skip(1) {
                let sx = seed_stats.left as usize;
                let sy = seed_stats.top as usize;
                let sw = seed_stats.width as usize;
                let sh = seed_stats.height as usize;
                if sx < x0 || sy < y0 || sx + sw > x1 || sy + sh > y1 {
                    continue;
                }
                let seed_bbox_area = sw.saturating_mul(sh).max(1);
                if seed_stats.area < 64 {
                    continue;
                }
                let seed_fill = seed_stats.area as f64 / seed_bbox_area as f64;
                let seed_aspect = (sw as f64 / sh.max(1) as f64).max(sh as f64 / sw.max(1) as f64);
                if seed_fill < 0.10
                    || seed_aspect > 7.0
                    || seed_bbox_area as f64 / frame_area > 0.12
                {
                    continue;
                }
                for y in sy..sy + sh {
                    let row = y * args.width;
                    grown[row + sx..row + sx + sw].fill(0);
                    for x in sx..sx + sw {
                        let idx = row + x;
                        if seed_labels[idx] == seed_label as u32 {
                            grown[idx] = 255;
                        }
                    }
                }
                dilate_crop(
                    args.width,
                    args.height,
                    &grown,
                    14,
                    sx,
                    sy,
                    sx + sw,
                    sy + sh,
                    &mut seed_tmp,
                );
                for y in sy..sy + sh {
                    let row = y * args.width;
                    for x in sx..sx + sw {
                        let idx = row + x;
                        replacement[idx] |= seed_tmp[idx];
                        grown[idx] = 0;
                        seed_tmp[idx] = 0;
                    }
                }
            }
            let mut kept = 0usize;
            for y in y0..y1 {
                let row = y * args.width;
                for x in x0..x1 {
                    let idx = row + x;
                    if comp_labels[idx] == label && replacement[idx] != 0 {
                        kept += 1;
                    } else {
                        replacement[idx] = 0;
                    }
                }
            }
            if kept >= 256 && (kept as f64) < stats.area as f64 * 0.98 {
                for y in y0..y1 {
                    let row = y * args.width;
                    for x in x0..x1 {
                        let idx = row + x;
                        if comp_labels[idx] == label {
                            dst[idx] = replacement[idx];
                        }
                    }
                }
            }
        }
        signedoff_components::remove_small_components(
            dst,
            args.width,
            args.height,
            256,
            &mut scratch.components,
        )?;
        Ok(())
    }
}

fn validate_luma(args: SignedOffDimMaskArgs<'_>) -> EidosResult<()> {
    let pixels = args
        .width
        .checked_mul(args.height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "signed-off dim mask dimensions overflow",
        })?;
    if args.luma.len() < pixels {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "signed-off dim mask luma source is smaller than dimensions",
        });
    }
    Ok(())
}

fn resize_zero(dst: &mut Vec<u8>, len: usize) {
    dst.clear();
    dst.resize(len, 0);
}

fn active(value: bool) -> u8 {
    if value { 255 } else { 0 }
}

fn count_nonzero(bytes: &[u8]) -> usize {
    bytes.iter().filter(|value| **value != 0).count()
}

fn density_in_label(
    evidence: &[u8],
    labels: &[u32],
    width: usize,
    label: u32,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    area: u32,
) -> f64 {
    let mut count = 0usize;
    for y in y0..y1 {
        let row = y * width;
        for x in x0..x1 {
            let idx = row + x;
            count += usize::from(labels[idx] == label && evidence[idx] != 0);
        }
    }
    count as f64 / area.max(1) as f64
}

fn max_component_area_ratio(
    mask: &[u8],
    width: usize,
    height: usize,
    scratch: &mut SignedOffComponentsScratch,
) -> EidosResult<f64> {
    let pixels = width.saturating_mul(height);
    signedoff_components::connected_components_8(mask, width, height, scratch)?;
    let max_area = scratch
        .stats
        .iter()
        .skip(1)
        .map(|stats| stats.area)
        .max()
        .unwrap_or(0);
    Ok(max_area as f64 / pixels.max(1) as f64)
}

fn cell_active_fraction_from_expanded(
    width: usize,
    height: usize,
    cell_w: usize,
    cell_h: usize,
    expanded: &[u8],
) -> f64 {
    let cols = width.div_ceil(cell_w);
    let rows = height.div_ceil(cell_h);
    let mut active_cells = 0usize;
    for cy in 0..rows {
        let y = cy * cell_h;
        if y >= height {
            continue;
        }
        for cx in 0..cols {
            let x = cx * cell_w;
            if x < width && expanded[y * width + x] != 0 {
                active_cells += 1;
            }
        }
    }
    active_cells as f64 / cols.saturating_mul(rows).max(1) as f64
}

fn gated_shrink_large_components_broad(
    candidate: &[u8],
    support: &[u8],
    width: usize,
    height: usize,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut [u8],
) -> EidosResult<()> {
    let pixels = width.saturating_mul(height);
    signedoff_components::connected_components_8(candidate, width, height, scratch)?;
    let component_count = scratch.stats.len().saturating_sub(1);
    let candidate_area_frac = count_nonzero(&candidate[..pixels]) as f64 / pixels.max(1) as f64;
    let mut max_area_frac = 0.0f64;
    let mut max_bbox_frac = 0.0f64;
    for stats in scratch.stats.iter().skip(1) {
        max_area_frac = max_area_frac.max(stats.area as f64 / pixels.max(1) as f64);
        max_bbox_frac = max_bbox_frac
            .max(stats.width.saturating_mul(stats.height) as f64 / pixels.max(1) as f64);
    }
    let high_component_noise = component_count >= 20 && candidate_area_frac >= 0.20;
    let dense_slab = component_count <= 15 && max_area_frac >= 0.24 && max_bbox_frac >= 0.40;
    if !(high_component_noise || dense_slab) {
        dst[..pixels].copy_from_slice(&candidate[..pixels]);
        return Ok(());
    }
    let labels = scratch.labels.clone();
    let stats = scratch.stats.clone();
    dst.fill(0);
    for (label, stats) in stats.iter().copied().enumerate().skip(1) {
        let bbox_ratio = stats.width.saturating_mul(stats.height) as f64 / pixels.max(1) as f64;
        let area_ratio = stats.area as f64 / pixels.max(1) as f64;
        let shrink = bbox_ratio >= 0.08 || area_ratio >= 0.048;
        let label = label as u32;
        let x0 = stats.left as usize;
        let y0 = stats.top as usize;
        let x1 = x0 + stats.width as usize;
        let y1 = y0 + stats.height as usize;
        for y in y0..y1 {
            let row = y * width;
            for x in x0..x1 {
                let idx = row + x;
                if labels[idx] != label {
                    continue;
                }
                if !shrink || support[idx] != 0 {
                    dst[idx] = 255;
                }
            }
        }
    }
    Ok(())
}

fn component_pixel_has_full_window(
    labels: &[u32],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    label: u32,
    radius: usize,
) -> bool {
    if x < radius || y < radius || x + radius >= width || y + radius >= height {
        return false;
    }
    for yy in y - radius..=y + radius {
        let row = yy * width;
        for xx in x - radius..=x + radius {
            if labels[row + xx] != label {
                return false;
            }
        }
    }
    true
}

fn dilate_crop(
    width: usize,
    height: usize,
    src: &[u8],
    radius: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    dst: &mut [u8],
) {
    for y in y0..y1 {
        let row = y * width;
        dst[row + x0..row + x1].fill(0);
    }
    let k = radius as isize;
    for y in y0..y1 {
        for x in x0..x1 {
            let mut hit = false;
            'outer: for dy in -k..=k {
                let yy = y as isize + dy;
                if yy < 0 || yy >= height as isize {
                    continue;
                }
                let row = yy as usize * width;
                for dx in -k..=k {
                    let xx = x as isize + dx;
                    if xx < 0 || xx >= width as isize {
                        continue;
                    }
                    if src[row + xx as usize] != 0 {
                        hit = true;
                        break 'outer;
                    }
                }
            }
            dst[y * width + x] = active(hit);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn distance_transform_l2_mask3_core_crop(
    labels: &[u32],
    width: usize,
    _height: usize,
    label: u32,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    threshold: f32,
    dist: &mut [f32],
    dst: &mut [u8],
) -> usize {
    const A: f32 = 0.955;
    const B: f32 = 1.3693;
    const INF: f32 = 1.0e20;

    for y in y0..y1 {
        let row = y * width;
        for x in x0..x1 {
            let idx = row + x;
            if labels[idx] == label {
                dist[idx] = INF;
            } else {
                dist[idx] = 0.0;
            }
            dst[idx] = 0;
        }
    }

    for y in y0..y1 {
        for x in x0..x1 {
            let idx = y * width + x;
            if labels[idx] != label {
                continue;
            }
            let mut best = dist[idx];
            if x > x0 {
                best = best.min(dist[idx - 1] + A);
            }
            if y > y0 {
                best = best.min(dist[idx - width] + A);
                if x > x0 {
                    best = best.min(dist[idx - width - 1] + B);
                }
                if x + 1 < x1 {
                    best = best.min(dist[idx - width + 1] + B);
                }
            }
            dist[idx] = best;
        }
    }

    for y in (y0..y1).rev() {
        for x in (x0..x1).rev() {
            let idx = y * width + x;
            if labels[idx] != label {
                continue;
            }
            let mut best = dist[idx];
            if x + 1 < x1 {
                best = best.min(dist[idx + 1] + A);
            }
            if y + 1 < y1 {
                best = best.min(dist[idx + width] + A);
                if x > x0 {
                    best = best.min(dist[idx + width - 1] + B);
                }
                if x + 1 < x1 {
                    best = best.min(dist[idx + width + 1] + B);
                }
            }
            dist[idx] = best;
        }
    }

    let mut count = 0usize;
    for y in y0..y1 {
        let row = y * width;
        for x in x0..x1 {
            let idx = row + x;
            let core = labels[idx] == label && dist[idx] >= threshold;
            dst[idx] = active(core);
            count += usize::from(core);
        }
    }
    count
}

fn row_run_count_mask_crop(
    mask: &[u8],
    width: usize,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
) -> usize {
    let mut runs = 0usize;
    for y in y0..y0 + h {
        let row = y * width;
        let mut was_foreground = false;
        for x in x0..x0 + w {
            let is_foreground = mask[row + x] != 0;
            if is_foreground && !was_foreground {
                runs += 1;
            }
            was_foreground = is_foreground;
        }
    }
    runs
}

#[allow(clippy::too_many_arguments)]
fn projection_grid_split_evidence_gated(
    mask: &[u8],
    support: &[u8],
    width: usize,
    height: usize,
    min_area: u32,
    min_extent: usize,
    min_bbox_ratio: f64,
    band: usize,
    trough_ratio: f64,
    support_trough_ratio: f64,
    depth: usize,
    edge_margin_frac: f64,
    require_touching_frame: bool,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    let pixels = width.saturating_mul(height);
    if mask.len() < pixels || support.len() < pixels {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "signed-off projection split source is smaller than dimensions",
        });
    }
    let mut current = mask[..pixels].to_vec();
    let mut next = vec![0u8; pixels];
    for _ in 0..depth {
        signedoff_components::connected_components_8(&current, width, height, scratch)?;
        let labels = scratch.labels.clone();
        let stats = scratch.stats.clone();
        next.fill(0);
        let frame_area = pixels.max(1) as f64;
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let w = stats.width as usize;
            let h = stats.height as usize;
            let bbox_ratio = w.saturating_mul(h) as f64 / frame_area;
            let label = label as u32;
            if stats.area < min_area || bbox_ratio < min_bbox_ratio {
                copy_component(&labels, label, width, x0, y0, w, h, &mut next);
                continue;
            }
            if require_touching_frame {
                let touches = x0 == 0 || y0 == 0 || x0 + w == width || y0 + h == height;
                if !touches {
                    copy_component(&labels, label, width, x0, y0, w, h, &mut next);
                    continue;
                }
            }
            let cut = choose_projection_cut(
                &labels,
                label,
                support,
                width,
                x0,
                y0,
                w,
                h,
                min_extent,
                band,
                trough_ratio,
                support_trough_ratio,
                edge_margin_frac,
            );
            let Some((axis, trough)) = cut else {
                copy_component(&labels, label, width, x0, y0, w, h, &mut next);
                continue;
            };
            let cut0 = trough.saturating_sub(band);
            let cut1 = (trough + band + 1).min(if axis == 0 { w } else { h });
            for y in y0..y0 + h {
                let row = y * width;
                for x in x0..x0 + w {
                    let idx = row + x;
                    if labels[idx] != label {
                        continue;
                    }
                    let local = if axis == 0 { x - x0 } else { y - y0 };
                    if local < cut0 || local >= cut1 {
                        next[idx] = 255;
                    }
                }
            }
        }
        core::mem::swap(&mut current, &mut next);
    }
    dst.clear();
    dst.extend_from_slice(&current);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn projection_grid_split_plain(
    mask: &[u8],
    width: usize,
    height: usize,
    min_area: u32,
    min_extent: usize,
    min_bbox_ratio: f64,
    band: usize,
    trough_ratio: f64,
    depth: usize,
    edge_margin_frac: f64,
    require_touching_frame: bool,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    let pixels = width.saturating_mul(height);
    if mask.len() < pixels {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "signed-off plain projection source is smaller than dimensions",
        });
    }
    let mut current = mask[..pixels].to_vec();
    let mut next = vec![0u8; pixels];
    for _ in 0..depth {
        signedoff_components::connected_components_8(&current, width, height, scratch)?;
        let labels = scratch.labels.clone();
        let stats = scratch.stats.clone();
        next.fill(0);
        let frame_area = pixels.max(1) as f64;
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let w = stats.width as usize;
            let h = stats.height as usize;
            let bbox_area = w.saturating_mul(h);
            let label = label as u32;
            if stats.area < min_area || (bbox_area as f64) < frame_area * min_bbox_ratio {
                copy_component(&labels, label, width, x0, y0, w, h, &mut next);
                continue;
            }
            if require_touching_frame {
                let touches = x0 == 0 || y0 == 0 || x0 + w == width || y0 + h == height;
                if !touches {
                    copy_component(&labels, label, width, x0, y0, w, h, &mut next);
                    continue;
                }
            }
            let cut = choose_plain_projection_cut(
                &labels,
                label,
                width,
                x0,
                y0,
                w,
                h,
                min_extent,
                band,
                trough_ratio,
                edge_margin_frac,
            );
            let Some((axis, trough)) = cut else {
                copy_component(&labels, label, width, x0, y0, w, h, &mut next);
                continue;
            };
            let cut0 = trough.saturating_sub(band);
            let cut1 = (trough + band + 1).min(if axis == 0 { w } else { h });
            for y in y0..y0 + h {
                let row = y * width;
                for x in x0..x0 + w {
                    let idx = row + x;
                    if labels[idx] != label {
                        continue;
                    }
                    let local = if axis == 0 { x - x0 } else { y - y0 };
                    if local < cut0 || local >= cut1 {
                        next[idx] = 255;
                    }
                }
            }
        }
        core::mem::swap(&mut current, &mut next);
    }
    dst.clear();
    dst.extend_from_slice(&current);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn projection_grid_split_evidence_windowed(
    mask: &[u8],
    support: &[u8],
    width: usize,
    height: usize,
    min_area: u32,
    min_extent: usize,
    min_bbox_ratio: f64,
    max_bbox_ratio: f64,
    min_fill_ratio: f64,
    max_fill_ratio: f64,
    min_support_density: f64,
    allow_touching_frame: bool,
    band: usize,
    trough_ratio: f64,
    support_trough_ratio: f64,
    depth: usize,
    edge_margin_frac: f64,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    let pixels = width.saturating_mul(height);
    if mask.len() < pixels || support.len() < pixels {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "signed-off windowed projection source is smaller than dimensions",
        });
    }
    let mut current = mask[..pixels].to_vec();
    let mut next = vec![0u8; pixels];
    for _ in 0..depth {
        signedoff_components::connected_components_8(&current, width, height, scratch)?;
        let labels = scratch.labels.clone();
        let stats = scratch.stats.clone();
        next.fill(0);
        let frame_area = pixels.max(1) as f64;
        for (label, stats) in stats.iter().copied().enumerate().skip(1) {
            let x0 = stats.left as usize;
            let y0 = stats.top as usize;
            let w = stats.width as usize;
            let h = stats.height as usize;
            let label = label as u32;
            let bbox_ratio = w.saturating_mul(h) as f64 / frame_area;
            let fill_ratio = stats.area as f64 / w.saturating_mul(h).max(1) as f64;
            let touches = x0 == 0 || y0 == 0 || x0 + w == width || y0 + h == height;
            let mut support_pixels = 0usize;
            for y in y0..y0 + h {
                let row = y * width;
                for x in x0..x0 + w {
                    let idx = row + x;
                    if labels[idx] == label && support[idx] != 0 {
                        support_pixels += 1;
                    }
                }
            }
            let support_density = support_pixels as f64 / stats.area.max(1) as f64;
            if stats.area < min_area
                || bbox_ratio < min_bbox_ratio
                || bbox_ratio > max_bbox_ratio
                || fill_ratio < min_fill_ratio
                || fill_ratio > max_fill_ratio
                || support_density < min_support_density
                || (touches && !allow_touching_frame)
            {
                copy_component(&labels, label, width, x0, y0, w, h, &mut next);
                continue;
            }
            let cut = choose_projection_cut(
                &labels,
                label,
                support,
                width,
                x0,
                y0,
                w,
                h,
                min_extent,
                band,
                trough_ratio,
                support_trough_ratio,
                edge_margin_frac,
            );
            let Some((axis, trough)) = cut else {
                copy_component(&labels, label, width, x0, y0, w, h, &mut next);
                continue;
            };
            let cut0 = trough.saturating_sub(band);
            let cut1 = (trough + band + 1).min(if axis == 0 { w } else { h });
            for y in y0..y0 + h {
                let row = y * width;
                for x in x0..x0 + w {
                    let idx = row + x;
                    if labels[idx] != label {
                        continue;
                    }
                    let local = if axis == 0 { x - x0 } else { y - y0 };
                    if local < cut0 || local >= cut1 {
                        next[idx] = 255;
                    }
                }
            }
        }
        core::mem::swap(&mut current, &mut next);
    }
    dst.clear();
    dst.extend_from_slice(&current);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn seed_partition_windowed_components(
    candidate: &[u8],
    seed: &[u8],
    width: usize,
    height: usize,
    min_area: u32,
    min_bbox_ratio: f64,
    max_bbox_ratio: f64,
    min_fill_ratio: f64,
    max_fill_ratio: f64,
    min_support_density: f64,
    allow_touching_frame: bool,
    min_seed_components: usize,
    boundary_band: usize,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    let pixels = width.saturating_mul(height);
    if candidate.len() < pixels || seed.len() < pixels {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "signed-off seed partition source is smaller than dimensions",
        });
    }
    dst.clear();
    dst.extend_from_slice(&candidate[..pixels]);
    signedoff_components::connected_components_8(candidate, width, height, scratch)?;
    let labels = scratch.labels.clone();
    let stats = scratch.stats.clone();
    let frame_area = pixels.max(1) as f64;
    let mut nearest = Vec::<u32>::new();
    let mut boundary = Vec::<u8>::new();
    for (label, stats) in stats.iter().copied().enumerate().skip(1) {
        let label = label as u32;
        let x0 = stats.left as usize;
        let y0 = stats.top as usize;
        let w = stats.width as usize;
        let h = stats.height as usize;
        let bbox_ratio = w.saturating_mul(h) as f64 / frame_area;
        let fill_ratio = stats.area as f64 / w.saturating_mul(h).max(1) as f64;
        let touches = x0 == 0 || y0 == 0 || x0 + w == width || y0 + h == height;
        let mut seed_crop = vec![0u8; w.saturating_mul(h)];
        let mut support_pixels = 0usize;
        for yy in 0..h {
            let row = (y0 + yy) * width;
            for xx in 0..w {
                let idx = row + x0 + xx;
                if labels[idx] == label && seed[idx] != 0 {
                    seed_crop[yy * w + xx] = 255;
                    support_pixels += 1;
                }
            }
        }
        let support_density = support_pixels as f64 / stats.area.max(1) as f64;
        if stats.area < min_area
            || bbox_ratio < min_bbox_ratio
            || bbox_ratio > max_bbox_ratio
            || fill_ratio < min_fill_ratio
            || fill_ratio > max_fill_ratio
            || support_density < min_support_density
            || (touches && !allow_touching_frame)
        {
            continue;
        }

        let mut seed_scratch = SignedOffComponentsScratch::default();
        signedoff_components::connected_components_8(&seed_crop, w, h, &mut seed_scratch)?;
        let real_seed_labels: Vec<u32> = seed_scratch
            .stats
            .iter()
            .enumerate()
            .skip(1)
            .filter_map(|(idx, stats)| (stats.area >= 16).then_some(idx as u32))
            .collect();
        if real_seed_labels.len() < min_seed_components {
            continue;
        }
        let mut seed_points = Vec::<(usize, usize, u32)>::new();
        for yy in 0..h {
            for xx in 0..w {
                let seed_label = seed_scratch.labels[yy * w + xx];
                if seed_label != 0 && real_seed_labels.contains(&seed_label) {
                    seed_points.push((xx, yy, seed_label));
                }
            }
        }
        if seed_points.is_empty() {
            continue;
        }
        nearest.clear();
        nearest.resize(w.saturating_mul(h), 0);
        boundary.clear();
        boundary.resize(w.saturating_mul(h), 0);
        for yy in 0..h {
            for xx in 0..w {
                let global_idx = (y0 + yy) * width + x0 + xx;
                if labels[global_idx] != label {
                    continue;
                }
                let mut best_dist = usize::MAX;
                let mut best_label = 0u32;
                for (sx, sy, seed_label) in seed_points.iter().copied() {
                    let dx = sx.abs_diff(xx);
                    let dy = sy.abs_diff(yy);
                    let dist = dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy));
                    if dist < best_dist || (dist == best_dist && seed_label < best_label) {
                        best_dist = dist;
                        best_label = seed_label;
                    }
                }
                nearest[yy * w + xx] = best_label;
            }
        }
        for yy in 0..h {
            for xx in 0..w {
                let seed_label = nearest[yy * w + xx];
                if seed_label == 0 {
                    continue;
                }
                if xx + 1 < w {
                    let other = nearest[yy * w + xx + 1];
                    if other != 0 && other != seed_label {
                        boundary[yy * w + xx] = 255;
                        boundary[yy * w + xx + 1] = 255;
                    }
                }
                if yy + 1 < h {
                    let other = nearest[(yy + 1) * w + xx];
                    if other != 0 && other != seed_label {
                        boundary[yy * w + xx] = 255;
                        boundary[(yy + 1) * w + xx] = 255;
                    }
                }
            }
        }
        if boundary_band > 0 {
            let src = boundary.clone();
            dilate_bool(w, h, &src, boundary_band, &mut boundary);
        }
        let mut boundary_sum = 0usize;
        for yy in 0..h {
            let row = (y0 + yy) * width;
            for xx in 0..w {
                let local_idx = yy * w + xx;
                let global_idx = row + x0 + xx;
                if labels[global_idx] == label
                    && seed_crop[local_idx] == 0
                    && boundary[local_idx] != 0
                {
                    boundary_sum += 1;
                } else {
                    boundary[local_idx] = 0;
                }
            }
        }
        if boundary_sum == 0 {
            continue;
        }
        for yy in 0..h {
            let row = (y0 + yy) * width;
            for xx in 0..w {
                if boundary[yy * w + xx] != 0 {
                    dst[row + x0 + xx] = 0;
                }
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn add_delta_components_by_shape(
    base: &[u8],
    alternate: &[u8],
    grad_evidence: &[u8],
    abs_evidence: &[u8],
    width: usize,
    height: usize,
    min_area: u32,
    max_area: u32,
    min_fill: f64,
    max_fill: f64,
    max_aspect_long: f64,
    min_grad_density: f64,
    min_abs_density: f64,
    allow_touching_frame: bool,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    let pixels = width.saturating_mul(height);
    let mut delta = vec![0u8; pixels];
    for i in 0..pixels {
        delta[i] = if alternate[i] != 0 && base[i] == 0 {
            255
        } else {
            0
        };
    }
    dst.clear();
    dst.extend_from_slice(&base[..pixels]);
    signedoff_components::connected_components_8(&delta, width, height, scratch)?;
    let labels = scratch.labels.clone();
    let stats = scratch.stats.clone();
    for (label, stats) in stats.iter().copied().enumerate().skip(1) {
        if stats.area < min_area || stats.area > max_area {
            continue;
        }
        let x0 = stats.left as usize;
        let y0 = stats.top as usize;
        let w = stats.width as usize;
        let h = stats.height as usize;
        let touches = x0 == 0 || y0 == 0 || x0 + w == width || y0 + h == height;
        if touches && !allow_touching_frame {
            continue;
        }
        let bbox_area = w.saturating_mul(h).max(1);
        let fill = stats.area as f64 / bbox_area as f64;
        if fill < min_fill || fill > max_fill {
            continue;
        }
        let aspect_long = (w as f64 / h.max(1) as f64).max(h as f64 / w.max(1) as f64);
        if aspect_long > max_aspect_long {
            continue;
        }
        let label = label as u32;
        let mut grad_count = 0usize;
        let mut abs_count = 0usize;
        for y in y0..y0 + h {
            let row = y * width;
            for x in x0..x0 + w {
                let idx = row + x;
                if labels[idx] == label {
                    grad_count += usize::from(grad_evidence[idx] != 0);
                    abs_count += usize::from(abs_evidence[idx] != 0);
                }
            }
        }
        let area = stats.area.max(1) as f64;
        if grad_count as f64 / area < min_grad_density || abs_count as f64 / area < min_abs_density
        {
            continue;
        }
        for y in y0..y0 + h {
            let row = y * width;
            for x in x0..x0 + w {
                let idx = row + x;
                if labels[idx] == label {
                    dst[idx] = 255;
                }
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn add_elongated_repair_components(
    base: &[u8],
    repair: &[u8],
    dark_evidence: &[u8],
    abs_evidence: &[u8],
    grad_evidence: &[u8],
    width: usize,
    height: usize,
    min_area: u32,
    max_area: u32,
    max_bbox_ratio: f64,
    min_fill_ratio: f64,
    min_aspect_long: f64,
    min_dark_density: f64,
    min_abs_density: f64,
    min_grad_density: f64,
    anchor_dilate: usize,
    min_overlap: usize,
    scratch: &mut SignedOffComponentsScratch,
    anchor_tmp: &mut Vec<u8>,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    let pixels = width.saturating_mul(height);
    dst.clear();
    dst.extend_from_slice(&base[..pixels]);
    resize_zero(anchor_tmp, pixels);
    if anchor_dilate > 0 {
        dilate_bool(width, height, base, anchor_dilate, anchor_tmp);
    } else {
        anchor_tmp.copy_from_slice(&base[..pixels]);
    }
    signedoff_components::connected_components_8(repair, width, height, scratch)?;
    let labels = scratch.labels.clone();
    let stats = scratch.stats.clone();
    let frame_area = pixels.max(1) as f64;
    for (label, stats) in stats.iter().copied().enumerate().skip(1) {
        if stats.area < min_area || stats.area > max_area {
            continue;
        }
        let x0 = stats.left as usize;
        let y0 = stats.top as usize;
        let w = stats.width as usize;
        let h = stats.height as usize;
        let bbox_area = w.saturating_mul(h).max(1);
        if bbox_area as f64 / frame_area > max_bbox_ratio {
            continue;
        }
        let fill = stats.area as f64 / bbox_area as f64;
        if fill < min_fill_ratio {
            continue;
        }
        let aspect_long = (w as f64 / h.max(1) as f64).max(h as f64 / w.max(1) as f64);
        if aspect_long < min_aspect_long {
            continue;
        }
        let label = label as u32;
        let mut overlap = 0usize;
        let mut dark_count = 0usize;
        let mut abs_count = 0usize;
        let mut grad_count = 0usize;
        for y in y0..y0 + h {
            let row = y * width;
            for x in x0..x0 + w {
                let idx = row + x;
                if labels[idx] == label {
                    overlap += usize::from(anchor_tmp[idx] != 0);
                    dark_count += usize::from(dark_evidence[idx] != 0);
                    abs_count += usize::from(abs_evidence[idx] != 0);
                    grad_count += usize::from(grad_evidence[idx] != 0);
                }
            }
        }
        if overlap < min_overlap {
            continue;
        }
        let area = stats.area.max(1) as f64;
        if dark_count as f64 / area < min_dark_density {
            continue;
        }
        if abs_count as f64 / area < min_abs_density || grad_count as f64 / area < min_grad_density
        {
            continue;
        }
        for y in y0..y0 + h {
            let row = y * width;
            for x in x0..x0 + w {
                let idx = row + x;
                if labels[idx] == label {
                    dst[idx] = 255;
                }
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn add_touching_elongated_components(
    base: &[u8],
    repair: &[u8],
    dark_evidence: &[u8],
    abs_evidence: &[u8],
    grad_evidence: &[u8],
    width: usize,
    height: usize,
    min_area: u32,
    max_area: u32,
    min_bbox_ratio: f64,
    max_bbox_ratio: f64,
    min_fill_ratio: f64,
    min_aspect_long: f64,
    max_aspect_long: f64,
    min_dark_density: f64,
    min_abs_density: f64,
    min_grad_density: f64,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    let pixels = width.saturating_mul(height);
    dst.clear();
    dst.extend_from_slice(&base[..pixels]);
    signedoff_components::connected_components_8(repair, width, height, scratch)?;
    let labels = scratch.labels.clone();
    let stats = scratch.stats.clone();
    let frame_area = pixels.max(1) as f64;
    for (label, stats) in stats.iter().copied().enumerate().skip(1) {
        if stats.area < min_area || stats.area > max_area {
            continue;
        }
        let x0 = stats.left as usize;
        let y0 = stats.top as usize;
        let w = stats.width as usize;
        let h = stats.height as usize;
        let touches = x0 == 0 || y0 == 0 || x0 + w == width || y0 + h == height;
        if !touches {
            continue;
        }
        let bbox_area = w.saturating_mul(h).max(1);
        let bbox_ratio = bbox_area as f64 / frame_area;
        if bbox_ratio < min_bbox_ratio || bbox_ratio > max_bbox_ratio {
            continue;
        }
        let fill = stats.area as f64 / bbox_area as f64;
        if fill < min_fill_ratio {
            continue;
        }
        let aspect_long = (w as f64 / h.max(1) as f64).max(h as f64 / w.max(1) as f64);
        if aspect_long < min_aspect_long || aspect_long > max_aspect_long {
            continue;
        }
        let label = label as u32;
        let mut dark_count = 0usize;
        let mut abs_count = 0usize;
        let mut grad_count = 0usize;
        for y in y0..y0 + h {
            let row = y * width;
            for x in x0..x0 + w {
                let idx = row + x;
                if labels[idx] == label {
                    dark_count += usize::from(dark_evidence[idx] != 0);
                    abs_count += usize::from(abs_evidence[idx] != 0);
                    grad_count += usize::from(grad_evidence[idx] != 0);
                }
            }
        }
        let area = stats.area.max(1) as f64;
        if dark_count as f64 / area < min_dark_density {
            continue;
        }
        if abs_count as f64 / area < min_abs_density || grad_count as f64 / area < min_grad_density
        {
            continue;
        }
        for y in y0..y0 + h {
            let row = y * width;
            for x in x0..x0 + w {
                let idx = row + x;
                if labels[idx] == label {
                    dst[idx] = 255;
                }
            }
        }
    }
    Ok(())
}

fn add_refined_dark_gradient_repair(
    base: &[u8],
    repair_source: &[u8],
    evidence: &SignedOffDimEvidence,
    width: usize,
    height: usize,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    let mut split = Vec::new();
    projection_grid_split_plain(
        repair_source,
        width,
        height,
        4096,
        64,
        0.006,
        8,
        0.45,
        2,
        0.02,
        false,
        scratch,
        &mut split,
    )?;
    let pixels = width.saturating_mul(height);
    dst.clear();
    dst.extend_from_slice(&base[..pixels]);
    signedoff_components::connected_components_8(&split, width, height, scratch)?;
    let labels = scratch.labels.clone();
    let stats = scratch.stats.clone();
    let frame_area = pixels.max(1) as f64;
    for (label, stats) in stats.iter().copied().enumerate().skip(1) {
        let x0 = stats.left as usize;
        let y0 = stats.top as usize;
        let w = stats.width as usize;
        let h = stats.height as usize;
        let bbox_area = w.saturating_mul(h).max(1);
        let bbox_ratio = bbox_area as f64 / frame_area;
        let fill = stats.area as f64 / bbox_area as f64;
        let aspect_long = (w as f64 / h.max(1) as f64).max(h as f64 / w.max(1) as f64);
        let touches_frame = x0 == 0 || y0 == 0 || x0 + w == width || y0 + h == height;
        let label = label as u32;
        let mut new_area = 0usize;
        let mut dark_count = 0usize;
        let mut abs_count = 0usize;
        let mut grad_count = 0usize;
        let mut tb_count = 0usize;
        let mut cell_count = 0usize;
        for y in y0..y0 + h {
            let row = y * width;
            for x in x0..x0 + w {
                let idx = row + x;
                if labels[idx] == label {
                    new_area += usize::from(base[idx] == 0);
                    dark_count += usize::from(evidence.dark[idx] != 0);
                    abs_count += usize::from(evidence.abs6[idx] != 0);
                    grad_count += usize::from(evidence.grad10[idx] != 0);
                    tb_count += usize::from(evidence.tb9[idx] != 0);
                    cell_count += usize::from(evidence.cell[idx] != 0);
                }
            }
        }
        let area = stats.area.max(1) as f64;
        let dark_density = dark_count as f64 / area;
        let abs_density = abs_count as f64 / area;
        let grad_density = grad_count as f64 / area;
        let tb_density = tb_count as f64 / area;
        let cell_density = cell_count as f64 / area;
        let high_consensus_nonedge = !touches_frame
            && (900..=7000).contains(&stats.area)
            && (0.0007..=0.012).contains(&bbox_ratio)
            && (0.45..=0.82).contains(&fill)
            && (1.0..=5.2).contains(&aspect_long)
            && (512..=3000).contains(&new_area)
            && dark_density >= 0.70
            && abs_density >= 0.90
            && grad_density >= 0.95
            && tb_density >= 0.90
            && cell_density >= 0.85;
        let top_edge_strip = y0 == 0
            && (800..=1800).contains(&stats.area)
            && (0.0002..=0.008).contains(&bbox_ratio)
            && (0.38..=0.75).contains(&fill)
            && (3.8..=6.5).contains(&aspect_long)
            && (500..=1800).contains(&new_area)
            && dark_density >= 0.70
            && grad_density >= 0.90;
        if high_consensus_nonedge || top_edge_strip {
            for y in y0..y0 + h {
                let row = y * width;
                for x in x0..x0 + w {
                    let idx = row + x;
                    if labels[idx] == label {
                        dst[idx] = 255;
                    }
                }
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn add_mild_local_contrast_repair(
    base: &[u8],
    repair_source: &[u8],
    abs_evidence: &[u8],
    grad_evidence: &[u8],
    tb_evidence: &[u8],
    cell_evidence: &[u8],
    width: usize,
    height: usize,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    let pixels = width.saturating_mul(height);
    dst.clear();
    dst.extend_from_slice(&base[..pixels]);
    signedoff_components::connected_components_8(repair_source, width, height, scratch)?;
    let labels = scratch.labels.clone();
    let stats = scratch.stats.clone();
    let frame_area = pixels.max(1) as f64;
    for (label, stats) in stats.iter().copied().enumerate().skip(1) {
        let x0 = stats.left as usize;
        let y0 = stats.top as usize;
        let w = stats.width as usize;
        let h = stats.height as usize;
        let touches_frame = x0 == 0 || y0 == 0 || x0 + w == width || y0 + h == height;
        if touches_frame {
            continue;
        }
        let bbox_area = w.saturating_mul(h).max(1);
        let bbox_ratio = bbox_area as f64 / frame_area;
        let fill = stats.area as f64 / bbox_area as f64;
        let aspect_long = (w as f64 / h.max(1) as f64).max(h as f64 / w.max(1) as f64);
        let label = label as u32;
        let mut base_overlap = 0usize;
        let mut new_area = 0usize;
        let mut abs_count = 0usize;
        let mut grad_count = 0usize;
        let mut tb_count = 0usize;
        let mut cell_count = 0usize;
        for y in y0..y0 + h {
            let row = y * width;
            for x in x0..x0 + w {
                let idx = row + x;
                if labels[idx] == label {
                    base_overlap += usize::from(base[idx] != 0);
                    new_area += usize::from(base[idx] == 0);
                    abs_count += usize::from(abs_evidence[idx] != 0);
                    grad_count += usize::from(grad_evidence[idx] != 0);
                    tb_count += usize::from(tb_evidence[idx] != 0);
                    cell_count += usize::from(cell_evidence[idx] != 0);
                }
            }
        }
        let area = stats.area.max(1) as f64;
        if (1800..=5200).contains(&stats.area)
            && (0.0025..=0.0085).contains(&bbox_ratio)
            && (0.40..=0.68).contains(&fill)
            && (1.0..=1.55).contains(&aspect_long)
            && (512..=2200).contains(&new_area)
            && base_overlap >= 384
            && abs_count as f64 / area >= 0.98
            && grad_count as f64 / area >= 0.98
            && tb_count as f64 / area >= 0.72
            && cell_count as f64 / area >= 0.70
        {
            for y in y0..y0 + h {
                let row = y * width;
                for x in x0..x0 + w {
                    let idx = row + x;
                    if labels[idx] == label {
                        dst[idx] = 255;
                    }
                }
            }
        }
    }
    Ok(())
}

fn fill_low_dark_high_gradient_taglike_components(
    base: &[u8],
    evidence: &SignedOffDimEvidence,
    width: usize,
    height: usize,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    fill_components_by_density_rule(
        base,
        evidence,
        width,
        height,
        scratch,
        dst,
        FillRule::LowDarkHighGradient,
    )
}

fn fill_frame_touching_elongated_tag_strips(
    base: &[u8],
    evidence: &SignedOffDimEvidence,
    width: usize,
    height: usize,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    fill_components_by_density_rule(
        base,
        evidence,
        width,
        height,
        scratch,
        dst,
        FillRule::FrameTouchingStrip,
    )
}

fn fill_internal_elongated_tag_strips(
    base: &[u8],
    evidence: &SignedOffDimEvidence,
    width: usize,
    height: usize,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
) -> EidosResult<()> {
    fill_components_by_density_rule(
        base,
        evidence,
        width,
        height,
        scratch,
        dst,
        FillRule::InternalStrip,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillRule {
    LowDarkHighGradient,
    FrameTouchingStrip,
    InternalStrip,
}

fn fill_components_by_density_rule(
    base: &[u8],
    evidence: &SignedOffDimEvidence,
    width: usize,
    height: usize,
    scratch: &mut SignedOffComponentsScratch,
    dst: &mut Vec<u8>,
    rule: FillRule,
) -> EidosResult<()> {
    let pixels = width.saturating_mul(height);
    dst.clear();
    dst.extend_from_slice(&base[..pixels]);
    signedoff_components::connected_components_8(base, width, height, scratch)?;
    let labels = scratch.labels.clone();
    let stats = scratch.stats.clone();
    let frame_area = pixels.max(1) as f64;
    let max_short_extent = width.max(height) as f64 * 0.22;
    for (label, stats) in stats.iter().copied().enumerate().skip(1) {
        let x0 = stats.left as usize;
        let y0 = stats.top as usize;
        let w = stats.width as usize;
        let h = stats.height as usize;
        let touches = x0 == 0 || y0 == 0 || x0 + w == width || y0 + h == height;
        let bbox_area = w.saturating_mul(h).max(1);
        let bbox_ratio = bbox_area as f64 / frame_area;
        let fill = stats.area as f64 / bbox_area as f64;
        let aspect_long = (w as f64 / h.max(1) as f64).max(h as f64 / w.max(1) as f64);
        let shape_pass = match rule {
            FillRule::LowDarkHighGradient => {
                !touches
                    && (2800..=6000).contains(&stats.area)
                    && bbox_ratio <= 0.010
                    && (0.45..=0.92).contains(&fill)
                    && aspect_long <= 1.70
            }
            FillRule::FrameTouchingStrip => {
                touches
                    && (900..=3500).contains(&stats.area)
                    && bbox_ratio <= 0.020
                    && fill >= 0.35
                    && aspect_long >= 3.5
                    && (w.min(h) as f64) <= max_short_extent
            }
            FillRule::InternalStrip => {
                !touches
                    && (512..=1800).contains(&stats.area)
                    && bbox_ratio <= 0.008
                    && fill >= 0.60
                    && (2.0..=6.0).contains(&aspect_long)
            }
        };
        if !shape_pass {
            continue;
        }
        let label = label as u32;
        let mut dark_count = 0usize;
        let mut abs_count = 0usize;
        let mut grad_count = 0usize;
        let mut tb_count = 0usize;
        let mut cell_count = 0usize;
        for y in y0..y0 + h {
            let row = y * width;
            for x in x0..x0 + w {
                let idx = row + x;
                if labels[idx] == label {
                    dark_count += usize::from(evidence.dark[idx] != 0);
                    abs_count += usize::from(evidence.abs6[idx] != 0);
                    grad_count += usize::from(evidence.grad10[idx] != 0);
                    tb_count += usize::from(evidence.tb9[idx] != 0);
                    cell_count += usize::from(evidence.cell[idx] != 0);
                }
            }
        }
        let area = stats.area.max(1) as f64;
        let density_pass = match rule {
            FillRule::LowDarkHighGradient => {
                dark_count as f64 / area <= 0.25
                    && abs_count as f64 / area >= 0.45
                    && grad_count as f64 / area >= 0.92
                    && (tb_count.max(cell_count) as f64 / area) >= 0.45
            }
            FillRule::FrameTouchingStrip => {
                dark_count as f64 / area >= 0.30
                    && grad_count as f64 / area >= 0.90
                    && (abs_count.max(tb_count).max(cell_count) as f64 / area) >= 0.35
            }
            FillRule::InternalStrip => {
                dark_count as f64 / area >= 0.35
                    && grad_count as f64 / area >= 0.92
                    && (abs_count.max(tb_count).max(cell_count) as f64 / area) >= 0.45
            }
        };
        if density_pass {
            for y in y0..y0 + h {
                let row = y * width;
                for x in x0..x0 + w {
                    let idx = row + x;
                    if labels[idx] == label {
                        dst[idx] = 255;
                    }
                }
            }
        }
    }
    Ok(())
}

fn copy_component(
    labels: &[u32],
    label: u32,
    width: usize,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    dst: &mut [u8],
) {
    for y in y0..y0 + h {
        let row = y * width;
        for x in x0..x0 + w {
            let idx = row + x;
            if labels[idx] == label {
                dst[idx] = 255;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn choose_projection_cut(
    labels: &[u32],
    label: u32,
    support: &[u8],
    width: usize,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    min_extent: usize,
    band: usize,
    trough_ratio: f64,
    support_trough_ratio: f64,
    edge_margin_frac: f64,
) -> Option<(usize, usize)> {
    let mut best: Option<(f64, usize, usize)> = None;
    let mut proj = Vec::<f64>::new();
    let mut support_proj = Vec::<f64>::new();
    for (axis, extent) in [(0usize, w), (1usize, h)] {
        if extent < min_extent {
            continue;
        }
        proj.clear();
        support_proj.clear();
        proj.resize(extent, 0.0);
        support_proj.resize(extent, 0.0);
        for yy in 0..h {
            let row = (y0 + yy) * width;
            for xx in 0..w {
                let idx = row + x0 + xx;
                if labels[idx] != label {
                    if support[idx] != 0 {
                        let slot = if axis == 0 { xx } else { yy };
                        support_proj[slot] += 1.0;
                    }
                    continue;
                }
                let slot = if axis == 0 { xx } else { yy };
                proj[slot] += 1.0;
                if support[idx] != 0 {
                    support_proj[slot] += 1.0;
                }
            }
        }
        let lo = (band + 1).max(py_round_usize(extent as f64 * edge_margin_frac));
        let hi = (extent.saturating_sub(band + 1))
            .min(py_round_usize(extent as f64 * (1.0 - edge_margin_frac)));
        if hi <= lo {
            continue;
        }
        if extent >= 64 {
            smooth_projection_in_place(&mut proj);
            smooth_projection_in_place(&mut support_proj);
        }
        let median = positive_median(&proj)?;
        let support_median = positive_median(&support_proj)?;
        if median <= 0.0 || support_median <= 0.0 {
            continue;
        }
        let mut trough = lo;
        let mut trough_value = proj[lo];
        for (idx, value) in proj.iter().enumerate().take(hi).skip(lo + 1) {
            if *value < trough_value {
                trough = idx;
                trough_value = *value;
            }
        }
        let ratio = proj[trough] / median;
        let support_ratio = support_proj[trough] / support_median;
        if ratio <= trough_ratio && support_ratio <= support_trough_ratio {
            let score = ratio + support_ratio;
            if best.is_none_or(|(best_score, _, _)| score < best_score) {
                best = Some((score, axis, trough));
            }
        }
    }
    best.map(|(_, axis, trough)| (axis, trough))
}

#[allow(clippy::too_many_arguments)]
fn choose_plain_projection_cut(
    labels: &[u32],
    label: u32,
    width: usize,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    min_extent: usize,
    band: usize,
    trough_ratio: f64,
    edge_margin_frac: f64,
) -> Option<(usize, usize)> {
    let mut best: Option<(f64, usize, usize)> = None;
    let mut proj = Vec::<f64>::new();
    for (axis, extent) in [(0usize, w), (1usize, h)] {
        if extent < min_extent {
            continue;
        }
        proj.clear();
        proj.resize(extent, 0.0);
        for yy in 0..h {
            let row = (y0 + yy) * width;
            for xx in 0..w {
                let idx = row + x0 + xx;
                if labels[idx] == label {
                    let slot = if axis == 0 { xx } else { yy };
                    proj[slot] += 1.0;
                }
            }
        }
        let lo = (band + 1).max(py_round_usize(extent as f64 * edge_margin_frac));
        let hi = (extent.saturating_sub(band + 1))
            .min(py_round_usize(extent as f64 * (1.0 - edge_margin_frac)));
        if hi <= lo {
            continue;
        }
        if extent >= 64 {
            smooth_projection_in_place(&mut proj);
        }
        let median = positive_median(&proj)?;
        if median <= 0.0 {
            continue;
        }
        let mut trough = lo;
        let mut trough_value = proj[lo];
        for (idx, value) in proj.iter().enumerate().take(hi).skip(lo + 1) {
            if *value < trough_value {
                trough = idx;
                trough_value = *value;
            }
        }
        let ratio = proj[trough] / median;
        if best.is_none_or(|(best_ratio, _, _)| ratio < best_ratio) {
            best = Some((ratio, axis, trough));
        }
    }
    let (ratio, axis, trough) = best?;
    (ratio <= trough_ratio).then_some((axis, trough))
}

#[allow(clippy::ptr_arg)]
fn smooth_projection_in_place(values: &mut Vec<f64>) {
    let src = values.clone();
    for i in 0..values.len() {
        let mut sum = 0.0;
        for offset in 0..5 {
            let idx = i as isize + offset as isize - 2;
            if idx >= 0 && (idx as usize) < src.len() {
                sum += src[idx as usize];
            }
        }
        values[i] = sum / 5.0;
    }
}

fn positive_median(values: &[f64]) -> Option<f64> {
    let mut positives: Vec<f64> = values
        .iter()
        .copied()
        .filter(|value| *value > 0.0)
        .collect();
    if positives.is_empty() {
        return None;
    }
    positives.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    let mid = positives.len() / 2;
    if positives.len() % 2 == 1 {
        Some(positives[mid])
    } else {
        Some((positives[mid - 1] + positives[mid]) * 0.5)
    }
}

fn py_round_usize(value: f64) -> usize {
    let floor = value.floor();
    let frac = value - floor;
    let rounded = if (frac - 0.5).abs() < f64::EPSILON {
        let floor_i = floor as u64;
        if floor_i.is_multiple_of(2) {
            floor
        } else {
            floor + 1.0
        }
    } else if frac < 0.5 {
        floor
    } else {
        floor + 1.0
    };
    rounded.max(0.0) as usize
}

fn reflect101(mut i: isize, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let n = len as isize;
    loop {
        if i < 0 {
            i = -i;
        } else if i >= n {
            i = 2 * n - i - 2;
        } else {
            return i as usize;
        }
    }
}

fn box_mean_std_with_scratch(
    width: usize,
    height: usize,
    src: &[u8],
    radius: usize,
    mean: &mut [f32],
    std: &mut [f32],
    tmp_mean: &mut [f32],
    tmp_sqmean: &mut [f32],
) {
    let k = radius as isize;
    let side = radius.saturating_mul(2).saturating_add(1);
    let side_f = side as f32;
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0.0f32;
            let mut sq_sum = 0.0f32;
            for dx in -k..=k {
                let xx = reflect101(x as isize + dx, width);
                let value = f32::from(src[y * width + xx]);
                sum += value;
                sq_sum += value * value;
            }
            let idx = y * width + x;
            tmp_mean[idx] = sum / side_f;
            tmp_sqmean[idx] = sq_sum / side_f;
        }
    }
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0.0f32;
            let mut sq_sum = 0.0f32;
            for dy in -k..=k {
                let yy = reflect101(y as isize + dy, height);
                let idx = yy * width + x;
                sum += tmp_mean[idx];
                sq_sum += tmp_sqmean[idx];
            }
            let idx = y * width + x;
            let m = sum / side_f;
            let sq = sq_sum / side_f;
            mean[idx] = m;
            std[idx] = (sq - m * m).max(0.0).sqrt();
        }
    }
}

fn dark_sauvola_mask(
    width: usize,
    height: usize,
    src: &[u8],
    radius: usize,
    k: f32,
    c: f32,
    mean: &mut [f32],
    std: &mut [f32],
    tmp_mean: &mut [f32],
    tmp_sqmean: &mut [f32],
    dst: &mut [u8],
) {
    box_mean_std_with_scratch(width, height, src, radius, mean, std, tmp_mean, tmp_sqmean);
    for i in 0..width.saturating_mul(height) {
        let threshold = mean[i] * (1.0 + k * ((std[i] / 128.0) - 1.0)) - c;
        dst[i] = active(f32::from(src[i]) < threshold);
    }
}

fn dark_wolf_mask(
    width: usize,
    height: usize,
    src: &[u8],
    radius: usize,
    k: f32,
    c: f32,
    mean: &mut [f32],
    std: &mut [f32],
    tmp_mean: &mut [f32],
    tmp_sqmean: &mut [f32],
    dst: &mut [u8],
) {
    box_mean_std_with_scratch(width, height, src, radius, mean, std, tmp_mean, tmp_sqmean);
    let max_std = std.iter().copied().fold(1.0f32, f32::max);
    let min_gray = f32::from(src.iter().copied().min().unwrap_or(0));
    for i in 0..width.saturating_mul(height) {
        let threshold = mean[i] + k * ((std[i] / max_std) - 1.0) * (mean[i] - min_gray) - c;
        dst[i] = active(f32::from(src[i]) < threshold);
    }
}

fn local_min_max(
    width: usize,
    height: usize,
    src: &[u8],
    radius: usize,
    min_dst: &mut [u8],
    max_dst: &mut [u8],
) {
    let k = radius as isize;
    for y in 0..height {
        for x in 0..width {
            let mut lo = u8::MAX;
            let mut hi = u8::MIN;
            for dy in -k..=k {
                let yy = y as isize + dy;
                if yy < 0 || yy >= height as isize {
                    continue;
                }
                let yy = yy as usize;
                let row = yy * width;
                for dx in -k..=k {
                    let xx = x as isize + dx;
                    if xx < 0 || xx >= width as isize {
                        continue;
                    }
                    let xx = xx as usize;
                    let value = src[row + xx];
                    lo = lo.min(value);
                    hi = hi.max(value);
                }
            }
            let idx = y * width + x;
            min_dst[idx] = lo;
            max_dst[idx] = hi;
        }
    }
}

fn local_gradient_mask(
    width: usize,
    height: usize,
    src: &[u8],
    radius: usize,
    threshold: u8,
    min_buf: &mut [u8],
    max_buf: &mut [u8],
    dst: &mut [u8],
) {
    local_min_max(width, height, src, radius, min_buf, max_buf);
    for i in 0..width.saturating_mul(height) {
        dst[i] = active(max_buf[i].saturating_sub(min_buf[i]) >= threshold);
    }
}

fn local_absmean_mask(
    width: usize,
    height: usize,
    src: &[u8],
    radius: usize,
    threshold: u8,
    mean: &mut [f32],
    dst: &mut [u8],
) {
    box_mean_i16(width, height, src, radius, mean);
    for i in 0..width.saturating_mul(height) {
        dst[i] = active((f32::from(src[i]) - mean[i]).abs() >= f32::from(threshold));
    }
}

fn box_mean_i16(width: usize, height: usize, src: &[u8], radius: usize, dst: &mut [f32]) {
    let k = radius as isize;
    let side = radius.saturating_mul(2).saturating_add(1);
    let area = (side * side) as u32;
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0u32;
            for dy in -k..=k {
                let yy = reflect101(y as isize + dy, height);
                let row = yy * width;
                for dx in -k..=k {
                    let xx = reflect101(x as isize + dx, width);
                    sum += u32::from(src[row + xx]);
                }
            }
            dst[y * width + x] = ((sum + area / 2) / area) as f32;
        }
    }
}

fn local_tophat_blackhat_mask(
    width: usize,
    height: usize,
    src: &[u8],
    radius: usize,
    threshold: u8,
    min_buf: &mut [u8],
    max_buf: &mut [u8],
    tmp_a: &mut [u8],
    tmp_b: &mut [u8],
    dst: &mut [u8],
) {
    grayscale_erode(width, height, src, radius, min_buf);
    grayscale_dilate(width, height, min_buf, radius, tmp_a);
    grayscale_dilate(width, height, src, radius, max_buf);
    grayscale_erode(width, height, max_buf, radius, tmp_b);
    for i in 0..width.saturating_mul(height) {
        let top_hat = src[i].saturating_sub(tmp_a[i]);
        let black_hat = tmp_b[i].saturating_sub(src[i]);
        dst[i] = active(top_hat.max(black_hat) >= threshold);
    }
}

fn erode_bool(width: usize, height: usize, src: &[u8], radius: usize, dst: &mut [u8]) {
    let k = radius as isize;
    for y in 0..height {
        for x in 0..width {
            let mut keep = true;
            'outer: for dy in -k..=k {
                let yy = y as isize + dy;
                if yy < 0 || yy >= height as isize {
                    continue;
                }
                let yy = yy as usize;
                let row = yy * width;
                for dx in -k..=k {
                    let xx = x as isize + dx;
                    if xx < 0 || xx >= width as isize {
                        continue;
                    }
                    let xx = xx as usize;
                    if src[row + xx] == 0 {
                        keep = false;
                        break 'outer;
                    }
                }
            }
            dst[y * width + x] = active(keep);
        }
    }
}

fn dilate_bool(width: usize, height: usize, src: &[u8], radius: usize, dst: &mut [u8]) {
    let k = radius as isize;
    for y in 0..height {
        for x in 0..width {
            let mut keep = false;
            'outer: for dy in -k..=k {
                let yy = y as isize + dy;
                if yy < 0 || yy >= height as isize {
                    continue;
                }
                let yy = yy as usize;
                let row = yy * width;
                for dx in -k..=k {
                    let xx = x as isize + dx;
                    if xx < 0 || xx >= width as isize {
                        continue;
                    }
                    let xx = xx as usize;
                    if src[row + xx] != 0 {
                        keep = true;
                        break 'outer;
                    }
                }
            }
            dst[y * width + x] = active(keep);
        }
    }
}

fn close_bool(
    width: usize,
    height: usize,
    src: &[u8],
    radius: usize,
    tmp: &mut [u8],
    dst: &mut [u8],
) {
    dilate_bool(width, height, src, radius, tmp);
    erode_bool(width, height, tmp, radius, dst);
}

fn open_bool(
    width: usize,
    height: usize,
    src: &[u8],
    radius: usize,
    tmp: &mut [u8],
    dst: &mut [u8],
) {
    erode_bool(width, height, src, radius, tmp);
    dilate_bool(width, height, tmp, radius, dst);
}

fn cell_active_bright16(
    width: usize,
    height: usize,
    src: &[u8],
    cell_w: usize,
    cell_h: usize,
    min_range: u8,
    dst: &mut Vec<u8>,
) {
    let cols = width.div_ceil(cell_w);
    let rows = height.div_ceil(cell_h);
    dst.clear();
    dst.resize(cols.saturating_mul(rows), 0);
    for cy in 0..rows {
        let y0 = cy * cell_h;
        let y1 = (y0 + cell_h).min(height);
        for cx in 0..cols {
            let x0 = cx * cell_w;
            let x1 = (x0 + cell_w).min(width);
            let mut lo = u8::MAX;
            let mut hi = u8::MIN;
            let mut sum = 0u32;
            let mut count = 0u32;
            for y in y0..y1 {
                for x in x0..x1 {
                    let value = src[y * width + x];
                    lo = lo.min(value);
                    hi = hi.max(value);
                    sum += u32::from(value);
                    count += 1;
                }
            }
            let mean = if count == 0 { 0 } else { (sum / count) as u8 };
            let mut bright8 = 0u16;
            for y in y0..y1 {
                for x in x0..x1 {
                    if src[y * width + x] > mean.saturating_add(8) {
                        bright8 += 1;
                    }
                }
            }
            dst[cy * cols + cx] = active(hi.saturating_sub(lo) >= min_range && bright8 >= 16);
        }
    }
}

fn grayscale_erode(width: usize, height: usize, src: &[u8], radius: usize, dst: &mut [u8]) {
    let k = radius as isize;
    for y in 0..height {
        for x in 0..width {
            let mut lo = u8::MAX;
            for dy in -k..=k {
                let yy = y as isize + dy;
                if yy < 0 || yy >= height as isize {
                    continue;
                }
                let row = yy as usize * width;
                for dx in -k..=k {
                    let xx = x as isize + dx;
                    if xx < 0 || xx >= width as isize {
                        continue;
                    }
                    lo = lo.min(src[row + xx as usize]);
                }
            }
            dst[y * width + x] = lo;
        }
    }
}

fn grayscale_dilate(width: usize, height: usize, src: &[u8], radius: usize, dst: &mut [u8]) {
    let k = radius as isize;
    for y in 0..height {
        for x in 0..width {
            let mut hi = u8::MIN;
            for dy in -k..=k {
                let yy = y as isize + dy;
                if yy < 0 || yy >= height as isize {
                    continue;
                }
                let row = yy as usize * width;
                for dx in -k..=k {
                    let xx = x as isize + dx;
                    if xx < 0 || xx >= width as isize {
                        continue;
                    }
                    hi = hi.max(src[row + xx as usize]);
                }
            }
            dst[y * width + x] = hi;
        }
    }
}

fn expand_cells(
    width: usize,
    height: usize,
    cell_w: usize,
    cell_h: usize,
    active_cells: &[u8],
    dst: &mut [u8],
) {
    dst.fill(0);
    let cols = width.div_ceil(cell_w);
    let rows = height.div_ceil(cell_h);
    for cy in 0..rows {
        for cx in 0..cols {
            if active_cells[cy * cols + cx] == 0 {
                continue;
            }
            let y0 = cy * cell_h;
            let y1 = (y0 + cell_h).min(height);
            let x0 = cx * cell_w;
            let x1 = (x0 + cell_w).min(width);
            for y in y0..y1 {
                dst[y * width + x0..y * width + x1].fill(255);
            }
        }
    }
}

fn pixel_edge_mask(width: usize, height: usize, src: &[u8], delta: u8, dst: &mut [u8]) {
    dst.fill(0);
    if width > 1 {
        for y in 0..height {
            let row = y * width;
            for x in 0..width - 1 {
                let a = i16::from(src[row + x]);
                let b = i16::from(src[row + x + 1]);
                if (a - b).unsigned_abs() >= u16::from(delta) {
                    dst[row + x] = 255;
                    dst[row + x + 1] = 255;
                }
            }
        }
    }
    if height > 1 {
        for y in 0..height - 1 {
            let row = y * width;
            let next_row = row + width;
            for x in 0..width {
                let a = i16::from(src[row + x]);
                let b = i16::from(src[next_row + x]);
                if (a - b).unsigned_abs() >= u16::from(delta) {
                    dst[row + x] = 255;
                    dst[next_row + x] = 255;
                }
            }
        }
    }
}

fn pixel_axis_edge_masks(
    width: usize,
    height: usize,
    src: &[u8],
    delta: u8,
    h_dst: &mut [u8],
    v_dst: &mut [u8],
) {
    h_dst.fill(0);
    v_dst.fill(0);
    if width > 1 {
        for y in 0..height {
            let row = y * width;
            for x in 0..width - 1 {
                let a = i16::from(src[row + x]);
                let b = i16::from(src[row + x + 1]);
                if (a - b).unsigned_abs() >= u16::from(delta) {
                    h_dst[row + x] = 255;
                    h_dst[row + x + 1] = 255;
                }
            }
        }
    }
    if height > 1 {
        for y in 0..height - 1 {
            let row = y * width;
            let next_row = row + width;
            for x in 0..width {
                let a = i16::from(src[row + x]);
                let b = i16::from(src[next_row + x]);
                if (a - b).unsigned_abs() >= u16::from(delta) {
                    v_dst[row + x] = 255;
                    v_dst[next_row + x] = 255;
                }
            }
        }
    }
}
