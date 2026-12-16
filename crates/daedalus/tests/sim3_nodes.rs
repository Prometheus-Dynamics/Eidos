//! `estimation.sim3_pose_graph` on a noise-free loop of keyframe similarities
//! (the solve must recover them), its error reporting, and its declaration.

mod common;

use daedalus_cpu::Ctx;
use daedalus_registry::{PortDecl, TypeRef};
use eidos_calibration::{Sim3Transform, sim3_compose, sim3_inverse};
use eidos_daedalus::ids;
use eidos_daedalus::sim3::{Sim3SolveConfig, Sim3State, sim3_pose_graph};
use eidos_daedalus::types::{
    Sigma3, Sim3Anchor, Sim3Edge, Sim3Graph, Sim3Pose, UnitQuaternion, Vector3,
};

fn pose(scale: f64, rotation: (f64, f64, f64, f64), translation: (f64, f64, f64)) -> Sim3Pose {
    let (w, x, y, z) = rotation;
    let n = (w * w + x * x + y * y + z * z).sqrt();
    Sim3Pose {
        scale,
        rotation: UnitQuaternion {
            w: w / n,
            x: x / n,
            y: y / n,
            z: z / n,
        },
        translation: Vector3 {
            x: translation.0,
            y: translation.1,
            z: translation.2,
        },
    }
}

/// Four keyframes along a curve, with varying scale and rotation.
fn truth() -> Vec<Sim3Transform> {
    [
        pose(1.0, (1.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0)),
        pose(1.1, (0.98, 0.1, 0.0, 0.05), (1.0, 0.2, 0.0)),
        pose(1.25, (0.95, 0.1, 0.2, 0.0), (2.0, 0.5, 0.3)),
        pose(1.4, (0.9, 0.2, 0.2, 0.1), (3.1, 1.2, 0.2)),
    ]
    .iter()
    .map(Sim3Pose::to_transform)
    .collect()
}

fn sigma() -> Sigma3 {
    Sigma3 {
        translation: 0.01,
        rotation: 0.01,
        scale: 0.01,
    }
}

/// The relative similarity of `to` seen from `from`: `S_from^-1 S_to`.
fn relative(from: &Sim3Transform, to: &Sim3Transform) -> Sim3Pose {
    Sim3Pose::from_transform(&sim3_compose(sim3_inverse(*from), *to))
}

fn graph(poses: &[Sim3Transform], initial: &[Sim3Transform]) -> Sim3Graph {
    let mut edges: Vec<Sim3Edge> = (0..poses.len() - 1)
        .map(|i| Sim3Edge {
            from: i as u32,
            to: i as u32 + 1,
            measurement: relative(&poses[i], &poses[i + 1]),
            sigma: sigma(),
        })
        .collect();
    // A loop back to the first keyframe.
    edges.push(Sim3Edge {
        from: 0,
        to: (poses.len() - 1) as u32,
        measurement: relative(&poses[0], &poses[poses.len() - 1]),
        sigma: sigma(),
    });
    Sim3Graph {
        nodes: initial.iter().map(Sim3Pose::from_transform).collect(),
        edges,
        anchors: vec![Sim3Anchor {
            node: 0,
            pose: Sim3Pose::from_transform(&poses[0]),
            sigma: Sigma3 {
                translation: 1e-4,
                rotation: 1e-4,
                scale: 1e-4,
            },
        }],
    }
}

fn assert_near(actual: &Sim3Transform, expected: &Sim3Transform, tolerance: f64) {
    assert!(
        (actual.scale - expected.scale).abs() < tolerance,
        "scale {} vs {}",
        actual.scale,
        expected.scale
    );
    for (a, e) in actual
        .rotation
        .m
        .iter()
        .flatten()
        .zip(expected.rotation.m.iter().flatten())
    {
        assert!((a - e).abs() < tolerance, "rotation {a} vs {e}");
    }
    let (t, e) = (actual.translation, expected.translation);
    assert!(
        (t.x - e.x).abs() < tolerance
            && (t.y - e.y).abs() < tolerance
            && (t.z - e.z).abs() < tolerance,
        "translation {t:?} vs {e:?}"
    );
}

#[test]
fn the_solve_recovers_the_similarities_from_perturbed_starts() {
    let poses = truth();
    // Start every free keyframe away from its truth.
    let mut initial = poses.clone();
    for (i, pose) in initial.iter_mut().enumerate().skip(1) {
        pose.translation.x += 0.2 * i as f64;
        pose.scale *= 1.05;
    }
    let mut state = Sim3State::default();
    let ctx = Ctx::new();
    let solution = sim3_pose_graph(
        &ctx,
        &graph(&poses, &initial),
        Sim3SolveConfig::default(),
        &mut state,
    )
    .expect("solve");
    assert!(solution.converged);
    assert!(solution.final_cost <= solution.initial_cost);
    assert_eq!(solution.poses.len(), poses.len());
    for (out, expected) in solution.poses.iter().zip(&poses) {
        assert_near(&out.to_transform(), expected, 1e-5);
    }
}

#[test]
fn a_non_positive_sigma_and_an_unknown_node_are_graph_errors() {
    let poses = truth();
    let mut state = Sim3State::default();
    let ctx = Ctx::new();
    let mut bad = graph(&poses, &poses);
    bad.edges[0].sigma.rotation = 0.0;
    assert!(sim3_pose_graph(&ctx, &bad, Sim3SolveConfig::default(), &mut state).is_err());

    let mut unknown = graph(&poses, &poses);
    unknown.edges[0].to = 9;
    assert!(sim3_pose_graph(&ctx, &unknown, Sim3SolveConfig::default(), &mut state).is_err());
}

#[test]
fn sim3_pose_graph_declares_its_typed_ports() {
    let registry = common::registry();
    let entry = registry
        .entry(ids::SIM3_POSE_GRAPH)
        .expect("sim3_pose_graph is registered");
    let key = |ports: &[PortDecl], name: &str| {
        let port = ports
            .iter()
            .find(|port| port.name == name)
            .unwrap_or_else(|| panic!("port {name}"));
        match entry.port_type(port) {
            TypeRef::Key(k) => k.as_str().to_owned(),
            other => panic!("port {name}: expected TypeRef::Key, got {other:?}"),
        }
    };
    assert_eq!(key(entry.decl.inputs, "graph"), "eidos:sim3_graph");
    assert_eq!(key(entry.decl.outputs, "solution"), "eidos:sim3_solution");
}
