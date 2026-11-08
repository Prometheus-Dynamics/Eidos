//! Wide integers and soft f64 for GPU kernels ([`WIDE_WGSL`],
//! `shaders/wide.wgsl`): u64 and u128 in u32 words, `u32`/`u64` to `f32`
//! rounded as Rust's `as` does, and IEEE binary64 arithmetic in software,
//! for kernels whose CPU path computes in u64 or f64 (WGSL has neither).
//! [`GpuWideCheck`] runs every operation over pairs of inputs so
//! `tests/backend_conformance.rs` holds them to the CPU's.

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

/// The WGSL wide-integer and soft-f64 library: prepend it to a kernel's
/// source.
pub const WIDE_WGSL: &str = include_str!("shaders/wide.wgsl");

const SOURCE: &str = concat!(
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/wide_check.wgsl")
);

/// Results per input pair of [`GpuWideCheck::run`], in order: `a + b`,
/// `a - b`, `a * b`, `a / b`, `|a|.sqrt()` (f64 bits), `a < b` (1 or 0),
/// the bits of `a` as a u64 converted to f64 and to f32, and the low 32
/// bits of `a` converted to f32.
pub const WIDE_CHECK_OPS: usize = 9;

/// Runs the operations of [`WIDE_WGSL`] over input pairs.
pub struct GpuWideCheck {
    kernel: ComputeKernel,
}

impl GpuWideCheck {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.gpu.wide",
                SOURCE,
                &[("wide_check", &[0, 1, 2])],
                16,
                3,
            )?,
        })
    }

    /// Per pair, the [`WIDE_CHECK_OPS`] results as u64 bits (an f32 result
    /// in the low 32).
    pub fn run(&mut self, gpu: &GpuDevice, lhs: &[u64], rhs: &[u64]) -> Result<Vec<u64>, String> {
        if lhs.len() != rhs.len() || lhs.is_empty() {
            return Err("wide: input rows of equal, positive length".into());
        }
        let bytes = |v: &[u64]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
        self.kernel.write(gpu, 0, &bytes(lhs))?;
        self.kernel.write(gpu, 1, &bytes(rhs))?;
        let out = lhs.len() * WIDE_CHECK_OPS * 8;
        self.kernel.reserve(gpu, 2, out as u64)?;
        let mut params = (lhs.len() as u32).to_le_bytes().to_vec();
        params.resize(16, 0);
        let read = self.kernel.run(
            gpu,
            &params,
            &[Dispatch {
                entry: 0,
                groups: lhs.len().div_ceil(64) as u32,
            }],
            &[(2, out)],
        )?;
        let words: Vec<u32> = bytes_u32(&read[0]).collect();
        Ok(words
            .as_chunks::<2>()
            .0
            .iter()
            .map(|w| u64::from(w[0]) | (u64::from(w[1]) << 32))
            .collect())
    }
}
