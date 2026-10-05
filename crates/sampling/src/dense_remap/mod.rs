use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
impl DenseRemapMap {
    pub fn new(width: usize, height: usize, points: Vec<RemapPoint>) -> EidosResult<Self> {
        if width == 0 || height == 0 || points.len() != width.saturating_mul(height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dense remap dimensions must match point count",
            });
        }
        Ok(Self {
            width,
            height,
            points,
        })
    }

    pub fn point(&self, x: usize, y: usize) -> EidosResult<RemapPoint> {
        if x >= self.width || y >= self.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dense remap coordinate is outside map bounds",
            });
        }
        Ok(self.points[y * self.width + x])
    }
}
