use super::*;

/// The test frame of the OpenCV references: a gradient, a bright rectangle
/// and disc, and hashed noise.
fn canny_pixel(x: u32, y: u32) -> u8 {
    let mut value = x * 3 + y * 2;
    if (10..30).contains(&x) && (8..28).contains(&y) {
        value += 90;
    }
    let (dx, dy) = (x as i32 - 44, y as i32 - 30);
    if dx * dx + dy * dy < 144 {
        value += 70;
    }
    value += (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)) % 17;
    value.min(255) as u8
}

fn canny_frame(width: u32, height: u32) -> FrameLease {
    let pixels: Vec<u8> = (0..height)
        .flat_map(|y| (0..width).map(move |x| canny_pixel(x, y)))
        .collect();
    luma_src(width, height, 5, &pixels)
}

/// An OpenCV 4.13 `Canny` of [`canny_pixel`]: `Canny(image, low, high,
/// L2gradient)` for Sobel, and `Canny(dx, dy, low, high, L2gradient)` over
/// `Scharr(..., BORDER_REPLICATE)` derivatives. `bits` is the edge mask,
/// row-major, packed little-endian bit order, in hex.
struct OpenCvCanny {
    width: u32,
    height: u32,
    aperture: CannyAperture,
    l2_gradient: bool,
    low: f32,
    high: f32,
    edges: usize,
    bits: &'static str,
}

const OPENCV_CANNY: &[OpenCvCanny] = &[
    OpenCvCanny {
        width: 64,
        height: 48,
        aperture: CannyAperture::Sobel,
        l2_gradient: false,
        low: 40.0,
        high: 120.0,
        edges: 260,
        bits: concat!(
            "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
            "000000000000000000c0081000000000003cf72f00000000000401200000000000040d200000000000840d2000000000",
            "0004114000000000000209200000000000c208200000000000440e2000000000004201400000000000c4004000000000",
            "0044004000ff000000c20140800103040072004060000c040002004030009805000200401800b004000200400c006006",
            "000200400400400200040020020080020002004002008001001ccc3f0200000100e03300020000010000200002000001",
            "000020400200000100003cc00200000100000c400100800000000640010080000000020002008000000003000200c000",
            "0000010004004001000001000c00600100000100180010000000010030001800008001006000080000c00000c0d90700",
            "006000000027000000a0000000420000002000000045000000f00000c07c000000080000600400000078000020080000",
        ),
    },
    OpenCvCanny {
        width: 64,
        height: 48,
        aperture: CannyAperture::Scharr,
        l2_gradient: false,
        low: 150.0,
        high: 450.0,
        edges: 453,
        bits: concat!(
            "00f0fa010000000000900c0000000000009004000000000000d0040000000000005c0200000000000044020000000000",
            "00400200000000000080191200000000007ce62d00000000000411210000000000040c24000000000084ab2400000000",
            "0004d1450000002000024b28000000c000c2682c0000006000440e4400000010004281440000000800f4804f000060c4",
            "0004c42000fe9079000468418001130c0002244360002c0200021a4e300098050024cb421800b00400f269430c006006",
            "004230410400400200e488230200800200044040020080010014cc3f0200000100e83300020000010000200002000001",
            "1c60244002000001063034c00200000103100c400100800072080600010080001a0e020002008000e50103000200c000",
            "66ca010004004001132701000c00600188100100180030006008010030001800b88401006800080008c80000c0d90700",
            "082c000000270000d0370000000200008828000000450000d0380000807c000040080000600500003c78000020080000",
        ),
    },
    OpenCvCanny {
        width: 64,
        height: 48,
        aperture: CannyAperture::Sobel,
        l2_gradient: true,
        low: 40.0,
        high: 120.0,
        edges: 176,
        bits: concat!(
            "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
            "000000000000000000c81800000000000034e73f00000000000400200000000000040020000000000004002000000000",
            "000400200000000000040020000000000004002000000000000400400000000000020040000000000004002000000000",
            "0004004000fc000000020040800303000002004060000c000002004030009801000200401800b000000200400c006000",
            "000200200400400000040020020080000004004002008000001ccc3f0200000100e03300020000010000200002000001",
            "0000204002008000000034c00200800100000c4001008000000004000100800000000000020080000000000002008000",
            "0000000004004000000000000c00200000000000180010000000000030001800000000006000080000000000c0fd0700",
            "00000000000200000000000000020000000000000004000000000000000c000000000000000800000000000000000000",
        ),
    },
    OpenCvCanny {
        width: 64,
        height: 48,
        aperture: CannyAperture::Scharr,
        l2_gradient: true,
        low: 150.0,
        high: 450.0,
        edges: 245,
        bits: concat!(
            "0000f8010000000000000c00000000000000040000000000000006000000000000000200000000000000020000000000",
            "004002000000000000c0190000000000003ce63f00000000000401200000000000040020000000000004002000000000",
            "000400200000000000020020000000008005002000000000400400400000000040020020000000004004004000000000",
            "2004004000fc000030020040800303000002004060002c000002004e30009801000200461800b000000200420c006000",
            "000400210400400000048022020080000004404002008000001cc43f0100000100e03b00020000010000200002000001",
            "0000244002008001000032c00200800100000c4001008000000006000100800000000100020080000000030002008000",
            "0000010004004001000001000c00600100000100180030000000010030001800008001006000080000c00000c0db0700",
            "002000000025000000200000000200000020000000450000003800000078000000080000000800000038000000080000",
        ),
    },
    OpenCvCanny {
        width: 37,
        height: 23,
        aperture: CannyAperture::Sobel,
        l2_gradient: false,
        low: 40.0,
        high: 120.0,
        edges: 79,
        bits: concat!(
            "00000000000000000000000000000000000000000000000000000000000000000000468000003cf72f00802000040010",
            "34800000c2061000401001040004124000803002080020720001004201400080180008001001000100e1002000200700",
            "0400040080008000001004",
        ),
    },
    OpenCvCanny {
        width: 37,
        height: 23,
        aperture: CannyAperture::Scharr,
        l2_gradient: false,
        low: 150.0,
        high: 450.0,
        edges: 116,
        bits: concat!(
            "00f0fa01000092010000401200000068020000c02500000088040000009000000000cc9000007ce62d00802022040010",
            "30800000c255100040101d04000496400080301a0800207200020042014000801e000800100080000002002000200000",
            "0400040080008000001004",
        ),
    },
    OpenCvCanny {
        width: 37,
        height: 23,
        aperture: CannyAperture::Sobel,
        l2_gradient: true,
        low: 40.0,
        high: 120.0,
        edges: 49,
        bits: concat!(
            "00000000000000000000000000000000000000000000000000000000000000000040c600000034e73f00800000040010",
            "008000000200100040000002000800400000010008002000000200020040008000000400100000010001002000200000",
            "0400040080000001001004",
        ),
    },
    OpenCvCanny {
        width: 37,
        height: 23,
        aperture: CannyAperture::Scharr,
        l2_gradient: true,
        low: 150.0,
        high: 450.0,
        edges: 73,
        bits: concat!(
            "0000f801000080010000001000000000030000002000000000040000009000000000ce0000003ce63f00802000040010",
            "008000000200100040000002000400400060010008002200000240020020008800000880100000011801002000200000",
            "0400040080000001001004",
        ),
    },
];

fn unpack_bits(hex: &str, count: usize) -> Vec<u8> {
    let bytes: Vec<u8> = (0..hex.len() / 2)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).expect("hex"))
        .collect();
    (0..count)
        .map(|i| {
            if bytes[i / 8] >> (i % 8) & 1 == 1 {
                255
            } else {
                0
            }
        })
        .collect()
}

fn edge_pixels(frame: &EdgeFrame) -> Vec<u8> {
    let descriptor = frame.as_frame().descriptor();
    let rows = frame.as_frame().visible_rows(0).expect("rows");
    (0..descriptor.height as usize)
        .flat_map(|y| rows.row(y).expect("row").data()[..descriptor.width as usize].to_vec())
        .collect()
}

#[test]
fn canny_matches_opencv() {
    for case in OPENCV_CANNY {
        let src = canny_frame(case.width, case.height);
        let mut dst = edge_dst(case.width, case.height, 3);
        let mut canny = Canny::new(CannyConfig {
            low_threshold: case.low,
            high_threshold: case.high,
            aperture: case.aperture,
            l2_gradient: case.l2_gradient,
        });
        canny
            .apply(EdgeArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("canny");
        let actual = edge_pixels(&dst);
        let expected = unpack_bits(case.bits, (case.width * case.height) as usize);
        let label = format!(
            "{}x{} {:?} l2={}",
            case.width, case.height, case.aperture, case.l2_gradient
        );
        assert_eq!(
            expected.iter().filter(|&&value| value == 255).count(),
            case.edges,
            "{label} reference"
        );
        let mismatches: Vec<(usize, usize)> = actual
            .iter()
            .zip(&expected)
            .enumerate()
            .filter(|(_, (a, e))| a != e)
            .map(|(i, _)| (i % case.width as usize, i / case.width as usize))
            .collect();
        assert!(
            mismatches.is_empty(),
            "{label}: mismatches at {mismatches:?}"
        );
        if case.width == 64 {
            // Full registers write every pixel of the 64-wide rows.
            let expected = if cfg!(any(feature = "simd", feature = "x86", feature = "neon")) {
                dispatched_vector_backend().0
            } else {
                CvBackendKind::ScalarSpecialized
            };
            assert_eq!(canny.metrics().selected_backend, expected, "{label}");
        }
        // The padding after each row is untouched.
        let plane = dst.as_frame().planes().pop().expect("plane");
        let stride = plane.stride();
        assert_eq!(&plane.data()[case.width as usize..stride], &[0xA5; 3]);
    }
}

#[test]
fn canny_swaps_thresholds_and_reuses_scratch() {
    let src = canny_frame(64, 48);
    let mut ordered = edge_dst(64, 48, 0);
    let mut swapped = edge_dst(64, 48, 0);
    let mut canny = Canny::new(CannyConfig::new(40.0, 120.0));
    canny
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut ordered,
        })
        .expect("ordered");
    let retained = canny.scratch_capacity_bytes();
    assert!(retained > 0);
    canny
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut ordered,
        })
        .expect("again");
    assert_eq!(canny.scratch_capacity_bytes(), retained);
    Canny::new(CannyConfig::new(120.0, 40.0))
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut swapped,
        })
        .expect("swapped");
    assert_eq!(edge_pixels(&ordered), edge_pixels(&swapped));
}

#[test]
fn canny_handles_tiny_and_flat_frames() {
    for (width, height) in [(1, 1), (1, 5), (5, 1), (2, 2), (3, 3)] {
        let pixels: Vec<u8> = (0..width * height).map(|i| (i * 97 % 256) as u8).collect();
        let src = luma_src(width, height, 1, &pixels);
        let mut dst = edge_dst(width, height, 1);
        Canny::new(CannyConfig::new(10.0, 30.0))
            .apply(EdgeArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("tiny canny");
        assert!(edge_pixels(&dst).iter().all(|&v| v == 0 || v == 255));
    }
    let src = luma_src(40, 9, 0, &[77; 360]);
    let mut dst = edge_dst(40, 9, 0);
    Canny::new(CannyConfig::new(0.0, 0.0))
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("flat canny");
    assert!(edge_pixels(&dst).iter().all(|&v| v == 0));
}

#[test]
fn canny_reads_packed_colour_as_its_luma() {
    let (width, height) = (37, 23);
    let rgb = FrameFixture::new(FixtureSize { width, height })
        .format(FixtureFormat::Rgb3)
        .deterministic_noise(7, 0, 255)
        .build()
        .expect("rgb");
    let luma_rows = luma_source(&rgb, LumaPolicy::PreferNative)
        .expect("luma")
        .rows()
        .expect("rows");
    let mut luma = vec![0; (width * height) as usize];
    for y in 0..height as usize {
        luma_rows
            .row(y)
            .expect("row")
            .copy_luma_to(&mut luma[y * width as usize..(y + 1) * width as usize])
            .expect("copy");
    }
    let grey = luma_src(width, height, 0, &luma);
    let config = CannyConfig {
        low_threshold: 60.0,
        high_threshold: 200.0,
        aperture: CannyAperture::Sobel,
        l2_gradient: true,
    };
    let mut from_rgb = edge_dst(width, height, 0);
    let mut from_grey = edge_dst(width, height, 0);
    let mut canny = Canny::new(config);
    canny
        .apply(EdgeArgs {
            src: (&rgb).into(),
            dst: &mut from_rgb,
        })
        .expect("rgb canny");
    assert_eq!(canny.metrics().selected_path, CvPathKind::DerivedLuma);
    Canny::new(config)
        .apply(EdgeArgs {
            src: (&grey).into(),
            dst: &mut from_grey,
        })
        .expect("grey canny");
    assert_eq!(edge_pixels(&from_rgb), edge_pixels(&from_grey));
    assert!(edge_pixels(&from_grey).contains(&255));
}
