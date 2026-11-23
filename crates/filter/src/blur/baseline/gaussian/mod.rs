pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
mod binomial;
mod exact;
#[cfg(feature = "rayon")]
use eidos_core::sync::{AtomicU64, Ordering};
use eidos_core::time::Instant;
pub(crate) use exact::{
    GAUSSIAN_MAX_RADIUS, GAUSSIAN_U32_MAX_RADIUS, GaussianExactScratch, gaussian_blur_exact_into,
    gaussian_blur_rows_exact,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct GaussianStageTimings {
    enabled: bool,
    pub(crate) horizontal_ns: u128,
    pub(crate) vertical_output_ns: u128,
}

impl GaussianStageTimings {
    pub(crate) fn new(enabled: bool) -> Self {
        Self {
            enabled,
            ..Self::default()
        }
    }

    fn start(&self) -> Option<Instant> {
        self.enabled.then(Instant::now)
    }

    fn add_horizontal(&mut self, started: Option<Instant>) {
        if let Some(started) = started {
            self.horizontal_ns = self
                .horizontal_ns
                .saturating_add(started.elapsed().as_nanos());
        }
    }

    fn add_vertical_output(&mut self, started: Option<Instant>) {
        if let Some(started) = started {
            self.vertical_output_ns = self
                .vertical_output_ns
                .saturating_add(started.elapsed().as_nanos());
        }
    }
}

pub(crate) fn validate_positive_sigma(value: f32, name: &'static str) -> EidosResult<()> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(EidosError::InvalidFrameDescriptor { reason: name })
    }
}

pub(crate) fn gaussian_blur_rows(
    config: BlurConfig,
    src: &LumaRows<'_>,
    dst_frame: &mut eidos_core::FrameLease,
    vertical_sums: &mut Vec<u32>,
    horizontal_sums: &mut Vec<u32>,
    horizontal_sums_u16: &mut Vec<u16>,
    horizontal_sums_i16: &mut Vec<i16>,
    horizontal_tags: &mut Vec<usize>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
    kernel: &mut Vec<u32>,
    exact: &mut GaussianExactScratch,
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    if config.radius > GAUSSIAN_MAX_RADIUS {
        return Err(EidosError::OperationFailed {
            context: "eidos-filter::gaussian_blur".to_owned(),
            reason: "radius is above 63".to_owned(),
        });
    }
    if config.radius == 1 && config.border == BorderMode::Clamp {
        let scalar_blocks = cfg!(not(any(
            feature = "simd",
            all(
                feature = "x86",
                any(target_arch = "x86", target_arch = "x86_64")
            ),
            all(
                feature = "neon",
                any(
                    target_arch = "aarch64",
                    all(target_arch = "arm", target_os = "linux")
                )
            )
        )));
        horizontal_tags.clear();
        horizontal_tags.resize(3, usize::MAX);
        luma_tags.clear();
        kernel.clear();
        kernel.extend_from_slice(&[1, 2, 1]);
        vertical_sums.clear();
        horizontal_sums.clear();
        horizontal_sums_u16.resize(src.width().saturating_mul(3), 0);
        if matches!(
            src.kind(),
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
        ) {
            let ring_rows = if scalar_blocks { 4 } else { 3 };
            luma_ring.resize(src.width().saturating_mul(ring_rows), 0);
            luma_tags.resize(ring_rows, usize::MAX);
        } else {
            luma_ring.clear();
        }
        if scalar_blocks && let Some(mut dst) = dst_frame.try_as_contiguous_visible_plane_mut(0)? {
            return gaussian_blur_rows_3x3_clamp_scalar_contiguous(
                src,
                dst.data(),
                luma_ring,
                luma_tags,
                timings,
            );
        }
        if scalar_blocks && !luma_tags.is_empty() {
            luma_ring.resize(src.width().saturating_mul(3), 0);
            luma_tags.resize(3, usize::MAX);
        }
        let mut dst = dst_frame.visible_rows_mut(0)?;
        return gaussian_blur_rows_3x3_separable_clamp_u16(
            src,
            &mut dst,
            horizontal_sums_u16,
            horizontal_tags,
            luma_ring,
            luma_tags,
            timings,
        );
    }
    if config.radius == 2 && config.border == BorderMode::Clamp {
        kernel.clear();
        kernel.extend_from_slice(&[1, 4, 6, 4, 1]);
        vertical_sums.resize(src.width(), 0);
        horizontal_sums.clear();
        let mut dst = dst_frame.visible_rows_mut(0)?;
        if binomial::vector_route() {
            horizontal_sums_u16.clear();
            return separable_clamp_ring_rows::<_, 5>(
                src,
                &mut dst,
                horizontal_sums_i16,
                horizontal_tags,
                luma_ring,
                luma_tags,
                timings,
                (binomial::horizontal_row5, binomial::vertical_row5),
            );
        }
        horizontal_sums_i16.clear();
        return separable_clamp_ring_rows::<_, 5>(
            src,
            &mut dst,
            horizontal_sums_u16,
            horizontal_tags,
            luma_ring,
            luma_tags,
            timings,
            (
                horizontal_gaussian_5tap_clamp_row,
                gaussian_5tap_vertical_row,
            ),
        );
    }
    // Exact radius-three binomial blur with a seven-row retained ring. The
    // fixed kernel sums to 64, so a horizontal result is at most 16,320 and
    // fits 16 bits; the vertical result is an exact rounded shift by 12.
    if config.radius == 3 && config.border == BorderMode::Clamp {
        kernel.clear();
        kernel.extend_from_slice(&[1, 6, 15, 20, 15, 6, 1]);
        vertical_sums.resize(src.width(), 0);
        horizontal_sums.clear();
        let mut dst = dst_frame.visible_rows_mut(0)?;
        if binomial::vector_route() {
            horizontal_sums_u16.clear();
            return separable_clamp_ring_rows::<_, 7>(
                src,
                &mut dst,
                horizontal_sums_i16,
                horizontal_tags,
                luma_ring,
                luma_tags,
                timings,
                (binomial::horizontal_row7, binomial::vertical_row7),
            );
        }
        horizontal_sums_i16.clear();
        return separable_clamp_ring_rows::<_, 7>(
            src,
            &mut dst,
            horizontal_sums_u16,
            horizontal_tags,
            luma_ring,
            luma_tags,
            timings,
            (
                horizontal_gaussian_7tap_clamp_row,
                gaussian_7tap_vertical_row,
            ),
        );
    }
    // Past radius 6 a window sum (at most `255 * 16^r`) outgrows `u32`; those
    // radii sum in `u64` or 320 bits. Up to 6 the `u32` rows below are exact:
    // the weights total `4^r <= 2^12` and the sum plus its rounding half is
    // at most `255 * 2^24 + 2^23`.
    if config.radius > GAUSSIAN_U32_MAX_RADIUS {
        kernel.clear();
        vertical_sums.clear();
        horizontal_sums.clear();
        return gaussian_blur_rows_exact(config, src, dst_frame, exact, timings);
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    prepare_gaussian_integer_kernel(config.radius as usize, kernel);
    let kernel_sum = kernel.iter().copied().sum::<u32>().max(1);
    let area = kernel_sum.saturating_mul(kernel_sum).max(1);
    vertical_sums.resize(width, 0);
    horizontal_sums.resize(width.saturating_mul(height), 0);
    let stage = timings.start();
    for y in 0..height {
        gaussian_horizontal_sum_row(
            config.border,
            src,
            width,
            height,
            y as i32,
            radius,
            kernel,
            kernel_sum,
            &mut horizontal_sums[y * width..(y + 1) * width],
        )?;
    }
    timings.add_horizontal(stage);
    let mut dst = dst_frame.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let stage = timings.start();
        vertical_sums.fill(0);
        for yy in y as i32 - radius..=y as i32 + radius {
            let wy = kernel[(yy - (y as i32 - radius)) as usize];
            if yy < 0 || yy >= height as i32 {
                match config.border {
                    BorderMode::Constant(value) => {
                        let horizontal = u32::from(value)
                            .saturating_mul(kernel_sum)
                            .saturating_mul(wy);
                        for sum in vertical_sums.iter_mut().take(width) {
                            *sum = sum.saturating_add(horizontal);
                        }
                        continue;
                    }
                    BorderMode::Transparent => continue,
                    BorderMode::Skip
                    | BorderMode::Clamp
                    | BorderMode::Mirror
                    | BorderMode::Repeat
                    | BorderMode::Reflect101 => {}
                }
            }
            let row = match gaussian_horizontal_row_for_y(
                config.border,
                horizontal_sums,
                width,
                height,
                yy,
            ) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            for (sum, horizontal) in vertical_sums.iter_mut().zip(row.iter()) {
                *sum = sum.saturating_add(horizontal.saturating_mul(wy));
            }
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = ((vertical_sums[x] + area / 2) / area).min(255) as u8;
        }
        timings.add_vertical_output(stage);
    });
    result
}

fn horizontal_gaussian_5tap_clamp_row(
    data: &[u8],
    width: usize,
    out: &mut [u16],
) -> EidosResult<()> {
    if data.len() < width || out.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian 5x5 source or scratch row is shorter than visible width",
        });
    }
    if width == 0 {
        return Ok(());
    }

    let edge = |x: usize| {
        u16::from(data[x.saturating_sub(2)])
            + 4 * u16::from(data[x.saturating_sub(1)])
            + 6 * u16::from(data[x])
            + 4 * u16::from(data[x.saturating_add(1).min(width - 1)])
            + u16::from(data[x.saturating_add(2).min(width - 1)])
    };
    let left_end = width.min(2);
    for x in 0..left_end {
        out[x] = edge(x);
    }
    let interior_end = width.saturating_sub(2);
    if interior_end > 2 {
        let interior_len = interior_end - 2;
        for (out, ((((left2, left1), center), right1), right2)) in
            out[2..interior_end].iter_mut().zip(
                data[..interior_len]
                    .iter()
                    .zip(data[1..1 + interior_len].iter())
                    .zip(data[2..2 + interior_len].iter())
                    .zip(data[3..3 + interior_len].iter())
                    .zip(data[4..4 + interior_len].iter()),
            )
        {
            *out = u16::from(*left2)
                + 4 * u16::from(*left1)
                + 6 * u16::from(*center)
                + 4 * u16::from(*right1)
                + u16::from(*right2);
        }
    }
    for x in interior_end.max(left_end)..width {
        out[x] = edge(x);
    }
    Ok(())
}

fn gaussian_5tap_vertical_row(rows: [&[u16]; 5], dst: &mut [u8]) {
    for (out, ((((row0, row1), row2), row3), row4)) in dst.iter_mut().zip(
        rows[0]
            .iter()
            .zip(rows[1].iter())
            .zip(rows[2].iter())
            .zip(rows[3].iter())
            .zip(rows[4].iter()),
    ) {
        let sum = u32::from(*row0)
            + 4 * u32::from(*row1)
            + 6 * u32::from(*row2)
            + 4 * u32::from(*row3)
            + u32::from(*row4);
        *out = ((sum + 128) >> 8) as u8;
    }
}

/// Runs a separable clamp-border filter of `N` taps (radius `N / 2`) over
/// `N` retained rows of horizontal sums: each source row is converted to
/// luma and summed once, and each output row reads the `N` clamped rows.
/// `rows` are the horizontal and vertical row kernels, such as the scalar
/// `u16` rows or the vector `i16` rows of [`binomial`].
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn separable_clamp_ring_rows<T: Copy + Default, const N: usize>(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    horizontal_sums: &mut Vec<T>,
    horizontal_tags: &mut Vec<usize>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
    timings: &mut GaussianStageTimings,
    rows: (
        fn(&[u8], usize, &mut [T]) -> EidosResult<()>,
        fn([&[T]; N], &mut [u8]),
    ),
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }

    horizontal_sums.resize(width.saturating_mul(N), T::default());
    horizontal_tags.clear();
    horizontal_tags.resize(N, usize::MAX);
    if matches!(
        src.kind(),
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
    ) {
        luma_ring.resize(width.saturating_mul(N), 0);
        luma_tags.clear();
        luma_tags.resize(N, usize::MAX);
    } else {
        luma_ring.clear();
        luma_tags.clear();
    }

    let (horizontal, vertical) = rows;
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let mut source_rows = [0usize; N];
        for (tap, source_y) in source_rows.iter_mut().enumerate() {
            *source_y = (y + tap).saturating_sub(N / 2).min(height - 1);
        }
        let horizontal_stage = timings.start();
        for source_y in source_rows {
            if let Err(err) = ensure_ring_horizontal_row::<T, N>(
                src,
                width,
                source_y,
                horizontal_sums,
                horizontal_tags,
                luma_ring,
                luma_tags,
                horizontal,
            ) {
                result = Err(err);
                return;
            }
        }
        timings.add_horizontal(horizontal_stage);
        let rows = source_rows.map(|source_y| {
            let slot = source_y % N;
            &horizontal_sums[slot * width..(slot + 1) * width]
        });
        let vertical_stage = timings.start();
        vertical(rows, &mut dst_row.data()[..width]);
        timings.add_vertical_output(vertical_stage);
    });
    result
}

#[allow(clippy::too_many_arguments)]
fn ensure_ring_horizontal_row<T, const N: usize>(
    src: &LumaRows<'_>,
    width: usize,
    y: usize,
    horizontal_sums: &mut [T],
    horizontal_tags: &mut [usize],
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
    horizontal: fn(&[u8], usize, &mut [T]) -> EidosResult<()>,
) -> EidosResult<()> {
    let slot = y % N;
    if horizontal_tags.get(slot).copied() == Some(y) {
        return Ok(());
    }
    let out = slot
        .checked_mul(width)
        .and_then(|start| horizontal_sums.get_mut(start..start.checked_add(width)?))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "separable blur horizontal scratch row is outside buffer",
        })?;

    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let row = src.row(y)?;
            horizontal(row.data(), width, out)?;
        }
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            ensure_derived_luma_ring_row(src, width, y, luma_ring, luma_tags)?;
            let luma = derived_luma_ring_row(luma_ring, width, y, N);
            horizontal(luma, width, out)?;
        }
    }
    horizontal_tags[slot] = y;
    Ok(())
}

/// The Rayon route of [`separable_clamp_ring_rows`] for native luma rows:
/// every row-executor task keeps its own `N`-row ring from `pool` and fills
/// its halo on entry, so the output is the serial route's. `None` when the
/// rows are derived or the scheduler would stay serial.
#[allow(clippy::type_complexity)]
pub(crate) fn separable_clamp_ring_rows_parallel<T: Copy + Default + Send, const N: usize>(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    pool: &eidos_frame::worker_scratch::WorkerScratchPool<RingBand<T>>,
    rows: (
        fn(&[u8], usize, &mut [T]) -> EidosResult<()>,
        fn([&[T]; N], &mut [u8]),
    ),
) -> EidosResult<Option<ParallelBlurExecution>> {
    #[cfg(feature = "rayon")]
    {
        let width = src.width();
        let height = src.len();
        if !matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
            || !rayon_blur_work_is_sufficient(width, height)
        {
            return Ok(None);
        }
        let shape = (width, N);
        let (horizontal, vertical) = rows;
        let report = eidos_frame::row_execution::for_each_visible_row_mut_with_state(
            dst,
            0,
            crate::scratch_pool::task_scratch(pool, shape),
            |band, y, dst_row| {
                let mut source_rows = [0usize; N];
                for (tap, source_y) in source_rows.iter_mut().enumerate() {
                    *source_y = (y + tap).saturating_sub(N / 2).min(height - 1);
                }
                for source_y in source_rows {
                    let slot = source_y % N;
                    if band.tags[slot] != source_y {
                        let out = &mut band.sums[slot * width..(slot + 1) * width];
                        horizontal(src.row(source_y)?.data(), width, out)?;
                        band.tags[slot] = source_y;
                    }
                }
                let sums = &band.sums;
                vertical(
                    source_rows.map(|source_y| {
                        let slot = source_y % N;
                        &sums[slot * width..(slot + 1) * width]
                    }),
                    &mut dst_row[..width],
                );
                Ok(())
            },
        )?;
        Ok(Some(ParallelBlurExecution {
            report,
            transient_scratch_bytes: width
                .saturating_mul(N)
                .saturating_mul(core::mem::size_of::<T>())
                .saturating_mul(report.worker_threads()),
        }))
    }
    #[cfg(not(feature = "rayon"))]
    {
        let _ = (src, dst, pool, rows);
        Ok(None)
    }
}

/// One task's ring of [`separable_clamp_ring_rows_parallel`]: `N` rows of
/// horizontal sums and the source row each slot holds.
#[derive(Default)]
pub(crate) struct RingBand<T> {
    sums: Vec<T>,
    tags: Vec<usize>,
}

impl<T> RingBand<T> {
    /// Bytes the ring holds.
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.sums
            .capacity()
            .saturating_mul(core::mem::size_of::<T>())
            + self
                .tags
                .capacity()
                .saturating_mul(core::mem::size_of::<usize>())
    }
}

impl<T: Copy + Default> crate::scratch_pool::Reusable for RingBand<T> {
    /// Row width and taps.
    type Shape = (usize, usize);

    fn build((width, taps): Self::Shape) -> Self {
        Self {
            sums: vec![T::default(); width.saturating_mul(taps)],
            tags: vec![usize::MAX; taps],
        }
    }

    fn reset(&mut self, (width, taps): Self::Shape) -> bool {
        crate::scratch_pool::refill(&mut self.tags, taps, usize::MAX)
            && crate::scratch_pool::fits(&self.sums, width.saturating_mul(taps))
    }
}

/// Op-owned task rings of [`separable_clamp_ring_rows_parallel`], one pool
/// per horizontal-sum type.
#[derive(Default)]
pub(crate) struct RingPools {
    pub(crate) i16: eidos_frame::worker_scratch::WorkerScratchPool<RingBand<i16>>,
    pub(crate) u16: eidos_frame::worker_scratch::WorkerScratchPool<RingBand<u16>>,
}

impl RingPools {
    /// Bytes the retained task rings hold.
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.i16.retained_bytes(RingBand::capacity_bytes)
            + self.u16.retained_bytes(RingBand::capacity_bytes)
    }
}

/// The Rayon route of a 5x5 or 7x7 clamp binomial blur on the same row
/// kernels as the serial ring, or `None` for other configurations, derived
/// rows, or work the scheduler keeps serial.
pub(crate) fn try_gaussian_ring_parallel(
    config: BlurConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    pools: &RingPools,
) -> EidosResult<Option<ParallelBlurExecution>> {
    if config.border != BorderMode::Clamp {
        return Ok(None);
    }
    let vector = binomial::vector_route();
    match config.radius {
        2 if vector => separable_clamp_ring_rows_parallel::<_, 5>(
            src,
            dst,
            &pools.i16,
            (binomial::horizontal_row5, binomial::vertical_row5),
        ),
        2 => separable_clamp_ring_rows_parallel::<_, 5>(
            src,
            dst,
            &pools.u16,
            (
                horizontal_gaussian_5tap_clamp_row,
                gaussian_5tap_vertical_row,
            ),
        ),
        3 if vector => separable_clamp_ring_rows_parallel::<_, 7>(
            src,
            dst,
            &pools.i16,
            (binomial::horizontal_row7, binomial::vertical_row7),
        ),
        3 => separable_clamp_ring_rows_parallel::<_, 7>(
            src,
            dst,
            &pools.u16,
            (
                horizontal_gaussian_7tap_clamp_row,
                gaussian_7tap_vertical_row,
            ),
        ),
        _ => Ok(None),
    }
}

fn horizontal_gaussian_7tap_clamp_row(
    data: &[u8],
    width: usize,
    out: &mut [u16],
) -> EidosResult<()> {
    if data.len() < width || out.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian 7x7 source or scratch row is shorter than visible width",
        });
    }
    if width == 0 {
        return Ok(());
    }

    #[inline(always)]
    fn weighted(data: &[u8], width: usize, x: usize) -> u16 {
        u16::from(data[x.saturating_sub(3)])
            + 6 * u16::from(data[x.saturating_sub(2)])
            + 15 * u16::from(data[x.saturating_sub(1)])
            + 20 * u16::from(data[x])
            + 15 * u16::from(data[x.saturating_add(1).min(width - 1)])
            + 6 * u16::from(data[x.saturating_add(2).min(width - 1)])
            + u16::from(data[x.saturating_add(3).min(width - 1)])
    }

    let left_end = width.min(3);
    for x in 0..left_end {
        out[x] = weighted(data, width, x);
    }
    let interior_end = width.saturating_sub(3);
    if interior_end > 3 {
        let interior_len = interior_end - 3;
        for (out, ((((((left3, left2), left1), center), right1), right2), right3)) in
            out[3..interior_end].iter_mut().zip(
                data[..interior_len]
                    .iter()
                    .zip(data[1..1 + interior_len].iter())
                    .zip(data[2..2 + interior_len].iter())
                    .zip(data[3..3 + interior_len].iter())
                    .zip(data[4..4 + interior_len].iter())
                    .zip(data[5..5 + interior_len].iter())
                    .zip(data[6..6 + interior_len].iter()),
            )
        {
            *out = u16::from(*left3)
                + 6 * u16::from(*left2)
                + 15 * u16::from(*left1)
                + 20 * u16::from(*center)
                + 15 * u16::from(*right1)
                + 6 * u16::from(*right2)
                + u16::from(*right3);
        }
    }
    for x in interior_end.max(left_end)..width {
        out[x] = weighted(data, width, x);
    }
    Ok(())
}

fn gaussian_7tap_vertical_row(rows: [&[u16]; 7], dst: &mut [u8]) {
    for (out, ((((((row0, row1), row2), row3), row4), row5), row6)) in dst.iter_mut().zip(
        rows[0]
            .iter()
            .zip(rows[1].iter())
            .zip(rows[2].iter())
            .zip(rows[3].iter())
            .zip(rows[4].iter())
            .zip(rows[5].iter())
            .zip(rows[6].iter()),
    ) {
        let sum = u32::from(*row0)
            + 6 * u32::from(*row1)
            + 15 * u32::from(*row2)
            + 20 * u32::from(*row3)
            + 15 * u32::from(*row4)
            + 6 * u32::from(*row5)
            + u32::from(*row6);
        *out = ((sum + 2_048) >> 12) as u8;
    }
}

pub(crate) fn gaussian_blur_rows_3x3_separable_clamp_u16(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    horizontal_sums: &mut [u16],
    horizontal_tags: &mut [usize],
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if cfg!(not(any(
        feature = "simd",
        all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ),
        all(
            feature = "neon",
            any(
                target_arch = "aarch64",
                all(target_arch = "arm", target_os = "linux")
            )
        )
    ))) {
        let _ = (horizontal_sums.len(), horizontal_tags.len());
        return gaussian_blur_rows_3x3_clamp_scalar_blocks(
            src, dst, width, height, luma_ring, luma_tags, timings,
        );
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let stage = timings.start();
        for yy in [y0, y1, y2] {
            if let Err(err) = ensure_gaussian_3tap_row_u16(
                src,
                width,
                yy,
                horizontal_sums,
                horizontal_tags,
                luma_ring,
                luma_tags,
            ) {
                result = Err(err);
                return;
            }
        }
        timings.add_horizontal(stage);
        let stage = timings.start();
        let row0 = gaussian_3tap_ring_row_u16(horizontal_sums, width, y0, horizontal_tags.len());
        let row1 = gaussian_3tap_ring_row_u16(horizontal_sums, width, y1, horizontal_tags.len());
        let row2 = gaussian_3tap_ring_row_u16(horizontal_sums, width, y2, horizontal_tags.len());
        let dst_data = dst_row.data();
        gaussian_3tap_vertical_row(row0, row1, row2, dst_data, width);
        timings.add_vertical_output(stage);
    });
    result
}

fn gaussian_blur_rows_3x3_clamp_scalar_contiguous(
    src: &LumaRows<'_>,
    dst: &mut [u8],
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let visible_len = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian scalar contiguous destination size overflowed",
        })?;
    let dst = dst
        .get_mut(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian scalar contiguous destination is shorter than visible dimensions",
        })?;
    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            gaussian_blur_rows_3x3_clamp_scalar_native_contiguous(src, dst, width, height, timings)
        }
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            gaussian_blur_rows_3x3_clamp_scalar_derived_contiguous(
                src, dst, width, height, luma_ring, luma_tags, timings,
            )
        }
    }
}

fn gaussian_blur_rows_3x3_clamp_scalar_native_contiguous(
    src: &LumaRows<'_>,
    dst: &mut [u8],
    width: usize,
    height: usize,
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    for y in (0..height).step_by(2) {
        let stage = timings.start();
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let dst_start = y * width;
        if y + 1 == height {
            let rows = match (src.row(y0), src.row(y1), src.row(y2)) {
                (Ok(row0), Ok(row1), Ok(row2)) => [row0.data(), row1.data(), row2.data()],
                _ => {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "Gaussian scalar block source row is outside frame data",
                    });
                }
            };
            if rows.iter().any(|row| row.len() < width) {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "Gaussian scalar block source row is shorter than visible width",
                });
            }
            gaussian_3x3_clamp_scalar_row(rows, &mut dst[dst_start..dst_start + width]);
            timings.add_vertical_output(stage);
            continue;
        }

        let y3 = (y + 2).min(height.saturating_sub(1));
        let rows = match (src.row(y0), src.row(y1), src.row(y2), src.row(y3)) {
            (Ok(row0), Ok(row1), Ok(row2), Ok(row3)) => {
                [row0.data(), row1.data(), row2.data(), row3.data()]
            }
            _ => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "Gaussian scalar block source row is outside frame data",
                });
            }
        };
        if rows.iter().any(|row| row.len() < width) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Gaussian scalar block source row is shorter than visible width",
            });
        }
        let dst_pair = &mut dst[dst_start..dst_start + 2 * width];
        let (dst0, dst1) = dst_pair.split_at_mut(width);
        gaussian_3x3_clamp_scalar_row_pair(rows, dst0, dst1);
        timings.add_vertical_output(stage);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn gaussian_blur_rows_3x3_clamp_scalar_derived_contiguous(
    src: &LumaRows<'_>,
    dst: &mut [u8],
    width: usize,
    height: usize,
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    const RING_ROWS: usize = 4;
    if luma_tags.len() != RING_ROWS || luma_ring.len() < width.saturating_mul(RING_ROWS) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian paired derived-luma ring is shorter than configured dimensions",
        });
    }

    for y in (0..height).step_by(2) {
        let stage = timings.start();
        let ys = [
            y.saturating_sub(1),
            y,
            (y + 1).min(height.saturating_sub(1)),
        ];
        for source_y in ys {
            ensure_derived_luma_ring_row(src, width, source_y, luma_ring, luma_tags)?;
        }
        let dst_start = y * width;
        if y + 1 == height {
            let rows = [
                derived_luma_ring_row(luma_ring, width, ys[0], RING_ROWS),
                derived_luma_ring_row(luma_ring, width, ys[1], RING_ROWS),
                derived_luma_ring_row(luma_ring, width, ys[2], RING_ROWS),
            ];
            gaussian_3x3_clamp_scalar_row(rows, &mut dst[dst_start..dst_start + width]);
            timings.add_vertical_output(stage);
            continue;
        }

        let y3 = (y + 2).min(height.saturating_sub(1));
        ensure_derived_luma_ring_row(src, width, y3, luma_ring, luma_tags)?;
        let rows = [
            derived_luma_ring_row(luma_ring, width, ys[0], RING_ROWS),
            derived_luma_ring_row(luma_ring, width, ys[1], RING_ROWS),
            derived_luma_ring_row(luma_ring, width, ys[2], RING_ROWS),
            derived_luma_ring_row(luma_ring, width, y3, RING_ROWS),
        ];
        let dst_pair = &mut dst[dst_start..dst_start + 2 * width];
        let (dst0, dst1) = dst_pair.split_at_mut(width);
        gaussian_3x3_clamp_scalar_row_pair(rows, dst0, dst1);
        timings.add_vertical_output(stage);
    }
    Ok(())
}

fn gaussian_blur_rows_3x3_clamp_scalar_blocks(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            gaussian_blur_rows_3x3_clamp_scalar_native(src, dst, width, height, timings)
        }
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            gaussian_blur_rows_3x3_clamp_scalar_derived(
                src, dst, width, height, luma_ring, luma_tags, timings,
            )
        }
    }
}

fn gaussian_blur_rows_3x3_clamp_scalar_native(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let stage = timings.start();
        let rows = match (
            src.row(y.saturating_sub(1)),
            src.row(y),
            src.row((y + 1).min(height.saturating_sub(1))),
        ) {
            (Ok(row0), Ok(row1), Ok(row2)) => [row0.data(), row1.data(), row2.data()],
            _ => {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "Gaussian scalar block source row is outside frame data",
                });
                return;
            }
        };
        if rows.iter().any(|row| row.len() < width) {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "Gaussian scalar block source row is shorter than visible width",
            });
            return;
        }
        gaussian_3x3_clamp_scalar_row(rows, &mut dst_row.data()[..width]);
        timings.add_vertical_output(stage);
    });
    result
}

#[allow(clippy::too_many_arguments)]
fn gaussian_blur_rows_3x3_clamp_scalar_derived(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let stage = timings.start();
        let ys = [
            y.saturating_sub(1),
            y,
            (y + 1).min(height.saturating_sub(1)),
        ];
        for yy in ys {
            if let Err(err) = ensure_derived_luma_ring_row(src, width, yy, luma_ring, luma_tags) {
                result = Err(err);
                return;
            }
        }
        let rows = [
            derived_luma_ring_row(luma_ring, width, ys[0], 3),
            derived_luma_ring_row(luma_ring, width, ys[1], 3),
            derived_luma_ring_row(luma_ring, width, ys[2], 3),
        ];
        gaussian_3x3_clamp_scalar_row(rows, &mut dst_row.data()[..width]);
        timings.add_vertical_output(stage);
    });
    result
}

fn gaussian_3x3_clamp_scalar_row(rows: [&[u8]; 3], dst: &mut [u8]) {
    let width = dst.len();
    if width == 0 {
        return;
    }
    dst[0] = gaussian_3x3_clamp_scalar_pixel(rows, 0, 0, usize::from(width > 1));
    const LANES: usize = 16;
    let mut x = 1usize;
    while x + LANES < width {
        let values: [&[u8; LANES]; 9] = [
            (&rows[0][x - 1..x - 1 + LANES])
                .try_into()
                .expect("Gaussian top-left block"),
            (&rows[0][x..x + LANES])
                .try_into()
                .expect("Gaussian top-center block"),
            (&rows[0][x + 1..x + 1 + LANES])
                .try_into()
                .expect("Gaussian top-right block"),
            (&rows[1][x - 1..x - 1 + LANES])
                .try_into()
                .expect("Gaussian center-left block"),
            (&rows[1][x..x + LANES])
                .try_into()
                .expect("Gaussian center block"),
            (&rows[1][x + 1..x + 1 + LANES])
                .try_into()
                .expect("Gaussian center-right block"),
            (&rows[2][x - 1..x - 1 + LANES])
                .try_into()
                .expect("Gaussian bottom-left block"),
            (&rows[2][x..x + LANES])
                .try_into()
                .expect("Gaussian bottom-center block"),
            (&rows[2][x + 1..x + 1 + LANES])
                .try_into()
                .expect("Gaussian bottom-right block"),
        ];
        let mut output = [0u8; LANES];
        for lane in 0..LANES {
            let left = u16::from(values[0][lane])
                + 2 * u16::from(values[3][lane])
                + u16::from(values[6][lane]);
            let center = u16::from(values[1][lane])
                + 2 * u16::from(values[4][lane])
                + u16::from(values[7][lane]);
            let right = u16::from(values[2][lane])
                + 2 * u16::from(values[5][lane])
                + u16::from(values[8][lane]);
            output[lane] = ((left + 2 * center + right + 8) >> 4) as u8;
        }
        dst[x..x + LANES].copy_from_slice(&output);
        x += LANES;
    }
    while x < width.saturating_sub(1) {
        dst[x] = gaussian_3x3_clamp_scalar_pixel(rows, x - 1, x, x + 1);
        x += 1;
    }
    if width > 1 {
        let last = width - 1;
        dst[last] = gaussian_3x3_clamp_scalar_pixel(rows, last - 1, last, last);
    }
}

fn gaussian_3x3_clamp_scalar_row_pair(rows: [&[u8]; 4], dst0: &mut [u8], dst1: &mut [u8]) {
    let width = dst0.len().min(dst1.len());
    if width == 0 {
        return;
    }
    dst0[0] =
        gaussian_3x3_clamp_scalar_pixel([rows[0], rows[1], rows[2]], 0, 0, usize::from(width > 1));
    dst1[0] =
        gaussian_3x3_clamp_scalar_pixel([rows[1], rows[2], rows[3]], 0, 0, usize::from(width > 1));

    let interior = width.saturating_sub(2);
    if interior != 0 {
        let row0_left = &rows[0][..interior];
        let row0_center = &rows[0][1..interior + 1];
        let row0_right = &rows[0][2..interior + 2];
        let row1_left = &rows[1][..interior];
        let row1_center = &rows[1][1..interior + 1];
        let row1_right = &rows[1][2..interior + 2];
        let row2_left = &rows[2][..interior];
        let row2_center = &rows[2][1..interior + 1];
        let row2_right = &rows[2][2..interior + 2];
        let row3_left = &rows[3][..interior];
        let row3_center = &rows[3][1..interior + 1];
        let row3_right = &rows[3][2..interior + 2];
        let output0 = &mut dst0[1..interior + 1];
        let output1 = &mut dst1[1..interior + 1];
        for lane in 0..interior {
            let horizontal0 = u16::from(row0_left[lane])
                + 2 * u16::from(row0_center[lane])
                + u16::from(row0_right[lane]);
            let horizontal1 = u16::from(row1_left[lane])
                + 2 * u16::from(row1_center[lane])
                + u16::from(row1_right[lane]);
            let horizontal2 = u16::from(row2_left[lane])
                + 2 * u16::from(row2_center[lane])
                + u16::from(row2_right[lane]);
            let horizontal3 = u16::from(row3_left[lane])
                + 2 * u16::from(row3_center[lane])
                + u16::from(row3_right[lane]);
            output0[lane] = ((horizontal0 + 2 * horizontal1 + horizontal2 + 8) >> 4) as u8;
            output1[lane] = ((horizontal1 + 2 * horizontal2 + horizontal3 + 8) >> 4) as u8;
        }
    }

    if width > 1 {
        let last = width - 1;
        dst0[last] =
            gaussian_3x3_clamp_scalar_pixel([rows[0], rows[1], rows[2]], last - 1, last, last);
        dst1[last] =
            gaussian_3x3_clamp_scalar_pixel([rows[1], rows[2], rows[3]], last - 1, last, last);
    }
}

#[inline(always)]
fn gaussian_3x3_clamp_scalar_pixel(
    rows: [&[u8]; 3],
    left: usize,
    center: usize,
    right: usize,
) -> u8 {
    let column =
        |x: usize| u16::from(rows[0][x]) + 2 * u16::from(rows[1][x]) + u16::from(rows[2][x]);
    ((column(left) + 2 * column(center) + column(right) + 8) >> 4) as u8
}

/// Cache-local banded Rayon route for native 3x3 clamp Gaussian blur.
///
/// The serial implementation intentionally retains its three-row ring. This
/// route is selected only when the shared row-execution gate says parallelism
/// is justified. Every output band owns the same three-row ring as the serial
/// route and computes its one-row source halo on entry. This keeps peak
/// transient storage O(width * workers) while retaining the native and
/// portable SIMD row kernels.
pub(crate) fn try_gaussian_blur_rows_3x3_parallel(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    horizontal_sums: &mut Vec<u16>,
    timings: &mut GaussianStageTimings,
    pool: &eidos_frame::worker_scratch::WorkerScratchPool<Gaussian3x3BandState>,
) -> EidosResult<Option<ParallelBlurExecution>> {
    #[cfg(feature = "rayon")]
    {
        let width = src.width();
        let height = src.len();
        if !matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
            || !rayon_blur_work_is_sufficient(width, height)
        {
            return Ok(None);
        }

        let scratch_len = width
            .checked_mul(3)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "parallel Gaussian band-ring scratch size overflowed",
            })?;
        horizontal_sums.resize(scratch_len, 0);

        let record_timings = timings.enabled;
        let horizontal_ns = AtomicU64::new(0);
        let vertical_output_ns = AtomicU64::new(0);
        let report = eidos_frame::row_execution::for_each_visible_row_mut_with_state(
            dst,
            0,
            crate::scratch_pool::task_scratch(pool, scratch_len),
            |state, y, dst_row| {
                state.write_output_row(
                    src,
                    width,
                    height,
                    y,
                    dst_row,
                    record_timings,
                    &horizontal_ns,
                    &vertical_output_ns,
                )
            },
        )?;
        timings.horizontal_ns = timings
            .horizontal_ns
            .saturating_add(u128::from(horizontal_ns.load(Ordering::Relaxed)));
        timings.vertical_output_ns = timings
            .vertical_output_ns
            .saturating_add(u128::from(vertical_output_ns.load(Ordering::Relaxed)));
        debug_assert!(report.used_rayon());
        let transient_scratch_bytes = scratch_len
            .saturating_mul(core::mem::size_of::<u16>())
            .saturating_mul(report.worker_threads());
        Ok(Some(ParallelBlurExecution {
            report,
            transient_scratch_bytes,
        }))
    }

    #[cfg(not(feature = "rayon"))]
    {
        let _ = (src, dst, horizontal_sums, timings, pool);
        Ok(None)
    }
}

#[cfg_attr(not(feature = "rayon"), allow(dead_code))]
pub(crate) struct Gaussian3x3BandState {
    horizontal_sums: Vec<u16>,
    horizontal_tags: [usize; 3],
}

#[cfg(feature = "rayon")]
impl Gaussian3x3BandState {
    fn new(scratch_len: usize) -> Self {
        Self {
            horizontal_sums: vec![0; scratch_len],
            horizontal_tags: [usize::MAX; 3],
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn write_output_row(
        &mut self,
        src: &LumaRows<'_>,
        width: usize,
        height: usize,
        y: usize,
        dst: &mut [u8],
        record_timings: bool,
        horizontal_ns: &AtomicU64,
        vertical_output_ns: &AtomicU64,
    ) -> EidosResult<()> {
        let source_rows = [y.saturating_sub(1), y, y.saturating_add(1).min(height - 1)];
        let horizontal_started = record_timings.then(Instant::now);
        for source_y in source_rows {
            self.ensure_horizontal_row(src, width, source_y)?;
        }
        add_atomic_elapsed(horizontal_ns, horizontal_started);

        let vertical_started = record_timings.then(Instant::now);
        let row0 = gaussian_3tap_ring_row_u16(&self.horizontal_sums, width, source_rows[0], 3);
        let row1 = gaussian_3tap_ring_row_u16(&self.horizontal_sums, width, source_rows[1], 3);
        let row2 = gaussian_3tap_ring_row_u16(&self.horizontal_sums, width, source_rows[2], 3);
        gaussian_3tap_vertical_row(row0, row1, row2, dst, width);
        add_atomic_elapsed(vertical_output_ns, vertical_started);
        Ok(())
    }

    fn ensure_horizontal_row(
        &mut self,
        src: &LumaRows<'_>,
        width: usize,
        source_y: usize,
    ) -> EidosResult<()> {
        let slot = source_y % 3;
        if self.horizontal_tags[slot] == source_y {
            return Ok(());
        }
        let start = slot * width;
        let out = &mut self.horizontal_sums[start..start + width];
        let row = src.row(source_y)?;
        if !matches!(row.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "parallel Gaussian native row received a derived luma source",
            });
        }
        gaussian_3tap_horizontal_native_row(row.data(), width, out);
        self.horizontal_tags[slot] = source_y;
        Ok(())
    }
}

#[cfg(feature = "rayon")]
fn add_atomic_elapsed(total: &AtomicU64, started: Option<Instant>) {
    if let Some(started) = started {
        let elapsed = started.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64;
        let _ = total.try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
            Some(current.saturating_add(elapsed))
        });
    }
}

fn gaussian_3tap_horizontal_native_row(data: &[u8], width: usize, out: &mut [u16]) {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if super::neon::horizontal_3tap_native_row(data, width, out) {
        return;
    }
    #[cfg(all(
        not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        )),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    if super::x86::horizontal_3tap_native_row(data, width, out) {
        return;
    }
    horizontal_3tap_native_row(data, width, out);
}

fn gaussian_3tap_vertical_row(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
    width: usize,
) {
    let note = |backend| eidos_frame::backend_tally::note(backend, width);
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if super::neon::gaussian_3tap_vertical_row_u16(row0, row1, row2, dst, width) {
        return note(eidos_frame::NEON_BACKEND);
    }
    #[cfg(all(
        not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        )),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    if let Some(backend) = super::x86::gaussian_3tap_vertical_row_u16(row0, row1, row2, dst, width)
    {
        return note(backend);
    }
    #[cfg(feature = "simd")]
    {
        eidos_frame::row_kernels::simd::vertical_binomial_3tap_u16_to_u8(
            &row0[..width],
            &row1[..width],
            &row2[..width],
            &mut dst[..width],
        );
        note(crate::backend::portable_simd_backend());
    }
    #[cfg(not(feature = "simd"))]
    {
        for (x, dst) in dst.iter_mut().enumerate().take(width) {
            let sum = row0[x] + 2 * row1[x] + row2[x];
            *dst = ((sum + 8) >> 4) as u8;
        }
        note(CvBackendKind::ScalarSpecialized);
    }
}

pub(crate) fn ensure_gaussian_3tap_row_u16(
    src: &LumaRows<'_>,
    width: usize,
    y: usize,
    horizontal_sums: &mut [u16],
    horizontal_tags: &mut [usize],
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
) -> EidosResult<()> {
    let slot = y % horizontal_tags.len();
    if horizontal_tags[slot] == y {
        return Ok(());
    }
    let row = src.row(y)?;
    let out = &mut horizontal_sums[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            gaussian_3tap_horizontal_native_row(row.data(), width, out);
        }
        LumaSourceKind::Yuyv => {
            #[cfg(all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ))]
            if super::neon::horizontal_3tap_yuyv_row(row.data(), width, out) {
                horizontal_tags[slot] = y;
                return Ok(());
            }
            #[cfg(all(
                not(all(
                    feature = "neon",
                    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
                )),
                feature = "x86",
                any(target_arch = "x86", target_arch = "x86_64")
            ))]
            if super::x86::horizontal_3tap_yuyv_row(row.data(), width, out) {
                horizontal_tags[slot] = y;
                return Ok(());
            }
            horizontal_3tap_strided_row::<2>(row.data(), width, out);
        }
        LumaSourceKind::Uyvy => {
            horizontal_3tap_strided_row::<2>(&row.data()[1..], width, out);
        }
        LumaSourceKind::PackedColor(channels) => {
            if let Some(luma) = ensure_gaussian_packed_luma_ring_row(
                row.data(),
                width,
                y,
                channels,
                luma_ring,
                luma_tags,
            ) {
                gaussian_3tap_horizontal_native_row(luma, width, out);
                horizontal_tags[slot] = y;
                return Ok(());
            }
            horizontal_3tap_packed_row(row.data(), width, channels, out);
        }
    }
    horizontal_tags[slot] = y;
    Ok(())
}

pub(crate) fn ensure_gaussian_packed_luma_ring_row<'a>(
    data: &[u8],
    width: usize,
    y: usize,
    channels: eidos_frame::PackedChannels,
    luma_ring: &'a mut [u8],
    luma_tags: &mut [usize],
) -> Option<&'a [u8]> {
    if width == 0 || luma_tags.is_empty() || luma_ring.len() < width.saturating_mul(luma_tags.len())
    {
        return None;
    }
    let slot = y % luma_tags.len();
    let start = slot * width;
    let end = start + width;
    if luma_tags[slot] != y {
        eidos_frame::packed_luma_row(channels, width, data, &mut luma_ring[start..end]);
        luma_tags[slot] = y;
    }
    Some(&luma_ring[start..end])
}

pub(crate) fn gaussian_3tap_ring_row_u16(
    horizontal_sums: &[u16],
    width: usize,
    y: usize,
    ring_rows: usize,
) -> &[u16] {
    let slot = y % ring_rows;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

pub(crate) fn horizontal_3tap_native_row(data: &[u8], width: usize, out: &mut [u16]) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[width.min(2) - 1]);
    let interior_end = width.saturating_sub(1);
    let mut x = 1usize;
    while x + 3 < interior_end {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
        out[x + 1] = u16::from(data[x]) + 2 * u16::from(data[x + 1]) + u16::from(data[x + 2]);
        out[x + 2] = u16::from(data[x + 1]) + 2 * u16::from(data[x + 2]) + u16::from(data[x + 3]);
        out[x + 3] = u16::from(data[x + 2]) + 2 * u16::from(data[x + 3]) + u16::from(data[x + 4]);
        x += 4;
    }
    while x < interior_end {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
        x += 1;
    }
    if width > 1 {
        out[width - 1] = u16::from(data[width - 2]) + 3 * u16::from(data[width - 1]);
    }
}

pub(crate) fn horizontal_3tap_strided_row<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    out: &mut [u16],
) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[(width.min(2) - 1) * STRIDE]);
    for x in 1..width.saturating_sub(1) {
        out[x] = u16::from(data[(x - 1) * STRIDE])
            + 2 * u16::from(data[x * STRIDE])
            + u16::from(data[(x + 1) * STRIDE]);
    }
    if width > 1 {
        out[width - 1] =
            u16::from(data[(width - 2) * STRIDE]) + 3 * u16::from(data[(width - 1) * STRIDE]);
    }
}

pub(crate) fn horizontal_3tap_packed_row(
    data: &[u8],
    width: usize,
    channels: eidos_frame::PackedChannels,
    out: &mut [u16],
) {
    if width == 0 {
        return;
    }
    match channels {
        eidos_frame::PackedChannels::Rgb => {
            horizontal_3tap_packed_const_row::<0, 1, 2, 3>(data, width, out)
        }
        eidos_frame::PackedChannels::Bgr => {
            horizontal_3tap_packed_const_row::<2, 1, 0, 3>(data, width, out)
        }
        eidos_frame::PackedChannels::Bgra => {
            horizontal_3tap_packed_const_row::<2, 1, 0, 4>(data, width, out)
        }
        eidos_frame::PackedChannels::Rgba => {
            horizontal_3tap_packed_const_row::<0, 1, 2, 4>(data, width, out)
        }
    }
}

pub(crate) fn horizontal_3tap_packed_const_row<
    const R: usize,
    const G: usize,
    const B: usize,
    const BPP: usize,
>(
    data: &[u8],
    width: usize,
    out: &mut [u16],
) {
    if width == 0 {
        return;
    }
    let mut prev = packed_luma_at::<R, G, B, BPP>(data, 0);
    let mut center = if width > 1 {
        packed_luma_at::<R, G, B, BPP>(data, 1)
    } else {
        prev
    };
    out[0] = 3 * u16::from(prev) + u16::from(center);
    for (x, out_cell) in out
        .iter_mut()
        .enumerate()
        .take(width.saturating_sub(1))
        .skip(1)
    {
        let next = packed_luma_at::<R, G, B, BPP>(data, x + 1);
        *out_cell = u16::from(prev) + 2 * u16::from(center) + u16::from(next);
        prev = center;
        center = next;
    }
    if width > 1 {
        out[width - 1] = u16::from(prev) + 3 * u16::from(center);
    }
}

#[inline(always)]
pub(crate) fn packed_luma_at<const R: usize, const G: usize, const B: usize, const BPP: usize>(
    data: &[u8],
    x: usize,
) -> u8 {
    let offset = x * BPP;
    eidos_frame::packed_luma_rgb(data[offset + R], data[offset + G], data[offset + B])
}

pub(crate) fn gaussian_horizontal_sum_row(
    border: BorderMode,
    src: &LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    kernel: &[u32],
    kernel_sum: u32,
    out: &mut [u32],
) -> EidosResult<()> {
    if y < 0 || y >= height as i32 {
        match border {
            BorderMode::Constant(value) => {
                out.fill(u32::from(value).saturating_mul(kernel_sum));
                return Ok(());
            }
            BorderMode::Transparent => {
                out.fill(0);
                return Ok(());
            }
            BorderMode::Skip => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "sample skipped by border policy",
                });
            }
            BorderMode::Clamp
            | BorderMode::Mirror
            | BorderMode::Repeat
            | BorderMode::Reflect101 => {}
        }
    }

    for (x, sum) in out.iter_mut().enumerate().take(width) {
        let mut horizontal = 0u32;
        for xx in x as i32 - radius..=x as i32 + radius {
            let wx = kernel[(xx - (x as i32 - radius)) as usize];
            let value = sample_luma(border, src, width, height, xx, y)?;
            horizontal = horizontal.saturating_add((value as u32).saturating_mul(wx));
        }
        *sum = horizontal;
    }
    Ok(())
}

pub(crate) fn gaussian_horizontal_row_for_y(
    border: BorderMode,
    horizontal_sums: &[u32],
    width: usize,
    height: usize,
    y: i32,
) -> EidosResult<&[u32]> {
    let mapped_y = if y >= 0 && y < height as i32 {
        y as usize
    } else {
        match border {
            BorderMode::Constant(_) | BorderMode::Transparent => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "constant Gaussian border row must be handled before lookup",
                });
            }
            BorderMode::Skip => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "sample skipped by border policy",
                });
            }
            BorderMode::Clamp
            | BorderMode::Mirror
            | BorderMode::Repeat
            | BorderMode::Reflect101 => {
                let Some((_, mapped_y)) = border_coord(border, 1, height, 0, y) else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "source frame has no sampleable rows",
                    });
                };
                mapped_y
            }
        }
    };
    let start = mapped_y
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row is outside buffer",
        })
}

#[cfg(feature = "rayon")]
impl crate::scratch_pool::Reusable for Gaussian3x3BandState {
    type Shape = usize;

    fn build(scratch_len: usize) -> Self {
        Self::new(scratch_len)
    }

    fn reset(&mut self, scratch_len: usize) -> bool {
        self.horizontal_tags = [usize::MAX; 3];
        crate::scratch_pool::fits(&self.horizontal_sums, scratch_len)
    }
}
