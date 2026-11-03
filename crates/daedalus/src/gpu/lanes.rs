//! `frame.vector_layer` on the GPU: the lane traits of
//! [`eidos_frame::vector`] in WGSL ([`LANES_WGSL`], `shaders/lanes.wgsl`),
//! for GPU kernels written over registers the way the CPU's vector-layer
//! kernels are, and [`GpuLaneCheck`], which runs every lane operation over
//! two byte rows so `tests/backend_conformance.rs` holds them to the CPU's.

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

/// The WGSL lane library: prepend it to a kernel's source.
pub const LANES_WGSL: &str = include_str!("shaders/lanes.wgsl");

/// Exact f32 for WGSL kernels (`shaders/exact.wgsl`): `exact_mul`, a
/// product no driver can fuse into a following add, and `exact_div` and
/// `exact_sqrt`, correctly rounded by one fused-residual correction, so a
/// float kernel computes the CPU's unfused IEEE f32 results. Prepend it to a
/// kernel's source and set its `exact_zero` from a uniform holding 0.0 at
/// each entry point (docs/gpu.md, "Exact f32 arithmetic").
pub const EXACT_WGSL: &str = include_str!("shaders/exact.wgsl");

const SOURCE: &str = concat!(
    include_str!("shaders/lanes.wgsl"),
    include_str!("shaders/lanes_check.wgsl")
);

/// The byte operations [`GpuLaneCheck::run`] returns, in order: min, max,
/// saturating add and subtract, and, or, xor, equal and greater masks,
/// absolute difference, a select (`a > b ? a : b + 7` saturating), then the
/// integer tower through 16- and 32-bit lanes: `a + b`, `a - b`,
/// `((a - 128) (b - 128) >> 7) + 128`, `min(a, b) << 1`,
/// `(19595 a + 38470 b + 32768) >> 16`,
/// `((a - 128) (b - 128) (-7) >> 8) + 128` and `clamp(a - b, -40, 40) +
/// 128`, each saturated to a byte.
pub const LANE_BYTE_OPS: usize = 18;
/// The f32 operations, on `fa = (a - 128) * 0.37` and `fb = (b + 1) *
/// 1.3`: add, subtract, multiply, min, max, `|fa|` and `fa > fb ? fa : fb`.
pub const LANE_FLOAT_OPS: usize = 7;

const LHS: usize = 0;
const RHS: usize = 1;
const BYTES: usize = 2;
const FLOATS: usize = 3;

/// What [`GpuLaneCheck::run`] returns: per byte operation its row, per f32
/// operation its values.
#[derive(Clone, Debug, Default)]
pub struct LaneRows {
    pub bytes: Vec<Vec<u8>>,
    pub floats: Vec<Vec<f32>>,
}

/// Runs every lane operation of [`LANES_WGSL`] over two byte rows.
pub struct GpuLaneCheck {
    kernel: ComputeKernel,
}

impl GpuLaneCheck {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.frame.vector_layer",
                SOURCE,
                &[("lanes_check", &[LHS, RHS, BYTES, FLOATS])],
                16,
                4,
            )?,
        })
    }

    /// Per byte operation the row `op(lhs, rhs)`, and per f32 operation its
    /// values; both rows a multiple of 16 bytes long and of equal length.
    pub fn run(&mut self, gpu: &GpuDevice, lhs: &[u8], rhs: &[u8]) -> Result<LaneRows, String> {
        if lhs.len() != rhs.len() || !lhs.len().is_multiple_of(16) || lhs.is_empty() {
            return Err("lanes: rows of equal length, a positive multiple of 16".into());
        }
        let len = lhs.len();
        let registers = len / 16;
        self.kernel.write(gpu, LHS, lhs)?;
        self.kernel.write(gpu, RHS, rhs)?;
        self.kernel
            .reserve(gpu, BYTES, (LANE_BYTE_OPS * len) as u64)?;
        self.kernel
            .reserve(gpu, FLOATS, (LANE_FLOAT_OPS * len * 4) as u64)?;
        let mut params = (registers as u32).to_le_bytes().to_vec();
        params.resize(16, 0);
        let read = self.kernel.run(
            gpu,
            &params,
            &[Dispatch {
                entry: 0,
                groups: registers.div_ceil(64) as u32,
            }],
            &[
                (BYTES, LANE_BYTE_OPS * len),
                (FLOATS, LANE_FLOAT_OPS * len * 4),
            ],
        )?;
        let bytes = read[0].chunks_exact(len).map(<[u8]>::to_vec).collect();
        let floats: Vec<f32> = bytes_u32(&read[1]).map(f32::from_bits).collect();
        let floats = floats.chunks_exact(len).map(<[f32]>::to_vec).collect();
        Ok(LaneRows { bytes, floats })
    }
}
