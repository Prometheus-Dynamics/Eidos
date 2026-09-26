pub(crate) use super::*;

mod packed;
mod vhgw;

pub(crate) use packed::*;
mod separable_bytes;
pub(crate) use separable_bytes::*;
use vhgw::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MorphologyExecutionReport {
    used_rayon: bool,
    worker_threads: usize,
}

impl MorphologyExecutionReport {
    pub(crate) const fn serial() -> Self {
        Self {
            used_rayon: false,
            worker_threads: 1,
        }
    }

    pub(crate) fn observe_rows(&mut self, report: eidos_frame::row_execution::RowExecutionReport) {
        self.used_rayon |= report.used_rayon();
        self.worker_threads = self.worker_threads.max(report.worker_threads());
    }

    pub(crate) fn observe(&mut self, report: Self) {
        self.used_rayon |= report.used_rayon;
        self.worker_threads = self.worker_threads.max(report.worker_threads);
    }

    pub(crate) fn observe_parallelism(
        &mut self,
        parallelism: eidos_core::CvParallelismKind,
        worker_threads: usize,
    ) {
        self.used_rayon |= matches!(parallelism, eidos_core::CvParallelismKind::Rayon);
        self.worker_threads = self.worker_threads.max(worker_threads);
    }

    pub(crate) const fn used_rayon(self) -> bool {
        self.used_rayon
    }

    pub(crate) const fn worker_threads(self) -> usize {
        if self.worker_threads == 0 {
            1
        } else {
            self.worker_threads
        }
    }
}

pub(crate) fn morphology_single(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
) -> EidosResult<MorphologyExecutionReport> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let dst_rows = dst.as_frame().visible_rows(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    if radius == 1 && width >= 3 && height >= 3 {
        return morphology_rect3x3_single(src_rows, dst, dilate);
    }
    let row_report = eidos_frame::row_execution::for_each_visible_row_mut(
        dst.as_frame_mut(),
        0,
        |y, dst_data| {
            for (x, dst) in dst_data.iter_mut().enumerate().take(width) {
                *dst = morphology_value(src_rows, width, height, x, y, radius, dilate)?;
            }
            Ok(())
        },
    )?;
    let mut report = MorphologyExecutionReport::default();
    report.observe_rows(row_report);
    Ok(report)
}

pub(crate) fn morphology_rect_van_herk_gil_werman_single(
    src: &MaskFrame,
    tmp: &mut MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    scratch: &mut Vec<u8>,
) -> EidosResult<MorphologyExecutionReport> {
    let mut report = morphology_rect_horizontal_vhgw(src, tmp, radius, dilate, scratch)?;
    report.observe(morphology_rect_vertical_vhgw(
        tmp, dst, radius, dilate, scratch,
    )?);
    Ok(report)
}

pub(crate) fn morphology_rect_separable_single(
    src: &MaskFrame,
    tmp: &mut MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
) -> EidosResult<MorphologyExecutionReport> {
    let mut report = morphology_rect_horizontal(src, tmp, radius, dilate)?;
    report.observe(morphology_rect_vertical(tmp, dst, radius, dilate)?);
    Ok(report)
}

fn morphology_rect_horizontal_vhgw(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    scratch: &mut Vec<u8>,
) -> EidosResult<MorphologyExecutionReport> {
    vhgw_rect_horizontal(src, dst, radius, dilate, scratch)
}

fn morphology_rect_vertical_vhgw(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    scratch: &mut Vec<u8>,
) -> EidosResult<MorphologyExecutionReport> {
    vhgw_rect_vertical(src, dst, radius, dilate, scratch)
}

fn morphology_rect_horizontal(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
) -> EidosResult<MorphologyExecutionReport> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let dst_rows = dst.as_frame().visible_rows(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let width = src_rows.row_bytes();
    let row_report =
        eidos_frame::row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, dst| {
            let src_row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            let src = src_row.data();
            if radius == 2 {
                morphology_horizontal_radius2_row(src, &mut dst[..width], dilate);
            } else {
                for (x, out) in dst.iter_mut().enumerate().take(width) {
                    *out = morphology_horizontal_value(src, width, x, radius, dilate);
                }
            }
            Ok(())
        })?;
    let mut report = MorphologyExecutionReport::default();
    report.observe_rows(row_report);
    Ok(report)
}

fn morphology_rect_vertical(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
) -> EidosResult<MorphologyExecutionReport> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let dst_rows = dst.as_frame().visible_rows(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    let row_report =
        eidos_frame::row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, dst| {
            if radius == 2 {
                morphology_vertical_radius2_row(src_rows, height, y, &mut dst[..width], dilate)?;
            } else {
                for (x, out) in dst.iter_mut().enumerate().take(width) {
                    *out = morphology_vertical_value(src_rows, height, x, y, radius, dilate)?;
                }
            }
            Ok(())
        })?;
    let mut report = MorphologyExecutionReport::default();
    report.observe_rows(row_report);
    Ok(report)
}

#[inline]
fn morphology_horizontal_radius2_row(src: &[u8], dst: &mut [u8], dilate: bool) {
    let width = src.len().min(dst.len());
    if width < 5 {
        for (x, out) in dst[..width].iter_mut().enumerate() {
            *out = morphology_horizontal_value(src, width, x, 2, dilate);
        }
        return;
    }

    if dilate {
        for x in 0..2 {
            *dst.get_mut(x).expect("radius-2 left border is in bounds") =
                canonical_nonzero(src[..=x + 2].iter().copied().fold(0, |a, b| a | b));
        }
    } else {
        dst[..2].fill(0);
    }

    let interior_end = width - 2;
    if dilate {
        for (offset, out) in dst[2..interior_end].iter_mut().enumerate() {
            let x = offset + 2;
            let value = src[x - 2] | src[x - 1] | src[x] | src[x + 1] | src[x + 2];
            *out = canonical_nonzero(value);
        }
    } else {
        let mut x = 2usize;
        while x + 8 <= interior_end {
            let value = canonical_nonzero_word(read_morphology_u64(src, x - 2))
                & canonical_nonzero_word(read_morphology_u64(src, x - 1))
                & canonical_nonzero_word(read_morphology_u64(src, x))
                & canonical_nonzero_word(read_morphology_u64(src, x + 1))
                & canonical_nonzero_word(read_morphology_u64(src, x + 2));
            dst[x..x + 8].copy_from_slice(&value.to_ne_bytes());
            x += 8;
        }
        for (offset, out) in dst[x..interior_end].iter_mut().enumerate() {
            let x = x + offset;
            let active = src[x - 2] != 0
                && src[x - 1] != 0
                && src[x] != 0
                && src[x + 1] != 0
                && src[x + 2] != 0;
            *out = 0u8.wrapping_sub(active as u8);
        }
    }

    if dilate {
        for x in interior_end..width {
            dst[x] = canonical_nonzero(src[x - 2..width].iter().copied().fold(0, |a, b| a | b));
        }
    } else {
        dst[interior_end..width].fill(0);
    }
}

fn morphology_vertical_radius2_row(
    rows: eidos_core::VisibleRows<'_>,
    height: usize,
    y: usize,
    dst: &mut [u8],
    dilate: bool,
) -> EidosResult<()> {
    if !dilate && (y < 2 || y + 2 >= height) {
        dst.fill(0);
        return Ok(());
    }

    let mut source_rows = [&[][..]; 5];
    let mut count = 0usize;
    let first = y.saturating_sub(2);
    let last = y.saturating_add(2).min(height.saturating_sub(1));
    for yy in first..=last {
        source_rows[count] = rows
            .row(yy)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?
            .data();
        count += 1;
    }
    combine_vertical_radius2_rows(&source_rows[..count], dst, dilate);
    Ok(())
}

#[inline]
fn combine_vertical_radius2_rows(rows: &[&[u8]], dst: &mut [u8], dilate: bool) {
    let width = rows
        .iter()
        .fold(dst.len(), |width, row| width.min(row.len()));
    let mut x = 0usize;
    while x + 8 <= width {
        let mut value = if dilate { 0 } else { u64::MAX };
        for row in rows {
            let row = read_morphology_u64(row, x);
            value = if dilate { value | row } else { value & row };
        }
        dst[x..x + 8].copy_from_slice(&value.to_ne_bytes());
        x += 8;
    }
    for (offset, out) in dst[x..width].iter_mut().enumerate() {
        let x = x + offset;
        let mut value = if dilate { 0 } else { u8::MAX };
        for row in rows {
            value = if dilate {
                value | row[x]
            } else {
                value & row[x]
            };
        }
        *out = value;
    }
}

#[inline(always)]
fn read_morphology_u64(values: &[u8], start: usize) -> u64 {
    u64::from_ne_bytes(
        values[start..start + 8]
            .try_into()
            .expect("radius-2 morphology word load is in bounds"),
    )
}

#[inline(always)]
fn canonical_nonzero(value: u8) -> u8 {
    0u8.wrapping_sub((value != 0) as u8)
}

#[inline(always)]
fn canonical_nonzero_word(value: u64) -> u64 {
    const LOW_BITS: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    const HIGH_BITS: u64 = 0x8080_8080_8080_8080;
    let high_bits = (((value & LOW_BITS).wrapping_add(LOW_BITS)) | value | LOW_BITS) & HIGH_BITS;
    (high_bits >> 7).wrapping_mul(u64::from(u8::MAX))
}

#[inline]
fn morphology_horizontal_value(
    row: &[u8],
    width: usize,
    x: usize,
    radius: usize,
    dilate: bool,
) -> u8 {
    if dilate {
        let x_min = x.saturating_sub(radius);
        let x_max = x.saturating_add(radius).min(width.saturating_sub(1));
        for value in &row[x_min..=x_max] {
            if *value != 0 {
                return 255;
            }
        }
        0
    } else {
        if x < radius || x.saturating_add(radius) >= width {
            return 0;
        }
        for value in &row[x - radius..=x + radius] {
            if *value == 0 {
                return 0;
            }
        }
        255
    }
}

fn morphology_vertical_value(
    rows: eidos_core::VisibleRows<'_>,
    height: usize,
    x: usize,
    y: usize,
    radius: usize,
    dilate: bool,
) -> EidosResult<u8> {
    if dilate {
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        for yy in y_min..=y_max {
            let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            if row.data()[x] != 0 {
                return Ok(255);
            }
        }
        Ok(0)
    } else {
        if y < radius || y.saturating_add(radius) >= height {
            return Ok(0);
        }
        for yy in y - radius..=y + radius {
            let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            if row.data()[x] == 0 {
                return Ok(0);
            }
        }
        Ok(255)
    }
}

pub(crate) fn morphology_rect3x3_single(
    src_rows: eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    dilate: bool,
) -> EidosResult<MorphologyExecutionReport> {
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    let row_report =
        eidos_frame::row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, dst| {
            if !dilate && (y == 0 || y + 1 == height) {
                dst[..width].fill(0);
                return Ok(());
            }
            if dilate && (y == 0 || y + 1 == height) {
                for (x, dst) in dst.iter_mut().enumerate().take(width) {
                    *dst = morphology_value(src_rows, width, height, x, y, 1, true)?;
                }
                return Ok(());
            }

            let prev = src_rows
                .row(y - 1)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "morphology row is outside frame data",
                })?;
            let curr = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            let next = src_rows
                .row(y + 1)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "morphology row is outside frame data",
                })?;
            let prev = prev.data();
            let curr = curr.data();
            let next = next.data();

            if dilate {
                for &x in &[0, width - 1] {
                    dst[x] = morphology_value(src_rows, width, height, x, y, 1, true)?;
                }
                eidos_frame::binary_morphology_3x3_inner_row(
                    eidos_frame::BinaryMorphology3x3Mode::Dilate,
                    prev,
                    curr,
                    next,
                    dst,
                );
            } else {
                dst[0] = 0;
                dst[width - 1] = 0;
                eidos_frame::binary_morphology_3x3_inner_row(
                    eidos_frame::BinaryMorphology3x3Mode::Erode,
                    prev,
                    curr,
                    next,
                    dst,
                );
            }
            Ok(())
        })?;
    let mut report = MorphologyExecutionReport::default();
    report.observe_rows(row_report);
    Ok(report)
}

pub(crate) fn morphology_open_rect3x3_streaming(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    row_ring: &mut Vec<u8>,
) -> EidosResult<MorphologyExecutionReport> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let dst_rows = dst.as_frame().visible_rows(0)?;
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    if height != dst_rows.len() || width != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let mut dst_planes = dst.as_frame_mut().planes_mut();
    let dst_plane = dst_planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "morphology destination has no writable plane",
        })?;
    let stride = dst_plane.stride();
    let dst_data = dst_plane.data();
    if width < 3 || height < 3 {
        for y in 0..height {
            let start = y * stride;
            dst_data[start..start + width].fill(0);
        }
        return Ok(MorphologyExecutionReport::serial());
    }

    let needed = width * 4;
    if row_ring.len() < needed {
        row_ring.resize(needed, 0);
    }
    row_ring[3 * width..4 * width].fill(0);

    for y in 0..height {
        let ring_slot = y % 3;
        let eroded = &mut row_ring[ring_slot * width..(ring_slot + 1) * width];
        erode_rect3x3_row(src_rows, width, height, y, eroded)?;
        if y >= 1 {
            write_dilated_ring_row(row_ring, width, height, y - 1, dst_data, stride);
        }
    }
    write_dilated_ring_row(row_ring, width, height, height - 1, dst_data, stride);
    Ok(MorphologyExecutionReport::serial())
}

fn erode_rect3x3_row(
    src_rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    if y == 0 || y + 1 == height {
        dst[..width].fill(0);
        return Ok(());
    }
    dst[0] = 0;
    dst[width - 1] = 0;
    let prev = src_rows
        .row(y - 1)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "morphology row is outside frame data",
        })?
        .data();
    let curr = src_rows
        .row(y)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "morphology row is outside frame data",
        })?
        .data();
    let next = src_rows
        .row(y + 1)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "morphology row is outside frame data",
        })?
        .data();
    eidos_frame::binary_morphology_3x3_inner_row(
        eidos_frame::BinaryMorphology3x3Mode::Erode,
        prev,
        curr,
        next,
        dst,
    );
    Ok(())
}

fn write_dilated_ring_row(
    row_ring: &[u8],
    width: usize,
    height: usize,
    y: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
) {
    let dst = &mut dst_data[y * dst_stride..y * dst_stride + width];
    let zero = ring_row(row_ring, width, 3);
    let prev = if y > 0 {
        ring_row(row_ring, width, (y - 1) % 3)
    } else {
        zero
    };
    let curr = ring_row(row_ring, width, y % 3);
    let next = if y + 1 < height {
        ring_row(row_ring, width, (y + 1) % 3)
    } else {
        zero
    };
    dst[0] = ((prev[0] | prev[1] | curr[0] | curr[1] | next[0] | next[1]) != 0) as u8;
    dst[0] = dst[0].wrapping_neg();
    let last = width - 1;
    dst[last] =
        ((prev[last - 1] | prev[last] | curr[last - 1] | curr[last] | next[last - 1] | next[last])
            != 0) as u8;
    dst[last] = dst[last].wrapping_neg();
    eidos_frame::binary_morphology_3x3_inner_row(
        eidos_frame::BinaryMorphology3x3Mode::Dilate,
        prev,
        curr,
        next,
        dst,
    );
}

#[inline(always)]
fn ring_row(row_ring: &[u8], width: usize, slot: usize) -> &[u8] {
    &row_ring[slot * width..(slot + 1) * width]
}

pub(crate) fn morphology_gradient_rect3x3(
    src: &MaskFrame,
    dst: &mut MaskFrame,
) -> EidosResult<MorphologyExecutionReport> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let dst_rows = dst.as_frame().visible_rows(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    if width < 3 || height < 3 {
        return morphology_gradient_generic(src_rows, dst);
    }

    let row_report =
        eidos_frame::row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, dst| {
            if y == 0 || y + 1 == height {
                for (x, dst) in dst.iter_mut().enumerate().take(width) {
                    *dst = morphology_value(src_rows, width, height, x, y, 1, true)?;
                }
                return Ok(());
            }

            let prev = src_rows
                .row(y - 1)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "morphology row is outside frame data",
                })?;
            let curr = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            let next = src_rows
                .row(y + 1)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "morphology row is outside frame data",
                })?;
            let prev = prev.data();
            let curr = curr.data();
            let next = next.data();

            for &x in &[0, width - 1] {
                dst[x] = morphology_value(src_rows, width, height, x, y, 1, true)?;
            }
            eidos_frame::binary_morphology_3x3_inner_row(
                eidos_frame::BinaryMorphology3x3Mode::Gradient,
                prev,
                curr,
                next,
                dst,
            );
            Ok(())
        })?;
    let mut report = MorphologyExecutionReport::default();
    report.observe_rows(row_report);
    Ok(report)
}

pub(crate) fn morphology_gradient_generic(
    src_rows: eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
) -> EidosResult<MorphologyExecutionReport> {
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    let row_report = eidos_frame::row_execution::for_each_visible_row_mut(
        dst.as_frame_mut(),
        0,
        |y, dst_row| {
            for (x, dst) in dst_row.iter_mut().enumerate().take(width) {
                let dilated = morphology_value(src_rows, width, height, x, y, 1, true)? != 0;
                let eroded = morphology_value(src_rows, width, height, x, y, 1, false)? != 0;
                *dst = if dilated && !eroded { 255 } else { 0 };
            }
            Ok(())
        },
    )?;
    let mut report = MorphologyExecutionReport::default();
    report.observe_rows(row_report);
    Ok(report)
}

pub(crate) fn grayscale_morphology_rect3x3(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    op: GrayscaleMorphology3x3Op,
    horizontal_min: &mut Vec<u8>,
    horizontal_max: &mut Vec<u8>,
) -> EidosResult<MorphologyExecutionReport> {
    let src_rows = src.visible_rows(0)?;
    let dst_rows = dst.visible_rows(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "grayscale morphology source and destination shapes differ",
        });
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();

    // Keep the independent-row implementation for tiny images and for the
    // Rayon route. The latter already owns disjoint output bands and avoids a
    // full-frame intermediate. Serial work uses a retained three-row
    // horizontal ring, cutting each 3x3 extrema reduction into exact 3-tap
    // horizontal and vertical passes without allocating after warmup.
    if width < 3
        || height < 3
        || eidos_frame::row_execution::auto_prefers_rayon(height, width.saturating_mul(height))
    {
        return grayscale_morphology_rect3x3_independent(src_rows, dst, op, width, height);
    }

    match op {
        GrayscaleMorphology3x3Op::Erode => {
            grayscale_morphology_rect3x3_separable_serial::<true, false>(
                src_rows,
                dst,
                horizontal_min,
                horizontal_max,
                width,
                height,
            )
        }
        GrayscaleMorphology3x3Op::Dilate => {
            grayscale_morphology_rect3x3_separable_serial::<false, true>(
                src_rows,
                dst,
                horizontal_min,
                horizontal_max,
                width,
                height,
            )
        }
        GrayscaleMorphology3x3Op::Gradient => {
            grayscale_morphology_rect3x3_separable_serial::<true, true>(
                src_rows,
                dst,
                horizontal_min,
                horizontal_max,
                width,
                height,
            )
        }
    }
}

fn grayscale_morphology_rect3x3_independent(
    src_rows: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    op: GrayscaleMorphology3x3Op,
    width: usize,
    height: usize,
) -> EidosResult<MorphologyExecutionReport> {
    let mode = match op {
        GrayscaleMorphology3x3Op::Erode => eidos_frame::GrayscaleMorphology3x3Mode::Min,
        GrayscaleMorphology3x3Op::Dilate => eidos_frame::GrayscaleMorphology3x3Mode::Max,
        GrayscaleMorphology3x3Op::Gradient => eidos_frame::GrayscaleMorphology3x3Mode::Gradient,
    };
    let row_report = eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |y, dst_row| {
        if width < 3 || height < 3 || y == 0 || y + 1 == height {
            for (x, out) in dst_row.iter_mut().enumerate().take(width) {
                *out = grayscale_morphology_value(src_rows, width, height, x, y, op)?;
            }
            return Ok(());
        }

        let prev = src_rows
            .row(y - 1)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "grayscale morphology row is outside frame data",
            })?;
        let curr = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "grayscale morphology row is outside frame data",
        })?;
        let next = src_rows
            .row(y + 1)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "grayscale morphology row is outside frame data",
            })?;
        dst_row[0] = grayscale_morphology_value(src_rows, width, height, 0, y, op)?;
        dst_row[width - 1] = grayscale_morphology_value(src_rows, width, height, width - 1, y, op)?;
        eidos_frame::grayscale_morphology_3x3_inner_row(
            mode,
            prev.data(),
            curr.data(),
            next.data(),
            dst_row,
        );
        Ok(())
    })?;
    let mut report = MorphologyExecutionReport::default();
    report.observe_rows(row_report);
    Ok(report)
}

fn grayscale_morphology_rect3x3_separable_serial<const NEED_MIN: bool, const NEED_MAX: bool>(
    src_rows: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    horizontal_min: &mut Vec<u8>,
    horizontal_max: &mut Vec<u8>,
    width: usize,
    height: usize,
) -> EidosResult<MorphologyExecutionReport> {
    debug_assert!(NEED_MIN || NEED_MAX);
    debug_assert!(width >= 3);
    debug_assert!(height >= 3);
    let scratch_len = width
        .checked_mul(3)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "grayscale morphology row-ring scratch size overflowed",
        })?;
    if NEED_MIN {
        horizontal_min.resize(scratch_len, 0);
    }
    if NEED_MAX {
        horizontal_max.resize(scratch_len, 0);
    }

    let mut horizontal_tags = [usize::MAX; 3];
    let mut result = Ok(());
    let mut dst_rows = dst.visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dst_data = dst_row.data();

        // With constant-zero padding, every erosion border sample is zero.
        // A gradient border is therefore just the corresponding dilation.
        if (y == 0 || y + 1 == height) && !NEED_MAX {
            dst_data.fill(0);
            return;
        }

        let first_source_y = y.saturating_sub(1);
        let last_source_y = y.saturating_add(1).min(height - 1);
        for source_y in first_source_y..=last_source_y {
            if let Err(err) = ensure_grayscale_horizontal_extrema_row::<NEED_MIN, NEED_MAX>(
                src_rows,
                source_y,
                width,
                horizontal_min,
                horizontal_max,
                &mut horizontal_tags,
            ) {
                result = Err(err);
                return;
            }
        }

        if y == 0 || y + 1 == height {
            let upper_y = if y == 0 { 0 } else { height - 2 };
            let lower_y = upper_y + 1;
            let upper = grayscale_ring_row(horizontal_max, width, upper_y);
            let lower = grayscale_ring_row(horizontal_max, width, lower_y);
            grayscale_vertical_border_row(upper, lower, dst_data);
            return;
        }

        let min_prev = if NEED_MIN {
            grayscale_ring_row(horizontal_min, width, y - 1)
        } else {
            &[]
        };
        let min_curr = if NEED_MIN {
            grayscale_ring_row(horizontal_min, width, y)
        } else {
            &[]
        };
        let min_next = if NEED_MIN {
            grayscale_ring_row(horizontal_min, width, y + 1)
        } else {
            &[]
        };
        let max_prev = if NEED_MAX {
            grayscale_ring_row(horizontal_max, width, y - 1)
        } else {
            &[]
        };
        let max_curr = if NEED_MAX {
            grayscale_ring_row(horizontal_max, width, y)
        } else {
            &[]
        };
        let max_next = if NEED_MAX {
            grayscale_ring_row(horizontal_max, width, y + 1)
        } else {
            &[]
        };
        grayscale_vertical_inner_row::<NEED_MIN, NEED_MAX>(
            min_prev, min_curr, min_next, max_prev, max_curr, max_next, dst_data,
        );
    });
    result?;
    Ok(MorphologyExecutionReport::serial())
}

#[allow(clippy::too_many_arguments)]
fn ensure_grayscale_horizontal_extrema_row<const NEED_MIN: bool, const NEED_MAX: bool>(
    src_rows: eidos_core::VisibleRows<'_>,
    source_y: usize,
    width: usize,
    horizontal_min: &mut [u8],
    horizontal_max: &mut [u8],
    horizontal_tags: &mut [usize; 3],
) -> EidosResult<()> {
    let slot = source_y % 3;
    if horizontal_tags[slot] == source_y {
        return Ok(());
    }
    let src = src_rows
        .row(source_y)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "grayscale morphology row is outside frame data",
        })?;
    let src = src.data();
    debug_assert_eq!(src.len(), width);

    if NEED_MIN {
        let horizontal = grayscale_ring_row_mut(horizontal_min, width, source_y);
        horizontal[0] = 0;
        horizontal[width - 1] = 0;
        let mut x = 1;
        while x + 1 < width {
            horizontal[x] = src[x - 1].min(src[x]).min(src[x + 1]);
            x += 1;
        }
    }
    if NEED_MAX {
        let horizontal = grayscale_ring_row_mut(horizontal_max, width, source_y);
        horizontal[0] = src[0].max(src[1]);
        horizontal[width - 1] = src[width - 2].max(src[width - 1]);
        let mut x = 1;
        while x + 1 < width {
            horizontal[x] = src[x - 1].max(src[x]).max(src[x + 1]);
            x += 1;
        }
    }
    horizontal_tags[slot] = source_y;
    Ok(())
}

#[inline]
fn grayscale_vertical_border_row(upper: &[u8], lower: &[u8], dst: &mut [u8]) {
    debug_assert_eq!(upper.len(), dst.len());
    debug_assert_eq!(lower.len(), dst.len());
    let mut x = 0;
    while x < dst.len() {
        dst[x] = upper[x].max(lower[x]);
        x += 1;
    }
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn grayscale_vertical_inner_row<const NEED_MIN: bool, const NEED_MAX: bool>(
    min_prev: &[u8],
    min_curr: &[u8],
    min_next: &[u8],
    max_prev: &[u8],
    max_curr: &[u8],
    max_next: &[u8],
    dst: &mut [u8],
) {
    debug_assert!(NEED_MIN || NEED_MAX);
    let width = dst.len();
    if NEED_MAX {
        dst[0] = max_prev[0].max(max_curr[0]).max(max_next[0]);
        dst[width - 1] = max_prev[width - 1]
            .max(max_curr[width - 1])
            .max(max_next[width - 1]);
    } else {
        dst[0] = 0;
        dst[width - 1] = 0;
    }

    let mut x = 1;
    while x + 1 < width {
        let min_value = if NEED_MIN {
            min_prev[x].min(min_curr[x]).min(min_next[x])
        } else {
            0
        };
        let max_value = if NEED_MAX {
            max_prev[x].max(max_curr[x]).max(max_next[x])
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

#[inline(always)]
fn grayscale_ring_row(scratch: &[u8], width: usize, source_y: usize) -> &[u8] {
    let start = (source_y % 3) * width;
    &scratch[start..start + width]
}

#[inline(always)]
fn grayscale_ring_row_mut(scratch: &mut [u8], width: usize, source_y: usize) -> &mut [u8] {
    let start = (source_y % 3) * width;
    &mut scratch[start..start + width]
}

fn grayscale_morphology_value(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    op: GrayscaleMorphology3x3Op,
) -> EidosResult<u8> {
    let border = x == 0 || y == 0 || x + 1 >= width || y + 1 >= height;
    let x_min = x.saturating_sub(1);
    let x_max = x.saturating_add(1).min(width.saturating_sub(1));
    let y_min = y.saturating_sub(1);
    let y_max = y.saturating_add(1).min(height.saturating_sub(1));
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for yy in y_min..=y_max {
        let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "grayscale morphology row is outside frame data",
        })?;
        for &value in &row.data()[x_min..=x_max] {
            min_value = min_value.min(value);
            max_value = max_value.max(value);
        }
    }
    if border {
        min_value = 0;
    }
    Ok(match op {
        GrayscaleMorphology3x3Op::Erode => min_value,
        GrayscaleMorphology3x3Op::Dilate => max_value,
        GrayscaleMorphology3x3Op::Gradient => max_value.saturating_sub(min_value),
    })
}

pub(crate) fn morphology_kernel_single(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    offsets: &[(isize, isize)],
    dilate: bool,
) -> EidosResult<MorphologyExecutionReport> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let dst_rows = dst.as_frame().visible_rows(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    let row_report = eidos_frame::row_execution::for_each_visible_row_mut(
        dst.as_frame_mut(),
        0,
        |y, dst_row| {
            for (x, dst) in dst_row.iter_mut().enumerate().take(width) {
                *dst = morphology_kernel_value(src_rows, width, height, x, y, offsets, dilate)?;
            }
            Ok(())
        },
    )?;
    let mut report = MorphologyExecutionReport::default();
    report.observe_rows(row_report);
    Ok(report)
}

pub(crate) fn morphology_kernel_value(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    offsets: &[(isize, isize)],
    dilate: bool,
) -> EidosResult<u8> {
    if dilate {
        for &(dx, dy) in offsets {
            let Some((xx, yy)) = offset_point(x, y, dx, dy, width, height) else {
                continue;
            };
            let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            if row.data()[xx] != 0 {
                return Ok(255);
            }
        }
        Ok(0)
    } else {
        for &(dx, dy) in offsets {
            let Some((xx, yy)) = offset_point(x, y, dx, dy, width, height) else {
                return Ok(0);
            };
            let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            if row.data()[xx] == 0 {
                return Ok(0);
            }
        }
        Ok(255)
    }
}

pub(crate) fn offset_point(
    x: usize,
    y: usize,
    dx: isize,
    dy: isize,
    width: usize,
    height: usize,
) -> Option<(usize, usize)> {
    let xx = x.checked_add_signed(dx)?;
    let yy = y.checked_add_signed(dy)?;
    (xx < width && yy < height).then_some((xx, yy))
}

pub(crate) fn kernel_offsets_into(
    kernel: &MorphologyKernel,
    offsets: &mut Vec<(isize, isize)>,
) -> EidosResult<()> {
    offsets.clear();
    match kernel {
        MorphologyKernel::Rect { radius } => {
            let radius = *radius as isize;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    offsets.push((dx, dy));
                }
            }
        }
        MorphologyKernel::Cross { radius } => {
            let radius = *radius as isize;
            for delta in -radius..=radius {
                offsets.push((delta, 0));
                if delta != 0 {
                    offsets.push((0, delta));
                }
            }
        }
        MorphologyKernel::Ellipse { radius } => {
            let radius_i = *radius as isize;
            let radius_f = (*radius).max(1) as f32;
            for dy in -radius_i..=radius_i {
                for dx in -radius_i..=radius_i {
                    let nx = dx as f32 / radius_f;
                    let ny = dy as f32 / radius_f;
                    if nx * nx + ny * ny <= 1.0 {
                        offsets.push((dx, dy));
                    }
                }
            }
        }
        MorphologyKernel::Binary {
            width,
            height,
            anchor_x,
            anchor_y,
            values,
        } => {
            if *width == 0
                || *height == 0
                || *anchor_x >= *width
                || *anchor_y >= *height
                || values.len() != width.saturating_mul(*height)
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "invalid binary morphology kernel",
                });
            }
            for ky in 0..*height {
                for kx in 0..*width {
                    if values[ky * *width + kx] != 0 {
                        offsets.push((
                            kx as isize - *anchor_x as isize,
                            ky as isize - *anchor_y as isize,
                        ));
                    }
                }
            }
        }
    }
    if offsets.is_empty() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "morphology kernel must contain at least one active sample",
        });
    }
    Ok(())
}

pub(crate) fn morphology_value(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    radius: usize,
    dilate: bool,
) -> EidosResult<u8> {
    let y_min = y.saturating_sub(radius);
    let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(radius);
    let x_max = x.saturating_add(radius).min(width.saturating_sub(1));
    if dilate {
        for yy in y_min..=y_max {
            let Some(row) = rows.row(yy) else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "morphology row is outside frame data",
                });
            };
            if row.data()[x_min..=x_max].iter().any(|value| *value != 0) {
                return Ok(255);
            }
        }
        Ok(0)
    } else {
        if x < radius
            || y < radius
            || x.saturating_add(radius) >= width
            || y.saturating_add(radius) >= height
        {
            return Ok(0);
        }
        for yy in y_min..=y_max {
            let Some(row) = rows.row(yy) else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "morphology row is outside frame data",
                });
            };
            if row.data()[x_min..=x_max].contains(&0) {
                return Ok(0);
            }
        }
        Ok(255)
    }
}
