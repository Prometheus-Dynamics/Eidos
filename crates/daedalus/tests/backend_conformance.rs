//! Backend conformance: each op with more than one backend runs on every
//! backend this build and machine have, against its scalar reference, within
//! the tolerance declared once in its entry ([`CASES`]).
//!
//! - **CPU**: the op's CPU path in this build: scalar in the default build,
//!   the vector kernels with `simd`, `x86`, `neon` or `rvv`. The NEON and
//!   RVV lanes run this test under qemu, as they run the op crates' tests.
//! - **GPU**: the op's GPU path (`gpu` feature) on the device the engine
//!   would open (Daedalus's wgpu backend; `VK_DRIVER_FILES` picks the Vulkan
//!   driver). Without the feature or an
//!   adapter the GPU column is skipped, with a line saying so.
//!
//! Adding an op's GPU path is one entry: its inputs, its reference, its CPU
//! path, its GPU path and its tolerance. Every backend of every entry is
//! checked; a failure names the op, the input and the backend.
//!
//! The report (one line per op and backend: `conformance <op> <backend>
//! <status> <detail>`) is printed for the CI log.

#![allow(clippy::print_stderr)] // the report is the output

/// How close a backend's output must be to the reference.
#[derive(Clone, Copy, Debug)]
enum Tolerance {
    /// Byte for byte.
    Exact,
    /// Per element, at most this far apart.
    #[allow(dead_code)]
    MaxAbs(f64),
}

/// An op's output, as the tolerance compares it.
#[derive(Clone, Debug, PartialEq)]
enum Output {
    Bytes(Vec<u8>),
    #[allow(dead_code)]
    Floats(Vec<f32>),
}

impl Output {
    fn values(&self) -> Vec<f64> {
        match self {
            Self::Bytes(b) => b.iter().map(|&v| f64::from(v)).collect(),
            Self::Floats(f) => f.iter().map(|&v| f64::from(v)).collect(),
        }
    }
}

/// Checks `got` against `reference`: `Err` with what differs.
fn check(tolerance: Tolerance, reference: &Output, got: &Output) -> Result<String, String> {
    let (a, b) = (reference.values(), got.values());
    if a.len() != b.len() {
        return Err(format!("length {} vs reference {}", b.len(), a.len()));
    }
    let worst = a
        .iter()
        .zip(&b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f64::max);
    let limit = match tolerance {
        Tolerance::Exact => 0.0,
        Tolerance::MaxAbs(limit) => limit,
    };
    if worst > limit {
        Err(format!("max abs difference {worst} > {limit}"))
    } else {
        Ok(format!("max abs difference {worst}"))
    }
}

/// One op's entry: its inputs, its scalar reference and its backends.
struct Case {
    op: &'static str,
    tolerance: Tolerance,
    inputs: fn() -> Vec<Input>,
    /// The scalar rule the backends are held to.
    reference: fn(&Input) -> Output,
    /// The CPU path of this build.
    cpu: fn(&Input) -> Output,
    /// The GPU path (`None` while the op has none).
    #[cfg(feature = "gpu")]
    gpu: Option<fn(&eidos_daedalus::gpu::GpuDevice, &Input) -> Output>,
}

/// An op's input: a grey image (more kinds as ops need them).
#[derive(Clone, Debug)]
struct Input {
    name: String,
    width: usize,
    height: usize,
    grey: Vec<u8>,
}

/// Grey images of awkward sizes (not a multiple of the 4-pixel word, one
/// row, one column) and contents (ramps, noise, flat).
fn grey_inputs() -> Vec<Input> {
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 24) as u8
    };
    let mut out = Vec::new();
    for &(w, h) in &[(1, 1), (3, 1), (1, 5), (17, 9), (130, 37), (640, 400)] {
        let grey: Vec<u8> = (0..w * h).map(|_| noise()).collect();
        out.push(Input {
            name: format!("noise {w}x{h}"),
            width: w,
            height: h,
            grey,
        });
        let ramp: Vec<u8> = (0..w * h).map(|i| (i % w * 255 / w.max(1)) as u8).collect();
        out.push(Input {
            name: format!("ramp {w}x{h}"),
            width: w,
            height: h,
            grey: ramp,
        });
    }
    out
}

/// The ops with more than one backend.
const CASES: &[Case] = &[Case {
    op: "gpu.invert",
    tolerance: Tolerance::Exact,
    inputs: grey_inputs,
    reference: |input| Output::Bytes(input.grey.iter().map(|&p| 255 - p).collect()),
    cpu: |input| Output::Bytes(input.grey.iter().map(|&p| 255 - p).collect()),
    #[cfg(feature = "gpu")]
    gpu: Some(|device, input| {
        let mut kernel =
            eidos_daedalus::gpu::GpuInvert::new(device, input.grey.len()).expect("kernel");
        kernel.submit(device, &input.grey).expect("submit");
        kernel.readback_mut().wait();
        let mut out = Vec::new();
        assert!(
            kernel.try_finish(&mut out),
            "readback not ready after its wait"
        );
        Output::Bytes(out)
    }),
}];

#[test]
fn every_backend_matches_the_reference() {
    #[cfg(feature = "gpu")]
    let device = eidos_daedalus::gpu::GpuDevice::open().ok();
    #[cfg(feature = "gpu")]
    match &device {
        Some(d) => eprintln!(
            "conformance gpu adapter {} ({:?})",
            d.info.name, d.info.backend
        ),
        None => eprintln!("conformance gpu skipped: no adapter"),
    }
    #[cfg(not(feature = "gpu"))]
    eprintln!("conformance gpu skipped: no GPU backend in this build (feature `gpu`)");
    let mut failures = Vec::new();
    for case in CASES {
        let inputs = (case.inputs)();
        let mut report = |backend: &str, result: Result<String, String>| match result {
            Ok(detail) => eprintln!("conformance {} {backend} ok {detail}", case.op),
            Err(detail) => {
                eprintln!("conformance {} {backend} FAIL {detail}", case.op);
                failures.push(format!("{} on {backend}: {detail}", case.op));
            }
        };
        let mut worst_cpu = Ok(String::new());
        #[cfg(feature = "gpu")]
        let mut worst_gpu: Option<Result<String, String>> = None;
        for input in &inputs {
            assert_eq!(input.grey.len(), input.width * input.height);
            let reference = (case.reference)(input);
            let name = &input.name;
            if let Err(e) = check(case.tolerance, &reference, &(case.cpu)(input)) {
                worst_cpu = Err(format!("{name}: {e}"));
            }
            #[cfg(feature = "gpu")]
            if let (Some(gpu), Some(device)) = (case.gpu, device.as_ref()) {
                let result = check(case.tolerance, &reference, &gpu(device, input))
                    .map_err(|e| format!("{name}: {e}"));
                if worst_gpu.as_ref().is_none_or(|w| w.is_ok()) {
                    worst_gpu = Some(result);
                }
            }
        }
        report("cpu", worst_cpu.map(|_| format!("{} inputs", inputs.len())));
        #[cfg(feature = "gpu")]
        match worst_gpu {
            Some(result) => report("gpu", result.map(|_| format!("{} inputs", inputs.len()))),
            None => eprintln!("conformance {} gpu skipped", case.op),
        }
    }
    assert!(
        failures.is_empty(),
        "backends off their reference: {failures:#?}"
    );
}
