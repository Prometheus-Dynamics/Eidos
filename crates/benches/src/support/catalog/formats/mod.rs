use super::*;
pub(crate) const SUPPORT_SUMMARY_FORMATS: &[FourCc] = &[
    FourCc::R8,
    FourCc::GREY,
    FourCc::NV12,
    FourCc::YUYV,
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
    FourCc::RGGB,
    FourCc::BGGR,
    FourCc::GBRG,
    FourCc::GRBG,
];

pub(crate) const EMPTY_FORMATS: &[FourCc] = &[];
pub(crate) const MASK_NATIVE: &[FourCc] = &[FourCc::R8, FourCc::GREY];
pub(crate) const LUMA_FRAME_NATIVE: &[FourCc] = &[FourCc::R8, FourCc::GREY];
pub(crate) const LUMA_NATIVE: &[FourCc] = &[FourCc::R8, FourCc::GREY, FourCc::NV12];
pub(crate) const LUMA_DERIVED: &[FourCc] = &[
    FourCc::YUYV,
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];
pub(crate) const PACKED_NATIVE: &[FourCc] = &[
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];
pub(crate) const ALPHA_NATIVE: &[FourCc] = &[FourCc::RGBA, FourCc::BGRA];
pub(crate) const BAYER_NATIVE: &[FourCc] =
    &[FourCc::RGGB, FourCc::BGGR, FourCc::GBRG, FourCc::GRBG];
pub(crate) const COLOR_PLANAR_COSTLY: &[FourCc] = &[FourCc::NV12, FourCc::YUYV];
/// The YUV layouts `yuv_to_rgb` reads.
pub(crate) const YUV_CONVERTED: &[FourCc] =
    &[FourCc::NV12, FourCc::NV21, FourCc::YUYV, FourCc::UYVY];
pub(crate) const HEATMAP_NATIVE: &[FourCc] = &[FourCc::R8, FourCc::GREY];
pub(crate) const GEOMETRY_NATIVE: &[FourCc] = &[
    FourCc::R8,
    FourCc::GREY,
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];
pub(crate) const DRAW_NATIVE: &[FourCc] = &[
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];
