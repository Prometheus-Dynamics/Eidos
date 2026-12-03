//! `mapping.live_map` reads the frame it is given, whoever made it: a lease
//! of this build with `()` metadata, a lease of this build whose pool carries
//! a host's own metadata (`FramePool<HostMeta>`), and a frame of another
//! build with no lease here (a plugin's host, read through the `styx:frame`
//! table). The same run on each of the three gives the same poses, deltas and
//! trajectory, bit for bit, none faults, and a frame of the other two kinds
//! costs no more allocation than a `()` lease once warm.
//!
//! This binary uses only public API that predates the mapper's frame holder,
//! so it also runs on a tree without it (the fail-before evidence).

mod common;
mod mapping_scene;
mod plugin_frame;

use common::alloc::{CountingAllocator, allocations_during, exclusive};
use eidos_daedalus::mapping::{
    MapDelta, MapPose, MapTrajectory, MappingState, mapping_live_map as mapping_live_map_impl,
};
use eidos_daedalus::pyramid::FramePyramid;
use plugin_frame::{KINDS, kinds};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// Ticks per run: enough for the scene's tags to pose and the map to grow.
const TICKS: usize = 40;
/// Ticks before the allocation counts are compared (the mapper's buffers and
/// the holders of frames of another build are made on the first ticks).
const WARM: usize = 10;

/// One tick's outputs (the run id zeroed: it is new per run), or the fault.
type Tick = Result<(MapPose, MapDelta, MapTrajectory), String>;

/// The run on frames of kind `kind` (an index into [`KINDS`]): each tick's
/// outputs and its heap allocations. The frames are made outside the counted
/// call.
fn run(kind: usize) -> (Vec<Tick>, Vec<u64>) {
    let mut state = MappingState::default();
    let calibration = Some(mapping_scene::calibration());
    let config = mapping_scene::config();
    let mut ticks = Vec::new();
    let mut counts = Vec::new();
    for index in 0..TICKS {
        let lease = mapping_scene::frame(index);
        let (_, frame) = kinds(&lease)
            .into_iter()
            .nth(kind)
            .expect("one of the kinds");
        let pyramid = FramePyramid::from_frame(frame);
        let (count, result) = allocations_during(|| {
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
        });
        counts.push(count);
        ticks.push(match result {
            Ok((pose, delta, _snapshot, _timing, _log, _saved, trajectory)) => Ok((
                (*pose).clone(),
                MapDelta {
                    run_id: 0,
                    ..(*delta).clone()
                },
                MapTrajectory {
                    run_id: 0,
                    ..(*trajectory).clone()
                },
            )),
            Err(fault) => Err(format!("{fault:?}")),
        });
    }
    (ticks, counts)
}

#[test]
fn live_map_reads_every_kind_of_frame() {
    let _exclusive = exclusive();
    let (unit, unit_counts) = run(0);
    // The `()` run is not trivial: every tick succeeds and the scene poses.
    let posed = unit
        .iter()
        .filter(|tick| matches!(tick, Ok((pose, ..)) if pose.estimate.is_some()))
        .count();
    assert!(
        unit.iter().all(Result::is_ok),
        "lease<()>: {:?}",
        unit.iter().find(|tick| tick.is_err())
    );
    assert!(
        posed >= TICKS / 2,
        "lease<()>: {posed} of {TICKS} ticks posed"
    );
    let unit_warm: u64 = unit_counts[WARM..].iter().sum();
    // Every kind is run and judged before the test fails, so a failure names
    // each kind's fault.
    let mut failures = Vec::new();
    for (kind, name) in KINDS.iter().enumerate().skip(1) {
        let (ticks, counts) = run(kind);
        let faults: Vec<_> = ticks
            .iter()
            .filter_map(|tick| tick.as_ref().err())
            .collect();
        if let Some(first) = faults.first() {
            failures.push(format!(
                "{name}: {} of {TICKS} ticks fault, first: {first}",
                faults.len()
            ));
            continue;
        }
        if ticks != unit {
            failures.push(format!("{name}: the outputs differ from lease<()>'s"));
        }
        let warm: u64 = counts[WARM..].iter().sum();
        if warm > unit_warm {
            failures.push(format!(
                "{name}: {warm} allocations on the warm ticks, lease<()> {unit_warm} \
                 (per tick {:?} against {:?})",
                &counts[WARM..],
                &unit_counts[WARM..]
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
