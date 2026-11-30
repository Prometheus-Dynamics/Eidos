//! NV12, NV21, YUYV and UYVY to packed RGB/BGR, OpenCV's
//! `COLOR_YUV2RGB_NV12` family generalized over matrix and range.
//!
//! Chroma is shared by each 2x2 block (4:2:0) or horizontal pair (4:2:2)
//! without interpolation, as in OpenCV. The arithmetic is OpenCV's 20-bit
//! fixed point: `y = max(Y - 16, 0) * CY` for limited range (`Y << 20` for
//! full range), then `(y + C * (U|V - 128) + 2^19) >> 20`, saturated.
//! BT.601 limited range uses OpenCV's own coefficients (bit-exact with
//! `cv::cvtColor`); the other matrix/range pairs, which OpenCV does not
//! offer for these layouts, use the same arithmetic with coefficients from
//! the standard's Kr/Kb, rounded to 20 bits.

use super::*;
use crate::{YuvMatrix, YuvRange, YuvToRgbArgs, YuvToRgbConfig, YuvToRgbFrame};
use eidos_core::FrameLeaseCompat as _;

mod vector;

const SHIFT: u32 = 20;
const ROUND: i32 = 1 << (SHIFT - 1);

/// 20-bit fixed-point YUV to RGB coefficients.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct YuvCoefficients {
    y_offset: i32,
    cy: i32,
    cvr: i32,
    cvg: i32,
    cug: i32,
    cub: i32,
}

impl YuvCoefficients {
    pub(crate) const fn new(config: YuvToRgbConfig) -> Self {
        let (cvr, cvg, cug, cub) = match (config.matrix, config.range) {
            // OpenCV's ITUR_BT_601_* constants.
            (YuvMatrix::Bt601, YuvRange::Limited) => (1_673_527, -852_492, -409_993, 2_116_026),
            (YuvMatrix::Bt601, YuvRange::Full) => (1_470_104, -748_826, -360_853, 1_858_077),
            (YuvMatrix::Bt709, YuvRange::Limited) => (1_879_825, -558_796, -223_607, 2_215_014),
            (YuvMatrix::Bt709, YuvRange::Full) => (1_651_297, -490_864, -196_424, 1_945_738),
        };
        let (y_offset, cy) = match config.range {
            YuvRange::Limited => (16, 1_220_542),
            YuvRange::Full => (0, 1 << SHIFT),
        };
        Self {
            y_offset,
            cy,
            cvr,
            cvg,
            cug,
            cub,
        }
    }

    #[inline(always)]
    pub(crate) fn rgb(self, y: u8, u: u8, v: u8) -> [u8; 3] {
        let y = (i32::from(y) - self.y_offset).max(0) * self.cy;
        let u = i32::from(u) - 128;
        let v = i32::from(v) - 128;
        let channel = |chroma: i32| ((y + chroma + ROUND) >> SHIFT).clamp(0, 255) as u8;
        [
            channel(self.cvr * v),
            channel(self.cvg * v + self.cug * u),
            channel(self.cub * u),
        ]
    }
}

/// How a source frame stores its samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum YuvLayout {
    /// Y plane plus interleaved chroma at half height; `u_first` for NV12.
    SemiPlanar { u_first: bool },
    /// Two pixels in four bytes; the byte offsets of Y0, U, Y1 and V.
    Packed {
        y0: usize,
        u: usize,
        y1: usize,
        v: usize,
    },
}

impl YuvLayout {
    fn of(fourcc: FourCc) -> Option<Self> {
        match fourcc {
            FourCc::NV12 => Some(Self::SemiPlanar { u_first: true }),
            FourCc::NV21 => Some(Self::SemiPlanar { u_first: false }),
            FourCc::YUYV => Some(Self::Packed {
                y0: 0,
                u: 1,
                y1: 2,
                v: 3,
            }),
            FourCc::UYVY => Some(Self::Packed {
                y0: 1,
                u: 0,
                y1: 3,
                v: 2,
            }),
            _ => None,
        }
    }
}

const YUV_FORMATS: [(FourCc, u8); 4] = [
    (FourCc::NV12, 1),
    (FourCc::NV21, 1),
    (FourCc::YUYV, 2),
    (FourCc::UYVY, 2),
];

static YUV_TO_RGB_PATHS: [CvPathDeclaration; 24] = format_pair_paths(
    CvOperationId::ColorYuvToRgb,
    CvPathKind::Converted,
    &YUV_FORMATS,
    &PACKED_COLOR_FORMATS,
);

impl YuvToRgbFrame {
    pub fn new() -> Self {
        Self {
            metrics: CvMetricsState::new(CvOperationId::ColorYuvToRgb),
        }
    }

    pub fn apply(&mut self, args: YuvToRgbArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        measure_color(&mut self.metrics, &input, output_format, None, || {
            convert_yuv(args)
        })
    }
}

impl Default for YuvToRgbFrame {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    YuvToRgbFrame,
    CvOperationId::ColorYuvToRgb,
    paths = &YUV_TO_RGB_PATHS
);

fn convert_yuv(args: YuvToRgbArgs<'_>) -> EidosResult<CvRun> {
    let input = args.src.descriptor();
    let layout = YuvLayout::of(input.fourcc).ok_or(EidosError::UnsupportedFormat {
        fourcc: input.fourcc,
    })?;
    validate_same_dimensions_ref(args.src, &*args.dst)?;
    validate_host_readable_layout_ref(args.src)?;
    validate_no_alias_if_required_ref(args.src, args.dst)?;
    let dst_channels = match validate_writable(args.dst)?.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.dst.descriptor().fourcc,
            });
        }
    };
    let width = input.width as usize;
    let coefficients = YuvCoefficients::new(args.config);
    let first = args.src.visible_rows(0)?;
    let chroma = match layout {
        YuvLayout::SemiPlanar { .. } => Some(args.src.visible_rows(1)?),
        YuvLayout::Packed { .. } => None,
    };
    // The vector rows on backends that split channels natively (AVX2, NEON,
    // RVV); SSE2 and the portable lanes keep the scalar rows.
    let vector_lanes = crate::rows::packed_lanes(false);
    let bpp = dst_channels.bytes_per_pixel();
    // The vector rows' first pixels, noted on the backend that ran them.
    let vector_start = |row: vector::YuvRow<'_>, dst: &mut [u8]| -> usize {
        if !vector_lanes {
            return 0;
        }
        let (done, backend) = vector::yuv_row(coefficients, dst_channels, width, row, dst);
        if let Some(backend) = backend {
            eidos_frame::backend_tally::note(backend, done);
        }
        done
    };
    let (rows, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut(args.dst, 0, |y, dst_row| {
                let missing = || EidosError::InvalidFrameDescriptor {
                    reason: "YUV conversion source row is outside frame data",
                };
                let src_row = first.row(y).ok_or_else(missing)?.data();
                match (layout, &chroma) {
                    (YuvLayout::SemiPlanar { u_first }, Some(chroma)) => {
                        let chroma_row = chroma.row(y / 2).ok_or_else(missing)?.data();
                        let row = vector::YuvRow::SemiPlanar {
                            luma: src_row,
                            chroma: chroma_row,
                            u_first,
                        };
                        let done = vector_start(row, dst_row);
                        semi_planar_row(
                            coefficients,
                            dst_channels,
                            width - done,
                            &src_row[done..],
                            &chroma_row[done..],
                            u_first,
                            &mut dst_row[done * bpp..],
                        );
                        eidos_frame::backend_tally::note(
                            CvBackendKind::ScalarSpecialized,
                            width - done,
                        );
                    }
                    (YuvLayout::Packed { y0, u, y1, v }, _) => {
                        let row = vector::YuvRow::Packed {
                            src: src_row,
                            luma_even: y0 % 2 == 0,
                            u_first: u < v,
                        };
                        let done = vector_start(row, dst_row);
                        packed_row(
                            coefficients,
                            dst_channels,
                            width - done,
                            &src_row[done * 2..],
                            [y0, u, y1, v],
                            &mut dst_row[done * bpp..],
                        );
                        eidos_frame::backend_tally::note(
                            CvBackendKind::ScalarSpecialized,
                            width - done,
                        );
                    }
                    (YuvLayout::SemiPlanar { .. }, None) => return Err(missing()),
                }
                Ok(())
            })
        });
    let run = color_run(
        CvPathKind::Converted,
        backend,
        frame_pixels(&input),
        match layout {
            YuvLayout::SemiPlanar { .. } => 1,
            YuvLayout::Packed { .. } => 2,
        },
        dst_channels.bytes_per_pixel(),
    );
    Ok(eidos_frame::row_execution::ExecutionSummary::from(rows?).on(run))
}

#[inline(always)]
fn store(channels: PackedChannels, dst: &mut [u8], [r, g, b]: [u8; 3]) {
    match channels {
        PackedChannels::Rgb => dst[..3].copy_from_slice(&[r, g, b]),
        PackedChannels::Bgr => dst[..3].copy_from_slice(&[b, g, r]),
        PackedChannels::Rgba => dst[..4].copy_from_slice(&[r, g, b, u8::MAX]),
        PackedChannels::Bgra => dst[..4].copy_from_slice(&[b, g, r, u8::MAX]),
    }
}

fn semi_planar_row(
    coefficients: YuvCoefficients,
    channels: PackedChannels,
    width: usize,
    luma: &[u8],
    chroma: &[u8],
    u_first: bool,
    dst: &mut [u8],
) {
    let (u_at, v_at) = if u_first { (0, 1) } else { (1, 0) };
    let bpp = channels.bytes_per_pixel();
    for (x, (pixel, &y)) in dst.chunks_exact_mut(bpp).zip(luma).take(width).enumerate() {
        let pair = (x / 2) * 2;
        let u = chroma.get(pair + u_at).copied().unwrap_or(128);
        let v = chroma.get(pair + v_at).copied().unwrap_or(128);
        store(channels, pixel, coefficients.rgb(y, u, v));
    }
}

fn packed_row(
    coefficients: YuvCoefficients,
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    [y0, u, y1, v]: [usize; 4],
    dst: &mut [u8],
) {
    let bpp = channels.bytes_per_pixel();
    for (x, pixel) in dst.chunks_exact_mut(bpp).take(width).enumerate() {
        let base = (x / 2) * 4;
        let at = |offset: usize, fallback: u8| src.get(base + offset).copied().unwrap_or(fallback);
        let y = at(if x % 2 == 0 { y0 } else { y1 }, 0);
        store(channels, pixel, coefficients.rgb(y, at(u, 128), at(v, 128)));
    }
}
