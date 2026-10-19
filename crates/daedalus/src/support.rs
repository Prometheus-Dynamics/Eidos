//! Node state helpers: reused outputs, cached stages, error mapping.

use std::sync::Arc;
use std::time::Duration;

use daedalus::runtime::NodeError;
use eidos_core::{EidosError, FrameLease};
use styx_core::buffer::ProgressWait;

/// How long a node waits for a frame still being written to complete, or
/// for its next rows.
pub(crate) const FRAME_WAIT: Duration = Duration::from_millis(500);

/// Waits for `frame` to be complete when it was handed out while its rows
/// were still being written (a sliced frame, [`FrameLease::progress`]);
/// returns at once for any other frame. Every node reading a frame's pixels
/// calls it first, so no node reads rows that are not final; only
/// `detectors.tracked_detect` starts on a sliced frame's first rows. A frame
/// that fails, or does not complete within [`FRAME_WAIT`], is a dropped
/// input ([`frame_failed`], [`frame_stalled`]).
pub(crate) fn wait_complete(frame: &FrameLease) -> Result<(), NodeError> {
    let Some(progress) = frame.progress() else {
        return Ok(());
    };
    match progress.wait_complete(FRAME_WAIT) {
        ProgressWait::Complete => Ok(()),
        ProgressWait::Failed => Err(frame_failed()),
        ProgressWait::Rows(_) | ProgressWait::TimedOut => Err(frame_stalled()),
    }
}

/// A sliced frame that will not complete: a dropped input, so the tick
/// goes on without this frame's outputs and the host counts it
/// (`ExecutionTelemetry::recovery().dropped_inputs`) rather than failing.
pub(crate) fn frame_failed() -> NodeError {
    NodeError::InputDropped("frame failed while its rows were being written".into())
}

/// A sliced frame whose rows stopped arriving: dropped like a failed one,
/// with its own message so a stall is told apart from a camera failure.
pub(crate) fn frame_stalled() -> NodeError {
    NodeError::InputDropped(format!(
        "frame stalled: no rows for {} ms",
        FRAME_WAIT.as_millis()
    ))
}

/// Most outputs a node keeps for reuse; more in flight than this and the
/// oldest is replaced instead of kept.
const MAX_POOLED_OUTPUTS: usize = 4;

/// Output values a node hands to the graph as `Arc`s and reuses across
/// frames.
///
/// A payload keeps its `Arc` until every consumer drops it. When the next
/// frame comes, an `Arc` no payload holds any more is written in place, so
/// a steady stream allocates nothing; a new value is built only while every
/// pooled one is still in flight.
pub(crate) struct OutputPool<T> {
    slots: Vec<Arc<T>>,
    next_replace: usize,
}

impl<T> Default for OutputPool<T> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            next_replace: 0,
        }
    }
}

impl<T> OutputPool<T> {
    /// Fills a free output with `fill` and returns it to share. `make`
    /// builds a new one when none is free.
    pub(crate) fn fill<E>(
        &mut self,
        make: impl FnOnce() -> Result<T, E>,
        fill: impl FnOnce(&mut T) -> Result<(), E>,
    ) -> Result<Arc<T>, E> {
        let index = match self
            .slots
            .iter_mut()
            .position(|slot| Arc::get_mut(slot).is_some())
        {
            Some(index) => index,
            None if self.slots.len() < MAX_POOLED_OUTPUTS => {
                self.slots.push(Arc::new(make()?));
                self.slots.len() - 1
            }
            None => {
                let index = self.next_replace % MAX_POOLED_OUTPUTS;
                self.next_replace = self.next_replace.wrapping_add(1);
                self.slots[index] = Arc::new(make()?);
                index
            }
        };
        let slot = &mut self.slots[index];
        if let Some(value) = Arc::get_mut(slot) {
            fill(value)?;
        }
        Ok(Arc::clone(slot))
    }
}

/// A stage object built from a node's config, rebuilt only when the config
/// changes.
pub(crate) struct CachedStage<C, S> {
    built: Option<(C, S)>,
}

impl<C, S> Default for CachedStage<C, S> {
    fn default() -> Self {
        Self { built: None }
    }
}

impl<C: Copy + PartialEq, S> CachedStage<C, S> {
    pub(crate) fn get(&mut self, config: C, build: impl FnOnce(&C) -> S) -> &mut S {
        let built = match self.built.take() {
            Some((built_for, stage)) if built_for == config => (built_for, stage),
            _ => (config, build(&config)),
        };
        &mut self.built.insert(built).1
    }
}

/// An Eidos error as a node error.
pub(crate) fn node_error(error: EidosError) -> NodeError {
    NodeError::Handler(error.to_string())
}

/// Visible size of `frame` in pixels.
pub(crate) fn frame_size(frame: &FrameLease) -> (u32, u32) {
    let resolution = frame.meta().format.resolution;
    (resolution.width.get(), resolution.height.get())
}
