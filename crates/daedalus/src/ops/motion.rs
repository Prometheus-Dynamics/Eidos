//! Motion: frame difference against the previous frame of the stream.

use std::sync::Arc;

use daedalus::macros::{node, plugin};
use daedalus::runtime::NodeError;
use eidos_core::{EidosResult, FrameLease, MotionMask};
use eidos_motion::{
    DifferenceMode, FrameDifference, FrameDifferenceArgs, FrameDifferenceConfig,
    MotionCleanupConfig, ThresholdDifference, ThresholdDifferenceConfig,
};

use super::shape::{MaskOutputs, copy_luma, lend, luma_frame};
use crate::config::{config_enum, node_config};
use crate::support::{CachedStage, frame_size, node_error};
use crate::types::Mask;

config_enum! {
    /// Which luma changes count as motion.
    pub enum Difference: "eidos:motion_difference" {
        /// Any change larger than the threshold.
        Absolute = "absolute",
        /// The pixel got brighter.
        CurrentBrighter = "current_brighter",
        /// The pixel got darker.
        CurrentDarker = "current_darker",
    }
}

impl Difference {
    fn mode(self) -> DifferenceMode {
        match self {
            Self::Absolute => DifferenceMode::Absolute,
            Self::CurrentBrighter => DifferenceMode::CurrentBrighter,
            Self::CurrentDarker => DifferenceMode::CurrentDarker,
        }
    }
}

/// The previous frame's luma, kept for the next difference.
#[derive(Default)]
struct PreviousLuma {
    luma: Option<FrameLease>,
}

impl PreviousLuma {
    /// Whether a previous frame of `frame`'s size is stored.
    fn has_previous_of(&self, frame: &FrameLease) -> bool {
        self.luma
            .as_ref()
            .is_some_and(|luma| frame_size(luma) == frame_size(frame))
    }

    /// Stores the luma of `frame` for the next call.
    fn store(&mut self, frame: &FrameLease) -> EidosResult<()> {
        let (width, height) = frame_size(frame);
        if !self.has_previous_of(frame) {
            self.luma = Some(luma_frame(width, height)?);
        }
        match &mut self.luma {
            Some(luma) => copy_luma(frame, luma),
            None => Ok(()),
        }
    }
}

node_config! {
    /// Frame difference against the previous frame (`FrameDifference`).
    pub struct FrameDifferenceNodeConfig {
        /// Smallest luma change that counts as motion.
        threshold: u8 = 16, range(0, 255);
        /// Which changes count.
        mode: Difference = Difference::Absolute;
        /// Keep a motion pixel only with at least this many motion neighbours (of 8); 0 keeps every pixel.
        min_neighbors: u8 = 0, range(0, 8);
    }
}

impl FrameDifferenceNodeConfig {
    /// The op configuration.
    pub fn op_config(&self) -> FrameDifferenceConfig {
        FrameDifferenceConfig {
            threshold: self.threshold,
            mode: self.mode.mode(),
            cleanup: (self.min_neighbors > 0).then_some(MotionCleanupConfig {
                min_neighbors: self.min_neighbors,
            }),
            ..FrameDifferenceConfig::default()
        }
    }
}

#[derive(Default)]
pub struct FrameDifferenceState {
    op: CachedStage<FrameDifferenceNodeConfig, FrameDifference>,
    previous: PreviousLuma,
    spare: Option<MotionMask>,
    outputs: MaskOutputs,
}

/// Motion mask of `frame` against the previous frame the node saw
/// (`eidos:mask`, 255 where the luma changed). The first frame, and the
/// first after a size change, give an empty mask.
#[node(
    id = "motion.frame_difference",
    summary = "Motion mask against the previous frame",
    inputs("frame", config = FrameDifferenceNodeConfig),
    outputs("mask"),
    state(FrameDifferenceState)
)]
pub fn frame_difference(
    frame: &FrameLease,
    config: FrameDifferenceNodeConfig,
    state: &mut FrameDifferenceState,
) -> Result<Arc<Mask>, NodeError> {
    let FrameDifferenceState {
        op,
        previous,
        spare,
        outputs,
    } = state;
    let op = op.get(config, |config| FrameDifference::new(config.op_config()));
    let mask = outputs.write_like(frame, |mask| match &previous.luma {
        Some(prev) if previous.has_previous_of(frame) => {
            lend(mask.as_frame_mut(), spare, |motion| {
                op.apply(FrameDifferenceArgs {
                    prev,
                    current: frame,
                    dst: motion,
                })
            })
        }
        _ => clear(mask.as_frame_mut()),
    })?;
    previous.store(frame).map_err(node_error)?;
    Ok(mask)
}

node_config! {
    /// Two-level difference against the previous frame
    /// (`ThresholdDifference`): changes above `high` start motion and
    /// changes above `low` connected to them extend it.
    pub struct ThresholdDifferenceNodeConfig {
        /// Change that extends motion.
        low: u8 = 16, range(0, 255);
        /// Change that starts motion.
        high: u8 = 32, range(0, 255);
    }
}

#[derive(Default)]
pub struct ThresholdDifferenceState {
    op: CachedStage<ThresholdDifferenceNodeConfig, ThresholdDifference>,
    previous: PreviousLuma,
    spare: Option<MotionMask>,
    outputs: MaskOutputs,
}

/// Hysteresis motion mask of `frame` against the previous frame the node
/// saw (`eidos:mask`). The first frame gives an empty mask.
#[node(
    id = "motion.threshold_difference",
    summary = "Hysteresis motion mask against the previous frame",
    inputs("frame", config = ThresholdDifferenceNodeConfig),
    outputs("mask"),
    state(ThresholdDifferenceState)
)]
pub fn threshold_difference(
    frame: &FrameLease,
    config: ThresholdDifferenceNodeConfig,
    state: &mut ThresholdDifferenceState,
) -> Result<Arc<Mask>, NodeError> {
    let ThresholdDifferenceState {
        op,
        previous,
        spare,
        outputs,
    } = state;
    let op = op.get(config, |config| {
        ThresholdDifference::new(ThresholdDifferenceConfig {
            low: config.low,
            high: config.high,
            ..ThresholdDifferenceConfig::default()
        })
    });
    let mask = outputs.write_like(frame, |mask| match &previous.luma {
        Some(prev) if previous.has_previous_of(frame) => {
            lend(mask.as_frame_mut(), spare, |motion| {
                op.apply(FrameDifferenceArgs {
                    prev,
                    current: frame,
                    dst: motion,
                })
            })
        }
        _ => clear(mask.as_frame_mut()),
    })?;
    previous.store(frame).map_err(node_error)?;
    Ok(mask)
}

/// Zeroes the visible pixels of `frame`.
fn clear(frame: &mut FrameLease) -> EidosResult<()> {
    frame.visible_rows_mut(0)?.for_each_row_mut(|_, mut row| {
        row.data().fill(0);
    });
    Ok(())
}

/// The motion nodes, registered by `EidosPlugin`.
#[plugin(
    id = "eidos",
    types(Difference),
    nodes(frame_difference, threshold_difference)
)]
pub struct MotionNodes;
