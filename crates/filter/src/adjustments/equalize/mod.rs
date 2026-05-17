use super::*;
use crate::adjustments::baseline::build_equalize_table;
use eidos_frame::{LumaPolicy, build_luma_histogram_rows, luma_source};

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

    pub fn scratch_capacity_bytes(&self) -> usize {
        std::mem::size_of_val(&self.histogram) + std::mem::size_of_val(&self.table)
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        let rows = luma_source(args.frame.as_frame(), LumaPolicy::PreferNative)?.rows()?;
        build_luma_histogram_rows(rows, &mut self.histogram)?;
        build_equalize_table(&self.histogram, &mut self.table);
        let mut rows = args.frame.as_frame_mut().visible_rows_mut(0)?;
        rows.for_each_row_mut(|_, mut row| {
            for value in row.data().iter_mut() {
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
