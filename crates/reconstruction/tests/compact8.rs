//! Integration tests for [`VoxelStorage::Compact8`] (2 B/voxel quantized TSDF).

mod common;

use common::*;
use eidos_calibration::{CameraCalibration, Se3Transform};
use eidos_reconstruction::{
    BLOCK_VOXELS, CloudConfig, CloudExtractor, DepthImage, ExtractionConfig, IntegrationConfig,
    MeshExtractor, PointCloud, RaycastConfig, Raycaster, RenderedView, TriangleMesh, TsdfConfig,
    TsdfIntegrator, TsdfVolume, VoxelStorage,
};

const W: usize = 160;
const H: usize = 120;

fn lenses() -> [(&'static str, CameraCalibration); 2] {
    [("pinhole", pinhole(W, H)), ("fisheye", fisheye(W, H))]
}

fn integrate_views(
    volume: &mut TsdfVolume,
    integrator: &mut TsdfIntegrator,
    scene: &Scene,
    calibration: &CameraCalibration,
    poses: &[Se3Transform],
) {
    for pose in poses {
        let (depth, _) = render(scene, calibration, pose, W, H, |_| 0);
        let image = DepthImage::tight(&depth, W, H).expect("image");
        integrator
            .integrate(volume, &image, calibration, pose)
            .expect("integrate");
    }
}

fn extract(volume: &TsdfVolume) -> TriangleMesh {
    let mut mesh = TriangleMesh::default();
    MeshExtractor::new().extract(volume, &ExtractionConfig::default(), &mut mesh);
    mesh
}

#[test]
fn compact8_memory_and_config_contract() {
    let cfg = TsdfConfig {
        store_grey: true,
        ..TsdfConfig::with_voxel_size(0.05)
    };
    let mut std_grey = TsdfVolume::new(cfg).expect("std_grey");
    let mut std_geo = TsdfVolume::new(TsdfConfig {
        store_grey: false,
        ..cfg
    })
    .expect("std_geo");
    let mut compact = TsdfVolume::new_compact(cfg).expect("compact");

    assert_eq!(std_grey.storage(), VoxelStorage::Standard);
    assert_eq!(compact.storage(), VoxelStorage::Compact8);
    assert!(
        !compact.config().store_grey,
        "Compact8 must disable grey storage"
    );
    let codec = compact.codec();
    assert_eq!(codec.tsdf_scale, 127.0);
    assert_eq!(codec.unobserved, i16::from(i8::MAX));
    assert_eq!(codec.weight_code_max, 255.0);
    assert!(!codec.store_grey);

    // Integrate the same scene into all three volumes so they allocate the
    // exact same set of blocks (and voxel pages), then compare memory_bytes().
    let calibration = pinhole(W, H);
    let pose = look_at([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
    let scene = Scene {
        shapes: vec![Shape::Plane {
            point: [0.0, 0.0, 2.0],
            normal: [0.0, 0.0, -1.0],
        }],
    };
    let (depth, _) = render(&scene, &calibration, &pose, W, H, |_| 0);
    let image = DepthImage::tight(&depth, W, H).expect("image");
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
    integrator
        .integrate(&mut std_grey, &image, &calibration, &pose)
        .expect("integrate grey");
    integrator
        .integrate(&mut std_geo, &image, &calibration, &pose)
        .expect("integrate geo");
    integrator
        .integrate(&mut compact, &image, &calibration, &pose)
        .expect("integrate compact");

    let blocks = compact.block_count();
    assert!(blocks > 0);
    assert_eq!(std_geo.block_count(), blocks);
    assert_eq!(std_grey.block_count(), blocks);
    let pages = blocks.div_ceil(64);

    let mem_grey = std_grey.memory_bytes();
    let mem_geo = std_geo.memory_bytes();
    let mem_compact = compact.memory_bytes();
    assert!(
        mem_compact < mem_geo && mem_geo < mem_grey,
        "expected compact ({mem_compact}) < std_geo ({mem_geo}) < std_grey ({mem_grey})"
    );
    // Exact voxel-array savings per allocated 64-block page:
    // Standard geo (4 B/voxel) - Compact8 (2 B/voxel) == 2 B/voxel.
    // Standard grey (8 B/voxel) - Compact8 (2 B/voxel) == 6 B/voxel.
    assert_eq!(mem_geo - mem_compact, pages * 64 * BLOCK_VOXELS * 2);
    assert_eq!(mem_grey - mem_compact, pages * 64 * BLOCK_VOXELS * 6);
}

#[test]
fn compact8_fuses_meshes_clouds_and_raycasts_accurately() {
    for (lens, calibration) in lenses() {
        let voxel = 0.03f32;
        let scene = Scene {
            shapes: vec![
                Shape::Room {
                    min: [-2.0, -1.5, -0.2],
                    max: [2.0, 1.5, 2.4],
                },
                Shape::Sphere {
                    centre: [0.4, 0.3, 0.6],
                    radius: 0.35,
                },
                Shape::Box {
                    min: [-1.0, -0.6, -0.2],
                    max: [-0.4, 0.1, 0.5],
                },
            ],
        };
        let target = [0.0, 0.0, 0.5];
        let poses: Vec<_> = (0..12)
            .map(|k| {
                let a = k as f64 / 12.0 * std::f64::consts::TAU;
                look_at([1.3 * a.cos(), 1.0 * a.sin(), 1.4], target, [0.0, 0.0, 1.0])
            })
            .collect();

        let cfg = TsdfConfig::with_voxel_size(voxel);
        let mut std_vol = TsdfVolume::new(TsdfConfig {
            store_grey: false,
            ..cfg
        })
        .expect("std");
        let mut cmp_vol = TsdfVolume::new_compact(cfg).expect("compact");
        let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
        integrate_views(&mut std_vol, &mut integrator, &scene, &calibration, &poses);
        integrate_views(&mut cmp_vol, &mut integrator, &scene, &calibration, &poses);

        assert_eq!(cmp_vol.block_count(), std_vol.block_count());
        assert!(
            cmp_vol.memory_bytes() < std_vol.memory_bytes(),
            "{lens}: compact ({}) should use less RAM than standard ({})",
            cmp_vol.memory_bytes(),
            std_vol.memory_bytes()
        );

        // 1. Mesh extraction: Compact8 matches Standard's surface accuracy closely
        let std_mesh = extract(&std_vol);
        let mut mesh = TriangleMesh::default();
        MeshExtractor::new().extract(&cmp_vol, &ExtractionConfig::default(), &mut mesh);
        assert!(mesh.triangle_count() > 2000, "{lens}: too few triangles");
        assert!(
            mesh.grey.is_empty(),
            "{lens}: Compact8 mesh must have no grey"
        );
        let mut std_errors: Vec<f64> = std_mesh
            .positions
            .iter()
            .map(|&p| scene.distance(f64x3(p)) / f64::from(voxel))
            .collect();
        let mut mesh_errors: Vec<f64> = mesh
            .positions
            .iter()
            .map(|&p| scene.distance(f64x3(p)) / f64::from(voxel))
            .collect();
        let std_median = quantile(&mut std_errors, 0.5);
        let mesh_median = quantile(&mut mesh_errors, 0.5);
        assert!(
            (mesh_median - std_median).abs() < 0.08,
            "{lens}: Compact8 mesh median ({mesh_median:.4}) diverged from Standard ({std_median:.4}) voxels"
        );

        // 2. Cloud extraction
        let mut cloud = PointCloud::default();
        CloudExtractor::new().extract(&cmp_vol, &CloudConfig::default(), &mut cloud);
        assert!(cloud.len() > 1000, "{lens}: too few cloud points");
        assert!(cloud.grey.is_empty());

        // 3. Raycasting from a novel viewpoint: Compact8 matches Standard closely
        let novel = look_at([0.5, -0.7, 1.2], [0.1, 0.2, 0.4], [0.0, 0.0, 1.0]);
        let (truth, _) = render(&scene, &calibration, &novel, W, H, |_| 0);
        let mut raycaster = Raycaster::new();
        let (mut std_view, mut cmp_view) = (RenderedView::default(), RenderedView::default());
        raycaster
            .render(
                &std_vol,
                &calibration,
                &novel,
                W,
                H,
                &RaycastConfig::default(),
                &mut std_view,
            )
            .expect("std render");
        raycaster
            .render(
                &cmp_vol,
                &calibration,
                &novel,
                W,
                H,
                &RaycastConfig::default(),
                &mut cmp_view,
            )
            .expect("cmp render");
        let mut std_depth_errors = Vec::new();
        let mut cmp_depth_errors = Vec::new();
        let mut pair_diffs = Vec::new();
        let mut misses = 0usize;
        for (i, &t) in truth.iter().enumerate() {
            if t <= 0.0 {
                continue;
            }
            let rs = std_view.depth[i];
            let rc = cmp_view.depth[i];
            if rs > 0.0 {
                std_depth_errors.push(f64::from((rs - t).abs() / voxel));
            }
            if rc <= 0.0 {
                misses += 1;
                continue;
            }
            cmp_depth_errors.push(f64::from((rc - t).abs() / voxel));
            if rs > 0.0 {
                pair_diffs.push(f64::from((rc - rs).abs() / voxel));
            }
        }
        let seen = cmp_depth_errors.len() + misses;
        let std_median = quantile(&mut std_depth_errors, 0.5);
        let cmp_median = quantile(&mut cmp_depth_errors, 0.5);
        let pair_median = quantile(&mut pair_diffs, 0.5);
        let pair_p90 = quantile(&mut pair_diffs, 0.9);
        assert!(misses * 20 < seen, "{lens}: {misses} of {seen} rays missed");
        assert!(
            (cmp_median - std_median).abs() < 0.05 && pair_median < 0.05 && pair_p90 < 0.15,
            "{lens}: Compact8 raycast diverged from Standard: std_med={std_median:.4} cmp_med={cmp_median:.4} pair_med={pair_median:.4} pair_p90={pair_p90:.4} voxels"
        );

        // 4. Signed distance agreement vs Standard across sampled surface points
        let mut sd_diffs = Vec::new();
        for &p in mesh.positions.iter().step_by(17) {
            let p64 = f64x3(p);
            if let (Some(a), Some(b)) = (
                std_vol.signed_distance(p64, 1.0),
                cmp_vol.signed_distance(p64, 1.0),
            ) {
                sd_diffs.push(f64::from((a - b).abs()));
            }
        }
        assert!(
            sd_diffs.len() > 100,
            "{lens}: expected >100 sampled surface points"
        );
        let quant_step = f64::from(cfg.truncation) / 127.0;
        let sd_median = quantile(&mut sd_diffs, 0.5);
        let sd_p90 = quantile(&mut sd_diffs, 0.9);
        assert!(
            sd_median <= 2.0 * quant_step && sd_p90 <= 0.15 * f64::from(voxel),
            "{lens}: signed_distance diff median {sd_median:.5} m p90 {sd_p90:.5} m (quant step {quant_step:.5} m)"
        );
    }
}

#[test]
fn compact8_single_view_signed_distance_matches_within_quantization_step() {
    let calibration = pinhole(W, H);
    let pose = look_at([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
    let scene = Scene {
        shapes: vec![Shape::Plane {
            point: [0.0, 0.0, 2.0],
            normal: [0.0, 0.0, -1.0],
        }],
    };
    let (depth, _) = render(&scene, &calibration, &pose, W, H, |_| 0);
    let image = DepthImage::tight(&depth, W, H).expect("image");

    let cfg = TsdfConfig::with_voxel_size(0.03);
    let mut std_vol = TsdfVolume::new(TsdfConfig {
        store_grey: false,
        ..cfg
    })
    .expect("std");
    let mut cmp_vol = TsdfVolume::new_compact(cfg).expect("cmp");
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
    integrator
        .integrate(&mut std_vol, &image, &calibration, &pose)
        .expect("std integrate");
    integrator
        .integrate(&mut cmp_vol, &image, &calibration, &pose)
        .expect("cmp integrate");

    // On a single view, each voxel's TSDF differs by at most 0.5 / 127 * truncation.
    let limit = cfg.truncation / 127.0 + 1e-4;
    let mesh = extract(&cmp_vol);
    let mut checked = 0usize;
    for &p in mesh.positions.iter().step_by(7) {
        let p64 = f64x3(p);
        if let (Some(a), Some(b)) = (
            std_vol.signed_distance(p64, 0.5),
            cmp_vol.signed_distance(p64, 0.5),
        ) {
            assert!(
                (a - b).abs() <= limit,
                "single-view signed_distance diff |{a} - {b}| > {limit}"
            );
            checked += 1;
        }
    }
    assert!(checked > 100);
}

#[test]
fn compact8_block_words_round_trip() {
    let calibration = pinhole(W, H);
    let pose = look_at([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
    let scene = Scene {
        shapes: vec![Shape::Plane {
            point: [0.0, 0.0, 2.0],
            normal: [0.0, 0.0, -1.0],
        }],
    };
    let (depth, _) = render(&scene, &calibration, &pose, W, H, |_| 0);
    let image = DepthImage::tight(&depth, W, H).expect("image");

    let cfg = TsdfConfig::with_voxel_size(0.03);
    let mut src = TsdfVolume::new_compact(cfg).expect("src");
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
    integrator
        .integrate(&mut src, &image, &calibration, &pose)
        .expect("integrate");
    assert!(src.block_count() > 0);

    let mut dst = src.clone();
    let zeros = vec![0u32; BLOCK_VOXELS * 2];
    for b in 0..dst.block_count() {
        dst.set_block_words(b, &zeros);
    }
    assert_eq!(extract(&dst).triangle_count(), 0);

    let mut words = vec![0u32; BLOCK_VOXELS * 2];
    for b in 0..src.block_count() {
        src.block_words(b, &mut words);
        dst.set_block_words(b, &words);
        let src_voxels: Vec<_> = src.block_voxels(b).collect();
        let dst_voxels: Vec<_> = dst.block_voxels(b).collect();
        assert_eq!(src_voxels, dst_voxels, "block {b} mismatch");
    }
    let m_src = extract(&src);
    let m_dst = extract(&dst);
    assert_eq!(m_src.positions, m_dst.positions);
    assert_eq!(m_src.triangles, m_dst.triangles);
}

#[test]
fn compact8_reconstructs_a_closed_sphere_accurately() {
    let calibration = pinhole(320, 240);
    let voxel = 0.02f32;
    let centre = [0.1, -0.05, 0.02];
    let radius = 0.4;
    let sphere = Shape::Sphere { centre, radius };
    let scene = Scene {
        shapes: vec![sphere],
    };
    let poses = orbit(centre, 1.3, 5, 6);
    let mut volume = TsdfVolume::new_compact(TsdfConfig::with_voxel_size(voxel)).expect("compact");
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
    for pose in &poses {
        let (depth, _) = render(&scene, &calibration, pose, 320, 240, |_| 0);
        let image = DepthImage::tight(&depth, 320, 240).expect("image");
        integrator
            .integrate(&mut volume, &image, &calibration, pose)
            .expect("integrate");
    }
    let mesh = extract(&volume);
    assert_closed(&mesh);
    let (euler, components) = euler_and_components(&mesh);
    assert_eq!((euler, components), (2, 1));
    let mut errors: Vec<f64> = mesh
        .positions
        .iter()
        .map(|&p| sphere.distance(f64x3(p)) / f64::from(voxel))
        .collect();
    let mean = errors.iter().sum::<f64>() / errors.len() as f64;
    let max = quantile(&mut errors, 1.0);
    assert!(
        mean < 0.08 && max < 0.5,
        "Compact8 sphere error mean {mean:.4} max {max:.4} voxels"
    );
}
