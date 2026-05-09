use super::*;

pub fn background_model_boundaries() -> [BackgroundModelBoundary; 4] {
    [
        BackgroundModelBoundary::RunningAverage,
        BackgroundModelBoundary::RunningVariance,
        BackgroundModelBoundary::MedianDeferred,
        BackgroundModelBoundary::MixtureDeferred,
    ]
}
