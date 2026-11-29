//! Node state helpers: reused outputs, cached stages, error mapping.

use std::sync::Arc;

use daedalus_cpu_author::{Ctx, Fault};
use eidos_core::{EidosError, FrameLease, FrameRef, MediaFormat};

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

impl<C, S> CachedStage<C, S> {
    /// The stage object last built, if any.
    pub(crate) fn peek(&self) -> Option<&S> {
        self.built.as_ref().map(|(_, stage)| stage)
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

/// A fault with dynamic detail written to `ctx`.
#[allow(dead_code)]
pub(crate) fn detail_fault(ctx: &Ctx, reason: &'static str, detail: &str) -> Fault {
    ctx.detail(detail);
    Fault { code: 1, reason }
}

/// An Eidos error as a node fault: its variant's stable code and reason
/// ([`crate::faults::fault_of`]).
pub(crate) fn node_error(error: EidosError) -> Fault {
    crate::faults::fault_of(&error)
}

/// A frame whose visible size [`frame_size`] reads: an Eidos lease or a
/// borrowed [`FrameRef`].
pub(crate) trait FrameFormat {
    fn media_format(&self) -> &MediaFormat;
}

impl FrameFormat for FrameLease {
    fn media_format(&self) -> &MediaFormat {
        self.format()
    }
}

impl FrameFormat for FrameRef<'_> {
    fn media_format(&self) -> &MediaFormat {
        self.format()
    }
}

impl<T: FrameFormat + ?Sized> FrameFormat for &T {
    fn media_format(&self) -> &MediaFormat {
        (**self).media_format()
    }
}

impl<T: FrameFormat + ?Sized> FrameFormat for Arc<T> {
    fn media_format(&self) -> &MediaFormat {
        (**self).media_format()
    }
}

/// Visible size of `frame` in pixels.
pub(crate) fn frame_size(frame: &impl FrameFormat) -> (u32, u32) {
    let resolution = frame.media_format().resolution;
    (resolution.width.get(), resolution.height.get())
}
