pub(crate) use super::*;
pub(crate) use crate::{
    EidosResult, SceneChangeConfig, SceneChangeMode, SceneChangeReport, SceneChangeScore,
};
pub(crate) use eidos_core::{EidosError, FrameLease};
pub(crate) use eidos_frame::{
    LumaRow, LumaRows, LumaSourceKind, PackedChannels, luma_source, validate_same_dimensions,
};

pub fn score_scene_change(
    prev: &FrameLease,
    current: &FrameLease,
    config: SceneChangeConfig,
) -> EidosResult<SceneChangeScore> {
    validate_same_dimensions(prev, current)?;
    let prev = luma_source(prev, config.luma_policy)?;
    let current = luma_source(current, config.luma_policy)?;
    let prev_rows = prev.rows()?;
    let current_rows = current.rows()?;
    if prev_rows.len() != current_rows.len() || prev_rows.width() != current_rows.width() {
        return Err(EidosError::IncompatibleFrames {
            reason: "scene-change luma source shapes differ",
        });
    }
    match config.mode {
        SceneChangeMode::SumOnly => sum_scene_rows(prev_rows, current_rows),
        SceneChangeMode::ScoreOnly => score_scene_rows(prev_rows, current_rows, config),
        SceneChangeMode::FullReport => {
            report_scene_rows(prev_rows, current_rows, config).map(|r| r.score)
        }
    }
}

pub fn report_scene_change(
    prev: &FrameLease,
    current: &FrameLease,
    config: SceneChangeConfig,
) -> EidosResult<SceneChangeReport> {
    validate_same_dimensions(prev, current)?;
    let prev = luma_source(prev, config.luma_policy)?;
    let current = luma_source(current, config.luma_policy)?;
    let prev_rows = prev.rows()?;
    let current_rows = current.rows()?;
    if prev_rows.len() != current_rows.len() || prev_rows.width() != current_rows.width() {
        return Err(EidosError::IncompatibleFrames {
            reason: "scene-change luma source shapes differ",
        });
    }
    report_scene_rows(prev_rows, current_rows, config)
}
