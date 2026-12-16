use crate::{
    ArucoDictionary, ArucoDictionaryKind, ArucoQuad, ArucoQuads, BitGrid, BitGridSampleMode,
    BitGridSampler, BitGridSamplerArgs, BitGridSamplerConfig, DecodeQuadsArgs,
    MarkerValidationConfig, PointI, QuadDecodePolicy, QuadDetectionDecoder,
    QuadDetectionDecoderConfig, dictionary,
};
use eidos_core::{FrameLease, FrameLeaseCompat as _};
use eidos_test_fixtures::{FixtureSize, FrameFixture};

/// Synthetic marker frame: `background` everywhere, then a one-cell border
/// of `border` around the code's cells drawn with `dark`/`bright`, each cell
/// `cell` pixels square, starting `quiet` pixels from the top-left.
pub(super) struct MarkerFixture {
    pub(super) cell: usize,
    pub(super) quiet: usize,
    pub(super) stride_padding: usize,
    pub(super) background: u8,
    pub(super) border: u8,
    pub(super) dark: u8,
    pub(super) bright: u8,
}

impl Default for MarkerFixture {
    fn default() -> Self {
        Self {
            cell: 8,
            quiet: 12,
            stride_padding: 0,
            background: 220,
            border: 30,
            dark: 30,
            bright: 220,
        }
    }
}

impl MarkerFixture {
    pub(super) fn side(&self, grid: &BitGrid) -> usize {
        (grid.size() as usize + 2) * self.cell
    }

    pub(super) fn build(&self, grid: &BitGrid) -> FrameLease {
        let side = self.side(grid);
        let extent = side + 2 * self.quiet;
        let mut frame = FrameFixture::new(FixtureSize {
            width: extent as u32,
            height: extent as u32,
        })
        .stride_padding(self.stride_padding)
        .build()
        .expect("frame");
        let size = grid.size() as usize;
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                let data = row.data();
                for (x, value) in data.iter_mut().enumerate().take(extent) {
                    *value = self.background;
                    let (Some(mx), Some(my)) =
                        (x.checked_sub(self.quiet), y.checked_sub(self.quiet))
                    else {
                        continue;
                    };
                    if mx >= side || my >= side {
                        continue;
                    }
                    let (cx, cy) = (mx / self.cell, my / self.cell);
                    *value = if cx == 0 || cy == 0 || cx == size + 1 || cy == size + 1 {
                        self.border
                    } else if grid.bit(cx - 1, cy - 1) {
                        self.bright
                    } else {
                        self.dark
                    };
                }
            });
        frame
    }

    /// Integer quad on the outermost marker pixels, clockwise from top-left.
    pub(super) fn quad(&self, grid: &BitGrid) -> ArucoQuad {
        let lo = self.quiet as i32;
        let hi = (self.quiet + self.side(grid)) as i32 - 1;
        ArucoQuad {
            corners: [
                PointI { x: lo, y: lo },
                PointI { x: hi, y: lo },
                PointI { x: hi, y: hi },
                PointI { x: lo, y: hi },
            ],
        }
    }
}

fn decode(decoder: &mut QuadDetectionDecoder, frame: &FrameLease, quad: ArucoQuad) -> Vec<u32> {
    let quads = ArucoQuads { items: vec![quad] };
    decoder
        .apply(DecodeQuadsArgs {
            frame: frame.into(),
            quads: &quads,
        })
        .expect("decode")
        .items
        .iter()
        .map(|detection| detection.id)
        .collect()
}

fn config_decoder(
    dict: &'static ArucoDictionary,
    sample_mode: BitGridSampleMode,
) -> QuadDetectionDecoder {
    QuadDetectionDecoder::new_with_config(
        dict,
        QuadDetectionDecoderConfig {
            max_correction_bits: dict.max_correction_bits,
            sampler: BitGridSamplerConfig {
                marker_size: dict.marker_size,
                threshold: 128,
                border_bits: 1,
                sample_mode,
            },
        },
    )
}

#[test]
fn default_decoder_is_the_adaptive_policy() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    assert_eq!(QuadDecodePolicy::default(), QuadDecodePolicy::ADAPTIVE);
    assert_eq!(
        QuadDecodePolicy::ADAPTIVE.sample_mode,
        BitGridSampleMode::Mean3x3Otsu
    );
    assert_eq!(
        QuadDetectionDecoder::new(dict, 1).validation(),
        Some(MarkerValidationConfig::DEFAULT)
    );
    assert_eq!(
        config_decoder(dict, BitGridSampleMode::Point).validation(),
        None
    );
}

#[test]
fn default_decoder_reads_tight_and_strided_frames_alike() {
    crate::accel::conform_scalar(&["eidos.aruco.aruco_decode"], || {
        for (kind, id, rotation) in [
            (ArucoDictionaryKind::Aruco4x4_50, 22, 2),
            (ArucoDictionaryKind::AprilTag36h11, 463, 1),
        ] {
            let dict = dictionary(kind);
            let grid = BitGrid::from_marker(dict, id, rotation).expect("grid");
            for stride_padding in [0, 13] {
                let fixture = MarkerFixture {
                    stride_padding,
                    ..MarkerFixture::default()
                };
                let frame = fixture.build(&grid);
                let mut decoder = QuadDetectionDecoder::new(dict, dict.max_correction_bits);
                let quads = ArucoQuads {
                    items: vec![fixture.quad(&grid)],
                };
                let detections = decoder
                    .apply(DecodeQuadsArgs {
                        frame: (&frame).into(),
                        quads: &quads,
                    })
                    .expect("decode");
                assert_eq!(detections.items.len(), 1, "{kind:?} pad {stride_padding}");
                assert_eq!(detections.items[0].id, id);
                // Reported in marker order: the grid drawn at `rotation` starts
                // the fixture's top-left-first quad `rotation` corners late.
                assert_eq!(detections.items[0].rotation, 0);
                assert_eq!(
                    detections.items[0].quad.corners,
                    crate::marker_order(fixture.quad(&grid).corners, rotation)
                );
                assert_eq!(decoder.last_report().validation_reject_count, 0);
            }
        }
    });
}

#[test]
fn otsu_counts_the_dark_level_itself_as_dark() {
    // Flat dark cells all share one value; the old payload-only Otsu read
    // them as bright and decoded nothing.
    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let grid = BitGrid::from_marker(dict, 7, 0).expect("grid");
    let fixture = MarkerFixture::default();
    let frame = fixture.build(&grid);
    let quad = fixture.quad(&grid);
    let mut decoder = config_decoder(dict, BitGridSampleMode::Mean3x3Otsu);
    assert_eq!(decode(&mut decoder, &frame, quad), vec![7]);

    let packed = BitGridSampler::new(BitGridSamplerConfig {
        marker_size: dict.marker_size,
        threshold: 128,
        border_bits: 1,
        sample_mode: BitGridSampleMode::Mean3x3Otsu,
    })
    .sample_packed_bytes(BitGridSamplerArgs {
        frame: (&frame).into(),
        quad: &quad,
    })
    .expect("packed");
    assert_eq!(packed, grid.packed_bytes());
}

#[test]
fn verification_rejects_a_code_without_a_dark_border() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 3, 0).expect("grid");
    let fixture = MarkerFixture {
        border: 220,
        ..MarkerFixture::default()
    };
    let frame = fixture.build(&grid);
    let quad = fixture.quad(&grid);

    let mut unverified = config_decoder(dict, BitGridSampleMode::Mean3x3BestHamming);
    assert_eq!(decode(&mut unverified, &frame, quad), vec![3]);

    let mut verified = config_decoder(dict, BitGridSampleMode::Mean3x3BestHamming)
        .with_validation(Some(MarkerValidationConfig::DEFAULT));
    assert!(decode(&mut verified, &frame, quad).is_empty());
    let report = verified.last_report();
    assert_eq!(report.validation_reject_count, 1);
    assert_eq!(report.rejected_count, 1);
}

#[test]
fn verification_rejects_low_contrast_and_keeps_moderate_contrast() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 17, 3).expect("grid");
    for (dark, bright, expected) in [(120u8, 130u8, false), (100, 160, true)] {
        let fixture = MarkerFixture {
            background: bright,
            border: dark,
            dark,
            bright,
            ..MarkerFixture::default()
        };
        let frame = fixture.build(&grid);
        let mut decoder = config_decoder(dict, BitGridSampleMode::Mean3x3BestHamming)
            .with_validation(Some(MarkerValidationConfig::DEFAULT));
        let ids = decode(&mut decoder, &frame, fixture.quad(&grid));
        assert_eq!(ids == vec![17], expected, "dark {dark} bright {bright}");
    }
}

#[test]
fn point_128_policy_matches_the_old_default_config() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 40, 1).expect("grid");
    let fixture = MarkerFixture::default();
    let frame = fixture.build(&grid);
    let quad = fixture.quad(&grid);
    let mut policy = QuadDetectionDecoder::new_with_policy(dict, 1, QuadDecodePolicy::POINT_128);
    let mut config = config_decoder(dict, BitGridSampleMode::Point);
    assert_eq!(policy.validation(), None);
    assert_eq!(
        decode(&mut policy, &frame, quad),
        decode(&mut config, &frame, quad)
    );
}

/// A frame of `width` x `height` textured pixels, with `stride_padding`
/// bytes after each row.
fn textured_frame(width: usize, height: usize, stride_padding: usize) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .stride_padding(stride_padding)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate().take(width) {
                *value = ((x * 37 + y * 101 + (x * y) % 7 * 23) % 251) as u8;
            }
        });
    frame
}

/// The payload values of `quad` on `frame` with `mode`.
fn payload_values(frame: &FrameLease, quad: &ArucoQuad, mode: BitGridSampleMode) -> Vec<u8> {
    let rows = eidos_frame::luma_source(frame, eidos_frame::LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let sampler = BitGridSampler::new(BitGridSamplerConfig {
        marker_size: 6,
        threshold: 128,
        border_bits: 1,
        sample_mode: mode,
    });
    let mut values = [0u8; 49];
    let count = sampler
        .sample_payload_values_from_rows(&rows, quad, &mut values)
        .expect("values");
    values[..count].to_vec()
}

fn random_quads(seed: u64, count: usize, spread: i32, offset: i32) -> Vec<ArucoQuad> {
    let mut state = seed;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % spread as u64) as i32 + offset
    };
    (0..count)
        .map(|_| ArucoQuad {
            corners: [(); 4].map(|_| PointI {
                x: next(),
                y: next(),
            }),
        })
        .collect()
}

/// Every adaptive mean mode samples a strided frame like a tight one with
/// the same pixels: the perspective mode places its cells by the
/// perspective map on both, not by bilinear placement on a strided frame.
#[test]
fn strided_frames_sample_like_tight_ones_in_every_mean_mode() {
    let tight = textured_frame(96, 72, 0);
    let strided = textured_frame(96, 72, 13);
    let quads = random_quads(0x2545_f491_4f6c_dd1d, 400, 120, -12);
    for mode in [
        BitGridSampleMode::Mean3x3BestHammingPerspective,
        BitGridSampleMode::Mean3x3BestHamming,
        BitGridSampleMode::Mean3x3MinMax,
    ] {
        for (k, quad) in quads.iter().enumerate() {
            assert_eq!(
                payload_values(&strided, quad, mode),
                payload_values(&tight, quad, mode),
                "{mode:?} quad {k} {quad:?}"
            );
        }
    }
}

/// Non-convex quads on frames a few pixels across send the perspective
/// map's cells far outside (to the `i32` ends once rounded): every route
/// clamps them to the frame without overflowing, tight and strided alike.
#[test]
fn perspective_cells_far_outside_tiny_frames_clamp_to_the_frame() {
    for (width, height) in [(1, 1), (3, 2), (4, 5)] {
        let tight = textured_frame(width, height, 0);
        let strided = textured_frame(width, height, 3);
        for quad in random_quads(0x9e37_79b9_7f4a_7c15, 300, 9, -2) {
            let mode = BitGridSampleMode::Mean3x3BestHammingPerspective;
            assert_eq!(
                payload_values(&strided, &quad, mode),
                payload_values(&tight, &quad, mode),
                "{width}x{height} {quad:?}"
            );
        }
    }
}
