use super::*;
use crate::difference::baseline::threshold_hysteresis_rows;
impl ThresholdDifference {
    pub fn new(config: ThresholdDifferenceConfig) -> Self {
        Self {
            config,
            state_ring: Vec::new(),
            state_tags: Vec::new(),
        }
    }

    pub fn config(&self) -> ThresholdDifferenceConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.state_ring.capacity().saturating_add(
            self.state_tags
                .capacity()
                .saturating_mul(std::mem::size_of::<usize>()),
        )
    }

    pub fn apply(&mut self, args: FrameDifferenceArgs<'_>) -> EidosResult<()> {
        if self.config.low > self.config.high {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "threshold-difference low threshold exceeds high threshold",
            });
        }
        validate_same_dimensions(args.prev, args.current)?;
        validate_same_dimensions(args.prev, args.dst.as_frame())?;
        validate_motion_dst(args.dst)?;
        validate_writable(args.dst.as_frame_mut())?;
        let prev = luma_source(args.prev, self.config.luma_policy)?;
        let current = luma_source(args.current, self.config.luma_policy)?;
        let prev_rows = prev.rows()?;
        let current_rows = current.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        threshold_hysteresis_rows(
            self.config,
            prev_rows,
            current_rows,
            &mut dst_rows,
            &mut self.state_ring,
            &mut self.state_tags,
        )
    }
}
