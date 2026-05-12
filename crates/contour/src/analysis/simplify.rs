use super::baseline::*;
use super::*;

impl ContourSimplifier {
    pub fn new(config: SimplifyConfig) -> Self {
        Self {
            config,
            scratch: Vec::new(),
        }
    }

    pub fn config(&self) -> SimplifyConfig {
        self.config
    }

    pub fn apply(&mut self, contours: &mut Contours) {
        for contour in &mut contours.items {
            simplify_contour_in_place(contour, self.config, &mut self.scratch);
        }
    }
}
