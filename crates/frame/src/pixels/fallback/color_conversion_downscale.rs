pub fn horizontal_3tap_luma_row_u16(data: &[u8], width: usize, out: &mut [u16]) {
    let len = data.len().min(width).min(out.len());
    if len == 0 {
        return;
    }
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        if neon::horizontal_3tap_luma_row_u16(&data[..len], &mut out[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::horizontal_3tap_luma_row_u16(&data[..len], &mut out[..len]) {
            return;
        }
    }
    #[cfg(feature = "simd")]
    {
        crate::row_kernels::simd::horizontal_binomial_3tap_u16(&data[..len], &mut out[..len]);
    }
    #[cfg(not(feature = "simd"))]
    horizontal_3tap_luma_row_u16_scalar(&data[..len], &mut out[..len]);
}

pub fn horizontal_3tap_luma_row_u32(data: &[u8], width: usize, out: &mut [u32]) {
    let len = data.len().min(width).min(out.len());
    if len == 0 {
        return;
    }
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        if neon::horizontal_3tap_luma_row_u32(&data[..len], &mut out[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::horizontal_3tap_luma_row_u32(&data[..len], &mut out[..len]) {
            return;
        }
    }
    horizontal_3tap_luma_row_u32_scalar(&data[..len], &mut out[..len]);
}

pub fn rgb_to_ycbcr_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !matches!(
        (src_channels, dst_channels),
        (
            PackedChannels::Rgba | PackedChannels::Bgra,
            PackedChannels::Rgba | PackedChannels::Bgra
        )
    ) {
        return false;
    }
    if try_rgb_to_ycbcr_packed_row_accelerated(src_channels, dst_channels, width, src, dst).is_some() {
        return true;
    }
    rgb_to_ycbcr_packed_row_scalar(src_channels, dst_channels, width, src, dst);
    true
}

/// Attempts a hardware-specific packed RGBA/BGRA RGB-to-YCbCr row kernel.
///
/// Returns the backend only when an x86 or NEON kernel was selected and ran.
/// It never executes the scalar fallback and leaves `dst` untouched on `None`.
pub fn try_rgb_to_ycbcr_packed_row_accelerated(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> Option<eidos_core::CvBackendKind> {
    if !matches!(
        (src_channels, dst_channels),
        (
            PackedChannels::Rgba | PackedChannels::Bgra,
            PackedChannels::Rgba | PackedChannels::Bgra
        )
    ) {
        return None;
    }
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        if neon::rgb_to_ycbcr_packed_row(src_channels, dst_channels, width, src, dst) {
            return Some(crate::NEON_BACKEND);
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        // The x86 kernel is SSE4.1 arithmetic with SSSE3 shuffles and runs
        // only when both are detected.
        if x86::rgb_to_ycbcr_packed_row(src_channels, dst_channels, width, src, dst) {
            return Some(eidos_core::CvBackendKind::X86Sse41);
        }
    }
    #[cfg(not(any(
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let _ = (width, src, dst);
    None
}

pub fn ycbcr_to_rgb_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !matches!(
        (src_channels, dst_channels),
        (
            PackedChannels::Rgba | PackedChannels::Bgra,
            PackedChannels::Rgba | PackedChannels::Bgra
        )
    ) {
        return false;
    }
    if try_ycbcr_to_rgb_packed_row_accelerated(src_channels, dst_channels, width, src, dst).is_some() {
        return true;
    }
    ycbcr_to_rgb_packed_row_scalar(src_channels, dst_channels, width, src, dst);
    true
}

/// Attempts a hardware-specific packed RGBA/BGRA YCbCr-to-RGB row kernel.
///
/// Returns the backend only when an x86 or NEON kernel was selected and ran.
/// It never executes the scalar fallback and leaves `dst` untouched on `None`.
pub fn try_ycbcr_to_rgb_packed_row_accelerated(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> Option<eidos_core::CvBackendKind> {
    if !matches!(
        (src_channels, dst_channels),
        (
            PackedChannels::Rgba | PackedChannels::Bgra,
            PackedChannels::Rgba | PackedChannels::Bgra
        )
    ) {
        return None;
    }
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        if neon::ycbcr_to_rgb_packed_row(src_channels, dst_channels, width, src, dst) {
            return Some(crate::NEON_BACKEND);
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        // The x86 kernel is SSE4.1 arithmetic with SSSE3 shuffles and runs
        // only when both are detected.
        if x86::ycbcr_to_rgb_packed_row(src_channels, dst_channels, width, src, dst) {
            return Some(eidos_core::CvBackendKind::X86Sse41);
        }
    }
    #[cfg(not(any(
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let _ = (width, src, dst);
    None
}

pub fn downscale_2x2_u8_row(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    downscale_2x2_u8_row_with_backend(row0, row1, dst);
}

/// [`downscale_2x2_u8_row`] that also returns the backend that ran.
pub fn downscale_2x2_u8_row_with_backend(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
) -> eidos_core::CvBackendKind {
    let len = dst.len().min(row0.len() / 2).min(row1.len() / 2);
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        if neon::downscale_2x2_u8_row(row0, row1, &mut dst[..len]) {
            return crate::NEON_BACKEND;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::downscale_2x2_u8_row(row0, row1, &mut dst[..len]) {
            return eidos_core::CvBackendKind::X86Ssse3;
        }
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    {
        if rvv::downscale_2x2_u8_row(row0, row1, &mut dst[..len]) {
            return eidos_core::CvBackendKind::Rvv;
        }
    }
    downscale_2x2_u8_row_scalar(row0, row1, &mut dst[..len]);
    eidos_core::CvBackendKind::Scalar
}

pub(crate) fn mask_apply_rgba_replace_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    mask_apply_rgba_replace_packed_row_with_backend(channels, width, mask, row, color);
    true
}

/// `mask_apply_rgba_replace_packed_row`, returning the backend that ran.
pub fn mask_apply_rgba_replace_packed_row_with_backend(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) -> eidos_core::CvBackendKind {
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        if neon::mask_apply_rgba_replace_packed_row(channels, width, mask, row, color) {
            return crate::NEON_BACKEND;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::mask_apply_rgba_replace_packed_row(channels, width, mask, row, color) {
            return eidos_core::CvBackendKind::X86Ssse3;
        }
    }
    match channels {
        PackedChannels::Rgb => {
            mask_apply_rgba_replace_packed_row_scalar::<3, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgr => {
            mask_apply_rgba_replace_packed_row_scalar::<3, 2, 1, 0, 3>(width, mask, row, color)
        }
        PackedChannels::Rgba => {
            mask_apply_rgba_replace_packed_row_scalar::<4, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgra => {
            mask_apply_rgba_replace_packed_row_scalar::<4, 2, 1, 0, 3>(width, mask, row, color)
        }
    }
    eidos_core::CvBackendKind::ScalarSpecialized
}

pub fn source_over_rgba_packed_row(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    source_over_rgba_packed_row_with_backend(channels, width, row, color);
    true
}

/// [`source_over_rgba_packed_row`], returning the backend that ran. An opaque
/// color is a fill; a transparent one writes nothing and reports
/// `ScalarSpecialized`.
pub fn source_over_rgba_packed_row_with_backend(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
    color: Rgba8,
) -> eidos_core::CvBackendKind {
    if color.a == 0 {
        return eidos_core::CvBackendKind::ScalarSpecialized;
    }
    if color.a == 255 {
        return fill_rgba8_row_with_backend(channels, width, row, color);
    }
    match channels {
        PackedChannels::Rgb => {
            source_over_rgba_packed_row_scalar::<3, 0, 1, 2, 3>(width, row, color)
        }
        PackedChannels::Bgr => {
            source_over_rgba_packed_row_scalar::<3, 2, 1, 0, 3>(width, row, color)
        }
        PackedChannels::Rgba => {
            source_over_rgba_packed_row_scalar::<4, 0, 1, 2, 3>(width, row, color)
        }
        PackedChannels::Bgra => {
            source_over_rgba_packed_row_scalar::<4, 2, 1, 0, 3>(width, row, color)
        }
    }
    eidos_core::CvBackendKind::ScalarSpecialized
}

pub fn additive_rgba_packed_row(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    if color.a == 0 {
        return true;
    }
    match channels {
        PackedChannels::Rgb => additive_rgba_packed_row_scalar::<3, 0, 1, 2, 3>(width, row, color),
        PackedChannels::Bgr => additive_rgba_packed_row_scalar::<3, 2, 1, 0, 3>(width, row, color),
        PackedChannels::Rgba => additive_rgba_packed_row_scalar::<4, 0, 1, 2, 3>(width, row, color),
        PackedChannels::Bgra => additive_rgba_packed_row_scalar::<4, 2, 1, 0, 3>(width, row, color),
    }
    true
}

pub fn mask_apply_rgba_source_over_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    if color.a == 0 {
        return true;
    }
    match channels {
        PackedChannels::Rgb => {
            mask_apply_rgba_source_over_packed_row_scalar::<3, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgr => {
            mask_apply_rgba_source_over_packed_row_scalar::<3, 2, 1, 0, 3>(width, mask, row, color)
        }
        PackedChannels::Rgba => {
            mask_apply_rgba_source_over_packed_row_scalar::<4, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgra => {
            mask_apply_rgba_source_over_packed_row_scalar::<4, 2, 1, 0, 3>(width, mask, row, color)
        }
    }
    true
}

pub fn mask_apply_rgba_additive_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    if color.a == 0 {
        return true;
    }
    match channels {
        PackedChannels::Rgb => {
            mask_apply_rgba_additive_packed_row_scalar::<3, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgr => {
            mask_apply_rgba_additive_packed_row_scalar::<3, 2, 1, 0, 3>(width, mask, row, color)
        }
        PackedChannels::Rgba => {
            mask_apply_rgba_additive_packed_row_scalar::<4, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgra => {
            mask_apply_rgba_additive_packed_row_scalar::<4, 2, 1, 0, 3>(width, mask, row, color)
        }
    }
    true
}

pub fn mask_clear_rgb_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
) -> EidosResult<usize> {
    let bpp = channels.bytes_per_pixel();
    let byte_len = width
        .checked_mul(bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "packed mask-clear row byte count overflowed",
        })?;
    let mask = mask
        .get(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "packed mask-clear mask row is shorter than visible width",
        })?;
    let row = row
        .get_mut(..byte_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "packed mask-clear row is shorter than visible width",
        })?;
    // Every packed layout keeps red, green, and blue in bytes 0..3 and alpha
    // in byte 3, so clearing color is channel-order independent. Both loops
    // are branch-free selects on the mask byte.
    if bpp == 4 {
        const ALPHA_ONLY: u32 = u32::from_le_bytes([0, 0, 0, 0xFF]);
        for (pixel, &mask) in row.chunks_exact_mut(4).zip(mask) {
            let keep = if mask != 0 { u32::MAX } else { ALPHA_ONLY };
            let value = u32::from_le_bytes(pixel.try_into().expect("four-byte pixel"));
            pixel.copy_from_slice(&(value & keep).to_le_bytes());
        }
    } else {
        // Eight three-byte pixels are three words; a table maps the eight
        // mask bits to the three per-word keep masks.
        let (pixel_blocks, pixel_tail) = row.as_chunks_mut::<24>();
        let (mask_blocks, mask_tail) = mask.as_chunks::<8>();
        for (block, mask) in pixel_blocks.iter_mut().zip(mask_blocks) {
            let mut bits = 0usize;
            for (lane, &value) in mask.iter().enumerate() {
                bits |= usize::from(value != 0) << lane;
            }
            let keep = &PACKED3_KEEP_WORDS[bits];
            for (word, &keep) in block.as_chunks_mut::<8>().0.iter_mut().zip(keep) {
                *word = (u64::from_le_bytes(*word) & keep).to_le_bytes();
            }
        }
        for (pixel, &mask) in pixel_tail.chunks_exact_mut(3).zip(mask_tail) {
            let keep = 0u8.wrapping_sub((mask != 0) as u8);
            pixel[0] &= keep;
            pixel[1] &= keep;
            pixel[2] &= keep;
        }
    }
    Ok(width)
}

/// For each 8-bit set of "keep" pixels, the three little-endian keep masks
/// covering those eight three-byte pixels.
const PACKED3_KEEP_WORDS: [[u64; 3]; 256] = {
    let mut table = [[0u64; 3]; 256];
    let mut bits = 0;
    while bits < 256 {
        let mut byte = 0;
        while byte < 24 {
            if bits & (1 << (byte / 3)) != 0 {
                table[bits][byte / 8] |= 0xFF << ((byte % 8) * 8);
            }
            byte += 1;
        }
        bits += 1;
    }
    table
};

pub(crate) fn source_over_packed4_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    source_over_packed4_row_with_backend(src_channels, dst_channels, width, src, dst).is_some()
}

/// [`source_over_packed4_row`], returning the backend that ran, or `None` when the
/// layouts are not one shared four-channel layout.
pub(crate) fn source_over_packed4_row_with_backend(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> Option<eidos_core::CvBackendKind> {
    if src_channels != dst_channels
        || !matches!(src_channels, PackedChannels::Rgba | PackedChannels::Bgra)
    {
        return None;
    }
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        if neon::source_over_packed4_row(width, src, dst) {
            return Some(crate::NEON_BACKEND);
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::source_over_packed4_row(width, src, dst) {
            return Some(eidos_core::CvBackendKind::X86Ssse3);
        }
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    {
        if rvv::source_over_packed4_row(width, src, dst) {
            return Some(eidos_core::CvBackendKind::Rvv);
        }
    }
    #[cfg(feature = "simd")]
    {
        // The portable kernel writes whole groups of eight pixels; the scalar
        // row finishes the rest.
        let done = crate::row_kernels::simd::source_over_packed4_row_prefix(width, src, dst);
        if done > 0 {
            source_over_packed4_row_scalar(width - done, &src[done * 4..], &mut dst[done * 4..]);
            return Some(eidos_core::CvBackendKind::PortableSimd);
        }
    }
    source_over_packed4_row_scalar(width, src, dst);
    Some(eidos_core::CvBackendKind::ScalarSpecialized)
}

pub(crate) fn additive_packed4_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    additive_packed4_row_with_backend(src_channels, dst_channels, width, src, dst).is_some()
}

/// [`additive_packed4_row`], returning the backend that ran, or `None` when the
/// layouts are not one shared four-channel layout.
pub(crate) fn additive_packed4_row_with_backend(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> Option<eidos_core::CvBackendKind> {
    if src_channels != dst_channels
        || !matches!(src_channels, PackedChannels::Rgba | PackedChannels::Bgra)
    {
        return None;
    }
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        if neon::additive_packed4_row(width, src, dst) {
            return Some(crate::NEON_BACKEND);
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::additive_packed4_row(width, src, dst) {
            return Some(eidos_core::CvBackendKind::X86Ssse3);
        }
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    {
        if rvv::additive_packed4_row(width, src, dst) {
            return Some(eidos_core::CvBackendKind::Rvv);
        }
    }
    additive_packed4_row_scalar(width, src, dst);
    Some(eidos_core::CvBackendKind::ScalarSpecialized)
}

#[derive(Clone, Copy)]
struct PackedOverlayLayout {
    bpp: usize,
    r: usize,
    g: usize,
    b: usize,
    a: Option<usize>,
}

pub(crate) fn overlay_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    blend: PackedOverlayBlendMode,
) -> EidosResult<()> {
    overlay_packed_row_with_backend(src_channels, dst_channels, width, src, dst, blend).map(|_| ())
}

/// `overlay_packed_row`, returning the backend that ran. The same-layout
/// copy and every layout-converting path are scalar (`ScalarSpecialized`).
pub fn overlay_packed_row_with_backend(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    blend: PackedOverlayBlendMode,
) -> EidosResult<eidos_core::CvBackendKind> {
    if blend == PackedOverlayBlendMode::SourceOver
        && let Some(backend) =
            source_over_packed4_row_with_backend(src_channels, dst_channels, width, src, dst)
    {
        return Ok(backend);
    }
    if blend == PackedOverlayBlendMode::Additive
        && let Some(backend) =
            additive_packed4_row_with_backend(src_channels, dst_channels, width, src, dst)
    {
        return Ok(backend);
    }

    let src_layout = packed_overlay_layout(src_channels);
    let dst_layout = packed_overlay_layout(dst_channels);
    let src_len = checked_packed_overlay_row_len(
        width,
        src_layout.bpp,
        "packed overlay source row byte count",
    )?;
    let dst_len = checked_packed_overlay_row_len(
        width,
        dst_layout.bpp,
        "packed overlay destination row byte count",
    )?;
    let src = src
        .get(..src_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "packed overlay source row is shorter than visible width",
        })?;
    let dst = dst
        .get_mut(..dst_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "packed overlay destination row is shorter than visible width",
        })?;

    if src_channels == dst_channels
        && (blend == PackedOverlayBlendMode::Replace
            || (blend == PackedOverlayBlendMode::SourceOver && src_layout.a.is_none()))
    {
        dst.copy_from_slice(src);
        return Ok(eidos_core::CvBackendKind::ScalarSpecialized);
    }
    if src_channels == dst_channels
        && blend == PackedOverlayBlendMode::Additive
        && src_layout.a.is_none()
    {
        additive_same_layout_opaque_row(src, dst);
        return Ok(eidos_core::CvBackendKind::ScalarSpecialized);
    }

    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if blend == PackedOverlayBlendMode::Replace
        && rvv::replace_packed_row(src_channels, dst_channels, width, src, dst)
    {
        return Ok(eidos_core::CvBackendKind::Rvv);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if blend == PackedOverlayBlendMode::Replace
        && neon_draw::replace_packed_row(src_channels, dst_channels, width, src, dst)
    {
        return Ok(eidos_core::CvBackendKind::Neon);
    }
    match blend {
        PackedOverlayBlendMode::Replace => {
            replace_overlay_row(src_layout, dst_layout, width, src, dst)
        }
        PackedOverlayBlendMode::SourceOver => {
            source_over_overlay_row(src_layout, dst_layout, width, src, dst)
        }
        PackedOverlayBlendMode::Additive => {
            additive_overlay_row(src_layout, dst_layout, width, src, dst)
        }
    }
    Ok(eidos_core::CvBackendKind::ScalarSpecialized)
}

pub fn median_3x3_u8_clamp_row(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) {
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    if len == 0 {
        return;
    }
    dst[0] = median_3x3_u8_clamp_pixel(row0, row1, row2, 0, len);
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let mut x = neon::median_3x3_u8_clamp_row(row0, row1, row2, len, dst);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let mut x = x86::median_3x3_u8_clamp_row(row0, row1, row2, len, dst);
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
        ))
    ))]
    let mut x = crate::row_kernels::simd::median_3x3_u8_clamp_interior(row0, row1, row2, dst);
    #[cfg(not(any(
        feature = "simd",
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
    )))]
    let mut x = median_3x3_u8_clamp_scalar_blocks(row0, row1, row2, len, dst);
    while x < len.saturating_sub(1) {
        dst[x] = median_3x3_u8_clamp_pixel(row0, row1, row2, x, len);
        x += 1;
    }
    if len > 1 {
        let last = len - 1;
        dst[last] = median_3x3_u8_clamp_pixel(row0, row1, row2, last, len);
    }
}

#[cfg(not(any(
    feature = "simd",
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
)))]
#[inline]
fn median_3x3_u8_clamp_scalar_blocks(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    len: usize,
    dst: &mut [u8],
) -> usize {
    const LANES: usize = 16;
    let mut x = 1usize;
    while x + LANES < len {
        let values = [
            row0[x - 1..x - 1 + LANES]
                .try_into()
                .expect("16-byte median block"),
            row0[x..x + LANES].try_into().expect("16-byte median block"),
            row0[x + 1..x + 1 + LANES]
                .try_into()
                .expect("16-byte median block"),
            row1[x - 1..x - 1 + LANES]
                .try_into()
                .expect("16-byte median block"),
            row1[x..x + LANES].try_into().expect("16-byte median block"),
            row1[x + 1..x + 1 + LANES]
                .try_into()
                .expect("16-byte median block"),
            row2[x - 1..x - 1 + LANES]
                .try_into()
                .expect("16-byte median block"),
            row2[x..x + LANES].try_into().expect("16-byte median block"),
            row2[x + 1..x + 1 + LANES]
                .try_into()
                .expect("16-byte median block"),
        ];
        dst[x..x + LANES].copy_from_slice(&median9_u8_blocks(values));
        x += LANES;
    }
    x
}

#[cfg(not(any(
    feature = "simd",
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
)))]
#[inline]
fn median9_u8_blocks(mut values: [[u8; 16]; 9]) -> [u8; 16] {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {{
            let a = values[$a];
            let b = values[$b];
            let mut low = [0u8; 16];
            let mut high = [0u8; 16];
            for lane in 0..16 {
                low[lane] = a[lane].min(b[lane]);
                high[lane] = a[lane].max(b[lane]);
            }
            values[$a] = low;
            values[$b] = high;
        }};
    }
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 1);
    sort_pair!(3, 4);
    sort_pair!(6, 7);
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 3);
    sort_pair!(5, 8);
    sort_pair!(4, 7);
    sort_pair!(3, 6);
    sort_pair!(1, 4);
    sort_pair!(2, 5);
    sort_pair!(4, 7);
    sort_pair!(4, 2);
    sort_pair!(6, 4);
    sort_pair!(4, 2);
    values[4]
}

/// Writes one clamp-border 3x3 gradient magnitude row and returns the backend
/// whose vector body ran; rows too narrow for it report `ScalarSpecialized`.
pub fn gradient_3x3_magnitude_u8_clamp_row(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> eidos_core::CvBackendKind {
    use eidos_core::CvBackendKind;
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    if len == 0 {
        return CvBackendKind::ScalarSpecialized;
    }
    dst[0] = gradient_3x3_magnitude_u8_clamp_pixel(mode, row0, row1, row2, 0, len);
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let (x, vector) = (
        neon::gradient_3x3_magnitude_u8_clamp_row(mode, row0, row1, row2, len, dst),
        crate::NEON_BACKEND,
    );
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let (x, vector) = x86::gradient_3x3_magnitude_u8_clamp_row(mode, row0, row1, row2, len, dst);
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
        ))
    ))]
    let (x, vector) = if crate::row_kernels::simd::gradient_is_preferred() {
        (
            crate::row_kernels::simd::gradient_3x3_magnitude_u8_clamp_interior(
                mode, row0, row1, row2, len, dst,
            ),
            CvBackendKind::PortableSimd,
        )
    } else {
        (1, CvBackendKind::ScalarSpecialized)
    };
    #[cfg(not(any(
        feature = "simd",
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
    )))]
    let (x, vector) = (1usize, CvBackendKind::ScalarSpecialized);
    let _ = gradient_3x3_magnitude_u8_clamp_scalar_interior(mode, row0, row1, row2, x, len, dst);
    if len > 1 {
        let last = len - 1;
        dst[last] = gradient_3x3_magnitude_u8_clamp_pixel(mode, row0, row1, row2, last, len);
    }
    if x > 1 {
        vector
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

fn gradient_3x3_magnitude_u8_clamp_scalar_interior(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    start: usize,
    len: usize,
    dst: &mut [u8],
) -> usize {
    let start = start.max(1);
    let end = len.saturating_sub(1);
    if start >= end {
        return start;
    }
    let top = &row0[start - 1..len];
    let middle = &row1[start - 1..len];
    let bottom = &row2[start - 1..len];
    let output = &mut dst[start..end];

    // On 32-bit scalar MCUs (no auto-vectorized 8-lane i16 SIMD), carry the two
    // left columns in registers so each interior pixel loads 3 bytes instead of
    // 8 (2.67x less flash-XIP/RAM traffic) and avoid i16 sign/zero extensions.
    #[cfg(target_pointer_width = "32")]
    {
        let count = output.len();
        if count == 0
            || top.len() < count + 2
            || middle.len() < count + 2
            || bottom.len() < count + 2
        {
            return start;
        }
        let mut tl = i32::from(top[0]);
        let mut tc = i32::from(top[1]);
        let mut ml = i32::from(middle[0]);
        let mut mc = i32::from(middle[1]);
        let mut bl = i32::from(bottom[0]);
        let mut bc = i32::from(bottom[1]);
        let top_r = &top[2..count + 2];
        let mid_r = &middle[2..count + 2];
        let bot_r = &bottom[2..count + 2];

        match mode {
            Gradient3x3MagnitudeMode::Sobel => {
                for i in 0..count {
                    let tr = i32::from(top_r[i]);
                    let mr = i32::from(mid_r[i]);
                    let br = i32::from(bot_r[i]);
                    let d1 = br - tl;
                    let d2 = tr - bl;
                    let gx = d1 + d2 + ((mr - ml) << 1);
                    let gy = d1 - d2 + ((bc - tc) << 1);
                    output[i] = ((gx.unsigned_abs() + gy.unsigned_abs()) >> 2).min(255) as u8;
                    tl = tc;
                    tc = tr;
                    ml = mc;
                    mc = mr;
                    bl = bc;
                    bc = br;
                }
            }
            Gradient3x3MagnitudeMode::Prewitt => {
                for i in 0..count {
                    let tr = i32::from(top_r[i]);
                    let mr = i32::from(mid_r[i]);
                    let br = i32::from(bot_r[i]);
                    let d1 = br - tl;
                    let d2 = tr - bl;
                    let gx = d1 + d2 + (mr - ml);
                    let gy = d1 - d2 + (bc - tc);
                    output[i] = ((gx.unsigned_abs() + gy.unsigned_abs()) / 3).min(255) as u8;
                    tl = tc;
                    tc = tr;
                    ml = mc;
                    mc = mr;
                    bl = bc;
                    bc = br;
                }
            }
            Gradient3x3MagnitudeMode::Scharr => {
                for i in 0..count {
                    let tr = i32::from(top_r[i]);
                    let mr = i32::from(mid_r[i]);
                    let br = i32::from(bot_r[i]);
                    let d1 = br - tl;
                    let d2 = tr - bl;
                    let gx = 3 * (d1 + d2) + 10 * (mr - ml);
                    let gy = 3 * (d1 - d2) + 10 * (bc - tc);
                    output[i] = ((gx.unsigned_abs() + gy.unsigned_abs()) >> 4).min(255) as u8;
                    tl = tc;
                    tc = tr;
                    ml = mc;
                    mc = mr;
                    bl = bc;
                    bc = br;
                }
            }
        }
        end
    }

    // On 64-bit targets, keep the loop-carried-dependency-free `i16` window
    // form so LLVM auto-vectorizes across 8-lane 128-bit registers.
    #[cfg(not(target_pointer_width = "32"))]
    {
        match mode {
            Gradient3x3MagnitudeMode::Sobel => {
                for (((top, middle), bottom), out) in top
                    .windows(3)
                    .zip(middle.windows(3))
                    .zip(bottom.windows(3))
                    .zip(output)
                {
                    let tl = i16::from(top[0]);
                    let tc = i16::from(top[1]);
                    let tr = i16::from(top[2]);
                    let ml = i16::from(middle[0]);
                    let mr = i16::from(middle[2]);
                    let bl = i16::from(bottom[0]);
                    let bc = i16::from(bottom[1]);
                    let br = i16::from(bottom[2]);
                    let gx = tr + 2 * mr + br - tl - 2 * ml - bl;
                    let gy = bl + 2 * bc + br - tl - 2 * tc - tr;
                    *out = ((gx.unsigned_abs() + gy.unsigned_abs()) / 4).min(255) as u8;
                }
            }
            Gradient3x3MagnitudeMode::Prewitt => {
                for (((top, middle), bottom), out) in top
                    .windows(3)
                    .zip(middle.windows(3))
                    .zip(bottom.windows(3))
                    .zip(output)
                {
                    let tl = i16::from(top[0]);
                    let tc = i16::from(top[1]);
                    let tr = i16::from(top[2]);
                    let ml = i16::from(middle[0]);
                    let mr = i16::from(middle[2]);
                    let bl = i16::from(bottom[0]);
                    let bc = i16::from(bottom[1]);
                    let br = i16::from(bottom[2]);
                    let gx = tr + mr + br - tl - ml - bl;
                    let gy = bl + bc + br - tl - tc - tr;
                    *out = ((gx.unsigned_abs() + gy.unsigned_abs()) / 3).min(255) as u8;
                }
            }
            Gradient3x3MagnitudeMode::Scharr => {
                for (((top, middle), bottom), out) in top
                    .windows(3)
                    .zip(middle.windows(3))
                    .zip(bottom.windows(3))
                    .zip(output)
                {
                    let tl = i16::from(top[0]);
                    let tc = i16::from(top[1]);
                    let tr = i16::from(top[2]);
                    let ml = i16::from(middle[0]);
                    let mr = i16::from(middle[2]);
                    let bl = i16::from(bottom[0]);
                    let bc = i16::from(bottom[1]);
                    let br = i16::from(bottom[2]);
                    let gx = 3 * tr + 10 * mr + 3 * br - 3 * tl - 10 * ml - 3 * bl;
                    let gy = 3 * bl + 10 * bc + 3 * br - 3 * tl - 10 * tc - 3 * tr;
                    *out = ((gx.unsigned_abs() + gy.unsigned_abs()) / 16).min(255) as u8;
                }
            }
        }
        end
    }
}

pub fn first_nonzero_u8(values: &[u8]) -> Option<usize> {
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        neon::first_nonzero_u8(values)
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        x86::first_nonzero_u8(values)
    }
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
    )))]
    {
        first_nonzero_u8_scalar(values)
    }
}

pub fn last_nonzero_u8(values: &[u8]) -> Option<usize> {
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        neon::last_nonzero_u8(values)
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        x86::last_nonzero_u8(values)
    }
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
    )))]
    {
        last_nonzero_u8_scalar(values)
    }
}

pub fn slice_has_nonzero_u8(values: &[u8]) -> bool {
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        neon::slice_has_nonzero_u8(values)
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        x86::slice_has_nonzero_u8(values)
    }
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
    )))]
    {
        slice_has_nonzero_u8_scalar(values)
    }
}

pub fn slice_has_zero_u8(values: &[u8]) -> bool {
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    {
        neon::slice_has_zero_u8(values)
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        x86::slice_has_zero_u8(values)
    }
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
    )))]
    {
        slice_has_zero_u8_scalar(values)
    }
}

#[inline]
pub fn row_all_zero_u8(row: &[u8], width: usize) -> bool {
    !slice_has_nonzero_u8(&row[..width])
}

#[inline]
pub fn row_all_nonzero_u8(row: &[u8], width: usize) -> bool {
    !slice_has_zero_u8(&row[..width])
}
