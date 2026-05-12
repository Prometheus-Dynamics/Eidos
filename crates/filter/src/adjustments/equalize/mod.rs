use super::*;
use crate::adjustments::baseline::build_equalize_table;

impl EqualizeHistogram {
    pub fn new() -> Self {
        Self {
            histogram: [0; 256],
            table: [0; 256],
        }
    }

    pub fn histogram(&self) -> &[u32; 256] {
        &self.histogram
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        self.histogram.fill(0);
        let width = args.frame.as_frame().plane_shape(0)?.width;
        let rows = args.frame.as_frame().visible_rows(0)?;
        for y in 0..rows.len() {
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "equalize source row is outside frame data",
            })?;
            for value in row.data().iter().take(width) {
                self.histogram[*value as usize] += 1;
            }
        }
        build_equalize_table(&self.histogram, &mut self.table);
        let mut rows = args.frame.as_frame_mut().visible_rows_mut(0)?;
        rows.for_each_row_mut(|_, mut row| {
            for value in row.data().iter_mut().take(width) {
                *value = self.table[*value as usize];
            }
        });
        Ok(())
    }
}

impl Default for EqualizeHistogram {
    fn default() -> Self {
        Self::new()
    }
}
