//! Minimal direct-op (no-catalog) `no_std` CV pipeline for MCU footprint checks:
//! flash-resident `R8` input -> `SobelEdges` + `OtsuThreshold` + `FastDetector`
//! + streaming `RGB565` row packing.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use eidos_core::{
    BufferMemory, BufferSize, EdgeFrame, EidosResult, FourCc, FrameEntry, FramePool, Layouts,
    MediaFormat, PlaneLayout, Resolution,
};
use eidos_features::{FastConfig, FastDetector, KeyPoint};
#[cfg(feature = "minimal-canny")]
use eidos_filter::{Canny, CannyConfig};
use eidos_filter::{EdgeArgs, SobelEdges};
use eidos_frame::rgb565::{Rgb565ByteOrder, Rgb565Lut, pack_frame_row_bytes};
use eidos_frame::{StaticMemory, StaticMutMemory, frame_in_memory, mask_in_memory};
#[cfg(feature = "minimal-adaptive")]
use eidos_mask::{AdaptiveMeanThreshold, AdaptiveThresholdConfig, ThresholdArgs};
use eidos_mask::{OtsuThreshold, OtsuThresholdArgs};

pub const WIDTH: u32 = 64;
pub const HEIGHT: u32 = 48;
pub const FRAME_BYTES: usize = (WIDTH * HEIGHT) as usize;

/// Flash-resident high-contrast test pattern (bright square + dark inner square
/// over a gradient) so Sobel, Otsu, and FAST all produce non-trivial output.
pub static PIXELS: [u8; FRAME_BYTES] = {
    let mut pixels = [0u8; FRAME_BYTES];
    let mut i = 0;
    while i < pixels.len() {
        let x = i % WIDTH as usize;
        let y = i / WIDTH as usize;
        let outer = x >= 14 && x < 50 && y >= 10 && y < 38;
        let inner = x >= 24 && x < 40 && y >= 18 && y < 30;
        pixels[i] = if inner {
            24
        } else if outer {
            232
        } else {
            ((x * 2 + y * 3) % 96) as u8
        };
        i += 1;
    }
    pixels
};

/// Summary of one direct-op pass, used by the host test and returned to
/// `black_box` in the bare-metal image so LTO retains all four stages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MinimalSummary {
    pub otsu_level: u8,
    pub keypoint_count: usize,
    pub rgb565_hash: u64,
}

fn fnv1a_update(mut hash: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
    hash
}

/// Runs `SobelEdges`, `OtsuThreshold`, `FastDetector`, and row-by-row `RGB565`
/// packing directly on `PIXELS`, writing intermediate frames into caller-owned
/// static buffers (`edge_buf` and `mask_buf`, each at least `FRAME_BYTES`).
pub fn run_direct(
    edge_buf: &'static mut [u8],
    mask_buf: &'static mut [u8],
) -> EidosResult<MinimalSummary> {
    let size = Resolution::new(WIDTH, HEIGHT).expect("non-zero size");
    let layouts = Layouts::new(&[PlaneLayout::new(0, WIDTH as usize, FRAME_BYTES)])
        .expect("single-plane layout");
    let src_pool: FramePool<()> = FramePool::new(
        BufferSize::new(FRAME_BYTES, 0),
        vec![Box::new(StaticMemory::new(&PIXELS)) as Box<dyn BufferMemory>],
    )?;
    let src = src_pool.acquire(FrameEntry::new(
        0,
        0,
        MediaFormat::with_defaults(FourCc::R8, size),
        layouts,
    ))?;

    // 1. Sobel edges directly into caller RAM.
    let mut edges = EdgeFrame::try_from_frame(frame_in_memory(
        FourCc::R8,
        WIDTH,
        HEIGHT,
        StaticMutMemory::new(edge_buf),
    )?)?;
    SobelEdges::new().apply(EdgeArgs {
        src: &src,
        dst: &mut edges,
    })?;

    // 2. Otsu threshold directly into caller RAM.
    let mut mask = mask_in_memory(WIDTH, HEIGHT, StaticMutMemory::new(mask_buf))?;
    let otsu_level = OtsuThreshold::new().apply(OtsuThresholdArgs {
        src: &src,
        dst: &mut mask,
    })?;

    // 3. FAST corners over BorrowedLuma from the flash-resident frame.
    let mut keypoints: Vec<KeyPoint> = Vec::new();
    FastDetector::new(FastConfig::default()).detect_frame(&src, &mut keypoints)?;

    // 4. Stream edges (false-colour LUT) and mask (grayscale) into a single
    //    scanline RGB565 big-endian buffer (as sent to an SPI ST7789 panel).
    let mut hash: u64 = 0xCBF2_9CE4_8422_2325;
    let mut scanline = [0u8; (WIDTH as usize) * 2];
    for y in 0..HEIGHT as usize {
        pack_frame_row_bytes(
            edges.as_frame(),
            y,
            Rgb565ByteOrder::BigEndian,
            Some(&Rgb565Lut::HEAT),
            &mut scanline,
        )?;
        hash = fnv1a_update(hash, &scanline);
    }
    for y in 0..HEIGHT as usize {
        pack_frame_row_bytes(
            mask.as_frame(),
            y,
            Rgb565ByteOrder::BigEndian,
            None,
            &mut scanline,
        )?;
        hash = fnv1a_update(hash, &scanline);
    }

    #[cfg(feature = "minimal-adaptive")]
    {
        AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
            radius: 3,
            offset: 7,
        })
        .apply(ThresholdArgs {
            src: &src,
            dst: &mut mask,
        })?;
        for y in 0..HEIGHT as usize {
            pack_frame_row_bytes(
                mask.as_frame(),
                y,
                Rgb565ByteOrder::BigEndian,
                None,
                &mut scanline,
            )?;
            hash = fnv1a_update(hash, &scanline);
        }
    }

    #[cfg(feature = "minimal-canny")]
    {
        Canny::new(CannyConfig::new(50.0, 150.0)).apply(EdgeArgs {
            src: &src,
            dst: &mut edges,
        })?;
        for y in 0..HEIGHT as usize {
            pack_frame_row_bytes(
                edges.as_frame(),
                y,
                Rgb565ByteOrder::BigEndian,
                None,
                &mut scanline,
            )?;
            hash = fnv1a_update(hash, &scanline);
        }
    }

    Ok(MinimalSummary {
        otsu_level,
        keypoint_count: keypoints.len(),
        rgb565_hash: hash,
    })
}
