//! The frames the live mapper holds past their tick, of every kind, are the
//! caller's frames held in place, never copies:
//! - `mapping.live_map` holds the frame as its tracker's previous frame: a
//!   share of the lease for a frame of this build (as the Eidos lease for
//!   `()` metadata, erased for a host's `FramePool<HostMeta>`), and the
//!   `styx:frame` value itself for a frame of another build; its first pixel
//!   is the source buffer's.
//! - With a map budget, a commit the budget leaves queued holds the frame
//!   too ([`FrameInput::held`]): every held frame (the previous one and each
//!   queued commit's) reads the source buffer, and the run's outputs are bit
//!   for bit those of the `()` lease and of a borrowed frame whose queued
//!   commits read a copy.

mod common;
mod mapping_scene;
mod plugin_frame;

use std::collections::BTreeSet;
use std::sync::Arc;

use eidos_core::{EidosError, FrameEntry, FrameLease, FrameRef, MemoryKind};
use eidos_daedalus::frames::{StyxFrame, read_frame};
use eidos_daedalus::mapping::{MappingState, mapping_live_map as mapping_live_map_impl};
use eidos_daedalus::pyramid::FramePyramid;
use eidos_frame::BorrowedLuma;
use eidos_mapping::{
    CameraSetup, FrameHolder, FrameInput, LiveMapper, MapFrame, MapSnapshot, MapperConfig,
};
use plugin_frame::{KINDS, host_meta_lease, kinds, relay, unit};

/// Ticks per run.
const TICKS: usize = 40;

/// The address of `frame`'s first visible luma pixel.
fn first_pixel(frame: FrameRef<'_>) -> usize {
    BorrowedLuma::from_frame_ref(frame)
        .expect("a luma frame")
        .data()
        .as_ptr() as usize
}

/// The address of the first pixel of a held frame.
fn held_pixel(frame: &MapFrame) -> usize {
    let read = frame.read().expect("a readable held frame");
    first_pixel(read.frame_ref())
}

/// The variant a held frame of each kind must be.
fn expected_variant(kind: usize, frame: &MapFrame) -> bool {
    match kind {
        0 => matches!(frame, MapFrame::Lease(_)),
        1 => matches!(frame, MapFrame::Erased(_)),
        _ => matches!(frame, MapFrame::Holder(_)),
    }
}

#[test]
fn live_map_holds_the_previous_frame_of_every_kind_in_place() {
    for (kind, name) in KINDS.iter().enumerate() {
        let mut state = MappingState::default();
        let calibration = Some(mapping_scene::calibration());
        let config = mapping_scene::config();
        let mut held_ticks = 0;
        for index in 0..TICKS {
            let lease = mapping_scene::frame(index);
            let (_, frame) = kinds(&lease)
                .into_iter()
                .nth(kind)
                .expect("one of the kinds");
            let source = {
                let read = read_frame(&frame).expect("readable");
                first_pixel(read.frame_ref())
            };
            let pyramid = FramePyramid::from_frame(frame);
            mapping_live_map_impl(
                &pyramid,
                calibration.as_ref(),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                config,
                &mut state,
            )
            .unwrap_or_else(|fault| panic!("{name} tick {index}: {fault:?}"));
            let held = state.held_frames();
            assert_eq!(held.len(), 1, "{name} tick {index}: one previous frame");
            assert!(
                expected_variant(kind, held[0]),
                "{name} tick {index}: held as {:?}",
                held[0]
            );
            assert_eq!(
                held_pixel(held[0]),
                source,
                "{name} tick {index}: the held frame is not the source buffer"
            );
            held_ticks += 1;
            drop(pyramid);
        }
        assert_eq!(held_ticks, TICKS);
    }
}

/// A frame of another build held for the mapper: its `styx:frame` value
/// (here a `Relay`, read through its own table) and its entry.
struct RelayHolder {
    frame: StyxFrame,
    entry: FrameEntry,
    kind: MemoryKind,
}

impl FrameHolder for RelayHolder {
    fn frame_ref(&self) -> Result<FrameRef<'_>, EidosError> {
        let bytes = self.frame.bytes().ok_or(EidosError::FrameNotReadable {
            residency: self.kind,
        })?;
        Ok(FrameRef::new(&self.entry, bytes, self.kind))
    }
}

/// How the budgeted run hands the mapper its frames.
#[derive(Clone, Copy, Debug)]
enum Feed {
    /// Borrowed (`FrameInput::new` with the previous frame): a queued commit
    /// reads a copy.
    Borrowed,
    /// Held, of kind `KINDS[k]`.
    Held(usize),
}

/// A budgeted run's per-tick outputs, its final snapshot (run id zeroed),
/// the most frames held at once, and whether every held frame read a source
/// buffer.
struct Run {
    ticks: Vec<String>,
    snapshot: MapSnapshot,
    most_held: usize,
    all_in_place: bool,
    any_in_place: bool,
}

/// The scene with a map budget of 0 µs: one map step per tick, the rest
/// queued, so commits outlive their tick (up to the queue's cap).
fn budgeted(feed: Feed) -> Run {
    let calibration = mapping_scene::calibration().calibration();
    let mut config = MapperConfig::new(
        mapping_scene::TAG_SIDE_M,
        mapping_scene::WIDTH as usize,
        mapping_scene::HEIGHT as usize,
    );
    config.tracker.dictionary = eidos_aruco::ArucoDictionaryKind::AprilTag36h11;
    config.map_budget_us = Some(0);
    let mut mapper = LiveMapper::new(config, CameraSetup::Known(calibration));
    // The source frames, kept until the run ends: a held frame must read one.
    let mut sources: Vec<FrameLease> = Vec::new();
    let mut host_pools = Vec::new();
    let mut addresses = BTreeSet::new();
    let mut ticks = Vec::new();
    let (mut most_held, mut all_in_place, mut any_in_place) = (0, true, false);
    for index in 0..TICKS {
        let lease = mapping_scene::frame(index);
        let t_ns = index as i64 * 33_333_333;
        let out = match feed {
            Feed::Borrowed => {
                addresses.insert(first_pixel((&lease).into()));
                let input = FrameInput::new(t_ns, &lease);
                let input = match sources.last() {
                    Some(previous) => input.with_previous(previous),
                    None => input,
                };
                mapper.process(input)
            }
            Feed::Held(kind) => {
                let held = match kind {
                    0 => MapFrame::Lease(lease.share()),
                    1 => {
                        let (pool, host) = host_meta_lease(&lease);
                        host_pools.push(pool);
                        MapFrame::Erased(host.erase())
                    }
                    _ => MapFrame::Holder(Arc::new(RelayHolder {
                        frame: relay(unit(&lease)),
                        entry: *lease.entry(),
                        kind: lease.memory_kind(),
                    })),
                };
                addresses.insert(held_pixel(&held));
                if let MapFrame::Holder(_) = held {
                    // The relayed bytes are the lease's own mapping.
                    assert_eq!(held_pixel(&held), first_pixel((&lease).into()));
                }
                mapper.process(FrameInput::held(t_ns, held))
            }
        }
        .unwrap_or_else(|error| panic!("{feed:?} tick {index}: {error}"));
        ticks.push(format!(
            "{:?} {:?} {:?} {:?} {:?} {:?}",
            out.status, out.pose, out.weak, out.alignment, out.record, out.revised
        ));
        let held = mapper.held_frames();
        most_held = most_held.max(held.len());
        for frame in held {
            let in_place = addresses.contains(&held_pixel(frame));
            all_in_place &= in_place;
            any_in_place |= in_place;
            if let Feed::Held(kind) = feed {
                assert!(
                    expected_variant(kind, frame),
                    "{feed:?} tick {index}: held as {frame:?}"
                );
            }
        }
        sources.push(lease);
    }
    let snapshot = MapSnapshot {
        run_id: 0,
        ..mapper.snapshot()
    };
    Run {
        ticks,
        snapshot,
        most_held,
        all_in_place,
        any_in_place,
    }
}

#[test]
fn queued_commits_hold_every_kind_of_frame_in_place() {
    let unit = budgeted(Feed::Held(0));
    // Not trivial: the scene poses, and commits outlive their tick.
    let posed = unit
        .ticks
        .iter()
        .filter(|t| t.contains("Some(PoseEstimate"))
        .count();
    assert!(
        posed >= TICKS / 2,
        "lease<()>: {posed} of {TICKS} ticks posed"
    );
    assert!(
        unit.most_held > 1,
        "no commit outlived its tick ({} frames held at most)",
        unit.most_held
    );
    for (kind, name) in KINDS.iter().enumerate() {
        let run = if kind == 0 {
            &unit
        } else {
            &budgeted(Feed::Held(kind))
        };
        assert!(
            run.all_in_place,
            "{name}: a held frame is not a source frame (copied)"
        );
        assert_eq!(run.most_held, unit.most_held, "{name}: frames held at most");
        assert!(
            run.ticks == unit.ticks,
            "{name}: the outputs differ from lease<()>'s"
        );
        assert!(
            run.snapshot == unit.snapshot,
            "{name}: the snapshot differs from lease<()>'s"
        );
    }
    // A borrowed frame's queued commits read a copy (the test tells the two
    // apart), with the same outputs.
    let borrowed = budgeted(Feed::Borrowed);
    assert!(
        !borrowed.any_in_place,
        "a borrowed frame's queued commit reads the caller's buffer"
    );
    assert!(
        borrowed.ticks == unit.ticks,
        "borrowed: the outputs differ from the held lease<()>'s"
    );
    assert!(
        borrowed.snapshot == unit.snapshot,
        "borrowed: the snapshot differs"
    );
}
