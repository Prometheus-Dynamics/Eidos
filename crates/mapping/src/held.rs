//! Frames the mapper holds past a tick: [`MapFrame`].
//!
//! The mapper keeps two kinds of frame after the tick that gave them: the
//! frame the tracker reads as the previous one on the next tick, and the
//! frame a map-work commit reads when the map budget left it queued. A
//! [`MapFrame`] owns one such frame, whoever made it, and opens it in place
//! for each tick ([`MapFrame::read`]): nothing is copied, and holding or
//! sharing one costs an atomic increment.

use std::sync::Arc;

use eidos_core::{EidosError, FrameLease, FrameRef};
use styx_frame::{CpuRead, ErasedLease};

/// A frame the caller hands the mapper to hold ([`crate::FrameInput::held`]).
///
/// - [`MapFrame::Lease`]: an Eidos lease (`FrameLease<()>`), read as every
///   Eidos lease is.
/// - [`MapFrame::Erased`]: a share of a lease of any metadata type
///   ([`styx_frame::FrameLease::erase`]), read through its entry and a CPU
///   read window opened for the tick. One build only, as an `ErasedLease` is.
/// - [`MapFrame::Holder`]: a frame the caller keeps in a form this crate does
///   not know (a frame of another build, a graph's frame handle), read
///   through [`FrameHolder`].
pub enum MapFrame {
    Lease(FrameLease),
    Erased(ErasedLease),
    Holder(Arc<dyn FrameHolder>),
}

/// A caller's frame the mapper may hold across ticks ([`MapFrame::Holder`]).
/// The frame must stay unchanged while the holder lives: the mapper reads it
/// again on later ticks (as the tracker's previous frame, or for a deferred
/// commit), expecting the same pixels.
pub trait FrameHolder: Send + Sync {
    /// The frame as a borrowed view, read in place. Its bytes must remain
    /// readable for as long as the view is borrowed (a holder whose memory
    /// needs a CPU window opened keeps it open while it lives).
    fn frame_ref(&self) -> Result<FrameRef<'_>, EidosError>;
}

impl MapFrame {
    /// Another holder of the same frame: one atomic increment, no copy.
    pub fn share(&self) -> Self {
        match self {
            Self::Lease(lease) => Self::Lease(lease.share()),
            Self::Erased(lease) => Self::Erased(lease.share()),
            Self::Holder(holder) => Self::Holder(Arc::clone(holder)),
        }
    }

    /// The frame opened for reading in place (see [`MapFrameRead`]). Fails
    /// with [`EidosError::FrameNotReadable`] when its memory is not mapped
    /// for the CPU here, or with the holder's own error.
    pub fn read(&self) -> Result<MapFrameRead<'_>, EidosError> {
        Ok(MapFrameRead {
            inner: match self {
                Self::Lease(lease) => Read::Lease(lease),
                Self::Erased(lease) => {
                    let read = lease.read().ok_or(EidosError::FrameNotReadable {
                        residency: lease.memory_kind(),
                    })?;
                    Read::Erased { lease, read }
                }
                Self::Holder(holder) => Read::Frame(holder.frame_ref()?),
            },
        })
    }
}

impl From<FrameLease> for MapFrame {
    fn from(lease: FrameLease) -> Self {
        Self::Lease(lease)
    }
}

impl From<ErasedLease> for MapFrame {
    fn from(lease: ErasedLease) -> Self {
        Self::Erased(lease)
    }
}

impl From<Arc<dyn FrameHolder>> for MapFrame {
    fn from(holder: Arc<dyn FrameHolder>) -> Self {
        Self::Holder(holder)
    }
}

impl std::fmt::Debug for MapFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Lease(lease) => f.debug_tuple("Lease").field(&lease.entry()).finish(),
            Self::Erased(lease) => f.debug_tuple("Erased").field(lease).finish(),
            Self::Holder(_) => f.write_str("Holder(..)"),
        }
    }
}

/// A [`MapFrame`] opened for one tick ([`MapFrame::read`]): holding it keeps
/// the frame's CPU read window open.
pub struct MapFrameRead<'a> {
    inner: Read<'a>,
}

enum Read<'a> {
    Lease(&'a FrameLease),
    Erased {
        lease: &'a ErasedLease,
        read: CpuRead<'a>,
    },
    Frame(FrameRef<'a>),
}

impl MapFrameRead<'_> {
    /// The frame as a borrowed view.
    pub fn frame_ref(&self) -> FrameRef<'_> {
        match &self.inner {
            Read::Lease(lease) => FrameRef::from(*lease),
            Read::Erased { lease, read } => {
                FrameRef::new(lease.entry(), read.bytes(), lease.memory_kind())
            }
            Read::Frame(frame) => *frame,
        }
    }
}
