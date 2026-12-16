//! The block-cached surface kernels against the previous revision's
//! (`reference_mesh`), on random volumes with unobserved voxels, both
//! minimum weights and grey on and off. Extractors are reused across the
//! volumes, which exercises the cache keying (each new volume is full).

use super::reference_mesh as old;
use crate::{
    CloudConfig, CloudExtractor, ExtractionConfig, MeshExtractor, PointCloud, TriangleMesh,
    TsdfConfig, TsdfVolume,
};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

type Vertex = ([u32; 3], [u32; 3], u8);

/// The mesh as sorted vertices and triangles, bit-exact per vertex: two
/// meshes that differ only in vertex numbering compare equal.
fn canonical(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    grey: &[u8],
    triangles: &[[u32; 3]],
) -> (Vec<Vertex>, Vec<[Vertex; 3]>) {
    let vertex = |i: usize| {
        (
            positions[i].map(f32::to_bits),
            normals[i].map(f32::to_bits),
            grey.get(i).copied().unwrap_or(0),
        )
    };
    let mut vertices: Vec<Vertex> = (0..positions.len()).map(vertex).collect();
    vertices.sort();
    let mut tris: Vec<[Vertex; 3]> = triangles
        .iter()
        .map(|t| {
            let mut corners = t.map(|i| vertex(i as usize));
            // Rotate to the smallest corner first: orientation is kept.
            let first = (0..3).min_by_key(|&k| corners[k]).unwrap_or(0);
            corners.rotate_left(first);
            corners
        })
        .collect();
    tris.sort();
    (vertices, tris)
}

/// A random volume: a noisy sphere's distance function over a block region,
/// with some voxels unobserved and some observed with a low weight.
fn random_volume(rng: &mut Rng, config: TsdfConfig) -> TsdfVolume {
    let mut volume = TsdfVolume::new(config).expect("config");
    for bz in -1..2 {
        for by in -1..2 {
            for bx in -1..2 {
                volume.allocate([bx, by, bz]).expect("block");
            }
        }
    }
    for _ in 0..6 {
        let block = [0, 1, 2].map(|_| (rng.next() * 5.0) as i32 - 2);
        volume.allocate(block);
    }
    let centre = [0.3 + 0.2 * rng.next(), 0.2 * rng.next() - 0.1, 0.1];
    let radius = 0.55 + 0.3 * rng.next();
    let voxel = f64::from(config.voxel_size);
    for (block, &coords) in volume.block_coords().to_vec().iter().enumerate() {
        for local in 0..512 {
            let at = [local & 7, (local >> 3) & 7, local >> 6];
            let g = [0, 1, 2].map(|i| (f64::from(coords[i] * 8 + at[i] as i32) + 0.5) * voxel);
            let d = ((g[0] - centre[0]).powi(2)
                + (g[1] - centre[1]).powi(2)
                + (g[2] - centre[2]).powi(2))
            .sqrt()
                - radius;
            let noise = 0.6 * (rng.next() - 0.5);
            let value = ((d / f64::from(config.truncation)) + noise).clamp(-1.0, 1.0) as f32;
            let index = block * 512 + local;
            let weight = match rng.next() {
                r if r < 0.08 => 0.0,
                r if r < 0.2 => 0.5,
                _ => 1.0 + (rng.next() * 3.0) as f32,
            };
            let grey = config.store_grey.then(|| (rng.next() * 255.0) as f32);
            volume.set_voxel_test(index, value, weight, grey);
        }
    }
    volume
}

#[test]
fn block_kernels_match_the_previous_revision_on_random_volumes() {
    crate::accel::conform_scalar(&["eidos.reconstruction.marching_cubes"], || {
        let mut rng = Rng(11);
        let mut mesher = MeshExtractor::new();
        let mut clouder = CloudExtractor::new();
        let mut mesh = TriangleMesh::default();
        let mut cloud = PointCloud::default();
        for round in 0..14 {
            let config = TsdfConfig {
                store_grey: round % 3 != 0,
                ..TsdfConfig::with_voxel_size(0.05)
            };
            let volume = random_volume(&mut rng, config);
            let min_weight = [0.0, 0.5, 2.0][round % 3];

            mesher.extract(&volume, &ExtractionConfig { min_weight }, &mut mesh);
            let mut reference = old::TriangleMesh::default();
            old::MeshExtractor::new().extract(
                &volume,
                &old::ExtractionConfig { min_weight },
                &mut reference,
            );
            assert_eq!(
                mesh.vertex_count(),
                reference.vertex_count(),
                "round {round}"
            );
            assert_eq!(
                mesh.triangle_count(),
                reference.triangle_count(),
                "round {round}"
            );
            assert_eq!(
                canonical(&mesh.positions, &mesh.normals, &mesh.grey, &mesh.triangles),
                canonical(
                    &reference.positions,
                    &reference.normals,
                    &reference.grey,
                    &reference.triangles
                ),
                "round {round}"
            );

            clouder.extract(&volume, &CloudConfig { min_weight }, &mut cloud);
            let mut reference_cloud = old::PointCloud::default();
            old::extract_surface_points(
                &volume,
                &old::CloudConfig { min_weight },
                &mut reference_cloud,
            );
            // The cloud keeps the previous order, so it must match exactly.
            assert_eq!(cloud.positions, reference_cloud.positions, "round {round}");
            assert_eq!(cloud.normals, reference_cloud.normals, "round {round}");
            assert_eq!(cloud.grey, reference_cloud.grey, "round {round}");
        }
    });
}

#[test]
fn compact8_block_kernels_match_reference_on_random_volumes() {
    let mut rng = Rng(47);
    let mut mesher = MeshExtractor::new();
    let mut clouder = CloudExtractor::new();
    let mut mesh = TriangleMesh::default();
    let mut cloud = PointCloud::default();
    for round in 0..6 {
        let config = TsdfConfig::with_voxel_size(0.05);
        let mut volume = TsdfVolume::new_compact(config).expect("compact volume");
        let voxel = f64::from(config.voxel_size);
        let centre = [0.22, -0.11, 0.14];
        let radius = 0.34;
        for bz in -2..3 {
            for by in -2..3 {
                for bx in -2..3 {
                    if rng.next() < 0.85 {
                        volume.allocate([bx, by, bz]).expect("block");
                    }
                }
            }
        }
        for (block, &coords) in volume.block_coords().to_vec().iter().enumerate() {
            for local in 0..512 {
                let at = [local & 7, (local >> 3) & 7, local >> 6];
                let g = [0, 1, 2].map(|i| (f64::from(coords[i] * 8 + at[i] as i32) + 0.5) * voxel);
                let d = ((g[0] - centre[0]).powi(2)
                    + (g[1] - centre[1]).powi(2)
                    + (g[2] - centre[2]).powi(2))
                .sqrt()
                    - radius;
                let noise = 0.6 * (rng.next() - 0.5);
                let value = ((d / f64::from(config.truncation)) + noise).clamp(-1.0, 1.0) as f32;
                let weight = match rng.next() {
                    r if r < 0.08 => 0.0,
                    r if r < 0.2 => 0.5,
                    _ => 1.0 + (rng.next() * 3.0) as f32,
                };
                volume.set_voxel_test(block * 512 + local, value, weight, None);
            }
        }
        let min_weight = [0.0, 0.5, 2.0][round % 3];
        mesher.extract(&volume, &ExtractionConfig { min_weight }, &mut mesh);
        let mut reference = old::TriangleMesh::default();
        old::MeshExtractor::new().extract(
            &volume,
            &old::ExtractionConfig { min_weight },
            &mut reference,
        );
        assert_eq!(
            mesh.vertex_count(),
            reference.vertex_count(),
            "round {round}"
        );
        assert_eq!(
            mesh.triangle_count(),
            reference.triangle_count(),
            "round {round}"
        );
        assert_eq!(
            canonical(&mesh.positions, &mesh.normals, &mesh.grey, &mesh.triangles),
            canonical(
                &reference.positions,
                &reference.normals,
                &reference.grey,
                &reference.triangles
            ),
            "round {round}"
        );

        clouder.extract(&volume, &CloudConfig { min_weight }, &mut cloud);
        let mut reference_cloud = old::PointCloud::default();
        old::extract_surface_points(
            &volume,
            &old::CloudConfig { min_weight },
            &mut reference_cloud,
        );
        assert_eq!(cloud.positions, reference_cloud.positions, "round {round}");
        assert_eq!(cloud.normals, reference_cloud.normals, "round {round}");
        assert!(cloud.grey.is_empty(), "round {round}");
    }
}

#[test]
fn an_extraction_reads_only_the_voxels_reads_lists() {
    let mut rng = Rng(23);
    for round in 0..6 {
        let config = TsdfConfig {
            store_grey: round % 2 == 0,
            ..TsdfConfig::with_voxel_size(0.05)
        };
        let mut volume = random_volume(&mut rng, config);
        for bz in -3..4 {
            for by in -3..4 {
                for bx in -3..4 {
                    volume.allocate([bx, by, bz]).expect("block");
                }
            }
        }
        let min_weight = [0.0, 0.5, 2.0][round % 3];
        let extraction = ExtractionConfig { min_weight };
        let mut mesher = MeshExtractor::new();
        let mut mesh = TriangleMesh::default();
        mesher.extract(&volume, &extraction, &mut mesh);
        // A few blocks change, as an integration would change them.
        volume.pass += 1;
        for _ in 0..3 {
            let block = (rng.next() * volume.block_count() as f64) as usize;
            volume.stamp[block] = volume.pass;
            for local in 0..512 {
                let index = block * 512 + local;
                volume.set_voxel_test(index, (2.0 * rng.next() - 1.0) as f32, 1.0, None);
            }
        }
        let mut reference = TriangleMesh::default();
        mesher.clone().extract(&volume, &extraction, &mut reference);

        let mut reads = crate::MeshReads::default();
        mesher.reads(&volume, &extraction, &mut reads);
        assert!(reads.blocks.len() < volume.block_count(), "round {round}");
        assert!(!reads.seams.is_empty(), "round {round}");
        let mut read = vec![false; volume.block_count() * 512];
        for &b in &reads.blocks {
            read[b as usize * 512..(b as usize + 1) * 512].fill(true);
        }
        let mut voxels = Vec::new();
        for &[b, reach] in &reads.seams {
            crate::MeshReads::seam_voxels(reach, &mut voxels);
            assert_eq!(voxels.len(), crate::MeshReads::seam_len(reach));
            for &v in &voxels {
                read[b as usize * 512 + v as usize] = true;
            }
        }
        // Every voxel not listed is scrambled: the extraction must not see it.
        for (index, &r) in read.iter().enumerate() {
            if !r {
                volume.set_voxel_test(
                    index,
                    (2.0 * rng.next() - 1.0) as f32,
                    1.0 + rng.next() as f32,
                    None,
                );
            }
        }
        mesher.extract(&volume, &extraction, &mut mesh);
        assert_eq!(
            canonical(&mesh.positions, &mesh.normals, &mesh.grey, &mesh.triangles),
            canonical(
                &reference.positions,
                &reference.normals,
                &reference.grey,
                &reference.triangles
            ),
            "round {round}"
        );
    }
}
