use super::*;
use eidos_core::{FrameLease, FrameLeaseCompat as _, MaskFrame};
use eidos_frame::{FrameFormatClass, PackedChannels};
use eidos_test_fixtures::{FixtureSize, FrameFixture};

pub(super) fn fill_pixels(frame: &mut FrameLease, pixels: &[Rgb8]) {
    let channels = match FrameFormatClass::from_fourcc(frame.descriptor().fourcc) {
        FrameFormatClass::PackedColor(channels) => channels,
        other => panic!("expected packed color, got {other:?}"),
    };
    let bpp = channels.bytes_per_pixel();
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            for (pixel, chunk) in pixels.iter().zip(row.data().chunks_exact_mut(bpp)) {
                match channels {
                    PackedChannels::Rgb | PackedChannels::Rgba => {
                        chunk[0] = pixel.r;
                        chunk[1] = pixel.g;
                        chunk[2] = pixel.b;
                    }
                    PackedChannels::Bgr | PackedChannels::Bgra => {
                        chunk[0] = pixel.b;
                        chunk[1] = pixel.g;
                        chunk[2] = pixel.r;
                    }
                }
                if bpp == 4 {
                    chunk[3] = 77;
                }
            }
        });
}

pub(super) fn mask(width: u32, height: u32, stride_padding: usize) -> MaskFrame {
    FrameFixture::new(FixtureSize { width, height })
        .stride_padding(stride_padding)
        .build_mask()
        .expect("mask")
}

/// The backend of kernels that run on vector lanes where channels split
/// natively (AVX2, NEON) and on `wide` when `wide` says so: the dispatched
/// backend there, else scalar.
pub(super) fn expected_packed_lanes_backend(wide: bool) -> eidos_core::CvBackendKind {
    if crate::rows::packed_lanes(wide) {
        crate::rows::lane_backend()
    } else {
        eidos_core::CvBackendKind::ScalarSpecialized
    }
}
