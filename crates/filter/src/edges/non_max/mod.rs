use super::*;
use crate::edges::baseline::non_max_suppression_rows;
impl NonMaxSuppression {
    pub fn new(config: NonMaxSuppressionConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> NonMaxSuppressionConfig {
        self.config
    }

    pub fn apply(&mut self, args: EdgeToEdgeArgs<'_>) -> EidosResult<()> {
        validate_edge_dst(args.magnitude)?;
        validate_luma_dst(args.orientation)?;
        validate_edge_dst(args.dst)?;
        validate_same_dimensions(args.magnitude.as_frame(), args.orientation.as_frame())?;
        validate_same_dimensions(args.magnitude.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.magnitude.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.orientation.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        non_max_suppression_rows(args.magnitude, args.orientation, args.dst, self.config)
    }
}
