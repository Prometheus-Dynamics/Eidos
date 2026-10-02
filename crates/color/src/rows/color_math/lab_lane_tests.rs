use super::*;

#[test]
fn fused_xyz_scales_reproduce_the_unit_index_tables() {
    let lanes = lab_lane_tables();
    let xyz = rgb_to_xyz_unit_index_tables();
    let tables = [
        [&xyz.x_r, &xyz.x_g, &xyz.x_b],
        [&xyz.y_r, &xyz.y_g, &xyz.y_b],
        [&xyz.z_r, &xyz.z_g, &xyz.z_b],
    ];
    for (row, scales) in tables.iter().zip(lanes.scale) {
        for (table, scale) in row.iter().zip(scales) {
            for (value, &expected) in table.iter().enumerate() {
                let linear = f32::from_bits(lanes.linear[value]);
                assert_eq!((linear * scale + 0.5) as i32, expected, "value {value}");
            }
        }
    }
}
