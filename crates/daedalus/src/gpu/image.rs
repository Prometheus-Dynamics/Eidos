//! `depth.downsample_remap` on the GPU: [`eidos_depth::downsample_half`]
//! and [`eidos_depth::remap_bilinear`] (see `shaders/image.wgsl`).
//!
//! The halving is integer and matches the CPU byte for byte. The remap's
//! bilinear sample is the CPU's f32 arithmetic with its products kept
//! unfused ([`EXACT_WGSL`](super::EXACT_WGSL)), so it matches byte for byte
//! too.

use eidos_calibration::UndistortRemap;
use eidos_frame::BorrowedLuma;

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/image.wgsl")
);

const HALVE: usize = 0;
const REMAP: usize = 1;

const SRC: usize = 0;
const DST: usize = 1;
const POINTS: usize = 2;

/// The matchers' image steps on the GPU, with their buffers kept across
/// calls (a remap map is uploaded again only when it changes).
pub struct GpuDownsampleRemap {
    kernel: ComputeKernel,
    tight: Vec<u8>,
    /// The map's points last uploaded.
    points: Vec<[f32; 2]>,
}

impl GpuDownsampleRemap {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.depth.image",
                SOURCE,
                &[("halve", &[SRC, DST]), ("remap", &[SRC, DST, POINTS])],
                32,
                3,
            )?,
            tight: Vec::new(),
            points: Vec::new(),
        })
    }

    fn upload(&mut self, gpu: &GpuDevice, src: BorrowedLuma<'_>) -> Result<(), String> {
        self.tight.clear();
        for y in 0..src.height() {
            self.tight.extend_from_slice(&src.line(y)[..src.width()]);
        }
        self.kernel.write(gpu, SRC, &self.tight)
    }

    fn params(size: [usize; 4], border: u8) -> Vec<u8> {
        let mut params = Vec::with_capacity(32);
        for v in size {
            params.extend_from_slice(&(v as u32).to_le_bytes());
        }
        for v in [u32::from(border), 0, 0, 0] {
            params.extend_from_slice(&v.to_le_bytes());
        }
        params
    }

    fn run(
        &mut self,
        gpu: &GpuDevice,
        entry: usize,
        params: &[u8],
        len: usize,
        dst: &mut Vec<u8>,
    ) -> Result<(), String> {
        self.kernel.reserve(gpu, DST, len as u64)?;
        let read = self.kernel.run(
            gpu,
            params,
            &[Dispatch {
                entry,
                groups: len.div_ceil(4).div_ceil(64) as u32,
            }],
            &[(DST, len)],
        )?;
        dst.clear();
        dst.extend_from_slice(&read[0]);
        Ok(())
    }

    /// As [`eidos_depth::downsample_half`]: `src` reduced 2x2 into `dst`
    /// (tight). Returns the output size. Blocks on the readback.
    pub fn downsample_half(
        &mut self,
        gpu: &GpuDevice,
        src: BorrowedLuma<'_>,
        dst: &mut Vec<u8>,
    ) -> Result<(usize, usize), String> {
        let (width, height) = (src.width() / 2, src.height() / 2);
        if width == 0 || height == 0 {
            return Err("image too small to halve".into());
        }
        self.upload(gpu, src)?;
        let params = Self::params([src.width(), src.height(), width, height], 0);
        self.run(gpu, HALVE, &params, width * height, dst)?;
        Ok((width, height))
    }

    /// As [`eidos_depth::remap_bilinear`]: `src` resampled through `map`
    /// into `dst` (tight, `map.width x map.height`), `border` outside the
    /// source. Blocks on the readback.
    pub fn remap_bilinear(
        &mut self,
        gpu: &GpuDevice,
        src: BorrowedLuma<'_>,
        map: &UndistortRemap,
        border: u8,
        dst: &mut Vec<u8>,
    ) -> Result<(), String> {
        let len = map.points.len();
        if len == 0 {
            dst.clear();
            return Ok(());
        }
        self.upload(gpu, src)?;
        if self.points != map.points {
            let bytes: Vec<u8> = map
                .points
                .iter()
                .flat_map(|[x, y]| x.to_le_bytes().into_iter().chain(y.to_le_bytes()))
                .collect();
            self.kernel.write(gpu, POINTS, &bytes)?;
            self.points.clone_from(&map.points);
        }
        // The output is the map's points in order (`width x height` of them).
        let params = Self::params([src.width(), src.height(), len, 1], border);
        self.run(gpu, REMAP, &params, len, dst)
    }
}
