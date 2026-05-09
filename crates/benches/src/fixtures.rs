use crate::{BenchFrameSize, FixtureFormat, FixturePattern, FrameFixture};
use eidos_test_fixtures::FixtureSize;

pub fn deterministic_frame_fixture(
    size: BenchFrameSize,
    format: FixtureFormat,
    stride_padding: usize,
) -> FrameFixture {
    FrameFixture::new(FixtureSize {
        width: size.width,
        height: size.height,
    })
    .format(format)
    .stride_padding(stride_padding)
    .pattern(FixturePattern::HorizontalGradient)
}
