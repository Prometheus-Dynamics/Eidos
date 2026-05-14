mod color_math;
mod mask_rows;
mod packed_rows;
mod stats_rows;

pub(crate) use color_math::{encoded_hsv_to_rgb, encoded_lab_to_rgb8, rgb_to_encoded_hsv};
pub use color_math::{
    hsv_to_rgb, lab_to_rgb8, rgb_to_hsl, rgb_to_hsv, rgb_to_ycbcr, rgb8_to_lab, rgb8_to_luma,
    ycbcr_to_rgb,
};
pub(crate) use mask_rows::{color_matches, mask_nv12_rows, mask_rows, mask_yuyv_rows};
pub(crate) use packed_rows::{
    adjust_rows, channel_swap_rows, hsv_to_rgb_rows, lab_to_rgb_rows, luma_rows, rgb_to_hsv_rows,
    rgb_to_lab_rows, rgb_to_ycbcr_rows, validate_luma_dst, ycbcr_to_rgb_rows,
};
pub(crate) use stats_rows::{
    histogram_rows, joint_histogram_quantized_rows, joint_histogram_rows, percentile_rows,
    stats_rows,
};

pub(crate) fn rgb_to_encoded_lab(rgb: crate::Rgb8) -> crate::Rgb8 {
    let (lab_f, xyz, encode) = color_math::rgb_to_encoded_lab_fixed_tables();
    color_math::rgb_to_encoded_lab_fixed_with_tables(rgb, lab_f, xyz, encode)
}
