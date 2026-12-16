//! The Lemnos `npu/1` delegate through the TFLite interpreter, over a fake link that keeps the
//! contract's rules: a program loads from a stream buffer, slots attach to buffers, a run names
//! a result buffer that isn't attached, and is refused otherwise.
#![cfg(feature = "lemnos-npu")]

mod common;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use common::alloc::{CountingAllocator, allocations_during, exclusive};
use eidos_daedalus::lemnos_npu::{
    Completion, FramedProgram, LemnosNpuDelegate, NpuLink, RETRY_FIRST, frame_ltpu,
};
use eidos_ml::backend::{AcceleratorKind, DType, InferenceBackend, MlError};
use eidos_ml::tflite::builder::serialize_tflite;
use eidos_ml::tflite::{
    BuiltinOp, EDGETPU_CUSTOM_OP, OpCode, OpOptions, TfliteInterpreter, TfliteModel, TfliteOp,
    TfliteSubgraph, TfliteTensor,
};
use lemnos_contract_npu::{NpuInfo, RunJob, RunStatus};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// The op's tensor length; the slots are larger, as the Coral's 1,008-byte output slot holds
/// 1,001 classes.
const N: usize = 1001;
const IN_SLOT: u32 = N as u32 + 7;
const OUT_SLOT: u32 = N as u32 + 7;
const BUFFERS: u32 = 3;
const BUFFER_BYTES: usize = 4096;

fn framer(options: &[u8]) -> Result<FramedProgram, MlError> {
    let mut program = b"LTPU".to_vec();
    program.extend_from_slice(options);
    Ok(FramedProgram {
        program,
        input_bytes: vec![IN_SLOT],
        output_bytes: vec![OUT_SLOT],
    })
}

#[derive(Default)]
struct Program {
    image: Vec<u8>,
    slots: [Option<(u32, u32)>; 2],
}

#[derive(Default)]
struct State {
    buffers: Vec<Vec<u8>>,
    programs: Vec<Option<Program>>,
    pending: Option<RunJob>,
    late: Option<Completion>,
    loads: u32,
    unloads: u32,
    connects: u32,
    refuse_connect: bool,
    fail_next: bool,
    withhold_next: bool,
    lose_next: bool,
    break_next: bool,
    small_buffers: bool,
}

#[derive(Clone)]
struct Fake(Arc<Mutex<State>>);

impl Fake {
    fn new() -> Self {
        let state = State {
            buffers: (0..BUFFERS).map(|_| vec![0u8; BUFFER_BYTES]).collect(),
            ..State::default()
        };
        Self(Arc::new(Mutex::new(state)))
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn delegate(&self) -> LemnosNpuDelegate<Fake> {
        let fake = self.clone();
        LemnosNpuDelegate::new(
            "coral0",
            Box::new(move || {
                let mut s = fake.state();
                s.connects += 1;
                if s.refuse_connect {
                    Err(MlError::Io("no lemnosd".to_owned()))
                } else {
                    Ok(fake.clone())
                }
            }),
            framer,
        )
        .with_run_timeout(Duration::from_millis(50))
    }
}

impl NpuLink for Fake {
    fn info(&mut self) -> Result<NpuInfo, MlError> {
        Ok(NpuInfo {
            max_program_bytes: 64 << 20,
            max_programs: 8,
            max_attached: 32,
        })
    }

    fn buffer_count(&self) -> u32 {
        BUFFERS
    }

    fn buffer_len(&self) -> usize {
        if self.state().small_buffers {
            16
        } else {
            BUFFER_BYTES
        }
    }

    fn load(&mut self, buffer: u32, bytes: u32) -> Result<u32, MlError> {
        let mut s = self.state();
        s.loads += 1;
        let image = s.buffers[buffer as usize][..bytes as usize].to_vec();
        s.programs.push(Some(Program {
            image,
            slots: [None, None],
        }));
        Ok(s.programs.len() as u32 - 1)
    }

    fn attach(&mut self, program: u32, slot: u16, buffer: u32, bytes: u32) -> Result<(), MlError> {
        let mut s = self.state();
        assert!(bytes as usize <= BUFFER_BYTES);
        let p = s.programs[program as usize]
            .as_mut()
            .expect("known program");
        p.slots[usize::from(slot)] = Some((buffer, bytes));
        Ok(())
    }

    fn unload(&mut self, program: u32) -> Result<(), MlError> {
        let mut s = self.state();
        s.unloads += 1;
        s.programs[program as usize] = None;
        Ok(())
    }

    fn write(&mut self, buffer: u32, data: &[u8]) -> Result<(), MlError> {
        let mut s = self.state();
        if std::mem::take(&mut s.break_next) {
            return Err(MlError::Io("stream ended".to_owned()));
        }
        assert!(
            s.pending.is_none(),
            "a buffer written while its run is in flight"
        );
        s.buffers[buffer as usize][..data.len()].copy_from_slice(data);
        Ok(())
    }

    fn read(&mut self, buffer: u32, out: &mut [u8]) -> Result<(), MlError> {
        let s = self.state();
        out.copy_from_slice(&s.buffers[buffer as usize][..out.len()]);
        Ok(())
    }

    fn post(&mut self, job: &RunJob) -> Result<bool, MlError> {
        let mut s = self.state();
        assert!(s.pending.is_none());
        s.pending = Some(*job);
        Ok(true)
    }

    fn completion(&mut self, _wait: Duration) -> Result<Option<Completion>, MlError> {
        let mut s = self.state();
        if let Some(late) = s.late.take() {
            return Ok(Some(late));
        }
        let Some(job) = s.pending.take() else {
            return Ok(None);
        };
        let attached = |p: &Program, k: usize| p.slots[k];
        let status = match s
            .programs
            .get(job.program as usize)
            .and_then(Option::as_ref)
        {
            Some(p)
                if attached(p, 0).is_some()
                    && attached(p, 1).is_some()
                    && p.slots.iter().flatten().all(|&(b, _)| b != job.result) =>
            {
                let (input, in_bytes) = attached(p, 0).unwrap_or_default();
                let (output, out_bytes) = attached(p, 1).unwrap_or_default();
                if std::mem::take(&mut s.fail_next) {
                    RunStatus::Failed
                } else {
                    for k in 0..(in_bytes.min(out_bytes) as usize) {
                        let v = s.buffers[input as usize][k];
                        s.buffers[output as usize][k] = v.wrapping_add(1);
                    }
                    RunStatus::Done
                }
            }
            _ => RunStatus::Refused,
        };
        let done = Completion {
            identity: job.identity,
            status: Some(status),
        };
        if std::mem::take(&mut s.lose_next) {
            // The device went away mid-run: this completion never comes.
            return Ok(None);
        }
        if std::mem::take(&mut s.withhold_next) {
            s.late = Some(done);
            return Ok(None);
        }
        Ok(Some(done))
    }
}

fn model() -> TfliteModel {
    let tensor = |name: &str| TfliteTensor {
        name: name.to_owned(),
        shape: vec![1, N],
        dtype: DType::U8,
        buffer: 0,
        scales: vec![1.0 / 128.0],
        zero_points: vec![128],
    };
    let parsed = TfliteModel {
        version: 3,
        description: "edgetpu".to_owned(),
        opcodes: vec![OpCode {
            builtin: BuiltinOp::Custom,
            custom_code: EDGETPU_CUSTOM_OP.to_owned(),
            version: 1,
        }],
        buffers: vec![Vec::new()],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0],
            outputs: vec![1],
            tensors: vec![tensor("in"), tensor("out")],
            operators: vec![TfliteOp {
                opcode_index: 0,
                inputs: vec![0],
                outputs: vec![1],
                options: OpOptions::None,
                custom_options: vec![9, 8, 7],
            }],
        }],
    };
    TfliteModel::from_bytes(&serialize_tflite(&parsed)).expect("parse")
}

fn interpreter(fake: &Fake) -> TfliteInterpreter {
    TfliteInterpreter::new(model(), Some(Box::new(fake.delegate()))).expect("interpreter")
}

fn set_input(interp: &mut TfliteInterpreter, seed: u8) {
    for (k, b) in interp.input_bytes_mut(0).unwrap().iter_mut().enumerate() {
        *b = (k as u8).wrapping_add(seed);
    }
}

fn output_ok(interp: &TfliteInterpreter, seed: u8) -> bool {
    let out = interp.output_bytes(0).unwrap();
    out.len() == N
        && out
            .iter()
            .enumerate()
            .all(|(k, &b)| b == (k as u8).wrapping_add(seed).wrapping_add(1))
}

#[test]
fn loads_once_attaches_by_slot_and_runs_with_no_warm_allocation() {
    let _exclusive = exclusive();
    let fake = Fake::new();
    let mut interp = interpreter(&fake);
    assert_eq!(interp.active_accelerator(), AcceleratorKind::Npu);

    set_input(&mut interp, 3);
    interp.run().expect("first run");
    assert!(output_ok(&interp, 3));
    {
        let s = fake.state();
        assert_eq!((s.connects, s.loads), (1, 1));
        let p = s.programs[0].as_ref().expect("loaded");
        assert_eq!(p.image, b"LTPU\x09\x08\x07");
        // Inputs first, then outputs, each on its own buffer; buffer 2 held the program and is
        // the result buffer.
        assert_eq!(p.slots, [Some((0, IN_SLOT)), Some((1, OUT_SLOT))]);
        // The input slot past the tensor was zeroed once.
        assert!(s.buffers[0][N..IN_SLOT as usize].iter().all(|&b| b == 0));
    }

    interp.run().expect("warm-up run");
    let (allocations, ran) = allocations_during(|| {
        (0..16u8).try_for_each(|seed| {
            set_input(&mut interp, seed);
            interp.run()
        })
    });
    ran.expect("warm runs");
    assert_eq!(
        allocations, 0,
        "{allocations} heap allocations over 16 warm NPU runs"
    );
    assert!(output_ok(&interp, 15));
    assert_eq!(fake.state().loads, 1, "a warm run never loads again");
    let t = interp.last_npu_timing();
    assert!(t.invoke_ns > 0);

    drop(interp);
    assert_eq!(
        fake.state().unloads,
        1,
        "dropping the delegate unloads its program"
    );
}

#[test]
fn a_refused_run_loads_the_program_again() {
    let _exclusive = exclusive();
    let fake = Fake::new();
    let mut interp = interpreter(&fake);
    set_input(&mut interp, 1);
    interp.run().expect("first run");
    // lemnosd restarted: the program went with the connection.
    fake.state().programs.clear();
    fake.state().programs.push(None);
    assert!(matches!(interp.run(), Err(MlError::NpuUnavailable(_))));
    interp.run().expect("loads again");
    assert!(output_ok(&interp, 1));
    assert_eq!(fake.state().loads, 2);
}

#[test]
fn a_stream_too_small_for_the_model_says_what_it_needs_and_is_not_retried() {
    let _exclusive = exclusive();
    let fake = Fake::new();
    fake.state().small_buffers = true;
    let mut interp = interpreter(&fake);
    set_input(&mut interp, 3);
    let Err(MlError::NpuRefused(why)) = interp.run() else {
        panic!("a stream with 16-byte buffers takes no program");
    };
    // The numbers a user needs to size the stream: what it has, what the model needs.
    assert!(
        why.contains(&format!("{BUFFERS} buffers of 16 bytes")),
        "{why}"
    );
    assert!(why.contains("needs 3 (2 tensor slots plus one)"), "{why}");
    assert!(
        why.contains("raise the stream's buffer count or size"),
        "{why}"
    );
    assert_eq!(fake.state().loads, 0);
    assert_eq!(fake.state().connects, 1, "a refusal is not a broken link");
}

#[test]
fn a_failed_run_is_reported_and_the_program_stays() {
    let _exclusive = exclusive();
    let fake = Fake::new();
    let mut interp = interpreter(&fake);
    set_input(&mut interp, 5);
    interp.run().expect("first run");
    fake.state().fail_next = true;
    assert!(matches!(interp.run(), Err(MlError::NpuUnavailable(_))));
    interp.run().expect("next run");
    assert!(output_ok(&interp, 5));
    assert_eq!(fake.state().loads, 1);
}

#[test]
fn a_late_run_is_waited_for_before_the_buffers_are_written_again() {
    let _exclusive = exclusive();
    let fake = Fake::new();
    let mut interp = interpreter(&fake);
    set_input(&mut interp, 2);
    interp.run().expect("first run");
    fake.state().withhold_next = true;
    assert!(matches!(interp.run(), Err(MlError::NpuUnavailable(_))));
    // The fake asserts no buffer is written while a run is in flight.
    set_input(&mut interp, 7);
    interp.run().expect("after the late completion");
    assert!(output_ok(&interp, 7));
}

#[test]
fn a_link_that_cant_be_made_is_retried_after_a_backoff() {
    let _exclusive = exclusive();
    let fake = Fake::new();
    fake.state().refuse_connect = true;
    let mut interp = interpreter(&fake);
    assert!(interp.run().is_err());
    assert!(interp.run().is_err());
    assert_eq!(
        fake.state().connects,
        1,
        "no second attempt inside the backoff"
    );
    fake.state().refuse_connect = false;
    std::thread::sleep(RETRY_FIRST + Duration::from_millis(20));
    set_input(&mut interp, 4);
    interp.run().expect("made after the backoff");
    assert!(output_ok(&interp, 4));
    assert_eq!(fake.state().connects, 2);
}

#[test]
fn a_broken_link_is_made_again() {
    let _exclusive = exclusive();
    let fake = Fake::new();
    let mut interp = interpreter(&fake);
    set_input(&mut interp, 6);
    interp.run().expect("first run");
    fake.state().break_next = true;
    assert!(matches!(interp.run(), Err(MlError::Io(_))));
    std::thread::sleep(RETRY_FIRST + Duration::from_millis(20));
    interp.run().expect("made again");
    assert!(output_ok(&interp, 6));
    let s = fake.state();
    assert_eq!((s.connects, s.loads), (2, 2));
}

#[test]
fn a_run_that_never_completes_drops_the_link() {
    let _exclusive = exclusive();
    let fake = Fake::new();
    let mut interp = interpreter(&fake);
    set_input(&mut interp, 8);
    interp.run().expect("first run");
    fake.state().lose_next = true;
    assert!(interp.run().is_err(), "the lost run is reported late");
    assert!(
        interp.run().is_err(),
        "its second wait fails and drops the link"
    );
    assert_eq!(fake.state().connects, 1);
    std::thread::sleep(RETRY_FIRST + Duration::from_millis(20));
    interp.run().expect("made again");
    assert!(output_ok(&interp, 8));
    let s = fake.state();
    assert_eq!((s.connects, s.loads), (2, 2));
}

/// Google's Edge TPU build of MobileNet v1 0.5/160 (google-coral/test_data), framed by the code
/// the node uses: one Edge TPU op, its options framed as an LTPU program, and slots that hold
/// the op's tensors.
#[test]
#[ignore = "requires mobilenet_v1_0.5_160_quant_edgetpu.tflite in EIDOS_ML_MODELS_DIR"]
#[allow(clippy::print_stdout)]
fn a_real_edgetpu_model_frames_into_slots_that_hold_its_tensors() {
    let _exclusive = exclusive();
    let dir = std::path::PathBuf::from(
        std::env::var("EIDOS_ML_MODELS_DIR").expect("set EIDOS_ML_MODELS_DIR"),
    );
    let bytes = std::fs::read(dir.join("mobilenet_v1_0.5_160_quant_edgetpu.tflite"))
        .expect("read the Edge TPU model");
    let model = TfliteModel::from_bytes(&bytes).expect("parse");
    assert!(model.has_edgetpu_ops());
    let ops = model.edgetpu_delegates();
    assert_eq!(ops.len(), 1, "one Edge TPU op");
    let op = &ops[0];
    let framed = frame_ltpu(&op.executable_bytes).expect("frame");
    let tensors = &model.subgraphs[op.subgraph_index].tensors;
    let sizes =
        |ids: &[usize]| -> Vec<usize> { ids.iter().map(|&i| tensors[i].elem_count()).collect() };
    let (ins, outs) = (sizes(&op.input_tensors), sizes(&op.output_tensors));
    println!(
        "program {} B; input slots {:?} for tensors {ins:?}; output slots {:?} for tensors {outs:?}",
        framed.program.len(),
        framed.input_bytes,
        framed.output_bytes,
    );
    assert!(!framed.program.is_empty());
    assert_eq!(ins, [160 * 160 * 3]);
    assert_eq!(outs, [1001]);
    assert_eq!(framed.input_bytes.len(), ins.len());
    assert_eq!(framed.output_bytes.len(), outs.len());
    for (slot, tensor) in framed
        .input_bytes
        .iter()
        .zip(&ins)
        .chain(framed.output_bytes.iter().zip(&outs))
    {
        assert!(
            *slot as usize >= *tensor,
            "slot {slot} B < tensor {tensor} B"
        );
    }
}
