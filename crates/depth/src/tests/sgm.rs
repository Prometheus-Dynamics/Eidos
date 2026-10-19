//! The SGM kernel against the paper's recurrence, path by path.

use crate::sgm::{PathRows, SgmPaths, aggregate};

/// The paper's sum over `offsets` (each path's previous pixel `p + offset`),
/// every path computed on its own in an order that visits the previous
/// pixel first.
fn reference(
    cost: &[u8],
    width: usize,
    height: usize,
    labels: usize,
    offsets: &[(isize, isize)],
    p1: i32,
    p2: i32,
) -> Vec<i32> {
    let mut sums = vec![0i32; cost.len()];
    for &(ox, oy) in offsets {
        let mut l = vec![0i32; cost.len()];
        let ys: Vec<usize> = if oy > 0 {
            (0..height).rev().collect()
        } else {
            (0..height).collect()
        };
        let xs: Vec<usize> = if ox > 0 {
            (0..width).rev().collect()
        } else {
            (0..width).collect()
        };
        for &y in &ys {
            for &x in &xs {
                let at = (y * width + x) * labels;
                let (px, py) = (x as isize + ox, y as isize + oy);
                let inside = px >= 0 && py >= 0 && px < width as isize && py < height as isize;
                for d in 0..labels {
                    let c = i32::from(cost[at + d]);
                    l[at + d] = if inside {
                        let prev = (py as usize * width + px as usize) * labels;
                        let p = &l[prev..prev + labels];
                        let min = *p.iter().min().unwrap();
                        let mut best = p[d].min(min + p2);
                        if d > 0 {
                            best = best.min(p[d - 1] + p1);
                        }
                        if d + 1 < labels {
                            best = best.min(p[d + 1] + p1);
                        }
                        c + best - min
                    } else {
                        c
                    };
                }
            }
        }
        sums.iter_mut().zip(&l).for_each(|(s, v)| *s += v);
    }
    sums
}

#[test]
fn aggregation_matches_the_recurrence() {
    let (width, height, labels) = (11, 7, 6);
    let mut state = 12345u32;
    let cost: Vec<u8> = (0..width * height * labels)
        .map(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (state >> 24) as u8 % 60
        })
        .collect();
    let (p1, p2) = (4, 17);
    let axes = [(-1, 0), (0, -1), (1, 0), (0, 1)];
    let all = [
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ];
    for (paths, offsets) in [(SgmPaths::Four, &axes[..]), (SgmPaths::Eight, &all[..])] {
        let mut rows = PathRows::default();
        let mut sums = Vec::new();
        aggregate(
            &cost, width, height, labels, paths, p1, p2, &mut rows, &mut sums,
        );
        let expected = reference(&cost, width, height, labels, offsets, p1, p2);
        let got: Vec<i32> = sums
            .iter()
            .map(|&s| i32::from(s) + paths.count() * p2)
            .collect();
        assert_eq!(got, expected, "{paths:?}");
    }
}
