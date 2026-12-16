use super::*;
use crate::find_contours::{mask_foreground_bounds, row_all_nonzero, row_all_zero};
use eidos_core::{
    CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvPathKind, FourCc, cv_path_declaration,
};
use eidos_frame::FrameRoi;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

mod basic;
mod ccomp;
mod edge_rules;
mod external;
mod shapes;
mod workspace;
