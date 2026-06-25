use crate::EidosResult;
use eidos_core::{FrameLease, MaskFrame};
use eidos_mask::{
    AdaptiveMeanThreshold, AdaptiveMeanThresholdDiagnostics, AdaptiveThresholdConfig,
    ThresholdArgs, ThresholdPolarity,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArucoMaskPrepConfig {
    pub adaptive: AdaptiveThresholdConfig,
    pub invert: bool,
}

impl Default for ArucoMaskPrepConfig {
    fn default() -> Self {
        Self {
            adaptive: AdaptiveThresholdConfig {
                radius: 3,
                offset: 7,
            },
            invert: true,
        }
    }
}

pub struct ArucoMaskPrepArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut MaskFrame,
}

pub struct ArucoMaskPrep {
    threshold: AdaptiveMeanThreshold,
    invert: bool,
}

impl ArucoMaskPrep {
    pub fn new(config: ArucoMaskPrepConfig) -> Self {
        Self {
            threshold: AdaptiveMeanThreshold::new(config.adaptive),
            invert: config.invert,
        }
    }

    pub fn apply(&mut self, args: ArucoMaskPrepArgs<'_>) -> EidosResult<()> {
        if self.invert {
            self.threshold.apply_with_polarity(
                ThresholdArgs {
                    src: args.src,
                    dst: args.dst,
                },
                ThresholdPolarity::BinaryInv,
            )?;
        } else {
            self.threshold.apply(ThresholdArgs {
                src: args.src,
                dst: args.dst,
            })?;
        }
        Ok(())
    }

    pub fn apply_row_range(
        &mut self,
        args: ArucoMaskPrepArgs<'_>,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        let polarity = if self.invert {
            ThresholdPolarity::BinaryInv
        } else {
            ThresholdPolarity::Binary
        };
        self.threshold.apply_row_range_with_polarity(
            ThresholdArgs {
                src: args.src,
                dst: args.dst,
            },
            row_start,
            row_end,
            polarity,
        )
    }

    pub fn diagnostics(&self) -> AdaptiveMeanThresholdDiagnostics {
        self.threshold.diagnostics()
    }
}
