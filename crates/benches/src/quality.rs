use crate::{BenchFrameSize, BenchInputFixture, FixtureFormat, deterministic_frame_fixture};
use eidos_core::{EidosResult, LumaFrame};
use eidos_filter::{Clahe, Clahe64, ClaheConfig, LumaInPlaceArgs};
use eidos_test_fixtures::{
    binary_region_metrics, frame_quality_metrics, threshold_decision_metrics,
};

#[derive(Clone, Debug, PartialEq)]
pub struct ApproximateQualityRow {
    pub operation: &'static str,
    pub reference: &'static str,
    pub fixture: BenchInputFixture,
    pub size: BenchFrameSize,
    pub max_abs_error: u8,
    pub mean_abs_error: f32,
    pub threshold_disagreements: usize,
    pub region_iou: f32,
}

pub fn approximate_quality_report_markdown(
    sizes: &[BenchFrameSize],
    fixtures: &[BenchInputFixture],
) -> EidosResult<String> {
    let mut rows = Vec::new();
    for size in sizes {
        for fixture in fixtures {
            rows.push(clahe_64bin_quality_row(*size, *fixture)?);
        }
    }
    Ok(approximate_quality_markdown(&rows))
}

pub fn approximate_quality_markdown(rows: &[ApproximateQualityRow]) -> String {
    let mut out = String::new();
    out.push_str("# Approximate Operation Quality\n\n");
    out.push_str("Rows compare named approximate modes against their explicit reference operation on the same deterministic fixture. Threshold and region metrics use a shared foreground threshold of `127`.\n\n");
    out.push_str("| Operation | Reference | Fixture | Size | Max Abs Error | Mean Abs Error | Threshold Disagreements | Region IoU |\n");
    out.push_str("| --- | --- | --- | --- | ---: | ---: | ---: | ---: |\n");
    for row in rows {
        out.push_str(&format!(
            "| {} | {} | {} | {}x{} | {} | {:.3} | {} | {:.4} |\n",
            row.operation,
            row.reference,
            row.fixture.label(),
            row.size.width,
            row.size.height,
            row.max_abs_error,
            row.mean_abs_error,
            row.threshold_disagreements,
            row.region_iou
        ));
    }
    out
}

fn clahe_64bin_quality_row(
    size: BenchFrameSize,
    fixture: BenchInputFixture,
) -> EidosResult<ApproximateQualityRow> {
    let reference = build_fixture_luma(size, fixture)?;
    let approximate = build_fixture_luma(size, fixture)?;
    let config = ClaheConfig {
        tile_width: 8,
        tile_height: 8,
        clip_limit: 4,
    };
    let mut reference = reference;
    let mut approximate = approximate;
    Clahe::new(config).apply(LumaInPlaceArgs {
        frame: &mut reference,
    })?;
    Clahe64::new(config).apply(LumaInPlaceArgs {
        frame: &mut approximate,
    })?;

    let quality = frame_quality_metrics(reference.as_frame(), approximate.as_frame());
    let threshold = threshold_decision_metrics(reference.as_frame(), approximate.as_frame(), 127);
    let region = binary_region_metrics(reference.as_frame(), approximate.as_frame(), 127);
    Ok(ApproximateQualityRow {
        operation: "filter::clahe_64bin",
        reference: "filter::clahe",
        fixture,
        size,
        max_abs_error: quality.max_abs_error,
        mean_abs_error: quality.mean_abs_error,
        threshold_disagreements: threshold.disagreements,
        region_iou: region.iou,
    })
}

fn build_fixture_luma(size: BenchFrameSize, fixture: BenchInputFixture) -> EidosResult<LumaFrame> {
    crate::with_input_fixture(fixture, || {
        LumaFrame::try_from_frame(deterministic_frame_fixture(size, FixtureFormat::R8, 0).build()?)
    })
}
