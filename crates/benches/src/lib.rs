pub use eidos_test_fixtures::{FixtureFormat, FixturePattern, FrameFixture};

mod case;
mod fixtures;
pub mod op_metrics;
mod operations;
mod quality;
mod reporting;
mod sampling;
mod scenarios;
mod scratch;
/// Per-stage hardware counters, allocations and analytic bytes (`stage-metrics`).
#[cfg(all(feature = "stage-metrics", target_os = "linux"))]
pub mod stage_metrics;
mod support;
mod types;

pub use fixtures::*;
pub use operations::*;
pub use quality::*;
pub use reporting::*;
pub use sampling::*;
pub use scenarios::*;
pub use scratch::*;
pub use support::*;
pub use types::*;

#[cfg(test)]
mod tests;
