use crate::{ComponentNoisePrefilterConfig, ComponentSupportGateMode};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComponentGateMode {
    None,
    NoiseLoose,
    NoiseMid,
    NoiseStrict,
    SupportLoose,
    SupportMid,
}

impl ComponentGateMode {
    pub fn parse(value: &str) -> Result<Self, Box<dyn core::error::Error>> {
        match value {
            "none" => Ok(Self::None),
            "noise-loose" | "noise_loose" => Ok(Self::NoiseLoose),
            "noise-mid" | "noise_mid" => Ok(Self::NoiseMid),
            "noise-strict" | "noise_strict" => Ok(Self::NoiseStrict),
            "support-loose" | "support_loose" => Ok(Self::SupportLoose),
            "support-mid" | "support_mid" => Ok(Self::SupportMid),
            _ => Err(
                "--component-gate-mode must be none, noise-loose, noise-mid, noise-strict, support-loose, or support-mid"
                    .into(),
            ),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::NoiseLoose => "noise_loose",
            Self::NoiseMid => "noise_mid",
            Self::NoiseStrict => "noise_strict",
            Self::SupportLoose => "support_loose",
            Self::SupportMid => "support_mid",
        }
    }

    pub fn prefilter_config(self) -> Option<ComponentNoisePrefilterConfig> {
        match self {
            Self::None => None,
            Self::NoiseLoose => Some(ComponentNoisePrefilterConfig {
                low_density_area: 4096,
                min_density_x1000: 250,
                aspect_area: 1536,
                max_aspect_x100: 1000,
            }),
            Self::NoiseMid | Self::SupportLoose => Some(ComponentNoisePrefilterConfig {
                low_density_area: 4096,
                min_density_x1000: 300,
                aspect_area: 1536,
                max_aspect_x100: 850,
            }),
            Self::NoiseStrict | Self::SupportMid => Some(ComponentNoisePrefilterConfig {
                low_density_area: 4096,
                min_density_x1000: 350,
                aspect_area: 1024,
                max_aspect_x100: 700,
            }),
        }
    }

    pub fn uses_support_gate(self) -> bool {
        matches!(self, Self::SupportLoose | Self::SupportMid)
    }

    pub fn support_gate_mode(self) -> ComponentSupportGateMode {
        match self {
            Self::SupportLoose => ComponentSupportGateMode::Loose,
            Self::SupportMid => ComponentSupportGateMode::Mid,
            _ => ComponentSupportGateMode::Disabled,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_noise_and_support_modes() {
        assert_eq!(
            ComponentGateMode::parse("noise-mid").unwrap(),
            ComponentGateMode::NoiseMid
        );
        assert_eq!(
            ComponentGateMode::parse("support_mid").unwrap(),
            ComponentGateMode::SupportMid
        );
        assert!(ComponentGateMode::parse("wat").is_err());
    }

    #[test]
    fn support_modes_map_to_support_gate() {
        assert_eq!(
            ComponentGateMode::SupportLoose.support_gate_mode(),
            ComponentSupportGateMode::Loose
        );
        assert_eq!(
            ComponentGateMode::NoiseStrict.support_gate_mode(),
            ComponentSupportGateMode::Disabled
        );
    }

    #[test]
    fn noise_modes_map_to_prefilter_configs() {
        let config = ComponentGateMode::NoiseStrict
            .prefilter_config()
            .expect("noise mode has prefilter config");
        assert_eq!(config.min_density_x1000, 350);
        assert_eq!(config.max_aspect_x100, 700);
    }
}
