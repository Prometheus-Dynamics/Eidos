use crate::{BenchFrameSize, BenchInputFixture, FixtureFormat, FixturePattern, FrameFixture};
use eidos_geometry::RectI;
use eidos_test_fixtures::FixtureSize;
use std::cell::Cell;

thread_local! {
    static CURRENT_INPUT_FIXTURE: Cell<BenchInputFixture> = const { Cell::new(BenchInputFixture::Gradient) };
}

static FIXTURE_CACHE_ENABLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Turns on the support runners' fixture cache: each input pattern is
/// generated once and later frames are byte copies of it (`op_metrics`,
/// whose qemu traces log every block the setup runs). Off by default.
pub fn enable_fixture_cache() {
    FIXTURE_CACHE_ENABLED.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub(crate) fn fixture_cache_enabled() -> bool {
    FIXTURE_CACHE_ENABLED.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn current_input_fixture() -> BenchInputFixture {
    CURRENT_INPUT_FIXTURE.with(Cell::get)
}

pub fn with_input_fixture<T>(fixture: BenchInputFixture, f: impl FnOnce() -> T) -> T {
    CURRENT_INPUT_FIXTURE.with(|current| {
        let previous = current.replace(fixture);
        let result = f();
        current.set(previous);
        result
    })
}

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
    .pattern(pattern_for_fixture(current_input_fixture(), size))
}

fn pattern_for_fixture(fixture: BenchInputFixture, size: BenchFrameSize) -> FixturePattern {
    match fixture {
        BenchInputFixture::Gradient => FixturePattern::SubpixelGradient {
            origin: 17,
            x_step: 3,
            y_step: 5,
        },
        BenchInputFixture::Random => FixturePattern::DeterministicNoise {
            seed: 0xE1D0_2026,
            low: 0,
            high: 255,
        },
        BenchInputFixture::Sparse => FixturePattern::SingleRect {
            rect: RectI {
                x: (size.width / 4) as i32,
                y: (size.height / 4) as i32,
                width: (size.width / 6).max(1),
                height: (size.height / 6).max(1),
            },
            value: 255,
            background: 0,
        },
        BenchInputFixture::Dense => FixturePattern::Checkerboard {
            tile: 8,
            low: 16,
            high: 240,
        },
        BenchInputFixture::EqualRows => FixturePattern::SubpixelGradient {
            origin: 31,
            x_step: 0,
            y_step: 7,
        },
        BenchInputFixture::Flat => FixturePattern::Solid(127),
        BenchInputFixture::CameraFrame => FixturePattern::BlurSpot {
            center: eidos_geometry::PointF {
                x: size.width as f32 * 0.42,
                y: size.height as f32 * 0.38,
            },
            radius: size.width.min(size.height).max(1) as f32 * 0.45,
            high: 224,
            low: 24,
        },
    }
}
