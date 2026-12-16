//! A GREY frame can ride the luma plane of an NV12 buffer: a hardware
//! block's GREY input is one (its plane runs 1.5x the luma, the chroma rows
//! unread). Tag detection on such a frame, tight or strided, reports exactly
//! what it reports on a plane of the luma alone, and leaves the chroma rows
//! as they were.

use eidos_aruco::{
    ArucoDictionaryKind, BitGrid, CornerRefiner, MarkerValidationConfig, MarkerValidator,
    QuadDecodePolicy, QuadDetectionDecoder, SUBPIXEL_QUAD_EDGE_OFFSET, dictionary,
};
use eidos_core::prelude::*;
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    PlaneLayout, Resolution, layouts_from_slice,
};
use eidos_detectors::aruco::{
    ArucoMaskPrepConfig, CandidateQuadFinderConfig, TrackedTagArgs, TrackedTagConfig,
    TrackedTagDetector, TrackedTagOutput, TrackedTagStages,
};
use eidos_frame::pyramid::box_downscale_luma;

const WIDTH: usize = 640;
const HEIGHT: usize = 400;
/// What the chroma rows hold: no luma value of the scene.
const CHROMA: u8 = 0x5A;

/// The scene's luma, `WIDTH` x `HEIGHT`: a noisy background and three
/// 4x4_50 markers with a white quiet zone.
fn luma() -> Vec<u8> {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let cell = 10usize;
    let markers: Vec<(BitGrid, usize, usize)> = (0..3)
        .map(|k| {
            let grid = BitGrid::from_marker(dict, k * 5 + 2, 0).expect("marker grid");
            (grid, 40 + k as usize * 200, 60 + (k as usize % 2) * 170)
        })
        .collect();
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut pixels = vec![0u8; WIDTH * HEIGHT];
    for (index, value) in pixels.iter_mut().enumerate() {
        let (x, y) = (index % WIDTH, index / WIDTH);
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *value = 170 + (state >> 59) as u8;
        for (grid, left, top) in &markers {
            let (Some(dx), Some(dy)) =
                ((x + cell).checked_sub(*left), (y + cell).checked_sub(*top))
            else {
                continue;
            };
            let (cx, cy) = (dx / cell, dy / cell);
            if cx >= 8 || cy >= 8 {
                continue;
            }
            if cx == 0 || cy == 0 || cx == 7 || cy == 7 {
                *value = 235;
                continue;
            }
            let (cx, cy) = (cx - 1, cy - 1);
            let border = cx == 0 || cy == 0 || cx == 5 || cy == 5;
            let white = !border && grid.bit(cx - 1, cy - 1);
            *value = if white { 240 } else { 15 };
        }
    }
    pixels
}

/// A GREY frame of `luma` with rows `stride` apart. With `nv12_sized`, its
/// plane is the whole NV12-sized buffer: the luma rows, then `HEIGHT / 2`
/// chroma rows of `CHROMA`.
fn grey_frame(luma: &[u8], stride: usize, nv12_sized: bool) -> FrameLease {
    let rows = if nv12_sized {
        HEIGHT + HEIGHT / 2
    } else {
        HEIGHT
    };
    let len = stride * rows;
    let resolution = Resolution::new(WIDTH as u32, HEIGHT as u32).expect("resolution");
    let format = MediaFormat::new(
        FourCc::GREY,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = layouts_from_slice(&[PlaneLayout::new(0, stride, len)]).expect("layouts");
    let pool: FramePool<()> = FramePool::host(1, BufferSize::new(len, 0)).expect("pool");
    let mut frame = pool
        .acquire(FrameEntry::new(0, 0, format, layouts))
        .expect("frame");
    {
        let mut planes = frame.write().expect("write");
        let bytes = planes.plane(0).expect("plane").data;
        bytes.fill(CHROMA);
        for (row, source) in bytes
            .chunks_exact_mut(stride)
            .zip(luma.as_chunks::<WIDTH>().0)
        {
            row[..WIDTH].copy_from_slice(source);
        }
    }
    frame
}

fn detector() -> TrackedTagDetector {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut policy = QuadDecodePolicy::ADAPTIVE;
    policy.validation = None;
    TrackedTagDetector::new(
        TrackedTagStages {
            mask: ArucoMaskPrepConfig::default(),
            quads: CandidateQuadFinderConfig::default(),
            decoder: QuadDetectionDecoder::new_with_policy(dict, dict.max_correction_bits, policy),
            validator: MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::default(),
            edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
        },
        TrackedTagConfig::DEFAULT,
    )
}

type Signature = Vec<(u32, [[u32; 2]; 4])>;

/// `(id, refined corners as bits)` of a full search of `frame` with its
/// half-size level, sorted, and the frame.
fn detect(frame: FrameLease) -> (Signature, FrameLease) {
    let level = box_downscale_luma(&frame, 1).expect("pyramid");
    let mut out = TrackedTagOutput::default();
    detector()
        .apply_still_into(
            TrackedTagArgs {
                frame: (&frame).into(),
                level: (&level).into(),
            },
            &mut out,
        )
        .expect("detection");
    let mut items: Vec<_> = out
        .validated
        .kept
        .items
        .iter()
        .zip(&out.refined.items)
        .map(|(d, r)| (d.id, r.corners.map(|p| [p.x.to_bits(), p.y.to_bits()])))
        .collect();
    items.sort();
    (items, frame)
}

/// The bytes of the first plane past its `HEIGHT` rows.
fn chroma_rows(frame: &FrameLease, stride: usize) -> Vec<u8> {
    let plane = frame.planes().pop().expect("plane");
    plane.data()[stride * HEIGHT..].to_vec()
}

#[test]
fn tags_on_an_nv12_sized_grey_buffer_match_the_luma_alone() {
    let luma = luma();
    let (reference, _) = detect(grey_frame(&luma, WIDTH, false));
    assert_eq!(
        reference.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        [2, 7, 12],
        "the scene's three markers"
    );
    for stride in [WIDTH, WIDTH + 64] {
        let frame = grey_frame(&luma, stride, true);
        assert_eq!(
            frame.planes().pop().expect("plane").data().len(),
            stride * HEIGHT * 3 / 2,
            "the plane is NV12-sized"
        );
        let (found, frame) = detect(frame);
        assert_eq!(found, reference, "stride {stride}");
        assert!(
            chroma_rows(&frame, stride).iter().all(|&b| b == CHROMA),
            "stride {stride}: the chroma rows are untouched"
        );
    }
}
