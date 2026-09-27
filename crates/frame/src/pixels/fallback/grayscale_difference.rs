pub fn grayscale_arithmetic_native_row(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    if threshold == Some(0) {
        dst[..len].fill(255);
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::grayscale_arithmetic_native_row(
            mode,
            threshold,
            &lhs[..len],
            &rhs[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::grayscale_arithmetic_native_row(
            mode,
            threshold,
            &lhs[..len],
            &rhs[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        ))
    ))]
    if mode == GrayscaleArithmeticMode::AbsDiff
        && threshold.is_none()
        && crate::row_kernels::simd::is_preferred_u8_backend()
    {
        crate::row_kernels::simd::absdiff_u8(&lhs[..len], &rhs[..len], &mut dst[..len]);
        return;
    }
    grayscale_arithmetic_native_row_scalar(
        mode,
        threshold,
        &lhs[..len],
        &rhs[..len],
        &mut dst[..len],
    );
}

pub fn grayscale_arithmetic_strided_row(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    stride: usize,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    if stride == 0 {
        return;
    }
    let len = width
        .min(dst.len())
        .min(lhs.len() / stride)
        .min(rhs.len() / stride);
    if threshold == Some(0) {
        dst[..len].fill(255);
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::grayscale_arithmetic_strided_row(
            mode,
            threshold,
            stride,
            len,
            lhs,
            rhs,
            &mut dst[..len],
        ) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::grayscale_arithmetic_strided_row(
            mode,
            threshold,
            stride,
            len,
            lhs,
            rhs,
            &mut dst[..len],
        ) {
            return;
        }
    }
    grayscale_arithmetic_strided_row_scalar(
        mode,
        threshold,
        stride,
        len,
        lhs,
        rhs,
        &mut dst[..len],
    );
}

pub fn sum_abs_diff_native_row(prev: &[u8], current: &[u8]) -> u64 {
    let len = prev.len().min(current.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if let Some(sum) = neon::sum_abs_diff_native_row(&prev[..len], &current[..len]) {
            return sum;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if let Some(sum) = x86::sum_abs_diff_native_row(&prev[..len], &current[..len]) {
            return sum;
        }
    }
    sum_abs_diff_native_row_scalar(&prev[..len], &current[..len])
}

pub fn sum_abs_diff_luma_strided_row(
    stride: usize,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    if stride == 0 {
        return 0;
    }
    let len = width.min(prev.len() / stride).min(current.len() / stride);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if let Some(sum) = neon::sum_abs_diff_luma_strided_row(stride, len, prev, current) {
            return sum;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if let Some(sum) = x86::sum_abs_diff_luma_strided_row(stride, len, prev, current) {
            return sum;
        }
    }
    sum_abs_diff_luma_strided_row_scalar(stride, len, prev, current)
}

pub fn sum_abs_diff_packed_luma_row(
    channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width
        .min(prev.len() / channels.bytes_per_pixel())
        .min(current.len() / channels.bytes_per_pixel());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if let Some(sum) = neon::sum_abs_diff_packed_luma_row(channels, len, prev, current) {
            return sum;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if let Some(sum) = x86::sum_abs_diff_packed_luma_row(channels, len, prev, current) {
            return sum;
        }
    }
    match channels {
        PackedChannels::Rgb => {
            sum_abs_diff_packed_luma_row_layout::<3, 0, 1, 2>(len, prev, current)
        }
        PackedChannels::Bgr => {
            sum_abs_diff_packed_luma_row_layout::<3, 2, 1, 0>(len, prev, current)
        }
        PackedChannels::Rgba => {
            sum_abs_diff_packed_luma_row_layout::<4, 0, 1, 2>(len, prev, current)
        }
        PackedChannels::Bgra => {
            sum_abs_diff_packed_luma_row_layout::<4, 2, 1, 0>(len, prev, current)
        }
    }
}

pub fn sum_abs_diff_packed_luma_pair_row(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    if prev_channels == current_channels {
        return sum_abs_diff_packed_luma_row(prev_channels, width, prev, current);
    }
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Bgr) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 3, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Rgb, PackedChannels::Rgba) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 4, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Rgb, PackedChannels::Bgra) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 4, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Bgr, PackedChannels::Rgb) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 3, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Bgr, PackedChannels::Rgba) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 4, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Bgr, PackedChannels::Bgra) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 4, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Rgba, PackedChannels::Rgb) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 3, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Rgba, PackedChannels::Bgr) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 3, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Rgba, PackedChannels::Bgra) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 4, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Bgra, PackedChannels::Rgb) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 3, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Bgra, PackedChannels::Bgr) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 3, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Bgra, PackedChannels::Rgba) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 4, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Rgb, PackedChannels::Rgb)
        | (PackedChannels::Bgr, PackedChannels::Bgr)
        | (PackedChannels::Rgba, PackedChannels::Rgba)
        | (PackedChannels::Bgra, PackedChannels::Bgra) => {
            sum_abs_diff_packed_luma_row(prev_channels, width, prev, current)
        }
    }
}

pub fn abs_diff_packed_luma_row(
    channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / channels.bytes_per_pixel())
        .min(current.len() / channels.bytes_per_pixel());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::abs_diff_packed_luma_row(channels, len, prev, current, &mut dst[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::abs_diff_packed_luma_row(channels, len, prev, current, &mut dst[..len]) {
            return;
        }
    }
    match channels {
        PackedChannels::Rgb => {
            abs_diff_packed_luma_row_layout::<3, 0, 1, 2>(len, prev, current, dst)
        }
        PackedChannels::Bgr => {
            abs_diff_packed_luma_row_layout::<3, 2, 1, 0>(len, prev, current, dst)
        }
        PackedChannels::Rgba => {
            abs_diff_packed_luma_row_layout::<4, 0, 1, 2>(len, prev, current, dst)
        }
        PackedChannels::Bgra => {
            abs_diff_packed_luma_row_layout::<4, 2, 1, 0>(len, prev, current, dst)
        }
    }
}

pub fn abs_diff_packed_luma_pair_row(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    if prev_channels == current_channels {
        abs_diff_packed_luma_row(prev_channels, width, prev, current, dst);
        return;
    }
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Bgr) => {
            abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 3, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Rgba) => {
            abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 4, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Bgra) => {
            abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 4, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgb) => {
            abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 3, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgba) => {
            abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 4, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Bgra) => {
            abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 4, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Rgb) => {
            abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 3, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgr) => {
            abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 3, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgra) => {
            abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 4, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgb) => {
            abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 3, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Bgr) => {
            abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 3, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgba) => {
            abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 4, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Rgb)
        | (PackedChannels::Bgr, PackedChannels::Bgr)
        | (PackedChannels::Rgba, PackedChannels::Rgba)
        | (PackedChannels::Bgra, PackedChannels::Bgra) => {
            abs_diff_packed_luma_row(prev_channels, width, prev, current, dst)
        }
    }
}

pub fn threshold_state_native_row(
    low: u8,
    high: u8,
    prev: &[u8],
    current: &[u8],
    state: &mut [u8],
) {
    let len = prev.len().min(current.len()).min(state.len());
    for x in 0..len {
        state[x] = threshold_state_from_delta(current[x].abs_diff(prev[x]), low, high);
    }
}

pub fn threshold_state_strided_row(
    low: u8,
    high: u8,
    stride: usize,
    width: usize,
    prev: &[u8],
    current: &[u8],
    state: &mut [u8],
) {
    if stride == 0 {
        return;
    }
    let len = width
        .min(state.len())
        .min(prev.len() / stride)
        .min(current.len() / stride);
    for (x, value) in state.iter_mut().enumerate().take(len) {
        let offset = x * stride;
        *value = threshold_state_from_delta(current[offset].abs_diff(prev[offset]), low, high);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn threshold_state_packed_luma_pair_row(
    low: u8,
    high: u8,
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    state: &mut [u8],
) {
    macro_rules! run {
        ($pbpp:expr, $pr:expr, $pg:expr, $pb:expr, $cbpp:expr, $cr:expr, $cg:expr, $cb:expr) => {
            threshold_state_packed_luma_pair_row_layout::<
                $pbpp, $pr, $pg, $pb, $cbpp, $cr, $cg, $cb,
            >(low, high, width, prev, current, state)
        };
    }
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => run!(3, 0, 1, 2, 3, 0, 1, 2),
        (PackedChannels::Rgb, PackedChannels::Bgr) => run!(3, 0, 1, 2, 3, 2, 1, 0),
        (PackedChannels::Rgb, PackedChannels::Rgba) => run!(3, 0, 1, 2, 4, 0, 1, 2),
        (PackedChannels::Rgb, PackedChannels::Bgra) => run!(3, 0, 1, 2, 4, 2, 1, 0),
        (PackedChannels::Bgr, PackedChannels::Rgb) => run!(3, 2, 1, 0, 3, 0, 1, 2),
        (PackedChannels::Bgr, PackedChannels::Bgr) => run!(3, 2, 1, 0, 3, 2, 1, 0),
        (PackedChannels::Bgr, PackedChannels::Rgba) => run!(3, 2, 1, 0, 4, 0, 1, 2),
        (PackedChannels::Bgr, PackedChannels::Bgra) => run!(3, 2, 1, 0, 4, 2, 1, 0),
        (PackedChannels::Rgba, PackedChannels::Rgb) => run!(4, 0, 1, 2, 3, 0, 1, 2),
        (PackedChannels::Rgba, PackedChannels::Bgr) => run!(4, 0, 1, 2, 3, 2, 1, 0),
        (PackedChannels::Rgba, PackedChannels::Rgba) => run!(4, 0, 1, 2, 4, 0, 1, 2),
        (PackedChannels::Rgba, PackedChannels::Bgra) => run!(4, 0, 1, 2, 4, 2, 1, 0),
        (PackedChannels::Bgra, PackedChannels::Rgb) => run!(4, 2, 1, 0, 3, 0, 1, 2),
        (PackedChannels::Bgra, PackedChannels::Bgr) => run!(4, 2, 1, 0, 3, 2, 1, 0),
        (PackedChannels::Bgra, PackedChannels::Rgba) => run!(4, 2, 1, 0, 4, 0, 1, 2),
        (PackedChannels::Bgra, PackedChannels::Bgra) => run!(4, 2, 1, 0, 4, 2, 1, 0),
    }
}

pub fn hysteresis_state_to_mask_row(
    weak: u8,
    strong: u8,
    prev_state: &[u8],
    current_state: &[u8],
    next_state: &[u8],
    width: usize,
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev_state.len())
        .min(current_state.len())
        .min(next_state.len());
    if len == 0 {
        return;
    }

    let weak_lanes = splat_byte_u64(weak);
    let strong_lanes = splat_byte_u64(strong);
    let last = len - 1;
    dst[0] = hysteresis_state_to_mask_scalar_pixel(
        weak,
        strong,
        prev_state,
        current_state,
        next_state,
        len,
        0,
    );
    if len == 1 {
        return;
    }

    let mut x = 1usize;
    while x + 8 < len {
        let current_word = read_u64(current_state, x);
        let current_strong = equal_byte_mask_u64(current_word, strong_lanes);
        let low_mask = current_strong | equal_byte_mask_u64(current_word, weak_lanes);
        let strong_neighborhood =
            hysteresis_horizontal_strong_mask_u64(prev_state, x, strong, strong_lanes)
                | horizontal_dilate_byte_mask_u64(
                    current_strong,
                    current_state[x - 1] == strong,
                    current_state[x + 8] == strong,
                )
                | hysteresis_horizontal_strong_mask_u64(next_state, x, strong, strong_lanes);
        dst[x..x + 8].copy_from_slice(&(low_mask & strong_neighborhood).to_ne_bytes());
        x += 8;
    }
    while x < last {
        dst[x] = hysteresis_state_to_mask_scalar_pixel(
            weak,
            strong,
            prev_state,
            current_state,
            next_state,
            len,
            x,
        );
        x += 1;
    }
    dst[last] = hysteresis_state_to_mask_scalar_pixel(
        weak,
        strong,
        prev_state,
        current_state,
        next_state,
        len,
        last,
    );
}

#[inline(never)]
pub fn hysteresis_state_to_mask_row_pair(
    weak: u8,
    strong: u8,
    prev_state: &[u8],
    current_state: &[u8],
    next_state: &[u8],
    after_next_state: &[u8],
    width: usize,
    current_dst: &mut [u8],
    next_dst: &mut [u8],
) {
    let len = width
        .min(current_dst.len())
        .min(next_dst.len())
        .min(prev_state.len())
        .min(current_state.len())
        .min(next_state.len())
        .min(after_next_state.len());
    if len == 0 {
        return;
    }

    let weak_lanes = splat_byte_u64(weak);
    let strong_lanes = splat_byte_u64(strong);
    let last = len - 1;
    current_dst[0] = hysteresis_state_to_mask_scalar_pixel(
        weak,
        strong,
        prev_state,
        current_state,
        next_state,
        len,
        0,
    );
    next_dst[0] = hysteresis_state_to_mask_scalar_pixel(
        weak,
        strong,
        current_state,
        next_state,
        after_next_state,
        len,
        0,
    );
    if len == 1 {
        return;
    }

    let mut x = 1usize;
    while x + 8 < len {
        let prev_word = read_u64(prev_state, x);
        let current_word = read_u64(current_state, x);
        let next_word = read_u64(next_state, x);
        let after_next_word = read_u64(after_next_state, x);

        let prev_strong = equal_byte_mask_u64(prev_word, strong_lanes);
        let current_strong = equal_byte_mask_u64(current_word, strong_lanes);
        let next_strong = equal_byte_mask_u64(next_word, strong_lanes);
        let after_next_strong = equal_byte_mask_u64(after_next_word, strong_lanes);
        let prev_neighborhood = horizontal_dilate_byte_mask_u64(
            prev_strong,
            prev_state[x - 1] == strong,
            prev_state[x + 8] == strong,
        );
        let current_neighborhood = horizontal_dilate_byte_mask_u64(
            current_strong,
            current_state[x - 1] == strong,
            current_state[x + 8] == strong,
        );
        let next_neighborhood = horizontal_dilate_byte_mask_u64(
            next_strong,
            next_state[x - 1] == strong,
            next_state[x + 8] == strong,
        );
        let after_next_neighborhood = horizontal_dilate_byte_mask_u64(
            after_next_strong,
            after_next_state[x - 1] == strong,
            after_next_state[x + 8] == strong,
        );
        let current_low = current_strong | equal_byte_mask_u64(current_word, weak_lanes);
        let next_low = next_strong | equal_byte_mask_u64(next_word, weak_lanes);
        current_dst[x..x + 8].copy_from_slice(
            &(current_low & (prev_neighborhood | current_neighborhood | next_neighborhood))
                .to_ne_bytes(),
        );
        next_dst[x..x + 8].copy_from_slice(
            &(next_low & (current_neighborhood | next_neighborhood | after_next_neighborhood))
                .to_ne_bytes(),
        );
        x += 8;
    }
    while x < last {
        current_dst[x] = hysteresis_state_to_mask_scalar_pixel(
            weak,
            strong,
            prev_state,
            current_state,
            next_state,
            len,
            x,
        );
        next_dst[x] = hysteresis_state_to_mask_scalar_pixel(
            weak,
            strong,
            current_state,
            next_state,
            after_next_state,
            len,
            x,
        );
        x += 1;
    }
    current_dst[last] = hysteresis_state_to_mask_scalar_pixel(
        weak,
        strong,
        prev_state,
        current_state,
        next_state,
        len,
        last,
    );
    next_dst[last] = hysteresis_state_to_mask_scalar_pixel(
        weak,
        strong,
        current_state,
        next_state,
        after_next_state,
        len,
        last,
    );
}

/// Converts two adjacent rows from the fixed threshold-state representation
/// emitted by `threshold_state_*`: none = 0, weak = 1, strong = 2.
///
/// This is separate from `hysteresis_state_to_mask_row_pair` because that
/// generic primitive accepts arbitrary state values and weak/strong markers.
#[doc(hidden)]
#[inline(never)]
pub fn hysteresis_ternary_state_to_mask_row_pair(
    prev_state: &[u8],
    current_state: &[u8],
    next_state: &[u8],
    after_next_state: &[u8],
    width: usize,
    current_dst: &mut [u8],
    next_dst: &mut [u8],
) {
    const WEAK: u8 = 1;
    const STRONG: u8 = 2;
    const LOW_LANE_BITS: u64 = 0x0101_0101_0101_0101;

    let len = width
        .min(current_dst.len())
        .min(next_dst.len())
        .min(prev_state.len())
        .min(current_state.len())
        .min(next_state.len())
        .min(after_next_state.len());
    if len == 0 {
        return;
    }

    let last = len - 1;
    current_dst[0] = hysteresis_state_to_mask_scalar_pixel(
        WEAK,
        STRONG,
        prev_state,
        current_state,
        next_state,
        len,
        0,
    );
    next_dst[0] = hysteresis_state_to_mask_scalar_pixel(
        WEAK,
        STRONG,
        current_state,
        next_state,
        after_next_state,
        len,
        0,
    );
    if len == 1 {
        return;
    }

    let mut x = 1usize;
    while x + 8 < len {
        let prev_word = read_u64(prev_state, x);
        let current_word = read_u64(current_state, x);
        let next_word = read_u64(next_state, x);
        let after_next_word = read_u64(after_next_state, x);

        let prev_neighborhood = ternary_horizontal_strong_lane_bits_u64(
            read_u64(prev_state, x - 1),
            prev_word,
            read_u64(prev_state, x + 1),
        );
        let current_neighborhood = ternary_horizontal_strong_lane_bits_u64(
            read_u64(current_state, x - 1),
            current_word,
            read_u64(current_state, x + 1),
        );
        let next_neighborhood = ternary_horizontal_strong_lane_bits_u64(
            read_u64(next_state, x - 1),
            next_word,
            read_u64(next_state, x + 1),
        );
        let after_next_neighborhood = ternary_horizontal_strong_lane_bits_u64(
            read_u64(after_next_state, x - 1),
            after_next_word,
            read_u64(after_next_state, x + 1),
        );
        let current_low = (current_word | (current_word >> 1)) & LOW_LANE_BITS;
        let next_low = (next_word | (next_word >> 1)) & LOW_LANE_BITS;
        let current_hit =
            current_low & (prev_neighborhood | current_neighborhood | next_neighborhood);
        let next_hit =
            next_low & (current_neighborhood | next_neighborhood | after_next_neighborhood);

        current_dst[x..x + 8]
            .copy_from_slice(&current_hit.wrapping_mul(u64::from(u8::MAX)).to_ne_bytes());
        next_dst[x..x + 8]
            .copy_from_slice(&next_hit.wrapping_mul(u64::from(u8::MAX)).to_ne_bytes());
        x += 8;
    }
    while x < last {
        current_dst[x] = hysteresis_state_to_mask_scalar_pixel(
            WEAK,
            STRONG,
            prev_state,
            current_state,
            next_state,
            len,
            x,
        );
        next_dst[x] = hysteresis_state_to_mask_scalar_pixel(
            WEAK,
            STRONG,
            current_state,
            next_state,
            after_next_state,
            len,
            x,
        );
        x += 1;
    }
    current_dst[last] = hysteresis_state_to_mask_scalar_pixel(
        WEAK,
        STRONG,
        prev_state,
        current_state,
        next_state,
        len,
        last,
    );
    next_dst[last] = hysteresis_state_to_mask_scalar_pixel(
        WEAK,
        STRONG,
        current_state,
        next_state,
        after_next_state,
        len,
        last,
    );
}

#[inline(always)]
fn hysteresis_horizontal_strong_mask_u64(
    row: &[u8],
    x: usize,
    strong: u8,
    strong_lanes: u64,
) -> u64 {
    horizontal_dilate_byte_mask_u64(
        equal_byte_mask_u64(read_u64(row, x), strong_lanes),
        row[x - 1] == strong,
        row[x + 8] == strong,
    )
}

#[inline(always)]
fn horizontal_dilate_byte_mask_u64(center: u64, left: bool, right: bool) -> u64 {
    let left = u64::from(0u8.wrapping_sub(left as u8));
    let right = u64::from(0u8.wrapping_sub(right as u8));
    #[cfg(target_endian = "little")]
    {
        center | (center << 8) | (center >> 8) | left | (right << 56)
    }
    #[cfg(target_endian = "big")]
    {
        center | (center >> 8) | (center << 8) | (left << 56) | right
    }
}

#[inline(always)]
fn ternary_horizontal_strong_lane_bits_u64(left: u64, center: u64, right: u64) -> u64 {
    const LOW_LANE_BITS: u64 = 0x0101_0101_0101_0101;
    ((left | center | right) >> 1) & LOW_LANE_BITS
}

#[inline(always)]
fn hysteresis_state_to_mask_scalar_pixel(
    weak: u8,
    strong: u8,
    prev_state: &[u8],
    current_state: &[u8],
    next_state: &[u8],
    len: usize,
    x: usize,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x.saturating_add(1).min(len - 1);
    let current = current_state[x];
    let low = (current == weak) | (current == strong);
    let strong_neighborhood = (prev_state[x0] == strong)
        | (prev_state[x] == strong)
        | (prev_state[x1] == strong)
        | (current_state[x0] == strong)
        | (current == strong)
        | (current_state[x1] == strong)
        | (next_state[x0] == strong)
        | (next_state[x] == strong)
        | (next_state[x1] == strong);
    0u8.wrapping_sub((low & strong_neighborhood) as u8)
}

#[allow(clippy::too_many_arguments)]
pub fn grayscale_arithmetic_packed_luma_pair_row(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs_channels: PackedChannels,
    rhs_channels: PackedChannels,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    if threshold == Some(0) {
        let len = width
            .min(dst.len())
            .min(lhs.len() / lhs_channels.bytes_per_pixel())
            .min(rhs.len() / rhs_channels.bytes_per_pixel());
        dst[..len].fill(255);
        return;
    }
    if mode == GrayscaleArithmeticMode::AbsDiff
        && let Some(threshold) = threshold
    {
        packed_luma_difference_mask_row(
            lhs_channels,
            rhs_channels,
            width,
            LumaDifferenceMode::Absolute,
            threshold - 1,
            lhs,
            rhs,
            dst,
        );
        return;
    }
    if mode == GrayscaleArithmeticMode::AbsDiff && threshold.is_none() {
        abs_diff_packed_luma_pair_row(lhs_channels, rhs_channels, width, lhs, rhs, dst);
        return;
    }
    macro_rules! run {
        ($lbpp:expr, $lr:expr, $lg:expr, $lb:expr, $rbpp:expr, $rr:expr, $rg:expr, $rb:expr) => {
            grayscale_arithmetic_packed_luma_pair_row_layout::<
                $lbpp,
                $lr,
                $lg,
                $lb,
                $rbpp,
                $rr,
                $rg,
                $rb,
            >(mode, threshold, width, lhs, rhs, dst)
        };
    }
    match (lhs_channels, rhs_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => {
            grayscale_arithmetic_packed_luma_same_layout_row::<3, 0, 1, 2>(
                mode, threshold, width, lhs, rhs, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Bgr) => run!(3, 0, 1, 2, 3, 2, 1, 0),
        (PackedChannels::Rgb, PackedChannels::Rgba) => run!(3, 0, 1, 2, 4, 0, 1, 2),
        (PackedChannels::Rgb, PackedChannels::Bgra) => run!(3, 0, 1, 2, 4, 2, 1, 0),
        (PackedChannels::Bgr, PackedChannels::Rgb) => run!(3, 2, 1, 0, 3, 0, 1, 2),
        (PackedChannels::Bgr, PackedChannels::Bgr) => {
            grayscale_arithmetic_packed_luma_same_layout_row::<3, 2, 1, 0>(
                mode, threshold, width, lhs, rhs, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgba) => run!(3, 2, 1, 0, 4, 0, 1, 2),
        (PackedChannels::Bgr, PackedChannels::Bgra) => run!(3, 2, 1, 0, 4, 2, 1, 0),
        (PackedChannels::Rgba, PackedChannels::Rgb) => run!(4, 0, 1, 2, 3, 0, 1, 2),
        (PackedChannels::Rgba, PackedChannels::Bgr) => run!(4, 0, 1, 2, 3, 2, 1, 0),
        (PackedChannels::Rgba, PackedChannels::Rgba) => {
            grayscale_arithmetic_packed_luma_same_layout_row::<4, 0, 1, 2>(
                mode, threshold, width, lhs, rhs, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgra) => run!(4, 0, 1, 2, 4, 2, 1, 0),
        (PackedChannels::Bgra, PackedChannels::Rgb) => run!(4, 2, 1, 0, 3, 0, 1, 2),
        (PackedChannels::Bgra, PackedChannels::Bgr) => run!(4, 2, 1, 0, 3, 2, 1, 0),
        (PackedChannels::Bgra, PackedChannels::Rgba) => run!(4, 2, 1, 0, 4, 0, 1, 2),
        (PackedChannels::Bgra, PackedChannels::Bgra) => {
            grayscale_arithmetic_packed_luma_same_layout_row::<4, 2, 1, 0>(
                mode, threshold, width, lhs, rhs, dst,
            )
        }
    }
}

pub fn combine_binary_mask_row(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::combine_binary_mask_row(mode, &lhs[..len], &rhs[..len], &mut dst[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::combine_binary_mask_row(mode, &lhs[..len], &rhs[..len], &mut dst[..len]) {
            return;
        }
    }
    combine_binary_mask_row_scalar(mode, &lhs[..len], &rhs[..len], &mut dst[..len]);
}

pub fn invert_mask_row(row: &mut [u8]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::invert_mask_row(row) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::invert_mask_row(row) {
            return;
        }
    }
    invert_mask_row_scalar(row);
}

pub fn gate_mask_by_threshold_row(mask: &mut [u8], gradient: &[u8], min_gradient: u8) {
    gate_mask_by_threshold_row_with_backend(mask, gradient, min_gradient);
}

/// [`gate_mask_by_threshold_row`] that also returns the backend that ran: the
/// SIMD backend when its leaf gated any bytes, otherwise scalar.
pub fn gate_mask_by_threshold_row_with_backend(
    mask: &mut [u8],
    gradient: &[u8],
    min_gradient: u8,
) -> eidos_core::CvBackendKind {
    let len = mask.len().min(gradient.len());
    if min_gradient == 0 {
        return eidos_core::CvBackendKind::Scalar;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let (start, simd_backend) = (
        neon::gate_mask_by_threshold_row(&mut mask[..len], &gradient[..len], min_gradient),
        eidos_core::CvBackendKind::Neon,
    );
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let (start, simd_backend) = (
        x86::gate_mask_by_threshold_row(&mut mask[..len], &gradient[..len], min_gradient),
        eidos_core::CvBackendKind::X86Sse2,
    );
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let (start, simd_backend) = (0usize, eidos_core::CvBackendKind::Scalar);
    for x in start..len {
        if gradient[x] < min_gradient {
            mask[x] = 0;
        }
    }
    if start != 0 {
        simd_backend
    } else {
        eidos_core::CvBackendKind::Scalar
    }
}

pub fn binary_morphology_3x3_inner_row(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(curr.len()).min(next.len()).min(dst.len());
    if len < 3 {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::binary_morphology_3x3_inner_row(
            mode,
            &prev[..len],
            &curr[..len],
            &next[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::binary_morphology_3x3_inner_row(
            mode,
            &prev[..len],
            &curr[..len],
            &next[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        ))
    ))]
    let start = crate::row_kernels::simd::binary_morphology_3x3_u8_inner_row(
        mode,
        &prev[..len],
        &curr[..len],
        &next[..len],
        &mut dst[..len],
    );
    #[cfg(not(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        ))
    )))]
    let start = 1usize;
    binary_morphology_3x3_inner_row_scalar(
        mode,
        &prev[..len],
        &curr[..len],
        &next[..len],
        start,
        &mut dst[..len],
    );
}

pub fn grayscale_morphology_3x3_inner_row(
    mode: GrayscaleMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(curr.len()).min(next.len()).min(dst.len());
    if len < 3 {
        return;
    }
    let prev = &prev[..len];
    let curr = &curr[..len];
    let next = &next[..len];
    let dst = &mut dst[..len];
    match mode {
        GrayscaleMorphology3x3Mode::Max => {
            grayscale_morphology_3x3_inner_row_static::<false, true>(prev, curr, next, dst)
        }
        GrayscaleMorphology3x3Mode::Min => {
            grayscale_morphology_3x3_inner_row_static::<true, false>(prev, curr, next, dst)
        }
        GrayscaleMorphology3x3Mode::Gradient => {
            grayscale_morphology_3x3_inner_row_static::<true, true>(prev, curr, next, dst)
        }
    }
}

#[inline]
fn grayscale_morphology_3x3_inner_row_static<const NEED_MIN: bool, const NEED_MAX: bool>(
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) {
    debug_assert!(NEED_MIN || NEED_MAX);
    debug_assert_eq!(prev.len(), curr.len());
    debug_assert_eq!(prev.len(), next.len());
    debug_assert_eq!(prev.len(), dst.len());
    let len = dst.len();
    let mut x = 1;
    while x + 1 < len {
        let top_left = prev[x - 1];
        let top = prev[x];
        let top_right = prev[x + 1];
        let middle_left = curr[x - 1];
        let center = curr[x];
        let middle_right = curr[x + 1];
        let bottom_left = next[x - 1];
        let bottom = next[x];
        let bottom_right = next[x + 1];

        let min_value = if NEED_MIN {
            let top_min = top_left.min(top).min(top_right);
            let middle_min = middle_left.min(center).min(middle_right);
            let bottom_min = bottom_left.min(bottom).min(bottom_right);
            top_min.min(middle_min).min(bottom_min)
        } else {
            0
        };
        let max_value = if NEED_MAX {
            let top_max = top_left.max(top).max(top_right);
            let middle_max = middle_left.max(center).max(middle_right);
            let bottom_max = bottom_left.max(bottom).max(bottom_right);
            top_max.max(middle_max).max(bottom_max)
        } else {
            0
        };

        dst[x] = if NEED_MIN && NEED_MAX {
            max_value.saturating_sub(min_value)
        } else if NEED_MIN {
            min_value
        } else {
            max_value
        };
        x += 1;
    }
}

pub fn swap_rgb_bgr_packed_row(channels: PackedChannels, width: usize, src: &[u8], dst: &mut [u8]) {
    swap_rgb_bgr_packed_row_with_backend(channels, width, src, dst);
}

/// [`swap_rgb_bgr_packed_row`], returning the backend that wrote the row.
pub fn swap_rgb_bgr_packed_row_with_backend(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> eidos_core::CvBackendKind {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::swap_rgb_bgr_packed_row(channels, width, src, dst) {
            return eidos_core::CvBackendKind::Neon;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::swap_rgb_bgr_packed_row(channels, width, src, dst) {
            return eidos_core::CvBackendKind::X86Ssse3;
        }
    }
    match channels {
        PackedChannels::Rgb | PackedChannels::Bgr => {
            swap_rgb_bgr_packed_row_layout::<3>(width, src, dst)
        }
        PackedChannels::Rgba | PackedChannels::Bgra => {
            swap_rgb_bgr_packed_row_layout::<4>(width, src, dst)
        }
    }
    eidos_core::CvBackendKind::ScalarSpecialized
}

pub fn alpha_premultiply_packed_row(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
) -> bool {
    if !matches!(channels, PackedChannels::Rgba | PackedChannels::Bgra) {
        return false;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::alpha_premultiply_packed_row(channels, width, row) {
            return true;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::alpha_premultiply_packed_row(channels, width, row) {
            return true;
        }
    }
    alpha_premultiply_packed_row_scalar(width, row);
    true
}

pub fn alpha_unpremultiply_packed_row(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
) -> bool {
    if !matches!(channels, PackedChannels::Rgba | PackedChannels::Bgra) {
        return false;
    }
    alpha_unpremultiply_packed_row_scalar(width, row, alpha_unpremultiply_table());
    true
}
