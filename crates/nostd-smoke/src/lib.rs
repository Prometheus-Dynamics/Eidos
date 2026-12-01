//! A `no_std` library over the Eidos operation crates.
//!
//! It proves the crates build and run without `std`: built for bare-metal
//! targets (`thumbv7em-none-eabihf`, `aarch64-unknown-none`), and run as a
//! host test with every Eidos crate built without `std` (the harness links
//! std; the code under test takes the `no_std` paths: libm, spin locks,
//! compile-time SIMD selection). An application needs nothing beyond what
//! `no_std` + `alloc` always needs: a `#[global_allocator]` and a
//! `#[panic_handler]`.
//!
//! [`run`] builds a Styx `FrameLease` over a caller-provided buffer
//! (`BufferMemory` + `FramePool`), runs the op set on it, through the operation catalog
//! (instantiate by descriptor, apply) and directly, and digests every
//! output. A few ops also write their outputs into caller memory
//! (writable `BufferMemory` pools), which must match their owned outputs. The host test checks the digests against values recorded from
//! the `std` build, so the two builds agree byte for byte.
//!
//! The op set grows with the op crates' ports; today it covers the
//! foundations (frame access and allocation, the catalog with its
//! derives), sampling (grid, patch), masks (fixed, adaptive, Otsu and
//! hysteresis thresholds, morphology, hole fill, distance transform,
//! connected components), every one-frame filter op, the calibration
//! residuals, homography and Rodrigues rotation, the geometry ops (resize,
//! rotate, flip, crop, remap, affine and perspective warps), the color
//! conversions, adjustments and masks over packed RGBA, the motion
//! differences, backgrounds, heat map, trail, highlight and regions over
//! two frames, contour tracing, simplification, hulls and enclosing
//! circles, drawing (primitives, contours, component bounds, label and
//! heat maps, mask and frame overlays), the Bayer conversions, the color
//! histograms, stats and percentiles, and the scene-change score.
//!
//! Exact and within tolerance: every digest in the test's `EXPECTED` is
//! byte-identical between the builds. The ops whose output goes through
//! transcendental math ([`ops_filter::TOLERANT`], [`ops_color::TOLERANT`]
//! and the Rodrigues rotation) are not digested: [`run_tolerant`] returns
//! their outputs, and the test compares them with the std build's recorded
//! outputs (in `reference/`), exactly with std and within tolerance
//! without (one level per byte; a few ulp per `f64`), since libm may round
//! the last bit differently from the platform's math library.
#![cfg_attr(not(test), no_std)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::any::Any;
use core::ptr::NonNull;

use eidos_core::catalog::{CatalogOp, OpDescriptor, OpInputs, OpOutputs, OpParams, ParamValue};
use eidos_core::{
    BufferMemory, BufferSize, ColorRange, ColorSpace, EidosResult, FourCc, FrameEntry, FrameLease,
    FrameLeaseCompat as _, FramePool, Layouts, MaskFrame, MediaFormat, MemoryKind, PlaneLayout,
    Resolution,
};
use eidos_mask::{Components, LabelImage};

#[cfg(test)]
mod aruco_smoke;
#[cfg(test)]
mod minimal;
mod ops_calibration;
pub mod ops_color;
mod ops_contour;
mod ops_draw;
pub mod ops_filter;
mod ops_geometry;
pub mod ops_motion;

/// Width of the test frame.
pub const WIDTH: u32 = 64;
/// Height of the test frame.
pub const HEIGHT: u32 = 48;

/// The caller's buffer: a gradient with a bright square, in flash (a
/// `static`), as a firmware's frame would sit in its own memory.
static PIXELS: [u8; (WIDTH * HEIGHT) as usize] = {
    let mut pixels = [0u8; (WIDTH * HEIGHT) as usize];
    let mut i = 0;
    while i < pixels.len() {
        let x = i % WIDTH as usize;
        let y = i / WIDTH as usize;
        let square = x >= 20 && x < 36 && y >= 12 && y < 28;
        pixels[i] = if square {
            230
        } else {
            ((x * 3 + y * 2) % 200) as u8
        };
        i += 1;
    }
    pixels
};

/// Read-only `BufferMemory` over a `'static` byte slice (e.g. flash/ROM).
struct StaticBytes(&'static [u8]);

// SAFETY: `self.0` is a `'static` slice so its pointer is non-null, valid for `self.0.len()`
// bytes for the lifetime of the program, and never mutated (`cpu_writable` is `false`).
#[allow(unsafe_code)]
unsafe impl BufferMemory for StaticBytes {
    fn kind(&self) -> MemoryKind {
        MemoryKind::Host
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn cpu_ptr(&self) -> Option<NonNull<u8>> {
        NonNull::new(self.0.as_ptr().cast_mut())
    }
}

/// The test frame: R8 over a static buffer, read in place.
pub fn source_frame() -> FrameLease {
    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(WIDTH, HEIGHT).expect("non-zero size"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layout = PlaneLayout::new(0, WIDTH as usize, PIXELS.len());
    let layouts = Layouts::new(&[layout]).expect("single plane fits Layouts");
    let pool: FramePool<()> = FramePool::new(
        BufferSize::new(PIXELS.len(), 0),
        [Box::new(StaticBytes(&PIXELS)) as Box<dyn BufferMemory>],
    )
    .expect("static buffer fits pool");
    pool.acquire(FrameEntry::new(0, 1, format, layouts))
        .expect("single-slot pool acquire")
}

/// One output of the op set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Digest {
    /// What produced it (a catalog name, or `direct.*`).
    pub name: &'static str,
    /// FNV-1a over the output's visible bytes, row by row.
    pub hash: u64,
    /// Visible bytes hashed.
    pub bytes: usize,
}

/// FNV-1a over `frame`'s visible bytes, row by row.
pub fn digest(name: &'static str, frame: &FrameLease) -> EidosResult<Digest> {
    digest_frames(name, [frame])
}

/// FNV-1a over `frames`' visible bytes, frame by frame, row by row.
pub fn digest_frames<'a>(
    name: &'static str,
    frames: impl IntoIterator<Item = &'a FrameLease>,
) -> EidosResult<Digest> {
    Ok(digest_bytes(name, &frame_bytes(frames)?))
}

/// FNV-1a over `bytes`.
pub fn digest_bytes(name: &'static str, bytes: &[u8]) -> Digest {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    Digest {
        name,
        hash,
        bytes: bytes.len(),
    }
}

/// `frames`' visible bytes, frame by frame, plane by plane, row by row.
pub fn frame_bytes<'a>(frames: impl IntoIterator<Item = &'a FrameLease>) -> EidosResult<Vec<u8>> {
    let mut bytes = Vec::new();
    for frame in frames {
        for plane in 0..frame.planes().len() {
            for row in frame.visible_rows(plane)?.iter() {
                bytes.extend_from_slice(row.data());
            }
        }
    }
    Ok(bytes)
}

/// An output compared within tolerance: its op goes through transcendental
/// math, which libm (without std) may round differently from std in the
/// last bit.
#[derive(Clone, Debug, PartialEq)]
pub enum Approx {
    /// Frame bytes, within one level each.
    Bytes(&'static str, Vec<u8>),
    /// Values, within a few ulp each.
    F64(&'static str, Vec<f64>),
}

impl Approx {
    /// What produced it.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Bytes(name, _) | Self::F64(name, _) => name,
        }
    }
}

/// Runs the ops whose outputs are compared within tolerance and returns
/// those outputs. ([`run`] runs them too, for the bare-metal image, but
/// leaves them out of its digests.)
pub fn run_tolerant() -> EidosResult<Vec<Approx>> {
    let src = source_frame();
    let mut approx = Vec::new();
    ops_filter::run(&src, &mut Vec::new(), &mut approx)?;
    ops_calibration::run(&mut Vec::new(), &mut approx)?;
    ops_color::run(&mut Vec::new(), &mut approx)?;
    ops_motion::run(&src, &mut Vec::new(), &mut approx)?;
    Ok(approx)
}

/// The catalog descriptor named `name` among `catalog`.
fn find(catalog: &'static [OpDescriptor], name: &str) -> Option<&'static OpDescriptor> {
    catalog.iter().find(|descriptor| descriptor.name == name)
}

/// Builds `descriptor` with its defaults, then with `params` over them,
/// and applies it to `inputs`, writing one frame.
fn apply_frame_op(
    descriptor: &OpDescriptor,
    params: &[(usize, ParamValue)],
    inputs: &[Option<&dyn Any>],
) -> EidosResult<FrameLease> {
    let mut values: Vec<ParamValue> = descriptor.params.iter().map(|spec| spec.default).collect();
    for &(index, value) in params {
        values[index] = value;
    }
    let mut op: Box<dyn CatalogOp> = (descriptor.instantiate)(&values)?;
    let mut out = eidos_frame::allocate(FourCc::R8, 1, 1)?;
    {
        let mut outputs: [&mut dyn Any; 1] = [&mut out];
        op.apply(&OpInputs::new(inputs), &mut OpOutputs::new(&mut outputs))?;
    }
    Ok(out)
}

/// Builds `descriptor` with its defaults and applies it to `inputs`,
/// writing one mask.
fn apply_mask_op(descriptor: &OpDescriptor, inputs: &[Option<&dyn Any>]) -> EidosResult<MaskFrame> {
    let values: Vec<ParamValue> = descriptor.params.iter().map(|spec| spec.default).collect();
    let mut op: Box<dyn CatalogOp> = (descriptor.instantiate)(&values)?;
    let mut out = eidos_frame::allocate_mask(1, 1)?;
    {
        let mut outputs: [&mut dyn Any; 1] = [&mut out];
        op.apply(&OpInputs::new(inputs), &mut OpOutputs::new(&mut outputs))?;
    }
    Ok(out)
}

/// FNV-1a over `words`, each little-endian.
fn digest_words(name: &'static str, words: impl Iterator<Item = u32>) -> Digest {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut bytes = 0usize;
    for word in words {
        for byte in word.to_le_bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        bytes += 4;
    }
    Digest { name, hash, bytes }
}

/// A config with the catalog derives, declared in this `no_std` crate, so
/// the derives' generated code is checked here too.
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
#[params(default)]
pub struct SmokeParams {
    /// A count.
    #[param(default = 3, range(1, 9))]
    pub count: u32,
    /// A gain.
    #[param(default = 0.5)]
    pub gain: f32,
    /// A mode.
    #[param(default = SmokeMode::Second)]
    pub mode: SmokeMode,
}

/// The modes of [`SmokeParams`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum SmokeMode {
    First,
    Second,
}

/// An owned R8 copy of `src` (eidos-frame's allocation).
fn owned_copy(src: &FrameLease) -> EidosResult<FrameLease> {
    let mut copy = eidos_frame::allocate(FourCc::R8, WIDTH, HEIGHT)?;
    let src_rows = src.visible_rows(0)?;
    let rows: Vec<&[u8]> = src_rows.iter().map(|row| row.data()).collect();
    copy.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        row.data().copy_from_slice(rows[y]);
    });
    Ok(copy)
}

/// An owned `fourcc` frame of the test size with `channels` bytes per
/// pixel, byte `c` of pixel `(x, y)` set to `pixel(x, y, c)`.
pub(crate) fn owned_frame(
    fourcc: FourCc,
    channels: usize,
    pixel: impl Fn(usize, usize, usize) -> u8,
) -> EidosResult<FrameLease> {
    let mut frame = eidos_frame::allocate(fourcc, WIDTH, HEIGHT)?;
    frame.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        for (i, byte) in row.data().iter_mut().enumerate() {
            *byte = pixel(i / channels, y, i % channels);
        }
    });
    Ok(frame)
}

/// The test pattern's value at `(x, y)`, zero outside the frame.
pub(crate) fn pattern(x: usize, y: usize) -> u8 {
    if x < WIDTH as usize && y < HEIGHT as usize {
        PIXELS[y * WIDTH as usize + x]
    } else {
        0
    }
}

/// Runs the op set and digests every output.
pub fn run() -> EidosResult<Vec<Digest>> {
    let src = source_frame();
    let mut digests = Vec::new();
    digests.push(digest("direct.source", &src)?);

    // The derives, without std.
    let params = SmokeParams::default();
    assert_eq!(SmokeParams::PARAMS.len(), 3);
    assert_eq!(params.mode, SmokeMode::Second);

    // eidos-frame: an owned copy of the region frame.
    let copy = owned_copy(&src)?;
    digests.push(digest("direct.frame_copy", &copy)?);

    // eidos-sampling through the catalog.
    let sampling = eidos_sampling::catalog::operations();
    let frame_input: [Option<&dyn Any>; 1] = [Some(&src)];
    if let Some(grid) = find(sampling, "sampling.grid") {
        // origin, step: a 10 x 8 grid of bilinear samples off the centres.
        let params = [
            (0, ParamValue::Float(1.25)),
            (1, ParamValue::Float(0.75)),
            (2, ParamValue::Float(6.3)),
            (3, ParamValue::Float(5.9)),
            (4, ParamValue::Int(10)),
            (5, ParamValue::Int(8)),
        ];
        let out = apply_frame_op(grid, &params, &frame_input)?;
        digests.push(digest("sampling.grid", &out)?);
    }
    if let Some(patch) = find(sampling, "sampling.patch") {
        // Over the top-left corner, so the border rule shows.
        let params = [(0, ParamValue::Int(-5)), (1, ParamValue::Int(-3))];
        let out = apply_frame_op(patch, &params, &frame_input)?;
        digests.push(digest("sampling.patch", &out)?);
    }

    // eidos-mask through the catalog, with each op's defaults, reading the
    // region frame in place (Styx tells its memory from the owned outputs').
    let mask_ops = eidos_mask::catalog::operations();
    let mut threshold = None;
    for name in [
        "mask.threshold",
        "mask.adaptive_mean_threshold",
        "mask.otsu_threshold",
        "mask.hysteresis_threshold",
    ] {
        if let Some(descriptor) = find(mask_ops, name) {
            let out = apply_mask_op(descriptor, &frame_input)?;
            digests.push(digest(descriptor.name, out.as_frame())?);
            if threshold.is_none() {
                threshold = Some(out);
            }
        }
    }
    if let Some(mask) = threshold {
        let mask_input: [Option<&dyn Any>; 1] = [Some(&mask)];
        for name in [
            "mask.morphology",
            "mask.hole_fill",
            "mask.distance_transform",
        ] {
            if let Some(descriptor) = find(mask_ops, name) {
                let out = apply_mask_op(descriptor, &mask_input)?;
                digests.push(digest(descriptor.name, out.as_frame())?);
            }
        }
        if let Some(descriptor) = find(mask_ops, "mask.connected_components") {
            let values: Vec<ParamValue> =
                descriptor.params.iter().map(|spec| spec.default).collect();
            let mut op: Box<dyn CatalogOp> = (descriptor.instantiate)(&values)?;
            let mut components = Components::default();
            let mut labels = LabelImage::default();
            {
                let mut outputs: [&mut dyn Any; 2] = [&mut components, &mut labels];
                op.apply(
                    &OpInputs::new(&mask_input),
                    &mut OpOutputs::new(&mut outputs),
                )?;
            }
            digests.push(digest_words(
                "mask.connected_components",
                components
                    .items
                    .iter()
                    .flat_map(|c| [c.label, c.area, c.min_x, c.min_y, c.max_x, c.max_y]),
            ));
            digests.push(digest_words(
                "mask.component_labels",
                labels.labels.iter().copied(),
            ));
        }
    }

    // eidos-filter and eidos-calibration (the tolerant outputs are
    // `run_tolerant`'s), and the rest, all reading the region frame in
    // place.
    ops_filter::run(&src, &mut digests, &mut Vec::new())?;
    ops_calibration::run(&mut digests, &mut Vec::new())?;
    ops_geometry::run(&src, &mut digests)?;
    ops_color::run(&mut digests, &mut Vec::new())?;
    ops_motion::run(&src, &mut digests, &mut Vec::new())?;
    ops_contour::run(&src, &mut digests)?;
    ops_draw::run(&src, &mut digests)?;
    run_into_caller_memory(&src, &mut digests)?;
    Ok(digests)
}

/// Writable `BufferMemory` over a caller-owned raw byte buffer.
///
/// The caller must guarantee the buffer outlives the `FramePool` and every
/// `FrameLease` acquired from it, and that nothing else accesses the bytes
/// while any lease exists.
struct RawMutBytes {
    ptr: NonNull<u8>,
    len: usize,
}

// SAFETY: the caller guarantees exclusive access to `[ptr, ptr + len)` for the
// lifetime of this value, and it is not tied to any thread.
#[allow(unsafe_code)]
unsafe impl Send for RawMutBytes {}

// SAFETY: `&RawMutBytes` only exposes the pointer; reads and writes through it
// are serialized by `FramePool`'s sole-owner rules.
#[allow(unsafe_code)]
unsafe impl Sync for RawMutBytes {}

// SAFETY: the caller guarantees `ptr` points to `len` valid, writable bytes
// that stay at that address until this value is dropped, with no external
// concurrent access while the pool holds it.
#[allow(unsafe_code)]
unsafe impl BufferMemory for RawMutBytes {
    fn kind(&self) -> MemoryKind {
        MemoryKind::Host
    }

    fn len(&self) -> usize {
        self.len
    }

    fn cpu_ptr(&self) -> Option<NonNull<u8>> {
        Some(self.ptr)
    }

    fn cpu_writable(&self) -> bool {
        true
    }
}

/// Ops whose outputs are frames over caller memory (writable `BufferMemory`
/// pools): the op writes the caller's buffer in place, reading the static
/// source directly. The digests must equal the owned outputs'.
fn run_into_caller_memory(src: &FrameLease, digests: &mut Vec<Digest>) -> EidosResult<()> {
    let size = (WIDTH * HEIGHT) as usize;
    let mut memory = alloc::vec![0u8; 2 * size];
    let (blurred, mask) = memory.split_at_mut(size);
    let format = MediaFormat::with_defaults(
        FourCc::R8,
        Resolution::new(WIDTH, HEIGHT).expect("non-zero size"),
    );
    let layouts = Layouts::new(&[PlaneLayout::new(0, WIDTH as usize, size)])
        .expect("single plane fits Layouts");
    {
        let frame_input: [Option<&dyn Any>; 1] = [Some(src)];
        let blurred_ptr = NonNull::new(blurred.as_mut_ptr()).expect("non-null slice");
        let mask_ptr = NonNull::new(mask.as_mut_ptr()).expect("non-null slice");
        // `blurred` and `mask` outlive the pools and frames over them (dropped
        // at the end of this block) and nothing else reads or writes them
        // meanwhile (`memory` is borrowed mutably until then).
        let blurred_pool: FramePool<()> = FramePool::new(
            BufferSize::new(size, 0),
            [Box::new(RawMutBytes {
                ptr: blurred_ptr,
                len: blurred.len(),
            }) as Box<dyn BufferMemory>],
        )?;
        let mask_pool: FramePool<()> = FramePool::new(
            BufferSize::new(size, 0),
            [Box::new(RawMutBytes {
                ptr: mask_ptr,
                len: mask.len(),
            }) as Box<dyn BufferMemory>],
        )?;
        if let Some(blur) = find(eidos_filter::catalog::operations(), "filter.gaussian_blur") {
            let values: Vec<ParamValue> = blur.params.iter().map(|spec| spec.default).collect();
            let mut op: Box<dyn CatalogOp> = (blur.instantiate)(&values)?;
            let mut out = blurred_pool.acquire(FrameEntry::new(0, 0, format, layouts))?;
            {
                let mut outputs: [&mut dyn Any; 1] = [&mut out];
                op.apply(
                    &OpInputs::new(&frame_input),
                    &mut OpOutputs::new(&mut outputs),
                )?;
            }
            // Still the caller's memory: the op kept the frame it was given.
            assert!(out.is_of(&blurred_pool));
            assert_eq!(out.memory().cpu_ptr(), Some(blurred_ptr));
        }
        if let Some(threshold) = find(eidos_mask::catalog::operations(), "mask.threshold") {
            let values: Vec<ParamValue> =
                threshold.params.iter().map(|spec| spec.default).collect();
            let mut op: Box<dyn CatalogOp> = (threshold.instantiate)(&values)?;
            let mut out = MaskFrame::try_from_frame(
                mask_pool.acquire(FrameEntry::new(0, 0, format, layouts))?,
            )?;
            {
                let mut outputs: [&mut dyn Any; 1] = [&mut out];
                op.apply(
                    &OpInputs::new(&frame_input),
                    &mut OpOutputs::new(&mut outputs),
                )?;
            }
            assert!(out.as_frame().is_of(&mask_pool));
            assert_eq!(out.as_frame().memory().cpu_ptr(), Some(mask_ptr));
        }
    }
    let (blurred, mask) = memory.split_at(size);
    digests.push(digest_bytes("region.filter.gaussian_blur", blurred));
    digests.push(digest_bytes("region.mask.threshold", mask));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Recorded from the `std` build (`cargo test -p eidos-nostd-smoke
    /// --features std`); the `no_std` build must give the same bytes.
    const EXPECTED: &[(&str, u64, usize)] = &[
        ("direct.source", 0xe32b_0086_7e1b_8665, 3072),
        ("direct.frame_copy", 0xe32b_0086_7e1b_8665, 3072),
        ("sampling.grid", 0x3365_e5ff_7b44_4e30, 80),
        ("sampling.patch", 0x13b3_744c_2cf2_5abd, 1024),
        ("filter.gaussian_blur", 0x92df_de68_f1a6_69d6, 3072),
        ("filter.box_blur", 0x603a_8884_ee04_f72d, 3072),
        ("filter.median_blur", 0x2ac8_6bab_b80a_92b7, 3072),
        ("filter.fast_guided", 0xaf64_14c3_b241_3a82, 3072),
        ("filter.local", 0x2ac8_6bab_b80a_92b7, 3072),
        ("filter.speckle_denoise", 0x0e96_58f4_6c3a_8515, 3072),
        (
            "filter.difference_of_gaussians",
            0x236b_119e_649b_1e3e,
            3072,
        ),
        ("filter.convolve", 0xc4dd_6bee_df07_f434, 3072),
        ("filter.equalize_histogram", 0xc6d0_34b6_3572_1d79, 3072),
        ("filter.contrast_stretch", 0xa70a_c566_912a_a96a, 3072),
        ("filter.min_max_normalize", 0xd28d_2357_02b5_48c9, 3072),
        (
            "filter.tile_percentile_stretch",
            0x5be3_055f_1d73_38e2,
            3072,
        ),
        (
            "filter.tile_mean_stddev_normalize",
            0x3c51_1e21_f8c4_cecd,
            3072,
        ),
        (
            "filter.tile_mean_stddev_normalize_fixed",
            0x3c51_1e21_f8c4_cecd,
            3072,
        ),
        (
            "filter.integral_mean_stddev_normalize",
            0xcaa6_3b42_ba5e_74b8,
            3072,
        ),
        (
            "filter.row_ring_mean_stddev_normalize",
            0xcaa6_3b42_ba5e_74b8,
            3072,
        ),
        ("filter.tile_gain_map", 0xeed2_502a_12f5_d7d9, 3072),
        ("filter.clahe", 0xa2b7_1a19_555a_8396, 3072),
        ("filter.clahe64", 0xf4af_c810_116d_834e, 3072),
        ("filter.unsharp_mask", 0xe19d_1499_ce27_4bf3, 3072),
        ("filter.high_boost", 0xaa2c_4a62_a1de_0eda, 3072),
        ("filter.sobel", 0xab70_0289_2fba_9c3f, 3072),
        ("filter.edges", 0xab70_0289_2fba_9c3f, 3072),
        ("filter.canny", 0x66da_19d1_1ddd_3409, 3072),
        ("filter.laplacian_of_gaussian", 0x17d2_b63e_3aee_c2b3, 3072),
        ("filter.pyramid", 0xd64f_fe78_e3a1_109d, 4032),
        (
            "calibration.reprojection_residuals",
            0x44ff_f733_4d57_4715,
            200,
        ),
        ("direct.estimate_homography", 0x0f89_cd15_89fe_1436, 72),
        ("geometry.resize.linear_down", 0x50eb_0519_520d_6dec, 1073),
        ("geometry.resize.linear_up", 0x7fa9_b9cf_02d7_e0fa, 6370),
        ("geometry.resize.nearest", 0x3315_5e3e_7655_8bd9, 1550),
        ("geometry.rotate", 0xc6a5_fb55_99d0_0e45, 3072),
        ("geometry.flip", 0x1d65_fffd_1abf_c515, 3072),
        ("geometry.crop", 0x0216_3a96_c50c_3f72, 540),
        ("geometry.remap", 0x6e86_6711_90ab_1ad2, 1200),
        ("geometry.warp.affine", 0x517b_ece6_820b_a0c0, 2352),
        ("geometry.warp.perspective", 0x0599_2328_b67d_4c5f, 2352),
        ("contour.find", 0xedc0_1f4c_5a6c_ca84, 1868),
        ("contour.find.suzuki_abe_simple", 0xd75b_3155_53f3_2972, 620),
        ("contour.component_boundaries", 0xedc0_1f4c_5a6c_ca84, 1868),
        ("contour.simplify", 0x67fa_e7da_c69f_d4d5, 540),
        ("contour.convex_hull", 0xa2b0_db39_990e_fe31, 92),
        ("contour.enclosing_circle", 0x3d25_b5ec_258b_c270, 24),
        ("draw.primitives.rgba", 0xb0fa_2b4e_07e6_91c2, 12288),
        ("draw.primitives.luma", 0xcbed_327e_7cd9_2cde, 3072),
        ("draw.contours", 0x255a_6ecb_6b26_470f, 12288),
        ("draw.component_bounds", 0x5e82_c3d2_264d_66d5, 12288),
        ("draw.label_map", 0x8bfb_6682_4e33_670f, 12288),
        ("draw.heat_map", 0x5c26_aab4_2a1a_8b4a, 12288),
        ("draw.mask_overlay.replace", 0xed26_4e45_1609_52cf, 12288),
        (
            "draw.mask_overlay.source_over",
            0x2c44_1e3c_763c_4507,
            12288,
        ),
        ("draw.mask_overlay.additive", 0x8354_96b4_c306_b802, 12288),
        ("draw.frame_overlay.replace", 0x55e1_57bf_512b_3d2d, 12288),
        (
            "draw.frame_overlay.source_over",
            0x87a1_7e72_9432_ba19,
            12288,
        ),
        ("draw.frame_overlay.additive", 0x28ed_aeb8_86ae_0c1e, 12288),
        ("mask.threshold", 0x81ef_f847_2ed0_1aed, 3072),
        ("mask.adaptive_mean_threshold", 0x8d5a_0c78_2dd6_2793, 3072),
        ("mask.otsu_threshold", 0xcafc_06ac_1f6d_80d0, 3072),
        ("mask.hysteresis_threshold", 0xe991_037c_d1fb_4274, 3072),
        ("mask.morphology", 0x98c9_9a2b_8558_301d, 3072),
        ("mask.hole_fill", 0x81ef_f847_2ed0_1aed, 3072),
        ("mask.distance_transform", 0x0662_c0f1_1a72_2fa5, 3072),
        ("mask.connected_components", 0x4a8a_623c_9d3b_b477, 24),
        ("mask.component_labels", 0xf3b0_0f4c_d824_b7e5, 12288),
        ("geometry.resize.cubic_down", 0xd375_14e3_9344_345c, 1073),
        ("geometry.resize.cubic_up", 0x649c_71c3_3eea_46f8, 6370),
        ("geometry.warp.affine_cubic", 0x07bb_b24b_5208_f496, 2352),
        ("color.rgb_to_hls", 0x6693_c8de_2d2d_8141, 12288),
        ("color.hls_to_rgb", 0x85ad_6ea5_4362_4152, 12288),
        ("color.rgb_to_xyz", 0x3442_5ab6_2c6f_5bf3, 12288),
        ("color.xyz_to_rgb", 0x6a22_d973_d945_b2a2, 12288),
        ("color.yuv_to_rgb", 0x42fa_256f_071a_c55f, 9216),
        (
            "color.yuv_to_rgb.yuyv_709_full",
            0x70f5_ef40_e0bc_33d7,
            9216,
        ),
        ("color.to_luma", 0xd7c4_040a_4855_da7b, 3072),
        ("color.rgb_to_hsv", 0x1e70_1525_bcb5_34e4, 12288),
        ("color.hsv_to_rgb", 0x6b10_c388_40c3_7ff8, 12288),
        ("color.rgb_to_ycbcr", 0x700b_bc7b_89da_5ba2, 12288),
        ("color.ycbcr_to_rgb", 0xa2ba_444a_29d4_66d6, 12288),
        ("color.convert", 0x1e70_1525_bcb5_34e4, 12288),
        ("color.channel_swap", 0xe10e_41fd_6e4f_8815, 9216),
        ("color.swap_red_blue", 0x39bb_f6f0_c927_6c75, 12288),
        ("color.adjust", 0x9fe7_78c3_0cb6_7d75, 12288),
        ("color.alpha_premultiply", 0xeb7d_ecc4_a2df_5cd3, 12288),
        ("color.alpha_unpremultiply", 0xbfec_418e_50ca_2ccf, 12288),
        ("color.mask", 0x9ebd_73dc_2676_7f25, 3072),
        ("color.histogram", 0xf6d7_264f_3453_849b, 4104),
        ("color.joint_histogram", 0x774a_0846_2280_458f, 4112),
        ("color.stats", 0x3c08_6628_b710_0f4f, 88),
        ("color.stats.masked", 0x48ad_1d44_1461_1030, 88),
        ("color.percentiles", 0x7b91_a3a9_3a6c_f768, 16),
        ("color.bayer_to_luma", 0xdbaf_5dc6_a5ea_eccd, 3072),
        ("color.bayer_demosaic.bilinear", 0x28ef_dae1_8d5a_e9bd, 9216),
        (
            "color.bayer_demosaic.green_smoothed",
            0xe8c2_7f61_332d_bc6c,
            9216,
        ),
        ("color.mask_apply", 0x9fe7_78c3_0cb6_7d75, 12288),
        ("color.merge_masks", 0x9ebd_73dc_2676_7f25, 3072),
        ("motion.frame_difference", 0x31cc_a896_5166_5be8, 3072),
        ("motion.threshold_difference", 0xf816_df15_6320_d593, 3072),
        ("motion.absolute_difference", 0xb5f3_22f6_ba63_567f, 3072),
        ("motion.scene_change", 0x6bab_b5c1_a027_f0c6, 53),
        (
            "motion.running_average_background",
            0x73f2_552d_97b9_525a,
            3072,
        ),
        (
            "motion.running_variance_background",
            0x6078_eca5_4237_b92c,
            3072,
        ),
        ("motion.heat_map_fade", 0xe457_c842_1488_cf13, 3072),
        ("motion.trail", 0xeafd_0d2e_5842_f485, 3072),
        ("motion.highlight", 0xb4f1_a567_bbbd_5125, 12288),
        ("motion.regions", 0x2628_6417_4475_3cb1, 408),
        ("region.filter.gaussian_blur", 0x92df_de68_f1a6_69d6, 3072),
        ("region.mask.threshold", 0x81ef_f847_2ed0_1aed, 3072),
    ];

    #[test]
    #[allow(clippy::print_stdout, reason = "the digests, to record new outputs")]
    fn op_set_matches_the_std_build() {
        let digests = run().expect("op set runs");
        assert_eq!(digests.len(), EXPECTED.len(), "{digests:?}");
        for digest in &digests {
            std::println!("{:<24} {:#018x} {}", digest.name, digest.hash, digest.bytes);
        }
        for &(name, hash, bytes) in EXPECTED {
            let digest = digests
                .iter()
                .find(|digest| digest.name == name)
                .unwrap_or_else(|| panic!("no output {name}"));
            assert_eq!((digest.hash, digest.bytes), (hash, bytes), "{name}");
        }
    }

    /// The std build's outputs of the tolerant ops: `reference/<name>.bin`
    /// for frames (written by `record_tolerant_references`), the values
    /// here for `f64`s.
    fn reference_bytes(name: &str) -> Option<&'static [u8]> {
        Some(match name {
            "filter.gamma" => include_bytes!("../reference/filter.gamma.bin"),
            "filter.log_intensity" => include_bytes!("../reference/filter.log_intensity.bin"),
            "filter.bilateral" => include_bytes!("../reference/filter.bilateral.bin"),
            "filter.recursive_gaussian" => {
                include_bytes!("../reference/filter.recursive_gaussian.bin")
            }
            "filter.gradient" => include_bytes!("../reference/filter.gradient.bin"),
            "filter.non_max_suppression" => {
                include_bytes!("../reference/filter.non_max_suppression.bin")
            }
            "color.rgb_to_lab" => include_bytes!("../reference/color.rgb_to_lab.bin"),
            "color.lab_to_rgb" => include_bytes!("../reference/color.lab_to_rgb.bin"),
            "color.rgb_to_luv" => include_bytes!("../reference/color.rgb_to_luv.bin"),
            "color.luv_to_rgb" => include_bytes!("../reference/color.luv_to_rgb.bin"),
            _ => return None,
        })
    }

    const REFERENCE_F64: &[(&str, &[f64])] = &[(
        "direct.rodrigues_to_matrix",
        &[
            0.9357548032779188,
            -0.3029327134026371,
            -0.18054007669439776,
            0.28316496056507373,
            0.9505806179060914,
            -0.12733457491763028,
            0.21019170595074288,
            0.06803131640494002,
            0.9752903089530457,
        ],
    )];

    /// Bytes a no_std output may differ from std's by (one quantization
    /// level), and `f64` ulps relative to the value's magnitude.
    const BYTE_TOLERANCE: u8 = 1;
    const F64_ULPS: f64 = 4.0;

    #[test]
    #[allow(clippy::print_stdout, reason = "how far no_std is from std")]
    fn tolerant_outputs_match_the_std_build() {
        let approx = run_tolerant().expect("tolerant op set runs");
        let exact = cfg!(feature = "std");
        for output in &approx {
            match output {
                Approx::Bytes(name, bytes) => {
                    let reference =
                        reference_bytes(name).unwrap_or_else(|| panic!("no reference for {name}"));
                    assert_eq!(bytes.len(), reference.len(), "{name}");
                    let differing = bytes.iter().zip(reference).filter(|(a, b)| a != b).count();
                    let worst = bytes
                        .iter()
                        .zip(reference)
                        .map(|(a, b)| a.abs_diff(*b))
                        .max()
                        .unwrap_or(0);
                    std::println!("{name:<28} {differing} bytes differ, by at most {worst}");
                    if exact {
                        assert_eq!(bytes.as_slice(), reference, "{name}: std must be exact");
                    } else {
                        assert!(worst <= BYTE_TOLERANCE, "{name}: off by {worst}");
                    }
                }
                Approx::F64(name, values) => {
                    let reference = REFERENCE_F64
                        .iter()
                        .find(|(n, _)| n == name)
                        .unwrap_or_else(|| panic!("no reference for {name}"))
                        .1;
                    std::println!("{name:<28} {values:?}");
                    assert_eq!(values.len(), reference.len(), "{name}");
                    for (value, reference) in values.iter().zip(reference) {
                        if exact {
                            assert_eq!(value.to_bits(), reference.to_bits(), "{name}");
                        } else {
                            let bound = F64_ULPS * f64::EPSILON * reference.abs().max(1.0);
                            assert!(
                                (value - reference).abs() <= bound,
                                "{name}: {value} vs {reference}"
                            );
                        }
                    }
                }
            }
        }
        let names: Vec<&str> = approx.iter().map(Approx::name).collect();
        for name in ops_filter::TOLERANT.iter().chain(ops_color::TOLERANT) {
            assert!(names.contains(name), "{name} did not run");
        }
    }

    /// Writes `reference/` from the std build:
    /// `cargo test -p eidos-nostd-smoke --features std -- --ignored record`.
    #[test]
    #[ignore = "records the std build's outputs"]
    #[cfg(feature = "std")]
    #[allow(clippy::print_stdout, reason = "the f64 references, to paste")]
    fn record_tolerant_references() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("reference");
        std::fs::create_dir_all(&dir).expect("reference dir");
        for output in run_tolerant().expect("tolerant op set runs") {
            match output {
                Approx::Bytes(name, bytes) => {
                    std::fs::write(dir.join(std::format!("{name}.bin")), bytes).expect("write");
                }
                Approx::F64(name, values) => std::println!("(\"{name}\", &{values:?}),"),
            }
        }
    }

    #[test]
    fn caller_memory_outputs_match_owned_outputs() {
        let digests = run().expect("op set runs");
        let hash = |name: &str| {
            digests
                .iter()
                .find(|digest| digest.name == name)
                .map(|digest| (digest.hash, digest.bytes))
                .unwrap_or_else(|| panic!("no output {name}"))
        };
        assert_eq!(
            hash("region.filter.gaussian_blur"),
            hash("filter.gaussian_blur")
        );
        assert_eq!(hash("region.mask.threshold"), hash("mask.threshold"));
    }

    #[test]
    fn region_frame_reads_in_place() {
        let frame = source_frame();
        let rows = frame.visible_rows(0).unwrap();
        let first = rows.iter().next().unwrap();
        assert_eq!(first.data().as_ptr(), PIXELS.as_ptr());
    }

    #[test]
    fn minimal_direct_pipeline_runs() {
        let edge_buf: &'static mut [u8] =
            Box::leak(vec![0u8; minimal::FRAME_BYTES].into_boxed_slice());
        let mask_buf: &'static mut [u8] =
            Box::leak(vec![0u8; minimal::FRAME_BYTES].into_boxed_slice());
        let summary = minimal::run_direct(edge_buf, mask_buf).expect("minimal direct pipeline");
        assert!(
            summary.otsu_level > 60 && summary.otsu_level < 220,
            "unexpected Otsu level: {}",
            summary.otsu_level
        );
        assert!(
            summary.keypoint_count >= 4,
            "expected corners on nested squares, got {}",
            summary.keypoint_count
        );
        assert_ne!(summary.rgb565_hash, 0);
        // Second run on fresh buffers must be byte-identical.
        let edge_buf2: &'static mut [u8] =
            Box::leak(vec![0u8; minimal::FRAME_BYTES].into_boxed_slice());
        let mask_buf2: &'static mut [u8] =
            Box::leak(vec![0u8; minimal::FRAME_BYTES].into_boxed_slice());
        let summary2 = minimal::run_direct(edge_buf2, mask_buf2).expect("second run");
        assert_eq!(summary, summary2);
    }

    #[test]
    fn adaptive_mean_and_canny_fit_mcu_ram_at_160x160() {
        let pixels: Vec<u8> = (0..160 * 160)
            .map(|i| {
                let (x, y) = (i % 160, i / 160);
                if (30..130).contains(&x) && (30..130).contains(&y) {
                    220
                } else {
                    40
                }
            })
            .collect();
        let src = eidos_frame::from_bytes(FourCc::R8, 160, 160, &pixels).expect("160x160 src");

        let mut mask = eidos_frame::allocate_mask(160, 160).expect("mask");
        let mut adaptive =
            eidos_mask::AdaptiveMeanThreshold::new(eidos_mask::AdaptiveThresholdConfig {
                radius: 3,
                offset: 7,
            });
        adaptive
            .apply(eidos_mask::ThresholdArgs {
                src: (&src).into(),
                dst: &mut mask,
            })
            .expect("adaptive mean");
        let (_adaptive_live, adaptive_cap) = adaptive.scratch_bytes();
        // O(W) column sums + small row ring: well under 16 KiB at 160x160.
        assert!(
            adaptive_cap <= 16 * 1024,
            "unexpected adaptive scratch capacity: {adaptive_cap} B"
        );

        let mut edges = eidos_core::EdgeFrame::try_from_frame(
            eidos_frame::allocate(FourCc::R8, 160, 160).expect("edges"),
        )
        .expect("edge frame");
        let mut canny = eidos_filter::Canny::new(eidos_filter::CannyConfig::new(50.0, 150.0));
        canny
            .apply(eidos_filter::EdgeArgs {
                src: (&src).into(),
                dst: &mut edges,
            })
            .expect("canny");
        let canny_cap = canny.scratch_capacity_bytes();
        // (162*162) state map + 3-row i16 rings + stack: well under 48 KiB at 160x160.
        assert!(
            canny_cap <= 48 * 1024,
            "unexpected canny scratch capacity: {canny_cap} B"
        );
    }

    #[test]
    fn motion_ccl_and_contours_fit_mcu_ram_at_160x160() {
        // Two 160x160 frames with 4 moving blobs so motion -> CCL -> contours
        // exercise realistic blob/contour counts.
        let mut prev_px = vec![32u8; 160 * 160];
        let mut curr_px = vec![32u8; 160 * 160];
        for (bx, by) in [(20usize, 20usize), (90, 25), (30, 95), (105, 100)] {
            for dy in 0..24 {
                for dx in 0..24 {
                    prev_px[(by + dy) * 160 + (bx + dx)] = 220;
                    curr_px[(by + dy + 8) * 160 + (bx + dx + 8)] = 220;
                }
            }
        }
        let prev = eidos_frame::from_bytes(FourCc::R8, 160, 160, &prev_px).expect("prev");
        let curr = eidos_frame::from_bytes(FourCc::R8, 160, 160, &curr_px).expect("curr");
        let mut motion_mask = eidos_core::MotionMask::try_from_frame(
            eidos_frame::allocate(FourCc::R8, 160, 160).expect("motion"),
        )
        .expect("motion mask");

        let mut diff = eidos_motion::FrameDifference::new(eidos_motion::FrameDifferenceConfig {
            threshold: 20,
            ..eidos_motion::FrameDifferenceConfig::default()
        });
        diff.apply(eidos_motion::FrameDifferenceArgs {
            prev: (&prev).into(),
            current: (&curr).into(),
            dst: &mut motion_mask,
        })
        .expect("frame diff");

        let mask = MaskFrame::try_from_frame(motion_mask.into_frame()).expect("mask");

        let mut ccl = eidos_mask::ConnectedComponents::new();
        let blobs = ccl
            .apply_without_label_image(eidos_mask::ConnectedComponentsArgs { mask: &mask })
            .expect("ccl without labels");
        // Each shifted 24x24 square produces 2 disjoint L-shaped diff blobs
        // (leading + trailing edges) -> 8 components total.
        assert_eq!(blobs.items.len(), 8);
        let ccl_no_labels = ccl.scratch_capacity_bytes();
        assert_eq!(ccl.label_capacity_bytes(), 0);
        assert!(
            ccl_no_labels <= 16 * 1024,
            "unexpected CCL (no label image) scratch: {ccl_no_labels} B"
        );

        let mut finder_ext =
            eidos_contour::ContourFinder::new(eidos_contour::ContourFinderConfig {
                external_only: true,
                ..eidos_contour::ContourFinderConfig::default()
            });
        let contours_ext = finder_ext
            .apply(eidos_contour::ContourFinderArgs { mask: &mask })
            .expect("contours external");
        assert_eq!(contours_ext.items.len(), 8);
        let contours_ext_cap = finder_ext.scratch_capacity_bytes();
        assert!(
            contours_ext_cap <= 64 * 1024,
            "unexpected external ContourFinder scratch: {contours_ext_cap} B"
        );
    }

    #[test]
    fn nostd_aruco_and_tracked_tag_detector_decode_synthetic_tags() {
        let summary = super::aruco_smoke::run_aruco_smoke().expect("aruco smoke");
        assert_eq!(summary.aruco_id, Some(7));
        assert_eq!(summary.tracked_full_id, Some(3));
        assert_eq!(summary.tracked_roi_id, Some(3));
        assert!(
            summary.frame1_was_tracked,
            "expected frame 1 to take tracked ROI pass, got {summary:?}"
        );
        assert_eq!(summary.frame2_relock_hits, 1);
        assert_eq!(summary.frame2_level_pixels, 0);
        #[cfg(feature = "aruco-pose")]
        assert!(
            summary.pose_z_mm.is_some_and(|z| (200..600).contains(&z)),
            "expected realistic tag z distance in mm, got {summary:?}"
        );
        #[cfg(feature = "aruco-pose-f32")]
        {
            assert!(
                summary
                    .pose_f32_z_mm
                    .is_some_and(|z| (200..600).contains(&z)),
                "expected realistic f32 tag z distance in mm, got {summary:?}"
            );
            assert!(
                summary
                    .pose_f32_axes
                    .is_some_and(|a| a.iter().all(|(x, y)| x.is_finite() && y.is_finite())),
                "expected finite projected f32 tag axes, got {summary:?}"
            );
        }
    }
}
