//! A similarity pose graph makes no heap allocation on warm solves: once the
//! analysis of its structure exists and the nodes are reset, `optimize`
//! reuses every buffer. A counting global allocator tallies allocation calls
//! on this thread (other test threads are not counted).
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use eidos_calibration::{
    RobustLoss, Sim3Transform, sim3_compose, sim3_exp, sim3_inverse, sim3_retract,
};
use eidos_estimation::{Sim3Config, Sim3Constraint, Sim3NodeId, Sim3PoseGraph};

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
fn warm_similarity_solves_do_not_allocate() {
    let n = 200;
    let truth: Vec<Sim3Transform> = (0..n)
        .map(|k| {
            let a = k as f64 * 0.05;
            sim3_exp([a.cos(), a.sin(), 0.1 * a, 0.0, 0.0, 0.02 * a, 0.001 * a])
        })
        .collect();
    let mut graph = Sim3PoseGraph::new();
    let mut starts = Vec::new();
    for (k, t) in truth.iter().enumerate() {
        let start = if k == 0 {
            *t
        } else {
            sim3_retract(*t, [0.02, -0.01, 0.01, 0.005, 0.0, -0.005, 0.01])
        };
        starts.push(start);
        graph.add_node(start);
    }
    graph.set_fixed(Sim3NodeId(0), true).unwrap();
    let mut pairs: Vec<(usize, usize)> = (0..n - 1).map(|k| (k, k + 1)).collect();
    pairs.extend([(n - 1, 0), (n / 2, 0)]);
    for (i, j) in pairs {
        let z = sim3_compose(sim3_inverse(truth[i]), truth[j]);
        graph
            .add_constraint(
                Sim3NodeId(i),
                Sim3NodeId(j),
                Sim3Constraint::isotropic(z, 0.01, 0.01, 0.01),
                RobustLoss::Cauchy { c: 2.0 },
            )
            .unwrap();
    }
    let config = Sim3Config::default();
    // The first solve builds the analysis (and may allocate).
    let first = graph.optimize(&config);
    assert!(first.converged(), "{first:?}");
    let reset = |graph: &mut Sim3PoseGraph| {
        for (k, start) in starts.iter().enumerate() {
            graph.set_node(Sim3NodeId(k), *start).unwrap();
        }
    };
    let mut reused = false;
    let allocations = allocations_during(|| {
        reset(&mut graph);
        let report = graph.optimize(&config);
        reused = report.reused_analysis;
        assert!(report.converged(), "{report:?}");
    });
    assert!(reused, "the second solve should reuse the analysis");
    assert_eq!(allocations, 0, "a warm solve allocated {allocations} times");
}
