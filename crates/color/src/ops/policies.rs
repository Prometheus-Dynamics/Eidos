use super::*;
impl BayerColorPolicy {
    pub fn current() -> [Self; 2] {
        [
            Self::DemosaicBelongsInColor,
            Self::BayerToLumaBelongsInColor,
        ]
    }
}

impl HighBitDepthColorPolicy {
    pub fn current() -> [Self; 2] {
        [
            Self::PreservePrecisionAtBoundaries,
            Self::ExplicitDownconvertRequired,
        ]
    }
}

impl LabConversionPolicy {
    pub fn rgb_to_lab() -> Self {
        Self::AcceptedInColor
    }

    pub fn lab_to_rgb() -> Self {
        Self::AcceptedInColor
    }
}

impl LumaCoefficientPolicy {
    pub fn current() -> Self {
        Self::Rec601Integer
    }

    pub fn supported() -> [Self; 3] {
        [Self::Rec601Integer, Self::Rec709Float, Self::Average]
    }
}

impl ColorAdjustmentBoundaries {
    pub fn current() -> Self {
        Self {
            white_balance_in_color: true,
            gain_offset_in_color: true,
            gamma_in_color: true,
        }
    }
}
