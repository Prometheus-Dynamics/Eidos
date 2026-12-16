use crate::ScratchReuseObservation;
use eidos_scratch::Scratch;

pub fn observe_scratch_reuse<F>(iterations: usize, mut run: F) -> ScratchReuseObservation
where
    F: FnMut(&mut Scratch),
{
    let mut reused = Scratch::new();
    crate::case::counted(|| {
        for _ in 0..iterations {
            run(&mut reused);
            reused.clear();
        }
    });

    let mut one_shot_growth_events = 0u64;
    let mut one_shot_peak_capacity_bytes = 0usize;
    crate::case::counted(|| {
        for _ in 0..iterations {
            let mut scratch = Scratch::new();
            run(&mut scratch);
            let diagnostics = scratch.diagnostics();
            one_shot_growth_events =
                one_shot_growth_events.saturating_add(diagnostics.growth_events);
            one_shot_peak_capacity_bytes =
                one_shot_peak_capacity_bytes.max(diagnostics.peak_capacity_bytes);
        }
    });

    ScratchReuseObservation {
        iterations,
        reused: reused.diagnostics(),
        one_shot_growth_events,
        one_shot_peak_capacity_bytes,
    }
}
