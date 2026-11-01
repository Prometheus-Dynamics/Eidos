//! Running-average and running-variance model updates on the vector layer.
//!
//! The model rows are `f32` in pixel order. Each register of luma widens
//! twice into `f32` quarters, and [`U8x::load_f32_wide`] reads the model
//! slots in that same lane order, so every lane runs the scalar `f32`
//! operations in the scalar order and matches [`update_average_pixel`] and
//! [`update_variance_pixel`] bit for bit.

use super::*;
use eidos_core::CvBackendKind;
use eidos_frame::backend_tally::note;
use eidos_frame::vector::{F32Of, F32x, I16x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};

/// Where a row's luma comes from: native luma in place, the even bytes of a
/// YUYV row, or already copied into the destination row, which the kernels
/// then overwrite in place.
#[derive(Clone, Copy)]
pub(super) enum RowLuma<'a> {
    Source(&'a [u8]),
    Yuyv(&'a [u8]),
    InDestination,
}

/// `f32` quarters of one register, in [`U8x::load_f32_wide`] order.
type Quarters<V> = [[F32Of<V>; 2]; 2];

/// One model update over a register of pixels at `x`: reads the luma
/// quarters and model slots, writes the model back and returns the change
/// marks (`0` or `255`) per quarter.
trait ModelLanes {
    fn lanes<V: U8x>(&mut self, x: usize, current: Quarters<V>) -> [[I32Of<V>; 2]; 2];
    fn width(&self) -> usize;
}

/// The luma register at `x`.
#[inline(always)]
fn load_luma<V: U8x>(luma: RowLuma<'_>, dst: &[u8], x: usize) -> V {
    match luma {
        RowLuma::Source(src) => V::load(&src[x..]),
        RowLuma::Yuyv(src) => V::load2(&src[2 * x..])[0],
        RowLuma::InDestination => V::load(&dst[x..]),
    }
}

/// `value` as `f32` quarters.
#[inline(always)]
fn quarters<V: U8x>(value: V) -> Quarters<V> {
    let [low, high] = value.widen();
    let ([q0, q1], [q2, q3]) = (low.widen(), high.widen());
    [[q0.to_f32(), q1.to_f32()], [q2.to_f32(), q3.to_f32()]]
}

/// Runs `model` over a row whose luma is `luma`, writing the change marks
/// to `dst`. Returns the pixels full registers wrote.
#[inline(always)]
fn run_rows<V: U8x, M: ModelLanes>(model: &mut M, luma: RowLuma<'_>, dst: &mut [u8]) -> usize {
    let width = model.width().min(dst.len());
    let full = width / V::LANES * V::LANES;
    for x in (0..full).step_by(V::LANES) {
        update_block::<V, M>(model, luma, dst, x);
    }
    for x in full..width {
        update_block::<Lane1, M>(model, luma, dst, x);
    }
    full
}

#[inline(always)]
fn update_block<V: U8x, M: ModelLanes>(model: &mut M, luma: RowLuma<'_>, dst: &mut [u8], x: usize) {
    let current = quarters::<V>(load_luma::<V>(luma, dst, x));
    let [[m0, m1], [m2, m3]] = model.lanes::<V>(x, current);
    V::narrow_sat([I16x::narrow_sat([m0, m1]), I16x::narrow_sat([m2, m3])]).store(&mut dst[x..]);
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
    fn lanes<V: U8x>(&mut self, x: usize, current: Quarters<V>) -> [[I32Of<V>; 2]; 2] {
        let (alpha, threshold) = (
            F32Of::<V>::splat(self.alpha),
            F32Of::<V>::splat(self.threshold),
        );
        let mut background = V::load_f32_wide(&self.model[x..]);
        let mut marks = [[I32Of::<V>::splat(0); 2]; 2];
        for half in 0..2 {
            for quarter in 0..2 {
                let old = background[half][quarter];
                let diff = current[half][quarter].sub(old);
                background[half][quarter] = old.add(alpha.mul(diff));
                marks[half][quarter] = mask_byte::<V>(diff.abs().gt_mask(threshold));
            }
        }
        V::store_f32_wide(background, &mut self.model[x..]);
        marks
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
    fn lanes<V: U8x>(&mut self, x: usize, current: Quarters<V>) -> [[I32Of<V>; 2]; 2] {
        let splat = F32Of::<V>::splat;
        let params = self.params;
        let zero = splat(0.0);
        let mut means = V::load_f32_wide(&self.mean[x..]);
        let mut variances = V::load_f32_wide(&self.variance[x..]);
        let mut marks = [[I32Of::<V>::splat(0); 2]; 2];
        for half in 0..2 {
            for quarter in 0..2 {
                let (current, mean, variance) = (
                    current[half][quarter],
                    means[half][quarter],
                    variances[half][quarter],
                );
                let diff = current.sub(mean);
                let sigma_gate = splat(params.sigma_threshold).mul(variance.max(zero).sqrt());
                let changed = diff
                    .abs()
                    .gt_mask(splat(params.absolute_threshold).max(sigma_gate));
                let mean = mean.add(splat(params.alpha).mul(diff));
                let updated_diff = current.sub(mean);
                let variance = variance
                    .add(
                        splat(params.variance_alpha)
                            .mul(updated_diff.mul(updated_diff).sub(variance)),
                    )
                    .max(zero);
                means[half][quarter] = mean;
                variances[half][quarter] = variance;
                marks[half][quarter] = mask_byte::<V>(changed);
            }
        }
        V::store_f32_wide(means, &mut self.mean[x..]);
        V::store_f32_wide(variances, &mut self.variance[x..]);
        marks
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

/// Seeds a model row: `mean` takes the row luma, `variance` (when given)
/// its initial value, and `dst` is cleared.
struct Seed<'a> {
    luma: RowLuma<'a>,
    mean: &'a mut [f32],
    variance: Option<(&'a mut [f32], f32)>,
    dst: &'a mut [u8],
}

impl Seed<'_> {
    #[inline(always)]
    fn block<V: U8x>(&mut self, x: usize) {
        let current = quarters::<V>(load_luma::<V>(self.luma, self.dst, x));
        V::store_f32_wide(current, &mut self.mean[x..]);
        if let Some((variance, initial)) = &mut self.variance {
            let initial = F32Of::<V>::splat(*initial);
            V::store_f32_wide([[initial; 2]; 2], &mut variance[x..]);
        }
        V::splat(0).store(&mut self.dst[x..]);
    }
}

impl U8Kernel for Seed<'_> {
    /// Pixels written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let width = self.mean.len().min(self.dst.len());
        let full = width / V::LANES * V::LANES;
        for x in (0..full).step_by(V::LANES) {
            self.block::<V>(x);
        }
        for x in full..width {
            self.block::<Lane1>(x);
        }
        full
    }
}

/// Seeds `mean` (and `variance` with `initial`) from the row luma and
/// clears `dst`.
pub(super) fn seed_row(
    luma: RowLuma<'_>,
    mean: &mut [f32],
    variance: Option<(&mut [f32], f32)>,
    dst: &mut [u8],
) {
    let width = mean.len().min(dst.len());
    let (vector, backend) = dispatch(Seed {
        luma,
        mean,
        variance,
        dst,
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

    /// `values` as a YUYV row with chroma bytes that differ from the luma.
    fn yuyv(values: &[u8]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|&value| [value, value ^ 0x5A])
            .collect()
    }

    fn bits(values: &[f32]) -> Vec<u32> {
        values.iter().map(|value| value.to_bits()).collect()
    }

    #[test]
    fn seeded_rows_hold_the_luma_and_clear_the_marks() {
        for width in (0..70).chain([257, 1000]) {
            let values = luma(width, 2);
            let packed = yuyv(&values);
            let expected: Vec<f32> = values.iter().map(|&v| f32::from(v)).collect();
            for source in [
                RowLuma::Source(&values),
                RowLuma::Yuyv(&packed),
                RowLuma::InDestination,
            ] {
                let (mut mean, mut variance) = (vec![-1.0f32; width], vec![-1.0f32; width]);
                let mut dst = values.clone();
                seed_row(source, &mut mean, Some((&mut variance, 12.5)), &mut dst);
                assert_eq!(bits(&mean), bits(&expected), "seed {width}");
                assert!(variance.iter().all(|&v| v == 12.5));
                assert!(dst.iter().all(|&v| v == 0));
                let mut dst = values.clone();
                seed_row(source, &mut mean, None, &mut dst);
                assert_eq!(bits(&mean), bits(&expected), "seed {width}");
            }
        }
    }

    #[test]
    fn model_rows_match_the_scalar_updates_bit_for_bit() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.motion.running_average_background",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.motion.running_average_background",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.motion.running_average_background",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.motion.running_average_background",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.motion.running_average_background",
                    daedalus_accel::Backend::X86Sse2,
                ),
                (
                    "eidos.motion.running_variance_background",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.motion.running_variance_background",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.motion.running_variance_background",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.motion.running_variance_background",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.motion.running_variance_background",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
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
                        let (mut yuyv_model, mut yuyv_mean) = (model.clone(), model.clone());
                        let mut variance = vec![25.0f32; width];
                        let (mut expected_variance, mut yuyv_variance) =
                            (variance.clone(), variance.clone());
                        for frame in 1..6 {
                            let values = luma(width, frame);
                            let packed = yuyv(&values);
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
                            let mut dst = vec![7u8; width];
                            update_average_row(
                                RowLuma::Yuyv(&packed),
                                &mut yuyv_model,
                                &mut dst,
                                alpha,
                                threshold,
                            );
                            assert_eq!(dst, expected, "yuyv average {width} {alpha}");
                            assert_eq!(bits(&yuyv_model), bits(&expected_model));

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
                            let mut dst = vec![7u8; width];
                            update_variance_row(
                                RowLuma::Yuyv(&packed),
                                &mut yuyv_mean,
                                &mut yuyv_variance,
                                &mut dst,
                                params,
                            );
                            assert_eq!(dst, expected, "yuyv variance {width} {alpha}");
                            assert_eq!(bits(&yuyv_mean), bits(&expected_mean));
                            assert_eq!(bits(&yuyv_variance), bits(&expected_variance));
                        }
                    }
                }
            },
        );
    }
}
