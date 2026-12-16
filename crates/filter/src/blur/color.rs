//! Colour output of the box, Gaussian, median and bilateral filters for
//! packed RGB, BGR, RGBA and BGRA frames.
//!
//! Box, Gaussian and median blurs filter each channel on its own, as OpenCV
//! does: the channels are split into retained R8 planes, each plane runs the
//! luma route (and its vector and Rayon rows) of the same filter, and the
//! results are interleaved back. The bilateral filter weighs every channel by
//! one colour distance, the L1 sum of the colour channels' differences (as
//! OpenCV's 3-channel `bilateralFilter`), so it runs its own packed rows.

use crate::{
    BilateralConfig, BilateralFilter, BilateralSpatialSupport, BorderMode, BoxBlur, ColorFrameArgs,
    EidosResult, FrameToFrameArgs, GaussianBlur, LumaFrame, MedianBlur,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EidosError, FourCc, FrameLease, FrameRef};
use eidos_frame::{
    FrameFormatClass, validate_no_alias_if_required_ref, validate_same_dimensions_ref,
    validate_writable,
};
use eidos_sampling::border_coord;

/// Retained R8 planes of the per-channel route, one source and one
/// destination plane per channel.
#[derive(Default)]
pub(crate) struct ColorChannelPlanes {
    src: Vec<FrameLease>,
    dst: Vec<LumaFrame>,
}

impl ColorChannelPlanes {
    fn ensure(&mut self, channels: usize, width: u32, height: u32) -> EidosResult<()> {
        let fits = |frame: &FrameLease| {
            let descriptor = frame.descriptor();
            descriptor.width == width && descriptor.height == height
        };
        if self.src.len() != channels || !self.src.iter().all(fits) {
            self.src.clear();
            for _ in 0..channels {
                self.src
                    .push(eidos_frame::allocate(FourCc::R8, width, height)?);
            }
        }
        if self.dst.len() != channels || !self.dst.iter().all(|frame| fits(frame.as_frame())) {
            self.dst.clear();
            for _ in 0..channels {
                self.dst
                    .push(LumaFrame::try_from_frame(eidos_frame::allocate(
                        FourCc::R8,
                        width,
                        height,
                    )?)?);
            }
        }
        Ok(())
    }
}

/// Bytes per pixel of a packed 8-bit colour frame with alpha or without.
fn packed_channels(fourcc: FourCc) -> EidosResult<usize> {
    match FrameFormatClass::from_fourcc(fourcc) {
        FrameFormatClass::PackedColor(channels) => Ok(channels.bytes_per_pixel()),
        _ => Err(EidosError::UnsupportedFormat { fourcc }),
    }
}

/// Checks a colour filter's frames: a packed colour source and a writable
/// destination of the same format and size. Returns the channel count.
fn validate_color_args(args: &mut ColorFrameArgs<'_>) -> EidosResult<usize> {
    let src_format = args.src.descriptor().fourcc;
    let dst_format = args.dst.descriptor().fourcc;
    let channels = packed_channels(src_format)?;
    if dst_format != src_format {
        return Err(EidosError::UnsupportedFormat { fourcc: dst_format });
    }
    validate_same_dimensions_ref(args.src, &*args.dst)?;
    validate_no_alias_if_required_ref(args.src, args.dst)?;
    validate_writable(args.dst)?;
    Ok(channels)
}

/// Runs `filter` on each channel of `args.src` and interleaves the filtered
/// planes into `args.dst`.
fn apply_per_channel(
    planes: &mut ColorChannelPlanes,
    mut args: ColorFrameArgs<'_>,
    mut filter: impl FnMut(&FrameLease, &mut LumaFrame) -> EidosResult<()>,
) -> EidosResult<()> {
    let channels = validate_color_args(&mut args)?;
    let descriptor = args.src.descriptor();
    let (width, height) = (descriptor.width, descriptor.height);
    planes.ensure(channels, width, height)?;
    let width = width as usize;
    let src_rows = args.src.visible_rows(0)?;
    for (channel, (plane_src, plane_dst)) in planes.src.iter_mut().zip(&mut planes.dst).enumerate()
    {
        let mut result = Ok(());
        plane_src
            .visible_rows_mut(0)?
            .for_each_row_mut(|y, mut row| {
                let Some(src_row) = src_rows.row(y) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "colour filter source row is outside frame data",
                    });
                    return;
                };
                let src_row = &src_row.data()[..width * channels];
                for (dst, pixel) in row.data()[..width]
                    .iter_mut()
                    .zip(src_row.chunks_exact(channels))
                {
                    *dst = pixel[channel];
                }
            });
        result?;
        filter(plane_src, plane_dst)?;
    }
    for (channel, plane) in planes.dst.iter().enumerate() {
        let plane_rows = plane.as_frame().visible_rows(0)?;
        let mut result = Ok(());
        args.dst
            .visible_rows_mut(0)?
            .for_each_row_mut(|y, mut row| {
                let Some(plane_row) = plane_rows.row(y) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "colour filter plane row is outside frame data",
                    });
                    return;
                };
                for (pixel, value) in row.data()[..width * channels]
                    .chunks_exact_mut(channels)
                    .zip(&plane_row.data()[..width])
                {
                    pixel[channel] = *value;
                }
            });
        result?;
    }
    Ok(())
}

macro_rules! per_channel_color_filter {
    ($filter:ty) => {
        impl $filter {
            /// Filters each channel of a packed RGB, BGR, RGBA or BGRA frame
            /// into a destination of the same format, as OpenCV filters a
            /// multi-channel image. Every channel runs this filter's luma
            /// route.
            pub fn apply_color(&mut self, args: ColorFrameArgs<'_>) -> EidosResult<()> {
                let mut planes = core::mem::take(&mut self.color_planes);
                let result = apply_per_channel(&mut planes, args, |src, dst| {
                    self.apply(FrameToFrameArgs {
                        src: src.into(),
                        dst,
                    })
                });
                self.color_planes = planes;
                result
            }
        }
    };
}

per_channel_color_filter!(BoxBlur);
per_channel_color_filter!(GaussianBlur);
per_channel_color_filter!(MedianBlur);

impl BilateralFilter {
    /// Bilateral filter of a packed RGB, BGR, RGBA or BGRA frame into a
    /// destination of the same format. As OpenCV's colour
    /// `bilateralFilter`, a neighbour's range weight comes from the L1 sum of
    /// its R, G and B differences to the centre, and that one weight averages
    /// every channel (alpha included).
    pub fn apply_color(&mut self, mut args: ColorFrameArgs<'_>) -> EidosResult<()> {
        let channels = validate_color_args(&mut args)?;
        crate::blur::baseline::validate_positive_sigma(
            self.config.spatial_sigma,
            "bilateral spatial sigma",
        )?;
        crate::blur::baseline::validate_positive_sigma(
            self.config.range_sigma,
            "bilateral range sigma",
        )?;
        let mut taps = core::mem::take(&mut self.color_taps);
        let mut range_weights = core::mem::take(&mut self.color_range_weights);
        let result = bilateral_color_rows(
            self.config,
            channels,
            args.src,
            args.dst,
            &mut taps,
            &mut range_weights,
        );
        self.color_taps = taps;
        self.color_range_weights = range_weights;
        result
    }
}

/// One window tap of the colour bilateral filter: its offset and spatial
/// weight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct BilateralColorTap {
    dx: i32,
    dy: i32,
    weight: f32,
}

fn bilateral_color_rows(
    config: BilateralConfig,
    channels: usize,
    src: FrameRef<'_>,
    dst: &mut FrameLease,
    taps: &mut Vec<BilateralColorTap>,
    range_weights: &mut Vec<f32>,
) -> EidosResult<()> {
    let radius = config.radius as i32;
    let spatial_coeff = -0.5 / (config.spatial_sigma * config.spatial_sigma);
    let range_coeff = -0.5 / (config.range_sigma * config.range_sigma);
    taps.clear();
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let distance2 = dx * dx + dy * dy;
            if config.spatial_support == BilateralSpatialSupport::Disc
                && distance2 > radius * radius
            {
                continue;
            }
            taps.push(BilateralColorTap {
                dx,
                dy,
                weight: (distance2 as f32 * spatial_coeff).exp(),
            });
        }
    }
    range_weights.clear();
    range_weights.extend((0..3 * 256).map(|d| ((d * d) as f32 * range_coeff).exp()));

    let descriptor = src.descriptor();
    let (width, height) = (descriptor.width as usize, descriptor.height as usize);
    let constant = match config.border {
        BorderMode::Constant(value) => Some(value),
        _ => None,
    };
    let src_rows = src.visible_rows(0)?;
    let colour = channels.min(3);
    let mut result = Ok(());
    dst.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        for (x, out) in row.data()[..width * channels]
            .chunks_exact_mut(channels)
            .enumerate()
        {
            let Some(center) = load_pixel(&src_rows, x, y, channels) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "bilateral colour source row is outside frame data",
                });
                return;
            };
            let mut sums = [0.0f32; 4];
            let mut weights = 0.0f32;
            for tap in taps.iter() {
                let sample_x = x as i32 + tap.dx;
                let sample_y = y as i32 + tap.dy;
                let pixel = match border_coord(config.border, width, height, sample_x, sample_y) {
                    Some((sx, sy)) => match load_pixel(&src_rows, sx, sy, channels) {
                        Some(pixel) => pixel,
                        None => continue,
                    },
                    None => match constant {
                        Some(value) => [value; 4],
                        None => continue,
                    },
                };
                let distance: usize = (0..colour)
                    .map(|c| pixel[c].abs_diff(center[c]) as usize)
                    .sum();
                let weight = tap.weight * range_weights[distance];
                for c in 0..channels {
                    sums[c] += pixel[c] as f32 * weight;
                }
                weights += weight;
            }
            let inverse = 1.0 / weights.max(f32::EPSILON);
            for c in 0..channels {
                out[c] = (sums[c] * inverse).round().clamp(0.0, 255.0) as u8;
            }
        }
    });
    result
}

/// The `channels` bytes of pixel `(x, y)`, zero-padded to four.
fn load_pixel(
    rows: &eidos_core::VisibleRows<'_>,
    x: usize,
    y: usize,
    channels: usize,
) -> Option<[u8; 4]> {
    let row = rows.row(y)?;
    let mut pixel = [0u8; 4];
    pixel[..channels].copy_from_slice(row.data().get(x * channels..(x + 1) * channels)?);
    Some(pixel)
}
