use super::*;
use crate::luma_pair::{luma_pair_path, luma_pair_paths, luma_pair_rows_ref};
pub(crate) use crate::{
    EidosResult, SceneChangeConfig, SceneChangeMode, SceneChangeReport, SceneChangeScore,
    SceneChangeScorer,
};
use eidos_core::{CvBackendKind, CvDimensions, CvOperationId, CvRun, FourCc};
pub(crate) use eidos_core::{FrameLease, FrameRef};
pub(crate) use eidos_frame::LumaRows;
use eidos_frame::luma_row_pair_delta_stats_backend;
use eidos_frame::row_execution::ExecutionSummary;

const SHAPE_MISMATCH: &str = "scene-change luma source shapes differ";

pub fn score_scene_change(
    prev: &FrameLease,
    current: &FrameLease,
    config: SceneChangeConfig,
) -> EidosResult<SceneChangeScore> {
    SceneChangeScorer::new(config).score(prev, current)
}

pub fn report_scene_change(
    prev: &FrameLease,
    current: &FrameLease,
    config: SceneChangeConfig,
) -> EidosResult<SceneChangeReport> {
    SceneChangeScorer::new(config).report(prev, current)
}

impl SceneChangeScorer {
    pub fn new(config: SceneChangeConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MotionSceneChange),
        }
    }

    pub fn config(&self) -> SceneChangeConfig {
        self.config
    }

    /// Scores the change in the configured [`SceneChangeMode`].
    pub fn score<'p, 'c>(
        &mut self,
        prev: impl Into<FrameRef<'p>>,
        current: impl Into<FrameRef<'c>>,
    ) -> EidosResult<SceneChangeScore> {
        let (prev, current) = (prev.into(), current.into());
        let config = self.config;
        self.measure(prev, current, |prev_rows, current_rows| {
            let kinds = (prev_rows.kind(), current_rows.kind());
            let stats_backend = luma_row_pair_delta_stats_backend(kinds.0, kinds.1);
            match config.mode {
                SceneChangeMode::SumOnly => sum_scene_rows(prev, prev_rows, current_rows),
                SceneChangeMode::ScoreOnly => {
                    let (score, executor) =
                        score_scene_rows(prev, prev_rows, current_rows, config)?;
                    Ok((score, stats_backend, executor))
                }
                SceneChangeMode::FullReport => {
                    let (report, executor) =
                        report_scene_rows(prev, prev_rows, current_rows, config)?;
                    Ok((report.score, stats_backend, executor))
                }
            }
        })
    }

    /// Builds the full report, including the delta histogram, whatever the
    /// configured mode.
    pub fn report(
        &mut self,
        prev: &FrameLease,
        current: &FrameLease,
    ) -> EidosResult<SceneChangeReport> {
        let config = self.config;
        self.measure(prev.into(), current.into(), |prev_rows, current_rows| {
            let backend = luma_row_pair_delta_stats_backend(prev_rows.kind(), current_rows.kind());
            let (report, executor) =
                report_scene_rows(prev.into(), prev_rows, current_rows, config)?;
            Ok((report, backend, executor))
        })
    }

    fn measure<T>(
        &mut self,
        prev: FrameRef<'_>,
        current: FrameRef<'_>,
        work: impl FnOnce(
            &LumaRows<'_>,
            &LumaRows<'_>,
        ) -> EidosResult<(T, CvBackendKind, ExecutionSummary)>,
    ) -> EidosResult<T> {
        let descriptor = prev.descriptor();
        let luma_policy = self.config.luma_policy;
        // A scene score is a luma-domain result, reported as `R8` output.
        self.metrics.measure(
            descriptor.fourcc,
            FourCc::R8,
            CvDimensions::from(&descriptor),
            || {
                let (prev_rows, current_rows) =
                    luma_pair_rows_ref(prev, current, luma_policy, SHAPE_MISMATCH)?;
                let path = luma_pair_path(prev_rows.kind(), current_rows.kind());
                let pixels = (prev_rows.width() as u64).saturating_mul(prev_rows.len() as u64);
                let (value, backend, executor) = work(&prev_rows, &current_rows)?;
                let run = executor
                    .on(CvRun::new(path, backend))
                    .with_pixels(pixels.saturating_mul(2), 0);
                Ok((value, run))
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(
    SceneChangeScorer,
    CvOperationId::MotionSceneChange,
    paths = SCENE_CHANGE_PATHS
);

luma_pair_paths!(SCENE_CHANGE_PATHS, CvOperationId::MotionSceneChange);
