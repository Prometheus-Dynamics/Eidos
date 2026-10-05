use super::baseline::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl RemoveSmallNoise {
    pub fn new(config: AreaCleanupConfig) -> Self {
        Self {
            config,
            components: ConnectedComponents::new(),
            selected_labels: Vec::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskRemoveSmallNoise),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        REMOVE_SMALL_NOISE_PATHS
    }

    pub fn config(&self) -> AreaCleanupConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.components.scratch_capacity_bytes().saturating_add(
            self.selected_labels
                .capacity()
                .saturating_mul(core::mem::size_of::<u32>()),
        )
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        let (config, components, selected_labels) =
            (self.config, &mut self.components, &mut self.selected_labels);
        measure_in_place_mask(&mut self.metrics, args.mask, |mask| {
            remove_small_noise(mask, config, components, selected_labels)?;
            // The run-length component scan dominates; span removal is scalar.
            Ok(components.scan_backend)
        })
    }
}

eidos_core::impl_cv_instrumented_op!(RemoveSmallNoise, CvOperationId::MaskRemoveSmallNoise);

const REMOVE_SMALL_NOISE_PATHS: &[CvPathDeclaration] =
    &in_place_mask_paths(CvOperationId::MaskRemoveSmallNoise);

impl RemoveSmallHoles {
    pub fn new(config: AreaCleanupConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            border_state: BorderClearState,
            background: None,
            components: ConnectedComponents::new(),
            selected_labels: Vec::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskRemoveSmallHoles),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        REMOVE_SMALL_HOLES_PATHS
    }

    pub fn config(&self) -> AreaCleanupConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.scratch
            .diagnostics()
            .peak_capacity_bytes
            .saturating_add(self.border_state.scratch_capacity_bytes())
            .saturating_add(mask_frame_capacity_bytes(self.background.as_ref()))
            .saturating_add(self.components.scratch_capacity_bytes())
            .saturating_add(
                self.selected_labels
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u32>()),
            )
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        let config = self.config;
        let (scratch, border_state, background, components, selected_labels) = (
            &mut self.scratch,
            &mut self.border_state,
            &mut self.background,
            &mut self.components,
            &mut self.selected_labels,
        );
        measure_in_place_mask(&mut self.metrics, args.mask, |mask| {
            remove_small_holes(
                mask,
                config,
                scratch,
                border_state,
                background,
                components,
                selected_labels,
            )?;
            // Scalar background-component search; only the foreground bounds
            // scan is vectorized.
            Ok(CvBackendKind::ScalarSpecialized)
        })
    }
}

eidos_core::impl_cv_instrumented_op!(RemoveSmallHoles, CvOperationId::MaskRemoveSmallHoles);

const REMOVE_SMALL_HOLES_PATHS: &[CvPathDeclaration] =
    &in_place_mask_paths(CvOperationId::MaskRemoveSmallHoles);

fn mask_frame_capacity_bytes(mask: Option<&MaskFrame>) -> usize {
    mask.map(|mask| {
        mask.as_frame()
            .planes()
            .into_iter()
            .map(|plane| plane.data().len())
            .sum()
    })
    .unwrap_or(0)
}
