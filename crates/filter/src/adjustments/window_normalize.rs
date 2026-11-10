//! Local mean/stddev normalization on the shared window rows.
//!
//! [`eidos_frame::window_stats`] supplies each pixel's window sum and sum of
//! squares; [`NormalizeRule`] is the scalar `f32` formula operation for
//! operation, with the final `round().clamp(0, 255)` done exactly by
//! [`round_to_u8`].

use crate::lanes::round_to_u8;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{F32Of, F32x, I32Of, I32x, U8x};
use eidos_frame::window_stats::{WindowRule, mean_variance};

/// Maps a pixel to `(value - mean) * target_stddev / max(stddev,
/// min_stddev) + target_mean`, rounded and clamped to `0..=255`.
#[derive(Clone, Copy)]
pub(super) struct NormalizeRule {
    pub(super) target_mean: f32,
    pub(super) target_stddev: f32,
    pub(super) min_stddev: f32,
}

impl NormalizeRule {
    pub(super) fn new(target_mean: u8, target_stddev: u8, min_stddev: u8) -> Self {
        Self {
            target_mean: f32::from(target_mean),
            target_stddev: f32::from(target_stddev),
            min_stddev: f32::from(min_stddev),
        }
    }

    /// The scalar form, which the window routes and the scalar rows share.
    #[inline]
    pub(super) fn value(self, value: u8, sum: u64, squares: u64, count: f32) -> u8 {
        let mean = sum as f32 / count;
        let variance = (squares as f32 / count - mean * mean).max(0.0);
        let stddev = variance.sqrt().max(self.min_stddev);
        let normalized =
            ((f32::from(value) - mean) * (self.target_stddev / stddev)) + self.target_mean;
        normalized.round().clamp(0.0, 255.0) as u8
    }
}

impl WindowRule for NormalizeRule {
    #[inline(always)]
    fn lanes<V: U8x>(
        self,
        value: I32Of<V>,
        sum: I32Of<V>,
        squares: I32Of<V>,
        count: i32,
    ) -> I32Of<V> {
        let splat = F32Of::<V>::splat;
        let (mean, variance) = mean_variance::<V>(sum, squares, count);
        let stddev = variance.sqrt().max(splat(self.min_stddev));
        let normalized = value
            .to_f32()
            .sub(mean)
            .mul(splat(self.target_stddev).div(stddev))
            .add(splat(self.target_mean));
        round_to_u8(normalized)
    }

    fn scalar(self, value: u8, sum: u32, squares: u64, count: u32) -> u8 {
        self.value(value, u64::from(sum), squares, count.max(1) as f32)
    }
}
