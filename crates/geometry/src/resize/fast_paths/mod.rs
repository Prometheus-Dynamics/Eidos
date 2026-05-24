use super::*;

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

pub(crate) fn resize_area_half_fast(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> Option<(EidosResult<()>, CvBackendKind)> {
    if bpp != 1
        || src_width != dst_width.saturating_mul(2)
        || src_height != dst_height.saturating_mul(2)
    {
        return None;
    }

    let mut result = Ok(());
    let mut backend = CvBackendKind::ScalarSpecialized;
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let (Some(row0), Some(row1)) = (src_rows.row(dy * 2), src_rows.row(dy * 2 + 1)) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "area resize source row is outside frame data",
            });
            return;
        };
        let src0 = row0.data();
        let src1 = row1.data();
        let dst = dst_row.data();
        if src0.len() < src_width || src1.len() < src_width || dst.len() < dst_width {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "area resize row is shorter than visible width",
            });
            return;
        }
        let row_backend = resize_area_half_row_u8(
            &src0[..src_width],
            &src1[..src_width],
            &mut dst[..dst_width],
        );
        backend = strongest_backend(backend, row_backend);
    });
    Some((result, backend))
}

pub(crate) fn resize_nearest_integer_downscale_fast(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> Option<(EidosResult<()>, CvBackendKind)> {
    if !matches!(bpp, 1 | 3 | 4) || dst_width == 0 || dst_height == 0 {
        return None;
    }
    let factor_x = src_width / dst_width;
    let factor_y = src_height / dst_height;
    if factor_x < 2
        || factor_y < 2
        || src_width != dst_width.saturating_mul(factor_x)
        || src_height != dst_height.saturating_mul(factor_y)
    {
        return None;
    }

    let mut result = Ok(());
    let mut backend = CvBackendKind::ScalarSpecialized;
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src_rows.row(dy * factor_y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "nearest integer downscale source row is outside frame data",
            });
            return;
        };
        let src = src_row.data();
        let dst = dst_row.data();
        let needed_src = src_width.saturating_mul(bpp);
        let needed_dst = dst_width.saturating_mul(bpp);
        if src.len() < needed_src || dst.len() < needed_dst {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "nearest integer downscale row is shorter than visible width",
            });
            return;
        }
        let row_backend =
            resize_nearest_integer_row(&src[..needed_src], &mut dst[..needed_dst], factor_x, bpp);
        backend = strongest_backend(backend, row_backend);
    });
    Some((result, backend))
}

fn resize_nearest_half_row_u8(src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    let (written, vector_backend) = vector_resize_nearest_half_row_u8(src, dst);
    if written == dst.len() {
        return vector_backend;
    }
    resize_nearest_half_row_u8_scalar(&src[written * 2..], &mut dst[written..]);
    if written == 0 {
        CvBackendKind::ScalarSpecialized
    } else {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            return CvBackendKind::Neon;
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        {
            return CvBackendKind::X86Sse2;
        }
        #[allow(unreachable_code)]
        CvBackendKind::ScalarSpecialized
    }
}

fn resize_area_half_row_u8(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> CvBackendKind {
    let (written, vector_backend) = vector_resize_area_half_row_u8(row0, row1, dst);
    if written == dst.len() {
        return vector_backend;
    }
    resize_area_half_row_u8_scalar(
        &row0[written * 2..],
        &row1[written * 2..],
        &mut dst[written..],
    );
    if written == 0 {
        CvBackendKind::ScalarSpecialized
    } else {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            return CvBackendKind::Neon;
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        {
            return CvBackendKind::X86Sse2;
        }
        #[allow(unreachable_code)]
        CvBackendKind::ScalarSpecialized
    }
}

fn resize_nearest_half_row_packed4(src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    let (written_pixels, vector_backend) = vector_resize_nearest_half_row_packed4(src, dst);
    if written_pixels * 4 == dst.len() {
        return vector_backend;
    }
    resize_nearest_half_row_packed4_scalar(
        &src[written_pixels * 8..],
        &mut dst[written_pixels * 4..],
    );
    if written_pixels == 0 {
        CvBackendKind::ScalarSpecialized
    } else {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            return CvBackendKind::Neon;
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        {
            return CvBackendKind::X86Sse2;
        }
        #[allow(unreachable_code)]
        CvBackendKind::ScalarSpecialized
    }
}

fn resize_nearest_half_row_rgb3(src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    let (written_pixels, vector_backend) = vector_resize_nearest_half_row_rgb3(src, dst);
    if written_pixels * 3 == dst.len() {
        return vector_backend;
    }
    resize_nearest_half_row_rgb3_scalar(&src[written_pixels * 6..], &mut dst[written_pixels * 3..]);
    if written_pixels == 0 {
        CvBackendKind::ScalarSpecialized
    } else {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            return CvBackendKind::Neon;
        }
        #[allow(unreachable_code)]
        CvBackendKind::ScalarSpecialized
    }
}

fn vector_resize_area_half_row_u8(
    _row0: &[u8],
    _row1: &[u8],
    _dst: &mut [u8],
) -> (usize, CvBackendKind) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return (
            neon::resize_area_half_row_u8(_row0, _row1, _dst),
            CvBackendKind::Neon,
        );
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        return (
            x86::resize_area_half_row_u8(_row0, _row1, _dst),
            CvBackendKind::X86Sse2,
        );
    }
    #[allow(unreachable_code)]
    (0, CvBackendKind::ScalarSpecialized)
}

fn vector_resize_nearest_half_row_u8(_src: &[u8], _dst: &mut [u8]) -> (usize, CvBackendKind) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return (
            neon::resize_nearest_half_row_u8(_src, _dst),
            CvBackendKind::Neon,
        );
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        return (
            x86::resize_nearest_half_row_u8(_src, _dst),
            CvBackendKind::X86Sse2,
        );
    }
    #[allow(unreachable_code)]
    (0, CvBackendKind::ScalarSpecialized)
}

fn vector_resize_nearest_half_row_packed4(_src: &[u8], _dst: &mut [u8]) -> (usize, CvBackendKind) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return (
            neon::resize_nearest_half_row_packed4(_src, _dst),
            CvBackendKind::Neon,
        );
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        return (
            x86::resize_nearest_half_row_packed4(_src, _dst),
            CvBackendKind::X86Sse2,
        );
    }
    #[allow(unreachable_code)]
    (0, CvBackendKind::ScalarSpecialized)
}

fn vector_resize_nearest_half_row_rgb3(_src: &[u8], _dst: &mut [u8]) -> (usize, CvBackendKind) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return (
            neon::resize_nearest_half_row_rgb3(_src, _dst),
            CvBackendKind::Neon,
        );
    }
    #[allow(unreachable_code)]
    (0, CvBackendKind::ScalarSpecialized)
}

fn resize_nearest_half_row_u8_scalar(src: &[u8], dst: &mut [u8]) {
    for (dx, out) in dst.iter_mut().enumerate() {
        *out = src[dx * 2];
    }
}

fn resize_nearest_integer_row(
    src: &[u8],
    dst: &mut [u8],
    factor_x: usize,
    bpp: usize,
) -> CvBackendKind {
    if factor_x == 2 {
        return match bpp {
            1 => resize_nearest_half_row_u8(src, dst),
            3 => resize_nearest_half_row_rgb3(src, dst),
            4 => resize_nearest_half_row_packed4(src, dst),
            _ => CvBackendKind::ScalarSpecialized,
        };
    }
    resize_nearest_integer_row_scalar(src, dst, factor_x, bpp);
    CvBackendKind::ScalarSpecialized
}

fn resize_nearest_integer_row_scalar(src: &[u8], dst: &mut [u8], factor_x: usize, bpp: usize) {
    match bpp {
        1 => {
            for (dx, out) in dst.iter_mut().enumerate() {
                *out = src[dx * factor_x];
            }
        }
        3 => {
            for (dx, out) in dst.chunks_exact_mut(3).enumerate() {
                let start = dx * factor_x * 3;
                out.copy_from_slice(&src[start..start + 3]);
            }
        }
        4 => {
            for (dx, out) in dst.chunks_exact_mut(4).enumerate() {
                let start = dx * factor_x * 4;
                out.copy_from_slice(&src[start..start + 4]);
            }
        }
        _ => {}
    }
}

fn resize_area_half_row_u8_scalar(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    for (dx, out) in dst.iter_mut().enumerate() {
        let sx = dx * 2;
        let sum = u16::from(row0[sx])
            + u16::from(row0[sx + 1])
            + u16::from(row1[sx])
            + u16::from(row1[sx + 1]);
        *out = ((sum + 2) >> 2) as u8;
    }
}

fn resize_nearest_half_row_rgb3_scalar(src: &[u8], dst: &mut [u8]) {
    for dx in 0..dst.len() / 3 {
        let src_offset = dx * 6;
        let dst_offset = dx * 3;
        dst[dst_offset] = src[src_offset];
        dst[dst_offset + 1] = src[src_offset + 1];
        dst[dst_offset + 2] = src[src_offset + 2];
    }
}

fn resize_nearest_half_row_packed4_scalar(src: &[u8], dst: &mut [u8]) {
    for (dx, out) in dst.chunks_exact_mut(4).enumerate() {
        let start = dx * 8;
        out.copy_from_slice(&src[start..start + 4]);
    }
}

fn strongest_backend(current: CvBackendKind, next: CvBackendKind) -> CvBackendKind {
    match (current, next) {
        (CvBackendKind::Neon, _) | (_, CvBackendKind::Neon) => CvBackendKind::Neon,
        (CvBackendKind::X86Sse2, _) | (_, CvBackendKind::X86Sse2) => CvBackendKind::X86Sse2,
        _ => next,
    }
}
