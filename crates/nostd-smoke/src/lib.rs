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
//! the catalog with its derives.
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
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut bytes = 0usize;
    for plane in 0..frame.planes().len() {
        for row in frame.visible_rows(plane)?.iter() {
            for &byte in row.data() {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
            }
            bytes += row.data().len();
        }
    }
    Ok(Digest { name, hash, bytes })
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
    let mut copy = eidos_frame::allocate(FourCc::R8, WIDTH, HEIGHT)?;
    {
        let rows: Vec<&[u8]> = src.visible_rows(0)?.iter().map(|row| row.data()).collect();
        copy.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
            row.data().copy_from_slice(rows[y]);
        });
    }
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

    #[test]
    fn region_frame_reads_in_place() {
        let frame = source_frame();
        let first = frame.visible_rows(0).unwrap().iter().next().unwrap();
        assert_eq!(first.data().as_ptr(), PIXELS.as_ptr());
    }
}
