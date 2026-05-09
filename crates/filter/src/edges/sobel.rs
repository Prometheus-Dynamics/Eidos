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
}

impl Default for SobelEdges {
    fn default() -> Self {
        Self::new()
    }
}
