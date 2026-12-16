use super::*;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::MaskFrame;
use eidos_test_fixtures::{FixtureSize, FrameFixture};

#[test]
fn run_image_from_empty_mask_has_no_runs() {
    let mask = mask_frame(5, 3, 2, &[0; 15]);
    let runs = RunImage::from_mask(&mask).expect("run image");

    assert_eq!(runs.width(), 5);
    assert_eq!(runs.height(), 3);
    assert!(runs.runs().is_empty());
    assert_eq!(runs.row_offsets(), &[0, 0, 0, 0]);
    for y in 0..3 {
        assert!(runs.row_runs(y).is_empty());
    }
}

#[test]
fn run_image_records_multiple_rows_and_edge_runs() {
    let mask = mask_frame(
        6,
        4,
        3,
        &[
            255, 255, 0, 0, 64, 255, //
            0, 0, 0, 0, 0, 0, //
            1, 0, 7, 8, 0, 9, //
            0, 42, 42, 42, 42, 42,
        ],
    );
    let runs = RunImage::from_mask(&mask).expect("run image");

    assert_eq!(
        runs.runs(),
        &[
            BinaryRun {
                y: 0,
                start_x: 0,
                end_x: 2,
            },
            BinaryRun {
                y: 0,
                start_x: 4,
                end_x: 6,
            },
            BinaryRun {
                y: 2,
                start_x: 0,
                end_x: 1,
            },
            BinaryRun {
                y: 2,
                start_x: 2,
                end_x: 4,
            },
            BinaryRun {
                y: 2,
                start_x: 5,
                end_x: 6,
            },
            BinaryRun {
                y: 3,
                start_x: 1,
                end_x: 6,
            },
        ]
    );
    assert_eq!(runs.row_offsets(), &[0, 2, 2, 5, 6]);
    assert_eq!(runs.row_runs(1), &[]);
    assert_eq!(runs.row_runs(4), &[]);
}

#[test]
fn run_image_round_trips_to_binary_mask() {
    let src = mask_frame(
        4,
        3,
        5,
        &[
            0, 10, 20, 0, //
            30, 0, 0, 40, //
            50, 60, 70, 80,
        ],
    );
    let runs = RunImage::from_mask(&src).expect("run image");
    let mut dst = mask_frame(4, 3, 7, &[123; 12]);

    runs.write_mask(&mut dst).expect("write mask");

    assert_eq!(
        visible_mask_bytes(&dst, 4, 3),
        vec![
            0, 255, 255, 0, //
            255, 0, 0, 255, //
            255, 255, 255, 255,
        ]
    );
}

#[test]
fn push_run_maintains_row_offsets_with_empty_rows() {
    let mut runs = RunImage::new(8, 5);
    runs.push_run(BinaryRun {
        y: 2,
        start_x: 1,
        end_x: 3,
    })
    .expect("first run");
    runs.push_run(BinaryRun {
        y: 4,
        start_x: 0,
        end_x: 8,
    })
    .expect("second run");

    assert_eq!(runs.row_offsets(), &[0, 0, 0, 1, 1, 2]);
    assert_eq!(
        runs.row_runs(2),
        &[BinaryRun {
            y: 2,
            start_x: 1,
            end_x: 3,
        }]
    );
    assert!(runs.row_runs(3).is_empty());
}

#[test]
fn push_run_rejects_out_of_order_or_invalid_runs() {
    let mut runs = RunImage::new(4, 2);
    assert!(
        runs.push_run(BinaryRun {
            y: 0,
            start_x: 1,
            end_x: 3,
        })
        .is_ok()
    );
    assert!(
        runs.push_run(BinaryRun {
            y: 0,
            start_x: 2,
            end_x: 4,
        })
        .is_err()
    );
    assert!(
        runs.push_run(BinaryRun {
            y: 2,
            start_x: 0,
            end_x: 1,
        })
        .is_err()
    );
    assert!(
        runs.push_run(BinaryRun {
            y: 1,
            start_x: 2,
            end_x: 2,
        })
        .is_err()
    );
}

#[test]
fn connected_components_accepts_run_image_input() {
    let mask = mask_frame(
        6,
        4,
        1,
        &[
            255, 255, 0, 0, 0, 0, //
            0, 255, 0, 0, 255, 255, //
            0, 0, 0, 0, 255, 0, //
            255, 0, 0, 0, 0, 0,
        ],
    );
    let runs = RunImage::from_mask(&mask).expect("run image");
    let mut from_mask =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);
    let mut from_runs =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);

    let expected = from_mask
        .apply_run_length_without_label_image(ConnectedComponentsArgs { mask: &mask })
        .expect("mask ccl")
        .clone();
    let actual = from_runs
        .apply_run_image_without_label_image(&runs)
        .expect("run ccl")
        .clone();

    assert_eq!(actual.items, expected.items);
    assert_eq!(
        from_runs.diagnostics().run_count,
        from_mask.diagnostics().run_count
    );
}

#[test]
fn connected_components_filters_run_image_input_like_mask_input() {
    let mask = mask_frame(
        7,
        4,
        1,
        &[
            255, 255, 0, 0, 0, 0, 0, //
            255, 255, 0, 0, 255, 255, 255, //
            0, 0, 0, 0, 255, 255, 255, //
            255, 0, 0, 0, 0, 0, 0,
        ],
    );
    let filter = ComponentFilterConfig {
        min_area: Some(4),
        ..ComponentFilterConfig::default()
    };
    let runs = RunImage::from_mask(&mask).expect("run image");
    let mut from_mask =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);
    let mut from_runs =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);

    let expected = from_mask
        .apply_without_label_image_with_component_filter(
            ConnectedComponentsArgs { mask: &mask },
            filter,
        )
        .expect("mask ccl")
        .clone();
    let actual = from_runs
        .apply_run_image_without_label_image_with_component_filter(&runs, filter)
        .expect("run ccl")
        .clone();

    assert_eq!(actual.items, expected.items);
    assert_eq!(
        from_runs.diagnostics().component_count,
        from_mask.diagnostics().component_count
    );
}

/// Past 65534 components the online filtered route falls back to 32-bit
/// labels; the filter still applies there, numbering the kept components
/// from 1 as the online route does.
#[test]
fn run_length_component_filter_holds_past_65534_components() {
    let (w, h) = (520usize, 512usize);
    let mut pixels = vec![0u8; w * h];
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            pixels[y * w + x] = 255;
        }
    }
    for y in 100..104 {
        for x in 100..105 {
            pixels[y * w + x] = 255;
        }
    }
    let mask = mask_frame(w as u32, h as u32, 0, &pixels);
    let filter = ComponentFilterConfig {
        min_area: Some(4),
        ..ComponentFilterConfig::default()
    };
    let mut all = ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);
    let all = all
        .apply_without_label_image(ConnectedComponentsArgs { mask: &mask })
        .expect("ccl")
        .clone();
    assert!(all.items.len() > 65534);
    let expected: Vec<Component> = all
        .items
        .iter()
        .filter(|c| c.area >= 4)
        .enumerate()
        .map(|(index, c)| Component {
            label: index as u32 + 1,
            ..*c
        })
        .collect();
    assert_eq!(expected.len(), 1);

    let mut filtered = ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);
    let filtered = filtered
        .apply_without_label_image_with_component_filter(
            ConnectedComponentsArgs { mask: &mask },
            filter,
        )
        .expect("filtered ccl")
        .clone();
    assert_eq!(filtered.items, expected);
}

fn mask_frame(width: u32, height: u32, stride_padding: usize, pixels: &[u8]) -> MaskFrame {
    let mut mask = FrameFixture::new(FixtureSize { width, height })
        .stride_padding(stride_padding)
        .build_mask()
        .expect("mask");
    {
        let mut write = mask.as_frame_mut().write().expect("write");
        let plane = write.plane(0).expect("plane");
        let stride = plane.stride;
        let width = width as usize;
        for (index, value) in pixels.iter().enumerate() {
            let y = index / width;
            let x = index % width;
            plane.data[y * stride + x] = *value;
        }
    }
    mask
}

fn visible_mask_bytes(mask: &MaskFrame, width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height);
    let plane = mask.as_frame().planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride;
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}
