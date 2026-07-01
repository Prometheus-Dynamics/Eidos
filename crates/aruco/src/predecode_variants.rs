use crate::{
    ArucoDetections, ArucoQuad, ArucoQuads, predecode_grid_pregate_enabled,
    predecode_point_pregate_enabled, predecode_quad_grid_pregate_passes,
    predecode_quad_point_pregate_passes,
};
use eidos_core::FrameLease;
use eidos_frame::{LumaPolicy, luma_source};
use eidos_geometry::{
    lerp_point_i_ratio, module_shape_point_quad_i, point_i_add_sub, point_i_distance_x100,
    point_quad_i_bounds as quad_bbox, point_quad_i_center_x4, point_quad_i_from_bounds,
    point_quad_i_key_packed, point_quad_i_near_center_x4, point_quad_i_passes_basic_filters,
    point_quad_i_within_frame_slop, scale_point_quad_i_about_center, translate_point_quad_i,
};

use crate::runtime_env::{predecode_cap_output_variants, predecode_max_attempt_variants};

#[derive(Clone, Copy)]
pub(crate) struct LiveBaseExtraPregateConfig {
    pub(crate) min_delta: i16,
    pub(crate) min_range: i16,
    pub(crate) point_exact: bool,
    pub(crate) point_max_hamming: i16,
    pub(crate) enabled: bool,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn filter_predecode_quads_by_grid_pregate(
    frame: &FrameLease,
    quads: &ArucoQuads,
    min_delta: i16,
    min_range: i16,
    point_exact: bool,
    point_max_hamming: i16,
    dictionary_key_bits16: &[u64; 1024],
    dictionary_min_hamming16: &[u8; 65536],
    dst: &mut ArucoQuads,
) -> Result<(), Box<dyn std::error::Error>> {
    dst.items.clear();
    if (!predecode_grid_pregate_enabled(min_delta, min_range)
        && !predecode_point_pregate_enabled(point_exact, point_max_hamming))
        || quads.items.is_empty()
    {
        dst.items.extend(quads.items.iter().copied());
        return Ok(());
    }

    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(data) = rows.contiguous_data() else {
        dst.items.extend(quads.items.iter().copied());
        return Ok(());
    };
    let width = rows.width();
    let height = rows.len();
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        dst.items.extend(quads.items.iter().copied());
        return Ok(());
    }

    dst.items.reserve(quads.items.len());
    let grid_enabled = predecode_grid_pregate_enabled(min_delta, min_range);
    for quad in quads.items.iter().copied() {
        let passes = if grid_enabled {
            predecode_quad_grid_pregate_passes(
                data,
                width,
                height,
                quad,
                min_delta,
                min_range,
                point_exact,
                point_max_hamming,
                dictionary_key_bits16,
                dictionary_min_hamming16,
            )
        } else {
            predecode_quad_point_pregate_passes(
                data,
                width,
                height,
                quad,
                point_exact,
                point_max_hamming,
                dictionary_key_bits16,
                dictionary_min_hamming16,
            )
        };
        if passes {
            dst.items.push(quad);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_predecode_quad_variants_with_scratch(
    src: &ArucoQuads,
    width: usize,
    height: usize,
    skip_detections: Option<&ArucoDetections>,
    skip_center_dist_px: f32,
    scales_x100: &[i32],
    all_side_offsets: &[i32],
    pair_side_offsets: &[i32],
    single_side_offsets: &[i32],
    scaled_single_side_scales_x100: &[i32],
    scaled_single_side_offsets: &[i32],
    translate_offsets: &[i32],
    scaled_translate_scales_x100: &[i32],
    scaled_translate_offsets: &[i32],
    bbox_rect_variants: bool,
    bbox_square_scales_x100: &[i32],
    parallelogram_corner_variants: bool,
    corner_offsets: &[i32],
    module_shape_variants: bool,
    module_shape_scales_x100: &[i32],
    module_shape_aspects_x100: &[i32],
    module_shape_skews_x100: &[i32],
    module_shape_yskews_x100: &[i32],
    split_quad_variants: bool,
    split_segments: &[i32],
    split_segments_by_aspect: bool,
    split_min_aspect_x100: i32,
    split_scales_x100: &[i32],
    split_extra_scales_x100: &[i32],
    split_extra_scale_segments: &[i32],
    split_translate_offsets: &[i32],
    split_translate_base: bool,
    split_translate_scaled: bool,
    max_variants: usize,
    max_output_per_source: usize,
    max_attempts_per_source: usize,
    include_base: bool,
    pregate: Option<VariantPregate<'_>>,
    dst: &mut ArucoQuads,
    skip_centers: &mut Vec<(i32, i32)>,
    seen: &mut std::collections::HashSet<u128>,
) {
    let max_variants = max_variants.max(1);
    let cap_output_variants = predecode_cap_output_variants(pregate.is_some());
    let max_attempted_variants = if cap_output_variants {
        predecode_max_attempt_variants(max_variants.saturating_mul(16).max(max_variants))
            .max(max_variants)
    } else {
        max_variants
    };
    dst.items.clear();
    build_skip_detection_centers_x4_into(skip_detections, skip_centers);
    seen.clear();
    if predecode_seed_source_keys_enabled() && !include_base {
        seen.extend(
            src.items
                .iter()
                .map(|quad| point_quad_i_key_packed(quad.corners)),
        );
    }
    let variants_per_quad = usize::from(include_base)
        .saturating_add(scales_x100.len())
        .saturating_add(all_side_offsets.len())
        .saturating_add(pair_side_offsets.len().saturating_mul(2))
        .saturating_add(single_side_offsets.len().saturating_mul(4))
        .saturating_add(
            translate_offsets
                .len()
                .saturating_add(1)
                .pow(2)
                .saturating_sub(1),
        )
        .saturating_add(
            scaled_translate_scales_x100
                .len()
                .saturating_mul(scaled_translate_offsets.len().saturating_add(1).pow(2)),
        )
        .saturating_add(
            scaled_single_side_scales_x100
                .len()
                .saturating_mul(scaled_single_side_offsets.len())
                .saturating_mul(4),
        )
        .saturating_add(usize::from(bbox_rect_variants))
        .saturating_add(bbox_square_scales_x100.len())
        .saturating_add(usize::from(parallelogram_corner_variants).saturating_mul(4))
        .saturating_add(corner_offsets.len().saturating_mul(32))
        .saturating_add(
            usize::from(module_shape_variants).saturating_mul(
                module_shape_scales_x100
                    .len()
                    .saturating_mul(module_shape_aspects_x100.len())
                    .saturating_mul(module_shape_skews_x100.len())
                    .saturating_mul(module_shape_yskews_x100.len()),
            ),
        )
        .saturating_add(
            usize::from(split_quad_variants).saturating_mul(
                split_segments
                    .iter()
                    .filter(|segments| **segments >= 2)
                    .map(|segments| *segments as usize)
                    .sum::<usize>()
                    .saturating_mul(
                        split_scales_x100
                            .len()
                            .saturating_add(split_extra_scales_x100.len())
                            .max(1),
                    )
                    .saturating_mul(split_translate_offsets.len().saturating_add(1).pow(2)),
            ),
        );
    dst.items.reserve(
        src.items
            .len()
            .saturating_mul(variants_per_quad)
            .min(max_variants),
    );
    seen.reserve(
        src.items
            .len()
            .saturating_mul(variants_per_quad)
            .min(max_variants),
    );
    let mut push_ctx = VariantPushContext {
        width,
        height,
        max_variants,
        produced_variants: 0,
        max_attempted_variants,
        attempted_variants: 0,
        cap_output_variants,
        source_start_produced: 0,
        source_start_attempted: 0,
        max_output_per_source,
        max_attempts_per_source,
        seen,
        skip_centers: skip_centers.as_slice(),
        skip_dist_x4: if skip_center_dist_px > 0.0 {
            (skip_center_dist_px * 4.0).round() as i64
        } else {
            0
        },
        skip_dist_x4_2: if skip_center_dist_px > 0.0 {
            let dist = (skip_center_dist_px * 4.0).round() as i64;
            dist.saturating_mul(dist)
        } else {
            0
        },
        pregate,
    };
    for quad in src.items.iter().copied() {
        push_ctx.source_start_produced = push_ctx.produced_variants;
        push_ctx.source_start_attempted = push_ctx.attempted_variants;
        let source_near_skip_center = point_quad_i_near_center_x4(
            quad.corners,
            push_ctx.skip_centers,
            push_ctx.skip_dist_x4_2,
        );
        let allow_split_for_skipped_source = source_near_skip_center
            && split_quad_variants
            && split_quad_variant_eligible(quad, split_min_aspect_x100);
        if source_near_skip_center && !allow_split_for_skipped_source {
            continue;
        }
        if include_base {
            push_unique_quad_variant_with_ctx(dst, quad, &mut push_ctx);
        }
        if variant_source_exhausted(&push_ctx) {
            continue;
        }
        if !source_near_skip_center && bbox_rect_variants {
            push_bbox_rect_quad_variant(dst, quad, &mut push_ctx);
        }
        if variant_source_exhausted(&push_ctx) {
            continue;
        }
        if !source_near_skip_center {
            for scale_x100 in bbox_square_scales_x100.iter().copied() {
                push_bbox_square_quad_variant(dst, quad, scale_x100, &mut push_ctx);
                if variant_source_exhausted(&push_ctx) {
                    break;
                }
            }
        }
        if variant_source_exhausted(&push_ctx) {
            continue;
        }
        if !source_near_skip_center && parallelogram_corner_variants {
            push_parallelogram_corner_variants(dst, quad, &mut push_ctx);
        }
        if variant_source_exhausted(&push_ctx) {
            continue;
        }
        if !source_near_skip_center && !corner_offsets.is_empty() {
            push_corner_offset_variants(dst, quad, corner_offsets, &mut push_ctx);
        }
        if variant_source_exhausted(&push_ctx) {
            continue;
        }
        if !source_near_skip_center && module_shape_variants {
            push_module_shape_variants(
                dst,
                quad,
                module_shape_scales_x100,
                module_shape_aspects_x100,
                module_shape_skews_x100,
                module_shape_yskews_x100,
                &mut push_ctx,
            );
        }
        if variant_source_exhausted(&push_ctx) {
            continue;
        }
        if !source_near_skip_center && !translate_offsets.is_empty() {
            push_translated_variants(dst, quad, translate_offsets, false, &mut push_ctx);
        }
        if variant_source_exhausted(&push_ctx) {
            continue;
        }
        if !source_near_skip_center
            && !scaled_translate_scales_x100.is_empty()
            && !scaled_translate_offsets.is_empty()
        {
            push_scaled_translated_variants(
                dst,
                quad,
                scaled_translate_scales_x100,
                scaled_translate_offsets,
                &mut push_ctx,
            );
        }
        if variant_source_exhausted(&push_ctx) {
            continue;
        }
        if split_quad_variants {
            push_split_quad_variants(
                dst,
                quad,
                split_segments,
                split_segments_by_aspect,
                split_min_aspect_x100,
                split_scales_x100,
                split_extra_scales_x100,
                split_extra_scale_segments,
                split_translate_offsets,
                split_translate_base,
                split_translate_scaled,
                &mut push_ctx,
            );
        }
        if variant_source_exhausted(&push_ctx) {
            continue;
        }
        if !source_near_skip_center {
            push_predecode_side_adjustment_variants(
                dst,
                quad,
                scales_x100,
                all_side_offsets,
                pair_side_offsets,
                single_side_offsets,
                scaled_single_side_scales_x100,
                scaled_single_side_offsets,
                &mut push_ctx,
            );
        }
        if variant_push_exhausted(&push_ctx) {
            break;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn push_predecode_side_adjustment_variants(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    scales_x100: &[i32],
    all_side_offsets: &[i32],
    pair_side_offsets: &[i32],
    single_side_offsets: &[i32],
    scaled_single_side_scales_x100: &[i32],
    scaled_single_side_offsets: &[i32],
    push_ctx: &mut VariantPushContext<'_>,
) {
    for scale_x100 in scales_x100.iter().copied() {
        push_unique_quad_variant_with_ctx(
            dst,
            ArucoQuad {
                corners: scale_point_quad_i_about_center(quad.corners, scale_x100 as f32 / 100.0),
            },
            push_ctx,
        );
        if variant_source_exhausted(push_ctx) {
            return;
        }
    }
    for offset in all_side_offsets.iter().copied() {
        push_side_offset_quad_variant_with_ctx(dst, quad, [offset; 4], push_ctx);
        if variant_source_exhausted(push_ctx) {
            return;
        }
    }
    for offset in pair_side_offsets.iter().copied() {
        push_side_offset_quad_variant_with_ctx(dst, quad, [offset, 0, offset, 0], push_ctx);
        push_side_offset_quad_variant_with_ctx(dst, quad, [0, offset, 0, offset], push_ctx);
        if variant_source_exhausted(push_ctx) {
            return;
        }
    }
    for side in 0..4 {
        for offset in single_side_offsets.iter().copied() {
            let mut offsets = [0i32; 4];
            offsets[side] = offset;
            push_side_offset_quad_variant_with_ctx(dst, quad, offsets, push_ctx);
            if variant_source_exhausted(push_ctx) {
                return;
            }
        }
    }
    for scale_x100 in scaled_single_side_scales_x100.iter().copied() {
        let scaled = ArucoQuad {
            corners: scale_point_quad_i_about_center(quad.corners, scale_x100 as f32 / 100.0),
        };
        for side in 0..4 {
            for offset in scaled_single_side_offsets.iter().copied() {
                let mut offsets = [0i32; 4];
                offsets[side] = offset;
                push_side_offset_quad_variant_with_ctx(dst, scaled, offsets, push_ctx);
                if variant_source_exhausted(push_ctx) {
                    return;
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_predecode_quad_variants_with_frame_pregate(
    frame: &FrameLease,
    src: &ArucoQuads,
    width: usize,
    height: usize,
    skip_detections: Option<&ArucoDetections>,
    skip_center_dist_px: f32,
    scales_x100: &[i32],
    all_side_offsets: &[i32],
    pair_side_offsets: &[i32],
    single_side_offsets: &[i32],
    scaled_single_side_scales_x100: &[i32],
    scaled_single_side_offsets: &[i32],
    translate_offsets: &[i32],
    scaled_translate_scales_x100: &[i32],
    scaled_translate_offsets: &[i32],
    bbox_rect_variants: bool,
    bbox_square_scales_x100: &[i32],
    parallelogram_corner_variants: bool,
    corner_offsets: &[i32],
    module_shape_variants: bool,
    module_shape_scales_x100: &[i32],
    module_shape_aspects_x100: &[i32],
    module_shape_skews_x100: &[i32],
    module_shape_yskews_x100: &[i32],
    split_quad_variants: bool,
    split_segments: &[i32],
    split_segments_by_aspect: bool,
    split_min_aspect_x100: i32,
    split_scales_x100: &[i32],
    split_extra_scales_x100: &[i32],
    split_extra_scale_segments: &[i32],
    split_translate_offsets: &[i32],
    split_translate_base: bool,
    split_translate_scaled: bool,
    max_variants: usize,
    max_output_per_source: usize,
    max_attempts_per_source: usize,
    include_base: bool,
    pregate_min_delta: i16,
    pregate_min_range: i16,
    pregate_point_exact: bool,
    pregate_point_max_hamming: i16,
    dictionary_key_bits16: &[u64; 1024],
    dictionary_min_hamming16: &[u8; 65536],
    dst: &mut ArucoQuads,
    skip_centers: &mut Vec<(i32, i32)>,
    seen: &mut std::collections::HashSet<u128>,
) -> Result<bool, Box<dyn std::error::Error>> {
    if predecode_grid_pregate_enabled(pregate_min_delta, pregate_min_range)
        || predecode_point_pregate_enabled(pregate_point_exact, pregate_point_max_hamming)
    {
        let source = luma_source(frame, LumaPolicy::PreferNative)?;
        let rows = source.rows()?;
        if let Some(data) = rows.contiguous_data() {
            let image_width = rows.width();
            let image_height = rows.len();
            if image_width > 0
                && image_height > 0
                && data.len() >= image_width.saturating_mul(image_height)
            {
                build_predecode_quad_variants_with_scratch(
                    src,
                    width,
                    height,
                    skip_detections,
                    skip_center_dist_px,
                    scales_x100,
                    all_side_offsets,
                    pair_side_offsets,
                    single_side_offsets,
                    scaled_single_side_scales_x100,
                    scaled_single_side_offsets,
                    translate_offsets,
                    scaled_translate_scales_x100,
                    scaled_translate_offsets,
                    bbox_rect_variants,
                    bbox_square_scales_x100,
                    parallelogram_corner_variants,
                    corner_offsets,
                    module_shape_variants,
                    module_shape_scales_x100,
                    module_shape_aspects_x100,
                    module_shape_skews_x100,
                    module_shape_yskews_x100,
                    split_quad_variants,
                    split_segments,
                    split_segments_by_aspect,
                    split_min_aspect_x100,
                    split_scales_x100,
                    split_extra_scales_x100,
                    split_extra_scale_segments,
                    split_translate_offsets,
                    split_translate_base,
                    split_translate_scaled,
                    max_variants,
                    max_output_per_source,
                    max_attempts_per_source,
                    include_base,
                    Some(VariantPregate {
                        data,
                        width: image_width,
                        height: image_height,
                        min_delta: pregate_min_delta,
                        min_range: pregate_min_range,
                        point_exact: pregate_point_exact,
                        point_max_hamming: pregate_point_max_hamming,
                        dictionary_key_bits16,
                        dictionary_min_hamming16,
                    }),
                    dst,
                    skip_centers,
                    seen,
                );
                return Ok(true);
            }
        }
    }

    build_predecode_quad_variants_with_scratch(
        src,
        width,
        height,
        skip_detections,
        skip_center_dist_px,
        scales_x100,
        all_side_offsets,
        pair_side_offsets,
        single_side_offsets,
        scaled_single_side_scales_x100,
        scaled_single_side_offsets,
        translate_offsets,
        scaled_translate_scales_x100,
        scaled_translate_offsets,
        bbox_rect_variants,
        bbox_square_scales_x100,
        parallelogram_corner_variants,
        corner_offsets,
        module_shape_variants,
        module_shape_scales_x100,
        module_shape_aspects_x100,
        module_shape_skews_x100,
        module_shape_yskews_x100,
        split_quad_variants,
        split_segments,
        split_segments_by_aspect,
        split_min_aspect_x100,
        split_scales_x100,
        split_extra_scales_x100,
        split_extra_scale_segments,
        split_translate_offsets,
        split_translate_base,
        split_translate_scaled,
        max_variants,
        max_output_per_source,
        max_attempts_per_source,
        include_base,
        None,
        dst,
        skip_centers,
        seen,
    );
    Ok(false)
}

pub(crate) struct VariantPushContext<'a> {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) max_variants: usize,
    pub(crate) produced_variants: usize,
    pub(crate) max_attempted_variants: usize,
    pub(crate) attempted_variants: usize,
    pub(crate) cap_output_variants: bool,
    pub(crate) source_start_produced: usize,
    pub(crate) source_start_attempted: usize,
    pub(crate) max_output_per_source: usize,
    pub(crate) max_attempts_per_source: usize,
    pub(crate) seen: &'a mut std::collections::HashSet<u128>,
    pub(crate) skip_centers: &'a [(i32, i32)],
    pub(crate) skip_dist_x4: i64,
    pub(crate) skip_dist_x4_2: i64,
    pub(crate) pregate: Option<VariantPregate<'a>>,
}

#[derive(Clone, Copy)]
pub(crate) struct VariantPregate<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) min_delta: i16,
    pub(crate) min_range: i16,
    pub(crate) point_exact: bool,
    pub(crate) point_max_hamming: i16,
    pub(crate) dictionary_key_bits16: &'a [u64; 1024],
    pub(crate) dictionary_min_hamming16: &'a [u8; 65536],
}

#[inline(always)]
pub(crate) fn variant_push_exhausted(push_ctx: &VariantPushContext<'_>) -> bool {
    push_ctx.produced_variants >= push_ctx.max_variants
        || (push_ctx.cap_output_variants
            && push_ctx.attempted_variants >= push_ctx.max_attempted_variants)
}

#[inline(always)]
pub(crate) fn variant_source_exhausted(push_ctx: &VariantPushContext<'_>) -> bool {
    (push_ctx.max_output_per_source > 0
        && push_ctx
            .produced_variants
            .saturating_sub(push_ctx.source_start_produced)
            >= push_ctx.max_output_per_source)
        || (push_ctx.max_attempts_per_source > 0
            && push_ctx
                .attempted_variants
                .saturating_sub(push_ctx.source_start_attempted)
                >= push_ctx.max_attempts_per_source)
        || variant_push_exhausted(push_ctx)
}

pub(crate) fn push_translated_variants(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    offsets: &[i32],
    include_original: bool,
    push_ctx: &mut VariantPushContext<'_>,
) {
    if include_original {
        push_unique_quad_variant_with_ctx(dst, quad, push_ctx);
    }
    if offsets.is_empty() {
        return;
    }
    for dx in offsets.iter().copied().chain(std::iter::once(0)) {
        for dy in offsets.iter().copied().chain(std::iter::once(0)) {
            if dx == 0 && dy == 0 {
                continue;
            }
            push_unique_quad_variant_with_ctx(
                dst,
                ArucoQuad {
                    corners: translate_point_quad_i(quad.corners, dx, dy),
                },
                push_ctx,
            );
        }
    }
}

pub(crate) fn push_scaled_translated_variants(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    scales_x100: &[i32],
    offsets: &[i32],
    push_ctx: &mut VariantPushContext<'_>,
) {
    for scale_x100 in scales_x100.iter().copied() {
        if scale_x100 <= 0 {
            continue;
        }
        let scaled = ArucoQuad {
            corners: scale_point_quad_i_about_center(quad.corners, scale_x100 as f32 / 100.0),
        };
        push_translated_variants(dst, scaled, offsets, scale_x100 != 100, push_ctx);
        if variant_push_exhausted(push_ctx) {
            return;
        }
    }
}

pub(crate) fn push_parallelogram_corner_variants(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    push_ctx: &mut VariantPushContext<'_>,
) {
    let c = quad.corners;
    let candidates = [
        [point_i_add_sub(c[1], c[3], c[2]), c[1], c[2], c[3]],
        [c[0], point_i_add_sub(c[0], c[2], c[3]), c[2], c[3]],
        [c[0], c[1], point_i_add_sub(c[1], c[3], c[0]), c[3]],
        [c[0], c[1], c[2], point_i_add_sub(c[0], c[2], c[1])],
    ];
    for corners in candidates {
        push_unique_quad_variant_with_ctx(dst, ArucoQuad { corners }, push_ctx);
    }
}

pub(crate) fn push_corner_offset_variants(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    corner_offsets: &[i32],
    push_ctx: &mut VariantPushContext<'_>,
) {
    for offset in corner_offsets.iter().map(|value| value.abs()) {
        if offset == 0 {
            continue;
        }
        let deltas = [
            (-offset, 0),
            (offset, 0),
            (0, -offset),
            (0, offset),
            (-offset, -offset),
            (offset, -offset),
            (-offset, offset),
            (offset, offset),
        ];
        for corner in 0..4 {
            for (dx, dy) in deltas {
                let mut candidate = quad;
                candidate.corners[corner].x = candidate.corners[corner].x.saturating_add(dx);
                candidate.corners[corner].y = candidate.corners[corner].y.saturating_add(dy);
                push_unique_quad_variant_with_ctx(dst, candidate, push_ctx);
            }
        }
    }
}

pub(crate) fn push_module_shape_variants(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    scales_x100: &[i32],
    aspects_x100: &[i32],
    skews_x100: &[i32],
    yskews_x100: &[i32],
    push_ctx: &mut VariantPushContext<'_>,
) {
    if scales_x100.is_empty()
        || aspects_x100.is_empty()
        || skews_x100.is_empty()
        || yskews_x100.is_empty()
    {
        return;
    }
    for scale_x100 in scales_x100.iter().copied() {
        for aspect_x100 in aspects_x100.iter().copied() {
            for skew_x100 in skews_x100.iter().copied() {
                for yskew_x100 in yskews_x100.iter().copied() {
                    if variant_push_exhausted(push_ctx) {
                        return;
                    }
                    let Some(corners) = module_shape_point_quad_i(
                        quad.corners,
                        scale_x100,
                        aspect_x100,
                        skew_x100,
                        yskew_x100,
                    ) else {
                        continue;
                    };
                    push_unique_quad_variant_with_ctx(dst, ArucoQuad { corners }, push_ctx);
                }
            }
        }
    }
}

pub(crate) fn push_bbox_rect_quad_variant(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    push_ctx: &mut VariantPushContext<'_>,
) {
    let (min_x, min_y, max_x, max_y) = quad_bbox(quad.corners);
    if max_x.saturating_sub(min_x) < 4 || max_y.saturating_sub(min_y) < 4 {
        return;
    }
    push_unique_quad_variant_with_ctx(
        dst,
        ArucoQuad {
            corners: point_quad_i_from_bounds(min_x, min_y, max_x, max_y),
        },
        push_ctx,
    );
}

pub(crate) fn push_bbox_square_quad_variant(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    scale_x100: i32,
    push_ctx: &mut VariantPushContext<'_>,
) {
    if scale_x100 <= 0 {
        return;
    }
    let (min_x, min_y, max_x, max_y) = quad_bbox(quad.corners);
    let bbox_w = max_x.saturating_sub(min_x);
    let bbox_h = max_y.saturating_sub(min_y);
    let side = bbox_w
        .max(bbox_h)
        .saturating_mul(scale_x100)
        .saturating_add(50)
        / 100;
    if side < 4 {
        return;
    }
    let center_x = (min_x + max_x) as f32 * 0.5;
    let center_y = (min_y + max_y) as f32 * 0.5;
    let half = side as f32 * 0.5;
    let square_min_x = (center_x - half).round() as i32;
    let square_max_x = (center_x + half).round() as i32;
    let square_min_y = (center_y - half).round() as i32;
    let square_max_y = (center_y + half).round() as i32;
    push_unique_quad_variant_with_ctx(
        dst,
        ArucoQuad {
            corners: point_quad_i_from_bounds(
                square_min_x,
                square_min_y,
                square_max_x,
                square_max_y,
            ),
        },
        push_ctx,
    );
}

pub(crate) fn push_side_offset_quad_variant_with_ctx(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    offsets: [i32; 4],
    push_ctx: &mut VariantPushContext<'_>,
) {
    if let Some(candidate) = quad_from_side_offsets(quad, offsets, push_ctx.width, push_ctx.height)
    {
        push_unique_quad_variant_with_ctx(dst, candidate, push_ctx);
    }
}

pub(crate) fn push_unique_quad_variant_with_ctx(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    push_ctx: &mut VariantPushContext<'_>,
) {
    if variant_source_exhausted(push_ctx)
        || !point_quad_i_passes_basic_filters(quad.corners)
        || !point_quad_i_within_frame_slop(quad.corners, push_ctx.width, push_ctx.height, 8)
    {
        return;
    }
    if point_quad_i_near_center_x4(quad.corners, push_ctx.skip_centers, push_ctx.skip_dist_x4_2) {
        return;
    }
    let key = point_quad_i_key_packed(quad.corners);
    if !push_ctx.seen.insert(key) {
        return;
    }
    if push_ctx.cap_output_variants {
        push_ctx.attempted_variants += 1;
    } else {
        push_ctx.produced_variants += 1;
    }
    if let Some(pregate) = push_ctx.pregate
        && !predecode_quad_grid_pregate_passes(
            pregate.data,
            pregate.width,
            pregate.height,
            quad,
            pregate.min_delta,
            pregate.min_range,
            pregate.point_exact,
            pregate.point_max_hamming,
            pregate.dictionary_key_bits16,
            pregate.dictionary_min_hamming16,
        )
    {
        return;
    }
    if push_ctx.cap_output_variants {
        push_ctx.produced_variants += 1;
    }
    dst.items.push(quad);
}

pub(crate) fn push_unique_quad_variant(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    width: usize,
    height: usize,
    max_variants: usize,
) {
    if dst.items.len() >= max_variants
        || !point_quad_i_passes_basic_filters(quad.corners)
        || !point_quad_i_within_frame_slop(quad.corners, width, height, 8)
        || dst
            .items
            .iter()
            .any(|existing| existing.corners == quad.corners)
    {
        return;
    }
    dst.items.push(quad);
}

pub(crate) fn quad_from_side_offsets(
    quad: ArucoQuad,
    offsets: [i32; 4],
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    let mut scratch = eidos_contour::PointQuadSideOffsetCleanScratch::default();
    eidos_contour::PointQuadSideOffsetCleaner::new(eidos_contour::PointQuadSideOffsetCleanConfig {
        frame_slop: 8,
    })
    .find(
        eidos_contour::PointQuadSideOffsetCleanArgs {
            corners: quad.corners,
            offsets,
            frame_width: width,
            frame_height: height,
        },
        &mut scratch,
    )
    .corners
    .map(|corners| ArucoQuad { corners })
}

pub(crate) fn build_skip_detection_centers_x4_into(
    detections: Option<&ArucoDetections>,
    centers: &mut Vec<(i32, i32)>,
) {
    centers.clear();
    let Some(detections) = detections else {
        return;
    };
    centers.reserve(detections.items.len());
    for detection in &detections.items {
        if detection.hamming_distance == 0 {
            centers.push(point_quad_i_center_x4(detection.quad.corners));
        }
    }
}

pub(crate) fn split_quad_variant_eligible(quad: ArucoQuad, min_aspect_x100: i32) -> bool {
    let c = quad.corners;
    let edge01 = point_i_distance_x100(c[0], c[1]);
    let edge12 = point_i_distance_x100(c[1], c[2]);
    let edge23 = point_i_distance_x100(c[2], c[3]);
    let edge30 = point_i_distance_x100(c[3], c[0]);
    let axis_u = edge01.saturating_add(edge23);
    let axis_v = edge12.saturating_add(edge30);
    let short_axis = axis_u.min(axis_v).max(1);
    let long_axis = axis_u.max(axis_v);
    long_axis.saturating_mul(100) >= short_axis.saturating_mul(i64::from(min_aspect_x100.max(0)))
}

pub(crate) fn push_split_quad_variants(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    split_segments: &[i32],
    split_segments_by_aspect: bool,
    min_aspect_x100: i32,
    split_scales_x100: &[i32],
    split_extra_scales_x100: &[i32],
    split_extra_scale_segments: &[i32],
    split_translate_offsets: &[i32],
    split_translate_base: bool,
    split_translate_scaled: bool,
    push_ctx: &mut VariantPushContext<'_>,
) {
    let c = quad.corners;
    let edge01 = point_i_distance_x100(c[0], c[1]);
    let edge12 = point_i_distance_x100(c[1], c[2]);
    let edge23 = point_i_distance_x100(c[2], c[3]);
    let edge30 = point_i_distance_x100(c[3], c[0]);
    let axis_u = edge01.saturating_add(edge23);
    let axis_v = edge12.saturating_add(edge30);
    let short_axis = axis_u.min(axis_v).max(1);
    let long_axis = axis_u.max(axis_v);
    let aspect_x100 = long_axis.saturating_mul(100) / short_axis;
    if aspect_x100 < i64::from(min_aspect_x100.max(0)) {
        return;
    }
    let split_u = axis_u >= axis_v;
    for segments in split_segments.iter().copied() {
        if !(2..=8).contains(&segments) {
            continue;
        }
        if split_segments_by_aspect && !split_segment_count_matches_aspect(aspect_x100, segments) {
            continue;
        }
        for segment in 0..segments {
            let a_num = segment;
            let b_num = segment + 1;
            let candidate = if split_u {
                let top0 = lerp_point_i_ratio(c[0], c[1], a_num, segments);
                let top1 = lerp_point_i_ratio(c[0], c[1], b_num, segments);
                let bottom1 = lerp_point_i_ratio(c[3], c[2], b_num, segments);
                let bottom0 = lerp_point_i_ratio(c[3], c[2], a_num, segments);
                ArucoQuad {
                    corners: [top0, top1, bottom1, bottom0],
                }
            } else {
                let left0 = lerp_point_i_ratio(c[0], c[3], a_num, segments);
                let right0 = lerp_point_i_ratio(c[1], c[2], a_num, segments);
                let right1 = lerp_point_i_ratio(c[1], c[2], b_num, segments);
                let left1 = lerp_point_i_ratio(c[0], c[3], b_num, segments);
                ArucoQuad {
                    corners: [left0, right0, right1, left1],
                }
            };
            if split_candidate_safely_near_skip_center(candidate, split_translate_offsets, push_ctx)
            {
                continue;
            }
            let include_extra_scales = split_extra_scale_segments.contains(&segments);
            if split_scales_x100.is_empty()
                && (!include_extra_scales || split_extra_scales_x100.is_empty())
            {
                push_translated_variants(dst, candidate, split_translate_offsets, true, push_ctx);
            } else {
                for scale_x100 in split_scales_x100.iter().copied().chain(
                    split_extra_scales_x100
                        .iter()
                        .copied()
                        .filter(|_| include_extra_scales),
                ) {
                    if scale_x100 <= 0 {
                        continue;
                    }
                    let scaled = if scale_x100 == 100 {
                        candidate
                    } else {
                        ArucoQuad {
                            corners: scale_point_quad_i_about_center(
                                candidate.corners,
                                scale_x100 as f32 / 100.0,
                            ),
                        }
                    };
                    let translate_offsets = if (scale_x100 == 100 && split_translate_base)
                        || (scale_x100 != 100 && split_translate_scaled)
                    {
                        split_translate_offsets
                    } else {
                        &[]
                    };
                    push_translated_variants(dst, scaled, translate_offsets, true, push_ctx);
                }
            }
        }
    }
}

pub(crate) fn split_candidate_safely_near_skip_center(
    candidate: ArucoQuad,
    split_translate_offsets: &[i32],
    push_ctx: &VariantPushContext<'_>,
) -> bool {
    if push_ctx.skip_dist_x4 <= 0 || push_ctx.skip_centers.is_empty() {
        return false;
    }
    let max_translate = split_translate_offsets
        .iter()
        .map(|offset| offset.unsigned_abs() as i64)
        .max()
        .unwrap_or(0);
    let translate_margin_x4 = max_translate.saturating_mul(6);
    let safe_dist_x4 = push_ctx.skip_dist_x4.saturating_sub(translate_margin_x4);
    if safe_dist_x4 <= 0 {
        return false;
    }
    point_quad_i_near_center_x4(
        candidate.corners,
        push_ctx.skip_centers,
        safe_dist_x4.saturating_mul(safe_dist_x4),
    )
}

#[inline(always)]
pub(crate) fn split_segment_count_matches_aspect(aspect_x100: i64, segments: i32) -> bool {
    match segments {
        2 => aspect_x100 <= 360,
        3 => (220..=470).contains(&aspect_x100),
        4 => (220..=590).contains(&aspect_x100),
        5 => aspect_x100 >= 220,
        _ => true,
    }
}

fn predecode_seed_source_keys_enabled() -> bool {
    std::env::var_os("FASTEDGE_PREDECODE_SEED_SOURCE_KEYS").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}
