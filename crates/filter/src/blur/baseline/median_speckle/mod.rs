pub(crate) use super::*;

#[cfg(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon"))]
mod median5_pairs;
#[cfg(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon"))]
pub(crate) use median5_pairs::*;

const MEDIAN_HISTOGRAM_SCAN_THRESHOLD: usize = 32;

pub(crate) struct DerivedLuma3x3Scratch {
    rows: Vec<u8>,
    tags: [usize; 3],
}

impl DerivedLuma3x3Scratch {
    pub(crate) fn new(width: usize) -> Self {
        Self {
            rows: vec![0; width.saturating_mul(3)],
            tags: [usize::MAX; 3],
        }
    }
}

pub(crate) struct Speckle3x3PairScratch {
    rows: Vec<u8>,
    tags: [usize; 4],
}

impl Speckle3x3PairScratch {
    pub(crate) fn new(width: usize, source: LumaSourceKind) -> Self {
        let cached_rows = usize::from(source_needs_luma_cache(source)).saturating_mul(4);
        Self {
            rows: vec![0; width.saturating_mul(cached_rows)],
            tags: [usize::MAX; 4],
        }
    }

    pub(crate) fn required_capacity_bytes(width: usize, source: LumaSourceKind) -> usize {
        if source_needs_luma_cache(source) {
            width.saturating_mul(4)
        } else {
            0
        }
    }
}

fn source_needs_luma_cache(source: LumaSourceKind) -> bool {
    matches!(
        source,
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
    )
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
pub(crate) fn median_3x3_backend(width: usize) -> CvBackendKind {
    if width >= 18 {
        CvBackendKind::Neon
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(all(
    not(all(feature = "neon", target_arch = "aarch64")),
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64")
))]
pub(crate) fn median_3x3_backend(width: usize) -> CvBackendKind {
    if width >= 18 && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        CvBackendKind::X86Sse2
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(not(any(
    all(feature = "neon", target_arch = "aarch64"),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
)))]
pub(crate) fn median_3x3_backend(_width: usize) -> CvBackendKind {
    #[cfg(feature = "simd")]
    if _width >= 18 && eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        return CvBackendKind::PortableSimd;
    }
    CvBackendKind::ScalarSpecialized
}

/// Exact 3x3 median row used by filter facades.
///
/// Architecture backends continue to use the shared frame primitive.  The
/// scalar build uses a column-sorted selection network: each vertical triple
/// is sorted once, then the median of the three adjacent sorted columns is
/// selected with the exact max-of-lows / median-of-middles / min-of-highs
/// identity.  This removes six compare-exchanges per pixel from the generic
/// nine-value network without changing clamp-border results.
pub(crate) fn median_3x3_filter_row(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) {
    #[cfg(any(
        feature = "simd",
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    ))]
    {
        eidos_frame::median_3x3_u8_clamp_row(row0, row1, row2, width, dst);
    }

    #[cfg(not(any(
        feature = "simd",
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    {
        median_3x3_scalar_column_network(row0, row1, row2, width, dst);
    }
}

#[cfg(not(any(
    feature = "simd",
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
)))]
#[derive(Clone, Copy)]
struct SortedColumn {
    low: u8,
    middle: u8,
    high: u8,
}

#[cfg(not(any(
    feature = "simd",
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
)))]
#[inline(always)]
fn sort_column(a: u8, b: u8, c: u8) -> SortedColumn {
    let low_pair = a.min(b);
    let high_pair = a.max(b);
    SortedColumn {
        low: low_pair.min(c),
        middle: low_pair.max(high_pair.min(c)),
        high: high_pair.max(c),
    }
}

#[cfg(not(any(
    feature = "simd",
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
)))]
#[inline(always)]
fn median_of_three(a: u8, b: u8, c: u8) -> u8 {
    let low_pair = a.min(b);
    let high_pair = a.max(b);
    low_pair.max(high_pair.min(c))
}

#[cfg(not(any(
    feature = "simd",
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
)))]
#[inline(always)]
fn median_of_sorted_columns(left: SortedColumn, center: SortedColumn, right: SortedColumn) -> u8 {
    let max_low = left.low.max(center.low).max(right.low);
    let middle_middle = median_of_three(left.middle, center.middle, right.middle);
    let min_high = left.high.min(center.high).min(right.high);
    median_of_three(max_low, middle_middle, min_high)
}

#[cfg(not(any(
    feature = "simd",
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
)))]
fn median_3x3_scalar_column_network(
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

    dst[0] = median_3x3_scalar_pixel(row0, row1, row2, 0, 0, usize::from(len > 1));
    const LANES: usize = 16;
    let mut x = 1usize;
    while x + LANES < len {
        let values: [&[u8; LANES]; 9] = [
            (&row0[x - 1..x - 1 + LANES])
                .try_into()
                .expect("median top-left block"),
            (&row0[x..x + LANES])
                .try_into()
                .expect("median top-center block"),
            (&row0[x + 1..x + 1 + LANES])
                .try_into()
                .expect("median top-right block"),
            (&row1[x - 1..x - 1 + LANES])
                .try_into()
                .expect("median center-left block"),
            (&row1[x..x + LANES])
                .try_into()
                .expect("median center block"),
            (&row1[x + 1..x + 1 + LANES])
                .try_into()
                .expect("median center-right block"),
            (&row2[x - 1..x - 1 + LANES])
                .try_into()
                .expect("median bottom-left block"),
            (&row2[x..x + LANES])
                .try_into()
                .expect("median bottom-center block"),
            (&row2[x + 1..x + 1 + LANES])
                .try_into()
                .expect("median bottom-right block"),
        ];
        let mut output = [0u8; LANES];
        for lane in 0..LANES {
            let left = sort_column(values[0][lane], values[3][lane], values[6][lane]);
            let center = sort_column(values[1][lane], values[4][lane], values[7][lane]);
            let right = sort_column(values[2][lane], values[5][lane], values[8][lane]);
            output[lane] = median_of_sorted_columns(left, center, right);
        }
        dst[x..x + LANES].copy_from_slice(&output);
        x += LANES;
    }
    while x < len.saturating_sub(1) {
        dst[x] = median_3x3_scalar_pixel(row0, row1, row2, x - 1, x, x + 1);
        x += 1;
    }
    if len > 1 {
        let last = len - 1;
        dst[last] = median_3x3_scalar_pixel(row0, row1, row2, last - 1, last, last);
    }
}

#[cfg(not(any(
    feature = "simd",
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
)))]
#[inline(always)]
fn median_3x3_scalar_pixel(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    left: usize,
    center: usize,
    right: usize,
) -> u8 {
    median_of_sorted_columns(
        sort_column(row0[left], row1[left], row2[left]),
        sort_column(row0[center], row1[center], row2[center]),
        sort_column(row0[right], row1[right], row2[right]),
    )
}

/// Processes one independently writable median output row.
///
/// Native and NV12 clamp rows use fixed kernels through radius three. Larger
/// clamp windows use a sliding histogram, while the remaining border modes
/// rebuild a stack histogram for each output pixel. None of these routes
/// allocate per row.
pub(crate) fn median_blur_independent_row(
    config: BlurConfig,
    src: LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    if config.radius == 0 {
        return src.row(y)?.copy_luma_to(&mut dst[..width]).map(|_| ());
    }
    if config.radius == 1
        && config.border == BorderMode::Clamp
        && matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
    {
        let height = src.len();
        let row0 = src.row(y.saturating_sub(1))?;
        let row1 = src.row(y)?;
        let row2 = src.row((y + 1).min(height.saturating_sub(1)))?;
        validate_contiguous_luma_rows([row0.data(), row1.data(), row2.data()], width)?;
        median_3x3_filter_row(row0.data(), row1.data(), row2.data(), width, dst);
        return Ok(());
    }
    if config.radius == 2
        && config.border == BorderMode::Clamp
        && matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
    {
        return median_blur_5x5_clamp_native_row(src, y, dst);
    }
    if config.radius == 3
        && config.border == BorderMode::Clamp
        && matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
    {
        return median_blur_7x7_clamp_native_row(src, y, dst);
    }
    median_histogram_row(config, src, y, dst, None)
}

pub(crate) fn median_blur_cached_derived_3x3_row(
    src: LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
    scratch: &mut DerivedLuma3x3Scratch,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let ys = [
        y.saturating_sub(1),
        y,
        (y + 1).min(height.saturating_sub(1)),
    ];
    for yy in ys {
        ensure_packed_luma_cache_row(src, width, yy, &mut scratch.rows, &mut scratch.tags)?;
    }
    let row0 = packed_luma_cache_row(&scratch.rows, width, ys[0]);
    let row1 = packed_luma_cache_row(&scratch.rows, width, ys[1]);
    let row2 = packed_luma_cache_row(&scratch.rows, width, ys[2]);
    median_3x3_filter_row(row0, row1, row2, width, dst);
    Ok(())
}

pub(crate) fn speckle_independent_row(
    config: SpeckleDenoiseConfig,
    src: LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    if config.radius == 0 || config.threshold == 0 {
        return src.row(y)?.copy_luma_to(&mut dst[..width]).map(|_| ());
    }
    if config.radius == 1
        && config.border == BorderMode::Clamp
        && matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
    {
        let height = src.len();
        let row0 = src.row(y.saturating_sub(1))?;
        let row1 = src.row(y)?;
        let row2 = src.row((y + 1).min(height.saturating_sub(1)))?;
        validate_contiguous_luma_rows([row0.data(), row1.data(), row2.data()], width)?;
        speckle_contiguous_u8_rows_3x3(
            row0.data(),
            row1.data(),
            row2.data(),
            width,
            config.threshold,
            dst,
        );
        return Ok(());
    }
    median_histogram_row(
        BlurConfig {
            radius: config.radius,
            border: config.border,
        },
        src,
        y,
        dst,
        Some(config.threshold),
    )
}

/// Processes two adjacent exact 3x3 speckle rows while sharing their middle
/// source rows. Native and NV12 sources are borrowed directly. YUYV and packed
/// color luma is decoded into a worker-local four-row ring, so the same facade
/// route remains
/// safe under both serial and Rayon row-pair execution.
pub(crate) fn speckle_adjacent_rows_3x3(
    config: SpeckleDenoiseConfig,
    src: LumaRows<'_>,
    y: usize,
    first_dst: &mut [u8],
    second_dst: Option<&mut [u8]>,
    scratch: &mut Speckle3x3PairScratch,
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))] backend_plan: Option<
        eidos_frame::row_kernels::Speckle3x3RowPairInteriorPlan,
    >,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    debug_assert_eq!(config.radius, 1);
    debug_assert_eq!(config.border, BorderMode::Clamp);
    debug_assert_ne!(config.threshold, 0);

    let ys = [
        y.saturating_sub(1),
        y,
        (y + 1).min(height.saturating_sub(1)),
        (y + 2).min(height.saturating_sub(1)),
    ];

    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let row0 = src.row(ys[0])?;
            let row1 = src.row(ys[1])?;
            let row2 = src.row(ys[2])?;
            if let Some(second_dst) = second_dst {
                let row3 = src.row(ys[3])?;
                validate_contiguous_luma_row_pair(
                    [row0.data(), row1.data(), row2.data(), row3.data()],
                    width,
                )?;
                #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
                speckle_contiguous_u8_row_pair_3x3_planned(
                    row0.data(),
                    row1.data(),
                    row2.data(),
                    row3.data(),
                    width,
                    config.threshold,
                    first_dst,
                    second_dst,
                    backend_plan,
                );
                #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
                speckle_contiguous_u8_row_pair_3x3(
                    row0.data(),
                    row1.data(),
                    row2.data(),
                    row3.data(),
                    width,
                    config.threshold,
                    first_dst,
                    second_dst,
                );
            } else {
                validate_contiguous_luma_rows([row0.data(), row1.data(), row2.data()], width)?;
                speckle_contiguous_u8_rows_3x3(
                    row0.data(),
                    row1.data(),
                    row2.data(),
                    width,
                    config.threshold,
                    first_dst,
                );
            }
        }
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_) => {
            let row_count = if second_dst.is_some() { 4 } else { 3 };
            for &yy in &ys[..row_count] {
                ensure_packed_luma_cache_row(src, width, yy, &mut scratch.rows, &mut scratch.tags)?;
            }
            let row0 = packed_luma_cache_row_with_slots(&scratch.rows, width, ys[0], 4);
            let row1 = packed_luma_cache_row_with_slots(&scratch.rows, width, ys[1], 4);
            let row2 = packed_luma_cache_row_with_slots(&scratch.rows, width, ys[2], 4);
            if let Some(second_dst) = second_dst {
                let row3 = packed_luma_cache_row_with_slots(&scratch.rows, width, ys[3], 4);
                #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
                speckle_contiguous_u8_row_pair_3x3_planned(
                    row0,
                    row1,
                    row2,
                    row3,
                    width,
                    config.threshold,
                    first_dst,
                    second_dst,
                    backend_plan,
                );
                #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
                speckle_contiguous_u8_row_pair_3x3(
                    row0,
                    row1,
                    row2,
                    row3,
                    width,
                    config.threshold,
                    first_dst,
                    second_dst,
                );
            } else {
                speckle_contiguous_u8_rows_3x3(
                    row0,
                    row1,
                    row2,
                    width,
                    config.threshold,
                    first_dst,
                );
            }
        }
    }
    Ok(())
}

fn validate_contiguous_luma_rows(rows: [&[u8]; 3], width: usize) -> EidosResult<()> {
    if rows.iter().any(|row| row.len() < width) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "native luma row is shorter than visible width",
        });
    }
    Ok(())
}

fn validate_contiguous_luma_row_pair(rows: [&[u8]; 4], width: usize) -> EidosResult<()> {
    if rows.iter().any(|row| row.len() < width) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "native luma row is shorter than visible width",
        });
    }
    Ok(())
}

fn median_histogram_row(
    config: BlurConfig,
    src: LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
    speckle_threshold: Option<u8>,
) -> EidosResult<()> {
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let target_rank = diameter.saturating_mul(diameter) / 2;
    let mut histogram = [0u32; 256];

    if config.border == BorderMode::Clamp {
        for yy in y as i32 - radius..=y as i32 + radius {
            for xx in -radius..=radius {
                let value = sample_luma(BorderMode::Clamp, src, width, height, xx, yy)?;
                histogram[value as usize] = histogram[value as usize].saturating_add(1);
            }
        }
        let (mut median, mut below) = tracked_median_from_histogram(&histogram, target_rank);
        let center_row = src.row(y)?;
        for (x, out) in dst.iter_mut().enumerate().take(width) {
            *out = if let Some(threshold) = speckle_threshold {
                let center = center_row.value(x)?;
                if center.abs_diff(median) >= threshold {
                    median
                } else {
                    center
                }
            } else {
                median
            };
            if x + 1 == width {
                continue;
            }
            let remove_x = x as i32 - radius;
            let add_x = x as i32 + radius + 1;
            for yy in y as i32 - radius..=y as i32 + radius {
                let remove = sample_luma(BorderMode::Clamp, src, width, height, remove_x, yy)?;
                remove_tracked_median_sample_u32(&mut histogram, &mut below, median, remove);
                let add = sample_luma(BorderMode::Clamp, src, width, height, add_x, yy)?;
                add_tracked_median_sample_u32(&mut histogram, &mut below, median, add);
            }
            rebalance_tracked_median(&histogram, target_rank, &mut median, &mut below);
        }
        return Ok(());
    }

    let center_row = src.row(y)?;
    let mut touched_bins = [0u8; 256];
    for (x, out) in dst.iter_mut().enumerate().take(width) {
        let mut touched_len = 0usize;
        for yy in y as i32 - radius..=y as i32 + radius {
            for xx in x as i32 - radius..=x as i32 + radius {
                let value = sample_luma(config.border, src, width, height, xx, yy)?;
                let count = &mut histogram[value as usize];
                if *count == 0 {
                    touched_bins[touched_len] = value;
                    touched_len += 1;
                }
                *count = count.saturating_add(1);
            }
        }
        let touched = &mut touched_bins[..touched_len];
        let median = if touched_len >= MEDIAN_HISTOGRAM_SCAN_THRESHOLD {
            median_from_histogram(&histogram, target_rank)
        } else {
            touched.sort_unstable();
            median_from_touched_histogram(&histogram, touched, target_rank)
        };
        *out = if let Some(threshold) = speckle_threshold {
            let center = center_row.value(x)?;
            if center.abs_diff(median) >= threshold {
                median
            } else {
                center
            }
        } else {
            median
        };
        for bin in touched.iter().copied() {
            histogram[bin as usize] = 0;
        }
    }
    Ok(())
}

pub(crate) fn median_blur_rows(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    if config.radius == 0 {
        return copy_luma_rows(src, dst);
    }
    if config.radius == 1 && config.border == BorderMode::Clamp {
        window.reserve(9);
        return local_filter_rows_3x3_clamp(LocalFilterMode::Median, src, dst, window);
    }
    #[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
    if config.radius == 2 && config.border == BorderMode::Clamp {
        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            return median_blur_rows_5x5_clamp_scalar_columns_native(src, dst, window);
        }
        if matches!(
            src.kind(),
            LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
        ) {
            return median_blur_rows_5x5_clamp_scalar_columns_derived(
                src, dst, window, luma_ring, luma_tags,
            );
        }
    }
    if config.radius == 2
        && config.border == BorderMode::Clamp
        && matches!(
            src.kind(),
            eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
        )
    {
        return median_blur_rows_5x5_clamp_native(src, dst);
    }
    if config.radius == 3
        && config.border == BorderMode::Clamp
        && matches!(
            src.kind(),
            eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
        )
    {
        return median_blur_rows_7x7_clamp_native(src, dst);
    }
    if matches!(config.radius, 2 | 3)
        && config.border == BorderMode::Clamp
        && matches!(
            src.kind(),
            LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
        )
    {
        return match config.radius {
            2 => median_blur_rows_fixed_clamp_derived::<5>(
                src,
                dst,
                luma_ring,
                luma_tags,
                2,
                eidos_frame::row_kernels::median_5x5_u8_clamp_row,
            ),
            3 => median_blur_rows_fixed_clamp_derived::<7>(
                src,
                dst,
                luma_ring,
                luma_tags,
                3,
                eidos_frame::row_kernels::median_7x7_u8_clamp_row,
            ),
            _ => unreachable!("fixed derived median radius was checked above"),
        };
    }
    if config.radius > 1 && config.border == BorderMode::Clamp {
        return median_blur_rows_sliding_histogram_clamp(config, src, dst);
    }
    if config.radius > 1 {
        return median_blur_rows_histogram(config, src, dst, window);
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let window_len = diameter.saturating_mul(diameter).max(1);
    window.clear();
    window.reserve(window_len);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            window.clear();
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    match sample_luma(config.border, src, width, height, xx, yy) {
                        Ok(value) => window.push(value),
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
            window.sort_unstable();
            *dst = window[window.len() / 2];
        }
    });
    result
}

#[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
fn median_5x5_rank_scratch_bytes(width: usize) -> EidosResult<usize> {
    width
        .checked_add(4)
        .and_then(|stride| stride.checked_mul(5))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "median scalar-column rank scratch size overflows usize",
        })
}

#[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
fn median_5x5_pair_rank_scratch_bytes(width: usize) -> EidosResult<usize> {
    median_5x5_rank_scratch_bytes(width)?
        .checked_mul(2)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "paired median scalar-column rank scratch size overflows usize",
        })
}

#[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
pub(crate) fn median_blur_rows_5x5_clamp_scalar_columns_native_contiguous(
    src: &[u8],
    dst: &mut [u8],
    width: usize,
    height: usize,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    if width == 0 || height == 0 {
        return Ok(());
    }
    let visible_len = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "median 5x5 contiguous visible size overflows usize",
        })?;
    let src = src
        .get(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "median 5x5 contiguous source is shorter than visible dimensions",
        })?;
    let dst = dst
        .get_mut(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "median 5x5 contiguous destination is shorter than visible dimensions",
        })?;

    if height < 6 {
        scratch.resize(median_5x5_rank_scratch_bytes(width)?, 0);
        for (y, dst_row) in dst.chunks_exact_mut(width).enumerate() {
            let ys = [
                y.saturating_sub(2),
                y.saturating_sub(1),
                y,
                y.saturating_add(1).min(height - 1),
                y.saturating_add(2).min(height - 1),
            ];
            let rows = ys.map(|yy| {
                let start = yy * width;
                &src[start..start + width]
            });
            eidos_frame::row_kernels::median_5x5_u8_clamp_row_sorted_columns(
                rows, width, dst_row, scratch,
            );
        }
        return Ok(());
    }
    scratch.resize(median_5x5_pair_rank_scratch_bytes(width)?, 0);

    let mut src_rows = src.chunks_exact(width);
    let row0 = src_rows.next().expect("validated median row zero");
    let row1 = src_rows.next().expect("validated median row one");
    let row2 = src_rows.next().expect("validated median row two");
    let row3 = src_rows.next().expect("validated median row three");
    let row4 = src_rows.next().expect("validated median row four");
    let row5 = src_rows.next().expect("validated median row five");
    let mut window = [row0, row1, row2, row3, row4, row5];
    let mut dst_rows = dst.chunks_exact_mut(width);

    let top0 = dst_rows
        .next()
        .expect("validated median destination row zero");
    let top1 = dst_rows
        .next()
        .expect("validated median destination row one");
    eidos_frame::row_kernels::median_5x5_u8_clamp_row_pair_sorted_columns(
        [row0, row0, row0, row1, row2, row3],
        width,
        top0,
        top1,
        scratch,
    );

    let first0 = dst_rows
        .next()
        .expect("validated median destination row two");
    let first1 = dst_rows
        .next()
        .expect("validated median destination row three");
    eidos_frame::row_kernels::median_5x5_u8_clamp_row_pair_sorted_columns(
        window, width, first0, first1, scratch,
    );

    let mut output_y = 4usize;
    while output_y + 3 < height {
        let incoming0 = src_rows
            .next()
            .expect("validated first incoming median row");
        let incoming1 = src_rows
            .next()
            .expect("validated second incoming median row");
        window = [
            window[2], window[3], window[4], window[5], incoming0, incoming1,
        ];
        let dst0 = dst_rows
            .next()
            .expect("validated first interior median destination row");
        let dst1 = dst_rows
            .next()
            .expect("validated second interior median destination row");
        eidos_frame::row_kernels::median_5x5_u8_clamp_row_pair_sorted_columns(
            window, width, dst0, dst1, scratch,
        );
        output_y += 2;
    }

    if height.is_multiple_of(2) {
        let bottom0 = dst_rows
            .next()
            .expect("validated median penultimate destination row");
        let bottom1 = dst_rows
            .next()
            .expect("validated median final destination row");
        eidos_frame::row_kernels::median_5x5_u8_clamp_row_pair_sorted_columns(
            [
                window[2], window[3], window[4], window[5], window[5], window[5],
            ],
            width,
            bottom0,
            bottom1,
            scratch,
        );
    } else {
        let final_source = src_rows.next().expect("validated final median source row");
        let bottom_rows = [
            window[2],
            window[3],
            window[4],
            window[5],
            final_source,
            final_source,
        ];
        let bottom0 = dst_rows
            .next()
            .expect("validated first bottom median destination row");
        let bottom1 = dst_rows
            .next()
            .expect("validated second bottom median destination row");
        eidos_frame::row_kernels::median_5x5_u8_clamp_row_pair_sorted_columns(
            bottom_rows,
            width,
            bottom0,
            bottom1,
            scratch,
        );
        eidos_frame::row_kernels::median_5x5_u8_clamp_row_sorted_columns(
            [
                bottom_rows[2],
                bottom_rows[3],
                bottom_rows[4],
                bottom_rows[5],
                bottom_rows[5],
            ],
            width,
            dst_rows
                .next()
                .expect("validated final median destination row"),
            scratch,
        );
    }
    debug_assert!(src_rows.next().is_none());
    debug_assert!(dst_rows.next().is_none());
    Ok(())
}

#[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
fn median_blur_rows_5x5_clamp_scalar_columns_native(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }
    scratch.resize(median_5x5_rank_scratch_bytes(width)?, 0);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let ys = [
            y.saturating_sub(2),
            y.saturating_sub(1),
            y,
            y.saturating_add(1).min(height - 1),
            y.saturating_add(2).min(height - 1),
        ];
        let rows = match (
            src.row(ys[0]),
            src.row(ys[1]),
            src.row(ys[2]),
            src.row(ys[3]),
            src.row(ys[4]),
        ) {
            (Ok(row0), Ok(row1), Ok(row2), Ok(row3), Ok(row4)) => [
                row0.data(),
                row1.data(),
                row2.data(),
                row3.data(),
                row4.data(),
            ],
            _ => {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "median scalar-column source row is outside frame data",
                });
                return;
            }
        };
        if rows.iter().any(|row| row.len() < width) {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "median scalar-column source row is shorter than visible width",
            });
            return;
        }
        if dst_row.data().len() < width {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "median scalar-column destination row is shorter than visible width",
            });
            return;
        }
        eidos_frame::row_kernels::median_5x5_u8_clamp_row_sorted_columns(
            rows,
            width,
            dst_row.data(),
            scratch,
        );
    });
    result
}

#[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
fn median_blur_rows_5x5_clamp_scalar_columns_derived(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    const RING_ROWS: usize = 5;

    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }
    scratch.resize(median_5x5_rank_scratch_bytes(width)?, 0);
    luma_ring.resize(width.saturating_mul(RING_ROWS), 0);
    luma_tags.clear();
    luma_tags.resize(RING_ROWS, usize::MAX);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        if dst_row.data().len() < width {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "median scalar-column destination row is shorter than visible width",
            });
            return;
        }
        let ys = [
            y.saturating_sub(2),
            y.saturating_sub(1),
            y,
            y.saturating_add(1).min(height - 1),
            y.saturating_add(2).min(height - 1),
        ];
        for &yy in &ys {
            if let Err(err) = ensure_derived_luma_ring_row(src, width, yy, luma_ring, luma_tags) {
                result = Err(err);
                return;
            }
        }
        let rows = ys.map(|yy| derived_luma_ring_row(luma_ring, width, yy, RING_ROWS));
        eidos_frame::row_kernels::median_5x5_u8_clamp_row_sorted_columns(
            rows,
            width,
            dst_row.data(),
            scratch,
        );
    });
    result
}

pub(crate) fn median_blur_rows_5x5_clamp_native(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        if let Err(err) = median_blur_5x5_clamp_native_row(src, y, dst_row.data()) {
            result = Err(err);
        }
    });
    result
}

pub(crate) fn median_blur_rows_7x7_clamp_native(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        if let Err(err) = median_blur_7x7_clamp_native_row(src, y, dst_row.data()) {
            result = Err(err);
        }
    });
    result
}

fn median_blur_5x5_clamp_native_row(
    src: LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let ys = [
        y.saturating_sub(2),
        y.saturating_sub(1),
        y,
        (y + 1).min(height.saturating_sub(1)),
        (y + 2).min(height.saturating_sub(1)),
    ];
    let rows = [
        src.row(ys[0])?,
        src.row(ys[1])?,
        src.row(ys[2])?,
        src.row(ys[3])?,
        src.row(ys[4])?,
    ];
    let data = [
        rows[0].data(),
        rows[1].data(),
        rows[2].data(),
        rows[3].data(),
        rows[4].data(),
    ];
    if data.iter().any(|row| row.len() < width) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "native luma row is shorter than visible width",
        });
    }
    if dst.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "median 5x5 destination row is shorter than visible width",
        });
    }
    eidos_frame::row_kernels::median_5x5_u8_clamp_row(data, width, dst);
    Ok(())
}

fn median_blur_7x7_clamp_native_row(
    src: LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let ys = [
        y.saturating_sub(3),
        y.saturating_sub(2),
        y.saturating_sub(1),
        y,
        y.saturating_add(1).min(height.saturating_sub(1)),
        y.saturating_add(2).min(height.saturating_sub(1)),
        y.saturating_add(3).min(height.saturating_sub(1)),
    ];
    let rows = [
        src.row(ys[0])?,
        src.row(ys[1])?,
        src.row(ys[2])?,
        src.row(ys[3])?,
        src.row(ys[4])?,
        src.row(ys[5])?,
        src.row(ys[6])?,
    ];
    let data = [
        rows[0].data(),
        rows[1].data(),
        rows[2].data(),
        rows[3].data(),
        rows[4].data(),
        rows[5].data(),
        rows[6].data(),
    ];
    if data.iter().any(|row| row.len() < width) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "native luma row is shorter than visible width",
        });
    }
    if dst.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "median 7x7 destination row is shorter than visible width",
        });
    }
    eidos_frame::row_kernels::median_7x7_u8_clamp_row(data, width, dst);
    Ok(())
}

fn median_blur_rows_fixed_clamp_derived<const RING_ROWS: usize>(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
    radius: usize,
    kernel: fn([&[u8]; RING_ROWS], usize, &mut [u8]),
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }
    debug_assert_eq!(RING_ROWS, radius.saturating_mul(2).saturating_add(1));
    luma_ring.resize(width.saturating_mul(RING_ROWS), 0);
    luma_tags.clear();
    luma_tags.resize(RING_ROWS, usize::MAX);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        if dst_row.data().len() < width {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "fixed median destination row is shorter than visible width",
            });
            return;
        }
        let ys: [usize; RING_ROWS] = std::array::from_fn(|index| {
            if index <= radius {
                y.saturating_sub(radius - index)
            } else {
                y.saturating_add(index - radius).min(height - 1)
            }
        });
        for &yy in &ys {
            if let Err(err) = ensure_derived_luma_ring_row(src, width, yy, luma_ring, luma_tags) {
                result = Err(err);
                return;
            }
        }
        let rows = ys.map(|yy| derived_luma_ring_row(luma_ring, width, yy, RING_ROWS));
        kernel(rows, width, dst_row.data());
    });
    result
}

pub(crate) fn median_blur_rows_sliding_histogram_clamp(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let target_rank = diameter.saturating_mul(diameter) / 2;
    let mut histogram = [0u32; 256];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        histogram.fill(0);
        for yy in y as i32 - radius..=y as i32 + radius {
            for xx in -radius..=radius {
                match sample_luma(BorderMode::Clamp, src, width, height, xx, yy) {
                    Ok(value) => histogram[value as usize] += 1,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
        }
        let (mut median, mut below) = tracked_median_from_histogram(&histogram, target_rank);
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = median;
            if x + 1 == width {
                continue;
            }
            let remove_x = x as i32 - radius;
            let add_x = x as i32 + radius + 1;
            for yy in y as i32 - radius..=y as i32 + radius {
                let remove = match sample_luma(BorderMode::Clamp, src, width, height, remove_x, yy)
                {
                    Ok(value) => value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                };
                remove_tracked_median_sample_u32(&mut histogram, &mut below, median, remove);
                let add = match sample_luma(BorderMode::Clamp, src, width, height, add_x, yy) {
                    Ok(value) => value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                };
                add_tracked_median_sample_u32(&mut histogram, &mut below, median, add);
            }
            rebalance_tracked_median(&histogram, target_rank, &mut median, &mut below);
        }
    });
    result
}

pub(crate) fn median_blur_rows_histogram(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    touched_bins: &mut Vec<u8>,
) -> EidosResult<()> {
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let target_rank = diameter.saturating_mul(diameter) / 2;
    let mut histogram = [0u32; 256];
    touched_bins.clear();
    touched_bins.reserve(256);

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            touched_bins.clear();
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    let value = match sample_luma(config.border, src, width, height, xx, yy) {
                        Ok(value) => value,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    };
                    let count = &mut histogram[value as usize];
                    if *count == 0 {
                        touched_bins.push(value);
                    }
                    *count = count.saturating_add(1);
                }
            }

            let scan_histogram = touched_bins.len() >= MEDIAN_HISTOGRAM_SCAN_THRESHOLD;
            if scan_histogram {
                *dst = median_from_histogram(&histogram, target_rank);
            } else {
                touched_bins.sort_unstable();
                *dst = median_from_touched_histogram(&histogram, touched_bins, target_rank);
            }
            for bin in touched_bins.iter().copied() {
                histogram[bin as usize] = 0;
            }
        }
    });
    result
}

fn median_from_histogram(histogram: &[u32; 256], target_rank: usize) -> u8 {
    let mut seen = 0usize;
    for (value, count) in histogram.iter().copied().enumerate() {
        seen = seen.saturating_add(count as usize);
        if seen > target_rank {
            return value as u8;
        }
    }
    255
}

fn tracked_median_from_histogram(histogram: &[u32; 256], target_rank: usize) -> (u8, u32) {
    let mut seen = 0u32;
    for (value, count) in histogram.iter().copied().enumerate() {
        if seen.saturating_add(count) > target_rank as u32 {
            return (value as u8, seen);
        }
        seen = seen.saturating_add(count);
    }
    (255, seen.saturating_sub(histogram[255]))
}

fn remove_tracked_median_sample_u32(
    histogram: &mut [u32; 256],
    below: &mut u32,
    median: u8,
    value: u8,
) {
    histogram[value as usize] = histogram[value as usize].saturating_sub(1);
    if value < median {
        *below = below.saturating_sub(1);
    }
}

fn add_tracked_median_sample_u32(
    histogram: &mut [u32; 256],
    below: &mut u32,
    median: u8,
    value: u8,
) {
    histogram[value as usize] = histogram[value as usize].saturating_add(1);
    if value < median {
        *below = below.saturating_add(1);
    }
}

fn rebalance_tracked_median(
    histogram: &[u32; 256],
    target_rank: usize,
    median: &mut u8,
    below: &mut u32,
) {
    let target_rank = target_rank as u32;
    while usize::from(*median) < 255
        && below.saturating_add(histogram[*median as usize]) <= target_rank
    {
        *below = below.saturating_add(histogram[*median as usize]);
        *median += 1;
    }
    while *median > 0 && *below > target_rank {
        *median -= 1;
        *below = below.saturating_sub(histogram[*median as usize]);
    }
}

fn median_from_touched_histogram(
    histogram: &[u32; 256],
    touched_bins: &[u8],
    target_rank: usize,
) -> u8 {
    let mut seen = 0usize;
    for value in touched_bins.iter().copied() {
        seen = seen.saturating_add(histogram[value as usize] as usize);
        if seen > target_rank {
            return value;
        }
    }
    touched_bins.last().copied().unwrap_or(0)
}

pub(crate) fn local_filter_rows_3x3_clamp(
    mode: LocalFilterMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    if mode == LocalFilterMode::Median {
        return median_filter_rows_3x3_clamp(src, dst, scratch);
    }
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let row0 = match src.row(y0) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let row1 = match src.row(y1) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let row2 = match src.row(y2) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let x0 = x.saturating_sub(1);
            let x1 = x;
            let x2 = (x + 1).min(width.saturating_sub(1));
            let window = match luma_3x3(row0, row1, row2, x0, x1, x2) {
                Ok(window) => window,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            *dst = local_filter_value_3x3(mode, window);
        }
    });
    result
}

pub(crate) fn median_filter_rows_3x3_clamp(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    #[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return median_filter_rows_3x3_clamp_scalar_columns(src, dst, scratch);
    }
    if matches!(
        src.kind(),
        LumaSourceKind::PackedColor(_) | LumaSourceKind::Yuyv
    ) {
        return median_filter_packed_rows_3x3_cached(src, dst, scratch);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let rows = match (src.row(y0), src.row(y1), src.row(y2)) {
            (Ok(row0), Ok(row1), Ok(row2)) => (row0, row1, row2),
            _ => {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "median filter source row is outside frame data",
                });
                return;
            }
        };
        match rows.0.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                median_3x3_filter_row(
                    rows.0.data(),
                    rows.1.data(),
                    rows.2.data(),
                    width,
                    dst_row.data(),
                );
            }
            LumaSourceKind::Yuyv => unreachable!("YUYV median rows use the luma row cache"),
            LumaSourceKind::PackedColor(channels) => {
                median_filter_packed_rows_3x3(
                    rows.0.data(),
                    rows.1.data(),
                    rows.2.data(),
                    channels,
                    width,
                    dst_row.data(),
                );
            }
        }
    });
    result
}

#[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
fn median_filter_rows_3x3_clamp_scalar_columns(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    scratch.resize(width.saturating_mul(3), 0);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let rows = match (
            src.row(y.saturating_sub(1)),
            src.row(y),
            src.row((y + 1).min(height.saturating_sub(1))),
        ) {
            (Ok(row0), Ok(row1), Ok(row2)) => [row0.data(), row1.data(), row2.data()],
            _ => {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "median scalar-column source row is outside frame data",
                });
                return;
            }
        };
        if rows.iter().any(|row| row.len() < width) {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "median scalar-column source row is shorter than visible width",
            });
            return;
        }
        let (low, remaining) = scratch.split_at_mut(width);
        let (middle, high) = remaining.split_at_mut(width);
        for x in 0..width {
            let sorted = sort_column(rows[0][x], rows[1][x], rows[2][x]);
            low[x] = sorted.low;
            middle[x] = sorted.middle;
            high[x] = sorted.high;
        }
        median_sorted_column_row(low, middle, high, &mut dst_row.data()[..width]);
    });
    result
}

#[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
fn median_sorted_column_row(low: &[u8], middle: &[u8], high: &[u8], dst: &mut [u8]) {
    let width = dst.len();
    if width == 0 {
        return;
    }
    let first_right = usize::from(width > 1);
    dst[0] = median_of_sorted_columns(
        SortedColumn {
            low: low[0],
            middle: middle[0],
            high: high[0],
        },
        SortedColumn {
            low: low[0],
            middle: middle[0],
            high: high[0],
        },
        SortedColumn {
            low: low[first_right],
            middle: middle[first_right],
            high: high[first_right],
        },
    );
    const LANES: usize = 16;
    let mut x = 1usize;
    while x + LANES < width {
        let values: [&[u8; LANES]; 9] = [
            (&low[x - 1..x - 1 + LANES])
                .try_into()
                .expect("median low-left block"),
            (&low[x..x + LANES])
                .try_into()
                .expect("median low-center block"),
            (&low[x + 1..x + 1 + LANES])
                .try_into()
                .expect("median low-right block"),
            (&middle[x - 1..x - 1 + LANES])
                .try_into()
                .expect("median middle-left block"),
            (&middle[x..x + LANES])
                .try_into()
                .expect("median middle-center block"),
            (&middle[x + 1..x + 1 + LANES])
                .try_into()
                .expect("median middle-right block"),
            (&high[x - 1..x - 1 + LANES])
                .try_into()
                .expect("median high-left block"),
            (&high[x..x + LANES])
                .try_into()
                .expect("median high-center block"),
            (&high[x + 1..x + 1 + LANES])
                .try_into()
                .expect("median high-right block"),
        ];
        let mut output = [0u8; LANES];
        for lane in 0..LANES {
            output[lane] = median_of_sorted_columns(
                SortedColumn {
                    low: values[0][lane],
                    middle: values[3][lane],
                    high: values[6][lane],
                },
                SortedColumn {
                    low: values[1][lane],
                    middle: values[4][lane],
                    high: values[7][lane],
                },
                SortedColumn {
                    low: values[2][lane],
                    middle: values[5][lane],
                    high: values[8][lane],
                },
            );
        }
        dst[x..x + LANES].copy_from_slice(&output);
        x += LANES;
    }
    while x < width.saturating_sub(1) {
        dst[x] = median_of_sorted_columns(
            SortedColumn {
                low: low[x - 1],
                middle: middle[x - 1],
                high: high[x - 1],
            },
            SortedColumn {
                low: low[x],
                middle: middle[x],
                high: high[x],
            },
            SortedColumn {
                low: low[x + 1],
                middle: middle[x + 1],
                high: high[x + 1],
            },
        );
        x += 1;
    }
    if width > 1 {
        let last = width - 1;
        dst[last] = median_of_sorted_columns(
            SortedColumn {
                low: low[last - 1],
                middle: middle[last - 1],
                high: high[last - 1],
            },
            SortedColumn {
                low: low[last],
                middle: middle[last],
                high: high[last],
            },
            SortedColumn {
                low: low[last],
                middle: middle[last],
                high: high[last],
            },
        );
    }
}

pub(crate) fn median_filter_packed_rows_3x3_cached(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    scratch.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            if let Err(err) = ensure_packed_luma_cache_row(src, width, yy, scratch, &mut tags) {
                result = Err(err);
                return;
            }
        }
        let row0 = packed_luma_cache_row(scratch, width, y0);
        let row1 = packed_luma_cache_row(scratch, width, y1);
        let row2 = packed_luma_cache_row(scratch, width, y2);
        median_3x3_filter_row(row0, row1, row2, width, dst_row.data());
    });
    result
}

pub(crate) fn ensure_packed_luma_cache_row(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    scratch: &mut [u8],
    tags: &mut [usize],
) -> EidosResult<()> {
    let slot = y % tags.len();
    if tags[slot] == y {
        return Ok(());
    }
    let row = src.row(y)?;
    let out = &mut scratch[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Yuyv => {
            eidos_frame::luma_strided_row(2, width, row.data(), out);
        }
        LumaSourceKind::PackedColor(channels) => {
            eidos_frame::packed_luma_row(channels, width, row.data(), out);
        }
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "median luma cache requires YUYV or packed color rows",
            });
        }
    }
    tags[slot] = y;
    Ok(())
}

pub(crate) fn packed_luma_cache_row(scratch: &[u8], width: usize, y: usize) -> &[u8] {
    packed_luma_cache_row_with_slots(scratch, width, y, 3)
}

fn packed_luma_cache_row_with_slots(scratch: &[u8], width: usize, y: usize, slots: usize) -> &[u8] {
    let slot = y % slots;
    &scratch[slot * width..(slot + 1) * width]
}

pub(crate) fn median_filter_packed_rows_3x3(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    channels: eidos_frame::PackedChannels,
    width: usize,
    dst: &mut [u8],
) {
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    for (x, dst) in dst.iter_mut().enumerate().take(width) {
        let x0 = x.saturating_sub(1) * bpp;
        let x1 = x * bpp;
        let x2 = (x + 1).min(width.saturating_sub(1)) * bpp;
        *dst = median9([
            packed_luma_fast(&row0[x0..x0 + bpp], offsets),
            packed_luma_fast(&row0[x1..x1 + bpp], offsets),
            packed_luma_fast(&row0[x2..x2 + bpp], offsets),
            packed_luma_fast(&row1[x0..x0 + bpp], offsets),
            packed_luma_fast(&row1[x1..x1 + bpp], offsets),
            packed_luma_fast(&row1[x2..x2 + bpp], offsets),
            packed_luma_fast(&row2[x0..x0 + bpp], offsets),
            packed_luma_fast(&row2[x1..x1 + bpp], offsets),
            packed_luma_fast(&row2[x2..x2 + bpp], offsets),
        ]);
    }
}

pub(crate) fn speckle_rows_3x3_clamp(
    config: SpeckleDenoiseConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if matches!(
        src.kind(),
        LumaSourceKind::PackedColor(_) | LumaSourceKind::Yuyv
    ) {
        return speckle_packed_rows_3x3_cached(config, src, dst, scratch);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let rows = match (src.row(y0), src.row(y1), src.row(y2)) {
            (Ok(row0), Ok(row1), Ok(row2)) => (row0, row1, row2),
            _ => {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "speckle denoise source row is outside frame data",
                });
                return;
            }
        };
        match rows.0.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                speckle_contiguous_u8_rows_3x3(
                    rows.0.data(),
                    rows.1.data(),
                    rows.2.data(),
                    width,
                    config.threshold,
                    dst_row.data(),
                );
            }
            LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_) => {
                unreachable!("derived-luma speckle rows use the luma row cache")
            }
        }
    });
    result
}

pub(crate) fn speckle_packed_rows_3x3_cached(
    config: SpeckleDenoiseConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    scratch.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            if let Err(err) = ensure_packed_luma_cache_row(src, width, yy, scratch, &mut tags) {
                result = Err(err);
                return;
            }
        }
        let row0 = packed_luma_cache_row(scratch, width, y0);
        let row1 = packed_luma_cache_row(scratch, width, y1);
        let row2 = packed_luma_cache_row(scratch, width, y2);
        speckle_contiguous_u8_rows_3x3(row0, row1, row2, width, config.threshold, dst_row.data());
    });
    result
}

pub(crate) fn speckle_contiguous_u8_rows_3x3(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    threshold: u8,
    dst: &mut [u8],
) {
    if width == 0 {
        return;
    }
    dst[0] = speckle_value(
        [
            row0[0],
            row0[0],
            row0[1.min(row0.len().saturating_sub(1))],
            row1[0],
            row1[0],
            row1[1.min(row1.len().saturating_sub(1))],
            row2[0],
            row2[0],
            row2[1.min(row2.len().saturating_sub(1))],
        ],
        threshold,
    );
    for x in 1..width.saturating_sub(1) {
        dst[x] = speckle_value(
            [
                row0[x - 1],
                row0[x],
                row0[x + 1],
                row1[x - 1],
                row1[x],
                row1[x + 1],
                row2[x - 1],
                row2[x],
                row2[x + 1],
            ],
            threshold,
        );
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = speckle_value(
            [
                row0[x - 1],
                row0[x],
                row0[x],
                row1[x - 1],
                row1[x],
                row1[x],
                row2[x - 1],
                row2[x],
                row2[x],
            ],
            threshold,
        );
    }
}

#[derive(Clone, Copy)]
struct SpeckleSortedTriple {
    low: u8,
    middle: u8,
    high: u8,
}

#[inline(always)]
fn sort_speckle_triple(a: u8, b: u8, c: u8) -> SpeckleSortedTriple {
    let low_pair = a.min(b);
    let high_pair = a.max(b);
    SpeckleSortedTriple {
        low: low_pair.min(c),
        middle: low_pair.max(high_pair.min(c)),
        high: high_pair.max(c),
    }
}

#[inline(always)]
fn median_speckle_triple(a: u8, b: u8, c: u8) -> u8 {
    let low_pair = a.min(b);
    let high_pair = a.max(b);
    low_pair.max(high_pair.min(c))
}

#[inline(always)]
fn median_of_speckle_triples(
    first: SpeckleSortedTriple,
    second: SpeckleSortedTriple,
    third: SpeckleSortedTriple,
) -> u8 {
    let max_low = first.low.max(second.low).max(third.low);
    let middle_middle = median_speckle_triple(first.middle, second.middle, third.middle);
    let min_high = first.high.min(second.high).min(third.high);
    median_speckle_triple(max_low, middle_middle, min_high)
}

#[inline(always)]
fn threshold_speckle_median(center: u8, median: u8, threshold: u8) -> u8 {
    if center.abs_diff(median) >= threshold {
        median
    } else {
        center
    }
}

#[inline(always)]
fn speckle_pair_scalar_pixel(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    row3: &[u8],
    left: usize,
    center: usize,
    right: usize,
    threshold: u8,
) -> (u8, u8) {
    let sorted0 = sort_speckle_triple(row0[left], row0[center], row0[right]);
    let sorted1 = sort_speckle_triple(row1[left], row1[center], row1[right]);
    let sorted2 = sort_speckle_triple(row2[left], row2[center], row2[right]);
    let sorted3 = sort_speckle_triple(row3[left], row3[center], row3[right]);
    (
        threshold_speckle_median(
            row1[center],
            median_of_speckle_triples(sorted0, sorted1, sorted2),
            threshold,
        ),
        threshold_speckle_median(
            row2[center],
            median_of_speckle_triples(sorted1, sorted2, sorted3),
            threshold,
        ),
    )
}

#[inline(always)]
fn prepend_speckle_carry(carry: u8, center: [u8; 16]) -> [u8; 16] {
    let [
        center0,
        center1,
        center2,
        center3,
        center4,
        center5,
        center6,
        center7,
        center8,
        center9,
        center10,
        center11,
        center12,
        center13,
        center14,
        _,
    ] = center;
    [
        carry, center0, center1, center2, center3, center4, center5, center6, center7, center8,
        center9, center10, center11, center12, center13, center14,
    ]
}

/// Exact adjacent-output-row scalar candidate for the 3x3 clamp route.
///
/// Each source row's horizontal triple is sorted once, then shared by the two
/// vertically adjacent output medians. The fixed 16-pixel block is deliberate:
/// it gives scalar LLVM builds one 32-output loop to vectorize and audit.
#[inline(never)]
pub(crate) fn speckle_contiguous_u8_row_pair_3x3(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    row3: &[u8],
    width: usize,
    threshold: u8,
    dst0: &mut [u8],
    dst1: &mut [u8],
) {
    if width == 0 {
        return;
    }
    let row0 = &row0[..width];
    let row1 = &row1[..width];
    let row2 = &row2[..width];
    let row3 = &row3[..width];
    let dst0 = &mut dst0[..width];
    let dst1 = &mut dst1[..width];

    let (first0, first1) = speckle_pair_scalar_pixel(
        row0,
        row1,
        row2,
        row3,
        0,
        0,
        usize::from(width > 1),
        threshold,
    );
    dst0[0] = first0;
    dst1[0] = first1;

    const LANES: usize = 16;
    let block_count = width.saturating_sub(2) / LANES;
    let block_pixels = block_count * LANES;
    let block_end = 1 + block_pixels;
    let right_block_start = if block_count == 0 { block_end } else { 2 };
    let right_block_end = right_block_start + block_pixels;
    let (row0_centers, _) = row0[1..block_end].as_chunks::<LANES>();
    let (row0_rights, _) = row0[right_block_start..right_block_end].as_chunks::<LANES>();
    let (row1_centers, _) = row1[1..block_end].as_chunks::<LANES>();
    let (row1_rights, _) = row1[right_block_start..right_block_end].as_chunks::<LANES>();
    let (row2_centers, _) = row2[1..block_end].as_chunks::<LANES>();
    let (row2_rights, _) = row2[right_block_start..right_block_end].as_chunks::<LANES>();
    let (row3_centers, _) = row3[1..block_end].as_chunks::<LANES>();
    let (row3_rights, _) = row3[right_block_start..right_block_end].as_chunks::<LANES>();
    let (dst0_blocks, _) = dst0[1..block_end].as_chunks_mut::<LANES>();
    let (dst1_blocks, _) = dst1[1..block_end].as_chunks_mut::<LANES>();
    let blocks = row0_centers
        .iter()
        .zip(row0_rights)
        .zip(row1_centers)
        .zip(row1_rights)
        .zip(row2_centers)
        .zip(row2_rights)
        .zip(row3_centers)
        .zip(row3_rights)
        .zip(dst0_blocks)
        .zip(dst1_blocks);
    let mut carries = u32::from_le_bytes([row0[0], row1[0], row2[0], row3[0]]);
    for (
        (
            (
                (
                    (
                        ((((row0_center, row0_right), row1_center), row1_right), row2_center),
                        row2_right,
                    ),
                    row3_center,
                ),
                row3_right,
            ),
            output0,
        ),
        output1,
    ) in blocks
    {
        let row0_left = prepend_speckle_carry(carries as u8, *row0_center);
        let row1_left = prepend_speckle_carry((carries >> 8) as u8, *row1_center);
        let row2_left = prepend_speckle_carry((carries >> 16) as u8, *row2_center);
        let row3_left = prepend_speckle_carry((carries >> 24) as u8, *row3_center);
        carries = u32::from_le_bytes([
            row0_center[LANES - 1],
            row1_center[LANES - 1],
            row2_center[LANES - 1],
            row3_center[LANES - 1],
        ]);
        for lane in 0..LANES {
            let sorted0 = sort_speckle_triple(row0_left[lane], row0_center[lane], row0_right[lane]);
            let sorted1 = sort_speckle_triple(row1_left[lane], row1_center[lane], row1_right[lane]);
            let sorted2 = sort_speckle_triple(row2_left[lane], row2_center[lane], row2_right[lane]);
            let sorted3 = sort_speckle_triple(row3_left[lane], row3_center[lane], row3_right[lane]);
            output0[lane] = threshold_speckle_median(
                row1_center[lane],
                median_of_speckle_triples(sorted0, sorted1, sorted2),
                threshold,
            );
            output1[lane] = threshold_speckle_median(
                row2_center[lane],
                median_of_speckle_triples(sorted1, sorted2, sorted3),
                threshold,
            );
        }
    }

    let mut x = block_end;
    while x < width.saturating_sub(1) {
        let (value0, value1) =
            speckle_pair_scalar_pixel(row0, row1, row2, row3, x - 1, x, x + 1, threshold);
        dst0[x] = value0;
        dst1[x] = value1;
        x += 1;
    }

    if width > 1 {
        let last = width - 1;
        let (value0, value1) =
            speckle_pair_scalar_pixel(row0, row1, row2, row3, last - 1, last, last, threshold);
        dst0[last] = value0;
        dst1[last] = value1;
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
fn speckle_contiguous_u8_row_pair_3x3_planned(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    row3: &[u8],
    width: usize,
    threshold: u8,
    dst0: &mut [u8],
    dst1: &mut [u8],
    backend_plan: Option<eidos_frame::row_kernels::Speckle3x3RowPairInteriorPlan>,
) {
    let Some(backend_plan) = backend_plan else {
        speckle_contiguous_u8_row_pair_3x3(row0, row1, row2, row3, width, threshold, dst0, dst1);
        return;
    };
    if width == 0 {
        return;
    }

    let row0 = &row0[..width];
    let row1 = &row1[..width];
    let row2 = &row2[..width];
    let row3 = &row3[..width];
    let dst0 = &mut dst0[..width];
    let dst1 = &mut dst1[..width];

    let (first0, first1) = speckle_pair_scalar_pixel(
        row0,
        row1,
        row2,
        row3,
        0,
        0,
        usize::from(width > 1),
        threshold,
    );
    dst0[0] = first0;
    dst1[0] = first1;

    let mut x = backend_plan.execute([row0, row1, row2, row3], width, threshold, dst0, dst1);
    debug_assert!(
        x > 1,
        "selected Speckle backend must execute a vector block"
    );
    while x < width.saturating_sub(1) {
        let (value0, value1) =
            speckle_pair_scalar_pixel(row0, row1, row2, row3, x - 1, x, x + 1, threshold);
        dst0[x] = value0;
        dst1[x] = value1;
        x += 1;
    }

    if width > 1 {
        let last = width - 1;
        let (value0, value1) =
            speckle_pair_scalar_pixel(row0, row1, row2, row3, last - 1, last, last, threshold);
        dst0[last] = value0;
        dst1[last] = value1;
    }
}

impl crate::scratch_pool::Reusable for DerivedLuma3x3Scratch {
    type Shape = usize;

    fn build(width: usize) -> Self {
        Self::new(width)
    }

    fn reset(&mut self, width: usize) -> bool {
        self.tags = [usize::MAX; 3];
        crate::scratch_pool::fits(&self.rows, width.saturating_mul(3))
    }
}

impl crate::scratch_pool::Reusable for Speckle3x3PairScratch {
    type Shape = (usize, LumaSourceKind);

    fn build((width, source): (usize, LumaSourceKind)) -> Self {
        Self::new(width, source)
    }

    fn reset(&mut self, (width, source): (usize, LumaSourceKind)) -> bool {
        let cached_rows = usize::from(source_needs_luma_cache(source)).saturating_mul(4);
        self.tags = [usize::MAX; 4];
        crate::scratch_pool::fits(&self.rows, width.saturating_mul(cached_rows))
    }
}

#[cfg(test)]
mod speckle_row_pair_tests {
    use super::{speckle_contiguous_u8_row_pair_3x3, speckle_contiguous_u8_rows_3x3};

    const SOURCE_GUARD: u8 = 0xD3;
    const DST_GUARD: u8 = 0xA7;

    fn deterministic_row(width: usize, seed: u32) -> Vec<u8> {
        let mut state = seed;
        let mut row = vec![SOURCE_GUARD; width.saturating_add(19)];
        for value in &mut row[..width] {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            *value = (state >> 9) as u8;
        }
        row
    }

    fn assert_pair_matches_retained_rows(rows: [&[u8]; 4], width: usize, threshold: u8) {
        let mut expected0 = vec![DST_GUARD; width.saturating_add(23)];
        let mut expected1 = vec![DST_GUARD; width.saturating_add(23)];
        let mut actual0 = vec![DST_GUARD; width.saturating_add(23)];
        let mut actual1 = vec![DST_GUARD; width.saturating_add(23)];

        speckle_contiguous_u8_rows_3x3(rows[0], rows[1], rows[2], width, threshold, &mut expected0);
        speckle_contiguous_u8_rows_3x3(rows[1], rows[2], rows[3], width, threshold, &mut expected1);
        speckle_contiguous_u8_row_pair_3x3(
            rows[0],
            rows[1],
            rows[2],
            rows[3],
            width,
            threshold,
            &mut actual0,
            &mut actual1,
        );

        assert_eq!(&actual0[..width], &expected0[..width]);
        assert_eq!(&actual1[..width], &expected1[..width]);
        assert!(actual0[width..].iter().all(|&value| value == DST_GUARD));
        assert!(actual1[width..].iter().all(|&value| value == DST_GUARD));
    }

    #[test]
    fn adjacent_speckle_rows_match_retained_kernel_for_every_small_width_and_threshold_edge() {
        for width in 0..=130 {
            let storage = [
                deterministic_row(width, 0x15A4_3901),
                deterministic_row(width, 0xA7E9_102D),
                deterministic_row(width, 0xC39B_74F1),
                deterministic_row(width, 0x6D25_EA83),
            ];
            let before = storage.clone();
            let rows = [
                &storage[0][..width],
                &storage[1][..width],
                &storage[2][..width],
                &storage[3][..width],
            ];
            for threshold in [0, 1, 2, 7, 8, 16, 63, 127, 128, 254, 255] {
                assert_pair_matches_retained_rows(rows, width, threshold);
            }
            assert_eq!(storage, before, "source changed at width {width}");
            assert!(
                storage
                    .iter()
                    .all(|row| row[width..].iter().all(|&value| value == SOURCE_GUARD)),
                "source guard changed at width {width}"
            );
        }
    }

    #[test]
    fn adjacent_speckle_rows_accept_clamped_and_repeated_source_aliases() {
        for width in [
            0, 1, 2, 3, 15, 16, 17, 18, 31, 32, 33, 34, 47, 48, 49, 63, 64, 65, 127, 128, 129,
        ] {
            let first = deterministic_row(width, 0x519B_72D3);
            let second = deterministic_row(width, 0xE6A1_0C47);
            let first = &first[..width];
            let second = &second[..width];
            for threshold in [1, 19, 128, 255] {
                assert_pair_matches_retained_rows([first, first, second, second], width, threshold);
                assert_pair_matches_retained_rows([second, first, first, second], width, threshold);
            }
        }
    }
}
