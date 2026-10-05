#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuadMode {
    None,
    CompactSuzuki,
    CompactSuzukiI16,
    CompactSuzukiFrameBounds,
    RunBoundaryExtrema,
    MaskBoundaryExtrema,
    MaskComponentBoundaryExtrema,
    MaskComponentBoundaryExtremaHullDp,
    FastedgeCellHullDp,
    RoiComponentBoundaryExtrema,
    CleanupComponentBoundaryExtrema,
    ComponentBoundaryExtrema,
    ComponentHullDp,
}

impl QuadMode {
    pub fn parse(value: &str) -> Result<Self, Box<dyn core::error::Error>> {
        match value {
            "none" | "roi-box-only" | "roi_box_only" => Ok(Self::None),
            "compact-suzuki" | "compact_suzuki" => Ok(Self::CompactSuzuki),
            "compact-suzuki-i16" | "compact_suzuki_i16" => Ok(Self::CompactSuzukiI16),
            "compact-suzuki-frame-bounds" | "compact_suzuki_frame_bounds" => {
                Ok(Self::CompactSuzukiFrameBounds)
            }
            "run-boundary-extrema" | "run_boundary_extrema" => Ok(Self::RunBoundaryExtrema),
            "mask-boundary-extrema" | "mask_boundary_extrema" => Ok(Self::MaskBoundaryExtrema),
            "mask-component-boundary-extrema" | "mask_component_boundary_extrema" => {
                Ok(Self::MaskComponentBoundaryExtrema)
            }
            "mask-component-boundary-extrema-hull-dp"
            | "mask_component_boundary_extrema_hull_dp" => {
                Ok(Self::MaskComponentBoundaryExtremaHullDp)
            }
            "fastedge-cell-hull-dp" | "fastedge_cell_hull_dp" => Ok(Self::FastedgeCellHullDp),
            "roi-component-boundary-extrema" | "roi_component_boundary_extrema" => {
                Ok(Self::RoiComponentBoundaryExtrema)
            }
            "cleanup-component-boundary-extrema" | "cleanup_component_boundary_extrema" => {
                Ok(Self::CleanupComponentBoundaryExtrema)
            }
            "component-boundary-extrema" | "component_boundary_extrema" => {
                Ok(Self::ComponentBoundaryExtrema)
            }
            "component-hull-dp" | "component_hull_dp" => Ok(Self::ComponentHullDp),
            _ => Err(
                "--quad-mode must be none, compact-suzuki, compact-suzuki-i16, compact-suzuki-frame-bounds, run-boundary-extrema, mask-boundary-extrema, mask-component-boundary-extrema, mask-component-boundary-extrema-hull-dp, fastedge-cell-hull-dp, roi-component-boundary-extrema, cleanup-component-boundary-extrema, component-boundary-extrema, or component-hull-dp"
                    .into(),
            ),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::CompactSuzuki => "compact_suzuki",
            Self::CompactSuzukiI16 => "compact_suzuki_i16",
            Self::CompactSuzukiFrameBounds => "compact_suzuki_frame_bounds",
            Self::RunBoundaryExtrema => "run_boundary_extrema",
            Self::MaskBoundaryExtrema => "mask_boundary_extrema",
            Self::MaskComponentBoundaryExtrema => "mask_component_boundary_extrema",
            Self::MaskComponentBoundaryExtremaHullDp => "mask_component_boundary_extrema_hull_dp",
            Self::FastedgeCellHullDp => "fastedge_cell_hull_dp",
            Self::RoiComponentBoundaryExtrema => "roi_component_boundary_extrema",
            Self::CleanupComponentBoundaryExtrema => "cleanup_component_boundary_extrema",
            Self::ComponentBoundaryExtrema => "component_boundary_extrema",
            Self::ComponentHullDp => "component_hull_dp",
        }
    }

    pub fn traces_mask(self) -> bool {
        !matches!(self, Self::None)
    }

    pub fn needs_compact_runs(self) -> bool {
        matches!(
            self,
            Self::CompactSuzuki
                | Self::CompactSuzukiI16
                | Self::CompactSuzukiFrameBounds
                | Self::RunBoundaryExtrema
                | Self::MaskComponentBoundaryExtremaHullDp
                | Self::RoiComponentBoundaryExtrema
                | Self::ComponentBoundaryExtrema
                | Self::ComponentHullDp
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dash_and_underscore_modes() {
        assert_eq!(
            QuadMode::parse("compact-suzuki-frame-bounds").unwrap(),
            QuadMode::CompactSuzukiFrameBounds
        );
        assert_eq!(
            QuadMode::parse("mask_component_boundary_extrema_hull_dp").unwrap(),
            QuadMode::MaskComponentBoundaryExtremaHullDp
        );
        assert!(QuadMode::parse("unknown").is_err());
    }

    #[test]
    fn reports_compact_run_dependency() {
        assert!(QuadMode::ComponentHullDp.needs_compact_runs());
        assert!(!QuadMode::FastedgeCellHullDp.needs_compact_runs());
    }

    #[test]
    fn labels_match_existing_profile_names() {
        assert_eq!(
            QuadMode::CleanupComponentBoundaryExtrema.label(),
            "cleanup_component_boundary_extrema"
        );
    }
}
