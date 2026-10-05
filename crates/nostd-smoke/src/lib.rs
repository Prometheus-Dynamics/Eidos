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
//! (`MemoryRegion`), runs the op set on it, through the operation catalog
//! (instantiate by descriptor, apply) and directly, and digests every
//! output. The host test checks the digests against values recorded from
//! the `std` build, so the two builds agree byte for byte.
//!
//! The op set grows with the op crates' ports; today it covers the
//! foundations: frame access and allocation, sampling (grid, patch) and
//! the catalog with its derives; every one-frame filter op; and the
//! calibration residuals, homography and Rodrigues rotation; and the
//! geometry ops (resize, rotate, flip, crop, remap, affine and perspective
//! warps); the color conversions, adjustments and masks over packed RGBA;
//! and the motion differences, backgrounds, heat map, trail, highlight and
//! regions over two frames.
//!
//! Exact and within tolerance: every digest in the test's `EXPECTED` is
//! byte-identical between the builds. The ops whose output goes through
//! transcendental math ([`ops_filter::TOLERANT`], [`ops_color::TOLERANT`]
//! and the Rodrigues rotation) are not digested: [`run_tolerant`] returns their outputs, and
//! the test compares them with the std build's recorded outputs (in
//! `reference/`), exactly with std and within tolerance without (one level
//! per byte; a few ulp per `f64`), since libm may round the last bit
//! differently from the platform's math library.
#![cfg_attr(not(test), no_std)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::any::Any;

use eidos_core::catalog::{CatalogOp, OpDescriptor, OpInputs, OpOutputs, OpParams, ParamValue};
use eidos_core::{
    ColorSpace, EidosResult, FourCc, FrameLease, FrameMeta, MediaFormat, PlaneLayout, Resolution,
};
use styx_core::buffer::MemoryRegion;

mod ops_calibration;
pub mod ops_color;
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

/// The test frame: R8 over a static buffer, read in place.
pub fn source_frame() -> FrameLease {
    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(WIDTH, HEIGHT).expect("non-zero size"),
        ColorSpace::Unknown,
    );
    let layout = PlaneLayout {
        offset: 0,
        len: PIXELS.len(),
        stride: WIDTH as usize,
    };
    FrameLease::from_region(
        FrameMeta::new(format, 1),
        core::iter::once(layout).collect(),
        MemoryRegion::from_static(&PIXELS),
    )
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
    let copy = owned_copy(&source_frame())?;
    let mut approx = Vec::new();
    ops_filter::run(&copy, &mut Vec::new(), &mut approx)?;
    ops_calibration::run(&mut Vec::new(), &mut approx)?;
    ops_color::run(&mut Vec::new(), &mut approx)?;
    ops_motion::run(&copy, &mut Vec::new(), &mut approx)?;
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
    let rows: Vec<&[u8]> = src.visible_rows(0)?.iter().map(|row| row.data()).collect();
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

    // eidos-filter and eidos-calibration (the tolerant outputs are
    // `run_tolerant`'s). The filters read the owned copy: Styx cannot tell
    // whether a region frame aliases an owned one (`AliasUnknown`), and
    // the filters that check source/destination aliasing refuse it.
    ops_filter::run(&copy, &mut digests, &mut Vec::new())?;
    ops_calibration::run(&mut digests, &mut Vec::new())?;
    ops_geometry::run(&copy, &mut digests)?;
    ops_color::run(&mut digests, &mut Vec::new())?;
    ops_motion::run(&copy, &mut digests, &mut Vec::new())?;
    Ok(digests)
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
        ("filter.clahe", 0x430f_7596_48a7_9270, 3072),
        ("filter.clahe64", 0x0b61_a144_31f9_61be, 3072),
        ("filter.unsharp_mask", 0xe19d_1499_ce27_4bf3, 3072),
        ("filter.high_boost", 0xaa2c_4a62_a1de_0eda, 3072),
        ("filter.sobel", 0xab70_0289_2fba_9c3f, 3072),
        ("filter.edges", 0xab70_0289_2fba_9c3f, 3072),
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
        ("color.mask_apply", 0x9fe7_78c3_0cb6_7d75, 12288),
        ("color.merge_masks", 0x9ebd_73dc_2676_7f25, 3072),
        ("motion.frame_difference", 0x31cc_a896_5166_5be8, 3072),
        ("motion.threshold_difference", 0xf816_df15_6320_d593, 3072),
        ("motion.absolute_difference", 0xb5f3_22f6_ba63_567f, 3072),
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
    fn region_frame_reads_in_place() {
        let frame = source_frame();
        let first = frame.visible_rows(0).unwrap().iter().next().unwrap();
        assert_eq!(first.data().as_ptr(), PIXELS.as_ptr());
    }
}
