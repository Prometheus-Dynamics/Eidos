pub(crate) use super::*;
pub(crate) struct NearestResizeKernel {
    pub(crate) format: FourCc,
    pub(crate) path_kind: CvPathKind,
    pub(crate) bytes_per_pixel: u8,
}

macro_rules! nearest_resize_kernels {
    ($(($format:expr, $bpp:expr)),+ $(,)?) => {
        pub(crate) const NEAREST_RESIZE_KERNELS: &[NearestResizeKernel] = &[
            $(
                NearestResizeKernel {
                    format: $format,
                    path_kind: CvPathKind::Native,
                    bytes_per_pixel: $bpp,
                },
            )+
        ];

        pub(crate) const NEAREST_RESIZE_PATHS: &[CvPathDeclaration] = &[
            $(
                resize_path($format, $bpp),
            )+
        ];
    };
}

nearest_resize_kernels! {
    (FourCc::R8, 1),
    (FourCc::GREY, 1),
    (FourCc::RG24, 3),
    (FourCc::RGB3, 3),
    (FourCc::BGR3, 3),
    (FourCc::BG24, 3),
    (FourCc::RGBA, 4),
    (FourCc::BGRA, 4),
}

pub(crate) fn nearest_resize_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static NearestResizeKernel> {
    if input_format != output_format {
        return Err(EidosError::IncompatibleFrames {
            reason: "nearest resize requires matching source and destination formats",
        });
    }
    NEAREST_RESIZE_KERNELS
        .iter()
        .find(|kernel| kernel.format == input_format)
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}

pub(crate) const fn resize_path(fourcc: FourCc, bytes_per_pixel: u8) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::GeometryNearestResize,
        CvPathKind::Native,
        fourcc,
        fourcc,
        bytes_per_pixel,
        bytes_per_pixel,
    )
}
