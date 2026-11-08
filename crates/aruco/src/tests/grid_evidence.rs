use crate::{ArucoDictionaryKind, BitGrid, dictionary, lookup_marker_bytes, marker_bit};

#[test]
fn marker_bit_reads_payload_msb_first() {
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let lookup = dictionary.compact_lookup_table();
    let bytes = lookup_marker_bytes(&lookup, 0, 0).expect("marker bytes");
    let grid = BitGrid::from_marker(dictionary, 0, 0).expect("grid");

    for y in 0..4 {
        for x in 0..4 {
            let index = y * 4 + x;
            assert_eq!(marker_bit(bytes, index), grid.bit(x, y));
        }
    }
}
