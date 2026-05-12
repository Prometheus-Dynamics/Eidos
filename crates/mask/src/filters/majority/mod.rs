use super::baseline::*;
use super::*;

impl MajorityFilter {
    pub fn new(config: NeighborhoodConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            output: Vec::new(),
        }
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        neighborhood_mask(
            args.mask,
            self.config,
            true,
            &mut self.integral,
            &mut self.output,
        )
    }
}

impl SparsePruner {
    pub fn new(config: NeighborhoodConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            output: Vec::new(),
        }
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        neighborhood_mask(
            args.mask,
            self.config,
            false,
            &mut self.integral,
            &mut self.output,
        )
    }
}
