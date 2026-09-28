//! Running-average and running-variance model updates on the vector layer.
//!
//! The model rows are `f32` in pixel order, so the kernels work in `f32`
//! lanes loaded in register order: each chunk of luma is widened to `i32`
//! and each chunk of change marks narrowed back by plain loops (the layer
//! has no `f32` load in the lane order of [`U8x::widen`]). Every lane runs
//! the scalar `f32` operations in the scalar order, so it matches
//! [`update_average_pixel`] and [`update_variance_pixel`] bit for bit.

use super::*;
use eidos_core::CvBackendKind;
use eidos_frame::backend_tally::note;
use eidos_frame::vector::{F32Of, F32x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};

/// Where a row's luma comes from: the source row, or already copied into
/// the destination row, which the kernels then overwrite in place.
#[derive(Clone, Copy)]
pub(super) enum RowLuma<'a> {
    Source(&'a [u8]),
    InDestination,
}

/// Pixels widened and narrowed per step; a multiple of every lane count.
const CHUNK: usize = 64;

/// One model update in `f32` lanes: reads luma lanes and model slots at
/// `x`, writes the model back and returns the change mask (`0` or `255`).
trait ModelLanes {
    fn lanes<V: U8x>(&mut self, x: usize, value: F32Of<V>) -> I32Of<V>;
    fn width(&self) -> usize;
}

/// Runs `model` over a row whose luma is `luma` (or already in `dst`),
/// writing the change marks to `dst`. Returns the pixels full registers
/// wrote.
#[inline(always)]
fn run_rows<V: U8x, M: ModelLanes>(model: &mut M, luma: RowLuma<'_>, dst: &mut [u8]) -> usize {
    let width = model.width().min(dst.len());
    let lanes = F32Of::<V>::LANES;
    let (mut values, mut marks) = ([0i32; CHUNK], [0i32; CHUNK]);
    let mut vector = 0;
    for start in (0..width).step_by(CHUNK) {
        let len = CHUNK.min(width - start);
        let src = match luma {
            RowLuma::Source(src) => &src[start..start + len],
            RowLuma::InDestination => &dst[start..start + len],
        };
        for (value, &byte) in values.iter_mut().zip(src) {
            *value = i32::from(byte);
        }
        let full = len / lanes * lanes;
        for x in (0..full).step_by(lanes) {
            let value = I32Of::<V>::load(&values[x..]).to_f32();
            model.lanes::<V>(start + x, value).store(&mut marks[x..]);
        }
        for x in full..len {
            let value = I32Of::<Lane1>::load(&values[x..]).to_f32();
            model
                .lanes::<Lane1>(start + x, value)
                .store(&mut marks[x..]);
        }
        vector += full;
        for (dst, &mark) in dst[start..start + len].iter_mut().zip(&marks) {
            *dst = mark as u8;
        }
    }
    vector
}

/// All-ones lanes as `255`.
#[inline(always)]
fn mask_byte<V: U8x>(mask: I32Of<V>) -> I32Of<V> {
    mask.and(I32Of::<V>::splat(255))
}

struct Average<'a> {
    luma: RowLuma<'a>,
    model: &'a mut [f32],
    dst: &'a mut [u8],
    alpha: f32,
    threshold: f32,
}

struct AverageModel<'a> {
    model: &'a mut [f32],
    alpha: f32,
    threshold: f32,
}

impl ModelLanes for AverageModel<'_> {
    #[inline(always)]
    fn lanes<V: U8x>(&mut self, x: usize, current: F32Of<V>) -> I32Of<V> {
        let (alpha, threshold) = (
            F32Of::<V>::splat(self.alpha),
            F32Of::<V>::splat(self.threshold),
        );
        let background = F32Of::<V>::load(&self.model[x..]);
        let diff = current.sub(background);
        background.add(alpha.mul(diff)).store(&mut self.model[x..]);
        mask_byte::<V>(diff.abs().gt_mask(threshold))
    }

    fn width(&self) -> usize {
        self.model.len()
    }
}

impl U8Kernel for Average<'_> {
    /// Pixels written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(self) -> usize {
        let mut model = AverageModel {
            model: self.model,
            alpha: self.alpha,
            threshold: self.threshold,
        };
        run_rows::<V, _>(&mut model, self.luma, self.dst)
    }
}

/// Updates `model` toward the row luma and marks changed pixels in `dst`.
pub(super) fn update_average_row(
    luma: RowLuma<'_>,
    model: &mut [f32],
    dst: &mut [u8],
    alpha: f32,
    threshold: f32,
) {
    let width = model.len().min(dst.len());
    let (vector, backend) = dispatch(Average {
        luma,
        model,
        dst,
        alpha,
        threshold,
    });
    note(backend, vector);
    note(CvBackendKind::ScalarSpecialized, width - vector);
}

struct Variance<'a> {
    luma: RowLuma<'a>,
    mean: &'a mut [f32],
    variance: &'a mut [f32],
    dst: &'a mut [u8],
    params: VarianceUpdateParams,
}

struct VarianceModel<'a> {
    mean: &'a mut [f32],
    variance: &'a mut [f32],
    params: VarianceUpdateParams,
}

impl ModelLanes for VarianceModel<'_> {
    #[inline(always)]
    fn lanes<V: U8x>(&mut self, x: usize, current: F32Of<V>) -> I32Of<V> {
        let splat = F32Of::<V>::splat;
        let params = self.params;
        let zero = splat(0.0);
        let mean = F32Of::<V>::load(&self.mean[x..]);
        let variance = F32Of::<V>::load(&self.variance[x..]);
        let diff = current.sub(mean);
        let sigma_gate = splat(params.sigma_threshold).mul(variance.max(zero).sqrt());
        let changed = diff
            .abs()
            .gt_mask(splat(params.absolute_threshold).max(sigma_gate));
        let mean = mean.add(splat(params.alpha).mul(diff));
        let updated_diff = current.sub(mean);
        let variance = variance
            .add(splat(params.variance_alpha).mul(updated_diff.mul(updated_diff).sub(variance)))
            .max(zero);
        mean.store(&mut self.mean[x..]);
        variance.store(&mut self.variance[x..]);
        mask_byte::<V>(changed)
    }

    fn width(&self) -> usize {
        self.mean.len().min(self.variance.len())
    }
}

impl U8Kernel for Variance<'_> {
    /// Pixels written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(self) -> usize {
        let mut model = VarianceModel {
            mean: self.mean,
            variance: self.variance,
            params: self.params,
        };
        run_rows::<V, _>(&mut model, self.luma, self.dst)
    }
}

/// Updates `mean` and `variance` toward the row luma and marks changed
/// pixels in `dst`.
pub(super) fn update_variance_row(
    luma: RowLuma<'_>,
    mean: &mut [f32],
    variance: &mut [f32],
    dst: &mut [u8],
    params: VarianceUpdateParams,
) {
    let width = mean.len().min(variance.len()).min(dst.len());
    let (vector, backend) = dispatch(Variance {
        luma,
        mean,
        variance,
        dst,
        params,
    });
    note(backend, vector);
    note(CvBackendKind::ScalarSpecialized, width - vector);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn average_pixel(current: f32, background: &mut f32, alpha: f32, threshold: f32) -> u8 {
        let mut dst = 0;
        update_average_pixel(current, background, &mut dst, alpha, threshold);
        dst
    }

    fn variance_pixel(
        current: f32,
        mean: &mut f32,
        variance: &mut f32,
        params: VarianceUpdateParams,
    ) -> u8 {
        let mut dst = 0;
        update_variance_pixel(current, mean, variance, &mut dst, params);
        dst
    }

    fn luma(width: usize, frame: usize) -> Vec<u8> {
        (0..width)
            .map(|x| match (x * 5 + frame * 3) % 7 {
                0 => 0,
                1 => 255,
                2 => 16,
                _ => (x * 37 + frame * 91) as u8,
            })
            .collect()
    }

    fn bits(values: &[f32]) -> Vec<u32> {
        values.iter().map(|value| value.to_bits()).collect()
    }

    #[test]
    fn model_rows_match_the_scalar_updates_bit_for_bit() {
        let configs = [
            (0.05, 16.0, 0.05, 3.0),
            (1.0, 0.0, 1.0, 0.0),
            (0.0, 255.0, 0.0, 1.5),
            (0.3, 4.0, 0.7, 2.0),
        ];
        for width in (0..70).chain([257, 1000]) {
            for (alpha, threshold, variance_alpha, sigma) in configs {
                let params = VarianceUpdateParams {
                    alpha,
                    variance_alpha,
                    absolute_threshold: threshold,
                    sigma_threshold: sigma,
                };
                let first = luma(width, 0);
                let mut model: Vec<f32> = first.iter().map(|&v| f32::from(v)).collect();
                let (mut expected_model, mut mean, mut expected_mean) =
                    (model.clone(), model.clone(), model.clone());
                let mut variance = vec![25.0f32; width];
                let mut expected_variance = variance.clone();
                for frame in 1..6 {
                    let values = luma(width, frame);
                    let mut dst = vec![7u8; width];
                    update_average_row(
                        RowLuma::Source(&values),
                        &mut model,
                        &mut dst,
                        alpha,
                        threshold,
                    );
                    let expected: Vec<u8> = values
                        .iter()
                        .zip(&mut expected_model)
                        .map(|(&v, bg)| average_pixel(f32::from(v), bg, alpha, threshold))
                        .collect();
                    assert_eq!(dst, expected, "average {width} {alpha}");
                    assert_eq!(bits(&model), bits(&expected_model));

                    // The in-place form reads the luma from the destination.
                    let mut dst = values.clone();
                    update_variance_row(
                        RowLuma::InDestination,
                        &mut mean,
                        &mut variance,
                        &mut dst,
                        params,
                    );
                    let expected: Vec<u8> = values
                        .iter()
                        .zip(expected_mean.iter_mut().zip(&mut expected_variance))
                        .map(|(&v, (m, var))| variance_pixel(f32::from(v), m, var, params))
                        .collect();
                    assert_eq!(dst, expected, "variance {width} {alpha}");
                    assert_eq!(bits(&mean), bits(&expected_mean));
                    assert_eq!(bits(&variance), bits(&expected_variance));
                }
            }
        }
    }
}
