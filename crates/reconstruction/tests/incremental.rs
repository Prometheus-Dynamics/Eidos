//! Incremental extraction: a surface re-extracted as integration proceeds
//! is exactly what a fresh extraction of the same volume gives, and a call
//! with nothing integrated since the last one rebuilds nothing.

mod common;

use common::*;
use eidos_calibration::CameraCalibration;
use eidos_reconstruction::{
    CloudConfig, CloudExtractor, DepthImage, ExtractionConfig, IntegrationConfig, MeshExtractor,
    PointCloud, TriangleMesh, TsdfConfig, TsdfIntegrator, TsdfVolume, extract_surface_points,
};

const W: usize = 320;
const H: usize = 240;

fn grey(p: V3) -> u8 {
    if p[2] < 0.0 { 40 } else { 220 }
}

fn integrate_one(
    volume: &mut TsdfVolume,
    integrator: &mut TsdfIntegrator,
    scene: &Scene,
    calibration: &CameraCalibration,
    pose: &eidos_calibration::Se3Transform,
) {
    let (depth, greys) = render(scene, calibration, pose, W, H, grey);
    let image = DepthImage::tight(&depth, W, H)
        .and_then(|i| i.with_grey(&greys, W))
        .expect("image");
    integrator
        .integrate(volume, &image, calibration, pose)
        .expect("integrate");
}

fn full_mesh(volume: &TsdfVolume) -> TriangleMesh {
    let mut mesh = TriangleMesh::default();
    MeshExtractor::new().extract(volume, &ExtractionConfig::default(), &mut mesh);
    mesh
}

fn full_cloud(volume: &TsdfVolume) -> PointCloud {
    let mut cloud = PointCloud::default();
    extract_surface_points(volume, &CloudConfig::default(), &mut cloud);
    cloud
}

#[test]
fn incremental_surfaces_equal_full_ones_as_views_are_added() {
    let scene = Scene {
        shapes: vec![
            Shape::Sphere {
                centre: [0.1, -0.05, 0.02],
                radius: 0.4,
            },
            Shape::Plane {
                point: [0.0, 0.0, -0.45],
                normal: [0.0, 0.0, 1.0],
            },
        ],
    };
    let centre = [0.1, -0.05, 0.02];
    let poses = orbit(centre, 1.3, 5, 6);
    for (lens, calibration) in [("pinhole", pinhole(W, H)), ("fisheye", fisheye(W, H))] {
        let mut volume = TsdfVolume::new(TsdfConfig::with_voxel_size(0.02)).expect("volume");
        let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
        let mut mesher = MeshExtractor::new();
        let mut clouder = CloudExtractor::new();
        let mut mesh = TriangleMesh::default();
        let mut cloud = PointCloud::default();
        let mut partial_rebuilds = 0;
        for (i, pose) in poses.iter().enumerate() {
            integrate_one(&mut volume, &mut integrator, &scene, &calibration, pose);
            if i % 3 != 2 {
                continue;
            }
            mesher.extract(&volume, &ExtractionConfig::default(), &mut mesh);
            clouder.extract(&volume, &CloudConfig::default(), &mut cloud);
            if mesher.rebuilt_blocks() < volume.block_count() {
                partial_rebuilds += 1;
            }
            assert!(mesh == full_mesh(&volume), "{lens}: mesh after view {i}");
            assert!(cloud == full_cloud(&volume), "{lens}: cloud after view {i}");
        }
        assert!(
            partial_rebuilds > 0,
            "{lens}: no extraction rebuilt only some blocks"
        );

        // The views after the last keyframe, then nothing integrated since:
        // the second call rebuilds nothing and gives the same output.
        mesher.extract(&volume, &ExtractionConfig::default(), &mut mesh);
        assert!(mesh == full_mesh(&volume), "{lens}: last keyframe");
        mesher.extract(&volume, &ExtractionConfig::default(), &mut mesh);
        assert_eq!(mesher.rebuilt_blocks(), 0, "{lens}: steady state");
        assert!(mesh == full_mesh(&volume), "{lens}: steady state mesh");

        // A changed minimum weight is a full extraction.
        let strict = ExtractionConfig { min_weight: 2.0 };
        mesher.extract(&volume, &strict, &mut mesh);
        assert_eq!(
            mesher.rebuilt_blocks(),
            volume.block_count(),
            "{lens}: new config"
        );
        let mut strict_full = TriangleMesh::default();
        MeshExtractor::new().extract(&volume, &strict, &mut strict_full);
        assert!(mesh == strict_full, "{lens}: strict mesh");

        // A cleared volume refilled from the start is a fresh volume.
        volume.clear();
        for pose in &poses[..4] {
            integrate_one(&mut volume, &mut integrator, &scene, &calibration, pose);
        }
        mesher.extract(&volume, &ExtractionConfig::default(), &mut mesh);
        assert_eq!(
            mesher.rebuilt_blocks(),
            volume.block_count(),
            "{lens}: after clear"
        );
        assert!(mesh == full_mesh(&volume), "{lens}: after clear");
    }
}
