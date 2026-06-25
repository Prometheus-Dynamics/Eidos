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

pub fn threshold_packed_luma_row(
    channels: PackedChannels,
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(src.len() / channels.bytes_per_pixel());
    if level == 0 {
        dst[..len].fill(255);
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::threshold_packed_luma_row(channels, level, len, src, dst) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::threshold_packed_luma_row(channels, level, len, src, dst) {
            return;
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
}

pub fn threshold_luma_native_row(level: u8, src: &[u8], dst: &mut [u8]) {
    let len = src.len().min(dst.len());
    if level == 0 {
        dst[..len].fill(255);
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::threshold_luma_native_row(level, &src[..len], &mut dst[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::threshold_luma_native_row(level, &src[..len], &mut dst[..len]) {
            return;
        }
    }
    threshold_luma_native_row_scalar(level, &src[..len], &mut dst[..len]);
}

pub fn threshold_luma_strided_row(
    level: u8,
    stride: usize,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    if stride == 0 {
        return;
    }
    let len = width.min(dst.len()).min(src.len() / stride);
    if level == 0 {
        dst[..len].fill(255);
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::threshold_luma_strided_row(level, stride, len, src, &mut dst[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::threshold_luma_strided_row(level, stride, len, src, &mut dst[..len]) {
            return;
        }
    }
    threshold_luma_strided_row_scalar(level, stride, len, src, &mut dst[..len]);
}

pub fn range_mask_u8_row(
    min_value: u8,
    max_value: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 range mask source row is shorter than visible width",
    })?;
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::range_mask_u8_row(min_value, max_value, src, &mut dst[..len]);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::range_mask_u8_row(min_value, max_value, src, &mut dst[..len]);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let start = 0usize;
    for (src, dst) in src[start..].iter().zip(dst[start..].iter_mut()) {
        *dst = 0u8.wrapping_sub((min_value <= *src && *src <= max_value) as u8);
    }
    Ok(len)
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
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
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
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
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
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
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
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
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
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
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
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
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
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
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
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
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

