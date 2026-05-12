pub(crate) use super::*;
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
