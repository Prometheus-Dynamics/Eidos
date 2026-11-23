use super::*;
use eidos_core::{EidosError, FourCc, FrameLeaseCompat as _, MotionMask};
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
fn motion_regions_match_full_mask_four_connected_oracle() {
    crate::accel::conform_scalar(&["eidos.motion.extract_regions"], || {
        let mut mask = motion_mask(7, 5, 3);
        mask.as_frame_mut()
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                let data = row.data();
                match y {
                    0 => {
                        data[0] = 255;
                        data[1] = 255;
                        data[5] = 80;
                    }
                    1 => {
                        data[1] = 200;
                        data[3] = 90;
                        data[5] = 90;
                    }
                    2 => {
                        data[3] = 120;
                        data[4] = 120;
                    }
                    3 => {
                        data[0] = 70;
                        data[4] = 140;
                    }
                    4 => {
                        data[0] = 60;
                        data[6] = 220;
                    }
                    _ => {}
                }
            });

        let mut actual = motion_regions(&mask).expect("regions").items;
        actual.sort_by_key(component_sort_key);
        let expected = four_connected_motion_components(&mask);

        assert_eq!(actual, expected);

        let plane = mask.as_frame().planes().pop().expect("plane");
        assert_eq!(&plane.data()[7..10], &[0xA5, 0xA5, 0xA5]);
    });
}

#[test]
fn motion_summary_and_regions_match_one_column_oracles_without_touching_padding() {
    let mut mask = motion_mask(1, 5, 3);
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = match y {
                0 => 30,
                1 => 0,
                2 => 200,
                3 => 160,
                4 => 0,
                _ => unreachable!(),
            };
        });

    let summary = summarize_motion_energy(&mask).expect("summary");
    assert_eq!(summary.width, 1);
    assert_eq!(summary.height, 5);
    assert_eq!(summary.total_pixels, 5);
    assert_eq!(summary.active_pixels, 3);
    assert_eq!(summary.energy_sum, 390);
    assert_eq!(
        summary.bounds,
        Some(MotionBounds {
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 3,
        })
    );
    assert!((summary.active_fraction - 0.6).abs() < 1e-6);
    assert!((summary.mean_energy - (390.0 / (5.0 * 255.0))).abs() < 1e-6);
    let (cx, cy) = summary.centroid.expect("centroid");
    assert_eq!(cx, 0.0);
    assert!((cy - ((400.0 + 480.0) / 390.0)).abs() < 1e-6);

    let mut actual = motion_regions(&mask).expect("regions").items;
    actual.sort_by_key(component_sort_key);
    assert_eq!(actual, four_connected_motion_components(&mask));

    let plane = mask.as_frame().planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..5 {
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + 4],
            &[0xA5, 0xA5, 0xA5],
            "padding row {y}"
        );
    }
}

#[test]
fn motion_regions_into_reuses_video_loop_workspace() {
    let mut mask = motion_mask(7, 5, 3);
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let data = row.data();
            match y {
                0 => {
                    data[0] = 255;
                    data[1] = 255;
                    data[5] = 80;
                }
                1 => {
                    data[1] = 200;
                    data[3] = 90;
                    data[5] = 90;
                }
                2 => {
                    data[3] = 120;
                    data[4] = 120;
                }
                3 => {
                    data[0] = 70;
                    data[4] = 140;
                }
                4 => {
                    data[0] = 60;
                    data[6] = 220;
                }
                _ => {}
            }
        });

    let mut workspace = MotionRegionWorkspace::new();
    let mut output = Components::default();
    motion_regions_into(&mask, &mut output, &mut workspace).expect("first regions");
    output.items.sort_by_key(component_sort_key);
    assert_eq!(output.items, four_connected_motion_components(&mask));
    let output_capacity = output.items.capacity();
    let workspace_capacities = workspace.capacities();
    assert!(workspace_capacities.runs > 0);
    assert!(workspace_capacities.parents > 0);
    assert!(workspace_capacities.root_to_component > 0);

    motion_regions_into(&mask, &mut output, &mut workspace).expect("second regions");
    assert_eq!(output.items.capacity(), output_capacity);
    assert_eq!(workspace.capacities(), workspace_capacities);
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
fn motion_region_merge_into_reuses_output_components() {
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
    let config = MotionRegionLifecycleConfig {
        merge_distance: 2,
        max_missing_frames: 3,
    };
    let mut merged = Components::default();

    merge_motion_regions_into(&components, config, &mut merged);
    let capacity = merged.items.capacity();
    assert_eq!(merged.items.len(), 1);

    merge_motion_regions_into(&components, config, &mut merged);
    assert_eq!(merged.items.capacity(), capacity);
    assert_eq!(merged.items.len(), 1);
    assert_eq!(merged.items[0].area, 2);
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

#[test]
fn motion_region_lifecycle_workspace_reuses_match_state() {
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
    let mut workspace = MotionRegionLifecycleWorkspace::new();

    let created = update_motion_region_lifecycle_with_workspace(
        &mut tracks,
        &components,
        config,
        &mut next_id,
        &mut workspace,
    );
    assert_eq!(created.created, 2);
    let capacity = workspace.capacity();
    assert!(capacity >= components.items.len());

    let matched = update_motion_region_lifecycle_with_workspace(
        &mut tracks,
        &components,
        config,
        &mut next_id,
        &mut workspace,
    );
    assert_eq!(matched.matched, 2);
    assert_eq!(workspace.capacity(), capacity);
}

fn four_connected_motion_components(mask: &MotionMask) -> Vec<Component> {
    let rows = mask.as_frame().visible_rows(0).expect("rows");
    let width = rows.row_bytes();
    let height = rows.len();
    let mut active = vec![false; width * height];
    for y in 0..height {
        let row = rows.row(y).expect("row");
        for x in 0..width {
            active[y * width + x] = row.data()[x] != 0;
        }
    }

    let mut visited = vec![false; active.len()];
    let mut components = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let start = y * width + x;
            if !active[start] || visited[start] {
                continue;
            }
            let mut queue = std::collections::VecDeque::from([(x, y)]);
            visited[start] = true;
            let mut area = 0u32;
            let mut min_x = x as u32;
            let mut min_y = y as u32;
            let mut max_x = x as u32;
            let mut max_y = y as u32;

            while let Some((cx, cy)) = queue.pop_front() {
                area += 1;
                min_x = min_x.min(cx as u32);
                min_y = min_y.min(cy as u32);
                max_x = max_x.max(cx as u32);
                max_y = max_y.max(cy as u32);

                let neighbors = [
                    cx.checked_sub(1).map(|nx| (nx, cy)),
                    (cx + 1 < width).then_some((cx + 1, cy)),
                    cy.checked_sub(1).map(|ny| (cx, ny)),
                    (cy + 1 < height).then_some((cx, cy + 1)),
                ];
                for neighbor in neighbors.into_iter().flatten() {
                    let index = neighbor.1 * width + neighbor.0;
                    if active[index] && !visited[index] {
                        visited[index] = true;
                        queue.push_back(neighbor);
                    }
                }
            }

            components.push(Component {
                label: 0,
                area,
                min_x,
                min_y,
                max_x,
                max_y,
            });
        }
    }

    components.sort_by_key(component_sort_key);
    for (index, component) in components.iter_mut().enumerate() {
        component.label = index.saturating_add(1) as u32;
    }
    components
}

fn component_sort_key(component: &Component) -> (u32, u32, u32, u32, u32) {
    (
        component.min_y,
        component.min_x,
        component.max_y,
        component.max_x,
        component.area,
    )
}
