//! Post-processing of a dense mesh, for comparing mesh steps on one raw mesh.
//!
//! ```text
//! mesh_post RAW.json OUT.json [--dup VOXELS] [--dup-cos C] [--min-component N]
//!     [--planar TOL] [--planar-cos C] [--planar-min N]
//!     [--smooth N] [--lambda L] [--mu M] [--fill EDGES] [--voxel V]
//! ```
//!
//! `RAW.json` is the `--raw-mesh` dump of `dense_map_replay` (the mesh before
//! cleanup, with each vertex's submap). The steps are `post_process`'s, run
//! in its order. OUT.json gets the mesh in the `mesh` layout the viewer and
//! `eval_synth.py` read, and the statistics go to stderr: triangles,
//! vertices, components, boundary edges, and the duplicate-surface rate
//! (vertices with a vertex of another submap within two voxels).

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::time::Instant;

use eidos_reconstruction::{PlanarConfig, PostConfig, SmoothConfig, TriangleMesh, post_process};

type BoxError = Box<dyn std::error::Error>;

fn parse() -> Result<(String, String, PostConfig, f32), BoxError> {
    let mut it = std::env::args().skip(1);
    let usage = "usage: mesh_post RAW.json OUT.json [flags]";
    let raw = it.next().ok_or(usage)?;
    let out = it.next().ok_or(usage)?;
    let mut config = PostConfig {
        min_component: 0,
        ..PostConfig::default()
    };
    let mut planar = PlanarConfig::default();
    let mut planar_on = false;
    let mut voxel = 0.04f32;
    while let Some(flag) = it.next() {
        let value = it.next().ok_or("flag without a value")?;
        match flag.as_str() {
            "--dup" => config.duplicate_voxels = value.parse()?,
            "--dup-cos" => config.duplicate_cos = value.parse()?,
            "--min-component" => config.min_component = value.parse()?,
            "--planar" => {
                planar.tolerance = value.parse()?;
                planar_on = planar.tolerance > 0.0;
            }
            "--planar-cos" => planar.min_cos = value.parse()?,
            "--planar-min" => planar.min_triangles = value.parse()?,
            "--smooth" => {
                config.smooth = SmoothConfig {
                    iterations: value.parse()?,
                    ..config.smooth
                }
            }
            "--lambda" => config.smooth.lambda = value.parse()?,
            "--mu" => config.smooth.mu = value.parse()?,
            "--fill" => config.fill_edges = value.parse()?,
            "--voxel" => voxel = value.parse()?,
            _ => return Err(format!("unknown flag {flag}").into()),
        }
    }
    if planar_on {
        config.planar = Some(planar);
    }
    Ok((raw, out, config, voxel))
}

fn components(mesh: &TriangleMesh) -> (usize, usize) {
    let n = mesh.positions.len();
    let mut parent: Vec<u32> = (0..n as u32).collect();
    fn find(parent: &mut [u32], mut v: u32) -> u32 {
        while parent[v as usize] != v {
            let up = parent[parent[v as usize] as usize];
            parent[v as usize] = up;
            v = up;
        }
        v
    }
    for t in &mesh.triangles {
        let a = find(&mut parent, t[0]);
        let b = find(&mut parent, t[1]);
        let c = find(&mut parent, t[2]);
        parent[b as usize] = a;
        parent[c as usize] = a;
    }
    let mut size = vec![0usize; n];
    for t in &mesh.triangles {
        size[find(&mut parent, t[0]) as usize] += 1;
    }
    let sizes: Vec<usize> = size.into_iter().filter(|&s| s > 0).collect();
    (sizes.len(), sizes.iter().filter(|&&s| s >= 1000).count())
}

fn boundary_edges(mesh: &TriangleMesh) -> usize {
    let mut edges: Vec<u64> = Vec::with_capacity(mesh.triangles.len() * 3);
    for t in &mesh.triangles {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            edges.push(u64::from(a.min(b)) << 32 | u64::from(a.max(b)));
        }
    }
    edges.sort_unstable();
    let mut count = 0;
    let mut i = 0;
    while i < edges.len() {
        let mut j = i + 1;
        while j < edges.len() && edges[j] == edges[i] {
            j += 1;
        }
        if j - i == 1 {
            count += 1;
        }
        i = j;
    }
    count
}

/// Fraction of vertices that have a vertex of another submap within `radius`.
fn duplicate_rate(mesh: &TriangleMesh, submap: &[u32], radius: f32) -> f64 {
    let cell = |p: [f32; 3]| p.map(|c| (c / radius).floor() as i32);
    let mut grid: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
    for (v, p) in mesh.positions.iter().enumerate() {
        grid.entry(cell(*p)).or_default().push(v as u32);
    }
    let r2 = radius * radius;
    let mut dup = 0usize;
    for (v, p) in mesh.positions.iter().enumerate() {
        let c = cell(*p);
        let mut hit = false;
        'search: for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let Some(list) = grid.get(&[c[0] + dx, c[1] + dy, c[2] + dz]) else {
                        continue;
                    };
                    for &u in list {
                        if submap[u as usize] == submap[v] {
                            continue;
                        }
                        let q = mesh.positions[u as usize];
                        let d2: f32 = (0..3).map(|k| (p[k] - q[k]) * (p[k] - q[k])).sum();
                        if d2 <= r2 {
                            hit = true;
                            break 'search;
                        }
                    }
                }
            }
        }
        dup += usize::from(hit);
    }
    dup as f64 / mesh.positions.len().max(1) as f64
}

fn report(label: &str, mesh: &TriangleMesh, submap: &[u32], voxel: f32) {
    let (count, big) = components(mesh);
    let dup = if submap.len() == mesh.positions.len() {
        format!("{:.3}", duplicate_rate(mesh, submap, 2.0 * voxel))
    } else {
        "n/a".to_owned()
    };
    eprintln!(
        "{label}: {} triangles, {} positions, {count} components ({big} of 1000+ triangles), {} boundary edges, duplicate-surface rate {dup}",
        mesh.triangles.len(),
        mesh.positions.len(),
        boundary_edges(mesh),
    );
}

fn main() -> Result<(), BoxError> {
    let (raw, out, config, voxel) = parse()?;
    let json: serde_json::Value = serde_json::from_reader(BufReader::new(File::open(&raw)?))?;
    let mut mesh = TriangleMesh {
        positions: serde_json::from_value(json["positions"].clone())?,
        normals: serde_json::from_value(json["normals"].clone())?,
        grey: serde_json::from_value(json["grey"].clone())?,
        triangles: serde_json::from_value(json["triangles"].clone())?,
    };
    let mut submap: Vec<u32> = serde_json::from_value(json["submap"].clone())?;
    report("raw", &mesh, &submap, voxel);
    let tick = Instant::now();
    let done = post_process(&mut mesh, &mut submap, voxel, &config);
    eprintln!(
        "post-process {:.0} ms: duplicates {} triangles, small pieces {} triangles, planar {} regions / {} vertices, fill {} of {} loops",
        tick.elapsed().as_secs_f64() * 1e3,
        done.duplicate_triangles,
        done.component_triangles,
        done.planar.regions,
        done.planar.snapped,
        done.fill.filled,
        done.fill.loops,
    );
    report("result", &mesh, &submap, voxel);

    let mut out = BufWriter::new(File::create(&out)?);
    out.write_all(b"{\"mesh\":{\"grey\":")?;
    serde_json::to_writer(&mut out, &mesh.grey)?;
    out.write_all(b",\"normals\":")?;
    serde_json::to_writer(&mut out, &mesh.normals)?;
    out.write_all(b",\"positions\":")?;
    serde_json::to_writer(&mut out, &mesh.positions)?;
    out.write_all(b",\"triangles\":")?;
    serde_json::to_writer(&mut out, &mesh.triangles)?;
    out.write_all(b"}}")?;
    Ok(())
}
