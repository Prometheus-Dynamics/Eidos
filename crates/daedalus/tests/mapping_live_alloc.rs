//! `mapping.live_map` allocates nothing once warm, on the scene of
//! `tests/mapping_live.rs` (`mapping_scene`). Its own binary: a counting
//! binary runs its tests one at a time (`common::alloc::exclusive`), and
//! `mapping_live.rs`'s other tests stay parallel.

mod common;
mod mapping_scene;

use common::alloc::{CountingAllocator, allocations_during, exclusive};
use eidos_daedalus::mapping::{MappingState, mapping_live_map};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// Tags and the live map on one core, once the map has seen the whole of a
/// back-and-forth sweep: no tick allocates. The camera sweeps the scene
/// forward and back (`SWEEP` frames each way). Revisits add no map keyframes
/// and no budget cells, but the tag map's refit samples a log of every
/// keyframe's sightings, whose sampled views grow until the log holds twice
/// the refit's 150 keyframes (1500 frames); after `WARM_SWEEPS` (1800 frames)
/// the ticks of the next sweeps make no heap allocation (frames are made, and
/// outputs dropped, outside the counted call). The node is called directly:
/// the Daedalus runtime's own per-tick allocations are upstream's. About
/// 3 minutes at the test profile's opt-level 1, so it runs in release (CI's
/// `release-tests` job).
#[test]
#[ignore = "2,000 ticks: the release job runs it (cargo test --release --test mapping_live_alloc -- --ignored)"]
fn tags_and_the_live_map_allocate_nothing_once_warm() {
    let _exclusive = exclusive();
    const SWEEP: usize = 30;
    const WARM_SWEEPS: usize = 30;
    const MEASURED_SWEEPS: usize = 4;
    let position = |tick: usize| {
        let phase = tick % (2 * SWEEP);
        let step = if phase < SWEEP {
            phase
        } else {
            2 * SWEEP - phase
        };
        step as f64 * mapping_scene::STEP_M
    };
    let mut state = MappingState::default();
    let calibration = Some(mapping_scene::calibration());
    let config = mapping_scene::config();
    let mut counts = Vec::new();
    for tick in 0..(WARM_SWEEPS + MEASURED_SWEEPS) * 2 * SWEEP {
        let image = mapping_scene::frame_at(position(tick), tick);
        let pyramid = eidos_daedalus::pyramid::FramePyramid::from_frame(common::styx_frame(&image));
        let (count, result) = allocations_during(|| {
            mapping_live_map(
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
        let outputs = result.expect("tick");
        drop(outputs);
        if tick >= WARM_SWEEPS * 2 * SWEEP {
            counts.push((tick, count));
        }
    }
    let allocating: Vec<_> = counts.iter().filter(|(_, count)| *count > 0).collect();
    assert!(
        allocating.is_empty(),
        "{} of {} warm ticks allocate: {:?}",
        allocating.len(),
        counts.len(),
        &allocating[..allocating.len().min(20)]
    );
}
