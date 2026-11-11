use super::*;

fn p(x: i32, y: i32) -> PointI {
    PointI { x, y }
}

/// The edge length from the exact difference, as the scalar defines it.
fn edge(a: PointI, b: PointI) -> f32 {
    let dx = (f64::from(a.x) - f64::from(b.x)) as f32;
    let dy = (f64::from(a.y) - f64::from(b.y)) as f32;
    (dx * dx + dy * dy).sqrt()
}

/// Points across the whole `i32` range: differences past `i32` on both
/// axes, enough of them for every vector route's groups and tail.
fn wide_path() -> Vec<PointI> {
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut out = vec![p(i32::MIN, i32::MAX), p(i32::MAX, i32::MIN), p(0, 0)];
    for _ in 0..37 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.push(p(state as i32, (state >> 32) as i32));
    }
    out.push(p(-5, 7));
    out.push(p(i32::MAX, i32::MAX));
    out
}

/// Perimeters take each edge from its exact difference on every route,
/// in order; in-range paths are unchanged.
#[test]
fn perimeters_take_exact_differences_across_the_i32_range() {
    for points in [
        wide_path(),
        wide_path()[..9].to_vec(),
        wide_path()[2..].to_vec(),
    ] {
        let mut expected = 0.0f32;
        for pair in points.windows(2) {
            expected += edge(pair[0], pair[1]);
        }
        assert_eq!(
            polygon_perimeter(&points, false).to_bits(),
            expected.to_bits()
        );
        expected += edge(points[points.len() - 1], points[0]);
        assert_eq!(
            polygon_perimeter(&points, true).to_bits(),
            expected.to_bits()
        );
    }
}

/// The shoelace sum in `i128`: the `i32` square's doubled area is
/// `2 (2^32 - 1)^2`, past what an `i64` sum holds.
#[test]
fn polygon_area_holds_its_sum_across_the_i32_range() {
    let span = (1u128 << 32) - 1;
    let square = [
        p(i32::MIN, i32::MIN),
        p(i32::MAX, i32::MIN),
        p(i32::MAX, i32::MAX),
        p(i32::MIN, i32::MAX),
    ];
    assert_eq!(polygon_area(&square), (2 * span * span) as f32 * 0.5);
    let triangle = [
        p(i32::MIN, i32::MIN),
        p(i32::MAX, i32::MIN),
        p(i32::MAX, i32::MAX),
    ];
    assert_eq!(polygon_area(&triangle), (span * span) as f32 * 0.5);
}

/// Hulls, convexity and the quad's farthest pair compare exact cross
/// products and squared distances, so points across the `i32` range keep
/// their geometry.
#[test]
fn hulls_and_convexity_hold_across_the_i32_range() {
    let square = vec![
        p(i32::MIN, i32::MIN),
        p(i32::MAX, i32::MIN),
        p(i32::MAX, i32::MAX),
        p(i32::MIN, i32::MAX),
    ];
    let mut inside = square.clone();
    inside.extend([p(0, 0), p(-7, 1 << 30), p(i32::MAX - 1, 0)]);
    let hull = convex_hull(&Contour { points: inside });
    let mut got = hull.points.clone();
    got.sort_unstable_by_key(|q| (q.x, q.y));
    let mut want = square.clone();
    want.sort_unstable_by_key(|q| (q.x, q.y));
    assert_eq!(got, want);
    assert!(polygon_is_convex(&square));
    let dented = vec![
        p(i32::MIN, i32::MIN),
        p(0, i32::MIN + 1),
        p(i32::MAX, i32::MIN),
        p(i32::MAX, i32::MAX),
        p(i32::MIN, i32::MAX),
    ];
    assert!(!polygon_is_convex(&dented));
}

/// `min_area_rect` takes each hull edge's angle from its exact difference.
#[test]
fn min_area_rect_takes_exact_edge_angles_across_the_i32_range() {
    let square = Contour {
        points: vec![
            p(i32::MIN, i32::MIN),
            p(i32::MAX, i32::MIN),
            p(i32::MAX, i32::MAX),
            p(i32::MIN, i32::MAX),
        ],
    };
    let rect = crate::min_area_rect(&square).expect("rect");
    let side = 4_294_967_296.0f32;
    assert_eq!(rect.size.width, side);
    assert_eq!(rect.size.height, side);
    assert_eq!(rect.angle_degrees.rem_euclid(90.0), 0.0);
}

/// The sliver completion measures sides from exact differences: a side
/// `i32::MAX` apart is the major side, not a wrapped one-pixel side.
#[test]
fn sliver_completion_measures_exact_sides_across_the_i32_range() {
    let builder = crate::SliverDiagonalCompletionBuilder::default();
    let mut out = Vec::new();
    let report = builder.append_into(
        crate::SliverDiagonalCompletionArgs {
            corners: [
                p(i32::MIN, 0),
                p(i32::MAX, 0),
                p(i32::MAX, 1),
                p(i32::MIN, 1),
            ],
        },
        &mut Default::default(),
        &mut out,
    );
    assert_eq!(report.variants, 2);
    assert_eq!(out[0].corners[1], p(i32::MAX, 0));
    assert_eq!(out[0].corners[3], p(i32::MIN, 0));
}
