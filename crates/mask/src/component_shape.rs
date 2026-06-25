#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentShapeStats {
    pub area: usize,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentShapeKeepConfig {
    pub min_keep_area: usize,
    pub low_density_area: usize,
    pub strict_density_x1000: usize,
    pub skinny_aspect_x100: usize,
    pub aspect_min_area: usize,
    pub shape_density_x1000: usize,
    pub shape_aspect_x100: usize,
    pub shape_max_box_area: usize,
    pub shape_min_side: usize,
    pub shape_min_max_side: usize,
}

pub type ComponentShapeKeepCleanConfig = ComponentShapeKeepConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentShapeKeepReport {
    pub keep: bool,
    pub density_x1000: usize,
    pub box_area: usize,
    pub min_side: usize,
    pub max_side: usize,
}

pub struct ComponentShapeKeeper {
    config: ComponentShapeKeepConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentNoisePrefilterConfig {
    pub low_density_area: usize,
    pub min_density_x1000: usize,
    pub aspect_area: usize,
    pub max_aspect_x100: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentNoisePrefilterArgs {
    pub area: usize,
    pub bbox_area: usize,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentNoisePrefilterReport {
    pub passes: bool,
    pub density_x1000: usize,
    pub min_side: usize,
    pub max_side: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentNoisePrefilterScratch;

pub struct ComponentNoisePrefilter {
    config: ComponentNoisePrefilterConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComponentSupportGateMode {
    #[default]
    Disabled,
    Loose,
    Mid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentSupportGateConfig {
    pub mode: ComponentSupportGateMode,
    pub min_area: usize,
    pub min_density_x1000: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentSupportGateArgs {
    pub area: usize,
    pub bbox_area: usize,
    pub support_bits: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentSupportGateReport {
    pub passes: bool,
    pub density_x1000: usize,
    pub side_count: u32,
    pub corner_count: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentSupportGateScratch;

pub struct ComponentSupportGate {
    config: ComponentSupportGateConfig,
}

pub type ComponentSupportGateCleanArgs = ComponentSupportGateArgs;
pub type ComponentSupportGateCleanConfig = ComponentSupportGateConfig;
pub type ComponentSupportGateCleanReport = ComponentSupportGateReport;
pub type ComponentSupportGateCleanScratch = ComponentSupportGateScratch;

pub struct ComponentSupportGateCleaner {
    config: ComponentSupportGateCleanConfig,
}

impl ComponentShapeKeeper {
    pub fn new(config: ComponentShapeKeepConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentShapeKeepConfig {
        self.config
    }

    pub fn apply(&self, stats: ComponentShapeStats) -> ComponentShapeKeepReport {
        let box_width = stats.x1.saturating_sub(stats.x0).max(1);
        let box_height = stats.y1.saturating_sub(stats.y0).max(1);
        let box_area = box_width.saturating_mul(box_height).max(1);
        let max_side = box_width.max(box_height);
        let min_side = box_width.min(box_height).max(1);
        let density_x1000 = stats.area.saturating_mul(1000) / box_area;

        let keep = self.keep_with_geometry(stats.area, box_area, density_x1000, min_side, max_side);
        ComponentShapeKeepReport {
            keep,
            density_x1000,
            box_area,
            min_side,
            max_side,
        }
    }

    fn keep_with_geometry(
        &self,
        area: usize,
        box_area: usize,
        density_x1000: usize,
        min_side: usize,
        max_side: usize,
    ) -> bool {
        if area < self.config.min_keep_area {
            return false;
        }

        if area >= self.config.aspect_min_area
            && max_side.saturating_mul(100)
                > min_side.saturating_mul(self.config.skinny_aspect_x100)
        {
            return false;
        }

        if area >= self.config.low_density_area && density_x1000 < self.config.strict_density_x1000
        {
            return density_x1000 >= self.config.shape_density_x1000
                && max_side.saturating_mul(100)
                    <= min_side.saturating_mul(self.config.shape_aspect_x100)
                && box_area <= self.config.shape_max_box_area
                && min_side >= self.config.shape_min_side
                && max_side >= self.config.shape_min_max_side;
        }

        true
    }
}

impl ComponentNoisePrefilter {
    pub fn new(config: ComponentNoisePrefilterConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentNoisePrefilterConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentNoisePrefilterArgs,
        _scratch: &mut ComponentNoisePrefilterScratch,
    ) -> ComponentNoisePrefilterReport {
        if args.bbox_area == 0 || args.area == 0 {
            return ComponentNoisePrefilterReport {
                passes: false,
                ..ComponentNoisePrefilterReport::default()
            };
        }

        let max_side = args.width.max(args.height).max(1);
        let min_side = args.width.min(args.height).max(1);
        let density_x1000 = args.area.saturating_mul(1000) / args.bbox_area.max(1);
        let mut passes = true;

        if args.area >= self.config.aspect_area
            && max_side.saturating_mul(100) > min_side.saturating_mul(self.config.max_aspect_x100)
        {
            passes = false;
        }
        if args.area >= self.config.low_density_area
            && density_x1000 < self.config.min_density_x1000
        {
            passes = false;
        }

        ComponentNoisePrefilterReport {
            passes,
            density_x1000,
            min_side,
            max_side,
        }
    }
}

impl ComponentSupportGate {
    pub fn new(config: ComponentSupportGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentSupportGateConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentSupportGateArgs,
        _scratch: &mut ComponentSupportGateScratch,
    ) -> ComponentSupportGateReport {
        if matches!(self.config.mode, ComponentSupportGateMode::Disabled) || args.bbox_area == 0 {
            return ComponentSupportGateReport {
                passes: true,
                ..ComponentSupportGateReport::default()
            };
        }

        let density_x1000 = args.area.saturating_mul(1000) / args.bbox_area.max(1);
        if args.area < self.config.min_area || density_x1000 >= self.config.min_density_x1000 {
            return ComponentSupportGateReport {
                passes: true,
                density_x1000,
                ..ComponentSupportGateReport::default()
            };
        }

        let side_count = (args.support_bits & 0x0f).count_ones();
        let corner_count = (args.support_bits >> 4).count_ones();
        let passes = match self.config.mode {
            ComponentSupportGateMode::Disabled => true,
            ComponentSupportGateMode::Loose => side_count >= 2 && corner_count >= 1,
            ComponentSupportGateMode::Mid => side_count >= 3 && corner_count >= 2,
        };

        ComponentSupportGateReport {
            passes,
            density_x1000,
            side_count,
            corner_count,
        }
    }
}

impl Default for ComponentSupportGate {
    fn default() -> Self {
        Self::new(ComponentSupportGateConfig {
            mode: ComponentSupportGateMode::Disabled,
            min_area: 4096,
            min_density_x1000: 450,
        })
    }
}

impl ComponentSupportGateCleaner {
    pub fn new(config: ComponentSupportGateCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentSupportGateCleanConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentSupportGateCleanArgs,
        scratch: &mut ComponentSupportGateCleanScratch,
    ) -> ComponentSupportGateCleanReport {
        ComponentSupportGate::new(self.config).apply(args, scratch)
    }
}

impl Default for ComponentSupportGateCleaner {
    fn default() -> Self {
        Self::new(ComponentSupportGateCleanConfig {
            mode: ComponentSupportGateMode::Disabled,
            min_area: 4096,
            min_density_x1000: 450,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ComponentShapeKeepConfig {
        ComponentShapeKeepConfig {
            min_keep_area: 8,
            low_density_area: 100,
            strict_density_x1000: 350,
            skinny_aspect_x100: 700,
            aspect_min_area: 32,
            shape_density_x1000: 250,
            shape_aspect_x100: 300,
            shape_max_box_area: 2_000,
            shape_min_side: 8,
            shape_min_max_side: 12,
        }
    }

    #[test]
    fn rejects_small_components() {
        let report = ComponentShapeKeeper::new(config()).apply(ComponentShapeStats {
            area: 7,
            x0: 0,
            y0: 0,
            x1: 3,
            y1: 3,
        });

        assert!(!report.keep);
    }

    #[test]
    fn rejects_skinny_large_components() {
        let report = ComponentShapeKeeper::new(config()).apply(ComponentShapeStats {
            area: 40,
            x0: 0,
            y0: 0,
            x1: 80,
            y1: 2,
        });

        assert!(!report.keep);
    }

    #[test]
    fn allows_shape_like_low_density_components() {
        let report = ComponentShapeKeeper::new(config()).apply(ComponentShapeStats {
            area: 40,
            x0: 0,
            y0: 0,
            x1: 12,
            y1: 12,
        });

        assert!(report.keep);
        assert_eq!(report.density_x1000, 277);
    }

    #[test]
    fn noise_prefilter_rejects_sparse_large_component() {
        let mut scratch = ComponentNoisePrefilterScratch;
        let report = ComponentNoisePrefilter::new(ComponentNoisePrefilterConfig {
            low_density_area: 4096,
            min_density_x1000: 300,
            aspect_area: 1536,
            max_aspect_x100: 850,
        })
        .apply(
            ComponentNoisePrefilterArgs {
                area: 4096,
                bbox_area: 20_000,
                width: 200,
                height: 100,
            },
            &mut scratch,
        );

        assert!(!report.passes);
        assert_eq!(report.density_x1000, 204);
    }

    #[test]
    fn support_gate_requires_side_and_corner_support_for_sparse_large_component() {
        let mut scratch = ComponentSupportGateScratch;
        let gate = ComponentSupportGate::new(ComponentSupportGateConfig {
            mode: ComponentSupportGateMode::Mid,
            min_area: 4096,
            min_density_x1000: 450,
        });

        let rejected = gate.apply(
            ComponentSupportGateArgs {
                area: 4096,
                bbox_area: 20_000,
                support_bits: 0b0001_0111,
            },
            &mut scratch,
        );
        assert!(!rejected.passes);

        let accepted = gate.apply(
            ComponentSupportGateArgs {
                area: 4096,
                bbox_area: 20_000,
                support_bits: 0b0011_0111,
            },
            &mut scratch,
        );
        assert!(accepted.passes);
    }
}
