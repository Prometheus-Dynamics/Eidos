//! The README's "Without `std`" example: a region frame in, an op's output
//! written into caller memory. (The facade API is the same with and
//! without `std`; this runs it on the host.)

use eidos::core::{
    EidosResult, FourCc, FrameLease, FrameMeta, MediaFormat, MemoryRegion, PlaneLayout, Resolution,
};
use eidos::filter::{BlurConfig, BorderMode, FrameToFrameArgs, GaussianBlur, LumaFrame};

const WIDTH: u32 = 64;
const HEIGHT: u32 = 48;
static PIXELS: [u8; 64 * 48] = [128; 64 * 48];

/// Blurs the frame in flash into `out` (at least 64 x 48 bytes); the
/// result is the frame over `out`.
fn blur(out: &'static mut [u8]) -> EidosResult<LumaFrame> {
    // The input, read in place.
    let size = Resolution::new(WIDTH, HEIGHT).expect("non-zero size");
    let src = FrameLease::from_region(
        FrameMeta::new(MediaFormat::with_default_color(FourCc::R8, size), 0),
        core::iter::once(PlaneLayout {
            offset: 0,
            len: PIXELS.len(),
            stride: 64,
        })
        .collect(),
        MemoryRegion::from_static(&PIXELS),
    );
    // The output, written in place into the caller's buffer.
    let region = MemoryRegion::from_static_mut(out);
    let mut dst = LumaFrame::try_from_frame(eidos::frame::frame_in_region(
        FourCc::R8,
        WIDTH,
        HEIGHT,
        region,
    )?)?;
    let config = BlurConfig {
        radius: 2,
        border: BorderMode::Reflect101,
    };
    GaussianBlur::new(config).apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })?;
    Ok(dst)
}

#[test]
fn blur_writes_caller_memory() {
    let out: &'static mut [u8] = Box::leak(vec![0u8; PIXELS.len()].into_boxed_slice());
    let out_ptr = out.as_ptr();
    let dst = blur(out).expect("blur");
    // Still the caller's buffer: the op kept the frame it was given.
    assert_eq!(dst.as_frame().external_backing_kind(), Some("region"));
    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.iter().next().expect("row").data().as_ptr(), out_ptr);
    // A flat input blurs to itself.
    assert!(
        rows.iter()
            .all(|row| row.data().iter().all(|&byte| byte == 128))
    );
}
