//! The frame read (`eidos_daedalus::frames::read_frame`) and the pyramid
//! levels the mask stages share: every kind of frame is read in place (the
//! node reads the very bytes the frame's buffer holds, and the read
//! allocates nothing), only a frame of this build with `()` metadata has its
//! levels shared between stages, and each frame whose levels cannot be named
//! safely is refused sharing by name, also in the case that would collide:
//! a later frame whose buffer record and generation equal an earlier one's
//! gets its own level, never the earlier frame's.
//!
//! Its own binary: the shared levels are one table per process.

mod common;
mod plugin_frame;

use common::alloc::{CountingAllocator, allocations_during, exclusive};
use common::{half_level, marker_scene, visible_bytes};
use eidos_aruco::{ArucoDictionaryKind, ArucoMaskPrep, ArucoMaskPrepArgs};
use eidos_core::{FrameLease, FrameRef};
use eidos_daedalus::aruco::Dictionary;
use eidos_daedalus::aruco::{MaskPrepConfig, MaskPrepState, mask_prep};
use eidos_daedalus::calibration::{CalibrationTarget, TargetKind, spec_of};
use eidos_daedalus::frames::{
    LEVELS_NOT_SHARED_FOREIGN_FD, LEVELS_NOT_SHARED_FOREIGN_HOST, LEVELS_NOT_SHARED_METADATA,
    StyxFrame, read_frame,
};
use eidos_daedalus::pyramid::FramePyramid;
use eidos_detectors::calibration_target::{CharucoBoard, TargetDetector};
use plugin_frame::{
    HostMeta, host_meta, host_meta_lease, kinds, mask_has_structure, relay, relay_with, unit,
};
use styx_daedalus::{FrameBufferC, MEMORY_DMABUF};
use styx_frame::FramePool;

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn scene(shift: usize) -> FrameLease {
    marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10],
        320,
        200,
        shift,
        7,
    )
}

/// The first visible byte of `frame`'s luma plane.
fn first_pixel(frame: FrameRef<'_>) -> *const u8 {
    frame
        .luma_rows()
        .expect("luma")
        .row(0)
        .expect("row")
        .data()
        .as_ptr()
}

/// The mask the stage writes on `frame`'s half-size level, called directly.
fn mask_of_half_level(frame: &FrameLease) -> Vec<u8> {
    let level = half_level(frame);
    let mut prep = ArucoMaskPrep::new(MaskPrepConfig::default().stage_config());
    let (width, height) = common::size(&level);
    let mut mask = eidos_frame::allocate_mask(width, height).expect("mask");
    prep.apply(ArucoMaskPrepArgs {
        src: (&level).into(),
        dst: &mut mask,
    })
    .expect("mask prep");
    let mask = visible_bytes(mask.as_frame());
    assert!(
        mask_has_structure(&mask),
        "the direct mask has set and clear pixels"
    );
    mask
}

/// The mask `aruco.mask_prep` (level 1, downscaled) writes on `frame`, with
/// a stage of its own, as another graph's stage would be.
fn node_mask(frame: &StyxFrame) -> Vec<u8> {
    let mut state = MaskPrepState::default();
    let pyramid = FramePyramid::from_frame(frame.clone());
    let mask = mask_prep(&pyramid, None, MaskPrepConfig::default(), &mut state).expect("mask prep");
    assert_eq!(mask.placement.level, 1);
    let mask = visible_bytes(mask.mask.as_frame());
    assert!(
        mask_has_structure(&mask),
        "the node's mask has set and clear pixels"
    );
    mask
}

#[test]
fn every_kind_of_frame_is_read_in_place_without_allocating() {
    let _exclusive = exclusive();
    let frame = scene(0);
    let rows = FrameRef::from(&frame).luma_rows().expect("luma");
    let first_row = rows.row(0).expect("row").data();
    assert!(
        first_row.iter().any(|&v| v != first_row[0]),
        "the scene's pixels are not uniform"
    );
    let ours = first_pixel((&frame).into());
    for (name, value) in [
        ("lease<()>", unit(&frame)),
        ("other build", relay(unit(&frame))),
    ] {
        let (allocations, read) = allocations_during(|| read_frame(&value).expect("read"));
        assert_eq!(allocations, 0, "{name}: the read allocates nothing");
        assert_eq!(
            first_pixel(read.frame_ref()),
            ours,
            "{name}: the frame's own bytes, not a copy"
        );
    }
    let (pool, lease) = host_meta_lease(&frame);
    let read = lease.read().expect("readable");
    let theirs = first_pixel(FrameRef::new(
        lease.entry(),
        read.bytes(),
        lease.memory_kind(),
    ));
    drop(read);
    let value = StyxFrame::from_lease(lease, pool.buffer_size()).expect("frame value");
    let (allocations, read) = allocations_during(|| read_frame(&value).expect("read"));
    assert_eq!(
        allocations, 0,
        "lease<HostMeta>: the read allocates nothing"
    );
    assert_eq!(
        first_pixel(read.frame_ref()),
        theirs,
        "lease<HostMeta>: the host pool's own bytes, not a copy"
    );
    assert!(read.lease().is_none(), "no FrameLease<()> is made of it");
}

#[test]
fn a_unit_lease_shares_its_levels() {
    let _exclusive = exclusive();
    let frame = scene(0);
    let value = unit(&frame);
    assert_eq!(read_frame(&value).expect("read").levels_not_shared(), None);
    assert_eq!(node_mask(&value), mask_of_half_level(&frame));
}

#[test]
fn steady_ticks_on_unshared_frames_allocate_nothing() {
    let _exclusive = exclusive();
    let frames = [scene(0), scene(6)];
    for (name, make) in [
        ("lease<HostMeta>", host_meta as fn(&FrameLease) -> StyxFrame),
        ("other build", |frame: &FrameLease| relay(unit(frame))),
    ] {
        let values: Vec<FramePyramid> = frames
            .iter()
            .map(|f| FramePyramid::from_frame(make(f)))
            .collect();
        let mut state = MaskPrepState::default();
        let config = MaskPrepConfig::default();
        for value in &values {
            drop(mask_prep(value, None, config, &mut state).expect("warm"));
        }
        for (value, frame) in values.iter().zip(&frames) {
            let (allocations, mask) =
                allocations_during(|| mask_prep(value, None, config, &mut state).expect("tick"));
            assert_eq!(
                visible_bytes(mask.mask.as_frame()),
                mask_of_half_level(frame),
                "{name}: the level of this frame"
            );
            drop(mask);
            assert_eq!(allocations, 0, "{name}: its own level is refilled in place");
        }
    }
}

/// Residual collision 1: a frame of this build whose pool carries other
/// metadata. Its lease gives no pool to hold, so all that could name it is
/// its buffer and generation, and a new pool's first frame has the same
/// ones as the last pool's: the levels are not shared, named so, and the
/// new frame gets its own level.
#[test]
fn a_new_pool_with_the_same_buffer_and_generation_is_refused_sharing() {
    let _exclusive = exclusive();
    let old = scene(0);
    let new = scene(40);
    assert_ne!(mask_of_half_level(&old), mask_of_half_level(&new));

    let (pool, mut lease) = host_meta_lease(&old);
    *lease.meta_mut().expect("sole") = HostMeta::default();
    let identity = (lease.buffer_index(), lease.generation());
    let first = StyxFrame::from_lease(lease, pool.buffer_size()).expect("value");
    assert_eq!(
        read_frame(&first).expect("read").levels_not_shared(),
        Some(LEVELS_NOT_SHARED_METADATA)
    );
    assert_eq!(node_mask(&first), mask_of_half_level(&old));
    drop((first, pool));

    // Another pool, maybe at the same address: its first frame has the
    // same buffer index and generation as the last pool's.
    let pool: FramePool<HostMeta> = FramePool::host(1, old.pool().buffer_size()).expect("new pool");
    let mut lease = pool.acquire(*new.entry()).expect("buffer");
    plugin_frame::fill_from(&mut lease, &new);
    assert_eq!(
        (lease.buffer_index(), lease.generation()),
        identity,
        "the collision: the same buffer and generation"
    );
    let second = StyxFrame::from_lease(lease, pool.buffer_size()).expect("value");
    assert_eq!(
        read_frame(&second).expect("read").levels_not_shared(),
        Some(LEVELS_NOT_SHARED_METADATA),
        "refused sharing, by name"
    );
    assert_eq!(
        node_mask(&second),
        mask_of_half_level(&new),
        "the new frame's own level, not the old frame's"
    );
}

/// What a frame of another build in a dma-buf says of its buffer.
fn dmabuf_record(fd: i32) -> FrameBufferC {
    FrameBufferC {
        fd,
        kind: MEMORY_DMABUF,
        offset: 0,
        len: 1 << 20,
        ..FrameBufferC::default()
    }
}

/// Residual collision 2: a frame of another build in a descriptor. The
/// descriptor number, offset and generation name it only while the
/// descriptor is open: once closed, the next buffer can get the same number,
/// counting its generations from 1 again. Two frames with the same record
/// and generation are refused sharing, named so, and each gets its own
/// level.
#[test]
fn a_reused_descriptor_with_the_same_generation_is_refused_sharing() {
    let _exclusive = exclusive();
    let old = scene(0);
    let new = scene(40);
    let first = relay_with(unit(&old), Some(dmabuf_record(9)), Some(1));
    let second = relay_with(unit(&new), Some(dmabuf_record(9)), Some(1));
    assert_eq!(
        first.buffer(),
        second.buffer(),
        "the same descriptor record"
    );
    assert_eq!(first.entry().generation, second.entry().generation);
    for (frame, value) in [(&old, &first), (&new, &second)] {
        assert_eq!(
            read_frame(value).expect("read").levels_not_shared(),
            Some(LEVELS_NOT_SHARED_FOREIGN_FD),
            "refused sharing, by name"
        );
        assert_eq!(
            node_mask(value),
            mask_of_half_level(frame),
            "each frame's own level"
        );
    }
}

/// Residual collision 3: a frame of another build in host memory. It has no
/// descriptor, so nothing but its address and generation could name it,
/// and a later buffer at the same address counts from 1 too: refused
/// sharing, named so, each frame its own level.
#[test]
fn a_host_memory_frame_of_another_build_is_refused_sharing() {
    let _exclusive = exclusive();
    let old = scene(0);
    let new = scene(40);
    let first = relay_with(unit(&old), None, Some(1));
    let second = relay_with(unit(&new), None, Some(1));
    assert_eq!(first.buffer().fd, -1, "no descriptor");
    assert_eq!(first.entry().generation, second.entry().generation);
    for (frame, value) in [(&old, &first), (&new, &second)] {
        assert_eq!(
            read_frame(value).expect("read").levels_not_shared(),
            Some(LEVELS_NOT_SHARED_FOREIGN_HOST),
            "refused sharing, by name"
        );
        assert_eq!(
            node_mask(value),
            mask_of_half_level(frame),
            "each frame's own level"
        );
    }
}

/// `TargetDetector::detect_ref` on `scene` and its half-size level, each
/// read through `read_frame` as each kind of frame: the `()` lease finds
/// the target with corners, and every kind finds the same views, bit for
/// bit.
fn detect_ref_on_every_kind(scene: &FrameLease, target: &CalibrationTarget) {
    let half = half_level(scene);
    let (frames, levels) = (kinds(scene), kinds(&half));
    let mut found = Vec::new();
    for ((name, frame), (_, level)) in frames.iter().zip(&levels) {
        let mut detector = TargetDetector::new(spec_of(target).expect("target"));
        let (frame, level) = (
            read_frame(frame).expect("read"),
            read_frame(level).expect("read"),
        );
        let views = detector
            .detect_ref(frame.frame_ref(), level.frame_ref())
            .unwrap_or_else(|error| panic!("{name}: detect_ref: {error:?}"));
        if found.is_empty() {
            assert!(!views.is_empty(), "{name}: the target is found");
            assert!(
                views.iter().all(|view| !view.points.is_empty()),
                "{name}: with corners"
            );
        }
        found.push((*name, views));
    }
    let (_, first) = &found[0];
    for (name, views) in &found[1..] {
        assert_eq!(views, first, "{name} finds what lease<()> finds");
    }
}

#[test]
fn detect_ref_reads_a_chessboard_of_every_kind() {
    let _exclusive = exclusive();
    detect_ref_on_every_kind(
        &plugin_frame::chessboard_scene(5, 7, 1),
        &CalibrationTarget {
            kind: TargetKind::Chessboard,
            rows: 5,
            cols: 7,
            square_m: 0.03,
            ..CalibrationTarget::default()
        },
    );
}

#[test]
fn detect_ref_reads_a_charuco_board_of_every_kind() {
    let _exclusive = exclusive();
    let board =
        CharucoBoard::new(6, 5, 0.04, 0.03, ArucoDictionaryKind::Aruco4x4_50).expect("board");
    detect_ref_on_every_kind(
        &plugin_frame::charuco_scene(&board, 1),
        &CalibrationTarget {
            kind: TargetKind::Charuco,
            squares_x: 6,
            squares_y: 5,
            square_m: 0.04,
            marker_m: 0.03,
            dictionary: Dictionary::Aruco4x4_50,
            ..CalibrationTarget::default()
        },
    );
}

#[test]
fn detect_ref_reads_tags_of_every_kind() {
    let _exclusive = exclusive();
    detect_ref_on_every_kind(
        &marker_scene(
            ArucoDictionaryKind::Aruco4x4_50,
            &[3, 10, 17],
            640,
            400,
            0,
            1,
        ),
        &CalibrationTarget {
            kind: TargetKind::Tags,
            tag_size_m: 0.05,
            dictionary: Dictionary::Aruco4x4_50,
            ..CalibrationTarget::default()
        },
    );
}
