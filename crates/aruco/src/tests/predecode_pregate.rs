use crate::{
    ArucoDictionaryKind, ArucoQuad, BitGrid, apriltag16h5_predecode_tables,
    build_dictionary_key_bits16, build_dictionary_min_hamming16, dictionary,
    predecode_grid_pregate_enabled, predecode_point_pregate_enabled,
    predecode_quad_grid_pregate_passes,
};
use eidos_geometry::PointI;

#[test]
fn predecode_pregate_tables_cover_apriltag16h5_payloads() {
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let lookup = dictionary.compact_lookup_table();
    let bits = build_dictionary_key_bits16(&lookup);
    let min_hamming = build_dictionary_min_hamming16(&lookup);
    let marker = lookup.entries[0];
    let key = (u16::from(marker.bytes[0]) << 8) | u16::from(marker.bytes[1]);

    assert!(predecode_grid_pregate_enabled(1, 0));
    assert!(predecode_grid_pregate_enabled(0, 1));
    assert!(!predecode_grid_pregate_enabled(0, 0));
    assert!(predecode_point_pregate_enabled(true, -1));
    assert!(predecode_point_pregate_enabled(false, 1));
    assert!(!predecode_point_pregate_enabled(false, -1));
    assert_ne!(bits.iter().filter(|word| **word != 0).count(), 0);
    assert_eq!(min_hamming[key as usize], 0);
}

#[test]
fn predecode_pregate_accepts_exact_apriltag16h5_payload() {
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let grid = BitGrid::from_marker(dictionary, 0, 0).expect("grid");
    let data = marker_image(&grid);
    let tables = apriltag16h5_predecode_tables();

    assert!(predecode_quad_grid_pregate_passes(
        &data,
        6,
        6,
        unit_quad_6x6(),
        100,
        1,
        true,
        -1,
        &tables.0,
        &tables.1,
    ));
}

#[test]
fn predecode_pregate_rejects_low_contrast_or_wrong_payload() {
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let grid = BitGrid::from_marker(dictionary, 0, 0).expect("grid");
    let mut data = marker_image(&grid);
    let tables = apriltag16h5_predecode_tables();

    assert!(!predecode_quad_grid_pregate_passes(
        &[0; 36],
        6,
        6,
        unit_quad_6x6(),
        100,
        1,
        true,
        -1,
        &tables.0,
        &tables.1,
    ));

    data[2 * 6 + 2] ^= 0xff;
    assert!(!predecode_quad_grid_pregate_passes(
        &data,
        6,
        6,
        unit_quad_6x6(),
        100,
        1,
        true,
        -1,
        &tables.0,
        &tables.1,
    ));
    assert!(predecode_quad_grid_pregate_passes(
        &data,
        6,
        6,
        unit_quad_6x6(),
        100,
        1,
        false,
        1,
        &tables.0,
        &tables.1,
    ));
}

fn marker_image(grid: &BitGrid) -> [u8; 36] {
    let mut data = [0u8; 36];
    for y in 0..4 {
        for x in 0..4 {
            data[(y + 1) * 6 + (x + 1)] = if grid.bit(x, y) { 255 } else { 0 };
        }
    }
    data
}

fn unit_quad_6x6() -> ArucoQuad {
    ArucoQuad {
        corners: [
            PointI { x: 0, y: 0 },
            PointI { x: 5, y: 0 },
            PointI { x: 5, y: 5 },
            PointI { x: 0, y: 5 },
        ],
    }
}
