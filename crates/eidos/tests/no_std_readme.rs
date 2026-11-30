//! The README's "Without `std`" example: a region frame in, an op's output
//! written into caller memory. (The facade API is the same with and
//! without `std`; this runs it on the host.)

use eidos::core::{
    BufferMemory, BufferSize, EidosResult, FourCc, FrameEntry, FrameLeaseCompat as _, FramePool,
    Layouts, MediaFormat, PlaneLayout, Resolution,
};
use eidos::filter::{BlurConfig, BorderMode, FrameToFrameArgs, GaussianBlur, LumaFrame};
use eidos::frame::{StaticMemory, StaticMutMemory, frame_in_memory};

const WIDTH: u32 = 64;
const HEIGHT: u32 = 48;
static PIXELS: [u8; 64 * 48] = [128; 64 * 48];

/// Blurs the frame in flash into `out` (at least 64 x 48 bytes); the
/// result is the frame over `out`.
fn blur(out: &'static mut [u8]) -> EidosResult<LumaFrame> {
    // The input, read in place.
    let size = Resolution::new(WIDTH, HEIGHT).expect("non-zero size");
    let layouts = Layouts::new(&[PlaneLayout::new(0, 64, PIXELS.len())]).expect("layouts");
    let src_pool: FramePool<()> = FramePool::new(
        BufferSize::new(PIXELS.len(), 0),
        vec![Box::new(StaticMemory::new(&PIXELS)) as Box<dyn BufferMemory>],
    )?;
    let src = src_pool.acquire(FrameEntry::new(
        0,
        0,
        MediaFormat::with_defaults(FourCc::R8, size),
        layouts,
    ))?;
    // The output, written in place into the caller's buffer.
    let mut dst = LumaFrame::try_from_frame(frame_in_memory(
        FourCc::R8,
        WIDTH,
        HEIGHT,
        StaticMutMemory::new(out),
    )?)?;
    let config = BlurConfig {
        radius: 2,
        border: BorderMode::Reflect101,
    };
    GaussianBlur::new(config).apply(FrameToFrameArgs {
        src: (&src).into(),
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
    assert_eq!(
        dst.as_frame()
            .memory()
            .cpu_ptr()
            .map(|p| p.as_ptr().cast_const()),
        Some(out_ptr)
    );
    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.iter().next().expect("row").data().as_ptr(), out_ptr);
    // A flat input blurs to itself.
    assert!(
        rows.iter()
            .all(|row| row.data().iter().all(|&byte| byte == 128))
    );
}
