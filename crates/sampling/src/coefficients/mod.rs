use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
impl CoefficientTable {
    pub fn linear_256(phases: usize) -> EidosResult<Self> {
        if phases == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "coefficient table must contain at least one phase",
            });
        }
        let mut table = Vec::with_capacity(phases);
        for phase in 0..phases {
            let t = ((phase * 256) / phases) as i16;
            table.push(FixedPointCoefficients {
                scale_bits: 8,
                weights: [0, 256 - t, t, 0],
            });
        }
        Ok(Self {
            kernel: InterpolationKernel::Bilinear,
            scale_bits: 8,
            phases: table,
        })
    }
}
