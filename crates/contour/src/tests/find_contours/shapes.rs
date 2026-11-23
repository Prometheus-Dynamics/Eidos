use super::*;
use eidos_core::FrameLeaseCompat as _;

#[test]
fn contour_finder_keeps_separated_components_distinct() {
    let mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 255,
        high: 0,
    })
    .build_mask()
    .expect("mask");

    let contours = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 3);
    assert!(
        contours
            .items
            .iter()
            .all(|contour| contour.points.len() == 1)
    );
}

#[test]
fn contour_finder_defines_four_and_eight_connectivity() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[y] = 255;
        });

    let four = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &mask })
        .expect("four-connected contours")
        .clone();
    assert_eq!(four.items.len(), 2);

    let eight = ContourFinder::new(ContourFinderConfig {
        connectivity: ContourConnectivity::Eight,
        ..ContourFinderConfig::default()
    })
    .apply(ContourFinderArgs { mask: &mask })
    .expect("eight-connected contours")
    .clone();
    assert_eq!(eight.items.len(), 1);
}

#[test]
fn solid_mask_and_hole_shape_are_explicit() {
    let solid = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("solid mask");
    let solid_contours = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &solid })
        .expect("solid contours")
        .clone();
    assert_eq!(solid_contours.items.len(), 1);
    assert_eq!(solid_contours.items[0].points.len(), 8);

    let donut = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .mask_with_hole(
        RectI {
            x: 0,
            y: 0,
            width: 5,
            height: 5,
        },
        RectI {
            x: 2,
            y: 2,
            width: 1,
            height: 1,
        },
    )
    .build_mask()
    .expect("donut mask");
    let mut finder = ContourFinder::default();
    let donut_contours = finder
        .apply(ContourFinderArgs { mask: &donut })
        .expect("donut contours")
        .clone();
    let hierarchy = finder.hierarchy().to_vec();
    assert_eq!(donut_contours.items.len(), 2);
    assert_eq!(hierarchy.len(), 2);
    assert_eq!(finder.external_indices().collect::<Vec<_>>(), vec![0]);
    assert_eq!(finder.hole_indices().collect::<Vec<_>>(), vec![1]);
    assert_eq!(hierarchy[0].parent, None);
    assert_eq!(hierarchy[0].first_child, Some(1));
    assert_eq!(hierarchy[1].parent, Some(0));
    assert!(hierarchy[1].is_hole);
    assert!(
        donut_contours.items[0]
            .points
            .contains(&PointI { x: 2, y: 1 })
    );
    assert!(
        donut_contours.items[0]
            .points
            .contains(&PointI { x: 1, y: 2 })
    );
    assert_eq!(donut_contours.items[1].points.len(), 4);
}

#[test]
fn contour_finder_reports_multi_component_hole_hierarchy() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 5,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| match y {
            1 => {
                row.data()[1..=3].fill(255);
                row.data()[6] = 255;
            }
            2 => {
                row.data()[1] = 255;
                row.data()[3] = 255;
                row.data()[6] = 255;
            }
            3 => {
                row.data()[1..=3].fill(255);
                row.data()[6] = 255;
            }
            _ => {}
        });
    let mut finder = ContourFinder::default();

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();
    let hierarchy = finder.hierarchy().to_vec();
    let measurements = ContourMeasurer::new().apply(&contours).clone();
    let external = finder.external_indices().collect::<Vec<_>>();
    let holes = finder.hole_indices().collect::<Vec<_>>();

    assert_eq!(contours.items.len(), 3);
    assert_eq!(external.len(), 2);
    assert_eq!(holes.len(), 1);
    let hole = holes[0];
    let parent = hierarchy[hole].parent.expect("hole parent");
    assert!(external.contains(&parent));
    assert_eq!(hierarchy[parent].first_child, Some(hole));
    assert!(hierarchy[hole].is_hole);
    assert_eq!(
        measurements.items[parent].bounds,
        RectI {
            x: 1,
            y: 1,
            width: 3,
            height: 3,
        }
    );
    assert!(
        external
            .iter()
            .any(|&index| measurements.items[index].bounds
                == RectI {
                    x: 6,
                    y: 1,
                    width: 1,
                    height: 3,
                })
    );
}

#[test]
fn contour_finder_can_return_external_contours_only() {
    let donut = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .mask_with_hole(
        RectI {
            x: 0,
            y: 0,
            width: 5,
            height: 5,
        },
        RectI {
            x: 2,
            y: 2,
            width: 1,
            height: 1,
        },
    )
    .build_mask()
    .expect("donut mask");
    let mut finder = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &donut })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(finder.hierarchy().len(), 1);
    assert_eq!(finder.hierarchy()[0].first_child, None);
}

#[test]
fn diagonal_touching_pixels_use_four_connectivity() {
    let mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 255,
        high: 0,
    })
    .build_mask()
    .expect("mask");

    let contours = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 2);
}
