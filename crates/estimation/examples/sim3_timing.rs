//! Similarity pose-graph solve times on a monocular keyframe loop.
//!
//! ```text
//! cargo run --release -p eidos-estimation --example sim3_timing [repeats]
//! ```
//!
//! Each case is a keyframe chain on a 10 m loop, every keyframe's scale
//! drifting by 20 % along it (the inverse is the target), with the chain's
//! relative similarities and three loop closures (the last keyframe to the
//! first, and two across the loop) measured exactly. The graph starts from
//! the drifted keyframes. The first solve builds the analysis; then the
//! graph is reset and solved again `repeats` times (default 5) with the
//! analysis reused and nothing allocated. The report gives the median and
//! minimum of those warm solves, the iterations, and the accuracy against
//! the target. One thread throughout.
#![allow(clippy::print_stdout)]

use std::time::{Duration, Instant};

use eidos_calibration::{
    RobustLoss, Se3Transform, Sim3Transform, Translation3, sim3_compose, sim3_from_se3,
    sim3_inverse, so3_exp,
};
use eidos_estimation::{
    ChainNoise, LoopConstraint, Sim3Config, Sim3NodeId, Sim3PoseGraph, correct_loops,
};

/// Keyframe `k` of `n` on the loop: heading along it, a slow climb.
fn truth(n: usize, k: usize) -> Sim3Transform {
    let a = 2.0 * std::f64::consts::PI * k as f64 / n as f64;
    let rotation = so3_exp([0.0, 0.0, a + std::f64::consts::FRAC_PI_2]).m;
    let tilt = so3_exp([0.1 * (3.0 * a).sin(), 0.05, 0.0]).m;
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                m[i][j] += rotation[i][k] * tilt[k][j];
            }
        }
    }
    Sim3Transform {
        rotation: eidos_calibration::RotationMatrix3 { m },
        translation: Translation3 {
            x: 10.0 * a.cos(),
            y: 10.0 * a.sin(),
            z: 0.5 * (3.0 * a).sin(),
        },
        scale: 1.0 / (1.0 + 0.2 * k as f64 / (n - 1) as f64),
    }
}

struct Case {
    keyframes: Vec<Se3Transform>,
    chain: Vec<Sim3Transform>,
    loops: Vec<LoopConstraint>,
    targets: Vec<Sim3Transform>,
}

fn case(n: usize) -> Case {
    let targets: Vec<Sim3Transform> = (0..n).map(|k| truth(n, k)).collect();
    let chain: Vec<Sim3Transform> = targets
        .windows(2)
        .map(|pair| sim3_compose(sim3_inverse(pair[0]), pair[1]))
        .collect();
    // The keyframes are what integrating the chain's rigid parts gives.
    let mut keyframes = vec![Se3Transform {
        rotation: targets[0].rotation,
        translation: targets[0].translation,
    }];
    for step in &chain {
        let last = *keyframes.last().unwrap();
        let rigid = Se3Transform {
            rotation: step.rotation,
            translation: step.translation,
        };
        keyframes.push(eidos_calibration::se3_compose(last, rigid));
    }
    let loop_at = |from: usize, to: usize| {
        LoopConstraint::sim3(
            from,
            to,
            sim3_compose(sim3_inverse(targets[from]), targets[to]),
            0.01,
            0.005,
            0.01,
            RobustLoss::Cauchy { c: 3.0 },
        )
    };
    let loops = vec![loop_at(n - 1, 0), loop_at(n / 2, n - 1), loop_at(0, n / 2)];
    Case {
        keyframes,
        chain,
        loops,
        targets,
    }
}

fn chain_noise() -> ChainNoise {
    ChainNoise {
        translation_sigma: 0.01,
        rotation_sigma: 0.005,
        scale_sigma: 0.01,
    }
}

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

fn run(n: usize, repeats: usize) {
    let case = case(n);
    let config = Sim3Config::default();

    // The graph, built once; each solve starts from the drifted keyframes.
    let mut graph = Sim3PoseGraph::new();
    for pose in &case.keyframes {
        graph.add_node(sim3_from_se3(*pose));
    }
    graph.set_fixed(Sim3NodeId(0), true).unwrap();
    let noise = chain_noise();
    for (k, step) in case.chain.iter().enumerate() {
        let constraint = eidos_estimation::Sim3Constraint::isotropic(
            *step,
            noise.translation_sigma,
            noise.rotation_sigma,
            noise.scale_sigma,
        );
        graph
            .add_constraint(Sim3NodeId(k), Sim3NodeId(k + 1), constraint, RobustLoss::L2)
            .unwrap();
    }
    for l in &case.loops {
        graph
            .add_constraint(
                Sim3NodeId(l.from),
                Sim3NodeId(l.to),
                eidos_estimation::Sim3Constraint::new(l.measurement, l.information),
                l.loss,
            )
            .unwrap();
    }
    let starts: Vec<Sim3Transform> = graph.nodes().to_vec();

    let start = Instant::now();
    let first = graph.optimize(&config);
    let first_time = start.elapsed();

    let mut times = Vec::new();
    let mut last = first;
    for _ in 0..repeats {
        for (k, s) in starts.iter().enumerate() {
            graph.set_node(Sim3NodeId(k), *s).unwrap();
        }
        let start = Instant::now();
        last = graph.optimize(&config);
        times.push(start.elapsed());
    }
    let warm_min = *times.iter().min().unwrap();
    let warm_median = median(times);

    let mut worst_scale = 0.0f64;
    let mut worst_translation = 0.0f64;
    for (node, target) in graph.nodes().iter().zip(&case.targets) {
        worst_scale = worst_scale.max((node.scale - target.scale).abs());
        let d = [
            node.translation.x - target.translation.x,
            node.translation.y - target.translation.y,
            node.translation.z - target.translation.z,
        ];
        worst_translation = worst_translation.max((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt());
    }

    // The same problem through the helper, for the end-to-end cost.
    let start = Instant::now();
    let corrected = correct_loops(&case.keyframes, &case.chain, noise, &case.loops, &config)
        .expect("valid chain and loops");
    let helper_time = start.elapsed();

    println!(
        "{n:5} nodes, {} chain + {} loop factors: first solve {:8.2} ms (analysis included), \
         warm median {:7.2} ms, min {:7.2} ms | {} iterations, {} accepted, {:?} | \
         worst translation {:.2e} m, worst scale {:.2e} | helper {:7.2} ms ({} keyframes)",
        case.chain.len(),
        case.loops.len(),
        first_time.as_secs_f64() * 1e3,
        warm_median.as_secs_f64() * 1e3,
        warm_min.as_secs_f64() * 1e3,
        last.iterations,
        last.accepted_steps,
        last.termination,
        worst_translation,
        worst_scale,
        helper_time.as_secs_f64() * 1e3,
        corrected.poses.len(),
    );
}

fn main() {
    let repeats = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(5usize);
    println!("sim3 pose graph, one thread, {repeats} warm repeats");
    for n in [500usize, 2000] {
        run(n, repeats);
    }
}
