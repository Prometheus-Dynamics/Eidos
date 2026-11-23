use super::borrowed::allocations_during;
use super::*;

#[test]
fn box_downscale_and_pyramid_match_2x2_average_and_zero_alloc_into() {
    // 8x6 luma with known values.
    let mut pixels = Vec::with_capacity(8 * 6);
    for y in 0..6u8 {
        for x in 0..8u8 {
            pixels.push(y * 32 + x * 4);
        }
    }
    let src = from_bytes(FourCc::GREY, 8, 6, &pixels).expect("src");

    let half = box_downscale_luma(&src, 16).expect("downscale");
    assert_eq!(half.format().code, FourCc::GREY);
    assert_eq!(half.format().resolution.width.get(), 4);
    assert_eq!(half.format().resolution.height.get(), 3);
    assert!(half.layouts()[0].stride.is_multiple_of(16));

    // Verify 2x2 box average (rounding as box2_row does: (a+b+c+d+2)>>2 or floor;
    // compare against eidos_core::box2_row directly).
    let rows = half.luma_rows().expect("half rows");
    for y in 0..3 {
        let mut expected = [0u8; 4];
        eidos_core::box2_row(
            &pixels[(y * 2) * 8..(y * 2 + 1) * 8],
            &pixels[(y * 2 + 1) * 8..(y * 2 + 2) * 8],
            &mut expected,
            4,
        );
        assert_eq!(rows.row(y).expect("row").data(), &expected);
    }
    drop(rows);

    // Zero-alloc into pre-allocated dst.
    let mut dst = allocate(FourCc::GREY, 4, 3).expect("dst");
    box_downscale_luma_into(&src, &mut dst).expect("warm");
    let (allocs, res) = allocations_during(|| box_downscale_luma_into(&src, &mut dst));
    res.expect("downscale into");
    assert_eq!(allocs, 0, "box_downscale_luma_into must not allocate");
    assert_eq!(
        dst.to_visible_vec().expect("dst vec"),
        half.to_visible_vec().expect("half vec")
    );

    // Build pyramid of 2 levels: 8x6 -> 4x3 -> 2x1.
    let mut pyr = build_box_pyramid(&src, 2, 1).expect("pyramid");
    assert_eq!(pyr.len(), 2);
    assert!(!pyr.is_empty());
    assert!(pyr.level(0).is_none());
    assert_eq!(pyr.level(1).expect("L1").format().resolution.width.get(), 4);
    assert_eq!(pyr.level(2).expect("L2").format().resolution.width.get(), 2);
    assert_eq!(
        pyr.level(2).expect("L2").format().resolution.height.get(),
        1
    );
    assert!(pyr.level(3).is_none());
    assert_eq!(pyr.as_slice().len(), 2);
    pyr.clear();
    assert!(pyr.is_empty());
}
