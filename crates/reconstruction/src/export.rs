//! Mesh and point-cloud serialisation: PLY (ASCII and binary) and the
//! compact web layout (`docs/reconstruction.md`).
//!
//! Every writer appends to a caller-owned byte vector, so the same code
//! runs with and without `std`; writing the bytes to a file is the
//! caller's.

use core::fmt::Write as _;

#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::mesh::{PointCloud, TriangleMesh};

/// PLY encodings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlyFormat {
    Ascii,
    BinaryLittleEndian,
}

/// Magic of a web mesh.
pub const WEB_MESH_MAGIC: [u8; 4] = *b"EIDM";
/// Magic of a web point cloud.
pub const WEB_POINTS_MAGIC: [u8; 4] = *b"EIDP";
/// Version of the web layout.
pub const WEB_VERSION: u16 = 1;
/// Flag: the file holds per-vertex normals.
pub const WEB_FLAG_NORMALS: u16 = 1;
/// Flag: the file holds per-vertex grey.
pub const WEB_FLAG_GREY: u16 = 2;
/// Bytes of the web header.
pub const WEB_HEADER_BYTES: usize = 40;

struct Bytes<'a>(&'a mut Vec<u8>);

impl core::fmt::Write for Bytes<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.0.extend_from_slice(s.as_bytes());
        Ok(())
    }
}

fn ply_header(
    out: &mut Vec<u8>,
    format: PlyFormat,
    vertices: usize,
    normals: bool,
    grey: bool,
    faces: Option<usize>,
) {
    let mut w = Bytes(out);
    let format = match format {
        PlyFormat::Ascii => "ascii",
        PlyFormat::BinaryLittleEndian => "binary_little_endian",
    };
    // Writing into a Vec cannot fail.
    let _ = write!(
        w,
        "ply\nformat {format} 1.0\ncomment Eidos reconstruction\nelement vertex {vertices}\n"
    );
    let _ = w.write_str("property float x\nproperty float y\nproperty float z\n");
    if normals {
        let _ = w.write_str("property float nx\nproperty float ny\nproperty float nz\n");
    }
    if grey {
        // Grey as equal red, green and blue: what mesh viewers read.
        let _ = w.write_str("property uchar red\nproperty uchar green\nproperty uchar blue\n");
    }
    if let Some(faces) = faces {
        let _ = write!(
            w,
            "element face {faces}\nproperty list uchar uint vertex_indices\n"
        );
    }
    let _ = w.write_str("end_header\n");
}

fn ply_vertices(
    out: &mut Vec<u8>,
    format: PlyFormat,
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    grey: &[u8],
) {
    let with_normals = normals.len() == positions.len();
    let with_grey = grey.len() == positions.len();
    for (i, p) in positions.iter().enumerate() {
        match format {
            PlyFormat::Ascii => {
                let mut w = Bytes(out);
                let _ = write!(w, "{} {} {}", p[0], p[1], p[2]);
                if with_normals {
                    let n = normals[i];
                    let _ = write!(w, " {} {} {}", n[0], n[1], n[2]);
                }
                if with_grey {
                    let g = grey[i];
                    let _ = write!(w, " {g} {g} {g}");
                }
                let _ = w.write_str("\n");
            }
            PlyFormat::BinaryLittleEndian => {
                for v in p {
                    out.extend_from_slice(&v.to_le_bytes());
                }
                if with_normals {
                    for v in normals[i] {
                        out.extend_from_slice(&v.to_le_bytes());
                    }
                }
                if with_grey {
                    out.extend_from_slice(&[grey[i]; 3]);
                }
            }
        }
    }
}

/// Appends `mesh` as PLY: `x y z`, `nx ny nz` when every vertex has a
/// normal, `red green blue` (the grey) when every vertex has grey, and
/// the faces as `uchar`-counted `uint` index lists.
pub fn write_mesh_ply(mesh: &TriangleMesh, format: PlyFormat, out: &mut Vec<u8>) {
    let normals = !mesh.positions.is_empty() && mesh.normals.len() == mesh.positions.len();
    let grey = !mesh.positions.is_empty() && mesh.grey.len() == mesh.positions.len();
    ply_header(
        out,
        format,
        mesh.positions.len(),
        normals,
        grey,
        Some(mesh.triangles.len()),
    );
    ply_vertices(
        out,
        format,
        &mesh.positions,
        if normals { &mesh.normals } else { &[] },
        if grey { &mesh.grey } else { &[] },
    );
    for t in &mesh.triangles {
        match format {
            PlyFormat::Ascii => {
                let _ = writeln!(Bytes(out), "3 {} {} {}", t[0], t[1], t[2]);
            }
            PlyFormat::BinaryLittleEndian => {
                out.push(3);
                for v in t {
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
    }
}

/// Appends `cloud` as PLY vertices (no faces), with normals and grey as
/// in [`write_mesh_ply`].
pub fn write_cloud_ply(cloud: &PointCloud, format: PlyFormat, out: &mut Vec<u8>) {
    let normals = !cloud.positions.is_empty() && cloud.normals.len() == cloud.positions.len();
    let grey = !cloud.positions.is_empty() && cloud.grey.len() == cloud.positions.len();
    ply_header(out, format, cloud.positions.len(), normals, grey, None);
    ply_vertices(
        out,
        format,
        &cloud.positions,
        if normals { &cloud.normals } else { &[] },
        if grey { &cloud.grey } else { &[] },
    );
}

fn pad4(out: &mut Vec<u8>) {
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

fn web_body(
    out: &mut Vec<u8>,
    magic: [u8; 4],
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    grey: &[u8],
    triangles: &[[u32; 3]],
) {
    let start = out.len();
    let with_normals = !positions.is_empty() && normals.len() == positions.len();
    let with_grey = !positions.is_empty() && grey.len() == positions.len();
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for p in positions {
        for axis in 0..3 {
            lo[axis] = lo[axis].min(p[axis]);
            hi[axis] = hi[axis].max(p[axis]);
        }
    }
    if positions.is_empty() {
        lo = [0.0; 3];
        hi = [0.0; 3];
    }
    let flags =
        if with_normals { WEB_FLAG_NORMALS } else { 0 } | if with_grey { WEB_FLAG_GREY } else { 0 };
    out.extend_from_slice(&magic);
    out.extend_from_slice(&WEB_VERSION.to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&(positions.len() as u32).to_le_bytes());
    out.extend_from_slice(&(triangles.len() as u32).to_le_bytes());
    for v in lo.iter().chain(hi.iter()) {
        out.extend_from_slice(&v.to_le_bytes());
    }
    debug_assert_eq!(out.len() - start, WEB_HEADER_BYTES);
    for p in positions {
        for axis in 0..3 {
            let extent = hi[axis] - lo[axis];
            let q = if extent > 0.0 {
                ((p[axis] - lo[axis]) / extent * 65535.0)
                    .round()
                    .clamp(0.0, 65535.0) as u16
            } else {
                0
            };
            out.extend_from_slice(&q.to_le_bytes());
        }
    }
    pad4(out);
    if with_normals {
        for n in normals {
            for v in n {
                out.push(((v * 127.0).round().clamp(-127.0, 127.0) as i8) as u8);
            }
            out.push(0);
        }
    }
    if with_grey {
        out.extend_from_slice(grey);
        pad4(out);
    }
    for t in triangles {
        for v in t {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
}

/// Appends `mesh` in the compact web layout: a 40-byte header, then
/// positions quantised to `u16` over the bounding box, normals as `i8`
/// quadruples, grey bytes and `u32` triangle indices, each section
/// starting on a 4-byte boundary so a viewer can view it as a typed array
/// without copying (`docs/reconstruction.md`).
pub fn write_mesh_web(mesh: &TriangleMesh, out: &mut Vec<u8>) {
    web_body(
        out,
        WEB_MESH_MAGIC,
        &mesh.positions,
        &mesh.normals,
        &mesh.grey,
        &mesh.triangles,
    );
}

/// Appends `cloud` in the compact web layout (no triangles).
pub fn write_cloud_web(cloud: &PointCloud, out: &mut Vec<u8>) {
    web_body(
        out,
        WEB_POINTS_MAGIC,
        &cloud.positions,
        &cloud.normals,
        &cloud.grey,
        &[],
    );
}
