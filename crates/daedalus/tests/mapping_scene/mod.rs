//! The synthetic scene `mapping.live_map` poses on (the scene of
//! `tests/mapping_live.rs`): a near plane with two AprilTag 36h11 tags and a
//! textured patch, a textured background behind it, and a camera moved along
//! x, so the run has tags in view and the parallax a moving camera gives.
#![allow(dead_code)]

use eidos_aruco::ArucoDictionaryKind;
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, FrameLeaseCompat as _, MediaFormat, Resolution,
    allocate_host_frame,
};
use eidos_daedalus::mapping::MappingConfig;
use eidos_daedalus::types::CameraCalibration;

pub const WIDTH: u32 = 640;
pub const HEIGHT: u32 = 400;
const KIND: ArucoDictionaryKind = ArucoDictionaryKind::AprilTag36h11;
/// Focal length in pixels; the principal point is the image centre.
const FOCAL: f64 = 500.0;
/// Depths of the near plane (the tags' plane) and of the background, metres.
const NEAR_M: f64 = 1.2;
const FAR_M: f64 = 3.0;
/// Camera translation per frame, metres along x.
pub const STEP_M: f64 = 0.01;
/// The tags' side, and their centres on the near plane (metres).
pub const TAG_SIDE_M: f64 = 0.1651;
const TAG_CENTRES: [(u32, f64, f64); 2] = [(1, -0.2, 0.0), (2, 0.2, 0.0)];

/// Three octaves of smooth value noise, as the feature tests use: corners
/// everywhere, no period.
fn texture(x: f64, y: f64) -> f64 {
    0.5 * value_noise(x, y, 40.0, 1)
        + 0.3 * value_noise(x, y, 13.0, 2)
        + 0.2 * value_noise(x, y, 5.0, 3)
}

fn value_noise(x: f64, y: f64, cell: f64, seed: u32) -> f64 {
    let lattice = |i: i64, j: i64| -> f64 {
        let mut h = (i as u32).wrapping_mul(0x9E37_79B1)
            ^ (j as u32).wrapping_mul(0x85EB_CA77)
            ^ seed.wrapping_mul(0xC2B2_AE3D);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        f64::from(h & 0xFF)
    };
    let (gx, gy) = (x / cell, y / cell);
    let (i, j) = (gx.floor() as i64, gy.floor() as i64);
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v) = (smooth(gx - gx.floor()), smooth(gy - gy.floor()));
    let top = lattice(i, j) * (1.0 - u) + lattice(i + 1, j) * u;
    let bottom = lattice(i, j + 1) * (1.0 - u) + lattice(i + 1, j + 1) * u;
    top * (1.0 - v) + bottom * v
}

/// The grey level of the tag with `id` at world point (x, y) of the near
/// plane, if the point is on its border or inside it.
fn tag_level(
    grid: &eidos_aruco::BitGrid,
    cells: usize,
    centre: (f64, f64),
    x: f64,
    y: f64,
) -> Option<u8> {
    let half = TAG_SIDE_M / 2.0;
    let (u, v) = (x - (centre.0 - half), y - (centre.1 - half));
    if !(0.0..TAG_SIDE_M).contains(&u) || !(0.0..TAG_SIDE_M).contains(&v) {
        return None;
    }
    let cell = TAG_SIDE_M / cells as f64;
    let (cx, cy) = ((u / cell) as usize, (v / cell) as usize);
    let border = cx == 0 || cy == 0 || cx == cells - 1 || cy == cells - 1;
    let white = !border && grid.bit(cx - 1, cy - 1);
    Some(if white { 240 } else { 15 })
}

/// Frame `index` of the run: the camera `index * STEP_M` along x.
pub fn frame(index: usize) -> FrameLease {
    frame_at(index as f64 * STEP_M, index)
}

/// The scene from `camera_x` metres along x, as frame `index`.
pub fn frame_at(camera_x: f64, index: usize) -> FrameLease {
    let dictionary = eidos_aruco::dictionary(KIND);
    let cells = usize::from(dictionary.marker_size) + 2;
    let grids: Vec<(u32, (f64, f64), eidos_aruco::BitGrid)> = TAG_CENTRES
        .iter()
        .map(|&(id, x, y)| {
            (
                id,
                (x, y),
                eidos_aruco::BitGrid::from_marker(dictionary, id, 0).expect("marker"),
            )
        })
        .collect();
    let (cx, cy) = (f64::from(WIDTH) / 2.0, f64::from(HEIGHT) / 2.0);
    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(WIDTH, HEIGHT).expect("non-zero resolution"),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let mut frame =
        allocate_host_frame(format, index as u64 * 500_000_000, None, None).expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..WIDTH as usize].iter_mut().enumerate() {
                let (px, py) = (x as f64, y as f64);
                // The near plane through this pixel, in its world coordinates.
                let near_x = (px - cx) * NEAR_M / FOCAL + camera_x;
                let near_y = (py - cy) * NEAR_M / FOCAL;
                let tag = grids
                    .iter()
                    .find_map(|(_, centre, grid)| tag_level(grid, cells, *centre, near_x, near_y));
                *value = if let Some(level) = tag {
                    level
                } else if near_x.abs() < 0.45 && near_y.abs() < 0.3 {
                    (texture(near_x * 300.0, near_y * 300.0) * 0.8 + 40.0) as u8
                } else {
                    let far_x = (px - cx) * FAR_M / FOCAL + camera_x;
                    let far_y = (py - cy) * FAR_M / FOCAL;
                    (texture(far_x * 300.0 + 97.0, far_y * 300.0 + 31.0) * 0.6 + 100.0) as u8
                };
            }
        });
    frame
}

/// The scene's camera: 500 px focal length, principal point at the centre.
pub fn calibration() -> CameraCalibration {
    CameraCalibration {
        fx: 500.0,
        fy: 500.0,
        cx: f64::from(WIDTH) / 2.0,
        cy: f64::from(HEIGHT) / 2.0,
        width: WIDTH,
        height: HEIGHT,
        ..CameraCalibration::default()
    }
}

/// The node's defaults with the scene's tag family.
pub fn config() -> MappingConfig {
    MappingConfig {
        dictionary: eidos_daedalus::aruco::Dictionary::AprilTag36h11,
        ..MappingConfig::default()
    }
}
