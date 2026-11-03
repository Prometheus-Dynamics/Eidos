//! The GPU frame import (`gpu` feature, Linux, an adapter and
//! `/dev/dma_heap/system`): frames in dmabufs, as a camera gives them, drive
//! the dense mapper on the GPU; each keyframe's frame is imported and halved
//! on the GPU into the sweep's reference, and the mapper's test hook
//! (`DenseMapper::check_frame_imports`) reads every imported reference back
//! against the CPU's half. Every one must be identical. The GPU lane runs it
//! on lavapipe and radeon.

#![cfg(all(feature = "gpu", target_os = "linux"))]
#![allow(clippy::print_stderr)] // the skips and the count are the output

use eidos_benches::DmabufFrames;
use eidos_calibration::{RotationMatrix3, Se3Transform, Translation3};
use eidos_daedalus::dense::{DenseConfig, DenseMapper};
use eidos_daedalus::types::CameraCalibration;
use eidos_frame::BorrowedLuma;

const WIDTH: u32 = 320;
const HEIGHT: u32 = 200;
const FOCAL: f64 = 250.0;
const STEP_M: f64 = 0.02;
/// 120 fps timestamps.
const FRAME_NS: i64 = 8_333_333;
const FRAMES: usize = 120;

fn noise(x: f64, y: f64) -> f64 {
    let (i, j) = (x.floor() as i64, y.floor() as i64);
    let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ (j as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    f64::from(h & 0xFF)
}

/// A textured near patch over a textured background, the camera at
/// `index * STEP_M` along x (tight rows).
fn pixels(index: usize) -> Vec<u8> {
    let camera_x = index as f64 * STEP_M;
    let (cx, cy) = (f64::from(WIDTH) / 2.0, f64::from(HEIGHT) / 2.0);
    let mut out = Vec::with_capacity((WIDTH * HEIGHT) as usize);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let (px, py) = (f64::from(x), f64::from(y));
            let (nx, ny) = ((px - cx) * 1.5 / FOCAL + camera_x, (py - cy) * 1.5 / FOCAL);
            out.push(if nx.abs() < 0.45 && ny.abs() < 0.3 {
                (noise(nx * 60.0, ny * 60.0) * 0.8 + 40.0) as u8
            } else {
                let (fx, fy) = ((px - cx) * 3.0 / FOCAL + camera_x, (py - cy) * 3.0 / FOCAL);
                (noise(fx * 60.0 + 97.0, fy * 60.0 + 31.0) * 0.6 + 100.0) as u8
            });
        }
    }
    out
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
fn imported_references_equal_the_cpu_half() {
    let device = match eidos_daedalus::gpu::GpuDevice::open() {
        Ok(device) => device,
        Err(error) => {
            eprintln!("gpu frame import skipped: {error}");
            return;
        }
    };
    let mut pool = match DmabufFrames::new(WIDTH, HEIGHT, 6) {
        Ok(pool) => pool,
        Err(error) => {
            eprintln!("gpu frame import skipped: {error}");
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
        budget_ms: 2.0,
        backend: eidos_daedalus::backend::ComputeBackend::Gpu,
        ..DenseConfig::default()
    };
    let imports = daedalus::gpu::GpuFrameImports::new(&device.context, 8);
    let mut mapper =
        DenseMapper::new(config, &calibration, WIDTH as usize, HEIGHT as usize).expect("mapper");
    mapper.check_frame_imports();
    for index in 0..FRAMES {
        // As the node does every tick.
        mapper.set_gpu(Some(&device));
        let frame = pool
            .frame(&pixels(index), index as u64 * FRAME_NS as u64)
            .expect("dmabuf frame");
        let image = BorrowedLuma::from_frame(&frame).expect("grey");
        let arrived = mapper.arrived();
        mapper
            .push(&image, index as i64 * FRAME_NS, Some(pose_of(index)))
            .expect("push");
        // A keyframe accepted on this frame: its reference from the frame.
        if mapper.arrived() > arrived {
            mapper.import_frame(mapper.frames() - 1, &frame, &imports);
        }
    }
    mapper.drain(FRAMES as i64 * FRAME_NS).expect("drain");
    assert_eq!(mapper.backend().name(), "gpu");
    let checks = mapper.frame_import_checks();
    assert!(!checks.is_empty(), "no keyframe took an imported reference");
    for check in checks {
        let (differ, of) = check.differ.clone().expect("reference readback");
        assert_eq!(
            differ, 0,
            "keyframe {}: {differ} of {of} pixels differ from the CPU's half",
            check.key
        );
        assert_eq!(of, (WIDTH as usize / 4) * (HEIGHT as usize / 4));
    }
    eprintln!(
        "gpu frame import: {} keyframes, every reference equal to the CPU's half",
        checks.len()
    );
}
