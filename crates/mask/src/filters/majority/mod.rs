use super::baseline::*;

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

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.integral
            .capacity()
            .saturating_mul(std::mem::size_of::<u32>())
            .saturating_add(self.output.capacity())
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

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.integral
            .capacity()
            .saturating_mul(std::mem::size_of::<u32>())
            .saturating_add(self.output.capacity())
    }
}
