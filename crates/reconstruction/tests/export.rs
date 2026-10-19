//! The PLY and web writers, read back by small parsers written here from
//! the formats' definitions.

use eidos_reconstruction::{
    PlyFormat, PointCloud, TriangleMesh, WEB_FLAG_GREY, WEB_FLAG_NORMALS, WEB_HEADER_BYTES,
    WEB_MESH_MAGIC, WEB_POINTS_MAGIC, WEB_VERSION, write_cloud_ply, write_cloud_web,
    write_mesh_ply, write_mesh_web,
};

fn sample_mesh() -> TriangleMesh {
    // A tetrahedron with awkward coordinates.
    let positions = vec![
        [0.1f32, -2.25, 3.0e-3],
        [1.000_001, 0.5, -0.75],
        [-0.333_333_34, 1.5, 0.25],
        [0.2, 0.3, 1.125],
    ];
    let normals = positions
        .iter()
        .map(|p| {
            let n = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            [p[0] / n, p[1] / n, p[2] / n]
        })
        .collect();
    TriangleMesh {
        positions,
        normals,
        grey: vec![0, 17, 128, 255],
        triangles: vec![[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
    }
}

/// A parsed PLY: header lines, then vertex rows of floats and face rows.
struct Ply {
    header: Vec<String>,
    vertices: Vec<Vec<f64>>,
    faces: Vec<Vec<u32>>,
}

fn element_count(header: &[String], name: &str) -> usize {
    header
        .iter()
        .find_map(|line| line.strip_prefix(&format!("element {name} ")))
        .map_or(0, |n| n.parse().expect("count"))
}

fn vertex_properties(header: &[String]) -> Vec<String> {
    let mut in_vertex = false;
    let mut properties = Vec::new();
    for line in header {
        if line.starts_with("element ") {
            in_vertex = line.starts_with("element vertex ");
        } else if in_vertex && line.starts_with("property ") {
            properties.push(line.clone());
        }
    }
    properties
}

fn parse_ply(bytes: &[u8]) -> Ply {
    let end = bytes
        .windows(11)
        .position(|w| w == b"end_header\n")
        .expect("end_header")
        + 11;
    let header: Vec<String> = std::str::from_utf8(&bytes[..end])
        .expect("ascii header")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(header[0], "ply");
    let vertex_count = element_count(&header, "vertex");
    let face_count = element_count(&header, "face");
    let properties = vertex_properties(&header);
    let body = &bytes[end..];
    let (mut vertices, mut faces) = (Vec::new(), Vec::new());
    if header[1] == "format ascii 1.0" {
        let mut lines = std::str::from_utf8(body).expect("ascii body").lines();
        for _ in 0..vertex_count {
            let row: Vec<f64> = lines
                .next()
                .expect("vertex")
                .split(' ')
                .map(|v| v.parse().expect("number"))
                .collect();
            assert_eq!(row.len(), properties.len());
            vertices.push(row);
        }
        for _ in 0..face_count {
            let row: Vec<u32> = lines
                .next()
                .expect("face")
                .split(' ')
                .map(|v| v.parse().expect("index"))
                .collect();
            assert_eq!(row[0] as usize, row.len() - 1);
            faces.push(row[1..].to_vec());
        }
        assert!(lines.next().is_none());
    } else {
        assert_eq!(header[1], "format binary_little_endian 1.0");
        let mut at = 0;
        for _ in 0..vertex_count {
            let mut row = Vec::new();
            for property in &properties {
                if property.starts_with("property float ") {
                    row.push(f64::from(f32::from_le_bytes(
                        body[at..at + 4].try_into().expect("4"),
                    )));
                    at += 4;
                } else {
                    assert!(property.starts_with("property uchar "));
                    row.push(f64::from(body[at]));
                    at += 1;
                }
            }
            vertices.push(row);
        }
        for _ in 0..face_count {
            let n = body[at] as usize;
            at += 1;
            let row = (0..n)
                .map(|k| {
                    u32::from_le_bytes(body[at + 4 * k..at + 4 * k + 4].try_into().expect("4"))
                })
                .collect();
            at += 4 * n;
            faces.push(row);
        }
        assert_eq!(at, body.len());
    }
    Ply {
        header,
        vertices,
        faces,
    }
}

#[test]
fn mesh_ply_round_trips_exactly_in_both_encodings() {
    let mesh = sample_mesh();
    for format in [PlyFormat::Ascii, PlyFormat::BinaryLittleEndian] {
        let mut bytes = Vec::new();
        write_mesh_ply(&mesh, format, &mut bytes);
        let ply = parse_ply(&bytes);
        let properties = vertex_properties(&ply.header);
        assert_eq!(
            properties,
            [
                "property float x",
                "property float y",
                "property float z",
                "property float nx",
                "property float ny",
                "property float nz",
                "property uchar red",
                "property uchar green",
                "property uchar blue",
            ]
        );
        assert!(
            ply.header
                .contains(&"property list uchar uint vertex_indices".to_owned())
        );
        assert_eq!(ply.vertices.len(), mesh.vertex_count());
        for (i, row) in ply.vertices.iter().enumerate() {
            // Floats print in their shortest round-trip form, so ASCII is exact too.
            let expected: Vec<f64> = mesh.positions[i]
                .iter()
                .chain(&mesh.normals[i])
                .map(|&v| f64::from(v))
                .chain([f64::from(mesh.grey[i]); 3])
                .collect();
            for (a, b) in row.iter().zip(&expected) {
                assert_eq!(*a as f32, *b as f32, "{format:?} vertex {i}");
            }
        }
        let faces: Vec<[u32; 3]> = ply.faces.iter().map(|f| [f[0], f[1], f[2]]).collect();
        assert_eq!(faces, mesh.triangles);
    }
}

#[test]
fn cloud_ply_without_grey_or_normals_lists_positions_only() {
    let cloud = PointCloud {
        positions: vec![[1.0, 2.0, 3.0], [-4.5, 0.0, 1e-7]],
        normals: Vec::new(),
        grey: Vec::new(),
    };
    for format in [PlyFormat::Ascii, PlyFormat::BinaryLittleEndian] {
        let mut bytes = Vec::new();
        write_cloud_ply(&cloud, format, &mut bytes);
        let ply = parse_ply(&bytes);
        assert_eq!(vertex_properties(&ply.header).len(), 3);
        assert!(!ply.header.iter().any(|l| l.starts_with("element face")));
        assert!(ply.faces.is_empty());
        for (row, p) in ply.vertices.iter().zip(&cloud.positions) {
            assert_eq!(
                row.iter().map(|&v| v as f32).collect::<Vec<_>>(),
                p.to_vec()
            );
        }
    }
}

/// A decoded web file.
struct Web {
    magic: [u8; 4],
    flags: u16,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    grey: Vec<u8>,
    triangles: Vec<[u32; 3]>,
    step: [f32; 3],
}

fn decode_web(bytes: &[u8]) -> Web {
    let u16_at = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().expect("4"));
    let f32_at = |at: usize| f32::from_le_bytes(bytes[at..at + 4].try_into().expect("4"));
    let magic: [u8; 4] = bytes[0..4].try_into().expect("4");
    assert_eq!(u16_at(4), WEB_VERSION);
    let flags = u16_at(6);
    let (n, t) = (u32_at(8) as usize, u32_at(12) as usize);
    let lo = [f32_at(16), f32_at(20), f32_at(24)];
    let hi = [f32_at(28), f32_at(32), f32_at(36)];
    let mut at = WEB_HEADER_BYTES;
    let positions = (0..n)
        .map(|i| {
            std::array::from_fn(|a| {
                let q = u16_at(at + 6 * i + 2 * a);
                lo[a] + f32::from(q) / 65535.0 * (hi[a] - lo[a])
            })
        })
        .collect();
    at += (6 * n).div_ceil(4) * 4;
    let mut normals = Vec::new();
    if flags & WEB_FLAG_NORMALS != 0 {
        assert_eq!(at % 4, 0);
        normals = (0..n)
            .map(|i| std::array::from_fn(|a| f32::from(bytes[at + 4 * i + a] as i8) / 127.0))
            .collect();
        at += 4 * n;
    }
    let mut grey = Vec::new();
    if flags & WEB_FLAG_GREY != 0 {
        grey = bytes[at..at + n].to_vec();
        at += n.div_ceil(4) * 4;
    }
    assert_eq!(at % 4, 0);
    let triangles = (0..t)
        .map(|i| std::array::from_fn(|k| u32_at(at + 12 * i + 4 * k)))
        .collect();
    at += 12 * t;
    assert_eq!(at, bytes.len());
    Web {
        magic,
        flags,
        positions,
        normals,
        grey,
        triangles,
        step: std::array::from_fn(|a| (hi[a] - lo[a]) / 65535.0),
    }
}

#[test]
fn web_mesh_decodes_to_the_mesh_within_its_quantisation() {
    let mesh = sample_mesh();
    let mut bytes = Vec::new();
    write_mesh_web(&mesh, &mut bytes);
    // Header, u16 positions padded to 4, i8x4 normals, grey padded, u32 indices.
    let n = mesh.vertex_count();
    assert_eq!(
        bytes.len(),
        WEB_HEADER_BYTES
            + (6 * n).div_ceil(4) * 4
            + 4 * n
            + n.div_ceil(4) * 4
            + 12 * mesh.triangle_count()
    );
    let web = decode_web(&bytes);
    assert_eq!(web.magic, WEB_MESH_MAGIC);
    assert_eq!(web.flags, WEB_FLAG_NORMALS | WEB_FLAG_GREY);
    for (p, q) in mesh.positions.iter().zip(&web.positions) {
        for a in 0..3 {
            assert!(
                (p[a] - q[a]).abs() <= 0.5 * web.step[a] * 1.001 + 1e-7,
                "{p:?} vs {q:?}"
            );
        }
    }
    for (n, m) in mesh.normals.iter().zip(&web.normals) {
        for a in 0..3 {
            assert!((n[a] - m[a]).abs() <= 0.5 / 127.0 + 1e-6);
        }
    }
    assert_eq!(web.grey, mesh.grey);
    assert_eq!(web.triangles, mesh.triangles);
}

#[test]
fn web_cloud_without_extras_holds_positions_only() {
    let cloud = PointCloud {
        positions: vec![[1.0, 2.0, 3.0], [-4.5, 0.0, 1.0], [0.0, 0.0, 0.0]],
        normals: Vec::new(),
        grey: Vec::new(),
    };
    let mut bytes = Vec::new();
    write_cloud_web(&cloud, &mut bytes);
    let web = decode_web(&bytes);
    assert_eq!(web.magic, WEB_POINTS_MAGIC);
    assert_eq!(web.flags, 0);
    assert!(web.triangles.is_empty());
    // The bounding-box corners are exact.
    assert_eq!(web.positions[1][0], -4.5);
    assert_eq!(web.positions[0][2], 3.0);
    // An empty cloud is a bare header.
    let mut empty = Vec::new();
    write_cloud_web(&PointCloud::default(), &mut empty);
    assert_eq!(empty.len(), WEB_HEADER_BYTES);
}
