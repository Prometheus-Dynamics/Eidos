use alloc::vec::Vec;

use super::hex_f32;
use super::scene::Lcg;
use crate::route::Route;
use crate::{
    BinaryDescriptors, BruteForceMatcher, DMatch, FloatDescriptors, KnnMatches, ratio_test,
};

/// The reference script's random descriptors: `n` rows of `bytes` random
/// bytes, or copies of `base` rows with `flips` random bit flips each.
fn binary(
    n: usize,
    bytes: usize,
    seed: u32,
    base: Option<&[Vec<u8>]>,
    flips: usize,
) -> Vec<Vec<u8>> {
    let mut rng = Lcg::new(seed);
    (0..n)
        .map(|i| match base {
            Some(base) => {
                let mut row = base[i % base.len()].clone();
                for _ in 0..flips {
                    let bit = (rng.next() % (bytes as i64 * 8)) as usize;
                    row[bit / 8] ^= 1 << (bit % 8);
                }
                row
            }
            None => (0..bytes).map(|_| (rng.next() & 255) as u8).collect(),
        })
        .collect()
}

fn floats(n: usize, dims: usize, seed: u32) -> FloatDescriptors {
    let mut rng = Lcg::new(seed);
    let values = (0..n * dims)
        .map(|_| (rng.next() % 2001 - 1000) as f32 / 64.0)
        .collect();
    FloatDescriptors::from_values(dims, values).unwrap()
}

fn pack(rows: &[Vec<u8>]) -> BinaryDescriptors {
    let mut out = BinaryDescriptors::new(rows[0].len());
    for row in rows {
        out.push_bytes(row).unwrap();
    }
    out
}

fn parse_match(text: &str, float: bool) -> DMatch {
    let f: Vec<&str> = text.split(':').collect();
    DMatch {
        query_index: f[0].parse().unwrap(),
        train_index: f[1].parse().unwrap(),
        distance: if float {
            hex_f32(f[2])
        } else {
            f[2].parse().unwrap()
        },
    }
}

fn parse_knn(groups: &[&str], float: bool) -> Vec<Vec<(u32, f32)>> {
    groups
        .iter()
        .map(|group| {
            group
                .split(',')
                .map(|m| {
                    let (t, d) = m.split_once(':').unwrap();
                    (
                        t.parse().unwrap(),
                        if float {
                            hex_f32(d)
                        } else {
                            d.parse().unwrap()
                        },
                    )
                })
                .collect()
        })
        .collect()
}

fn knn_pairs(knn: &KnnMatches) -> Vec<Vec<(u32, f32)>> {
    (0..knn.len())
        .map(|q| {
            knn.of(q)
                .iter()
                .map(|m| (m.train_index, m.distance))
                .collect()
        })
        .collect()
}

/// `BFMatcher` (`match`, `crossCheck`, `knnMatch`) against OpenCV 4.13
/// (`data/matching.txt`), on every route. Hamming results are exact; L2
/// distances agree to a few ulps (OpenCV sums in another order).
#[test]
fn matching_matches_opencv() {
    crate::accel::conform_scalar(&["eidos.features.match"], || {
        let train_rows = binary(120, 32, 11, None, 0);
        let reversed: Vec<Vec<u8>> = train_rows.iter().rev().cloned().collect();
        let query_rows = binary(90, 32, 12, Some(&reversed), 40);
        let (train, query) = (pack(&train_rows), pack(&query_rows));
        let mask = |rows: Vec<Vec<u8>>| -> Vec<Vec<u8>> {
            rows.into_iter()
                .map(|r| r.into_iter().map(|b| b & 0x11).collect())
                .collect()
        };
        let tie_query = pack(&mask(binary(30, 8, 21, None, 0)));
        let tie_train = pack(&mask(binary(40, 8, 22, None, 0)));
        let (fq, ft) = (floats(50, 37, 31), floats(70, 37, 32));
        let mut lines = 0;
        for route in Route::all() {
            for line in include_str!("data/matching.txt").lines() {
                let f: Vec<&str> = line.split_whitespace().collect();
                let (q, t) = if f[0].starts_with("hamming_ties") {
                    (&tie_query, &tie_train)
                } else {
                    (&query, &train)
                };
                match f[0] {
                    "hamming_match" | "hamming_ties_match" => {
                        let mut matcher = BruteForceMatcher::new(f[1] == "1");
                        let mut out = Vec::new();
                        matcher.match_hamming_routed(q, t, &mut out, route).unwrap();
                        let want: Vec<DMatch> =
                            f[3..].iter().map(|m| parse_match(m, false)).collect();
                        assert_eq!(out, want, "{} {} ({route:?})", f[0], f[1]);
                    }
                    "hamming_knn" | "hamming_ties_knn" => {
                        let k: usize = f[1].parse().unwrap();
                        let mut knn = KnnMatches::default();
                        BruteForceMatcher::new(false)
                            .knn_match_hamming_routed(q, t, k, &mut knn, route)
                            .unwrap();
                        assert_eq!(knn_pairs(&knn), parse_knn(&f[2..], false), "{} {k}", f[0]);
                    }
                    "l2_match" => {
                        let mut out = Vec::new();
                        BruteForceMatcher::new(f[1] == "1")
                            .match_l2_routed(&fq, &ft, &mut out, route)
                            .unwrap();
                        let want: Vec<DMatch> =
                            f[3..].iter().map(|m| parse_match(m, true)).collect();
                        assert_eq!(out.len(), want.len(), "l2 {}", f[1]);
                        for (got, want) in out.iter().zip(&want) {
                            assert_eq!(
                                (got.query_index, got.train_index),
                                (want.query_index, want.train_index)
                            );
                            assert!(super::ulps(got.distance, want.distance) <= 4);
                        }
                    }
                    "l2_knn" => {
                        let mut knn = KnnMatches::default();
                        BruteForceMatcher::new(false)
                            .knn_match_l2_routed(&fq, &ft, 2, &mut knn, route)
                            .unwrap();
                        for (got, want) in knn_pairs(&knn).iter().zip(parse_knn(&f[2..], true)) {
                            for (g, w) in got.iter().zip(&want) {
                                assert_eq!(g.0, w.0);
                                assert!(super::ulps(g.1, w.1) <= 4);
                            }
                        }
                    }
                    other => panic!("unknown reference {other}"),
                }
                lines += 1;
            }
        }
        assert_eq!(lines, 11 * Route::all().len());
    });
}

/// The two nearest of 256-bit rows (the vector routes' one-pass kernels)
/// match the scalar route on every query, ties included: rows masked to a
/// few bits repeat distances, and the train count is not a multiple of the
/// kernels' step.
#[test]
fn two_nearest_of_four_word_rows_match_scalar() {
    let mask = |rows: Vec<Vec<u8>>, m: u8| -> Vec<Vec<u8>> {
        rows.into_iter()
            .map(|r| r.into_iter().map(|b| b & m).collect())
            .collect()
    };
    for (m, seed) in [(0xff, 41), (0x11, 43), (0x01, 45)] {
        let query = pack(&mask(binary(37, 32, seed, None, 0), m));
        let train = pack(&mask(binary(203, 32, seed + 1, None, 0), m));
        let run = |route| {
            let mut knn = KnnMatches::default();
            BruteForceMatcher::new(false)
                .knn_match_hamming_routed(&query, &train, 2, &mut knn, route)
                .unwrap();
            knn_pairs(&knn)
        };
        let want = run(Route::Scalar);
        for route in Route::all() {
            assert_eq!(run(route), want, "mask {m:#x} ({route:?})");
        }
    }
}

#[test]
fn ratio_test_keeps_distinct_nearest_matches() {
    let rows: Vec<Vec<u8>> = [0x00u8, 0x0F, 0xFF]
        .iter()
        .map(|&b| alloc::vec![b; 4])
        .collect();
    let train = pack(&rows);
    // Query 0 equals train 0 (second nearest 16 bits away): kept. Query 1
    // is 8 bits from train 0 and 1 alike: dropped.
    let query = pack(&[alloc::vec![0x00; 4], alloc::vec![0x03; 4]]);
    let mut knn = KnnMatches::default();
    BruteForceMatcher::new(false)
        .knn_match_hamming(&query, &train, 2, &mut knn)
        .unwrap();
    assert_eq!(knn.of(0)[0].distance, 0.0);
    assert_eq!(knn.of(1)[0].distance, knn.of(1)[1].distance);
    let mut good = Vec::new();
    ratio_test(&knn, 0.75, &mut good);
    assert_eq!(
        good,
        [DMatch {
            query_index: 0,
            train_index: 0,
            distance: 0.0
        }]
    );
}

#[test]
fn descriptor_bytes_round_trip() {
    let bytes: Vec<u8> = (0..32).map(|i| (i * 37 + 5) as u8).collect();
    let mut set = BinaryDescriptors::new(32);
    set.push_bytes(&bytes).unwrap();
    let mut back = [0u8; 32];
    set.row_bytes(0, &mut back);
    assert_eq!(&back[..], &bytes[..]);
    assert_eq!(
        set.row(0)[0],
        u64::from_le_bytes(bytes[..8].try_into().unwrap())
    );
    // Odd sizes pad the last word with zeros.
    let mut odd = BinaryDescriptors::new(5);
    odd.push_bytes(&[1, 2, 3, 4, 5]).unwrap();
    assert_eq!(odd.words(), &[0x05_0403_0201]);
    assert!(odd.push_bytes(&[1, 2]).is_err());
}

#[test]
fn retain_rows_keeps_the_chosen_rows_in_order() {
    let rows = binary(7, 32, 11, None, 0);
    let mut set = pack(&rows);
    set.retain_rows(|r| r % 3 != 1);
    let kept: Vec<&Vec<u8>> = rows
        .iter()
        .enumerate()
        .filter(|(r, _)| r % 3 != 1)
        .map(|(_, b)| b)
        .collect();
    assert_eq!(set.len(), kept.len());
    assert_eq!(set.words().len(), kept.len() * set.words_per_row());
    let mut out = [0u8; 32];
    for (r, want) in kept.iter().enumerate() {
        set.row_bytes(r, &mut out);
        assert_eq!(&out[..], &want[..]);
    }
}
