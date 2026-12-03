//! Frames on node ports: Styx `styx:frame` values ([`StyxFrame`]).
//!
//! A frame port carries a [`StyxFrame`], a counted foreign handle to a Styx
//! frame's buffer (key [`FRAME_KEY`]). Making one from a lease ([`styx_frame`])
//! copies nothing and, in steady state, allocates nothing; feeding a graph
//! hands over a count (`Host::feed_foreign(port, frame.handle())`).
//!
//! A frame-reading node reads the frame in place through [`read_frame`], as a
//! borrowed [`FrameRef`] ([`FrameRead::frame_ref`]), whoever made it:
//! - a frame of this build whose metadata is `()`: one more share of its
//!   lease as the Eidos [`FrameLease`] (one atomic increment), read as before;
//! - a frame of this build with other metadata: its lease's entry, read
//!   through an open CPU read window ([`ErasedLease::read`]), whatever `M` is;
//! - a frame of another build (a plugin's host), which has no lease here: its
//!   entry and bytes through the `styx:frame` interface ([`StyxFrame::entry`],
//!   [`StyxFrame::bytes`]).
//!
//! None of them copies a pixel or allocates. [`lease_of`] is the `FrameLease`
//! for a reader that needs one, and refuses the other frames by name.

use std::sync::Arc;

use eidos_core::{
    CpuRead, EidosError, FourCc, FrameEntry, FrameLease, FrameRef, Layouts, MAX_PLANES,
    MediaFormat, MemoryKind, PlaneLayout, ProgressWait, Resolution,
};
use styx_daedalus::{MEMORY_DMABUF, MEMORY_GPU, MEMORY_MEMFD};
use styx_frame::{ErasedLease, FrameLease as StyxLease};

pub use styx_daedalus::{FRAME_KEY, StyxFrame};

/// The reason a frame without a lease in this build is refused: a frame
/// made by another build (a plugin's host), whose planes this build cannot
/// read in place.
pub const FRAME_NOT_IN_THIS_BUILD: &str = "frame was made by another build: no lease to read";

/// The reason a frame whose metadata is not `()` is refused.
pub const FRAME_METADATA_NOT_UNIT: &str =
    "frame metadata is not () (Eidos nodes read FrameLease<()>)";

/// The reason a frame of another build whose entry has a zero width or height
/// is refused.
pub const FOREIGN_FRAME_EMPTY: &str = "frame of another build has a zero width or height";

/// The reason a frame of another build whose entry names more planes than a
/// frame carries is refused.
pub const FOREIGN_FRAME_PLANES: &str = "frame of another build names more planes than a frame has";

/// The reason a frame of another build whose plane layout does not fit this
/// process's address space is refused.
pub const FOREIGN_FRAME_LAYOUT: &str = "frame of another build has a plane layout out of range";

/// Why the pyramid levels of a frame of this build whose metadata is not `()`
/// are not shared between stages: its pool cannot be held to name the frame
/// (`styx_frame::ErasedLease` gives no pool), and a buffer index with a
/// generation alone names the frame of a later pool at the same index too.
/// Each stage builds its own level instead.
pub const LEVELS_NOT_SHARED_METADATA: &str =
    "levels not shared: the frame's metadata is not (), so its pool cannot be held to name it";

/// Why the pyramid levels of a frame of another build in a descriptor (a
/// dma-buf or memfd) are not shared between stages: the descriptor and offset
/// with the generation name the frame only while the descriptor stays open,
/// and a closed descriptor's number is given to the next one, whose buffers
/// count their generations from 1 again.
pub const LEVELS_NOT_SHARED_FOREIGN_FD: &str = "levels not shared: a frame of another build is named by a descriptor number that is reused once closed";

/// Why the pyramid levels of a frame of another build in host memory are not
/// shared between stages: it has no descriptor, and its address with the
/// generation names a later buffer at the same address too.
pub const LEVELS_NOT_SHARED_FOREIGN_HOST: &str =
    "levels not shared: a frame of another build in host memory has no stable buffer identity";

/// One frame, read in place for a node's call ([`read_frame`]): its entry and
/// bytes as a borrowed [`FrameRef`], whatever build made it and whatever
/// metadata its pool carries. Holding it keeps the frame's CPU read window
/// open; nothing is copied or allocated.
pub struct FrameRead<'a> {
    inner: Read<'a>,
}

enum Read<'a> {
    /// A frame of this build with `()` metadata: a share of its lease, read
    /// lazily as every Eidos lease is.
    Lease(FrameLease),
    /// The same, borrowing a share the caller holds.
    Borrowed(&'a FrameLease),
    /// A frame of this build with other metadata: its lease's entry, and a
    /// read window held open for the call.
    Erased {
        lease: &'a ErasedLease,
        read: CpuRead<'a>,
    },
    /// A frame of another build: its entry rebuilt from the interface record
    /// and its bytes in this process's mapping.
    Foreign {
        entry: FrameEntry,
        bytes: &'a [u8],
        kind: MemoryKind,
        fd: i32,
    },
}

impl<'a> FrameRead<'a> {
    /// The frame as a borrowed view, for the stages and detectors.
    pub fn frame_ref(&self) -> FrameRef<'_> {
        match &self.inner {
            Read::Lease(lease) => FrameRef::from(lease),
            Read::Borrowed(lease) => FrameRef::from(*lease),
            Read::Erased { lease, read } => {
                FrameRef::new(lease.entry(), read.bytes(), lease.memory_kind())
            }
            Read::Foreign {
                entry, bytes, kind, ..
            } => FrameRef::new(entry, bytes, *kind),
        }
    }

    /// The frame's lease, for a frame of this build with `()` metadata.
    pub fn lease(&self) -> Option<&FrameLease> {
        match &self.inner {
            Read::Lease(lease) => Some(lease),
            Read::Borrowed(lease) => Some(lease),
            Read::Erased { .. } | Read::Foreign { .. } => None,
        }
    }

    /// Whether CPU reads of this frame's mapping are uncached or
    /// write-combined (Styx B3 hint).
    pub fn is_cpu_uncached(&self) -> bool {
        match &self.inner {
            Read::Lease(lease) => lease.is_cpu_uncached(),
            Read::Borrowed(lease) => lease.is_cpu_uncached(),
            Read::Erased { lease, .. } => lease.is_cpu_uncached(),
            Read::Foreign { kind, .. } => *kind == MemoryKind::Dmabuf,
        }
    }

    /// Rows ready to read from the top of the frame (Styx B2 row progress).
    /// Returns the full height for complete frames and cross-build foreign frames.
    pub fn rows_ready(&self) -> u32 {
        match &self.inner {
            Read::Lease(lease) => lease.rows_ready(),
            Read::Borrowed(lease) => lease.rows_ready(),
            Read::Erased { lease, .. } => lease.rows_ready(),
            Read::Foreign { entry, .. } => entry.format.resolution.height.get(),
        }
    }

    /// Waits up to `timeout` until at least `at_least` rows are ready (Styx B2).
    /// Returns [`ProgressWait::Complete`] immediately for complete frames.
    pub fn wait_rows(&self, at_least: u32, timeout: std::time::Duration) -> ProgressWait {
        match &self.inner {
            Read::Lease(lease) => lease.wait_rows(at_least, timeout),
            Read::Borrowed(lease) => lease.wait_rows(at_least, timeout),
            Read::Erased { lease, .. } => lease.wait_rows(at_least, timeout),
            Read::Foreign { .. } => ProgressWait::Complete,
        }
    }

    /// Why the stages of a graph do not share this frame's pyramid levels
    /// ([`LEVELS_NOT_SHARED_METADATA`], [`LEVELS_NOT_SHARED_FOREIGN_FD`],
    /// [`LEVELS_NOT_SHARED_FOREIGN_HOST`]): each stage that needs a level
    /// builds its own, and none is ever taken from another frame. `None` for a
    /// frame of this build with `()` metadata, whose levels are shared.
    pub fn levels_not_shared(&self) -> Option<&'static str> {
        self.level_key().err()
    }

    /// The lease the shared pyramid levels name this frame by (its pool held,
    /// its buffer and generation: see `aruco::mask`), or why its levels are
    /// not shared ([`LEVELS_NOT_SHARED_METADATA`],
    /// [`LEVELS_NOT_SHARED_FOREIGN_FD`], [`LEVELS_NOT_SHARED_FOREIGN_HOST`]).
    pub(crate) fn level_key(&self) -> Result<&FrameLease, &'static str> {
        match &self.inner {
            Read::Lease(lease) => Ok(lease),
            Read::Borrowed(lease) => Ok(lease),
            Read::Erased { .. } => Err(LEVELS_NOT_SHARED_METADATA),
            Read::Foreign { fd, .. } if *fd >= 0 => Err(LEVELS_NOT_SHARED_FOREIGN_FD),
            Read::Foreign { .. } => Err(LEVELS_NOT_SHARED_FOREIGN_HOST),
        }
    }
}

impl<'a> FrameRead<'a> {
    /// `lease`, a share the caller holds for the call, as a frame read
    /// (no further share is taken).
    pub(crate) fn of_lease(lease: &'a FrameLease) -> Self {
        Self {
            inner: Read::Borrowed(lease),
        }
    }
}

impl<'a> From<FrameLease> for FrameRead<'a> {
    /// An Eidos lease as a frame read (a host or a test holding one).
    fn from(lease: FrameLease) -> Self {
        Self {
            inner: Read::Lease(lease),
        }
    }
}

/// A frame a node's handler, called without a graph, reads as a borrowed
/// [`FrameRef`]: an Eidos lease (also behind an `Arc`), or a view.
pub trait IntoFrameRef<'a> {
    fn into_frame_ref(self) -> FrameRef<'a>;
}

impl<'a> IntoFrameRef<'a> for FrameRef<'a> {
    fn into_frame_ref(self) -> FrameRef<'a> {
        self
    }
}

impl<'a> IntoFrameRef<'a> for &'a FrameLease {
    fn into_frame_ref(self) -> FrameRef<'a> {
        self.into()
    }
}

impl<'a> IntoFrameRef<'a> for &'a Arc<FrameLease> {
    fn into_frame_ref(self) -> FrameRef<'a> {
        (&**self).into()
    }
}

/// `frame` read in place for one call: see [`FrameRead`]. Refused, by name, for
/// a frame this process cannot read (not mapped for the CPU:
/// `EidosError::FrameNotReadable`) and for a frame of another build whose
/// entry is not a frame's ([`FOREIGN_FRAME_EMPTY`], [`FOREIGN_FRAME_PLANES`],
/// [`FOREIGN_FRAME_LAYOUT`]). The format of a frame of another build is its
/// FourCC's default colour space and range ([`MediaFormat::with_defaults`]):
/// the interface carries no colour, and no Eidos stage reads it.
pub fn read_frame(frame: &StyxFrame) -> Result<FrameRead<'_>, EidosError> {
    let inner = match frame.lease() {
        Some(lease) if lease.is::<()>() => match lease.share().downcast::<()>() {
            Ok(lease) => Read::Lease(lease),
            Err(_) => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: FRAME_METADATA_NOT_UNIT,
                });
            }
        },
        Some(lease) => {
            let read = lease.read().ok_or(EidosError::FrameNotReadable {
                residency: lease.memory_kind(),
            })?;
            Read::Erased { lease, read }
        }
        None => foreign(frame)?,
    };
    Ok(FrameRead { inner })
}

/// A frame of another build, through the `styx:frame` interface.
fn foreign(frame: &StyxFrame) -> Result<Read<'_>, EidosError> {
    let (entry, kind) = foreign_entry(frame)?;
    let bytes = frame
        .bytes()
        .ok_or(EidosError::FrameNotReadable { residency: kind })?;
    Ok(Read::Foreign {
        entry,
        bytes,
        kind,
        fd: frame.buffer().fd,
    })
}

/// The entry and memory kind of a frame of another build, rebuilt from its
/// `styx:frame` interface record (see [`read_frame`] for the refusals).
pub(crate) fn foreign_entry(frame: &StyxFrame) -> Result<(FrameEntry, MemoryKind), EidosError> {
    let record = frame.entry();
    let buffer = frame.buffer();
    let kind = match buffer.kind {
        MEMORY_MEMFD => MemoryKind::Memfd,
        MEMORY_DMABUF => MemoryKind::Dmabuf,
        MEMORY_GPU => MemoryKind::Gpu,
        _ => MemoryKind::Host,
    };
    let planes = usize::try_from(record.planes)
        .ok()
        .filter(|&planes| planes <= MAX_PLANES)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: FOREIGN_FRAME_PLANES,
        })?;
    let mut layouts = [PlaneLayout::default(); MAX_PLANES];
    for (layout, plane) in layouts.iter_mut().zip(&record.plane[..planes]) {
        let field = |value: u64| {
            usize::try_from(value).map_err(|_| EidosError::InvalidFrameDescriptor {
                reason: FOREIGN_FRAME_LAYOUT,
            })
        };
        *layout = PlaneLayout::new(
            field(plane.offset)?,
            field(plane.stride)?,
            field(plane.len)?,
        );
    }
    let layouts = Layouts::new(&layouts[..planes]).ok_or(EidosError::InvalidFrameDescriptor {
        reason: FOREIGN_FRAME_PLANES,
    })?;
    let resolution =
        Resolution::new(record.width, record.height).ok_or(EidosError::InvalidFrameDescriptor {
            reason: FOREIGN_FRAME_EMPTY,
        })?;
    let format = MediaFormat::with_defaults(FourCc::new(record.fourcc.to_le_bytes()), resolution);
    Ok((
        FrameEntry::new(record.id, record.timestamp_ns, format, layouts),
        kind,
    ))
}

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
