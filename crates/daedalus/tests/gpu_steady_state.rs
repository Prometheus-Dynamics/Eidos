//! The GPU dense path makes no buffer or texture after its setup (`gpu`
//! feature, an adapter): every resource of the sweep and the volume is made
//! on the node's first tick, sized for the map's whole budget, so no later
//! tick pays an allocation. Its own test binary: the count is process-wide.
//!
//! wgpu's own per-encode heap allocations are not counted here (they are
//! wgpu's floor, not Eidos's): only Eidos-side `create_buffer` and
//! `create_texture` calls.

#![cfg(feature = "gpu")]

use std::sync::Arc;

use eidos_calibration::{RotationMatrix3, Se3Transform, Translation3};
use eidos_core::FrameLease;
use eidos_daedalus::dense::{DenseConfig, DenseMapper};
use eidos_daedalus::types::CameraCalibration;
use eidos_frame::BorrowedLuma;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

const WIDTH: u32 = 320;
const HEIGHT: u32 = 200;
const FOCAL: f64 = 250.0;
const STEP_M: f64 = 0.02;
/// 120 fps timestamps.
const FRAME_NS: i64 = 8_333_333;
const FRAMES: usize = 240;

fn noise(x: f64, y: f64) -> f64 {
    let (i, j) = (x.floor() as i64, y.floor() as i64);
    let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ (j as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    f64::from(h & 0xFF)
}

/// A textured near patch over a textured background, the camera at
/// `index * STEP_M` along x.
fn frame(index: usize) -> Arc<FrameLease> {
    let camera_x = index as f64 * STEP_M;
    let (cx, cy) = (f64::from(WIDTH) / 2.0, f64::from(HEIGHT) / 2.0);
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH,
        height: HEIGHT,
    })
    .pattern(FixturePattern::Solid(128))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..WIDTH as usize].iter_mut().enumerate() {
                let (px, py) = (x as f64, y as f64);
                let (nx, ny) = ((px - cx) * 1.5 / FOCAL + camera_x, (py - cy) * 1.5 / FOCAL);
                *value = if nx.abs() < 0.45 && ny.abs() < 0.3 {
                    (noise(nx * 60.0, ny * 60.0) * 0.8 + 40.0) as u8
                } else {
                    let (fx, fy) = ((px - cx) * 3.0 / FOCAL + camera_x, (py - cy) * 3.0 / FOCAL);
                    (noise(fx * 60.0 + 97.0, fy * 60.0 + 31.0) * 0.6 + 100.0) as u8
                };
            }
        });
    frame.meta_mut().timestamp = index as u64 * FRAME_NS as u64;
    Arc::new(frame)
}

fn pose_of(index: usize) -> Se3Transform {
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        translation: Translation3 {
            x: index as f64 * STEP_M,
            y: 0.0,
            z: 0.0,
        },
    }
}

#[test]
fn no_gpu_resource_is_made_after_the_setup() {
    let device = match eidos_daedalus::gpu::GpuDevice::open() {
        Ok(device) => device,
        Err(error) => {
            let _ = std::io::Write::write_fmt(
                &mut std::io::stderr(),
                format_args!("skipping: {error}\n"),
            );
            return;
        }
    };
    let calibration = CameraCalibration {
        fx: FOCAL,
        fy: FOCAL,
        cx: f64::from(WIDTH) / 2.0,
        cy: f64::from(HEIGHT) / 2.0,
        width: WIDTH,
        height: HEIGHT,
        ..CameraCalibration::default()
    }
    .calibration();
    let config = DenseConfig {
        max_depth_m: 4.0,
        planes: 24,
        mesh_hz: 4.0,
        // A per-tick budget, as deployed: the setup runs on the first tick.
        budget_ms: 2.0,
        ..DenseConfig::default()
    };
    eidos_daedalus::gpu::reset_audit();
    let mut mapper =
        DenseMapper::new(config, &calibration, WIDTH as usize, HEIGHT as usize).expect("mapper");
    for index in 0..FRAMES {
        // As the node does every tick.
        mapper.set_gpu(Some(&device));
        let f = frame(index);
        let image = BorrowedLuma::from_frame(&f).expect("grey");
        mapper
            .push(&image, index as i64 * FRAME_NS, Some(pose_of(index)))
            .expect("push");
    }
    mapper.drain(FRAMES as i64 * FRAME_NS).expect("drain");
    assert_eq!(mapper.backend().name(), "gpu");
    assert!(mapper.volume_on_gpu());
    assert!(mapper.keyframes() >= 1, "no keyframe finished");
    let made = eidos_daedalus::gpu::creates();
    assert!(made > 0, "the setup made nothing");
    let (after, which) = eidos_daedalus::gpu::creates_after_warm();
    assert_eq!(
        after, 0,
        "{after} GPU resources made after the setup ({made} in all): {which:?}"
    );
}
