//! eidos-geometry in the op set: resize (nearest, bilinear and bicubic),
//! rotate, flip, crop, a dense remap, and affine and perspective warps
//! (bilinear, and bicubic for the affine one), all through the catalog.
//! Their math is exact without std (`floor`, `round`, `round_ties_even`,
//! `mul_add` and plain arithmetic), so every output is digested. Lanczos3
//! weights take a `sin_cos` and stay out of the set.

use alloc::vec::Vec;
use core::any::Any;

use eidos_core::catalog::ParamValue;
use eidos_core::{EidosResult, FrameLease};
use eidos_geometry::PerspectiveTransform;
use eidos_sampling::{DenseRemapMap, RemapPoint};

use crate::{Digest, apply_frame_op, digest, find};

/// `Interpolation`'s variants by index (`Nearest`, `Linear`, `Cubic`).
const NEAREST: ParamValue = ParamValue::Enum(0);
const LINEAR: ParamValue = ParamValue::Enum(1);
const CUBIC: ParamValue = ParamValue::Enum(4);

/// A one-frame op: its catalog name, its digest name and parameters over
/// the defaults.
type FrameOp = (&'static str, &'static str, &'static [(usize, ParamValue)]);

/// Runs the geometry ops on `src` and digests their outputs.
pub(crate) fn run(src: &FrameLease, digests: &mut Vec<Digest>) -> EidosResult<()> {
    let catalog = eidos_geometry::catalog::operations();
    let frame: [Option<&dyn Any>; 1] = [Some(src)];
    let frame_ops: [FrameOp; 8] = [
        // Down by a non-integer factor, then up.
        (
            "geometry.resize",
            "geometry.resize.linear_down",
            &[
                (0, ParamValue::Int(37)),
                (1, ParamValue::Int(29)),
                (2, LINEAR),
            ],
        ),
        (
            "geometry.resize",
            "geometry.resize.linear_up",
            &[
                (0, ParamValue::Int(91)),
                (1, ParamValue::Int(70)),
                (2, LINEAR),
            ],
        ),
        (
            "geometry.resize",
            "geometry.resize.cubic_down",
            &[
                (0, ParamValue::Int(37)),
                (1, ParamValue::Int(29)),
                (2, CUBIC),
            ],
        ),
        (
            "geometry.resize",
            "geometry.resize.cubic_up",
            &[
                (0, ParamValue::Int(91)),
                (1, ParamValue::Int(70)),
                (2, CUBIC),
            ],
        ),
        (
            "geometry.resize",
            "geometry.resize.nearest",
            &[
                (0, ParamValue::Int(50)),
                (1, ParamValue::Int(31)),
                (2, NEAREST),
            ],
        ),
        ("geometry.rotate", "geometry.rotate", &[]),
        ("geometry.flip", "geometry.flip", &[]),
        (
            "geometry.crop",
            "geometry.crop",
            &[
                (0, ParamValue::Int(-3)),
                (1, ParamValue::Int(5)),
                (2, ParamValue::Int(30)),
                (3, ParamValue::Int(20)),
            ],
        ),
    ];
    for (op, name, params) in frame_ops {
        if let Some(descriptor) = find(catalog, op) {
            let out = apply_frame_op(descriptor, params, &frame)?;
            digests.push(digest(name, &out)?);
        }
    }

    // A dense remap: a slight barrel-like bend at fractional source points.
    if let Some(remap) = find(catalog, "geometry.remap") {
        let (width, height) = (40usize, 30usize);
        let mut points = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let (fx, fy) = (x as f32 - 20.0, y as f32 - 15.0);
                let bend = 1.0 + (fx * fx + fy * fy) * 0.0007;
                points.push(RemapPoint {
                    x: 31.5 + fx * bend * 1.3,
                    y: 23.25 + fy * bend * 1.3,
                });
            }
        }
        let grid = DenseRemapMap {
            width,
            height,
            points,
        };
        let inputs: [Option<&dyn Any>; 2] = [Some(src), Some(&grid)];
        let out = apply_frame_op(remap, &[(0, LINEAR)], &inputs)?;
        digests.push(digest("geometry.remap", &out)?);
    }

    // Warps: an affine rotation-and-shear, and a keystone perspective.
    if let Some(warp) = find(catalog, "geometry.warp") {
        let transforms: [(&'static str, PerspectiveTransform); 2] = [
            (
                "geometry.warp.affine",
                PerspectiveTransform {
                    m: [[0.93, -0.31, 9.4], [0.27, 0.95, -6.2], [0.0, 0.0, 1.0]],
                },
            ),
            (
                "geometry.warp.perspective",
                PerspectiveTransform {
                    m: [[1.05, 0.12, -3.0], [-0.04, 1.1, 2.5], [0.0011, 0.0023, 1.0]],
                },
            ),
        ];
        for (name, transform) in transforms {
            let inputs: [Option<&dyn Any>; 2] = [Some(src), Some(&transform)];
            let params = [
                (0, ParamValue::Int(56)),
                (1, ParamValue::Int(42)),
                (2, LINEAR),
            ];
            let out = apply_frame_op(warp, &params, &inputs)?;
            digests.push(digest(name, &out)?);
        }
        let (name, transform) = (
            "geometry.warp.affine_cubic",
            PerspectiveTransform {
                m: [[0.93, -0.31, 9.4], [0.27, 0.95, -6.2], [0.0, 0.0, 1.0]],
            },
        );
        let inputs: [Option<&dyn Any>; 2] = [Some(src), Some(&transform)];
        let params = [
            (0, ParamValue::Int(56)),
            (1, ParamValue::Int(42)),
            (2, CUBIC),
        ];
        let out = apply_frame_op(warp, &params, &inputs)?;
        digests.push(digest(name, &out)?);
    }
    Ok(())
}
