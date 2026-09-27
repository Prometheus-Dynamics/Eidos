pub(crate) use super::*;
pub(crate) fn non_max_suppression_rows(
    magnitude: &crate::EdgeFrame,
    orientation: &crate::LumaFrame,
    dst: &mut crate::EdgeFrame,
    config: NonMaxSuppressionConfig,
) -> EidosResult<CvBackendKind> {
    let mag_rows = magnitude.as_frame().visible_rows(0)?;
    let ori_rows = orientation.as_frame().visible_rows(0)?;
    let width = mag_rows.row_bytes();
    let height = mag_rows.len();
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if width >= 3 && height >= 3 {
        return non_max_suppression_rows_interior(
            mag_rows,
            ori_rows,
            &mut dst_rows,
            width,
            height,
            config.threshold,
        );
    }
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let Some(mag_row) = mag_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS magnitude row is outside edge data",
            });
            return;
        };
        let Some(ori_row) = ori_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS orientation row is outside luma data",
            });
            return;
        };
        for x in 0..width {
            let value = mag_row.data()[x];
            if value < config.threshold {
                row.data()[x] = 0;
                continue;
            }
            let ((x0, y0), (x1, y1)) = nms_neighbors(ori_row.data()[x], x, y, width, height);
            let n0 = mag_rows
                .row(y0)
                .map(|neighbor| neighbor.data()[x0])
                .unwrap_or(0);
            let n1 = mag_rows
                .row(y1)
                .map(|neighbor| neighbor.data()[x1])
                .unwrap_or(0);
            row.data()[x] = if value >= n0 && value >= n1 { value } else { 0 };
        }
    });
    result.map(|()| CvBackendKind::ScalarSpecialized)
}

pub(crate) fn non_max_suppression_rows_interior(
    mag_rows: eidos_core::VisibleRows<'_>,
    ori_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    threshold: u8,
) -> EidosResult<CvBackendKind> {
    let mut result = Ok(());
    let mut backend = CvBackendKind::ScalarSpecialized;
    dst_rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let Some(mag_row) = mag_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS magnitude row is outside edge data",
            });
            return;
        };
        let Some(ori_row) = ori_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS orientation row is outside luma data",
            });
            return;
        };
        let dst = row.data();
        if y == 0 || y + 1 == height {
            for (x, dst_pixel) in dst.iter_mut().enumerate().take(width) {
                *dst_pixel = non_max_suppression_pixel(
                    mag_rows,
                    ori_row.data(),
                    width,
                    height,
                    threshold,
                    x,
                    y,
                )
                .unwrap_or_else(|err| {
                    result = Err(err);
                    0
                });
                if result.is_err() {
                    return;
                }
            }
            return;
        }

        let Some(prev_row) = mag_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS previous magnitude row is outside edge data",
            });
            return;
        };
        let Some(next_row) = mag_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS next magnitude row is outside edge data",
            });
            return;
        };
        let prev = prev_row.data();
        let curr = mag_row.data();
        let next = next_row.data();
        let ori = ori_row.data();

        dst[0] = non_max_suppression_pixel(mag_rows, ori, width, height, threshold, 0, y)
            .unwrap_or_else(|err| {
                result = Err(err);
                0
            });
        if result.is_err() {
            return;
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let (mut x, vector) = (
            super::super::neon::non_max_suppression_interior_row(
                prev, curr, next, ori, dst, threshold,
            ),
            CvBackendKind::Neon,
        );
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let (mut x, vector) = (
            super::super::x86::non_max_suppression_interior_row(
                prev, curr, next, ori, dst, threshold,
            ),
            CvBackendKind::X86Ssse3,
        );
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
        let (mut x, vector) = (1usize, CvBackendKind::ScalarSpecialized);
        // The vector kernels return the first column they left for the
        // scalar loop; anything past column 1 means they ran.
        if x > 1 {
            backend = vector;
        }
        macro_rules! suppress_one {
            ($x:expr) => {{
                let idx = $x;
                let value = curr[idx];
                if value < threshold {
                    dst[idx] = 0;
                } else {
                    let sector = nms_sector(ori[idx]);
                    let (n0, n1) = match sector {
                        0 => (curr[idx - 1], curr[idx + 1]),
                        1 => (prev[idx + 1], next[idx - 1]),
                        2 => (prev[idx], next[idx]),
                        _ => (prev[idx - 1], next[idx + 1]),
                    };
                    dst[idx] = if value >= n0 && value >= n1 { value } else { 0 };
                }
            }};
        }
        while x + 7 < width - 1 {
            suppress_one!(x);
            suppress_one!(x + 1);
            suppress_one!(x + 2);
            suppress_one!(x + 3);
            suppress_one!(x + 4);
            suppress_one!(x + 5);
            suppress_one!(x + 6);
            suppress_one!(x + 7);
            x += 8;
        }
        while x < width - 1 {
            suppress_one!(x);
            x += 1;
        }
        let x = width - 1;
        dst[x] = non_max_suppression_pixel(mag_rows, ori, width, height, threshold, x, y)
            .unwrap_or_else(|err| {
                result = Err(err);
                0
            });
    });
    result.map(|()| backend)
}

pub(crate) fn non_max_suppression_pixel(
    mag_rows: eidos_core::VisibleRows<'_>,
    orientation_row: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    x: usize,
    y: usize,
) -> EidosResult<u8> {
    let value = mag_rows
        .row(y)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "NMS magnitude row is outside edge data",
        })?
        .data()[x];
    if value < threshold {
        return Ok(0);
    }
    let ((x0, y0), (x1, y1)) = nms_neighbors(orientation_row[x], x, y, width, height);
    let n0 = mag_rows
        .row(y0)
        .map(|neighbor| neighbor.data()[x0])
        .unwrap_or(0);
    let n1 = mag_rows
        .row(y1)
        .map(|neighbor| neighbor.data()[x1])
        .unwrap_or(0);
    Ok(if value >= n0 && value >= n1 { value } else { 0 })
}

pub(crate) fn nms_neighbors(
    orientation: u8,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> ((usize, usize), (usize, usize)) {
    let sector = nms_sector(orientation);
    let left = x.saturating_sub(1);
    let right = x.saturating_add(1).min(width.saturating_sub(1));
    let up = y.saturating_sub(1);
    let down = y.saturating_add(1).min(height.saturating_sub(1));
    match sector {
        0 => ((left, y), (right, y)),
        1 => ((right, up), (left, down)),
        2 => ((x, up), (x, down)),
        _ => ((left, up), (right, down)),
    }
}

#[inline]
fn nms_sector(orientation: u8) -> u8 {
    const SECTORS: [u8; 256] = build_nms_sector_table();
    SECTORS[orientation as usize]
}

const fn build_nms_sector_table() -> [u8; 256] {
    let mut sectors = [0u8; 256];
    let mut value = 0usize;
    while value < 256 {
        sectors[value] = (((value as u16 + 16) / 32) & 3) as u8;
        value += 1;
    }
    sectors
}
