#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn adaptive_mean_radius3_packed_rows_u16(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    channels: PackedChannels,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
    polarity: ThresholdPolarity,
) -> EidosResult<()> {
    const RADIUS: usize = 3;
    const RING_ROWS: usize = RADIUS * 2 + 1;
    let height = src.len();
    let width = src.width();
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    luma_row_ring.resize(width.saturating_mul(RING_ROWS), 0);
    luma_row_tags.clear();
    luma_row_tags.resize(RING_ROWS, usize::MAX);
    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = RADIUS.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let src_row = ensure_adaptive_mean_packed_luma_row(
                &src,
                width,
                yy,
                bpp,
                offsets,
                luma_row_ring,
                luma_row_tags,
            )?;
            add_luma_row_u16(src_row, column_sums);
        }
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let src_row = match ensure_adaptive_mean_packed_luma_row(
                &src,
                width,
                summed_y_min,
                bpp,
                offsets,
                luma_row_ring,
                luma_row_tags,
            ) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            subtract_luma_row_u16(src_row, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = match ensure_adaptive_mean_packed_luma_row(
                &src,
                width,
                summed_y_max,
                bpp,
                offsets,
                luma_row_ring,
                luma_row_tags,
            ) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            add_luma_row_u16(src_row, column_sums);
        }
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let src_data = match ensure_adaptive_mean_packed_luma_row(
            &src,
            width,
            y,
            bpp,
            offsets,
            luma_row_ring,
            luma_row_tags,
        ) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        adaptive_mean_radius3_threshold_luma_row_u16(
            src_data,
            1,
            column_sums,
            dst_row.data(),
            width,
            vertical_count,
            config.offset,
            &full_upper_table,
            polarity,
        );
    });
    result
}

pub(crate) fn ensure_adaptive_mean_packed_luma_row<'a>(
    src: &eidos_frame::LumaRows<'_>,
    width: usize,
    y: usize,
    _bpp: usize,
    _offsets: (usize, usize, usize),
    luma_row_ring: &'a mut [u8],
    luma_row_tags: &mut [usize],
) -> EidosResult<&'a [u8]> {
    let slot = y % luma_row_tags.len();
    let out = &mut luma_row_ring[slot * width..(slot + 1) * width];
    if luma_row_tags[slot] != y {
        let row = src.row(y)?;
        row.copy_luma_to(out)?;
        luma_row_tags[slot] = y;
    }
    Ok(out)
}

pub(crate) fn add_luma_row(data: &[u8], column_sums: &mut [u32]) {
    for (sum, value) in column_sums.iter_mut().zip(data.iter().copied()) {
        *sum = sum.saturating_add(u32::from(value));
    }
}

pub(crate) fn subtract_luma_row(data: &[u8], column_sums: &mut [u32]) {
    for (sum, value) in column_sums.iter_mut().zip(data.iter().copied()) {
        *sum = sum.saturating_sub(u32::from(value));
    }
}

pub(crate) fn add_luma_row_u16(data: &[u8], column_sums: &mut [u16]) {
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let start = super::neon::add_u8_to_u16_row(data, 1, column_sums);
    #[cfg(all(
        not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start = super::x86::add_u8_to_u16_row(data, 1, column_sums);
    #[cfg(not(any(
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let start = 0;
    for (sum, value) in column_sums[start..]
        .iter_mut()
        .zip(data[start..].iter().copied())
    {
        *sum += u16::from(value);
    }
}

pub(crate) fn subtract_luma_row_u16(data: &[u8], column_sums: &mut [u16]) {
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let start = super::neon::subtract_u8_from_u16_row(data, 1, column_sums);
    #[cfg(all(
        not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start = super::x86::subtract_u8_from_u16_row(data, 1, column_sums);
    #[cfg(not(any(
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let start = 0;
    for (sum, value) in column_sums[start..]
        .iter_mut()
        .zip(data[start..].iter().copied())
    {
        *sum -= u16::from(value);
    }
}

pub(crate) fn adaptive_mean_threshold_strided_rows<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    let column_sums = scratch.named_u32s("adaptive-column-sums", width);
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let src_row = src.row(yy)?;
            let data = src_row.data();
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                *sum = sum.saturating_add(u32::from(data[x * STRIDE]));
            }
        }
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let Ok(src_row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            let data = src_row.data();
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                *sum = sum.saturating_sub(u32::from(data[x * STRIDE]));
            }
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(src_row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            let data = src_row.data();
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                *sum = sum.saturating_add(u32::from(data[x * STRIDE]));
            }
        }
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive threshold source row is outside frame data",
            });
            return;
        };
        let src_data = src_row.data();
        let dst_data = dst_row.data();
        if radius == 3 {
            adaptive_mean_radius3_threshold_luma_row(
                src_data,
                STRIDE,
                column_sums,
                dst_data,
                width,
                vertical_count,
                config.offset,
                polarity,
            );
        } else {
            adaptive_mean_threshold_luma_row(
                src_data,
                STRIDE,
                column_sums,
                dst_data,
                width,
                radius,
                vertical_count,
                config.offset,
                polarity,
            );
        }
    });
    result
}

pub(crate) fn adaptive_mean_radius3_strided_rows_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
    row_start: usize,
    row_end: usize,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height).max(row_start);
    if row_start == row_end {
        return Ok(());
    }
    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        if y < row_start || y >= row_end {
            return;
        }
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = eidos_core::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let Ok(old_row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            summed_y_max += 1;
            let Ok(new_row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let Ok(src_row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(src_row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive threshold source row is outside frame data",
            });
            return;
        };
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = eidos_core::time::Instant::now();
        adaptive_mean_radius3_threshold_luma_row_u16(
            src_row.data(),
            STRIDE,
            column_sums,
            dst_row.data(),
            width,
            vertical_count,
            config.offset,
            &full_upper_table,
            polarity,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    });
    result
}

pub(crate) fn adaptive_mean_threshold_strided_rows_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    let column_sums = scratch.named_u16s("adaptive-column-sums-u16", width);
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let src_row = src.row(yy)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let Ok(src_row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(src_row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive threshold source row is outside frame data",
            });
            return;
        };
        adaptive_mean_threshold_luma_row_u16(
            src_row.data(),
            STRIDE,
            column_sums,
            dst_row.data(),
            width,
            radius,
            vertical_count,
            config.offset,
            polarity,
        );
    });
    result
}

#[inline]
pub(crate) fn add_strided_row_u16<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    column_sums: &mut [u16],
) {
    let len = width.min(column_sums.len());
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let start = super::neon::add_u8_to_u16_row(data, STRIDE, &mut column_sums[..len]);
    #[cfg(all(
        not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start = super::x86::add_u8_to_u16_row(data, STRIDE, &mut column_sums[..len]);
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    let start = super::rvv::add_u8_to_u16_row(data, STRIDE, &mut column_sums[..len]);
    #[cfg(not(any(
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "rvv", target_arch = "riscv64")
    )))]
    let start = 0;
    column_tail_u16::<STRIDE, true, false>(&mut column_sums[..len], start, data, &[]);
}

#[inline]
pub(crate) fn add_sub_strided_rows_u16<const STRIDE: usize>(
    add_data: &[u8],
    sub_data: &[u8],
    width: usize,
    column_sums: &mut [u16],
) {
    let len = width.min(column_sums.len());
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let start = super::neon::add_sub_u8_rows_to_u16_row(
        add_data,
        sub_data,
        STRIDE,
        &mut column_sums[..len],
    );
    #[cfg(all(
        not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start =
        super::x86::add_sub_u8_rows_to_u16_row(add_data, sub_data, STRIDE, &mut column_sums[..len]);
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    let start =
        super::rvv::add_sub_u8_rows_to_u16_row(add_data, sub_data, STRIDE, &mut column_sums[..len]);
    #[cfg(not(any(
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "rvv", target_arch = "riscv64")
    )))]
    let start = 0;
    column_tail_u16::<STRIDE, true, true>(&mut column_sums[..len], start, add_data, sub_data);
}

/// The column-sum update of `sums[start..]` that a backend kernel left (all
/// of it without one): `sums[x] += add[x * STRIDE]` with `ADD`,
/// `sums[x] -= sub[x * STRIDE]` with `SUB`.
///
/// With a backend kernel the rest is under 16 sums and keeps the plain
/// indexed loop. Without one it is the whole row and takes
/// [`column_rows_u16`], whose fixed blocks vectorise in every build: the
/// indexed loop over a whole row vectorised in a plain release build but
/// stayed scalar in a profile-guided one (`-Cprofile-use`), where it then
/// retired more instructions than all the other stages together
/// (docs/pgo.md).
#[inline(always)]
fn column_tail_u16<const STRIDE: usize, const ADD: bool, const SUB: bool>(
    sums: &mut [u16],
    start: usize,
    add: &[u8],
    sub: &[u8],
) {
    const BACKEND: bool = cfg!(any(
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "rvv", target_arch = "riscv64")
    ));
    if BACKEND {
        for (x, sum) in sums[start..].iter_mut().enumerate() {
            let x = start + x;
            if ADD {
                *sum += u16::from(add[x * STRIDE]);
            }
            if SUB {
                *sum -= u16::from(sub[x * STRIDE]);
            }
        }
    } else if start < sums.len() {
        let add = if ADD { &add[start * STRIDE..] } else { &[][..] };
        let sub = if SUB { &sub[start * STRIDE..] } else { &[][..] };
        column_rows_u16::<STRIDE, ADD, SUB>(&mut sums[start..], add, sub);
    }
}

/// `sums[x] += add[x * STRIDE]` (with `ADD`) and `sums[x] -= sub[x * STRIDE]`
/// (with `SUB`) for every `x` of `sums`, in fixed blocks of 32 sums, then 8,
/// then single sums, with one bounds check per block. That shape vectorises
/// (SLP) however the build is optimised. A row too short for `sums` panics,
/// as indexing it did.
#[inline(always)]
fn column_rows_u16<const STRIDE: usize, const ADD: bool, const SUB: bool>(
    sums: &mut [u16],
    add: &[u8],
    sub: &[u8],
) {
    #[cfg(target_pointer_width = "32")]
    if STRIDE == 1 {
        column_rows_u16_swar32::<ADD, SUB>(sums, add, sub);
        return;
    }
    let wide = column_blocks_u16::<STRIDE, ADD, SUB, 32>(sums, add, sub);
    let at = wide + column_blocks_u16::<STRIDE, ADD, SUB, 8>(
        &mut sums[wide..],
        add.get(wide * STRIDE..).unwrap_or(&[]),
        sub.get(wide * STRIDE..).unwrap_or(&[]),
    );
    for (i, sum) in sums[at..].iter_mut().enumerate() {
        if ADD {
            *sum += u16::from(add[(at + i) * STRIDE]);
        }
        if SUB {
            *sum -= u16::from(sub[(at + i) * STRIDE]);
        }
    }
}

/// 32-bit SWAR column-sum update for stride-1 luma rows: loads 4 bytes per
/// `u32` and updates two `u16` column sums in parallel per `u32` op.
///
/// Performing `SUB` before `ADD` guarantees zero cross-lane borrow (every
/// subtracted row is already in `sums`) and zero cross-lane carry (valid `u16`
/// column sums never exceed `u16::MAX`).
#[cfg(any(target_pointer_width = "32", test))]
#[inline(always)]
pub(crate) fn column_rows_u16_swar32<const ADD: bool, const SUB: bool>(
    sums: &mut [u16],
    add: &[u8],
    sub: &[u8],
) {
    let words = sums.len() / 4;
    let body = words * 4;
    let add_aligned = !ADD || (add.as_ptr() as usize) & 3 == 0;
    let sub_aligned = !SUB || (sub.as_ptr() as usize) & 3 == 0;
    if words > 0 && add_aligned && sub_aligned {
        #[allow(unsafe_code)]
        {
            // SAFETY: When `ADD`/`SUB` is true, pointers are verified 4-byte aligned
            // and `body <= sums.len() <= add.len()/sub.len()` is a multiple of 4.
            let add_w: &[u32] = if ADD {
                let (pre, mid, _) = unsafe { add[..body].align_to::<u32>() };
                debug_assert!(pre.is_empty());
                mid
            } else {
                &[]
            };
            let sub_w: &[u32] = if SUB {
                let (pre, mid, _) = unsafe { sub[..body].align_to::<u32>() };
                debug_assert!(pre.is_empty());
                mid
            } else {
                &[]
            };
            for (k, block) in sums[..body].chunks_exact_mut(4).enumerate() {
                let a = if ADD { u32::from_le(add_w[k]) } else { 0 };
                let b = if SUB { u32::from_le(sub_w[k]) } else { 0 };
                let mut s01 = u32::from(block[0]) | (u32::from(block[1]) << 16);
                let mut s23 = u32::from(block[2]) | (u32::from(block[3]) << 16);
                if SUB {
                    let b01 = (b & 0x00ff) | ((b & 0xff00) << 8);
                    let b23 = ((b >> 16) & 0x00ff) | ((b >> 8) & 0x00ff_0000);
                    s01 = s01.wrapping_sub(b01);
                    s23 = s23.wrapping_sub(b23);
                }
                if ADD {
                    let a01 = (a & 0x00ff) | ((a & 0xff00) << 8);
                    let a23 = ((a >> 16) & 0x00ff) | ((a >> 8) & 0x00ff_0000);
                    s01 = s01.wrapping_add(a01);
                    s23 = s23.wrapping_add(a23);
                }
                block[0] = s01 as u16;
                block[1] = (s01 >> 16) as u16;
                block[2] = s23 as u16;
                block[3] = (s23 >> 16) as u16;
            }
        }
    } else {
        for (k, block) in sums[..body].chunks_exact_mut(4).enumerate() {
            let base = k * 4;
            let a = if ADD {
                u32::from_le_bytes([add[base], add[base + 1], add[base + 2], add[base + 3]])
            } else {
                0
            };
            let b = if SUB {
                u32::from_le_bytes([sub[base], sub[base + 1], sub[base + 2], sub[base + 3]])
            } else {
                0
            };
            let mut s01 = u32::from(block[0]) | (u32::from(block[1]) << 16);
            let mut s23 = u32::from(block[2]) | (u32::from(block[3]) << 16);
            if SUB {
                let b01 = (b & 0x00ff) | ((b & 0xff00) << 8);
                let b23 = ((b >> 16) & 0x00ff) | ((b >> 8) & 0x00ff_0000);
                s01 = s01.wrapping_sub(b01);
                s23 = s23.wrapping_sub(b23);
            }
            if ADD {
                let a01 = (a & 0x00ff) | ((a & 0xff00) << 8);
                let a23 = ((a >> 16) & 0x00ff) | ((a >> 8) & 0x00ff_0000);
                s01 = s01.wrapping_add(a01);
                s23 = s23.wrapping_add(a23);
            }
            block[0] = s01 as u16;
            block[1] = (s01 >> 16) as u16;
            block[2] = s23 as u16;
            block[3] = (s23 >> 16) as u16;
        }
    }
    for i in body..sums.len() {
        if SUB {
            sums[i] -= u16::from(sub[i]);
        }
        if ADD {
            sums[i] += u16::from(add[i]);
        }
    }
}

/// The whole `LANES`-wide blocks of [`column_rows_u16`]; returns the sums done.
#[inline(always)]
fn column_blocks_u16<const STRIDE: usize, const ADD: bool, const SUB: bool, const LANES: usize>(
    sums: &mut [u16],
    add: &[u8],
    sub: &[u8],
) -> usize {
    let span = (LANES - 1) * STRIDE + 1;
    let blocks = sums.len() / LANES;
    for (k, block) in sums[..blocks * LANES].chunks_exact_mut(LANES).enumerate() {
        let at = k * LANES * STRIDE;
        let a = if ADD { &add[at..at + span] } else { &[][..] };
        let b = if SUB { &sub[at..at + span] } else { &[][..] };
        for (i, sum) in block.iter_mut().enumerate() {
            if ADD {
                *sum += u16::from(a[i * STRIDE]);
            }
            if SUB {
                *sum -= u16::from(b[i * STRIDE]);
            }
        }
    }
    blocks * LANES
}

#[inline]
pub(crate) fn subtract_strided_row_u16<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    column_sums: &mut [u16],
) {
    let len = width.min(column_sums.len());
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let start = super::neon::subtract_u8_from_u16_row(data, STRIDE, &mut column_sums[..len]);
    #[cfg(all(
        not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start = super::x86::subtract_u8_from_u16_row(data, STRIDE, &mut column_sums[..len]);
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    let start = super::rvv::subtract_u8_from_u16_row(data, STRIDE, &mut column_sums[..len]);
    #[cfg(not(any(
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "rvv", target_arch = "riscv64")
    )))]
    let start = 0;
    column_tail_u16::<STRIDE, false, true>(&mut column_sums[..len], start, &[], data);
}

pub(crate) fn adaptive_mean_radius3_threshold_luma_row_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    vertical_count: u32,
    offset: i16,
    full_upper_table: &[u32; 256],
    polarity: ThresholdPolarity,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    if width == 0 {
        return;
    }
    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let row_upper_table;
        let upper_table = if count == 49 {
            full_upper_table
        } else {
            row_upper_table = rounded_threshold_upper_table(count, offset);
            &row_upper_table
        };
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
        let mut x = if (src_stride == 1 || src_stride == 2)
            && vertical_count == 7
            && matches!(offset, 2..=10)
        {
            super::neon::adaptive_mean_radius3_offset_threshold_row_u16(
                src_data,
                src_stride,
                column_sums,
                dst_data,
                width,
                offset,
                polarity,
            )
        } else {
            RADIUS
        };
        #[cfg(all(
            not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let mut x = if (src_stride == 1 || src_stride == 2)
            && vertical_count == 7
            && matches!(offset, 2..=10)
        {
            super::x86::adaptive_mean_radius3_offset_threshold_row_u16(
                src_data,
                src_stride,
                column_sums,
                dst_data,
                width,
                offset,
                polarity,
            )
        } else {
            RADIUS
        };
        #[cfg(not(any(
            all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
        let mut x = RADIUS;
        if x > RADIUS && x < interior_end {
            window_sum = column_sums[x - RADIUS..=x + RADIUS]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
        }
        while x < interior_end {
            dst_data[x] = threshold_polarity_value(
                rounded_mean_threshold_value_with_table(
                    src_data[x * src_stride],
                    window_sum,
                    half_count,
                    upper_table,
                ),
                polarity,
            );
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - RADIUS]))
                    .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
            }
            x += 1;
        }
    }
    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
}
