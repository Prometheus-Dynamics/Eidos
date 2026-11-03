use crate::types::{CompactComponentRun, ComponentRun, ProvisionalComponent};
use crate::{
    BinaryRun, BitMaskImage, CclBandBoundaryRun, CclBandComponent, CclBandPlan, CclBandRange,
    CompactRunImage, Component, ComponentFeature, ComponentFeatures, ComponentFilterArgs,
    ComponentFilterConfig, ComponentMoments, ComponentNormalizedMoments, ComponentRunSpan,
    Components, ConnectedComponents, ConnectedComponentsAlgorithm, ConnectedComponentsArgs,
    ConnectedComponentsDiagnostics, ConnectedComponentsRoiArgs, Connectivity, EidosResult,
    LabelImage, LabelImageFormat, LabelStorage, RunImage,
};
use core::mem::size_of;
use eidos_core::EidosError;
use eidos_core::time::Instant;
use eidos_frame::{validate_mask_dst, validate_writable};
#[cfg(feature = "rayon")]
use rayon::prelude::*;

macro_rules! selected_next_foreground_run {
    ($row:expr, $x:expr, $width:expr, $next_run:ident) => {{
        #[cfg(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ))
        ))]
        {
            $next_run($row, $x, $width)
        }
        #[cfg(not(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ))
        )))]
        {
            next_foreground_run($row, $x, $width)
        }
    }};
}

macro_rules! increment_ccl_counter {
    ($counter:expr) => {{
        #[cfg(feature = "ccl-run-counters")]
        {
            $counter = $counter.saturating_add(1);
        }
        #[cfg(not(feature = "ccl-run-counters"))]
        {
            let _ = &mut $counter;
        }
    }};
}

macro_rules! add_ccl_counter {
    ($counter:expr, $value:expr) => {{
        #[cfg(feature = "ccl-run-counters")]
        {
            $counter = $counter.saturating_add($value);
        }
        #[cfg(not(feature = "ccl-run-counters"))]
        {
            let _ = (&mut $counter, $value);
        }
    }};
}

mod api;
mod band_collect;
mod bitmask_online;
mod ccl_state;
mod compact_assign;
mod features;
mod flood_fill;
mod foreground;
mod label_union;
#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
mod neon;
mod row_source;
mod run_label;
mod run_online;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

/// Split-facing row whose connected roots must survive local area retirement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitmaskCclRetireBoundary {
    FirstRow,
    LastRow,
}

pub(in crate::components) use bitmask_online::compact_early_retired_bitmask_band_export;
pub(in crate::components) use ccl_state::*;
pub(in crate::components) use compact_assign::*;
pub(in crate::components) use features::{
    PreparedComponentFilter, component_matches_filter, component_stats_match_filter,
};
pub(in crate::components) use foreground::*;
pub(in crate::components) use label_union::*;
pub(in crate::components) use row_source::{
    ComponentRowSource, component_roi_rows, full_mask_rows,
};

impl Default for ConnectedComponents {
    fn default() -> Self {
        Self::new()
    }
}
