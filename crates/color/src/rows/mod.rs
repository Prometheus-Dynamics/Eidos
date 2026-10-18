mod color_math;
mod mask_rows;
mod packed_rows;

pub(crate) use color_math::{
    encoded_hls_to_rgb, encoded_hsv_to_rgb, encoded_lab_to_rgb8, encoded_luv_to_rgb,
    rgb_to_encoded_hls, rgb_to_encoded_hsv, rgb_to_encoded_luv, rgb_to_xyz8, xyz8_to_rgb,
};
pub use color_math::{
    hsv_to_rgb, lab_to_rgb8, rgb_to_hsl, rgb_to_hsv, rgb_to_ycbcr, rgb8_to_lab, rgb8_to_luma,
    ycbcr_to_rgb,
};
pub(crate) use mask_rows::{
    LumaRangeSource, color_matches, luma_range_source_row, mask_nv12_rows, mask_rows,
    mask_yuyv_rows,
};
pub(crate) use packed_rows::{
    ChannelSums, PackedAdjustmentPlan, PackedChannelOrderPlan, alpha_premultiply_row,
    alpha_unpremultiply_row, channel_sums_row, channel_swap_row, clear_unmasked_row,
    hls_to_rgb_row, hsv_to_rgb_row, lab_to_rgb_row, lane_backend, luma_lanes, luma_range_mask_row,
    luv_to_rgb_row, or_mask_into_row, or_masks_row, packed_lanes, packed_row_hint, rgb_to_hls_row,
    rgb_to_hsv_row, rgb_to_lab_row, rgb_to_luv_row, rgb_to_xyz_row, rgb_to_ycbcr_row,
    rgb_to_ycbcr_rows, rounded_luma_row, store_rgb, swap_red_blue_in_place_row, validate_luma_dst,
    xyz_to_rgb_row, ycbcr_to_rgb_row, ycbcr_to_rgb_rows, yuyv_luma_range_mask_row,
};
#[cfg(test)]
pub(crate) use packed_rows::{
    lab_lanes, wide_hsv_to_rgb, wide_rgb_to_hsv, wide_rgb_to_ycbcr, wide_ycbcr_to_rgb,
};
pub(crate) fn rgb_to_encoded_lab(rgb: crate::Rgb8) -> crate::Rgb8 {
    let (lab_f, xyz, encode) = color_math::rgb_to_encoded_lab_fixed_tables();
    color_math::rgb_to_encoded_lab_fixed_with_tables(rgb, lab_f, xyz, encode)
}
