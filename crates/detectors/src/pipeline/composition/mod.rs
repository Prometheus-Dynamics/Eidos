#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) use eidos_core::time::{Duration, Instant};

pub(crate) use crate::EidosResult;

pub trait CandidateSource<Input> {
    type Candidate;

    fn candidates(&mut self, input: Input) -> EidosResult<Vec<Self::Candidate>>;
}

pub trait PatchSampler<Candidate> {
    type Patch;

    fn sample_patch(&mut self, candidate: &Candidate) -> EidosResult<Self::Patch>;
}

pub trait DetectorDecoder<Patch> {
    type Output;

    fn decode_patch(&mut self, patch: &Patch) -> EidosResult<Option<Self::Output>>;
}

pub trait DetectorClassifier<Patch> {
    type Class;

    fn classify_patch(&mut self, patch: &Patch) -> EidosResult<Option<Self::Class>>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectorStage {
    Preprocess,
    CandidateSource,
    PatchSampling,
    Decode,
    Classify,
    Pose,
    Dedupe,
    Output,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageDiagnostic {
    pub stage: DetectorStage,
    pub input_count: usize,
    pub output_count: usize,
    pub reject_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectorSubstage {
    AdaptiveMeanThreshold,
    ContourTrace,
    CandidateFilter,
    BitGridSampling,
    DictionaryDecode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageBreakdown {
    pub stage: DetectorStage,
    pub substage: DetectorSubstage,
    pub input_count: usize,
    pub output_count: usize,
    pub reject_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageTiming {
    pub stage: DetectorStage,
    pub elapsed: Duration,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DetectorPipelineReport {
    pub diagnostics: Vec<StageDiagnostic>,
    pub breakdowns: Vec<StageBreakdown>,
    pub timings: Vec<StageTiming>,
}

impl DetectorPipelineReport {
    /// Empties the report but keeps its storage, so a detector can refill
    /// one report per call without allocating.
    pub fn clear(&mut self) {
        self.diagnostics.clear();
        self.breakdowns.clear();
        self.timings.clear();
    }

    pub fn push_diagnostic(&mut self, diagnostic: StageDiagnostic) {
        self.diagnostics.push(diagnostic);
    }

    pub fn push_breakdown(&mut self, breakdown: StageBreakdown) {
        self.breakdowns.push(breakdown);
    }

    pub fn push_timing(&mut self, timing: StageTiming) {
        self.timings.push(timing);
    }

    pub fn stage(&self, stage: DetectorStage) -> Option<&StageDiagnostic> {
        self.diagnostics
            .iter()
            .find(|diagnostic| diagnostic.stage == stage)
    }

    pub fn substage(&self, substage: DetectorSubstage) -> Option<&StageBreakdown> {
        self.breakdowns
            .iter()
            .find(|breakdown| breakdown.substage == substage)
    }
}

pub struct StageTimer {
    stage: DetectorStage,
    started: Instant,
}

impl StageTimer {
    pub fn start(stage: DetectorStage) -> Self {
        Self {
            stage,
            started: Instant::now(),
        }
    }

    pub fn finish(self) -> StageTiming {
        StageTiming {
            stage: self.stage,
            elapsed: self.started.elapsed(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectorCompositionBoundary {
    CompositionOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlobDetectorComposition {
    pub uses_mask_primitives: bool,
    pub uses_contour_primitives: bool,
    pub owns_component_scoring: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeDetectorComposition {
    pub uses_contour_primitives: bool,
    pub uses_geometry_primitives: bool,
    pub owns_shape_scoring: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeypointDetectorDecision {
    HarrisComposition,
    ShiTomasiComposition,
    FastDeferred,
    OrbDescriptorDeferred,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateDetectorDecision {
    FilterSamplingComposition,
    NormalizedCrossCorrelationDeferred,
    MultiScalePolicyDeferred,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalibrationTargetBoundary {
    DetectTargetsOnly,
    CalibrationSolvingStaysInCalibration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArucoDetectorComposition {
    pub uses_mask: bool,
    pub uses_contour: bool,
    pub uses_sampling: bool,
    pub uses_aruco_decode: bool,
    pub owns_pipeline_diagnostics: bool,
}

pub fn detector_composition_boundary() -> DetectorCompositionBoundary {
    DetectorCompositionBoundary::CompositionOnly
}

pub fn blob_detector_composition() -> BlobDetectorComposition {
    BlobDetectorComposition {
        uses_mask_primitives: true,
        uses_contour_primitives: true,
        owns_component_scoring: true,
    }
}

pub fn shape_detector_composition() -> ShapeDetectorComposition {
    ShapeDetectorComposition {
        uses_contour_primitives: true,
        uses_geometry_primitives: true,
        owns_shape_scoring: true,
    }
}

pub fn keypoint_detector_decisions() -> [KeypointDetectorDecision; 4] {
    [
        KeypointDetectorDecision::HarrisComposition,
        KeypointDetectorDecision::ShiTomasiComposition,
        KeypointDetectorDecision::FastDeferred,
        KeypointDetectorDecision::OrbDescriptorDeferred,
    ]
}

pub fn template_detector_decisions() -> [TemplateDetectorDecision; 3] {
    [
        TemplateDetectorDecision::FilterSamplingComposition,
        TemplateDetectorDecision::NormalizedCrossCorrelationDeferred,
        TemplateDetectorDecision::MultiScalePolicyDeferred,
    ]
}

pub fn calibration_target_boundaries() -> [CalibrationTargetBoundary; 2] {
    [
        CalibrationTargetBoundary::DetectTargetsOnly,
        CalibrationTargetBoundary::CalibrationSolvingStaysInCalibration,
    ]
}

pub fn aruco_detector_composition() -> ArucoDetectorComposition {
    ArucoDetectorComposition {
        uses_mask: true,
        uses_contour: true,
        uses_sampling: true,
        uses_aruco_decode: true,
        owns_pipeline_diagnostics: true,
    }
}
