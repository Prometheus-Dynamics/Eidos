use super::*;
use eidos_test_fixtures::{FixtureSize, FrameFixture};

#[test]
fn connected_components_empty_mask_ignores_padding() {
    let mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .stride_padding(4)
    .build_mask()
    .expect("mask");
    let mut components = ConnectedComponents::new();

    let found = components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components")
        .clone();

    assert!(found.items.is_empty());
    assert_eq!(components.labels(), &[0, 0, 0, 0, 0, 0]);
}

#[test]
fn connected_components_labels_single_rectangle() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=2).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut components = ConnectedComponents::new();

    let found = components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components")
        .clone();

    assert_eq!(
        found.items,
        vec![Component {
            label: 1,
            area: 6,
            min_x: 1,
            min_y: 1,
            max_x: 3,
            max_y: 2,
        }]
    );
    assert_eq!(found.items[0].width(), 3);
    assert_eq!(found.items[0].height(), 2);
    assert_eq!(components.label_at(5, 0, 0), Some(0));
    assert_eq!(components.label_at(5, 1, 1), Some(1));
    assert_eq!(components.label_at(5, 3, 2), Some(1));
}

#[test]
fn connected_components_assigns_stable_labels_to_separate_blobs() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 6,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y <= 1 {
                row.data()[0] = 255;
            }
            if y >= 1 {
                row.data()[4..=5].fill(255);
            }
        });
    let mut components = ConnectedComponents::new();

    let found = components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components")
        .clone();

    assert_eq!(
        found.items,
        vec![
            Component {
                label: 1,
                area: 2,
                min_x: 0,
                min_y: 0,
                max_x: 0,
                max_y: 1,
            },
            Component {
                label: 2,
                area: 4,
                min_x: 4,
                min_y: 1,
                max_x: 5,
                max_y: 2,
            },
        ]
    );
    assert_eq!(components.label_at(6, 0, 0), Some(1));
    assert_eq!(components.label_at(6, 4, 1), Some(2));
    assert_eq!(components.label_at(6, 3, 1), Some(0));
}

#[test]
fn connected_components_treats_diagonal_touch_as_separate() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[y] = 255;
        });
    let mut components = ConnectedComponents::new();

    let found = components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components")
        .clone();

    assert_eq!(found.items.len(), 3);
    assert_eq!(found.items[0].label, 1);
    assert_eq!(found.items[1].label, 2);
    assert_eq!(found.items[2].label, 3);
    assert!(found.items.iter().all(|component| component.area == 1));
}

#[test]
fn connected_components_exposes_four_and_eight_connectivity_policy() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[y] = 255;
        });

    let mut four = ConnectedComponents::with_connectivity(Connectivity::Four);
    assert_eq!(four.connectivity(), Connectivity::Four);
    assert_eq!(
        four.apply(ConnectedComponentsArgs { mask: &mask })
            .expect("four")
            .items
            .len(),
        3
    );

    let mut eight = ConnectedComponents::with_connectivity(Connectivity::Eight);
    assert_eq!(eight.connectivity(), Connectivity::Eight);
    assert_eq!(
        eight
            .apply(ConnectedComponentsArgs { mask: &mask })
            .expect("eight")
            .items
            .len(),
        1
    );
}

#[test]
fn run_length_connected_components_matches_flood_fill_labels() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 4,
    })
    .stride_padding(3)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| match y {
            0 => {
                row.data()[1..=3].fill(255);
                row.data()[6] = 255;
            }
            1 => {
                row.data()[2..=4].fill(255);
                row.data()[6] = 255;
            }
            2 => {
                row.data()[0] = 255;
                row.data()[7] = 255;
            }
            3 => {
                row.data()[0..=1].fill(255);
            }
            _ => {}
        });

    let mut flood = ConnectedComponents::new();
    let flood_found = flood
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("flood")
        .clone();
    let flood_labels = flood.labels().to_vec();

    let mut rle = ConnectedComponents::new();
    let rle_found = rle
        .apply_run_length(ConnectedComponentsArgs { mask: &mask })
        .expect("rle")
        .clone();

    assert_eq!(rle_found, flood_found);
    assert_eq!(rle.labels(), flood_labels);
}

#[test]
fn run_length_connected_components_respects_eight_connectivity() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[y] = 255;
        });

    let mut four = ConnectedComponents::with_connectivity(Connectivity::Four);
    assert_eq!(
        four.apply_run_length(ConnectedComponentsArgs { mask: &mask })
            .expect("four")
            .items
            .len(),
        3
    );

    let mut eight = ConnectedComponents::with_connectivity(Connectivity::Eight);
    let found = eight
        .apply_run_length(ConnectedComponentsArgs { mask: &mask })
        .expect("eight")
        .clone();

    assert_eq!(
        found.items,
        vec![Component {
            label: 1,
            area: 3,
            min_x: 0,
            min_y: 0,
            max_x: 2,
            max_y: 2,
        }]
    );
    assert_eq!(eight.labels(), &[1, 0, 0, 0, 1, 0, 0, 0, 1]);
}

#[test]
fn connected_components_exports_u32_label_image() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[y] = 255;
            row.data()[3] = 255;
        });
    let mut components = ConnectedComponents::new();
    components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components");

    let format = components.label_image_format();
    assert_eq!(format.storage, LabelStorage::U32);
    let labels = components.label_image();
    assert_eq!(labels.width, 4);
    assert_eq!(labels.height, 2);
    assert_eq!(labels.labels.len(), 8);
    assert_eq!(labels.labels[0], 1);
    assert_eq!(labels.labels[3], 2);
}

#[test]
fn component_filter_removes_noise_in_place() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data()[0] = 255;
            }
            if (1..=2).contains(&y) {
                row.data()[2..=3].fill(255);
            }
        });
    let before_ptr = mask
        .as_frame()
        .planes()
        .pop()
        .expect("plane")
        .data()
        .as_ptr();
    let mut components = ConnectedComponents::new();
    components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components");

    components
        .filter_mask(
            ComponentFilterConfig {
                min_area: Some(2),
                ..ComponentFilterConfig::default()
            },
            ComponentFilterArgs { mask: &mut mask },
        )
        .expect("filter");

    let plane = mask.as_frame().planes().pop().expect("plane");
    assert_eq!(plane.data().as_ptr(), before_ptr);
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..10], &[0, 0, 255, 255, 0]);
    assert_eq!(&plane.data()[10..15], &[0, 0, 255, 255, 0]);
}

#[test]
fn component_features_include_moments_and_shape_metrics() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=2).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut components = ConnectedComponents::new();
    components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components");

    let mut features = ComponentFeatures::new();
    let features = features.apply(&components, 1);
    assert_eq!(features.len(), 1);
    let feature = features[0];
    assert_eq!(feature.area, 6);
    assert_eq!(feature.bounds, (1, 1, 3, 2));
    assert_eq!(feature.centroid, (2.0, 1.5));
    assert_eq!(feature.raw_moments.m00, 6);
    assert_eq!(feature.raw_moments.m10, 12);
    assert_eq!(feature.raw_moments.m01, 9);
    assert_eq!(feature.extent, 1.0);
    assert_eq!(feature.aspect_ratio, 1.5);
    assert!(feature.normalized_moments.mu20 > 0.0);
}

#[test]
fn component_filters_can_keep_remove_labels_and_keep_top_n() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 7,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = 255;
            if y >= 1 {
                row.data()[3..=4].fill(255);
            }
            row.data()[6] = 255;
        });
    let mut components = ConnectedComponents::new();
    components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components");
    assert_eq!(components.label_at(7, 0, 0), Some(1));
    assert_eq!(components.label_at(7, 6, 0), Some(2));
    assert_eq!(components.label_at(7, 3, 1), Some(3));

    let mut keep = mask;
    components
        .keep_labels(&[3], ComponentFilterArgs { mask: &mut keep })
        .expect("keep labels");
    let rows = keep.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).unwrap().data(), &[0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(rows.row(1).unwrap().data(), &[0, 0, 0, 255, 255, 0, 0]);

    let mut remove = FrameFixture::new(FixtureSize {
        width: 7,
        height: 3,
    })
    .build_mask()
    .expect("remove");
    MaskCopy::new()
        .apply(MaskCopyArgs {
            src: &keep,
            dst: &mut remove,
            roi: None,
        })
        .expect("copy");
    components
        .remove_labels(&[3], ComponentFilterArgs { mask: &mut remove })
        .expect("remove labels");
    assert!(
        remove
            .as_frame()
            .planes()
            .pop()
            .unwrap()
            .data()
            .iter()
            .all(|value| *value == 0)
    );

    let mut top = FrameFixture::new(FixtureSize {
        width: 7,
        height: 3,
    })
    .build_mask()
    .expect("top");
    top.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = 255;
            if y >= 1 {
                row.data()[3..=4].fill(255);
            }
            row.data()[6] = 255;
        });
    components
        .keep_top_n_by_area(1, ComponentFilterArgs { mask: &mut top })
        .expect("top n");
    let rows = top.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(1).unwrap().data(), &[0, 0, 0, 255, 255, 0, 0]);
    assert_eq!(rows.row(2).unwrap().data(), &[0, 0, 0, 255, 255, 0, 0]);
}
