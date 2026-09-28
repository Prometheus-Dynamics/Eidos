//! Sauvola and Niblack on the shared window rows.
//!
//! [`eidos_frame::window_stats`] supplies each pixel's window sum and sum of
//! squares; the rules below are the scalar `f32` formulas operation for
//! operation, so every lane matches [`local_stats_threshold_value`].

use super::*;
use eidos_frame::vector::{F32Of, F32x, I32Of, I32x, U8x};
use eidos_frame::window_stats::{WindowRule, mean_variance};

/// Sauvola (`SAUVOLA`) or Niblack: on where `value >= threshold`.
#[derive(Clone, Copy)]
pub(crate) struct LocalStatsRule<const SAUVOLA: bool> {
    pub(crate) k_milli: i16,
}

impl<const SAUVOLA: bool> LocalStatsRule<SAUVOLA> {
    /// The rule's threshold lanes, as `local_stats_threshold_value_const`.
    #[inline(always)]
    fn threshold<V: U8x>(self, sum: I32Of<V>, squares: I32Of<V>, count: i32) -> F32Of<V> {
        let k = F32Of::<V>::splat(self.k_milli as f32 * 0.001);
        let one = F32Of::<V>::splat(1.0);
        let (mean, variance) = mean_variance::<V>(sum, squares, count);
        let stddev = variance.sqrt();
        if SAUVOLA {
            let deviation = stddev.div(F32Of::<V>::splat(128.0)).sub(one);
            mean.mul(one.add(k.mul(deviation)))
        } else {
            mean.add(k.mul(stddev))
        }
    }
}

impl<const SAUVOLA: bool> WindowRule for LocalStatsRule<SAUVOLA> {
    #[inline(always)]
    fn lanes<V: U8x>(
        self,
        value: I32Of<V>,
        sum: I32Of<V>,
        squares: I32Of<V>,
        count: i32,
    ) -> I32Of<V> {
        let threshold = self.threshold::<V>(sum, squares, count);
        value
            .to_f32()
            .ge_mask(threshold)
            .and(I32Of::<V>::splat(255))
    }

    fn scalar(self, value: u8, sum: u32, squares: u64, count: u32) -> u8 {
        let mode = if SAUVOLA {
            LocalThresholdMode::Sauvola
        } else {
            LocalThresholdMode::Niblack
        };
        local_stats_threshold_value(value, sum, squares, count, self.k_milli, mode)
    }
}
