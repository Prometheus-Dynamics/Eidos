use super::*;
impl SobelEdges {
    pub fn new() -> Self {
        Self {
            edge: EdgeLuma::new(EdgeConfig::sobel()),
        }
    }

    pub fn apply(&mut self, args: EdgeArgs<'_>) -> EidosResult<()> {
        self.edge.apply(args)
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.edge.scratch_capacity_bytes()
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.edge.retained_capacity_bytes()
    }
}

impl Default for SobelEdges {
    fn default() -> Self {
        Self::new()
    }
}
