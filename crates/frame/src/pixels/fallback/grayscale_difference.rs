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
    dst[0] =
        hysteresis_state_to_mask_pixel(weak, strong, prev_state, current_state, next_state, len, 0);
    let mut x = 1usize;
    while x + 1 < len {
        dst[x] = hysteresis_state_to_mask_interior_pixel(
            weak,
            strong,
            prev_state,
            current_state,
            next_state,
            x,
        );
        x += 1;
    }
    if len > 1 {
        let last = len - 1;
        dst[last] = hysteresis_state_to_mask_pixel(
            weak,
            strong,
            prev_state,
            current_state,
            next_state,
            len,
            last,
        );
    }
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
    let len = mask.len().min(gradient.len());
    if min_gradient == 0 {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::gate_mask_by_threshold_row(&mut mask[..len], &gradient[..len], min_gradient);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::gate_mask_by_threshold_row(&mut mask[..len], &gradient[..len], min_gradient);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let start = 0usize;
    for x in start..len {
        if gradient[x] < min_gradient {
            mask[x] = 0;
        }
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
    binary_morphology_3x3_inner_row_scalar(
        mode,
        &prev[..len],
        &curr[..len],
        &next[..len],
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
    for (x, value) in dst
        .iter_mut()
        .enumerate()
        .take(len.saturating_sub(1))
        .skip(1)
    {
        let n = neighborhood_3x3_u8_clamp(prev, curr, next, x, len)
            .expect("grayscale morphology 3x3 caller validates row width");
        let min_value = n.values.iter().copied().min().expect("3x3 min");
        let max_value = n.values.iter().copied().max().expect("3x3 max");
        *value = match mode {
            GrayscaleMorphology3x3Mode::Max => max_value,
            GrayscaleMorphology3x3Mode::Min => min_value,
            GrayscaleMorphology3x3Mode::Gradient => max_value.saturating_sub(min_value),
        };
    }
}

pub fn swap_rgb_bgr_packed_row(channels: PackedChannels, width: usize, src: &[u8], dst: &mut [u8]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::swap_rgb_bgr_packed_row(channels, width, src, dst) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::swap_rgb_bgr_packed_row(channels, width, src, dst) {
            return;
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

