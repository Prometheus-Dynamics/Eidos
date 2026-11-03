//! `features.feature_pyramid` on the GPU (`shaders/pyramid.wgsl`):
//! [`GpuPyramid`] builds eidos-features' ORB scale pyramid
//! ([`orb_pyramid`](eidos_features::orb_pyramid)): each level resized from
//! the one before with OpenCV's bit-exact bilinear resize (the host computes
//! the per-index offsets and 8-bit weights, as OpenCV's `getCoeffs` in
//! `f64`), padded with reflected pixels, and its descriptor copy smoothed
//! with the 7x7 Gaussian in `f32`. A dispatch a level and pass, in one
//! submission. On the smoothed levels it also runs the BRIEF tests:
//! [`GpuPyramid::brief`] (eidos-features [`Brief`](eidos_features::Brief),
//! upright on level 0) and [`GpuPyramid::orb_compute`] ([`Orb::compute`]
//! (eidos_features::Orb::compute), steered on each keypoint's level).
//! `tests/backend_conformance.rs` holds the levels and the descriptors to
//! the CPU's exactly, the smoothed copies within a rounding.

use eidos_features::{
    BinaryDescriptors, KeyPoint, ORB_DESCRIPTOR_BYTES, OrbConfig, PyramidLevel, orb_pyramid_border,
    orb_test_pattern, orb_validate,
};
use eidos_frame::BorrowedLuma;

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/pyramid.wgsl")
);

const IMAGE: usize = 0;
const DATA: usize = 1;
const SMOOTHED: usize = 2;
const TABLES: usize = 3;
const STAGE: usize = 4;
const LEVELS: usize = 5;
const KEYPOINTS: usize = 6;
const PATTERN: usize = 7;
const DESCRIPTORS: usize = 8;

/// Descriptor words (u32) a keypoint.
const WORDS: usize = ORB_DESCRIPTOR_BYTES / 4;

/// OpenCV `interpolationLinear::getCoeffs` (as eidos-features' pyramid):
/// per destination index the source offset and the weight of the next
/// source pixel (the edges replicate with weight 0).
fn linear_weights(src_len: usize, dst_len: usize, out: &mut Vec<[u32; 2]>) {
    let scale = 1.0 / (dst_len as f64 / src_len as f64);
    for d in 0..dst_len {
        let fval = scale * (d as f64 + 0.5) - 0.5;
        let ival = fval.floor();
        let mut entry = [0u32, 0];
        if ival >= 0.0 && src_len > 1 {
            let i = ival as usize;
            if i < src_len - 1 {
                entry = [i as u32, ((fval - ival) * 256.0).round_ties_even() as u32];
            } else {
                entry = [(src_len - 1) as u32, 0];
            }
        }
        out.push(entry);
    }
}

/// A pyramid's level shapes: width, height, stride, block start and
/// length (bytes).
type Shapes = Vec<(usize, usize, usize, usize, usize)>;

/// What [`GpuPyramid::prepare`] returns: the shapes, then the uniform
/// blocks and the dispatches that build and smooth the levels.
type Prepared = (Shapes, Vec<Vec<u8>>, Vec<Dispatch>);

/// A keypoint to describe: level, centre column and row, rotation.
struct Described {
    level: u32,
    x: i32,
    y: i32,
    cos: f32,
    sin: f32,
}

/// `KeyPointsFilter::runByImageBorder`.
fn run_by_image_border(keypoints: &mut Vec<KeyPoint>, width: usize, height: usize, border: usize) {
    if border == 0 {
        return;
    }
    if height <= 2 * border || width <= 2 * border {
        keypoints.clear();
        return;
    }
    let (lo, hi_x, hi_y) = (
        border as f32,
        (width - border) as f32,
        (height - border) as f32,
    );
    keypoints.retain(|k| lo <= k.x && k.x < hi_x && lo <= k.y && k.y < hi_y);
}

/// The ORB pyramid kernel with its buffers.
pub struct GpuPyramid {
    kernel: ComputeKernel,
    tight: Vec<u8>,
}

impl GpuPyramid {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.features.feature_pyramid",
                SOURCE,
                &[
                    ("pyramid_build", &[IMAGE, DATA, TABLES]),
                    ("pyramid_smooth", &[DATA, SMOOTHED]),
                    (
                        "describe",
                        &[SMOOTHED, LEVELS, KEYPOINTS, PATTERN, DESCRIPTORS],
                    ),
                ],
                64,
                9,
            )?,
            tight: Vec::new(),
        })
    }

    /// Uploads `image` and the resize tables and returns the shapes, the
    /// uniform blocks and the dispatches that build and smooth the pyramid.
    fn prepare(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        levels: usize,
        scale_factor: f32,
        border: usize,
    ) -> Result<Prepared, String> {
        if border < 3 {
            return Err("pyramid: a border of at least 3 pixels".into());
        }
        let (width, height) = (image.width(), image.height());
        self.tight.clear();
        for row in image.rows() {
            self.tight.extend_from_slice(&row[..width]);
        }
        // Level sizes and blocks (each start 4-byte aligned).
        let mut shapes = Vec::with_capacity(levels);
        let mut offset = 0usize;
        for level in 0..levels {
            let scale = f64::from(scale_factor).powf(level as f64) as f32;
            let inv_scale = 1.0 / scale;
            let w = (width as f32 * inv_scale).round_ties_even() as usize;
            let h = (height as f32 * inv_scale).round_ties_even() as usize;
            let stride = w + 2 * border;
            let len = stride * (h + 2 * border);
            shapes.push((w, h, stride, offset, len));
            offset += len.next_multiple_of(4);
        }
        let total = offset;
        let mut tables = Vec::new();
        let mut builds = Vec::new();
        let words = |v: [u32; 12]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
        for (level, &(w, h, stride, start, len)) in shapes.iter().enumerate() {
            let (mut source, mut x_table, mut y_table) = ([0u32; 4], 0, 0);
            if level > 0 && w > 0 && h > 0 {
                let (pw, ph, ps, pstart, _) = shapes[level - 1];
                if pw == 0 || ph == 0 {
                    return Err("pyramid: a level resized from an empty one".into());
                }
                source = [
                    pw as u32,
                    ph as u32,
                    ps as u32,
                    (pstart + border * ps + border) as u32,
                ];
                x_table = tables.len() as u32;
                linear_weights(pw, w, &mut tables);
                y_table = tables.len() as u32;
                linear_weights(ph, h, &mut tables);
            }
            let groups = len.div_ceil(4).div_ceil(64) as u32;
            let block = words([
                w as u32,
                h as u32,
                stride as u32,
                start as u32,
                source[0],
                source[1],
                source[2],
                source[3],
                border as u32,
                x_table,
                y_table,
                level as u32,
            ]);
            builds.push((block, groups));
        }
        // The smoothing reads the whole level: build every level first.
        let mut blocks = Vec::with_capacity(2 * levels);
        let mut dispatches = Vec::with_capacity(2 * levels);
        for entry in [0, 1] {
            for (block, groups) in &builds {
                blocks.push(block.clone());
                dispatches.push(Dispatch {
                    entry,
                    groups: *groups,
                });
            }
        }
        self.kernel.write(gpu, IMAGE, &self.tight)?;
        self.kernel.reserve(gpu, DATA, total as u64)?;
        self.kernel.reserve(gpu, SMOOTHED, total as u64)?;
        let table_bytes: Vec<u8> = tables
            .iter()
            .flatten()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        self.kernel.write(gpu, TABLES, &table_bytes)?;
        Ok((shapes, blocks, dispatches))
    }

    /// The pyramid of `image`: `levels` levels `scale_factor` apart, padded
    /// by `border` (at least 3) pixels, every level smoothed whole, as
    /// [`orb_pyramid`](eidos_features::orb_pyramid).
    pub fn build(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        levels: usize,
        scale_factor: f32,
        border: usize,
    ) -> Result<Vec<PyramidLevel>, String> {
        let (shapes, blocks, dispatches) =
            self.prepare(gpu, image, levels, scale_factor, border)?;
        let total = shapes.last().map_or(0, |s| s.3 + s.4);
        if total == 0 {
            return Ok(Vec::new());
        }
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &blocks,
            &dispatches,
            &[(DATA, total), (SMOOTHED, total)],
        )?;
        Ok(shapes
            .iter()
            .map(|&(w, h, _, start, len)| PyramidLevel {
                width: w,
                height: h,
                padded: read[0][start..start + len].to_vec(),
                smoothed: read[1][start..start + len].to_vec(),
            })
            .collect())
    }

    /// Builds and smooths the pyramid, then runs the tests of `pattern` at
    /// `points` into `descriptors` (replacing them).
    #[allow(clippy::too_many_arguments)]
    fn describe(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        levels: usize,
        scale_factor: f32,
        border: usize,
        pattern: &[[i8; 4]],
        points: &[Described],
        descriptors: &mut BinaryDescriptors,
    ) -> Result<(), String> {
        descriptors.reset(ORB_DESCRIPTOR_BYTES);
        if points.is_empty() {
            return Ok(());
        }
        let (shapes, mut blocks, mut dispatches) =
            self.prepare(gpu, image, levels, scale_factor, border)?;
        let level_table: Vec<u8> = shapes
            .iter()
            .flat_map(|&(_, _, stride, start, _)| {
                [(start + border * stride + border) as u32, stride as u32]
            })
            .flat_map(|v| v.to_le_bytes())
            .collect();
        self.kernel.write(gpu, LEVELS, &level_table)?;
        let mut keypoint_words = Vec::with_capacity(points.len() * 32);
        for p in points {
            let words = [
                p.level,
                p.x as u32,
                p.y as u32,
                p.cos.to_bits(),
                p.sin.to_bits(),
                0,
                0,
                0,
            ];
            keypoint_words.extend(words.iter().flat_map(|v| v.to_le_bytes()));
        }
        self.kernel.write(gpu, KEYPOINTS, &keypoint_words)?;
        let pattern_words: Vec<u8> = pattern
            .iter()
            .flat_map(|t| t.map(i32::from))
            .flat_map(|v| v.to_le_bytes())
            .collect();
        self.kernel.write(gpu, PATTERN, &pattern_words)?;
        let len = points.len() * WORDS * 4;
        self.kernel.reserve(gpu, DESCRIPTORS, len as u64)?;
        let mut block = vec![0u8; 48];
        block[..4].copy_from_slice(&(points.len() as u32).to_le_bytes());
        blocks.push(block);
        dispatches.push(Dispatch {
            entry: 2,
            groups: (points.len() * WORDS).div_ceil(64) as u32,
        });
        let read =
            self.kernel
                .run_blocks(gpu, STAGE, &blocks, &dispatches, &[(DESCRIPTORS, len)])?;
        for row in read[0].as_chunks::<ORB_DESCRIPTOR_BYTES>().0 {
            descriptors.push_bytes(row).map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    }

    /// Upright BRIEF descriptors of `keypoints` on the smoothed image, as
    /// [`Brief::compute`](eidos_features::Brief::compute) with `patch_size`:
    /// points closer than `patch_size / 2 + 1` to the border are dropped
    /// from `keypoints`.
    pub fn brief(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        patch_size: u32,
        keypoints: &mut Vec<KeyPoint>,
        descriptors: &mut BinaryDescriptors,
    ) -> Result<(), String> {
        if !(2..=255).contains(&patch_size) {
            return Err("BRIEF patch size must be in 2..=255".into());
        }
        let border = patch_size as usize / 2 + 1;
        run_by_image_border(keypoints, image.width(), image.height(), border);
        let points: Vec<Described> = keypoints
            .iter()
            .map(|k| Described {
                level: 0,
                x: k.x.round_ties_even() as i32,
                y: k.y.round_ties_even() as i32,
                cos: 1.0,
                sin: 0.0,
            })
            .collect();
        let pattern = orb_test_pattern(patch_size);
        self.describe(gpu, image, 1, 2.0, 3, &pattern, &points, descriptors)
    }

    /// ORB descriptors of given keypoints, as
    /// [`Orb::compute`](eidos_features::Orb::compute) with `config`: points
    /// within the edge threshold of the border (or off the image, or on a
    /// level too small to exist) are dropped, the rest grouped by octave
    /// (stably) and described at their level with their angle.
    pub fn orb_compute(
        &mut self,
        gpu: &GpuDevice,
        image: BorrowedLuma<'_>,
        config: OrbConfig,
        keypoints: &mut Vec<KeyPoint>,
        descriptors: &mut BinaryDescriptors,
    ) -> Result<(), String> {
        orb_validate(config).map_err(|e| format!("{e:?}"))?;
        if keypoints.iter().any(|k| k.octave < 0) {
            return Err("ORB keypoint octaves must not be negative".into());
        }
        let (width, height) = (image.width(), image.height());
        run_by_image_border(keypoints, width, height, config.edge_threshold as usize);
        let (w, h) = (width as f32, height as f32);
        keypoints.retain(|k| k.x >= 0.0 && k.y >= 0.0 && k.x < w && k.y < h);
        let levels = keypoints
            .iter()
            .map(|k| k.octave as usize + 1)
            .max()
            .unwrap_or(1);
        let mut grouped = Vec::with_capacity(keypoints.len());
        for level in 0..levels as i32 {
            grouped.extend(keypoints.iter().filter(|k| k.octave == level).copied());
        }
        *keypoints = grouped;
        // The level shapes and scales, as the pyramid computes them.
        let level_shape = |level: usize| {
            let scale = f64::from(config.scale_factor).powf(level as f64) as f32;
            let inv_scale = 1.0 / scale;
            (
                (width as f32 * inv_scale).round_ties_even() as usize,
                (height as f32 * inv_scale).round_ties_even() as usize,
                scale,
            )
        };
        keypoints.retain(|k| {
            let (lw, lh, _) = level_shape(k.octave as usize);
            lw > 0 && lh > 0
        });
        let points: Vec<Described> = keypoints
            .iter()
            .map(|k| {
                let (_, _, scale) = level_shape(k.octave as usize);
                let inv = 1.0 / scale;
                let angle = k.angle * (core::f64::consts::PI / 180.0) as f32;
                Described {
                    level: k.octave as u32,
                    x: (k.x * inv).round_ties_even() as i32,
                    y: (k.y * inv).round_ties_even() as i32,
                    cos: f64::from(angle).cos() as f32,
                    sin: f64::from(angle).sin() as f32,
                }
            })
            .collect();
        let pattern = orb_test_pattern(config.patch_size);
        let border = orb_pyramid_border(config);
        self.describe(
            gpu,
            image,
            levels,
            config.scale_factor,
            border,
            &pattern,
            &points,
            descriptors,
        )
    }
}
