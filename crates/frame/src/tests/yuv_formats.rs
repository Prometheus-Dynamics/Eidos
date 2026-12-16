use super::*;

mod fixture {
    use crate as eidos_frame;
    // The op crates' fixture, shared so both sides build the same frames.
    include!("../../../test-fixtures/src/yuv.rs");
}
use fixture::yuv_frame_with_luma;

const YUV420: [FourCc; 5] = [
    FourCc::NV12,
    FourCc::NV21,
    FourCc::I420,
    FourCc::YU12,
    FourCc::YV12,
];
const ALL: [FourCc; 7] = [
    FourCc::NV12,
    FourCc::NV21,
    FourCc::I420,
    FourCc::YU12,
    FourCc::YV12,
    FourCc::YUYV,
    FourCc::UYVY,
];

fn pattern(width: usize, height: usize) -> Vec<u8> {
    (0..width * height).map(|i| (i * 37 + 11) as u8).collect()
}

#[test]
fn classifies_new_yuv_formats() {
    for (fourcc, class) in [
        (FourCc::NV21, FrameFormatClass::Nv21),
        (FourCc::I420, FrameFormatClass::I420),
        (FourCc::YU12, FrameFormatClass::I420),
        (FourCc::YV12, FrameFormatClass::Yv12),
        (FourCc::UYVY, FrameFormatClass::Uyvy),
    ] {
        assert_eq!(FrameFormatClass::from_fourcc(fourcc), class);
        assert!(class.is_supported_first_cut());
    }
    for fourcc in YUV420 {
        let class = FrameFormatClass::from_fourcc(fourcc);
        assert!(class.is_yuv420());
        assert_eq!(chroma_policy(class), ChromaPolicy::NV12_420);
        assert_eq!(visible_row_bytes(6, class), Some(6));
        assert_eq!(visible_frame_bytes(6, 4, class), Some(24 + 12));
    }
    assert!(!FrameFormatClass::Uyvy.is_yuv420());
    assert_eq!(
        chroma_policy(FrameFormatClass::Uyvy),
        ChromaPolicy::YUYV_422
    );
    assert_eq!(visible_row_bytes(6, FrameFormatClass::Uyvy), Some(12));
    assert_eq!(visible_frame_bytes(6, 4, FrameFormatClass::Uyvy), Some(48));
}

#[test]
fn every_yuv_format_reads_the_same_luma() {
    let (width, height) = (6usize, 4usize);
    let luma = pattern(width, height);
    for fourcc in ALL {
        let frame = yuv_frame_with_luma(fourcc, width as u32, height as u32, &luma).expect("frame");
        validate_readable(&frame).expect("readable");
        let rows = luma_source(&frame, LumaPolicy::PreferNative)
            .expect("luma source")
            .rows()
            .expect("rows");
        let expected_kind = match fourcc {
            FourCc::YUYV => LumaSourceKind::Yuyv,
            FourCc::UYVY => LumaSourceKind::Uyvy,
            _ => LumaSourceKind::Nv12,
        };
        assert_eq!(rows.kind(), expected_kind, "{fourcc}");
        let mut decoded = vec![0u8; width];
        for y in 0..height {
            let row = rows.row(y).expect("row");
            let expected = &luma[y * width..(y + 1) * width];
            assert_eq!(row.copy_luma_to(&mut decoded).expect("copy"), width);
            assert_eq!(decoded, expected, "{fourcc} row {y}");
            for (x, value) in expected.iter().enumerate() {
                assert_eq!(row.value(x).expect("value"), *value, "{fourcc} ({x}, {y})");
            }
        }
        // A window starting on an odd column keeps reading luma.
        let window = rows.window(1, 1, 4, 2).expect("window");
        assert_eq!(
            window.row(1).expect("row").value(0).expect("value"),
            luma[2 * width + 1],
            "{fourcc}"
        );
        let (min, max) = min_max_luma_rows(&rows).expect("min max");
        assert_eq!(
            (min, max),
            (
                *luma.iter().min().expect("min"),
                *luma.iter().max().expect("max")
            ),
            "{fourcc}"
        );
        let mut histogram = [0u32; 256];
        build_luma_histogram_rows(&rows, &mut histogram).expect("histogram");
        let mut expected = [0u32; 256];
        luma.iter().for_each(|value| expected[*value as usize] += 1);
        assert_eq!(histogram, expected, "{fourcc}");
    }
}

#[test]
fn chroma_samples_follow_each_formats_order() {
    let (width, height) = (6u32, 4u32);
    let luma = pattern(width as usize, height as usize);
    for fourcc in ALL {
        let frame = yuv_frame_with_luma(fourcc, width, height, &luma).expect("frame");
        let subsampled_rows = fourcc != FourCc::YUYV && fourcc != FourCc::UYVY;
        for y in 0..height as usize {
            for x in 0..width as usize {
                let chroma_y = if subsampled_rows { y / 2 } else { y };
                let expected = YuvChroma {
                    u: (17 + 29 * (x / 2) + 53 * chroma_y) as u8,
                    v: (201 + 31 * (x / 2) + 47 * chroma_y) as u8,
                };
                assert_eq!(
                    sample_yuv_chroma(&frame, x, y).expect("chroma"),
                    expected,
                    "{fourcc} ({x}, {y})"
                );
            }
        }
        assert!(sample_yuv_chroma(&frame, width as usize, 0).is_err());
    }
}

#[test]
fn planar_rois_halve_both_chroma_planes() {
    let frame = yuv_frame_with_luma(FourCc::YV12, 8, 4, &pattern(8, 4)).expect("frame");
    let roi = FrameRoi {
        x: 2,
        y: 2,
        width: 4,
        height: 2,
    };
    let planes = multi_plane_roi(&frame, roi).expect("roi").planes;
    assert_eq!(planes.len(), 3);
    for plane in &planes[1..] {
        assert_eq!((plane.x, plane.y, plane.width, plane.height), (1, 1, 2, 1));
    }
    assert!(
        multi_plane_roi(
            &frame,
            FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 2
            }
        )
        .is_err()
    );
}

#[test]
fn planar_frames_need_even_dimensions() {
    for fourcc in [FourCc::NV21, FourCc::I420, FourCc::YV12] {
        if let Ok(frame) = allocate(fourcc, 5, 4) {
            assert!(
                matches!(
                    validate_readable(&frame),
                    Err(EidosError::InvalidFrameLayout { .. })
                ),
                "{fourcc}"
            );
        }
    }
}
