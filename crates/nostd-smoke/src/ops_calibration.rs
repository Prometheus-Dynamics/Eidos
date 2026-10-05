//! eidos-calibration in the op set: reprojection residuals through the
//! catalog, a homography estimate, and a Rodrigues rotation.

use alloc::vec::Vec;
use core::any::Any;

use eidos_calibration::catalog::PointCorrespondences;
use eidos_calibration::{
    CalibrationPointPair, PixelCoordinate, Point2, Point3, ReprojectionResiduals, RodriguesVector,
};
use eidos_core::EidosResult;
use eidos_core::catalog::{OpInputs, OpOutputs, ParamValue};

use crate::{Approx, Digest, digest_bytes};

/// A planar target in front of the camera and where it lands, slightly
/// off its exact projection so the residuals are not zero.
fn correspondences() -> PointCorrespondences {
    let mut points = PointCorrespondences::default();
    for i in 0..12u32 {
        let (x, y) = (f64::from(i % 4) * 0.05, f64::from(i / 4) * 0.05);
        let z = 1.0 + 0.01 * f64::from(i);
        points.object.push(Point3 { x, y, z });
        points.image.push(PixelCoordinate {
            u: 320.0 + 600.0 * x / z + 0.25 * f64::from(i % 3),
            v: 240.0 + 610.0 * y / z - 0.125 * f64::from(i % 2),
        });
    }
    points
}

/// The `f64`s' bytes, little-endian, for a digest.
fn f64_bytes(values: impl IntoIterator<Item = f64>) -> Vec<u8> {
    values
        .into_iter()
        .flat_map(|value| value.to_bits().to_le_bytes())
        .collect()
}

/// Runs the calibration ops: exact outputs (arithmetic and `sqrt` only)
/// into `digests`; the Rodrigues rotation (`sin`, `cos`) into `approx`.
pub(crate) fn run(digests: &mut Vec<Digest>, approx: &mut Vec<Approx>) -> EidosResult<()> {
    let catalog = eidos_calibration::catalog::operations();
    if let Some(residuals) = catalog
        .iter()
        .find(|d| d.name == "calibration.reprojection_residuals")
    {
        // fx, fy, cx, cy, k1, k2: Brown-Conrady radial terms.
        let overrides = [
            (0, ParamValue::Float(600.0)),
            (1, ParamValue::Float(610.0)),
            (2, ParamValue::Float(320.0)),
            (3, ParamValue::Float(240.0)),
            (4, ParamValue::Float(-0.12)),
            (5, ParamValue::Float(0.03)),
        ];
        let mut values: Vec<ParamValue> =
            residuals.params.iter().map(|spec| spec.default).collect();
        for (index, value) in overrides {
            values[index] = value;
        }
        let mut op = (residuals.instantiate)(&values)?;
        let points = correspondences();
        let inputs: [Option<&dyn Any>; 1] = [Some(&points)];
        let mut out = ReprojectionResiduals::default();
        {
            let mut outputs: [&mut dyn Any; 1] = [&mut out];
            op.apply(&OpInputs::new(&inputs), &mut OpOutputs::new(&mut outputs))?;
        }
        let bytes = f64_bytes(
            out.residuals
                .iter()
                .flat_map(|&(u, v)| [u, v])
                .chain([out.rms]),
        );
        digests.push(digest_bytes(residuals.name, &bytes));
    }

    // A homography from a skewed square grid (normal equations, `sqrt`).
    let pairs: Vec<CalibrationPointPair> = (0..9u32)
        .map(|i| {
            let (x, y) = (f64::from(i % 3), f64::from(i / 3));
            CalibrationPointPair {
                object: Point2 { x, y },
                image: Point2 {
                    x: 10.0 + 20.0 * x + 3.0 * y + 0.5 * x * y,
                    y: 5.0 + 2.0 * x + 18.0 * y,
                },
            }
        })
        .collect();
    let homography = eidos_calibration::estimate_homography(&pairs);
    let bytes = f64_bytes(homography.iter().flat_map(|h| h.m.into_iter().flatten()));
    digests.push(digest_bytes("direct.estimate_homography", &bytes));

    let rotation = eidos_calibration::rodrigues_to_matrix(RodriguesVector {
        x: 0.1,
        y: -0.2,
        z: 0.3,
    });
    approx.push(Approx::F64(
        "direct.rodrigues_to_matrix",
        rotation.m.into_iter().flatten().collect(),
    ));
    Ok(())
}
