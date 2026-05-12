use super::*;
use crate::blur::baseline::{bilateral_rows, validate_positive_sigma};
impl BilateralFilter {
    pub fn new(config: BilateralConfig) -> Self {
        Self {
            config,
            spatial_weights: Vec::new(),
            range_weights: Vec::new(),
            fixed_weights: Vec::new(),
            luma_ring: Vec::new(),
            luma_tags: Vec::new(),
        }
    }

    pub fn config(&self) -> BilateralConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.spatial_weights
            .capacity()
            .saturating_add(self.range_weights.capacity())
            .saturating_mul(std::mem::size_of::<f32>())
            .saturating_add(
                self.fixed_weights
                    .capacity()
                    .saturating_mul(std::mem::size_of::<u32>()),
            )
            .saturating_add(self.luma_ring.capacity())
            .saturating_add(
                self.luma_tags
                    .capacity()
                    .saturating_mul(std::mem::size_of::<usize>()),
            )
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        validate_positive_sigma(self.config.spatial_sigma, "bilateral spatial sigma")?;
        validate_positive_sigma(self.config.range_sigma, "bilateral range sigma")?;

        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "bilateral source luma shape and destination luma shape differ",
            });
        }
        bilateral_rows(
            self.config,
            src_rows,
            &mut dst_rows,
            &mut self.spatial_weights,
            &mut self.range_weights,
            &mut self.fixed_weights,
            &mut self.luma_ring,
            &mut self.luma_tags,
        )
    }
}
