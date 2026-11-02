//! `reconstruction.tsdf_raycast` on the GPU:
//! [`eidos_reconstruction::Raycaster::render`], one invocation per pixel
//! (see `shaders/raycast.wgsl`).
//!
//! The volume goes up whole at each render: its voxel words (the
//! [`TsdfVolume::block_words`] layout) and an open-addressing table of its
//! block coordinates. The march is the CPU's in f32 where the CPU's is in
//! f64, so a hit lands within a rounding of the CPU's, and a ray grazing a
//! block corner or an unobserved voxel can go the other way:
//! `tests/backend_conformance.rs` holds the rendered views to the CPU's.

use eidos_calibration::{CameraCalibration, PixelCoordinate, Se3Transform, unproject_pixel};
use eidos_reconstruction::{
    BLOCK_COORD_LIMIT, BLOCK_VOXELS, RaycastConfig, RenderedView, TsdfVolume,
};

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, f32_bytes};

const SOURCE: &str = include_str!("shaders/raycast.wgsl");

const PARAMS_LEN: usize = 8 * 16;

const RAYS: usize = 0;
const WORDS: usize = 1;
const TABLE: usize = 2;
const DEPTH: usize = 3;
const NORMAL: usize = 4;
const GREY: usize = 5;

/// The shader's block hash (wrapping, as `u32`).
pub(super) fn hash_slot(c: [i32; 3], mask: u32) -> u32 {
    ((c[0] as u32).wrapping_mul(73_856_093)
        ^ (c[1] as u32).wrapping_mul(19_349_663)
        ^ (c[2] as u32).wrapping_mul(83_492_791))
        & mask
}

/// The open-addressing table of the blocks at `coords` (each entry `x, y,
/// z, block`, block -1 where empty; linear probing from [`hash_slot`]) as
/// bytes, and its slot mask.
pub(super) fn block_hash(coords: &[[i32; 3]]) -> (Vec<u8>, u32) {
    let capacity = (2 * coords.len()).next_power_of_two().max(16);
    let mask = (capacity - 1) as u32;
    let mut table = vec![[0i32, 0, 0, -1]; capacity];
    for (b, c) in coords.iter().enumerate() {
        let mut slot = hash_slot(*c, mask) as usize;
        while table[slot][3] >= 0 {
            slot = (slot + 1) & mask as usize;
        }
        table[slot] = [c[0], c[1], c[2], b as i32];
    }
    let bytes = table
        .iter()
        .flatten()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    (bytes, mask)
}

/// The raycaster on the GPU, with its buffers and pixel rays kept across
/// calls.
pub struct GpuRaycaster {
    kernel: ComputeKernel,
    rays_key: Option<(CameraCalibration, usize, usize)>,
    words: Vec<u32>,
    block: Vec<u32>,
}

impl GpuRaycaster {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.reconstruction.raycast",
                SOURCE,
                &[("raycast", &[RAYS, WORDS, TABLE, DEPTH, NORMAL, GREY])],
                PARAMS_LEN as u64,
                6,
            )?,
            rays_key: None,
            words: Vec::new(),
            block: vec![0; 2 * BLOCK_VOXELS],
        })
    }

    /// As [`eidos_reconstruction::Raycaster::render`]: renders `volume` as
    /// seen by a camera with `calibration` at `reference_from_camera` into
    /// `view` (`width` by `height` pixels). Blocks on the readback.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        gpu: &GpuDevice,
        volume: &TsdfVolume,
        calibration: &CameraCalibration,
        reference_from_camera: &Se3Transform,
        width: usize,
        height: usize,
        config: &RaycastConfig,
        view: &mut RenderedView,
    ) -> Result<(), String> {
        if width == 0 || height == 0 {
            return Err("raycast: zero size".into());
        }
        if !(config.min_depth >= 0.0 && config.max_depth > config.min_depth) {
            return Err("raycast: depth range must satisfy 0 <= min_depth < max_depth".into());
        }
        let m = &reference_from_camera.rotation.m;
        let t = &reference_from_camera.translation;
        if !(m.iter().flatten().all(|v| v.is_finite())
            && t.x.is_finite()
            && t.y.is_finite()
            && t.z.is_finite())
        {
            return Err("raycast: pose is not finite".into());
        }
        let pixels = width * height;
        view.width = width;
        view.height = height;
        view.depth.clear();
        view.depth.resize(pixels, 0.0);
        view.normals.clear();
        view.normals.resize(pixels, [0.0; 3]);
        view.grey.clear();
        view.grey.resize(pixels, 0.0);
        let Some((lo, hi)) = volume.bounds() else {
            return Ok(());
        };

        let key = (*calibration, width, height);
        if self.rays_key != Some(key) {
            let mut rays = Vec::with_capacity(pixels * 4);
            for y in 0..height {
                for x in 0..width {
                    let ray = unproject_pixel(
                        PixelCoordinate {
                            u: x as f64,
                            v: y as f64,
                        },
                        calibration,
                    )
                    .filter(|n| n.x.is_finite() && n.y.is_finite());
                    rays.extend_from_slice(&match ray {
                        Some(n) => [
                            n.x as f32,
                            n.y as f32,
                            (n.x * n.x + n.y * n.y + 1.0).sqrt() as f32,
                            0.0,
                        ],
                        None => [0.0; 4],
                    });
                }
            }
            self.kernel.write(gpu, RAYS, &f32_bytes(&rays))?;
            self.rays_key = Some(key);
        }

        let blocks = volume.block_count();
        self.words.clear();
        self.words.reserve(blocks * 2 * BLOCK_VOXELS);
        for b in 0..blocks {
            volume.block_words(b, &mut self.block);
            self.words.extend_from_slice(&self.block);
        }
        let words: Vec<u8> = self.words.iter().flat_map(|w| w.to_le_bytes()).collect();
        self.kernel.write(gpu, WORDS, &words)?;
        let (table, mask) = block_hash(volume.block_coords());
        self.kernel.write(gpu, TABLE, &table)?;
        for (slot, bytes) in [(DEPTH, 4), (NORMAL, 16), (GREY, 4)] {
            self.kernel.reserve(gpu, slot, (pixels * bytes) as u64)?;
        }

        let voxel = f64::from(volume.voxel_size());
        let codec = volume.codec();
        let mut params = Vec::with_capacity(PARAMS_LEN);
        for (r, tr) in m.iter().zip([t.x, t.y, t.z]) {
            params.extend_from_slice(&f32_bytes(&[
                r[0] as f32,
                r[1] as f32,
                r[2] as f32,
                tr as f32,
            ]));
        }
        params.extend_from_slice(&f32_bytes(&[
            lo[0] as f32,
            lo[1] as f32,
            lo[2] as f32,
            voxel as f32,
            hi[0] as f32,
            hi[1] as f32,
            hi[2] as f32,
            (voxel * 8.0) as f32,
            volume.config().truncation,
            (0.5 * voxel) as f32,
            config.min_weight.max(f32::MIN_POSITIVE),
            codec.weight_scale,
            config.min_depth,
            config.max_depth,
            codec.grey_scale,
            (BLOCK_COORD_LIMIT * 8) as f32,
        ]));
        for v in [pixels as u32, mask, u32::from(codec.store_grey), 0] {
            params.extend_from_slice(&v.to_le_bytes());
        }
        let read = self.kernel.run(
            gpu,
            &params,
            &[Dispatch {
                entry: 0,
                groups: pixels.div_ceil(64) as u32,
            }],
            &[
                (DEPTH, pixels * 4),
                (NORMAL, pixels * 16),
                (GREY, pixels * 4),
            ],
        )?;
        let float = |b: &[u8; 4]| f32::from_le_bytes(*b);
        for (d, b) in view.depth.iter_mut().zip(read[0].as_chunks::<4>().0) {
            *d = float(b);
        }
        for (n, b) in view.normals.iter_mut().zip(read[1].as_chunks::<16>().0) {
            for (k, v) in n.iter_mut().enumerate() {
                *v = f32::from_le_bytes([b[4 * k], b[4 * k + 1], b[4 * k + 2], b[4 * k + 3]]);
            }
        }
        for (g, b) in view.grey.iter_mut().zip(read[2].as_chunks::<4>().0) {
            *g = float(b);
        }
        Ok(())
    }
}
