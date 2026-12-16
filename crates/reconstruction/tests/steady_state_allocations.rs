//! Integration, raycasting and surface extraction make no heap allocation
//! once the blocks a view needs exist and the outputs have grown.
//!
//! A counting global allocator tallies allocation calls made on the test's
//! own thread (other test threads are not counted). Each operation runs
//! over a few nearby views to warm up, then over them again with the
//! count checked to stay zero.
#![allow(unsafe_code)]

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use common::*;
use eidos_reconstruction::{
    CloudConfig, DepthImage, ExtractionConfig, IntegrationConfig, MeshExtractor, PointCloud,
    RaycastConfig, Raycaster, RenderedView, TriangleMesh, TsdfConfig, TsdfIntegrator, TsdfVolume,
    extract_surface_points,
};

struct CountingAllocator;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

fn note_allocation() {
    // `try_with` because the allocator also runs while thread-locals are
    // being torn down.
    let _ = COUNTING.try_with(|counting| {
        if counting.get() {
            let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        }
    });
}

// SAFETY: every method forwards to `System` with the caller's arguments
// unchanged, so `System`'s guarantees carry over; the bookkeeping only
// touches const-initialised thread-locals, which never allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `alloc_zeroed`'s
        // contract.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `realloc`'s
        // contract for `ptr`, which `System` allocated.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded unchanged; `ptr` came from `System` with
        // `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// Heap allocation calls made by `call` on this thread.
fn allocations_during(mut call: impl FnMut()) -> u64 {
    ALLOCATIONS.with(|count| count.set(0));
    COUNTING.with(|counting| counting.set(true));
    call();
    COUNTING.with(|counting| counting.set(false));
    ALLOCATIONS.with(Cell::get)
}

#[test]
fn integration_rendering_and_extraction_do_not_allocate_once_warm() {
    let (w, h) = (320, 240);
    let calibration = fisheye(w, h);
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
        ],
    };
    let poses: Vec<_> = (0..3)
        .map(|k| {
            look_at(
                [0.8, -0.5 + 0.02 * k as f64, 1.2],
                [0.2, 0.2, 0.5],
                [0.0, 0.0, 1.0],
            )
        })
        .collect();
    let frames: Vec<(Vec<f32>, Vec<u8>)> = poses
        .iter()
        .map(|pose| {
            render(&scene, &calibration, pose, w, h, |p| {
                (p[2] * 80.0).clamp(0.0, 255.0) as u8
            })
        })
        .collect();
    let mut volume = TsdfVolume::new(TsdfConfig::with_voxel_size(0.04)).unwrap();
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).unwrap();
    let mut raycaster = Raycaster::new();
    let mut extractor = MeshExtractor::new();
    let (mut view, mut mesh, mut cloud) = (
        RenderedView::default(),
        TriangleMesh::default(),
        PointCloud::default(),
    );
    let mut run = |volume: &mut TsdfVolume| {
        for ((depth, grey), pose) in frames.iter().zip(&poses) {
            let image = DepthImage::tight(depth, w, h)
                .unwrap()
                .with_grey(grey, w)
                .unwrap();
            integrator
                .integrate(volume, &image, &calibration, pose)
                .unwrap();
            raycaster
                .render(
                    volume,
                    &calibration,
                    pose,
                    w,
                    h,
                    &RaycastConfig::default(),
                    &mut view,
                )
                .unwrap();
        }
        extractor.extract(volume, &ExtractionConfig::default(), &mut mesh);
        extract_surface_points(volume, &CloudConfig::default(), &mut cloud);
    };
    // Twice to warm up: the second pass allocates no blocks.
    run(&mut volume);
    run(&mut volume);
    let blocks = volume.block_count();
    assert_eq!(allocations_during(|| run(&mut volume)), 0);
    assert_eq!(volume.block_count(), blocks);
    assert!(mesh.triangle_count() > 1000 && cloud.len() > 1000 && view.hits() > 1000);
}

#[test]
fn compact8_integration_rendering_and_extraction_do_not_allocate_once_warm() {
    let (w, h) = (320, 240);
    let calibration = fisheye(w, h);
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
        ],
    };
    let poses: Vec<_> = (0..3)
        .map(|k| {
            look_at(
                [0.8, -0.5 + 0.02 * k as f64, 1.2],
                [0.2, 0.2, 0.5],
                [0.0, 0.0, 1.0],
            )
        })
        .collect();
    let frames: Vec<Vec<f32>> = poses
        .iter()
        .map(|pose| render(&scene, &calibration, pose, w, h, |_| 0).0)
        .collect();
    let mut volume = TsdfVolume::new_compact(TsdfConfig::with_voxel_size(0.04)).unwrap();
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).unwrap();
    let mut raycaster = Raycaster::new();
    let mut extractor = MeshExtractor::new();
    let (mut view, mut mesh, mut cloud) = (
        RenderedView::default(),
        TriangleMesh::default(),
        PointCloud::default(),
    );
    let mut run = |volume: &mut TsdfVolume| {
        for (depth, pose) in frames.iter().zip(&poses) {
            let image = DepthImage::tight(depth, w, h).unwrap();
            integrator
                .integrate(volume, &image, &calibration, pose)
                .unwrap();
            raycaster
                .render(
                    volume,
                    &calibration,
                    pose,
                    w,
                    h,
                    &RaycastConfig::default(),
                    &mut view,
                )
                .unwrap();
        }
        extractor.extract(volume, &ExtractionConfig::default(), &mut mesh);
        extract_surface_points(volume, &CloudConfig::default(), &mut cloud);
    };
    run(&mut volume);
    run(&mut volume);
    let blocks = volume.block_count();
    assert_eq!(allocations_during(|| run(&mut volume)), 0);
    assert_eq!(volume.block_count(), blocks);
    assert!(mesh.triangle_count() > 1000 && cloud.len() > 1000 && view.hits() > 1000);
}
