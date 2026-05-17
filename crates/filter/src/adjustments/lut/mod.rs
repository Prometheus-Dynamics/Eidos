use super::*;

impl ApplyLut {
    pub fn new(table: [u8; 256]) -> Self {
        Self { table }
    }

    pub fn table(&self) -> &[u8; 256] {
        &self.table
    }

    pub fn apply(&self, args: LutArgs<'_>) -> EidosResult<()> {
        apply_luma_lut_in_place(args.frame, &self.table)
    }
}
