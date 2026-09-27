#[inline(always)]
pub fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    packed_luma_rgb(pixel[offsets.0], pixel[offsets.1], pixel[offsets.2])
}

pub fn packed_luma_row(channels: PackedChannels, width: usize, src: &[u8], dst: &mut [u8]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::packed_luma_row(channels, width, src, dst) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::packed_luma_row(channels, width, src, dst) {
            return;
        }
    }
    match channels {
        PackedChannels::Rgb => packed_luma_row_layout::<3, 0, 1, 2>(width, src, dst),
        PackedChannels::Bgr => packed_luma_row_layout::<3, 2, 1, 0>(width, src, dst),
        PackedChannels::Rgba => packed_luma_row_layout::<4, 0, 1, 2>(width, src, dst),
        PackedChannels::Bgra => packed_luma_row_layout::<4, 2, 1, 0>(width, src, dst),
    }
}

/// Converts a packed RGB-family row to Rec.601 luma with nearest-integer rounding.
///
/// This is deliberately separate from [`packed_luma_row`], whose truncating
/// policy is part of the existing low-level CV row contract.
pub fn packed_luma_row_rounded(channels: PackedChannels, width: usize, src: &[u8], dst: &mut [u8]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::packed_luma_row_rounded(channels, width, src, dst) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::packed_luma_row_rounded(channels, width, src, dst) {
            return;
        }
    }
    let bytes_per_pixel = channels.bytes_per_pixel();
    let len = width.min(dst.len()).min(src.len() / bytes_per_pixel);
    #[cfg(feature = "simd")]
    let start = if crate::row_kernels::simd::packed_luma_is_preferred() {
        crate::row_kernels::simd::packed_luma_row_rounded(channels, len, src, dst)
    } else {
        0
    };
    #[cfg(not(feature = "simd"))]
    let start = 0usize;
    let src = &src[start * bytes_per_pixel..];
    let dst = &mut dst[start..len];
    match channels {
        PackedChannels::Rgb => packed_luma_row_rounded_layout::<3, 0, 1, 2>(src, dst),
        PackedChannels::Bgr => packed_luma_row_rounded_layout::<3, 2, 1, 0>(src, dst),
        PackedChannels::Rgba => packed_luma_row_rounded_layout::<4, 0, 1, 2>(src, dst),
        PackedChannels::Bgra => packed_luma_row_rounded_layout::<4, 2, 1, 0>(src, dst),
    }
}

#[inline]
fn packed_luma_row_rounded_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    src: &[u8],
    dst: &mut [u8],
) {
    for (pixel, value) in src.chunks_exact(BPP).zip(dst.iter_mut()) {
        *value = packed_luma_rgb_rounded(pixel[R], pixel[G], pixel[B]);
    }
}

pub fn threshold_packed_luma_row(
    channels: PackedChannels,
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    threshold_packed_luma_row_with_backend(channels, level, width, src, dst);
}

/// [`threshold_packed_luma_row`] that also returns the backend that ran.
pub fn threshold_packed_luma_row_with_backend(
    channels: PackedChannels,
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> eidos_core::CvBackendKind {
    let len = width
        .min(dst.len())
        .min(src.len() / channels.bytes_per_pixel());
    if level == 0 {
        dst[..len].fill(255);
        return eidos_core::CvBackendKind::Scalar;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::threshold_packed_luma_row(channels, level, len, src, dst) {
            return eidos_core::CvBackendKind::Neon;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if let Some(backend) = x86::threshold_packed_luma_row(channels, level, len, src, dst) {
            return backend;
        }
    }
    match channels {
        PackedChannels::Rgb => threshold_packed_luma_row_layout::<3, 0, 1, 2>(level, len, src, dst),
        PackedChannels::Bgr => threshold_packed_luma_row_layout::<3, 2, 1, 0>(level, len, src, dst),
        PackedChannels::Rgba => {
            threshold_packed_luma_row_layout::<4, 0, 1, 2>(level, len, src, dst)
        }
        PackedChannels::Bgra => {
            threshold_packed_luma_row_layout::<4, 2, 1, 0>(level, len, src, dst)
        }
    }
    eidos_core::CvBackendKind::ScalarSpecialized
}

pub fn threshold_luma_native_row(level: u8, src: &[u8], dst: &mut [u8]) {
    threshold_luma_native_row_with_backend(level, src, dst);
}

/// [`threshold_luma_native_row`] that also returns the backend that ran.
pub fn threshold_luma_native_row_with_backend(
    level: u8,
    src: &[u8],
    dst: &mut [u8],
) -> eidos_core::CvBackendKind {
    let len = src.len().min(dst.len());
    if level == 0 {
        dst[..len].fill(255);
        return eidos_core::CvBackendKind::Scalar;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::threshold_luma_native_row(level, &src[..len], &mut dst[..len]) {
            return eidos_core::CvBackendKind::Neon;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if let Some(backend) = x86::threshold_luma_native_row(level, &src[..len], &mut dst[..len])
        {
            return backend;
        }
    }
    #[cfg(feature = "simd")]
    let start = crate::row_kernels::simd::threshold_luma(level, &src[..len], &mut dst[..len]);
    #[cfg(not(feature = "simd"))]
    let start = 0usize;
    threshold_luma_native_row_scalar(level, &src[start..len], &mut dst[start..len]);
    portable_u8_backend(start)
}

/// The backend label for a row whose first `simd_prefix` bytes ran through
/// the portable SIMD kernels: portable SIMD only where it is hardware
/// accelerated and preferred on this target, otherwise scalar.
fn portable_u8_backend(simd_prefix: usize) -> eidos_core::CvBackendKind {
    #[cfg(feature = "simd")]
    if simd_prefix != 0 && crate::row_kernels::simd::is_preferred_u8_backend() {
        return eidos_core::CvBackendKind::PortableSimd;
    }
    let _ = simd_prefix;
    eidos_core::CvBackendKind::Scalar
}

pub fn threshold_luma_strided_row(
    level: u8,
    stride: usize,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    threshold_luma_strided_row_with_backend(level, stride, width, src, dst);
}

/// [`threshold_luma_strided_row`] that also returns the backend that ran.
pub fn threshold_luma_strided_row_with_backend(
    level: u8,
    stride: usize,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> eidos_core::CvBackendKind {
    if stride == 0 {
        return eidos_core::CvBackendKind::Scalar;
    }
    let len = width.min(dst.len()).min(src.len() / stride);
    if level == 0 {
        dst[..len].fill(255);
        return eidos_core::CvBackendKind::Scalar;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::threshold_luma_strided_row(level, stride, len, src, &mut dst[..len]) {
            return eidos_core::CvBackendKind::Neon;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if let Some(backend) =
            x86::threshold_luma_strided_row(level, stride, len, src, &mut dst[..len])
        {
            return backend;
        }
    }
    threshold_luma_strided_row_scalar(level, stride, len, src, &mut dst[..len]);
    eidos_core::CvBackendKind::ScalarSpecialized
}

pub fn range_mask_u8_row(
    min_value: u8,
    max_value: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    range_mask_u8_row_with_backend(min_value, max_value, width, src, dst).map(|(len, _)| len)
}

/// [`range_mask_u8_row`] that also returns the backend which wrote the row:
/// the vector kernel when it produced any output, otherwise the scalar loop.
pub fn range_mask_u8_row_with_backend(
    min_value: u8,
    max_value: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<(usize, eidos_core::CvBackendKind)> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 range mask source row is shorter than visible width",
    })?;
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::range_mask_u8_row(min_value, max_value, src, &mut dst[..len]);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::range_mask_u8_row(min_value, max_value, src, &mut dst[..len]);
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        ))
    ))]
    let start = crate::row_kernels::simd::range_mask(min_value, max_value, src, &mut dst[..len]);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64"),
        feature = "simd"
    )))]
    let start = 0usize;
    for (src, dst) in src[start..].iter().zip(dst[start..].iter_mut()) {
        *dst = 0u8.wrapping_sub((min_value <= *src && *src <= max_value) as u8);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let vector_backend = eidos_core::CvBackendKind::Neon;
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let vector_backend = eidos_core::CvBackendKind::X86Sse2;
    // The portable kernel returns the whole length; its vector body covers
    // the full 16-lane prefix, which is non-empty once one vector fits.
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        ))
    ))]
    let (start, vector_backend) = (
        if len >= crate::row_kernels::simd::U8_LANES {
            start
        } else {
            0
        },
        eidos_core::CvBackendKind::PortableSimd,
    );
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64"),
        feature = "simd"
    )))]
    let vector_backend = eidos_core::CvBackendKind::ScalarSpecialized;
    let backend = if start > 0 {
        vector_backend
    } else {
        eidos_core::CvBackendKind::ScalarSpecialized
    };
    Ok((len, backend))
}

pub fn range_mask_strided_u8_row(
    min_value: u8,
    max_value: u8,
    stride: usize,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    if stride == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "strided range mask row stride must be non-zero",
        });
    }
    let len = width.min(dst.len());
    let required = len
        .saturating_sub(1)
        .checked_mul(stride)
        .and_then(|last| last.checked_add(1))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "strided range mask row byte count overflowed",
        })?;
    let src = src
        .get(..required)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "strided range mask source row is shorter than visible width",
        })?;
    for (src, dst) in src.iter().step_by(stride).zip(dst.iter_mut()).take(len) {
        *dst = 0u8.wrapping_sub((min_value <= *src && *src <= max_value) as u8);
    }
    Ok(len)
}

pub fn equal_mask_u8_row(
    value: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 equality mask source row is shorter than visible width",
    })?;
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::equal_mask_u8_row(value, src, &mut dst[..len]);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::equal_mask_u8_row(value, src, &mut dst[..len]);
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        ))
    ))]
    let start = crate::row_kernels::simd::equal_mask(value, src, &mut dst[..len]);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64"),
        feature = "simd"
    )))]
    let start = 0usize;
    for (src, dst) in src[start..].iter().zip(dst[start..].iter_mut()) {
        *dst = 0u8.wrapping_sub((*src == value) as u8);
    }
    Ok(len)
}

pub fn greater_than_mask_u8_row(
    threshold: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 greater-than mask source row is shorter than visible width",
    })?;
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::greater_than_mask_u8_row(threshold, src, &mut dst[..len]);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::greater_than_mask_u8_row(threshold, src, &mut dst[..len]);
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        ))
    ))]
    let start = crate::row_kernels::simd::greater_than_mask(threshold, src, &mut dst[..len]);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64"),
        feature = "simd"
    )))]
    let start = 0usize;
    for (src, dst) in src[start..].iter().zip(dst[start..].iter_mut()) {
        *dst = 0u8.wrapping_sub((*src > threshold) as u8);
    }
    Ok(len)
}

pub fn abs_diff_u8_row(width: usize, lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    binary_u8_row(
        width,
        lhs,
        rhs,
        dst,
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        neon::abs_diff_u8_row,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        x86::abs_diff_u8_row,
        #[cfg(all(
            feature = "simd",
            not(any(
                all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
                all(feature = "neon", target_arch = "aarch64")
            ))
        ))]
        crate::row_kernels::simd::absdiff_u8,
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64"),
            feature = "simd"
        )))]
        zero_binary_u8_row,
        |lhs, rhs| lhs.abs_diff(rhs),
        "absdiff",
    )
}

pub fn saturating_add_u8_row(
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    binary_u8_row(
        width,
        lhs,
        rhs,
        dst,
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        neon::saturating_add_u8_row,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        x86::saturating_add_u8_row,
        #[cfg(all(
            feature = "simd",
            not(any(
                all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
                all(feature = "neon", target_arch = "aarch64")
            ))
        ))]
        crate::row_kernels::simd::saturating_add_u8,
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64"),
            feature = "simd"
        )))]
        zero_binary_u8_row,
        |lhs, rhs| lhs.saturating_add(rhs),
        "saturating add",
    )
}

pub fn saturating_sub_u8_row(
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    binary_u8_row(
        width,
        lhs,
        rhs,
        dst,
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        neon::saturating_sub_u8_row,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        x86::saturating_sub_u8_row,
        #[cfg(all(
            feature = "simd",
            not(any(
                all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
                all(feature = "neon", target_arch = "aarch64")
            ))
        ))]
        crate::row_kernels::simd::saturating_sub_u8,
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64"),
            feature = "simd"
        )))]
        zero_binary_u8_row,
        |lhs, rhs| lhs.saturating_sub(rhs),
        "saturating subtract",
    )
}

pub fn min_u8_row(width: usize, lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    binary_u8_row(
        width,
        lhs,
        rhs,
        dst,
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        neon::min_u8_row,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        x86::min_u8_row,
        #[cfg(all(
            feature = "simd",
            not(any(
                all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
                all(feature = "neon", target_arch = "aarch64")
            ))
        ))]
        crate::row_kernels::simd::min_u8,
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64"),
            feature = "simd"
        )))]
        zero_binary_u8_row,
        u8::min,
        "min",
    )
}

pub fn max_u8_row(width: usize, lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    binary_u8_row(
        width,
        lhs,
        rhs,
        dst,
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        neon::max_u8_row,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        x86::max_u8_row,
        #[cfg(all(
            feature = "simd",
            not(any(
                all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
                all(feature = "neon", target_arch = "aarch64")
            ))
        ))]
        crate::row_kernels::simd::max_u8,
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64"),
            feature = "simd"
        )))]
        zero_binary_u8_row,
        u8::max,
        "max",
    )
}

pub fn clamp_u8_row(
    width: usize,
    low: u8,
    high: u8,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 clamp source row is shorter than visible width",
    })?;
    let (low, high) = if low <= high {
        (low, high)
    } else {
        (high, low)
    };
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::clamp_u8_row(low, high, src, &mut dst[..len]);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::clamp_u8_row(low, high, src, &mut dst[..len]);
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        ))
    ))]
    let start = crate::row_kernels::simd::clamp_u8(low, high, src, &mut dst[..len]);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64"),
        feature = "simd"
    )))]
    let start = 0usize;
    for (src, dst) in src[start..].iter().copied().zip(dst[start..].iter_mut()) {
        *dst = src.clamp(low, high);
    }
    Ok(len)
}

pub fn min_max_u8_row(width: usize, src: &[u8]) -> EidosResult<Option<(u8, u8)>> {
    let src = src.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 min/max source row is shorter than visible width",
    })?;
    if src.is_empty() {
        return Ok(None);
    }
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for value in src.iter().copied() {
        min_value = min_value.min(value);
        max_value = max_value.max(value);
    }
    Ok(Some((min_value, max_value)))
}

pub fn min_max_strided_u8_row(
    stride: usize,
    width: usize,
    src: &[u8],
) -> EidosResult<Option<(u8, u8)>> {
    if stride == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "strided min/max row stride must be non-zero",
        });
    }
    if width == 0 {
        return Ok(None);
    }
    let required = width
        .saturating_sub(1)
        .checked_mul(stride)
        .and_then(|last| last.checked_add(1))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "strided min/max row byte count overflowed",
        })?;
    let src = src
        .get(..required)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "strided min/max source row is shorter than visible width",
        })?;
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for value in src.iter().step_by(stride).take(width).copied() {
        min_value = min_value.min(value);
        max_value = max_value.max(value);
    }
    Ok(Some((min_value, max_value)))
}

pub fn unpack_u8_to_u16_row(width: usize, src: &[u8], dst: &mut [u16]) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 to u16 unpack source row is shorter than visible width",
    })?;
    for (src, dst) in src.iter().zip(dst.iter_mut()).take(len) {
        *dst = u16::from(*src);
    }
    Ok(len)
}

pub fn unpack_u8_to_i16_row(width: usize, src: &[u8], dst: &mut [i16]) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 to i16 unpack source row is shorter than visible width",
    })?;
    for (src, dst) in src.iter().zip(dst.iter_mut()).take(len) {
        *dst = i16::from(*src);
    }
    Ok(len)
}

pub fn pack_u16_to_u8_saturating_row(
    width: usize,
    src: &[u16],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u16 to u8 pack source row is shorter than visible width",
    })?;
    for (src, dst) in src.iter().zip(dst.iter_mut()).take(len) {
        *dst = (*src).min(255) as u8;
    }
    Ok(len)
}

pub fn pack_i16_to_u8_saturating_row(
    width: usize,
    src: &[i16],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "i16 to u8 pack source row is shorter than visible width",
    })?;
    for (src, dst) in src.iter().zip(dst.iter_mut()).take(len) {
        *dst = (*src).clamp(0, 255) as u8;
    }
    Ok(len)
}

#[inline]
pub fn binary_mask_bit_row_len(width: usize) -> EidosResult<usize> {
    width
        .checked_add(7)
        .map(|width| width / 8)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask bit row byte count overflowed",
        })
}

pub fn pack_binary_mask_bits_row(width: usize, src: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    let byte_len = binary_mask_bit_row_len(width)?;
    let src = src.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "binary mask bit-pack source row is shorter than visible width",
    })?;
    let dst = dst
        .get_mut(..byte_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask bit-pack destination row is shorter than packed width",
        })?;
    dst.fill(0);
    for (x, value) in src.iter().copied().enumerate() {
        if value != 0 {
            dst[x >> 3] |= 1 << (x & 7);
        }
    }
    Ok(byte_len)
}

pub fn unpack_binary_mask_bits_row(width: usize, src: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    let byte_len = binary_mask_bit_row_len(width)?;
    let src = src
        .get(..byte_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask bit-unpack source row is shorter than packed width",
        })?;
    let dst = dst
        .get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask bit-unpack destination row is shorter than visible width",
        })?;
    for (x, dst) in dst.iter_mut().enumerate() {
        let bit = (src[x >> 3] >> (x & 7)) & 1;
        *dst = 0u8.wrapping_sub(bit);
    }
    Ok(width)
}

#[inline]
pub fn binary_mask_word_row_len(width: usize) -> EidosResult<usize> {
    width
        .checked_add(63)
        .map(|width| width / 64)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask word row count overflowed",
        })
}

/// Packs a binary-mask row into LSB-first `u64` words.
///
/// Every non-zero source byte is foreground. Bits beyond `width` in the final
/// word are always cleared, so the result can be consumed directly by packed
/// neighbourhood operations without an additional tail canonicalization pass.
pub fn pack_binary_mask_words_row(width: usize, src: &[u8], dst: &mut [u64]) -> EidosResult<usize> {
    let word_len = binary_mask_word_row_len(width)?;
    let src = src.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "binary mask word-pack source row is shorter than visible width",
    })?;
    let dst = dst
        .get_mut(..word_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask word-pack destination row is shorter than packed width",
        })?;

    // Build a complete destination word in a register before storing it.  The
    // previous byte-at-a-time loop performed eight read/modify/write cycles on
    // every destination word and carried the word/byte indexing through the
    // hottest part of mask materialization.
    let full_words = width / 64;
    for word_index in 0..full_words {
        let start = word_index * 64;
        dst[word_index] = pack_nonzero_u8x64(&src[start..start + 64]);
    }

    let tail_start = full_words * 64;
    if tail_start < width {
        dst[full_words] = pack_nonzero_u8_tail(&src[tail_start..width]);
    }
    Ok(word_len)
}

/// Expands an LSB-first packed binary-mask row to canonical `0`/`255` bytes.
pub fn unpack_binary_mask_words_row(
    width: usize,
    src: &[u64],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let word_len = binary_mask_word_row_len(width)?;
    let src = src
        .get(..word_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask word-unpack source row is shorter than packed width",
        })?;
    let dst = dst
        .get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask word-unpack destination row is shorter than visible width",
        })?;

    // Expand one complete packed word per loop.  Besides removing repeated
    // division/modulo bookkeeping, this gives the optimizer eight independent
    // table loads and stores to schedule together.
    let full_words = width / 64;
    for word_index in 0..full_words {
        let start = word_index * 64;
        unpack_binary_mask_word(src[word_index], &mut dst[start..start + 64]);
    }

    let tail_start = full_words * 64;
    if tail_start < width {
        unpack_binary_mask_word_tail(src[full_words], &mut dst[tail_start..width]);
    }
    Ok(width)
}

#[inline(always)]
fn pack_nonzero_u8x64(src: &[u8]) -> u64 {
    debug_assert!(src.len() >= 64);
    let lane0 = load_u8x8_le(src, 0);
    let lane1 = load_u8x8_le(src, 8);
    let lane2 = load_u8x8_le(src, 16);
    let lane3 = load_u8x8_le(src, 24);
    let lane4 = load_u8x8_le(src, 32);
    let lane5 = load_u8x8_le(src, 40);
    let lane6 = load_u8x8_le(src, 48);
    let lane7 = load_u8x8_le(src, 56);

    // Binary masks commonly contain broad all-background/all-foreground
    // spans. Preserve arbitrary-nonzero semantics while making canonical
    // 64-pixel spans a load/compare/store path with no bit compaction.
    if lane0 == 0
        && lane1 == 0
        && lane2 == 0
        && lane3 == 0
        && lane4 == 0
        && lane5 == 0
        && lane6 == 0
        && lane7 == 0
    {
        return 0;
    }
    if lane0 == u64::MAX
        && lane1 == u64::MAX
        && lane2 == u64::MAX
        && lane3 == u64::MAX
        && lane4 == u64::MAX
        && lane5 == u64::MAX
        && lane6 == u64::MAX
        && lane7 == u64::MAX
    {
        return u64::MAX;
    }

    u64::from(pack_nonzero_u8x8(lane0))
        | (u64::from(pack_nonzero_u8x8(lane1)) << 8)
        | (u64::from(pack_nonzero_u8x8(lane2)) << 16)
        | (u64::from(pack_nonzero_u8x8(lane3)) << 24)
        | (u64::from(pack_nonzero_u8x8(lane4)) << 32)
        | (u64::from(pack_nonzero_u8x8(lane5)) << 40)
        | (u64::from(pack_nonzero_u8x8(lane6)) << 48)
        | (u64::from(pack_nonzero_u8x8(lane7)) << 56)
}

#[inline(always)]
fn pack_nonzero_u8_tail(src: &[u8]) -> u64 {
    debug_assert!(src.len() < 64);
    let full_lanes = src.len() / 8;
    let mut packed = 0u64;
    for lane in 0..full_lanes {
        packed |= u64::from(pack_nonzero_u8x8(load_u8x8_le(src, lane * 8))) << (lane * 8);
    }
    for (bit, value) in src[full_lanes * 8..].iter().copied().enumerate() {
        packed |= u64::from(value != 0) << (full_lanes * 8 + bit);
    }
    packed
}

#[inline(always)]
fn load_u8x8_le(src: &[u8], start: usize) -> u64 {
    u64::from_le_bytes(
        src[start..start + 8]
            .try_into()
            .expect("eight-byte binary mask chunk"),
    )
}

#[inline(always)]
fn unpack_binary_mask_word(word: u64, dst: &mut [u8]) {
    debug_assert!(dst.len() >= 64);
    if word == 0 {
        dst[..64].fill(0);
        return;
    }
    if word == u64::MAX {
        dst[..64].fill(u8::MAX);
        return;
    }
    unpack_binary_mask_byte(word, 0, dst, 0);
    unpack_binary_mask_byte(word, 8, dst, 8);
    unpack_binary_mask_byte(word, 16, dst, 16);
    unpack_binary_mask_byte(word, 24, dst, 24);
    unpack_binary_mask_byte(word, 32, dst, 32);
    unpack_binary_mask_byte(word, 40, dst, 40);
    unpack_binary_mask_byte(word, 48, dst, 48);
    unpack_binary_mask_byte(word, 56, dst, 56);
}

#[inline(always)]
fn unpack_binary_mask_word_tail(mut word: u64, dst: &mut [u8]) {
    if word == 0 {
        dst.fill(0);
        return;
    }
    let valid_mask = (1u64 << dst.len()) - 1;
    if word == valid_mask {
        dst.fill(u8::MAX);
        return;
    }
    let full_lanes = dst.len() / 8;
    for lane in 0..full_lanes {
        let start = lane * 8;
        let expanded = BINARY_MASK_BYTE_EXPANSION[(word & 0xff) as usize].to_le_bytes();
        dst[start..start + 8].copy_from_slice(&expanded);
        word >>= 8;
    }
    for value in &mut dst[full_lanes * 8..] {
        *value = 0u8.wrapping_sub((word & 1) as u8);
        word >>= 1;
    }
}

#[inline(always)]
fn unpack_binary_mask_byte(word: u64, shift: usize, dst: &mut [u8], start: usize) {
    let packed = ((word >> shift) & 0xff) as usize;
    dst[start..start + 8].copy_from_slice(&BINARY_MASK_BYTE_EXPANSION[packed].to_le_bytes());
}

#[inline]
fn pack_nonzero_u8x8(value: u64) -> u8 {
    const LOW_BITS: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    const HIGH_BITS: u64 = 0x8080_8080_8080_8080;
    const COMPACT_MSB: u64 = 0x0002_0408_1020_4081;

    // Adding 0x7f sets each byte's high bit iff one of its low seven bits is
    // set; OR-ing the original value also covers values with only bit seven.
    let nonzero_high = (((value & LOW_BITS).wrapping_add(LOW_BITS)) | value) & HIGH_BITS;
    ((nonzero_high.wrapping_mul(COMPACT_MSB)) >> 56) as u8
}

const BINARY_MASK_BYTE_EXPANSION: [u64; 256] = build_binary_mask_byte_expansion();

const fn build_binary_mask_byte_expansion() -> [u64; 256] {
    let mut table = [0u64; 256];
    let mut value = 0usize;
    while value < table.len() {
        let mut expanded = 0u64;
        let mut bit = 0usize;
        while bit < 8 {
            if value & (1 << bit) != 0 {
                expanded |= 0xffu64 << (bit * 8);
            }
            bit += 1;
        }
        table[value] = expanded;
        value += 1;
    }
    table
}

pub fn prefix_sum_u8_row(width: usize, src: &[u8], dst: &mut [u32]) -> EidosResult<u32> {
    let src = src.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 prefix-sum source row is shorter than visible width",
    })?;
    let prefix_len = width
        .checked_add(1)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u8 prefix-sum row length overflowed",
        })?;
    let dst = dst
        .get_mut(..prefix_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u8 prefix-sum destination row is shorter than width plus sentinel",
        })?;
    let mut sum = 0u32;
    dst[0] = 0;
    for (x, value) in src.iter().copied().enumerate() {
        sum = sum.saturating_add(u32::from(value));
        dst[x + 1] = sum;
    }
    Ok(sum)
}

pub fn prefix_sum_u8_square_row(
    width: usize,
    src: &[u8],
    sums: &mut [u32],
    squared_sums: &mut [u64],
) -> EidosResult<(u32, u64)> {
    let src = src.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 square prefix-sum source row is shorter than visible width",
    })?;
    let prefix_len = width
        .checked_add(1)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u8 square prefix-sum row length overflowed",
        })?;
    let sums = sums
        .get_mut(..prefix_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u8 square prefix-sum destination row is shorter than width plus sentinel",
        })?;
    let squared_sums =
        squared_sums
            .get_mut(..prefix_len)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "u8 square prefix-sum squared destination row is shorter than width plus sentinel",
            })?;
    let mut sum = 0u32;
    let mut squared_sum = 0u64;
    sums[0] = 0;
    squared_sums[0] = 0;
    for (x, value) in src.iter().copied().enumerate() {
        let value_u32 = u32::from(value);
        sum = sum.saturating_add(value_u32);
        squared_sum = squared_sum.saturating_add(u64::from(value_u32 * value_u32));
        sums[x + 1] = sum;
        squared_sums[x + 1] = squared_sum;
    }
    Ok((sum, squared_sum))
}

pub fn sliding_window_sum_u32_row(
    width: usize,
    radius: usize,
    src: &[u32],
    dst: &mut [u32],
) -> EidosResult<usize> {
    let src = src.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u32 sliding-window source row is shorter than visible width",
    })?;
    let dst = dst
        .get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u32 sliding-window destination row is shorter than visible width",
        })?;
    if width == 0 {
        return Ok(0);
    }
    let mut x_min = 0usize;
    let mut x_max = radius.min(width - 1);
    let mut sum = 0u32;
    for value in &src[x_min..=x_max] {
        sum = sum.saturating_add(*value);
    }
    for (x, value) in dst.iter_mut().enumerate().take(width) {
        *value = sum;
        if x + 1 < width {
            let next_x_min = (x + 1).saturating_sub(radius);
            let next_x_max = (x + 1).saturating_add(radius).min(width - 1);
            while x_min < next_x_min {
                sum = sum.saturating_sub(src[x_min]);
                x_min += 1;
            }
            while x_max < next_x_max {
                x_max += 1;
                sum = sum.saturating_add(src[x_max]);
            }
        }
    }
    Ok(width)
}

pub fn sliding_window_sum_u32_u64_row(
    width: usize,
    radius: usize,
    sums: &[u32],
    squared_sums: &[u64],
    sum_dst: &mut [u32],
    squared_sum_dst: &mut [u64],
) -> EidosResult<usize> {
    let sums = sums
        .get(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u32/u64 sliding-window sum source row is shorter than visible width",
        })?;
    let squared_sums = squared_sums
        .get(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u32/u64 sliding-window squared source row is shorter than visible width",
        })?;
    let sum_dst = sum_dst
        .get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u32/u64 sliding-window sum destination row is shorter than visible width",
        })?;
    let squared_sum_dst = squared_sum_dst.get_mut(..width).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "u32/u64 sliding-window squared destination row is shorter than visible width",
        },
    )?;
    if width == 0 {
        return Ok(0);
    }
    let mut x_min = 0usize;
    let mut x_max = radius.min(width - 1);
    let mut sum = 0u32;
    let mut squared_sum = 0u64;
    for x in x_min..=x_max {
        sum = sum.saturating_add(sums[x]);
        squared_sum = squared_sum.saturating_add(squared_sums[x]);
    }
    for x in 0..width {
        sum_dst[x] = sum;
        squared_sum_dst[x] = squared_sum;
        if x + 1 < width {
            let next_x_min = (x + 1).saturating_sub(radius);
            let next_x_max = (x + 1).saturating_add(radius).min(width - 1);
            while x_min < next_x_min {
                sum = sum.saturating_sub(sums[x_min]);
                squared_sum = squared_sum.saturating_sub(squared_sums[x_min]);
                x_min += 1;
            }
            while x_max < next_x_max {
                x_max += 1;
                sum = sum.saturating_add(sums[x_max]);
                squared_sum = squared_sum.saturating_add(squared_sums[x_max]);
            }
        }
    }
    Ok(width)
}

pub fn luma_strided_row(stride: usize, width: usize, src: &[u8], dst: &mut [u8]) {
    if stride == 0 {
        return;
    }
    let len = width.min(dst.len()).min(src.len() / stride);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::luma_strided_row(stride, len, src, &mut dst[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::luma_strided_row(stride, len, src, &mut dst[..len]) {
            return;
        }
    }
    luma_strided_row_scalar(stride, len, src, &mut dst[..len]);
}

pub fn difference_luma_native_mask_row(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(current.len()).min(dst.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::difference_luma_native_mask_row(
            mode,
            threshold,
            &prev[..len],
            &current[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::difference_luma_native_mask_row(
            mode,
            threshold,
            &prev[..len],
            &current[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    difference_luma_native_mask_row_scalar(
        mode,
        threshold,
        &prev[..len],
        &current[..len],
        &mut dst[..len],
    );
}
