use super::*;
use eidos_core::{EidosError, FourCc, MotionMask};
use eidos_mask::{Component, Components};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

#[test]
fn motion_energy_summary_reports_empty_mask() {
    let mask = motion_mask(3, 2, 1);

    let summary = summarize_motion_energy(&mask).expect("summary");

    assert_eq!(summary.width, 3);
    assert_eq!(summary.height, 2);
    assert_eq!(summary.total_pixels, 6);
    assert_eq!(summary.active_pixels, 0);
    assert_eq!(summary.energy_sum, 0);
    assert_eq!(summary.active_fraction, 0.0);
    assert_eq!(summary.mean_energy, 0.0);
    assert_eq!(summary.centroid, None);
    assert_eq!(summary.bounds, None);
}

#[test]
fn motion_energy_summary_counts_energy_bounds_and_centroid() {
    let mut mask = motion_mask(4, 3, 2);
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| match y {
            0 => row.data()[1] = 128,
            1 => row.data()[2] = 255,
            2 => row.data()[3] = 64,
            _ => {}
        });

    let summary = summarize_motion_energy(&mask).expect("summary");

    assert_eq!(summary.total_pixels, 12);
    assert_eq!(summary.active_pixels, 3);
    assert_eq!(summary.energy_sum, 447);
    assert_eq!(
        summary.bounds,
        Some(MotionBounds {
            min_x: 1,
            min_y: 0,
            max_x: 3,
            max_y: 2,
        })
    );
    assert!((summary.active_fraction - 0.25).abs() < 1e-6);
    assert!((summary.mean_energy - (447.0 / (12.0 * 255.0))).abs() < 1e-6);
    let (cx, cy) = summary.centroid.expect("centroid");
    assert!((cx - ((128.0 + 510.0 + 192.0) / 447.0)).abs() < 1e-6);
    assert!((cy - ((255.0 + 128.0) / 447.0)).abs() < 1e-6);

    let plane = mask.as_frame().planes().pop().expect("plane");
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
}

#[test]
fn motion_region_handoff_and_lifecycle_defaults_are_available() {
    let mut mask = motion_mask(4, 2, 0);
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data()[0] = 255;
                row.data()[1] = 255;
            } else {
                row.data()[3] = 255;
            }
        });

    let regions = motion_regions(&mask).expect("regions");
    assert_eq!(regions.items.len(), 2);
    assert_eq!(regions.items[0].area, 2);
    assert_eq!(regions.items[1].area, 1);
    assert_eq!(
        motion_region_lifecycle_defaults(),
        MotionRegionLifecycleConfig::default()
    );
}

#[test]
fn motion_energy_summary_rejects_wrong_mask_format() {
    let mask = MotionMask::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(FixtureFormat::Bgr3)
        .build()
        .expect("frame"),
    );

    let err = summarize_motion_energy(&mask).expect_err("wrong format should fail");

    assert!(matches!(
        err,
        EidosError::InvalidRasterRole {
            fourcc: FourCc::BGR3,
            ..
        }
    ));
}

#[test]
fn motion_region_merge_combines_nearby_component_bounds() {
    let components = Components {
        items: vec![
            Component {
                label: 1,
                area: 1,
                min_x: 0,
                min_y: 0,
                max_x: 0,
                max_y: 0,
            },
            Component {
                label: 2,
                area: 1,
                min_x: 2,
                min_y: 0,
                max_x: 2,
                max_y: 0,
            },
        ],
    };

    let merged = merge_motion_regions(
        &components,
        MotionRegionLifecycleConfig {
            merge_distance: 2,
            max_missing_frames: 3,
        },
    );

    assert_eq!(merged.items.len(), 1);
    assert_eq!(merged.items[0].area, 2);
    assert_eq!(merged.items[0].min_x, 0);
    assert_eq!(merged.items[0].max_x, 2);
}

#[test]
fn motion_region_lifecycle_matches_creates_and_removes_tracks() {
    let first_components = Components {
        items: vec![
            Component {
                label: 1,
                area: 1,
                min_x: 0,
                min_y: 0,
                max_x: 0,
                max_y: 0,
            },
            Component {
                label: 2,
                area: 1,
                min_x: 20,
                min_y: 0,
                max_x: 20,
                max_y: 0,
            },
        ],
    };
    let mut tracks = MotionRegionTracks::default();
    let mut next_id = 10;
    let config = MotionRegionLifecycleConfig {
        max_missing_frames: 0,
        merge_distance: 2,
    };

    let created =
        update_motion_region_lifecycle(&mut tracks, &first_components, config, &mut next_id);

    assert_eq!(
        created,
        MotionRegionLifecycleReport {
            matched: 0,
            created: 2,
            removed: 0,
        }
    );
    assert_eq!(tracks.items.len(), 2);
    assert_eq!(tracks.items[0].id, 10);
    assert_eq!(next_id, 12);

    let second_components = Components {
        items: vec![Component {
            label: 3,
            area: 1,
            min_x: 1,
            min_y: 0,
            max_x: 1,
            max_y: 0,
        }],
    };

    let report =
        update_motion_region_lifecycle(&mut tracks, &second_components, config, &mut next_id);

    assert_eq!(
        report,
        MotionRegionLifecycleReport {
            matched: 1,
            created: 0,
            removed: 1,
        }
    );
    assert_eq!(tracks.items.len(), 1);
    assert_eq!(tracks.items[0].id, 10);
    assert_eq!(tracks.items[0].age_frames, 2);
    assert!(tracks.items[0].active);
}
