use super::baseline::*;
use crate::types::BorderClearState;

impl RemoveSmallNoise {
    pub fn new(config: AreaCleanupConfig) -> Self {
        Self {
            config,
            components: ConnectedComponents::new(),
            selected_labels: Vec::new(),
        }
    }

    pub fn config(&self) -> AreaCleanupConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.components.scratch_capacity_bytes().saturating_add(
            self.selected_labels
                .capacity()
                .saturating_mul(std::mem::size_of::<u32>()),
        )
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        remove_small_noise(
            args.mask,
            self.config,
            &mut self.components,
            &mut self.selected_labels,
        )
    }
}

impl RemoveSmallHoles {
    pub fn new(config: AreaCleanupConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            border_state: BorderClearState::default(),
            background: None,
            components: ConnectedComponents::new(),
            selected_labels: Vec::new(),
        }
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
            .saturating_add(border_state_capacity_bytes(&self.border_state))
            .saturating_add(mask_frame_capacity_bytes(self.background.as_ref()))
            .saturating_add(self.components.scratch_capacity_bytes())
            .saturating_add(
                self.selected_labels
                    .capacity()
                    .saturating_mul(std::mem::size_of::<u32>()),
            )
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        remove_small_holes(
            args.mask,
            self.config,
            &mut self.scratch,
            &mut self.border_state,
            &mut self.background,
            &mut self.components,
            &mut self.selected_labels,
        )
    }
}

fn border_state_capacity_bytes(state: &BorderClearState) -> usize {
    state
        .runs
        .capacity()
        .saturating_mul(std::mem::size_of::<crate::types::BorderRun>())
        .saturating_add(
            state
                .prev_row
                .capacity()
                .saturating_mul(std::mem::size_of::<crate::types::BorderRun>()),
        )
        .saturating_add(
            state
                .current_row
                .capacity()
                .saturating_mul(std::mem::size_of::<crate::types::BorderRun>()),
        )
        .saturating_add(
            state
                .parents
                .capacity()
                .saturating_mul(std::mem::size_of::<usize>()),
        )
        .saturating_add(
            state
                .touches_border
                .capacity()
                .saturating_mul(std::mem::size_of::<bool>()),
        )
}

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
