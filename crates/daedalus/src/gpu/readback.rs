//! A readback that never blocks the tick, on Daedalus's `GpuStorage`
//! readback: `start_read` queues the copy of a node's storage buffer after
//! the work submitted before it, and one non-blocking poll per tick
//! (`try_read_into`) takes the bytes into a buffer kept across readbacks.

use std::sync::Arc;

use daedalus::gpu::{GpuReadback, GpuStorage, GpuTicket};

/// Where a readback is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadState {
    /// Nothing requested, or the bytes were taken.
    Idle,
    /// The GPU has not finished it.
    Pending,
    /// The bytes are in [`Readback::bytes`].
    Ready,
    /// The copy failed (a lost device).
    Failed,
}

/// One readback at a time, into a buffer reused across readbacks.
#[derive(Default)]
pub struct Readback {
    pending: Option<GpuReadback>,
    /// A read in place: the host-mapped buffer the GPU writes and the
    /// ticket of that work (see [`Readback::start_mapped`]).
    mapped: Option<(Arc<GpuStorage>, Arc<GpuTicket>)>,
    /// A read in place left in its buffer once it arrived, read a range at
    /// a time ([`Readback::start_mapped_in_place`], [`Readback::read_range`]).
    in_place: Option<Arc<GpuStorage>>,
    lazy: bool,
    len_in_place: usize,
    bytes: Vec<u8>,
    state: Option<ReadState>,
}

impl Readback {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts reading `len` bytes of `storage` from offset 0, after the work
    /// submitted so far. Nothing waits.
    pub fn start(&mut self, storage: &GpuStorage, len: usize) -> Result<(), String> {
        self.start_at(storage, 0, len)
    }

    /// As [`start`](Self::start), from byte `offset` (a multiple of 4).
    pub fn start_at(
        &mut self,
        storage: &GpuStorage,
        offset: u64,
        len: usize,
    ) -> Result<(), String> {
        let audit_t0 = std::time::Instant::now();
        let readback = storage
            .start_read(offset, len as u64)
            .map_err(|e| format!("GPU readback: {e}"))?;
        super::audit::copied(
            super::audit::CopyKind::Readback,
            concat!(file!(), ":", line!()),
            (len) as u64,
            Some(audit_t0),
        );
        self.bytes.resize(len, 0);
        self.pending = Some(readback);
        self.mapped = None;
        self.in_place = None;
        self.lazy = false;
        self.state = Some(ReadState::Pending);
        Ok(())
    }

    /// Reads `len` bytes of a host-mapped (host-cached) `storage` in place
    /// once the work of `ticket` (which writes it) is done: no staging copy
    /// and no map. Nothing waits.
    pub fn start_mapped(&mut self, storage: Arc<GpuStorage>, ticket: Arc<GpuTicket>, len: usize) {
        self.bytes.resize(len, 0);
        self.pending = None;
        self.in_place = None;
        self.lazy = false;
        self.mapped = Some((storage, ticket));
        self.state = Some(ReadState::Pending);
    }

    /// As [`start_mapped`](Self::start_mapped), but the bytes stay in
    /// `storage` once they arrive: [`read_range`](Self::read_range) copies a
    /// range out, so a large read costs the tick only what it takes (the
    /// buffer is not written again until [`take`](Self::take)).
    pub fn start_mapped_in_place(
        &mut self,
        storage: Arc<GpuStorage>,
        ticket: Arc<GpuTicket>,
        len: usize,
    ) {
        self.start_mapped(storage, ticket, 0);
        self.bytes.clear();
        self.lazy = true;
        self.len_in_place = len;
    }

    /// Copies `out.len()` bytes from `offset` of the arrived read into
    /// `out` (in place, or from [`bytes`](Self::bytes)).
    pub fn read_range(&self, offset: usize, out: &mut [u8]) -> Result<(), String> {
        if self.state() != ReadState::Ready {
            return Err("no readback ready".into());
        }
        match &self.in_place {
            Some(storage) => {
                if offset + out.len() > self.len_in_place {
                    return Err("read past the readback".into());
                }
                storage
                    .read_mapped(offset as u64, out)
                    .map_err(|e| e.to_string())
            }
            None => {
                let from = self
                    .bytes
                    .get(offset..offset + out.len())
                    .ok_or("read past the readback")?;
                out.copy_from_slice(from);
                Ok(())
            }
        }
    }

    /// The state after one non-blocking poll; once the copy has arrived its
    /// bytes are in [`bytes`](Self::bytes).
    pub fn poll(&mut self) -> ReadState {
        if self.lazy
            && let Some((_, ticket)) = self.mapped.as_ref()
            && ticket.try_complete().is_some()
        {
            let (storage, _) = self.mapped.take().expect("matched");
            self.in_place = Some(storage);
            self.state = Some(ReadState::Ready);
        }
        if let Some((storage, ticket)) = self.mapped.as_ref()
            && ticket.try_complete().is_some()
        {
            let tick = std::time::Instant::now();
            let result = storage.read_mapped(0, &mut self.bytes);
            super::audit::copied(
                super::audit::CopyKind::CpuScratch,
                "readback in place (host-cached)",
                self.bytes.len() as u64,
                Some(tick),
            );
            self.mapped = None;
            self.state = Some(if result.is_ok() {
                ReadState::Ready
            } else {
                ReadState::Failed
            });
        }
        if let Some(readback) = self.pending.as_mut()
            && let Some(result) = readback.try_read_into(&mut self.bytes)
        {
            super::audit::copied(
                super::audit::CopyKind::CpuScratch,
                "readback copy out of the mapping",
                self.bytes.len() as u64,
                None,
            );
            self.pending = None;
            self.state = Some(if result.is_ok() {
                ReadState::Ready
            } else {
                ReadState::Failed
            });
        }
        self.state()
    }

    /// The state, without polling.
    pub fn state(&self) -> ReadState {
        self.state.unwrap_or(ReadState::Idle)
    }

    /// Blocks until the readback has arrived (benches, tests and the
    /// whole-keyframe mode only).
    pub fn wait(&mut self) -> ReadState {
        if let Some(readback) = self.pending.as_ref() {
            readback.wait();
        }
        if let Some((_, ticket)) = self.mapped.as_ref() {
            ticket.wait();
        }
        self.poll()
    }

    /// The bytes of the last readback that arrived.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Marks the ready bytes taken; returns whether there were any.
    pub fn take(&mut self) -> bool {
        let ready = self.state() == ReadState::Ready;
        if ready {
            self.state = Some(ReadState::Idle);
        }
        self.in_place = None;
        ready
    }
}
