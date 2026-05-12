use super::*;
use crate::ops::baseline::{copy_single_plane_to_luma, demosaic_bayer_to_packed};
impl BayerToLuma {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorToLumaArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_host_readable_layout(args.src)?;
        validate_writable(args.dst.as_frame_mut())?;
        validate_luma_dst(args.dst)?;
        match FrameFormatClass::from_fourcc(args.src.descriptor().fourcc) {
            FrameFormatClass::Bayer(_) => copy_single_plane_to_luma(args.src, args.dst),
            _ => Err(EidosError::UnsupportedFormat {
                fourcc: args.src.descriptor().fourcc,
            }),
        }
    }
}

impl BayerDemosaicToRgb {
    pub fn new() -> Self {
        Self {
            algorithm: BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3,
        }
    }

    pub fn new_with_algorithm(algorithm: BayerDemosaicAlgorithm) -> Self {
        Self { algorithm }
    }

    pub fn algorithm(&self) -> BayerDemosaicAlgorithm {
        self.algorithm
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst)?;
        validate_no_alias_if_required(args.src, args.dst)?;
        validate_host_readable_layout(args.src)?;
        let pattern = match FrameFormatClass::from_fourcc(args.src.descriptor().fourcc) {
            FrameFormatClass::Bayer(pattern) => pattern,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.src.descriptor().fourcc,
                });
            }
        };
        let dst_channels = match validate_writable(args.dst)?.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.dst.descriptor().fourcc,
                });
            }
        };
        demosaic_bayer_to_packed(args.src, args.dst, pattern, dst_channels, self.algorithm)
    }
}

impl Default for BayerDemosaicToRgb {
    fn default() -> Self {
        Self::new()
    }
}
