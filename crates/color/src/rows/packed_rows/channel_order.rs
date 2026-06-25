use super::*;
use eidos_frame::swap_rgb_bgr_packed_row;

pub(crate) fn copy_packed_channel_order_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let plan = PackedColorConversionPlan::new(src_channels, dst_channels);
    if plan.mode == PackedConversionMode::AlphaChange {
        return copy_packed_alpha_change_rows(src_channels, width, src, dst);
    }
    if plan.mode == PackedConversionMode::RgbBgrSwap {
        return copy_packed_rgb_bgr_swap_rows(src_channels, width, src, dst);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        for (src_pixel, dst_pixel) in src_row
            .data()
            .chunks_exact(plan.src_bpp)
            .zip(dst_row.data().chunks_exact_mut(plan.dst_bpp))
            .take(width)
        {
            dst_pixel[plan.dst_offsets.r] = src_pixel[plan.src_offsets.r];
            dst_pixel[plan.dst_offsets.g] = src_pixel[plan.src_offsets.g];
            dst_pixel[plan.dst_offsets.b] = src_pixel[plan.src_offsets.b];
            if let Some(dst_a) = plan.dst_offsets.a {
                dst_pixel[dst_a] = plan
                    .src_offsets
                    .a
                    .map(|src_a| src_pixel[src_a])
                    .unwrap_or(255);
            }
        }
    });
    result
}

fn copy_packed_alpha_change_rows(
    src_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        match src_channels {
            PackedChannels::Rgb => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    dst_pixel[0] = src_pixel[0];
                    dst_pixel[1] = src_pixel[1];
                    dst_pixel[2] = src_pixel[2];
                    dst_pixel[3] = 255;
                }
            }
            PackedChannels::Rgba => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    dst_pixel[0] = src_pixel[0];
                    dst_pixel[1] = src_pixel[1];
                    dst_pixel[2] = src_pixel[2];
                }
            }
            PackedChannels::Bgr => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    dst_pixel[0] = src_pixel[0];
                    dst_pixel[1] = src_pixel[1];
                    dst_pixel[2] = src_pixel[2];
                    dst_pixel[3] = 255;
                }
            }
            PackedChannels::Bgra => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    dst_pixel[0] = src_pixel[0];
                    dst_pixel[1] = src_pixel[1];
                    dst_pixel[2] = src_pixel[2];
                }
            }
        }
    });
    result
}

fn copy_packed_rgb_bgr_swap_rows(
    src_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        match src_channels {
            PackedChannels::Rgb
            | PackedChannels::Bgr
            | PackedChannels::Rgba
            | PackedChannels::Bgra => {
                swap_rgb_bgr_packed_row(src_channels, width, src_row.data(), dst_row.data());
            }
        }
    });
    result
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PackedConversionMode {
    SameLayout,
    AlphaChange,
    RgbBgrSwap,
    MixedLayout,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PackedColorConversionPlan {
    pub(crate) src_bpp: usize,
    pub(crate) dst_bpp: usize,
    pub(crate) src_offsets: RgbaOffsets,
    pub(crate) dst_offsets: RgbaOffsets,
    pub(crate) mode: PackedConversionMode,
}

impl PackedColorConversionPlan {
    pub(crate) fn new(src_channels: PackedChannels, dst_channels: PackedChannels) -> Self {
        let mode = if src_channels == dst_channels {
            PackedConversionMode::SameLayout
        } else if matches!(
            (src_channels, dst_channels),
            (PackedChannels::Rgb, PackedChannels::Rgba)
                | (PackedChannels::Rgba, PackedChannels::Rgb)
                | (PackedChannels::Bgr, PackedChannels::Bgra)
                | (PackedChannels::Bgra, PackedChannels::Bgr)
        ) {
            PackedConversionMode::AlphaChange
        } else if matches!(
            (src_channels, dst_channels),
            (PackedChannels::Rgb, PackedChannels::Bgr)
                | (PackedChannels::Bgr, PackedChannels::Rgb)
                | (PackedChannels::Rgba, PackedChannels::Bgra)
                | (PackedChannels::Bgra, PackedChannels::Rgba)
        ) {
            PackedConversionMode::RgbBgrSwap
        } else {
            PackedConversionMode::MixedLayout
        };
        Self {
            src_bpp: src_channels.bytes_per_pixel(),
            dst_bpp: dst_channels.bytes_per_pixel(),
            src_offsets: rgba_offsets(src_channels),
            dst_offsets: rgba_offsets(dst_channels),
            mode,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RgbaOffsets {
    pub(crate) r: usize,
    pub(crate) g: usize,
    pub(crate) b: usize,
    pub(crate) a: Option<usize>,
}

pub(crate) fn rgba_offsets(channels: PackedChannels) -> RgbaOffsets {
    match channels {
        PackedChannels::Rgb => RgbaOffsets {
            r: 0,
            g: 1,
            b: 2,
            a: None,
        },
        PackedChannels::Bgr => RgbaOffsets {
            r: 2,
            g: 1,
            b: 0,
            a: None,
        },
        PackedChannels::Rgba => RgbaOffsets {
            r: 0,
            g: 1,
            b: 2,
            a: Some(3),
        },
        PackedChannels::Bgra => RgbaOffsets {
            r: 2,
            g: 1,
            b: 0,
            a: Some(3),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_conversion_plan_classifies_layout_modes() {
        let cases = [
            (
                PackedChannels::Rgb,
                PackedChannels::Rgb,
                PackedConversionMode::SameLayout,
            ),
            (
                PackedChannels::Rgb,
                PackedChannels::Rgba,
                PackedConversionMode::AlphaChange,
            ),
            (
                PackedChannels::Bgra,
                PackedChannels::Bgr,
                PackedConversionMode::AlphaChange,
            ),
            (
                PackedChannels::Rgb,
                PackedChannels::Bgr,
                PackedConversionMode::RgbBgrSwap,
            ),
            (
                PackedChannels::Rgba,
                PackedChannels::Bgra,
                PackedConversionMode::RgbBgrSwap,
            ),
            (
                PackedChannels::Rgb,
                PackedChannels::Bgra,
                PackedConversionMode::MixedLayout,
            ),
            (
                PackedChannels::Bgra,
                PackedChannels::Rgb,
                PackedConversionMode::MixedLayout,
            ),
        ];

        for (src, dst, expected) in cases {
            let plan = PackedColorConversionPlan::new(src, dst);
            assert_eq!(plan.src_bpp, src.bytes_per_pixel());
            assert_eq!(plan.dst_bpp, dst.bytes_per_pixel());
            assert_eq!(plan.mode, expected, "{src:?}->{dst:?}");
        }
    }
}
