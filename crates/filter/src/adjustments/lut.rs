use super::*;

impl ApplyLut {
    pub fn new(table: [u8; 256]) -> Self {
        Self { table }
    }

    pub fn table(&self) -> &[u8; 256] {
        &self.table
    }

    pub fn apply(&self, args: LutArgs<'_>) -> EidosResult<()> {
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        let width = args.frame.as_frame().plane_shape(0)?.width;
        let mut rows = args.frame.as_frame_mut().visible_rows_mut(0)?;
        rows.for_each_row_mut(|_, mut row| {
            for value in row.data().iter_mut().take(width) {
                *value = self.table[*value as usize];
            }
        });
        Ok(())
    }
}
