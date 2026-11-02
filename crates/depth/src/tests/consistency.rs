//! The multi-view consistency check on plane-sweep depth maps.

use super::scene::pinhole;
use super::sweep::{config, planes_and_box, poses, render, stats, sweep_view};
use crate::{ConsistencyConfig, ConsistencyFilter, PosedDepth};

#[test]
fn consistent_depths_survive_and_wrong_ones_go() {
    crate::accel::conform_scalar(&["eidos.depth.depth_consistency"], || {
        let camera = pinhole();
        let rendered = render(&camera, &planes_and_box());
        let poses = poses();
        let maps: Vec<_> = (0..3)
            .map(|i| sweep_view(&camera, &rendered, i, config()))
            .collect();
        let before = stats(&maps[0], &rendered[0].1);
        let mut filtered = maps[0].clone();
        let others: Vec<PosedDepth<'_>> = (1..3)
            .map(|i| PosedDepth {
                map: &maps[i],
                reference_from_camera: poses[i],
            })
            .collect();
        let mut agreeing = Vec::new();
        let mut filter = ConsistencyFilter::new(ConsistencyConfig {
            max_relative_depth: 0.02,
            ..ConsistencyConfig::default()
        });
        let kept = filter
            .apply(&camera.0, &mut filtered, poses[0], &others, &mut agreeing)
            .unwrap();
        assert_eq!(kept, filtered.valid_count());
        let after = stats(&filtered, &rendered[0].1);
        assert!(after.coverage > 0.85, "{after:?}");
        assert!(
            after.within_3 > before.within_3 && after.within_3 > 0.995,
            "{before:?} {after:?}"
        );
        // A map that disagrees everywhere (every depth 20 % off) keeps nothing.
        let mut wrong = maps[1].clone();
        wrong.depth.iter_mut().for_each(|d| *d *= 1.2);
        let wrong_view = [PosedDepth {
            map: &wrong,
            reference_from_camera: poses[1],
        }];
        let mut again = maps[0].clone();
        let kept = filter
            .apply(&camera.0, &mut again, poses[0], &wrong_view, &mut agreeing)
            .unwrap();
        assert!(kept < maps[0].valid_count() / 50, "{kept}");
    });
}
