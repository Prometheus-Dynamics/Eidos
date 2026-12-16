//! One function per measured case body.
//!
//! Every bench and `op_metrics` loop runs inside [`counted`]. It is generic
//! over the closure, so each call site gets its own non-inlined instance, and
//! that instance inlines the loop together with the op it calls. Fat LTO
//! therefore can't fold the loop into a larger dispatcher (such as
//! `run_support_row`) where unrelated rows would change its register
//! allocation and block layout. The instruction count of one iteration then
//! depends on the case and the op only (docs/op-metrics.md#case-isolation).

/// Runs `body` behind its own `#[inline(never)]` boundary.
#[inline(never)]
pub(crate) fn counted<R>(body: impl FnOnce() -> R) -> R {
    body()
}
