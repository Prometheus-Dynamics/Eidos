use super::*;
impl BayerDemosaicPlan {
    pub(crate) fn new(pattern: BayerPattern) -> Self {
        let mut color_indices = [[0; 2]; 2];
        for (y, row) in color_indices.iter_mut().enumerate() {
            for (x, index) in row.iter_mut().enumerate() {
                *index = match pattern.sample_color(x, y) {
                    eidos_frame::BayerSampleColor::Red => 0,
                    eidos_frame::BayerSampleColor::Green => 1,
                    eidos_frame::BayerSampleColor::Blue => 2,
                };
            }
        }
        Self { color_indices }
    }

    #[inline]
    pub(crate) fn color_index(self, x: usize, y: usize) -> usize {
        self.color_indices[y & 1][x & 1]
    }
}

#[derive(Clone, Copy)]
pub(crate) struct BayerRow<'a> {
    pub(crate) y: usize,
    pub(crate) data: &'a [u8],
}

#[derive(Clone, Copy)]
pub(crate) struct BayerRows<'a> {
    pub(crate) rows: [BayerRow<'a>; 3],
    pub(crate) len: usize,
    pub(crate) center: &'a [u8],
}

pub(crate) fn demosaic_row_triplet<'a>(
    rows: &'a eidos_core::VisibleRows<'_>,
    y: usize,
    height: usize,
) -> EidosResult<BayerRows<'a>> {
    let start_y = y.saturating_sub(1);
    let end_y = y.saturating_add(1).min(height.saturating_sub(1));
    let center = rows
        .row(y)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Bayer demosaic source row is outside frame data",
        })?
        .data();
    let mut out = [BayerRow { y, data: center }; 3];
    let mut len = 0usize;
    for yy in start_y..=end_y {
        out[len] = BayerRow {
            y: yy,
            data: rows
                .row(yy)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "Bayer demosaic source row is outside frame data",
                })?
                .data(),
        };
        len += 1;
    }
    Ok(BayerRows {
        rows: out,
        len,
        center,
    })
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn demosaic_interior_row_triplet<'a>(
    rows: &'a eidos_core::VisibleRows<'_>,
    y: usize,
) -> EidosResult<BayerRows<'a>> {
    let top = rows
        .row(y - 1)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "Bayer demosaic source row is outside frame data",
        })?
        .data();
    let center = rows
        .row(y)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "Bayer demosaic source row is outside frame data",
        })?
        .data();
    let bottom = rows
        .row(y + 1)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "Bayer demosaic source row is outside frame data",
        })?
        .data();
    Ok(BayerRows {
        rows: [
            BayerRow {
                y: y - 1,
                data: top,
            },
            BayerRow { y, data: center },
            BayerRow {
                y: y + 1,
                data: bottom,
            },
        ],
        len: 3,
        center,
    })
}
