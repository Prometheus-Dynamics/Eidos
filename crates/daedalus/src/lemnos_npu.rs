//! Eidos ML on a Lemnos `npu/1` accelerator: the Coral USB Edge TPU through Lemnos's
//! `coral-edgetpu` driver, as an [`NpuDelegate`] for [`eidos_ml::TfliteInterpreter`].
//!
//! Only with the `lemnos-npu` feature. `eidos-ml` stays free of Lemnos: the delegate, the link
//! to `lemnosd` and the job stream live here.
//!
//! # How a model runs
//!
//! The model's `edgetpu-custom-op` options (the compiled DarwiNN package) are framed once as an
//! `LTPU` program by a [`Framer`]: its bytes, and each slot's size, the inputs first and then the
//! outputs. Over `npu/1`, with the device's job stream taken writable:
//!
//! 1. The program goes into one stream buffer and [`Npu::load`] copies it; that buffer is then
//!    free again and becomes the result buffer.
//! 2. Slot `k` is attached to stream buffer `k` ([`Npu::attach`]), once; they stay attached.
//! 3. Each run writes the inputs straight from the interpreter's tensors into their slot
//!    buffers, posts one `RunJob` naming the result buffer, waits for its completion frame, and
//!    reads the outputs straight into the interpreter's tensors: one copy each way.
//!
//! So a stream needs `slots + 1` buffers, each at least as large as the program and every slot.
//!
//! # Failures
//!
//! Nothing gives up. A link that can't be made, or breaks, is dropped and made again on a later
//! run, no sooner than a backoff that doubles from [`RETRY_FIRST`] to [`RETRY_CAP`]; until then a
//! run fails at once, costing the frame nothing. A program is the caller's and goes when its
//! connection does, so a run the device refuses (an unknown program, after `lemnosd` restarted)
//! loads it again on the next run. A run the chip fails is reported; the driver has reset the
//! chip and the program stays loaded. A run that hasn't completed by [`RUN_TIMEOUT`] is
//! reported, and the next run first waits for that completion: the device owns the buffers
//! until it arrives. A run still not complete after that second wait drops the link.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eidos_ml::backend::{EdgeTpuDelegatePayload, MlError, NpuDelegate, NpuInvokeTiming};
use lemnos_client::{Client, Error as ClientError, FrameStream};
use lemnos_contract_npu::{JOB_BYTES, MAX_STREAM_NAME, Npu, NpuInfo, RunJob, RunResult, RunStatus};
use lemnos_core::{Contract, Decode, Encode, Reader, Writer};
use lemnos_linux_stream::LinuxStreams;

/// The socket `lemnosd` listens on unless its configuration says otherwise.
pub const DEFAULT_SOCKET: &str = "/run/lemnos/lemnosd.sock";

/// How long a run may take from post to completion before it is reported late.
pub const RUN_TIMEOUT: Duration = Duration::from_secs(2);

/// The first wait before making a broken link again.
pub const RETRY_FIRST: Duration = Duration::from_millis(250);

/// The longest wait before making a broken link again.
pub const RETRY_CAP: Duration = Duration::from_secs(5);

/// A model's accelerator op framed for `npu/1`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FramedProgram {
    /// What [`Npu::load`] takes.
    pub program: Vec<u8>,
    /// Each input slot's size in bytes, in slot order (slot `k` is input `k`).
    pub input_bytes: Vec<u32>,
    /// Each output slot's size in bytes, in slot order after the inputs.
    pub output_bytes: Vec<u32>,
}

/// Frames an `edgetpu-custom-op`'s raw `custom_options` as an `npu/1` program.
pub type Framer = fn(&[u8]) -> Result<FramedProgram, MlError>;

/// One completion read from the job stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completion {
    /// The job's identity.
    pub identity: u64,
    /// The run's outcome; `None` when the frame carried no readable record.
    pub status: Option<RunStatus>,
}

/// What the delegate needs of one `npu/1` device and its job stream. [`LemnosLink`] is the real
/// one, over `lemnosd`.
pub trait NpuLink: Send {
    fn info(&mut self) -> Result<NpuInfo, MlError>;
    /// Buffers on the job stream, numbered from 0.
    fn buffer_count(&self) -> u32;
    /// Bytes in each buffer.
    fn buffer_len(&self) -> usize;
    fn load(&mut self, buffer: u32, bytes: u32) -> Result<u32, MlError>;
    fn attach(&mut self, program: u32, slot: u16, buffer: u32, bytes: u32) -> Result<(), MlError>;
    fn unload(&mut self, program: u32) -> Result<(), MlError>;
    /// Copies `data` to the start of `buffer`.
    fn write(&mut self, buffer: u32, data: &[u8]) -> Result<(), MlError>;
    /// Copies the start of `buffer` into `out`.
    fn read(&mut self, buffer: u32, out: &mut [u8]) -> Result<(), MlError>;
    /// Posts a job; `false` when the job queue is full.
    fn post(&mut self, job: &RunJob) -> Result<bool, MlError>;
    /// The next completion, waiting up to `wait`; `None` if none came.
    fn completion(&mut self, wait: Duration) -> Result<Option<Completion>, MlError>;
}

/// A link that is made, or made again, when a run needs it.
pub type Connect<L> = Box<dyn FnMut() -> Result<L, MlError> + Send>;

#[derive(Debug)]
struct Loaded {
    key: (usize, usize),
    program: u32,
    /// The buffer the program was loaded from, then the result buffer.
    result: u32,
}

/// An [`NpuDelegate`] over an [`NpuLink`].
pub struct LemnosNpuDelegate<L: NpuLink> {
    connect: Connect<L>,
    framer: Framer,
    device: String,
    link: Option<L>,
    /// The last framed op, kept so a program is loaded again without framing it again.
    framed: Option<((usize, usize), FramedProgram)>,
    loaded: Option<Loaded>,
    /// A posted run whose completion hasn't been read: the device still owns the buffers.
    in_flight: Option<u64>,
    next_identity: u64,
    retry_at: Option<Instant>,
    retry_wait: Duration,
    run_timeout: Duration,
    last_timing: NpuInvokeTiming,
}

impl<L: NpuLink> LemnosNpuDelegate<L> {
    /// A delegate that makes its link with `connect` on its first run. `device` names it in
    /// [`NpuDelegate::device_path`].
    pub fn new(device: impl Into<String>, connect: Connect<L>, framer: Framer) -> Self {
        Self {
            connect,
            framer,
            device: device.into(),
            link: None,
            framed: None,
            loaded: None,
            in_flight: None,
            next_identity: 1,
            retry_at: None,
            retry_wait: RETRY_FIRST,
            run_timeout: RUN_TIMEOUT,
            last_timing: NpuInvokeTiming::default(),
        }
    }

    /// Sets how long a run may take before it is reported late.
    #[must_use]
    pub fn with_run_timeout(mut self, timeout: Duration) -> Self {
        self.run_timeout = timeout;
        self
    }

    /// The link, while it is up.
    pub fn link(&self) -> Option<&L> {
        self.link.as_ref()
    }

    /// The link, while it is up.
    pub fn link_mut(&mut self) -> Option<&mut L> {
        self.link.as_mut()
    }

    /// When the next attempt to make the link may be, while it is down.
    pub fn retry_at(&self) -> Option<Instant> {
        self.retry_at
    }

    /// Drops the link and waits before making it again.
    fn link_down(&mut self, now: Instant) {
        self.link = None;
        self.loaded = None;
        self.in_flight = None;
        self.retry_at = Some(now + self.retry_wait);
        self.retry_wait = (self.retry_wait * 2).min(RETRY_CAP);
    }

    fn ensure_link(&mut self) -> Result<(), MlError> {
        if self.link.is_some() {
            return Ok(());
        }
        let now = Instant::now();
        if self.retry_at.is_some_and(|at| now < at) {
            return Err(MlError::NpuUnavailable(
                "npu/1 link is down; waiting to retry",
            ));
        }
        match (self.connect)() {
            Ok(link) => {
                self.link = Some(link);
                self.retry_at = None;
                self.retry_wait = RETRY_FIRST;
                Ok(())
            }
            Err(e) => {
                // From the end of the attempt, however long it took.
                self.link_down(Instant::now());
                Err(e)
            }
        }
    }

    /// Frames, loads and attaches `payload`'s program, unless it is loaded already.
    fn ensure_loaded(
        &mut self,
        payload: &EdgeTpuDelegatePayload,
        inputs: &[&[u8]],
        outputs: &[&mut [u8]],
    ) -> Result<(), MlError> {
        let key = (payload.subgraph_index, payload.op_index);
        if self.loaded.as_ref().is_some_and(|l| l.key == key) {
            return Ok(());
        }
        if self.framed.as_ref().is_none_or(|(k, _)| *k != key) {
            self.framed = Some((key, (self.framer)(&payload.executable_bytes)?));
        }
        let Some((_, framed)) = self.framed.as_ref() else {
            return Err(MlError::NpuUnavailable("npu/1 program was not framed"));
        };
        if framed.input_bytes.len() != inputs.len() || framed.output_bytes.len() != outputs.len() {
            return Err(MlError::ShapeMismatch(
                "npu/1 program slots differ from the op's tensors",
            ));
        }
        let fits = |tensor: usize, slot: u32| tensor <= slot as usize;
        let tensors_fit = inputs
            .iter()
            .map(|t| t.len())
            .zip(&framed.input_bytes)
            .chain(outputs.iter().map(|t| t.len()).zip(&framed.output_bytes))
            .all(|(t, &s)| fits(t, s));
        if !tensors_fit {
            return Err(MlError::ShapeMismatch(
                "a tensor is larger than its npu/1 slot",
            ));
        }
        let slots = framed.input_bytes.len() + framed.output_bytes.len();
        let link = self
            .link
            .as_mut()
            .ok_or(MlError::NpuUnavailable("npu/1 link is down"))?;
        if let Some(old) = self.loaded.take() {
            // Best effort: a program left behind goes with the connection anyway.
            let _ = link.unload(old.program);
        }
        let info = link.info()?;
        if info.max_program_bytes > 0 && framed.program.len() > info.max_program_bytes as usize {
            return Err(MlError::NpuRefused(format!(
                "the edgetpu program is {} bytes, over npu/1's max_program_bytes {}",
                framed.program.len(),
                info.max_program_bytes
            )));
        }
        if info.max_attached > 0 && slots > usize::from(info.max_attached) {
            return Err(MlError::NpuRefused(format!(
                "the edgetpu op has {slots} tensors, over npu/1's max_attached {}",
                info.max_attached
            )));
        }
        let largest = framed
            .input_bytes
            .iter()
            .chain(&framed.output_bytes)
            .map(|&b| b as usize)
            .chain([framed.program.len(), lemnos_contract_npu::RESULT_BYTES])
            .max()
            .unwrap_or(0);
        if (link.buffer_count() as usize) < slots + 1 || link.buffer_len() < largest {
            return Err(MlError::NpuRefused(format!(
                "the npu/1 job stream has {} buffers of {} bytes; this model needs {} ({} tensor \
                 slots plus one), each at least {} bytes (program {} bytes, tensors {:?} in, \
                 {:?} out): raise the stream's buffer count or size",
                link.buffer_count(),
                link.buffer_len(),
                slots + 1,
                slots,
                largest,
                framed.program.len(),
                framed.input_bytes,
                framed.output_bytes
            )));
        }
        let result = slots as u32;
        let bytes = u32::try_from(framed.program.len())
            .map_err(|_| MlError::InvalidFormat("edgetpu program is over 4 GiB"))?;
        link.write(result, &framed.program)?;
        let program = link.load(result, bytes)?;
        for (slot, &bytes) in framed
            .input_bytes
            .iter()
            .chain(&framed.output_bytes)
            .enumerate()
        {
            let slot16 = u16::try_from(slot)
                .map_err(|_| MlError::InvalidFormat("edgetpu op slot past u16"))?;
            if let Err(e) = link.attach(program, slot16, slot as u32, bytes) {
                let _ = link.unload(program);
                return Err(e);
            }
        }
        // An input slot larger than its tensor is zeroed past the tensor once: each run writes
        // only the tensor's bytes.
        for (slot, (&bytes, tensor)) in framed.input_bytes.iter().zip(inputs).enumerate() {
            if bytes as usize > tensor.len() {
                let mut pad = vec![0u8; bytes as usize];
                pad[..tensor.len()].copy_from_slice(tensor);
                link.write(slot as u32, &pad)?;
            }
        }
        self.loaded = Some(Loaded {
            key,
            program,
            result,
        });
        Ok(())
    }

    /// Waits for the completion of run `identity`, passing over any older one.
    fn await_completion(&mut self, identity: u64) -> Result<Option<RunStatus>, MlError> {
        let deadline = Instant::now() + self.run_timeout;
        let link = self
            .link
            .as_mut()
            .ok_or(MlError::NpuUnavailable("npu/1 link is down"))?;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(MlError::NpuUnavailable(
                    "npu/1 run did not complete in time",
                ));
            }
            match link.completion(left)? {
                Some(c) if c.identity == identity => {
                    self.in_flight = None;
                    return Ok(c.status);
                }
                Some(_) => {}
                None => {
                    return Err(MlError::NpuUnavailable(
                        "npu/1 run did not complete in time",
                    ));
                }
            }
        }
    }

    fn run(
        &mut self,
        payload: &EdgeTpuDelegatePayload,
        inputs: &[&[u8]],
        outputs: &mut [&mut [u8]],
    ) -> Result<(), MlError> {
        self.ensure_link()?;
        if let Some(late) = self.in_flight {
            // The device owns the buffers until the late run completes. A run still not
            // complete after a second wait won't be: drop the link, and with it the program and
            // the stream, and make them again after the backoff.
            if let Err(e) = self.await_completion(late) {
                self.link_down(Instant::now());
                return Err(e);
            }
        }
        self.ensure_loaded(payload, inputs, outputs)?;
        let (program, result) = self
            .loaded
            .as_ref()
            .map(|l| (l.program, l.result))
            .ok_or(MlError::NpuUnavailable("npu/1 program is not loaded"))?;
        let link = self
            .link
            .as_mut()
            .ok_or(MlError::NpuUnavailable("npu/1 link is down"))?;

        let t_h2d = Instant::now();
        for (slot, input) in inputs.iter().enumerate() {
            link.write(slot as u32, input)?;
        }
        let h2d_ns = elapsed_ns(t_h2d);

        let identity = self.next_identity;
        self.next_identity = self.next_identity.wrapping_add(1).max(1);
        let t_invoke = Instant::now();
        if !link.post(&RunJob {
            identity,
            program,
            result,
        })? {
            return Err(MlError::NpuUnavailable("npu/1 job queue is full"));
        }
        self.in_flight = Some(identity);
        let status = self.await_completion(identity)?;
        let invoke_ns = elapsed_ns(t_invoke);
        match status {
            Some(RunStatus::Done) => {}
            Some(RunStatus::Refused) => {
                // An unknown program or a slot not attached: load again on the next run.
                self.loaded = None;
                return Err(MlError::NpuUnavailable("npu/1 refused the run"));
            }
            Some(RunStatus::Failed) => {
                return Err(MlError::NpuUnavailable("npu/1 run failed on the chip"));
            }
            None => {
                return Err(MlError::NpuUnavailable(
                    "npu/1 completion had no readable result",
                ));
            }
        }

        let link = self
            .link
            .as_mut()
            .ok_or(MlError::NpuUnavailable("npu/1 link is down"))?;
        let t_d2h = Instant::now();
        let first_output = inputs.len();
        for (k, output) in outputs.iter_mut().enumerate() {
            link.read((first_output + k) as u32, output)?;
        }
        self.last_timing = NpuInvokeTiming {
            h2d_ns,
            invoke_ns,
            d2h_ns: elapsed_ns(t_d2h),
        };
        Ok(())
    }
}

fn elapsed_ns(since: Instant) -> u64 {
    u64::try_from(since.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

impl<L: NpuLink> NpuDelegate for LemnosNpuDelegate<L> {
    fn name(&self) -> &str {
        "lemnos-npu1"
    }

    fn device_path(&self) -> &str {
        &self.device
    }

    fn invoke(
        &mut self,
        payload: &EdgeTpuDelegatePayload,
        inputs: &[&[u8]],
        outputs: &mut [&mut [u8]],
    ) -> Result<(), MlError> {
        self.last_timing = NpuInvokeTiming::default();
        let ran = self.run(payload, inputs, outputs);
        if matches!(ran, Err(MlError::Io(_))) && self.link.is_some() {
            // The link itself broke (the service went away, the stream ended): make it again.
            // A link that couldn't be made has already backed off in `ensure_link`.
            self.link_down(Instant::now());
        }
        ran
    }

    fn last_timing(&self) -> NpuInvokeTiming {
        self.last_timing
    }
}

impl<L: NpuLink> Drop for LemnosNpuDelegate<L> {
    fn drop(&mut self) {
        if let (Some(link), Some(loaded)) = (self.link.as_mut(), self.loaded.take()) {
            let _ = link.unload(loaded.program);
        }
    }
}

/// The link to one `npu/1` device through `lemnosd`.
pub struct LemnosLink {
    npu: lemnos_core::Bound<dyn Npu, lemnos_client::RemoteCaller>,
    stream: FrameStream,
    _client: Client,
}

fn link_error(e: &ClientError) -> MlError {
    MlError::Io(format!("lemnos: {e}"))
}

fn npu_error(call: &'static str) -> impl Fn(lemnos_core::Status) -> MlError {
    move |status| MlError::Io(format!("npu/1 {call}: {status:?}"))
}

impl LemnosLink {
    /// Connects to `lemnosd` at `socket` and takes the `npu/1` device called `device` (the first
    /// `npu/1` device when `device` is empty) and its job stream.
    pub fn connect(socket: &Path, device: &str) -> Result<Self, MlError> {
        // Fails at once when no service is there: the delegate's backoff paces the retries, so
        // a frame never waits on a missing lemnosd.
        let client = Client::connect(socket, "eidos-ml").map_err(|e| link_error(&e))?;
        let entry = if device.is_empty() {
            client
                .find(<dyn Npu as Contract>::TAG.as_str())
                .map_err(|e| link_error(&e))?
        } else {
            client
                .list()
                .map_err(|e| link_error(&e))?
                .into_iter()
                .find(|d| d.name == device)
        }
        .ok_or(MlError::NpuUnavailable("no such npu/1 device on lemnosd"))?;
        let mut npu = client
            .open::<dyn Npu>(&entry.name)
            .map_err(|e| link_error(&e))?;
        let mut name = [0u8; MAX_STREAM_NAME];
        let n = npu.job_stream(&mut name).map_err(npu_error("job_stream"))?;
        let name = core::str::from_utf8(&name[..n.min(MAX_STREAM_NAME)])
            .map_err(|_| MlError::NpuUnavailable("npu/1 job stream name is not UTF-8"))?;
        let stream = client
            .open_stream_writable(entry.index, name, Arc::new(LinuxStreams))
            .map_err(|e| link_error(&e))?;
        Ok(Self {
            npu,
            stream,
            _client: client,
        })
    }

    /// A [`Connect`] for [`LemnosNpuDelegate`]: [`LemnosLink::connect`] on each attempt.
    pub fn connector(socket: PathBuf, device: String) -> Connect<Self> {
        Box::new(move || Self::connect(&socket, &device))
    }
}

impl NpuLink for LemnosLink {
    fn info(&mut self) -> Result<NpuInfo, MlError> {
        self.npu.info().map_err(npu_error("info"))
    }

    fn buffer_count(&self) -> u32 {
        self.stream.buffer_count()
    }

    fn buffer_len(&self) -> usize {
        self.stream.buffer_len()
    }

    fn load(&mut self, buffer: u32, bytes: u32) -> Result<u32, MlError> {
        self.npu.load(buffer, bytes).map_err(npu_error("load"))
    }

    fn attach(&mut self, program: u32, slot: u16, buffer: u32, bytes: u32) -> Result<(), MlError> {
        self.npu
            .attach(program, slot, buffer, bytes)
            .map_err(npu_error("attach"))
    }

    fn unload(&mut self, program: u32) -> Result<(), MlError> {
        self.npu.unload(program).map_err(npu_error("unload"))
    }

    fn write(&mut self, buffer: u32, data: &[u8]) -> Result<(), MlError> {
        self.stream
            .write(buffer, 0, data)
            .map_err(|e| link_error(&e))
    }

    fn read(&mut self, buffer: u32, out: &mut [u8]) -> Result<(), MlError> {
        self.stream.read(buffer, 0, out).map_err(|e| link_error(&e))
    }

    fn post(&mut self, job: &RunJob) -> Result<bool, MlError> {
        let mut bytes = [0u8; JOB_BYTES];
        let mut writer = Writer::new(&mut bytes);
        job.encode(&mut writer)
            .map_err(|_| MlError::InvalidFormat("npu/1 job does not encode"))?;
        let used = writer.len();
        self.stream
            .post_job(&bytes[..used])
            .map_err(|e| link_error(&e))
    }

    fn completion(&mut self, wait: Duration) -> Result<Option<Completion>, MlError> {
        let Some(frame) = self.stream.next_frame(wait).map_err(|e| link_error(&e))? else {
            return Ok(None);
        };
        let identity = frame.identity();
        let status = if frame.failure().is_some() {
            None
        } else {
            RunResult::decode(&mut Reader::new(self.stream.bytes(&frame)))
                .ok()
                .map(|r| r.status)
        };
        self.stream.release(frame).map_err(|e| link_error(&e))?;
        Ok(Some(Completion { identity, status }))
    }
}

/// Frames an Edge TPU op's `custom_options` as an `LTPU` program for Lemnos `coral-edgetpu`,
/// with Lemnos's own framer (`lemnos-coral-edgetpu-frame`, the module the driver reads it with).
pub fn frame_ltpu(custom_options: &[u8]) -> Result<FramedProgram, MlError> {
    use lemnos_coral_edgetpu_frame::{Direction, Error};
    let framed = lemnos_coral_edgetpu_frame::frame(custom_options).map_err(|e| {
        MlError::InvalidFormat(match e {
            Error::NotAModel => "edgetpu options: not a TensorFlow Lite model",
            Error::NoEdgeTpuOp => "edgetpu options: no edgetpu-custom-op with options",
            Error::Options => "edgetpu options: unreadable FlexBuffers map",
            Error::Package => "edgetpu options: no readable executable in the package",
            Error::Executable(what) | Error::Unsupported(what) | Error::TooLarge(what) => what,
        })
    })?;
    let sizes = |d: Direction| -> Vec<u32> {
        framed
            .slots
            .iter()
            .filter(|s| s.direction == d)
            .map(|s| s.bytes)
            .collect()
    };
    // Slot n is npu/1 slot n: the framer puts every input before every output.
    let inputs = sizes(Direction::Input);
    if framed.slots[..inputs.len()]
        .iter()
        .any(|s| s.direction != Direction::Input)
    {
        return Err(MlError::InvalidFormat(
            "LTPU slots are not inputs then outputs",
        ));
    }
    Ok(FramedProgram {
        input_bytes: inputs,
        output_bytes: sizes(Direction::Output),
        program: framed.program,
    })
}
