use super::*;
use eidos_core::{HeatMapFrame, MotionMask};
use eidos_test_fixtures::{FixtureSize, FrameFixture};

mod background;
mod difference;
mod flow;
mod highlight;
mod scene;
mod summary;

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
