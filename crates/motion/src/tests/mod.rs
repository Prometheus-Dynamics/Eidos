use super::*;
use eidos_core::{HeatMapFrame, MotionMask};
use eidos_test_fixtures::{FixtureSize, FrameFixture};

mod background;
mod difference;
mod flow;
mod highlight;
#[cfg(feature = "rayon")]
mod rayon_routes;
mod scene;
mod summary;
mod yuv_sources;

fn motion_mask(width: u32, height: u32, stride_padding: usize) -> MotionMask {
    MotionMask::from_frame_unchecked(
        FrameFixture::new(FixtureSize { width, height })
            .stride_padding(stride_padding)
            .build_mask()
            .expect("mask")
            .into_frame(),
    )
}

fn heatmap(width: u32, height: u32, stride_padding: usize) -> HeatMapFrame {
    HeatMapFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize { width, height })
            .stride_padding(stride_padding)
            .build()
            .expect("heatmap"),
    )
}

/// The backend `eidos_frame::vector::dispatch` selects in this build.
fn vector_backend() -> eidos_core::CvBackendKind {
    struct Probe;
    impl eidos_frame::vector::U8Kernel for Probe {
        type Output = ();
        fn run<V: eidos_frame::vector::U8x>(self) {}
    }
    eidos_frame::vector::dispatch(Probe).1
}
