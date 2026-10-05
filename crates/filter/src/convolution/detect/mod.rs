pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn is_i16_cross_sharpen(config: ConvolutionConfig) -> bool {
    config.divisor == 1
        && config.offset == 0
        && config.normalization == KernelNormalization::None
        && config.kernel == [0, -1, 0, -1, 5, -1, 0, -1, 0]
}

pub(crate) fn is_f32_cross_sharpen(config: &F32KernelConfig) -> bool {
    config.scale == 1.0
        && config.offset == 0.0
        && config.kernel == [0.0, -1.0, 0.0, -1.0, 5.0, -1.0, 0.0, -1.0, 0.0]
}

const MAX_EXACT_F32_INTEGER: i64 = 1_i64 << 24;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct IntegralF32Tap3x3 {
    weight: i32,
    row: u8,
    column: u8,
}

/// A sparse integer representation of an f32 3x3 kernel whose complete
/// accumulation is provably exact in both f32 and i32 arithmetic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IntegralF32Kernel3x3 {
    taps: [IntegralF32Tap3x3; 9],
    tap_count: u8,
    offset: i32,
    emboss: bool,
}

impl IntegralF32Kernel3x3 {
    fn classify(config: &F32KernelConfig) -> Option<Self> {
        if config.border != crate::BorderMode::Clamp
            || config.width != 3
            || config.height != 3
            || config.kernel.len() != 9
            || config.anchor_x != 1
            || config.anchor_y != 1
            || config.scale != 1.0
            || config.offset.fract() != 0.0
            || f64::from(config.offset).abs() > MAX_EXACT_F32_INTEGER as f64
        {
            return None;
        }

        let offset = config.offset as i32;
        let mut taps = [IntegralF32Tap3x3::default(); 9];
        let mut tap_count = 0usize;
        let mut absolute_weight_sum = 0i64;
        for (index, &weight) in config.kernel.iter().enumerate() {
            if weight.fract() != 0.0 || f64::from(weight).abs() > MAX_EXACT_F32_INTEGER as f64 {
                return None;
            }
            let weight = weight as i32;
            absolute_weight_sum = absolute_weight_sum.checked_add(i64::from(weight).abs())?;
            if weight != 0 {
                taps[tap_count] = IntegralF32Tap3x3 {
                    weight,
                    row: (index / 3) as u8,
                    column: (index % 3) as u8,
                };
                tap_count += 1;
            }
        }

        // Every product, every prefix sum in the legacy row-major f32
        // accumulation, and the final offset addition is an integer within
        // f32's contiguous exact-integer range. The i32 evaluator therefore
        // produces the exact same rounded and clamped byte.
        let maximum_accumulation = absolute_weight_sum.checked_mul(255)?;
        let maximum_with_offset = maximum_accumulation.checked_add(i64::from(offset).abs())?;
        if maximum_with_offset > MAX_EXACT_F32_INTEGER {
            return None;
        }

        Some(Self {
            taps,
            tap_count: tap_count as u8,
            offset,
            emboss: config.kernel == [-2.0, -1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 2.0],
        })
    }

    #[inline(always)]
    pub(crate) fn evaluate(&self, mut sample: impl FnMut(usize, usize) -> u8) -> u8 {
        let mut sum = self.offset;
        for tap in &self.taps[..usize::from(self.tap_count)] {
            sum += i32::from(sample(usize::from(tap.row), usize::from(tap.column))) * tap.weight;
        }
        sum.clamp(0, 255) as u8
    }

    #[inline(always)]
    pub(crate) fn emboss_offset(self) -> Option<i32> {
        self.emboss.then_some(self.offset)
    }

    #[cfg(test)]
    pub(crate) fn tap_count(&self) -> usize {
        usize::from(self.tap_count)
    }
}

/// Private execution view built once per facade call. Generic plans retain the
/// frozen f32 evaluator; provably exact integral plans use sparse integer taps.
#[derive(Clone, Copy, Debug)]
pub(crate) struct F32KernelEvaluator<'a> {
    config: &'a F32KernelConfig,
    integral_3x3: Option<IntegralF32Kernel3x3>,
    vector: bool,
}

impl<'a> F32KernelEvaluator<'a> {
    pub(crate) fn new(config: &'a F32KernelConfig) -> Self {
        Self {
            config,
            integral_3x3: IntegralF32Kernel3x3::classify(config),
            vector: super::f32_vector::f32_vector_route(config),
        }
    }

    /// Whether interior columns of native luma run on the vector layer.
    #[inline(always)]
    pub(crate) fn vector(self) -> bool {
        self.vector
    }

    #[inline(always)]
    pub(crate) fn config(self) -> &'a F32KernelConfig {
        self.config
    }

    #[inline(always)]
    pub(crate) fn integral_3x3(self) -> Option<IntegralF32Kernel3x3> {
        self.integral_3x3
    }

    #[inline(always)]
    pub(crate) fn emboss_offset(self) -> Option<i32> {
        self.integral_3x3
            .and_then(IntegralF32Kernel3x3::emboss_offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frozen_f32_evaluate(samples: [u8; 9], config: &F32KernelConfig) -> u8 {
        let mut sum = 0.0f32;
        for (sample, weight) in samples.into_iter().zip(config.kernel.iter().copied()) {
            sum += f32::from(sample) * weight;
        }
        sum.mul_add(config.scale, config.offset)
            .round()
            .clamp(0.0, 255.0) as u8
    }

    fn emboss_config() -> F32KernelConfig {
        F32KernelConfig {
            kernel: vec![-2.0, -1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 2.0],
            width: 3,
            height: 3,
            anchor_x: 1,
            anchor_y: 1,
            scale: 1.0,
            offset: 128.0,
            border: crate::BorderMode::Clamp,
        }
    }

    #[test]
    fn integral_f32_classifier_accepts_sparse_exact_emboss() {
        let config = emboss_config();
        let evaluator = F32KernelEvaluator::new(&config);
        let plan = evaluator.integral_3x3().expect("exact integral plan");
        assert_eq!(plan.tap_count(), 6);
        assert_eq!(plan.emboss_offset(), Some(128));
        assert_eq!(plan.evaluate(|row, column| (row * 3 + column) as u8), 152);
    }

    #[test]
    fn integral_f32_classifier_rejects_any_unproven_case() {
        let mut config = emboss_config();
        config.kernel[2] = 0.5;
        assert!(F32KernelEvaluator::new(&config).integral_3x3().is_none());

        let mut config = emboss_config();
        config.scale = 0.5;
        assert!(F32KernelEvaluator::new(&config).integral_3x3().is_none());

        let mut config = emboss_config();
        config.offset = 128.5;
        assert!(F32KernelEvaluator::new(&config).integral_3x3().is_none());

        let mut config = emboss_config();
        config.border = crate::BorderMode::Reflect101;
        assert!(F32KernelEvaluator::new(&config).integral_3x3().is_none());

        let mut config = emboss_config();
        config.kernel.fill(10_000.0);
        assert!(F32KernelEvaluator::new(&config).integral_3x3().is_none());
    }

    #[test]
    fn sparse_integral_emboss_matches_frozen_f32_for_exhaustive_four_value_neighborhoods() {
        let config = emboss_config();
        let plan = F32KernelEvaluator::new(&config)
            .integral_3x3()
            .expect("exact integral plan");
        let alphabet = [0, 1, 127, 255];
        for encoded in 0usize..4usize.pow(9) {
            let mut code = encoded;
            let mut samples = [0u8; 9];
            for sample in &mut samples {
                *sample = alphabet[code & 3];
                code >>= 2;
            }
            assert_eq!(
                plan.evaluate(|row, column| samples[row * 3 + column]),
                frozen_f32_evaluate(samples, &config),
                "emboss mismatch for encoded neighborhood {encoded}"
            );
        }
    }

    #[test]
    fn exact_integral_plans_match_frozen_f32_for_strong_random_neighborhoods() {
        let configs = [
            emboss_config(),
            F32KernelConfig {
                kernel: vec![3.0, -7.0, 11.0, -13.0, 17.0, -19.0, 23.0, -29.0, 31.0],
                width: 3,
                height: 3,
                anchor_x: 1,
                anchor_y: 1,
                scale: 1.0,
                offset: -4096.0,
                border: crate::BorderMode::Clamp,
            },
            F32KernelConfig {
                kernel: vec![0.0; 9],
                width: 3,
                height: 3,
                anchor_x: 1,
                anchor_y: 1,
                scale: 1.0,
                offset: 255.0,
                border: crate::BorderMode::Clamp,
            },
        ];
        let mut state = 0x43A1_9D27u32;
        for config in configs {
            let plan = F32KernelEvaluator::new(&config)
                .integral_3x3()
                .expect("bounded exact integral plan");
            for _ in 0..100_000 {
                let mut samples = [0u8; 9];
                for sample in &mut samples {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    *sample = (state >> 24) as u8;
                }
                assert_eq!(
                    plan.evaluate(|row, column| samples[row * 3 + column]),
                    frozen_f32_evaluate(samples, &config)
                );
            }
        }
    }
}
