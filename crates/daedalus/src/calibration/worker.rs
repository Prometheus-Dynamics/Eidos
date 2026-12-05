//! The solve of `calibration.camera`, off the frame path.
//!
//! A solve fits every kept view (and, with the lens on `auto`, fits twice to
//! choose it), which takes far longer than a frame. Run in the tick, it held
//! the graph and the stream fell behind. Here a solve runs on a thread of its
//! own, on a snapshot of the session: the node keeps detecting frames, says
//! it is `solving`, and gives the result on the first tick after the thread
//! ends. A solve asked for while one runs starts when it ends, on the views
//! kept by then.

use std::thread::JoinHandle;

use eidos_calibration::{Solution, TargetSession};

/// What a finished solve gave, with the frame size and session generation it
/// was started on.
pub(crate) struct Finished {
    pub result: Result<Solution, String>,
    pub size: (u32, u32),
    pub generation: u64,
}

struct Running {
    handle: JoinHandle<Result<Solution, String>>,
    size: (u32, u32),
    generation: u64,
}

/// One solve at a time, and at most one more asked for while it runs.
#[derive(Default)]
pub(crate) struct SolveWorker {
    running: Option<Running>,
    pending: bool,
}

impl SolveWorker {
    /// Whether a solve is running or waiting to start.
    pub(crate) fn busy(&self) -> bool {
        self.running.is_some() || self.pending
    }

    /// Asks for a solve: it starts at the next [`Self::start_pending`].
    pub(crate) fn request(&mut self) {
        self.pending = true;
    }

    /// The running solve's result when its thread has ended, else `None`.
    /// Never waits for a thread that is still running.
    pub(crate) fn poll(&mut self) -> Option<Finished> {
        if !self.running.as_ref()?.handle.is_finished() {
            return None;
        }
        let running = self.running.take()?;
        let result = running
            .handle
            .join()
            .unwrap_or_else(|_| Err("the solve stopped with a panic".to_owned()));
        Some(Finished {
            result,
            size: running.size,
            generation: running.generation,
        })
    }

    /// Starts the solve asked for, on a snapshot of `session`, when none is
    /// running. A thread that cannot be started is a finished solve with its
    /// error, returned at once.
    pub(crate) fn start_pending(
        &mut self,
        session: &TargetSession,
        size: (u32, u32),
        generation: u64,
    ) -> Option<Finished> {
        if !self.pending || self.running.is_some() {
            return None;
        }
        self.pending = false;
        let snapshot = session.clone();
        match std::thread::Builder::new()
            .name("eidos-calibration-solve".to_owned())
            .spawn(move || snapshot.solve())
        {
            Ok(handle) => {
                self.running = Some(Running {
                    handle,
                    size,
                    generation,
                });
                None
            }
            Err(error) => Some(Finished {
                result: Err(format!("the solve could not start: {error}")),
                size,
                generation,
            }),
        }
    }
}
