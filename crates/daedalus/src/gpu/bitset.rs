//! `scratch.bitset_row_scan` on the GPU: a bitset for GPU traversals
//! ([`BITSET_WGSL`], `shaders/bitset.wgsl`: rows of u32 words, atomicOr
//! sets, workgroup row scans for any, all and the first set bit), and
//! [`GpuBitsetCheck`], which builds one from points and row ranges, scans
//! it and exports it in `eidos_scratch`'s byte layout, so
//! `tests/backend_conformance.rs` holds it to the CPU bitset frames.

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

/// The WGSL bitset library: prepend it to a kernel's source, which
/// declares `bits: array<atomic<u32>>` and `bitset_shape() -> vec3<u32>`.
pub const BITSET_WGSL: &str = include_str!("shaders/bitset.wgsl");

const SOURCE: &str = concat!(
    include_str!("shaders/bitset.wgsl"),
    include_str!("shaders/bitset_check.wgsl")
);

const BITS: usize = 0;
const POINTS: usize = 1;
const RANGES: usize = 2;
const SCANS: usize = 3;
const EXPORTED: usize = 4;

/// One row's scan: any bit set, all bits set, the first set bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowScan {
    pub any: bool,
    pub all: bool,
    pub first: Option<usize>,
}

/// Builds, scans and exports a GPU bitset.
pub struct GpuBitsetCheck {
    kernel: ComputeKernel,
}

impl GpuBitsetCheck {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.scratch.bitset_row_scan",
                SOURCE,
                &[
                    ("bitset_clear", &[BITS]),
                    ("bitset_mark", &[BITS, POINTS]),
                    ("bitset_ranges", &[BITS, RANGES]),
                    ("bitset_scan", &[BITS, SCANS]),
                    ("bitset_export", &[BITS, EXPORTED]),
                ],
                32,
                5,
            )?,
        })
    }

    /// A `width x height` bitset with the bits at `points` (x, y) and the
    /// row ranges `ranges` (y, first x, last x, inclusive) set: its bytes
    /// in `eidos_scratch`'s layout (rows of `(width + 7) / 8` bytes) and
    /// each row's scan. Points and ranges must lie inside.
    pub fn run(
        &mut self,
        gpu: &GpuDevice,
        width: usize,
        height: usize,
        points: &[[u32; 2]],
        ranges: &[[u32; 3]],
    ) -> Result<(Vec<u8>, Vec<RowScan>), String> {
        if width == 0 || height == 0 {
            return Err("bitset: zero size".into());
        }
        if points
            .iter()
            .any(|p| p[0] as usize >= width || p[1] as usize >= height)
            || ranges
                .iter()
                .any(|r| r[0] as usize >= height || r[1] > r[2] || r[2] as usize >= width)
        {
            return Err("bitset: a point or range outside".into());
        }
        let stride = width.div_ceil(32);
        let row_bytes = width.div_ceil(8);
        let total = row_bytes * height;
        self.kernel
            .reserve(gpu, BITS, (stride * height * 4) as u64)?;
        let words = |v: &mut Vec<u8>, w: &[u32]| v.extend(w.iter().flat_map(|x| x.to_le_bytes()));
        let mut bytes = Vec::new();
        for p in points {
            words(&mut bytes, p);
        }
        self.kernel.write(gpu, POINTS, &bytes)?;
        bytes.clear();
        for r in ranges {
            words(&mut bytes, &[r[0], r[1], r[2], 0]);
        }
        self.kernel.write(gpu, RANGES, &bytes)?;
        self.kernel.reserve(gpu, SCANS, (height * 12) as u64)?;
        self.kernel
            .reserve(gpu, EXPORTED, total.next_multiple_of(4) as u64)?;
        let mut params = Vec::new();
        words(
            &mut params,
            &[
                width as u32,
                height as u32,
                stride as u32,
                row_bytes as u32,
                points.len() as u32,
                ranges.len() as u32,
                0,
                0,
            ],
        );
        let read = self.kernel.run(
            gpu,
            &params,
            &[
                Dispatch {
                    entry: 0,
                    groups: (stride * height).div_ceil(64) as u32,
                },
                Dispatch {
                    entry: 1,
                    groups: points.len().div_ceil(64) as u32,
                },
                Dispatch {
                    entry: 2,
                    groups: ranges.len().div_ceil(64) as u32,
                },
                Dispatch {
                    entry: 3,
                    groups: height as u32,
                },
                Dispatch {
                    entry: 4,
                    groups: total.div_ceil(4).div_ceil(64) as u32,
                },
            ],
            &[(SCANS, height * 12), (EXPORTED, total)],
        )?;
        let scans: Vec<u32> = bytes_u32(&read[0]).collect();
        let scans = scans
            .as_chunks::<3>()
            .0
            .iter()
            .map(|s| RowScan {
                any: s[0] != 0,
                all: s[1] != 0,
                first: (s[2] != u32::MAX).then_some(s[2] as usize),
            })
            .collect();
        Ok((read[1].clone(), scans))
    }
}
