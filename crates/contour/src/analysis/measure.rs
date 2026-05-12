use super::baseline::*;
use super::*;

impl ContourMeasurer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, contours: &Contours) -> &ContourMeasurements {
        self.measurements.items.clear();
        self.measurements
            .items
            .extend(contours.items.iter().map(measure_contour));
        &self.measurements
    }
}
