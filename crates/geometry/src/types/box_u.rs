use super::PointI;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HalfOpenBoxU {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

#[derive(Debug)]
pub struct HalfOpenBoxCoverageArgs<'a> {
    pub boxes: &'a [HalfOpenBoxU],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HalfOpenBoxCoverageConfig {
    pub pad: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HalfOpenBoxCoverageReport {
    pub summed_area_x1000: usize,
    pub union_area_x1000: usize,
    pub covers_full_frame: bool,
    pub clamped_boxes: usize,
}

#[derive(Debug)]
pub struct HalfOpenBoxCoverageGateArgs<'a> {
    pub boxes: &'a [HalfOpenBoxU],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HalfOpenBoxCoverageGateConfig {
    pub pad: usize,
    pub max_area_x1000: usize,
    pub use_union_area: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HalfOpenBoxCoverageGateReport {
    pub coverage: HalfOpenBoxCoverageReport,
    pub selected_area_x1000: usize,
    pub should_use_full_frame: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HalfOpenBoxCoverageScratch {
    boxes: Vec<HalfOpenBoxU>,
    y_edges: Vec<usize>,
    intervals: Vec<(usize, usize)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HalfOpenBoxCoverageGateScratch {
    coverage: HalfOpenBoxCoverageScratch,
}

pub struct HalfOpenBoxCoverageCalculator {
    config: HalfOpenBoxCoverageConfig,
}

pub struct HalfOpenBoxCoverageGate {
    config: HalfOpenBoxCoverageGateConfig,
}

#[derive(Clone, Copy, Debug)]
pub struct PointQuadBoundingBoxArgs {
    pub corners: [PointI; 4],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointQuadBoundingBoxConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointQuadBoundingBoxReport {
    pub bounds: HalfOpenBoxU,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PointQuadBoundingBoxScratch;

pub struct PointQuadBoundingBoxFinder {
    config: PointQuadBoundingBoxConfig,
}

impl HalfOpenBoxU {
    pub fn new(x0: usize, y0: usize, x1: usize, y1: usize) -> Option<Self> {
        (x1 > x0 && y1 > y0).then_some(Self { x0, y0, x1, y1 })
    }

    pub fn clamp_with_pad(
        x0: usize,
        y0: usize,
        x1: usize,
        y1: usize,
        width: usize,
        height: usize,
        pad: usize,
    ) -> Option<Self> {
        Self::new(
            x0.saturating_sub(pad),
            y0.saturating_sub(pad),
            x1.saturating_add(pad).min(width),
            y1.saturating_add(pad).min(height),
        )
    }

    pub fn area(self) -> usize {
        self.x1.saturating_sub(self.x0) * self.y1.saturating_sub(self.y0)
    }

    pub fn clamp_to_frame(self, width: usize, height: usize) -> Self {
        Self {
            x0: self.x0.min(width),
            y0: self.y0.min(height),
            x1: self.x1.min(width),
            y1: self.y1.min(height),
        }
    }

    pub fn frame_clamped_area(self, width: usize, height: usize) -> usize {
        self.clamp_to_frame(width, height).area()
    }

    pub fn intersection(self, other: Self) -> Option<Self> {
        Self::new(
            self.x0.max(other.x0),
            self.y0.max(other.y0),
            self.x1.min(other.x1),
            self.y1.min(other.y1),
        )
    }

    pub fn intersection_area(self, other: Self) -> usize {
        self.intersection(other).map_or(0, Self::area)
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }

    pub fn x1_with_gap(self, gap: usize) -> usize {
        self.x1.saturating_add(gap)
    }

    pub fn y1_with_gap(self, gap: usize) -> usize {
        self.y1.saturating_add(gap)
    }

    pub fn overlaps_with_gap(self, other: Self, gap: usize) -> bool {
        self.x1_with_gap(gap) >= other.x0
            && other.x1_with_gap(gap) >= self.x0
            && self.y1_with_gap(gap) >= other.y0
            && other.y1_with_gap(gap) >= self.y0
    }
}

impl PointQuadBoundingBoxFinder {
    pub fn new(config: PointQuadBoundingBoxConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> PointQuadBoundingBoxConfig {
        self.config
    }

    pub fn find(
        &self,
        args: PointQuadBoundingBoxArgs,
        _scratch: &mut PointQuadBoundingBoxScratch,
    ) -> PointQuadBoundingBoxReport {
        PointQuadBoundingBoxReport {
            bounds: point_quad_bounding_box(args.corners, args.frame_width, args.frame_height),
        }
    }
}

pub fn point_quad_bounding_box(
    corners: [PointI; 4],
    frame_width: usize,
    frame_height: usize,
) -> HalfOpenBoxU {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for point in corners {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }

    HalfOpenBoxU {
        x0: (min_x.max(0) as usize).min(frame_width),
        y0: (min_y.max(0) as usize).min(frame_height),
        x1: (max_x.max(0) as usize).saturating_add(1).min(frame_width),
        y1: (max_y.max(0) as usize).saturating_add(1).min(frame_height),
    }
}

pub fn half_open_boxes_cover_full_frame(
    boxes: &[HalfOpenBoxU],
    width: usize,
    height: usize,
) -> bool {
    boxes.len() == 1
        && boxes[0].x0 == 0
        && boxes[0].y0 == 0
        && boxes[0].x1 >= width
        && boxes[0].y1 >= height
}

impl HalfOpenBoxCoverageCalculator {
    pub fn new(config: HalfOpenBoxCoverageConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxCoverageConfig {
        self.config
    }

    pub fn calculate(
        &self,
        args: HalfOpenBoxCoverageArgs<'_>,
        scratch: &mut HalfOpenBoxCoverageScratch,
    ) -> HalfOpenBoxCoverageReport {
        let frame_area = args.width.saturating_mul(args.height).max(1);
        scratch.boxes.clear();
        scratch.y_edges.clear();
        scratch.intervals.clear();

        let covers_full_frame =
            half_open_boxes_cover_full_frame(args.boxes, args.width, args.height);

        if args.boxes.is_empty() || args.width == 0 || args.height == 0 {
            return HalfOpenBoxCoverageReport {
                covers_full_frame,
                ..HalfOpenBoxCoverageReport::default()
            };
        }

        let mut summed_area = 0usize;
        for b in args.boxes.iter().copied() {
            if let Some(clamped) = HalfOpenBoxU::clamp_with_pad(
                b.x0,
                b.y0,
                b.x1,
                b.y1,
                args.width,
                args.height,
                self.config.pad,
            ) {
                summed_area = summed_area.saturating_add(clamped.area());
                scratch.boxes.push(clamped);
                scratch.y_edges.push(clamped.y0);
                scratch.y_edges.push(clamped.y1);
            }
        }

        let union_area = union_area(&scratch.boxes, &mut scratch.y_edges, &mut scratch.intervals);

        HalfOpenBoxCoverageReport {
            summed_area_x1000: summed_area.saturating_mul(1000) / frame_area,
            union_area_x1000: union_area.saturating_mul(1000) / frame_area,
            covers_full_frame,
            clamped_boxes: scratch.boxes.len(),
        }
    }
}

impl HalfOpenBoxCoverageGate {
    pub fn new(config: HalfOpenBoxCoverageGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxCoverageGateConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: HalfOpenBoxCoverageGateArgs<'_>,
        scratch: &mut HalfOpenBoxCoverageGateScratch,
    ) -> HalfOpenBoxCoverageGateReport {
        let coverage = HalfOpenBoxCoverageCalculator::new(HalfOpenBoxCoverageConfig {
            pad: self.config.pad,
        })
        .calculate(
            HalfOpenBoxCoverageArgs {
                boxes: args.boxes,
                width: args.width,
                height: args.height,
            },
            &mut scratch.coverage,
        );
        let selected_area_x1000 = if self.config.use_union_area {
            coverage.union_area_x1000
        } else {
            coverage.summed_area_x1000
        };

        HalfOpenBoxCoverageGateReport {
            coverage,
            selected_area_x1000,
            should_use_full_frame: coverage.covers_full_frame
                || selected_area_x1000 >= self.config.max_area_x1000,
        }
    }
}

impl Default for HalfOpenBoxCoverageGate {
    fn default() -> Self {
        Self::new(HalfOpenBoxCoverageGateConfig::default())
    }
}

pub type HalfOpenBoxCoverageGateCleanArgs<'a> = HalfOpenBoxCoverageGateArgs<'a>;
pub type HalfOpenBoxCoverageGateCleanConfig = HalfOpenBoxCoverageGateConfig;
pub type HalfOpenBoxCoverageGateCleanReport = HalfOpenBoxCoverageGateReport;
pub type HalfOpenBoxCoverageGateCleanScratch = HalfOpenBoxCoverageGateScratch;

pub struct HalfOpenBoxCoverageGateCleaner {
    config: HalfOpenBoxCoverageGateCleanConfig,
}

impl HalfOpenBoxCoverageGateCleaner {
    pub fn new(config: HalfOpenBoxCoverageGateCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxCoverageGateCleanConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: HalfOpenBoxCoverageGateCleanArgs<'_>,
        scratch: &mut HalfOpenBoxCoverageGateCleanScratch,
    ) -> HalfOpenBoxCoverageGateCleanReport {
        HalfOpenBoxCoverageGate::new(self.config).evaluate(args, scratch)
    }
}

impl Default for HalfOpenBoxCoverageGateCleaner {
    fn default() -> Self {
        Self::new(HalfOpenBoxCoverageGateCleanConfig::default())
    }
}

fn union_area(
    boxes: &[HalfOpenBoxU],
    y_edges: &mut Vec<usize>,
    intervals: &mut Vec<(usize, usize)>,
) -> usize {
    if boxes.is_empty() {
        return 0;
    }
    y_edges.sort_unstable();
    y_edges.dedup();

    let mut area = 0usize;
    for band in y_edges.windows(2) {
        let y0 = band[0];
        let y1 = band[1];
        if y0 >= y1 {
            continue;
        }
        intervals.clear();
        for b in boxes.iter().copied() {
            if b.y0 < y1 && b.y1 > y0 {
                intervals.push((b.x0, b.x1));
            }
        }
        if intervals.is_empty() {
            continue;
        }
        intervals.sort_unstable_by_key(|interval| interval.0);

        let mut merged_x0 = intervals[0].0;
        let mut merged_x1 = intervals[0].1;
        let mut width_sum = 0usize;
        for (x0, x1) in intervals.iter().copied().skip(1) {
            if x0 <= merged_x1 {
                merged_x1 = merged_x1.max(x1);
            } else {
                width_sum = width_sum.saturating_add(merged_x1.saturating_sub(merged_x0));
                merged_x0 = x0;
                merged_x1 = x1;
            }
        }
        width_sum = width_sum.saturating_add(merged_x1.saturating_sub(merged_x0));
        area = area.saturating_add(width_sum.saturating_mul(y1 - y0));
    }
    area
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_with_padding_and_rejects_empty_boxes() {
        assert_eq!(
            HalfOpenBoxU::clamp_with_pad(4, 5, 8, 9, 10, 10, 2),
            Some(HalfOpenBoxU {
                x0: 2,
                y0: 3,
                x1: 10,
                y1: 10,
            })
        );
        assert_eq!(HalfOpenBoxU::clamp_with_pad(8, 8, 8, 9, 10, 10, 0), None);
    }

    #[test]
    fn computes_area_intersection_and_union() {
        let a = HalfOpenBoxU::new(1, 2, 6, 8).unwrap();
        let b = HalfOpenBoxU::new(4, 0, 9, 5).unwrap();

        assert_eq!(a.area(), 30);
        assert_eq!(a.intersection_area(b), 6);
        assert_eq!(
            a.union(b),
            HalfOpenBoxU {
                x0: 1,
                y0: 0,
                x1: 9,
                y1: 8,
            }
        );
    }

    #[test]
    fn clamps_box_to_frame_and_computes_clamped_area() {
        let b = HalfOpenBoxU {
            x0: 8,
            y0: 3,
            x1: 14,
            y1: 9,
        };

        assert_eq!(
            b.clamp_to_frame(10, 7),
            HalfOpenBoxU {
                x0: 8,
                y0: 3,
                x1: 10,
                y1: 7,
            }
        );
        assert_eq!(b.frame_clamped_area(10, 7), 8);
    }

    #[test]
    fn frame_clamped_area_is_zero_when_box_is_outside_frame() {
        let b = HalfOpenBoxU {
            x0: 12,
            y0: 3,
            x1: 20,
            y1: 8,
        };

        assert_eq!(
            b.clamp_to_frame(10, 7),
            HalfOpenBoxU {
                x0: 10,
                y0: 3,
                x1: 10,
                y1: 7,
            }
        );
        assert_eq!(b.frame_clamped_area(10, 7), 0);
    }

    #[test]
    fn checks_gap_overlap() {
        let a = HalfOpenBoxU::new(0, 0, 4, 4).unwrap();
        let b = HalfOpenBoxU::new(6, 1, 9, 3).unwrap();

        assert!(!a.overlaps_with_gap(b, 1));
        assert!(a.overlaps_with_gap(b, 2));
    }

    #[test]
    fn calculates_sum_and_union_coverage() {
        let boxes = [
            HalfOpenBoxU::new(0, 0, 10, 10).unwrap(),
            HalfOpenBoxU::new(5, 0, 15, 10).unwrap(),
        ];
        let calculator = HalfOpenBoxCoverageCalculator::new(HalfOpenBoxCoverageConfig { pad: 0 });
        let mut scratch = HalfOpenBoxCoverageScratch::default();

        let report = calculator.calculate(
            HalfOpenBoxCoverageArgs {
                boxes: &boxes,
                width: 20,
                height: 10,
            },
            &mut scratch,
        );

        assert_eq!(report.summed_area_x1000, 1000);
        assert_eq!(report.union_area_x1000, 750);
        assert!(!report.covers_full_frame);
        assert_eq!(report.clamped_boxes, 2);
    }

    #[test]
    fn detects_full_frame_before_clamping() {
        let boxes = [HalfOpenBoxU {
            x0: 0,
            y0: 0,
            x1: 12,
            y1: 10,
        }];
        let calculator = HalfOpenBoxCoverageCalculator::new(HalfOpenBoxCoverageConfig { pad: 0 });
        let mut scratch = HalfOpenBoxCoverageScratch::default();

        let report = calculator.calculate(
            HalfOpenBoxCoverageArgs {
                boxes: &boxes,
                width: 10,
                height: 10,
            },
            &mut scratch,
        );

        assert!(report.covers_full_frame);
        assert_eq!(report.union_area_x1000, 1000);
    }

    #[test]
    fn coverage_gate_selects_union_or_summed_area() {
        let boxes = [
            HalfOpenBoxU::new(0, 0, 10, 10).unwrap(),
            HalfOpenBoxU::new(5, 0, 15, 10).unwrap(),
        ];
        let mut scratch = HalfOpenBoxCoverageGateScratch::default();

        let summed_report = HalfOpenBoxCoverageGate::new(HalfOpenBoxCoverageGateConfig {
            pad: 0,
            max_area_x1000: 900,
            use_union_area: false,
        })
        .evaluate(
            HalfOpenBoxCoverageGateArgs {
                boxes: &boxes,
                width: 20,
                height: 10,
            },
            &mut scratch,
        );
        let union_report = HalfOpenBoxCoverageGate::new(HalfOpenBoxCoverageGateConfig {
            pad: 0,
            max_area_x1000: 900,
            use_union_area: true,
        })
        .evaluate(
            HalfOpenBoxCoverageGateArgs {
                boxes: &boxes,
                width: 20,
                height: 10,
            },
            &mut scratch,
        );

        assert_eq!(summed_report.selected_area_x1000, 1000);
        assert!(summed_report.should_use_full_frame);
        assert_eq!(union_report.selected_area_x1000, 750);
        assert!(!union_report.should_use_full_frame);
    }

    #[test]
    fn point_quad_bounding_box_clamps_to_frame() {
        let bounds = point_quad_bounding_box(
            [
                PointI { x: -4, y: 2 },
                PointI { x: 7, y: -3 },
                PointI { x: 12, y: 8 },
                PointI { x: 3, y: 10 },
            ],
            10,
            9,
        );

        assert_eq!(
            bounds,
            HalfOpenBoxU {
                x0: 0,
                y0: 0,
                x1: 10,
                y1: 9,
            }
        );
    }

    #[test]
    fn point_quad_bounding_box_keeps_inclusive_corner_semantics() {
        let mut scratch = PointQuadBoundingBoxScratch;
        let finder = PointQuadBoundingBoxFinder::new(PointQuadBoundingBoxConfig);
        let report = finder.find(
            PointQuadBoundingBoxArgs {
                corners: [
                    PointI { x: 2, y: 4 },
                    PointI { x: 6, y: 5 },
                    PointI { x: 5, y: 8 },
                    PointI { x: 3, y: 7 },
                ],
                frame_width: 20,
                frame_height: 20,
            },
            &mut scratch,
        );

        assert_eq!(
            report.bounds,
            HalfOpenBoxU {
                x0: 2,
                y0: 4,
                x1: 7,
                y1: 9,
            }
        );
    }
}
