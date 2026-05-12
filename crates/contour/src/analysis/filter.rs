use super::baseline::*;
use super::*;

impl ContourFilter {
    pub fn new(config: ContourFilterConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ContourFilterConfig {
        self.config
    }

    pub fn apply(&mut self, contours: &mut Contours) {
        let config = self.config;
        contours
            .items
            .retain(|contour| contour_matches_analysis(config, contour));
    }
}
