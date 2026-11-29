//! Frames on node ports: Styx `styx:frame` values ([`StyxFrame`]).
//!
//! A frame port carries a [`StyxFrame`], a counted foreign handle to a Styx
//! frame's buffer (key [`FRAME_KEY`]). Making one from a lease ([`styx_frame`])
//! copies nothing and, in steady state, allocates nothing; feeding a graph
//! hands over a count (`Host::feed_foreign(port, frame.handle())`).
//!
//! A node linked into the program reads the frame in place through its lease
//! ([`StyxFrame::lease`]): [`lease_of`] takes one more share of it as the
//! Eidos [`FrameLease`] (one atomic increment, no allocation, no copy). A
//! plugin built apart gets no lease and refuses the frame by name (reading
//! it through the frame's entry and bytes is a separate item).

use eidos_core::{EidosError, FrameLease};
use styx_frame::FrameLease as StyxLease;

pub use styx_daedalus::{FRAME_KEY, StyxFrame};

/// The reason a frame without a lease in this build is refused: a frame
/// made by another build (a plugin's host), whose planes this build cannot
/// read in place.
pub const FRAME_NOT_IN_THIS_BUILD: &str = "frame was made by another build: no lease to read";

/// The reason a frame whose metadata is not `()` is refused.
pub const FRAME_METADATA_NOT_UNIT: &str =
    "frame metadata is not () (Eidos nodes read FrameLease<()>)";

/// `lease` as a `styx:frame` value: one share of its buffer, its pool's
/// buffer size as the import length. Nothing is copied. `None` when the
/// buffer size overflows.
pub fn styx_frame<M: Send + Sync + 'static>(lease: StyxLease<M>) -> Option<StyxFrame> {
    let size = lease.pool().buffer_size();
    StyxFrame::from_lease(lease, size)
}

/// Another share of `frame`'s lease, as the Eidos [`FrameLease`]: one atomic
/// increment, no allocation, no copy. Refused, by name, for a frame made by
/// another build and for one whose metadata is not `()`.
pub fn lease_of(frame: &StyxFrame) -> Result<FrameLease, EidosError> {
    let lease = frame.lease().ok_or(EidosError::InvalidFrameDescriptor {
        reason: FRAME_NOT_IN_THIS_BUILD,
    })?;
    lease
        .share()
        .downcast::<()>()
        .map_err(|_| EidosError::InvalidFrameDescriptor {
            reason: FRAME_METADATA_NOT_UNIT,
        })
}

/// The identity of one frame in this build: its pool, the buffer in that
/// pool and the buffer's generation. Two leases of one frame give equal
/// identities; a buffer refilled with another frame (a new acquire or a
/// renew) gives a new generation, so the id, the timestamp and the buffer's
/// address may all repeat without two frames meeting.
pub(crate) struct FrameIdentity {
    /// Holds the pool's allocation (not a buffer: every buffer goes back to
    /// the pool as usual), so a later pool cannot take its address and be
    /// taken for it.
    pool: styx_frame::FramePool<()>,
    buffer: usize,
    generation: u64,
}

impl FrameIdentity {
    pub(crate) fn of(frame: &FrameLease) -> Self {
        Self {
            pool: frame.pool(),
            buffer: frame.buffer_index(),
            generation: frame.generation(),
        }
    }

    /// Whether `frame` is a later frame of the buffer this identity names:
    /// the buffer was refilled since, so the named frame is gone.
    pub(crate) fn is_older_frame_of(&self, frame: &FrameLease) -> bool {
        frame.buffer_index() == self.buffer
            && frame.generation() != self.generation
            && frame.is_of(&self.pool)
    }

    /// Whether `frame` is the frame this identity names.
    pub(crate) fn is(&self, frame: &FrameLease) -> bool {
        frame.buffer_index() == self.buffer
            && frame.generation() == self.generation
            && frame.is_of(&self.pool)
    }
}

/// `frame`'s size in pixels, through the frame interface (any build).
pub fn styx_frame_size(frame: &StyxFrame) -> (u32, u32) {
    let entry = frame.entry();
    (entry.width, entry.height)
}
