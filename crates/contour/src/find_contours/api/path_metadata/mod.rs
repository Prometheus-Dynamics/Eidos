use super::*;
pub(crate) struct ContourFinderKernel {
    pub(crate) format: FourCc,
    pub(crate) path_kind: CvPathKind,
}

macro_rules! contour_finder_kernels {
    ($(($format:expr, $reads:expr)),+ $(,)?) => {
        const CONTOUR_FINDER_KERNELS: &[ContourFinderKernel] = &[
            $(
                ContourFinderKernel {
                    format: $format,
                    path_kind: CvPathKind::Native,
                },
            )+
        ];

        pub(crate) const CONTOUR_FINDER_PATHS: &[CvPathDeclaration] = &[
            $(
                contour_path($format, $reads),
            )+
        ];
    };
}

contour_finder_kernels! {
    (FourCc::R8, 1),
    (FourCc::GREY, 1),
}

pub(crate) fn contour_finder_kernel(format: FourCc) -> EidosResult<&'static ContourFinderKernel> {
    CONTOUR_FINDER_KERNELS
        .iter()
        .find(|kernel| kernel.format == format)
        .ok_or(EidosError::UnsupportedFormat { fourcc: format })
}

pub(crate) const fn contour_path(fourcc: FourCc, input_reads_per_pixel: u8) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::ContourFinder,
        CvPathKind::Native,
        fourcc,
        fourcc,
        input_reads_per_pixel,
        0,
    )
    .with_scratch(true)
}
