use super::*;
use crate::blur::baseline::gaussian_blur_rows;
impl GaussianBlur {
    pub fn new(config: BlurConfig) -> Self {
        Self {
            config,
            vertical_sums: Vec::new(),
            horizontal_sums: Vec::new(),
            horizontal_sums_u16: Vec::new(),
            horizontal_tags: Vec::new(),
            luma_ring: Vec::new(),
            luma_tags: Vec::new(),
            kernel: Vec::new(),
        }
    }

    pub fn config(&self) -> BlurConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.vertical_sums.len()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.vertical_sums
            .capacity()
            .saturating_add(self.horizontal_sums.capacity())
            .saturating_add(self.kernel.capacity())
            .saturating_mul(std::mem::size_of::<u32>())
            .saturating_add(
                self.horizontal_sums_u16
                    .capacity()
                    .saturating_mul(std::mem::size_of::<u16>()),
            )
            .saturating_add(
                self.horizontal_tags
                    .capacity()
                    .saturating_mul(std::mem::size_of::<usize>()),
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

        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "Gaussian blur source luma shape and destination luma shape differ",
            });
        }
        gaussian_blur_rows(
            self.config,
            src_rows,
            &mut dst_rows,
            &mut self.vertical_sums,
            &mut self.horizontal_sums,
            &mut self.horizontal_sums_u16,
            &mut self.horizontal_tags,
            &mut self.luma_ring,
            &mut self.luma_tags,
            &mut self.kernel,
        )
    }
}
