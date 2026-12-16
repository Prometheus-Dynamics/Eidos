//! Packed little-endian [`daedalus_types::WireForm`] implementations for
//! calibration and pose boundary types (`TagPoses`, `TagPoseSolutions`,
//! `MultiTagPose`, `CameraCalibration`, `CameraExtrinsics`, `KnownTagPoses`).

use daedalus_types::{TypeExpr, Typed, Variant, WireForm};
use eidos_aruco::{
    PoseCovarianceMatrix, TagPose, TagPoseSolution, TagPoseSolutions as InnerTagPoseSolutions,
    TagPoses as InnerTagPoses,
};
use eidos_calibration::{
    CalibrationStatus, MirrorStatus, MultiTagAlternative, MultiTagPose as InnerMultiTagPose,
    MultiTagTagPose, PixelCoordinate, PoseCandidate, RotationMatrix3, Se3Transform,
    SquarePoseSolution, Translation3,
};

use super::{Reader, STAMP_BYTES, Writer, read_vec_capped};
use crate::aruco::Lens;
use crate::types::{
    BOOL_TYPE, CAMERA_PRIOR_TYPE, CameraCalibration, CameraExtrinsics, CameraPrior,
    CameraUncertainty, CornerSource, F32_LIST_TYPE, F32_TYPE, FLOAT_TYPE, KnownTagPoses,
    KnownTagValue, MAX_DISTORTION_SIGMAS, MultiTagPose, Pose3, STAMP_SEQUENCE, STAMP_TIMESTAMP,
    STRING_TYPE, TagPoseSolutions, TagPoses, U8_TYPE, U32_TYPE, UncertaintyKind, UnitQuaternion,
    Vector3, field_def,
};

// The type expressions of the forms below, byte for byte (see the parent
// module).

const fn unit(name: &'static str) -> Variant {
    Variant {
        name,
        payload: None,
    }
}
/// A [`CalibrationStatus`], by its index in [`status_index`]'s order.
const STATUS: TypeExpr = TypeExpr::Enum(&[
    unit("uncalibrated"),
    unit("calibrated"),
    unit("image_size_mismatch"),
]);
const ROW3: [TypeExpr; 3] = [FLOAT_TYPE; 3];
const ROW3_TYPE: TypeExpr = TypeExpr::Tuple(&ROW3);
pub(super) const MATRIX3: [TypeExpr; 3] = [ROW3_TYPE; 3];
pub(super) const TRANSLATION: TypeExpr = TypeExpr::Struct(&[
    field_def!("x", FLOAT_TYPE),
    field_def!("y", FLOAT_TYPE),
    field_def!("z", FLOAT_TYPE),
]);
/// An [`Se3Transform`]: its rotation's rows, then its translation.
pub(super) const SE3: TypeExpr = TypeExpr::Struct(&[
    field_def!("rotation", TypeExpr::Tuple(&MATRIX3)),
    field_def!("translation", TRANSLATION),
]);
const ROW6: [TypeExpr; 6] = [FLOAT_TYPE; 6];
const ROW6_TYPE: TypeExpr = TypeExpr::Tuple(&ROW6);
const MATRIX6: [TypeExpr; 6] = [ROW6_TYPE; 6];
pub(super) const COVARIANCE: TypeExpr = TypeExpr::Tuple(&MATRIX6);
/// A [`PoseCovarianceMatrix`] when there is one: 6 rows of 6.
const OPTIONAL_COVARIANCE: TypeExpr = TypeExpr::Optional(&COVARIANCE);
const CANDIDATE: TypeExpr = TypeExpr::Struct(&[
    field_def!("camera_from_object", SE3),
    field_def!("rms_px", FLOAT_TYPE),
]);
/// A [`SquarePoseSolution`].
const SQUARE_SOLUTION: TypeExpr = TypeExpr::Struct(&[
    field_def!("best", CANDIDATE),
    field_def!("alternative", TypeExpr::Optional(&CANDIDATE)),
    field_def!("ambiguity", FLOAT_TYPE),
]);
const XYZ_F32: [TypeExpr; 3] = [F32_TYPE; 3];
const XYZW_F32: [TypeExpr; 4] = [F32_TYPE; 4];
/// An [`eidos_aruco::TagPose`]: `translation` is `[x, y, z]` in metres,
/// `rotation` the quaternion `[x, y, z, w]`.
const TAG_POSE: TypeExpr = TypeExpr::Struct(&[
    field_def!("id", U32_TYPE),
    field_def!("translation", TypeExpr::Tuple(&XYZ_F32)),
    field_def!("rotation", TypeExpr::Tuple(&XYZW_F32)),
]);
const PIXEL_F32: [TypeExpr; 2] = [F32_TYPE; 2];
const PIXEL_F32_TYPE: TypeExpr = TypeExpr::Tuple(&PIXEL_F32);
const CORNERS_F32: [TypeExpr; 4] = [PIXEL_F32_TYPE; 4];
/// A tag's four corners, `[x, y]` pixels each.
const TAG_CORNERS: TypeExpr = TypeExpr::Tuple(&CORNERS_F32);
const PIXEL: TypeExpr =
    TypeExpr::Struct(&[field_def!("u", FLOAT_TYPE), field_def!("v", FLOAT_TYPE)]);
const PIXEL_CORNERS: [TypeExpr; 4] = [PIXEL; 4];
const TAG_POSE_SOLUTION: TypeExpr = TypeExpr::Struct(&[
    field_def!("id", U32_TYPE),
    field_def!("corners", TypeExpr::Tuple(&PIXEL_CORNERS)),
    field_def!("solution", SQUARE_SOLUTION),
]);
const MULTI_TAG_TAG: TypeExpr = TypeExpr::Struct(&[
    field_def!("id", U32_TYPE),
    field_def!("single", SQUARE_SOLUTION),
    field_def!("camera_from_tag", SE3),
    field_def!("rms_px", FLOAT_TYPE),
    field_def!("inlier", BOOL_TYPE),
]);
const DISTORTION_SIGMAS: [TypeExpr; MAX_DISTORTION_SIGMAS] = [FLOAT_TYPE; MAX_DISTORTION_SIGMAS];
const INTRINSICS_COVARIANCE: [TypeExpr; COVARIANCE_VALUES] = [FLOAT_TYPE; COVARIANCE_VALUES];
/// A [`CameraUncertainty`]: the fixed arrays whole, with the counts of their
/// values in use.
const UNCERTAINTY: TypeExpr = TypeExpr::Struct(&[
    field_def!(
        "kind",
        TypeExpr::Enum(&[unit("estimated"), unit("known"), unit("solved")])
    ),
    field_def!("rms_px", FLOAT_TYPE),
    field_def!("views", U32_TYPE),
    field_def!("sigma_fx", FLOAT_TYPE),
    field_def!("sigma_fy", FLOAT_TYPE),
    field_def!("sigma_cx", FLOAT_TYPE),
    field_def!("sigma_cy", FLOAT_TYPE),
    field_def!("sigma_distortion", TypeExpr::Tuple(&DISTORTION_SIGMAS)),
    field_def!("distortion_count", U8_TYPE),
    field_def!("covariance", TypeExpr::Tuple(&INTRINSICS_COVARIANCE)),
    field_def!("covariance_count", U8_TYPE),
]);

/// `eidos:tag_poses`.
pub(crate) const TAG_POSES_EXPR: TypeExpr = TypeExpr::Struct(&[
    STAMP_TIMESTAMP,
    STAMP_SEQUENCE,
    field_def!("poses", TypeExpr::List(&TAG_POSE)),
    field_def!("covariances", TypeExpr::List(&OPTIONAL_COVARIANCE)),
    field_def!("family", STRING_TYPE),
    field_def!("corners", TypeExpr::List(&TAG_CORNERS)),
    field_def!("reprojection_errors", F32_LIST_TYPE),
    field_def!("ambiguities", F32_LIST_TYPE),
    field_def!("decision_margins", F32_LIST_TYPE),
]);
/// `eidos:tag_pose_solutions`.
pub(crate) const TAG_POSE_SOLUTIONS_EXPR: TypeExpr = TypeExpr::Struct(&[
    STAMP_TIMESTAMP,
    STAMP_SEQUENCE,
    field_def!("status", STATUS),
    field_def!("items", TypeExpr::List(&TAG_POSE_SOLUTION)),
    field_def!("covariances", TypeExpr::List(&OPTIONAL_COVARIANCE)),
    field_def!(
        "alternative_covariances",
        TypeExpr::List(&OPTIONAL_COVARIANCE)
    ),
]);
/// `eidos:multi_tag_pose`.
pub(crate) const MULTI_TAG_POSE_EXPR: TypeExpr = TypeExpr::Struct(&[
    STAMP_TIMESTAMP,
    STAMP_SEQUENCE,
    field_def!("status", STATUS),
    field_def!("valid", BOOL_TYPE),
    field_def!("camera_from_reference", SE3),
    field_def!("reference_from_camera", SE3),
    field_def!("reference_from_rig", TypeExpr::Optional(&SE3)),
    field_def!("rms_px", FLOAT_TYPE),
    field_def!("inlier_tags", U32_TYPE),
    field_def!("ambiguity", FLOAT_TYPE),
    field_def!("unknown_tags", U32_TYPE),
    field_def!("unsolved_tags", U32_TYPE),
    field_def!("tags", TypeExpr::List(&MULTI_TAG_TAG)),
    field_def!("covariance", OPTIONAL_COVARIANCE),
    field_def!("corners", CORNER_SOURCE),
    field_def!("mirror", MIRROR_STATUS),
    field_def!("mirror_ratio", FLOAT_TYPE),
    field_def!("alternative", TypeExpr::Optional(&MULTI_TAG_ALTERNATIVE)),
]);
/// A [`MirrorStatus`], by its index in [`mirror_index`]'s order.
const MIRROR_STATUS: TypeExpr =
    TypeExpr::Enum(&[unit("unique"), unit("disambiguated"), unit("ambiguous")]);
/// A [`MultiTagAlternative`]: the mirror pose of a coplanar solve.
const MULTI_TAG_ALTERNATIVE: TypeExpr = TypeExpr::Struct(&[
    field_def!("camera_from_reference", SE3),
    field_def!("reference_from_camera", SE3),
    field_def!("reference_from_rig", TypeExpr::Optional(&SE3)),
    field_def!("rms_px", FLOAT_TYPE),
]);
/// Which corners a pose was solved from ([`crate::types::CornerSource`]).
const CORNER_SOURCE: TypeExpr = TypeExpr::Enum(&[
    unit("connected"),
    unit("refined"),
    unit("subpixel"),
    unit("integer"),
    unit("none"),
]);
/// `eidos:camera_calibration`.
pub(crate) const CAMERA_CALIBRATION_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("lens", <Lens as Typed>::EXPR),
    field_def!("fx", FLOAT_TYPE),
    field_def!("fy", FLOAT_TYPE),
    field_def!("cx", FLOAT_TYPE),
    field_def!("cy", FLOAT_TYPE),
    field_def!("skew", FLOAT_TYPE),
    field_def!("k1", FLOAT_TYPE),
    field_def!("k2", FLOAT_TYPE),
    field_def!("k3", FLOAT_TYPE),
    field_def!("k4", FLOAT_TYPE),
    field_def!("k5", FLOAT_TYPE),
    field_def!("k6", FLOAT_TYPE),
    field_def!("p1", FLOAT_TYPE),
    field_def!("p2", FLOAT_TYPE),
    field_def!("width", U32_TYPE),
    field_def!("height", U32_TYPE),
    field_def!("uncertainty", TypeExpr::Optional(&UNCERTAINTY)),
    field_def!("prior", TypeExpr::Optional(&CAMERA_PRIOR_TYPE)),
]);

const COVARIANCE_VALUES: usize = (4 + MAX_DISTORTION_SIGMAS) * (4 + MAX_DISTORTION_SIGMAS);
pub(super) const SE3_BYTES: usize = 12 * 8;
pub(super) const COV_BYTES: usize = 36 * 8;
pub(super) const POSE3_BYTES: usize = 7 * 8;
const UNCERTAINTY_BYTES: usize = 4
    + 8
    + 4
    + 4 * 8
    + MAX_DISTORTION_SIGMAS * 8
    + 1
    + (4 + MAX_DISTORTION_SIGMAS) * (4 + MAX_DISTORTION_SIGMAS) * 8
    + 1;
const PRIOR_BYTES: usize = 10 * 8 + 2 * 4 + 3 * 8;

fn status_index(status: CalibrationStatus) -> u32 {
    match status {
        CalibrationStatus::Uncalibrated => 0,
        CalibrationStatus::Calibrated => 1,
        CalibrationStatus::ImageSizeMismatch => 2,
    }
}

fn mirror_index(mirror: MirrorStatus) -> u32 {
    match mirror {
        MirrorStatus::Unique => 0,
        MirrorStatus::Disambiguated => 1,
        MirrorStatus::Ambiguous => 2,
    }
}

fn mirror_from_index(index: u32) -> Option<MirrorStatus> {
    match index {
        0 => Some(MirrorStatus::Unique),
        1 => Some(MirrorStatus::Disambiguated),
        2 => Some(MirrorStatus::Ambiguous),
        _ => None,
    }
}

fn status_from_index(index: u32) -> Option<CalibrationStatus> {
    match index {
        0 => Some(CalibrationStatus::Uncalibrated),
        1 => Some(CalibrationStatus::Calibrated),
        2 => Some(CalibrationStatus::ImageSizeMismatch),
        _ => None,
    }
}

pub(super) fn write_se3(w: &mut Writer<'_>, t: &Se3Transform) {
    for row in &t.rotation.m {
        for &v in row {
            w.write_f64(v);
        }
    }
    w.write_f64(t.translation.x);
    w.write_f64(t.translation.y);
    w.write_f64(t.translation.z);
}

pub(super) fn read_se3(r: &mut Reader<'_>) -> Option<Se3Transform> {
    let mut m = [[0.0; 3]; 3];
    for row in &mut m {
        for v in row {
            *v = r.read_f64()?;
        }
    }
    let x = r.read_f64()?;
    let y = r.read_f64()?;
    let z = r.read_f64()?;
    Some(Se3Transform {
        rotation: RotationMatrix3 { m },
        translation: Translation3 { x, y, z },
    })
}

pub(super) fn write_pose3(w: &mut Writer<'_>, p: &Pose3) {
    w.write_f64(p.translation.x);
    w.write_f64(p.translation.y);
    w.write_f64(p.translation.z);
    w.write_f64(p.rotation.w);
    w.write_f64(p.rotation.x);
    w.write_f64(p.rotation.y);
    w.write_f64(p.rotation.z);
}

pub(super) fn read_pose3(r: &mut Reader<'_>) -> Option<Pose3> {
    Some(Pose3 {
        translation: Vector3 {
            x: r.read_f64()?,
            y: r.read_f64()?,
            z: r.read_f64()?,
        },
        rotation: UnitQuaternion {
            w: r.read_f64()?,
            x: r.read_f64()?,
            y: r.read_f64()?,
            z: r.read_f64()?,
        },
    })
}

fn opt_cov_len(cov: &Option<PoseCovarianceMatrix>) -> usize {
    1 + if cov.is_some() { COV_BYTES } else { 0 }
}

fn write_opt_cov(w: &mut Writer<'_>, cov: &Option<PoseCovarianceMatrix>) {
    match cov {
        None => w.write_u8(0),
        Some(m) => {
            w.write_u8(1);
            for row in m {
                for &v in row {
                    w.write_f64(v);
                }
            }
        }
    }
}

fn read_opt_cov(r: &mut Reader<'_>) -> Option<Option<PoseCovarianceMatrix>> {
    match r.read_u8()? {
        0 => Some(None),
        1 => {
            let mut m = [[0.0; 6]; 6];
            for row in &mut m {
                for v in row {
                    *v = r.read_f64()?;
                }
            }
            Some(Some(m))
        }
        _ => None,
    }
}

fn square_sol_len(s: &SquarePoseSolution) -> usize {
    (SE3_BYTES + 8)
        + 1
        + if s.alternative.is_some() {
            SE3_BYTES + 8
        } else {
            0
        }
        + 8
}

fn write_square_sol(w: &mut Writer<'_>, s: &SquarePoseSolution) {
    write_se3(w, &s.best.camera_from_object);
    w.write_f64(s.best.rms_px);
    match &s.alternative {
        None => w.write_u8(0),
        Some(alt) => {
            w.write_u8(1);
            write_se3(w, &alt.camera_from_object);
            w.write_f64(alt.rms_px);
        }
    }
    w.write_f64(s.ambiguity);
}

fn read_square_sol(r: &mut Reader<'_>) -> Option<SquarePoseSolution> {
    let best = PoseCandidate {
        camera_from_object: read_se3(r)?,
        rms_px: r.read_f64()?,
    };
    let alternative = match r.read_u8()? {
        0 => None,
        1 => Some(PoseCandidate {
            camera_from_object: read_se3(r)?,
            rms_px: r.read_f64()?,
        }),
        _ => return None,
    };
    let ambiguity = r.read_f64()?;
    Some(SquarePoseSolution {
        best,
        alternative,
        ambiguity,
    })
}

impl WireForm for TagPoses {
    fn wire_len(&self) -> usize {
        STAMP_BYTES
            + 4
            + self.poses.items.len() * 32
            + 4
            + self.covariances.iter().map(opt_cov_len).sum::<usize>()
            + 4
            + self.family.len()
            + 4
            + self.corners.len() * 32
            + 4
            + self.reprojection_errors.len() * 4
            + 4
            + self.ambiguities.len() * 4
            + 4
            + self.decision_margins.len() * 4
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_stamp(&self.stamp);
        w.write_len(self.poses.items.len());
        for p in &self.poses.items {
            w.write_u32(p.id);
            for v in p.translation {
                w.write_f32(v);
            }
            for v in p.rotation {
                w.write_f32(v);
            }
        }
        w.write_len(self.covariances.len());
        for cov in &self.covariances {
            write_opt_cov(&mut w, cov);
        }
        w.write_len(self.family.len());
        w.write_bytes(self.family.as_bytes());
        w.write_len(self.corners.len());
        for cs in &self.corners {
            for c in cs {
                w.write_f32(c[0]);
                w.write_f32(c[1]);
            }
        }
        w.write_len(self.reprojection_errors.len());
        for &v in &self.reprojection_errors {
            w.write_f32(v);
        }
        w.write_len(self.ambiguities.len());
        for &v in &self.ambiguities {
            w.write_f32(v);
        }
        w.write_len(self.decision_margins.len());
        for &v in &self.decision_margins {
            w.write_f32(v);
        }
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let stamp = r.read_stamp()?;
        let items = read_vec_capped(&mut r, 32, |r| {
            let id = r.read_u32()?;
            let translation = [r.read_f32()?, r.read_f32()?, r.read_f32()?];
            let rotation = [r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?];
            Some(TagPose {
                id,
                translation,
                rotation,
            })
        })?;
        let covariances = read_vec_capped(&mut r, 1, read_opt_cov)?;
        let family_len = r.read_len()?;
        let family_bytes = r.read_bytes(family_len)?;
        let family = std::str::from_utf8(family_bytes).ok()?.to_owned();
        let corners = read_vec_capped(&mut r, 32, |r| {
            Some([
                [r.read_f32()?, r.read_f32()?],
                [r.read_f32()?, r.read_f32()?],
                [r.read_f32()?, r.read_f32()?],
                [r.read_f32()?, r.read_f32()?],
            ])
        })?;
        let reprojection_errors = read_vec_capped(&mut r, 4, |r| r.read_f32())?;
        let ambiguities = read_vec_capped(&mut r, 4, |r| r.read_f32())?;
        let decision_margins = read_vec_capped(&mut r, 4, |r| r.read_f32())?;
        Some((
            Self {
                stamp,
                poses: InnerTagPoses { items },
                covariances,
                family,
                corners,
                reprojection_errors,
                ambiguities,
                decision_margins,
            },
            r.consumed(),
        ))
    }
}

impl WireForm for TagPoseSolutions {
    fn wire_len(&self) -> usize {
        STAMP_BYTES
            + 4
            + 4
            + self
                .solutions
                .items
                .iter()
                .map(|s| 4 + 4 * 16 + square_sol_len(&s.solution))
                .sum::<usize>()
            + 4
            + self.covariances.iter().map(opt_cov_len).sum::<usize>()
            + 4
            + self
                .alternative_covariances
                .iter()
                .map(opt_cov_len)
                .sum::<usize>()
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_stamp(&self.stamp);
        w.write_u32(status_index(self.solutions.status));
        w.write_len(self.solutions.items.len());
        for s in &self.solutions.items {
            w.write_u32(s.id);
            for c in s.corners {
                w.write_f64(c.u);
                w.write_f64(c.v);
            }
            write_square_sol(&mut w, &s.solution);
        }
        w.write_len(self.covariances.len());
        for cov in &self.covariances {
            write_opt_cov(&mut w, cov);
        }
        w.write_len(self.alternative_covariances.len());
        for cov in &self.alternative_covariances {
            write_opt_cov(&mut w, cov);
        }
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let stamp = r.read_stamp()?;
        let status = status_from_index(r.read_u32()?)?;
        let items = read_vec_capped(&mut r, 4 + 64 + SE3_BYTES + 17, |r| {
            let id = r.read_u32()?;
            let mut corners = [PixelCoordinate { u: 0.0, v: 0.0 }; 4];
            for c in &mut corners {
                c.u = r.read_f64()?;
                c.v = r.read_f64()?;
            }
            let solution = read_square_sol(r)?;
            Some(TagPoseSolution {
                id,
                corners,
                solution,
            })
        })?;
        let covariances = read_vec_capped(&mut r, 1, read_opt_cov)?;
        let alternative_covariances = read_vec_capped(&mut r, 1, read_opt_cov)?;
        Some((
            Self {
                stamp,
                solutions: InnerTagPoseSolutions { status, items },
                covariances,
                alternative_covariances,
            },
            r.consumed(),
        ))
    }
}

impl WireForm for MultiTagPose {
    fn wire_len(&self) -> usize {
        STAMP_BYTES
            + 4
            + 1
            + SE3_BYTES
            + SE3_BYTES
            + 1
            + if self.pose.reference_from_rig.is_some() {
                SE3_BYTES
            } else {
                0
            }
            + 8
            + 4
            + 8
            + 4
            + 4
            + 4
            + self
                .pose
                .tags
                .iter()
                .map(|t| 4 + square_sol_len(&t.single) + SE3_BYTES + 8 + 1)
                .sum::<usize>()
            + opt_cov_len(&self.covariance)
            + 4
            + 4
            + 8
            + 1
            + self.pose.alternative.map_or(0, |a| {
                2 * SE3_BYTES + 1 + a.reference_from_rig.map_or(0, |_| SE3_BYTES) + 8
            })
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_stamp(&self.stamp);
        w.write_u32(status_index(self.pose.status));
        w.write_bool(self.pose.valid);
        write_se3(&mut w, &self.pose.camera_from_reference);
        write_se3(&mut w, &self.pose.reference_from_camera);
        match &self.pose.reference_from_rig {
            None => w.write_u8(0),
            Some(rig) => {
                w.write_u8(1);
                write_se3(&mut w, rig);
            }
        }
        w.write_f64(self.pose.rms_px);
        w.write_u32(self.pose.inlier_tags);
        w.write_f64(self.pose.ambiguity);
        w.write_u32(self.pose.unknown_tags);
        w.write_u32(self.pose.unsolved_tags);
        w.write_len(self.pose.tags.len());
        for t in &self.pose.tags {
            w.write_u32(t.id);
            write_square_sol(&mut w, &t.single);
            write_se3(&mut w, &t.camera_from_tag);
            w.write_f64(t.rms_px);
            w.write_bool(t.inlier);
        }
        write_opt_cov(&mut w, &self.covariance);
        w.write_u32(corner_source_index(self.corners));
        w.write_u32(mirror_index(self.pose.mirror));
        w.write_f64(self.pose.mirror_ratio);
        match &self.pose.alternative {
            None => w.write_u8(0),
            Some(alternative) => {
                w.write_u8(1);
                write_se3(&mut w, &alternative.camera_from_reference);
                write_se3(&mut w, &alternative.reference_from_camera);
                match &alternative.reference_from_rig {
                    None => w.write_u8(0),
                    Some(rig) => {
                        w.write_u8(1);
                        write_se3(&mut w, rig);
                    }
                }
                w.write_f64(alternative.rms_px);
            }
        }
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let stamp = r.read_stamp()?;
        let status = status_from_index(r.read_u32()?)?;
        let valid = r.read_bool()?;
        let camera_from_reference = read_se3(&mut r)?;
        let reference_from_camera = read_se3(&mut r)?;
        let reference_from_rig = match r.read_u8()? {
            0 => None,
            1 => Some(read_se3(&mut r)?),
            _ => return None,
        };
        let rms_px = r.read_f64()?;
        let inlier_tags = r.read_u32()?;
        let ambiguity = r.read_f64()?;
        let unknown_tags = r.read_u32()?;
        let unsolved_tags = r.read_u32()?;
        let tags = read_vec_capped(&mut r, 4 + SE3_BYTES * 2 + 26, |r| {
            let id = r.read_u32()?;
            let single = read_square_sol(r)?;
            let camera_from_tag = read_se3(r)?;
            let rms_px = r.read_f64()?;
            let inlier = r.read_bool()?;
            Some(MultiTagTagPose {
                id,
                single,
                camera_from_tag,
                rms_px,
                inlier,
            })
        })?;
        let covariance = read_opt_cov(&mut r)?;
        let corners = corner_source_from_index(r.read_u32()?)?;
        let mirror = mirror_from_index(r.read_u32()?)?;
        let mirror_ratio = r.read_f64()?;
        let alternative = match r.read_u8()? {
            0 => None,
            1 => {
                let camera_from_reference = read_se3(&mut r)?;
                let reference_from_camera = read_se3(&mut r)?;
                let reference_from_rig = match r.read_u8()? {
                    0 => None,
                    1 => Some(read_se3(&mut r)?),
                    _ => return None,
                };
                Some(MultiTagAlternative {
                    camera_from_reference,
                    reference_from_camera,
                    reference_from_rig,
                    rms_px: r.read_f64()?,
                })
            }
            _ => return None,
        };
        Some((
            Self {
                stamp,
                pose: InnerMultiTagPose {
                    status,
                    valid,
                    camera_from_reference,
                    reference_from_camera,
                    reference_from_rig,
                    rms_px,
                    inlier_tags,
                    ambiguity,
                    unknown_tags,
                    unsolved_tags,
                    tags,
                    mirror,
                    mirror_ratio,
                    alternative,
                },
                covariance,
                corners,
            },
            r.consumed(),
        ))
    }
}

/// A camera prior: the calibration graph's `prior` input, and a calibration's
/// own `prior`, in the same bytes.
impl WireForm for CameraPrior {
    fn wire_len(&self) -> usize {
        PRIOR_BYTES
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        for v in [
            self.fx, self.fy, self.cx, self.cy, self.k1, self.k2, self.k3, self.k4, self.p1,
            self.p2,
        ] {
            w.write_f64(v);
        }
        w.write_u32(self.width);
        w.write_u32(self.height);
        w.write_f64(self.sigma);
        w.write_f64(self.sigma_principal);
        w.write_f64(self.sigma_distortion);
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let prior = CameraPrior {
            fx: r.read_f64()?,
            fy: r.read_f64()?,
            cx: r.read_f64()?,
            cy: r.read_f64()?,
            k1: r.read_f64()?,
            k2: r.read_f64()?,
            k3: r.read_f64()?,
            k4: r.read_f64()?,
            p1: r.read_f64()?,
            p2: r.read_f64()?,
            width: r.read_u32()?,
            height: r.read_u32()?,
            sigma: r.read_f64()?,
            sigma_principal: r.read_f64()?,
            sigma_distortion: r.read_f64()?,
        };
        Some((prior, r.consumed()))
    }
}

impl WireForm for CameraCalibration {
    fn wire_len(&self) -> usize {
        4 + 13 * 8
            + 8
            + 1
            + if self.uncertainty.is_some() {
                UNCERTAINTY_BYTES
            } else {
                0
            }
            + 1
            + if self.prior.is_some() { PRIOR_BYTES } else { 0 }
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        let lens = match self.lens {
            Lens::Pinhole => 0u32,
            Lens::Fisheye => 1u32,
            Lens::Unknown => 2u32,
        };
        w.write_u32(lens);
        for v in [
            self.fx, self.fy, self.cx, self.cy, self.skew, self.k1, self.k2, self.k3, self.k4,
            self.k5, self.k6, self.p1, self.p2,
        ] {
            w.write_f64(v);
        }
        w.write_u32(self.width);
        w.write_u32(self.height);
        match &self.uncertainty {
            None => w.write_u8(0),
            Some(u) => {
                w.write_u8(1);
                let kind = match u.kind {
                    UncertaintyKind::Estimated => 0u32,
                    UncertaintyKind::Known => 1u32,
                    UncertaintyKind::Solved => 2u32,
                };
                w.write_u32(kind);
                w.write_f64(u.rms_px);
                w.write_u32(u.views);
                w.write_f64(u.sigma_fx);
                w.write_f64(u.sigma_fy);
                w.write_f64(u.sigma_cx);
                w.write_f64(u.sigma_cy);
                for v in u.sigma_distortion {
                    w.write_f64(v);
                }
                w.write_u8(u.distortion_count);
                for v in u.covariance {
                    w.write_f64(v);
                }
                w.write_u8(u.covariance_count);
            }
        }
        match &self.prior {
            None => w.write_u8(0),
            Some(p) => {
                w.write_u8(1);
                w.write(p);
            }
        }
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let lens = match r.read_u32()? {
            0 => Lens::Pinhole,
            1 => Lens::Fisheye,
            2 => Lens::Unknown,
            _ => return None,
        };
        let fx = r.read_f64()?;
        let fy = r.read_f64()?;
        let cx = r.read_f64()?;
        let cy = r.read_f64()?;
        let skew = r.read_f64()?;
        let k1 = r.read_f64()?;
        let k2 = r.read_f64()?;
        let k3 = r.read_f64()?;
        let k4 = r.read_f64()?;
        let k5 = r.read_f64()?;
        let k6 = r.read_f64()?;
        let p1 = r.read_f64()?;
        let p2 = r.read_f64()?;
        let width = r.read_u32()?;
        let height = r.read_u32()?;
        let uncertainty = match r.read_u8()? {
            0 => None,
            1 => {
                let kind = match r.read_u32()? {
                    0 => UncertaintyKind::Estimated,
                    1 => UncertaintyKind::Known,
                    2 => UncertaintyKind::Solved,
                    _ => return None,
                };
                let rms_px = r.read_f64()?;
                let views = r.read_u32()?;
                let sigma_fx = r.read_f64()?;
                let sigma_fy = r.read_f64()?;
                let sigma_cx = r.read_f64()?;
                let sigma_cy = r.read_f64()?;
                let mut sigma_distortion = [0.0; MAX_DISTORTION_SIGMAS];
                for v in &mut sigma_distortion {
                    *v = r.read_f64()?;
                }
                let distortion_count = r.read_u8()?;
                let mut covariance =
                    [0.0; (4 + MAX_DISTORTION_SIGMAS) * (4 + MAX_DISTORTION_SIGMAS)];
                for v in &mut covariance {
                    *v = r.read_f64()?;
                }
                let covariance_count = r.read_u8()?;
                Some(CameraUncertainty {
                    kind,
                    rms_px,
                    views,
                    sigma_fx,
                    sigma_fy,
                    sigma_cx,
                    sigma_cy,
                    sigma_distortion,
                    distortion_count,
                    covariance,
                    covariance_count,
                })
            }
            _ => return None,
        };
        let prior = match r.read_u8()? {
            0 => None,
            1 => Some(r.read::<CameraPrior>()?),
            _ => return None,
        };
        Some((
            Self {
                lens,
                fx,
                fy,
                cx,
                cy,
                skew,
                k1,
                k2,
                k3,
                k4,
                k5,
                k6,
                p1,
                p2,
                width,
                height,
                uncertainty,
                prior,
            },
            r.consumed(),
        ))
    }
}

impl WireForm for CameraExtrinsics {
    fn wire_len(&self) -> usize {
        POSE3_BYTES
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        write_pose3(&mut w, &self.rig_from_camera);
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let rig_from_camera = read_pose3(&mut r)?;
        Some((Self { rig_from_camera }, r.consumed()))
    }
}

impl WireForm for KnownTagPoses {
    fn wire_len(&self) -> usize {
        4 + self
            .tags
            .iter()
            .map(|t| {
                4 + 8
                    + POSE3_BYTES
                    + t.placement_covariance.wire_len()
                    + t.placement_sigma_m.wire_len()
                    + t.placement_sigma_rad.wire_len()
            })
            .sum::<usize>()
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_len(self.tags.len());
        for t in &self.tags {
            w.write_u32(t.id);
            w.write_f64(t.side);
            write_pose3(&mut w, &t.reference_from_tag);
            w.write(&t.placement_covariance);
            w.write(&t.placement_sigma_m);
            w.write(&t.placement_sigma_rad);
        }
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let tags = read_vec_capped(&mut r, 4 + 8 + POSE3_BYTES + 3, |r| {
            let id = r.read_u32()?;
            let side = r.read_f64()?;
            let reference_from_tag = read_pose3(r)?;
            let placement_covariance = r.read()?;
            let placement_sigma_m = r.read()?;
            let placement_sigma_rad = r.read()?;
            Some(KnownTagValue {
                id,
                side,
                reference_from_tag,
                placement_covariance,
                placement_sigma_m,
                placement_sigma_rad,
            })
        })?;
        Some((Self { tags }, r.consumed()))
    }
}

fn corner_source_index(source: CornerSource) -> u32 {
    match source {
        CornerSource::Connected => 0,
        CornerSource::Refined => 1,
        CornerSource::Subpixel => 2,
        CornerSource::Integer => 3,
        CornerSource::None => 4,
    }
}

fn corner_source_from_index(index: u32) -> Option<CornerSource> {
    Some(match index {
        0 => CornerSource::Connected,
        1 => CornerSource::Refined,
        2 => CornerSource::Subpixel,
        3 => CornerSource::Integer,
        4 => CornerSource::None,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::assert_round_trip;
    use super::*;

    #[test]
    fn camera_and_pose_types_round_trip() {
        assert_round_trip(&CameraCalibration {
            lens: Lens::Fisheye,
            fx: 500.0,
            fy: 501.0,
            cx: 320.0,
            cy: 200.0,
            width: 640,
            height: 400,
            uncertainty: Some(CameraUncertainty::default()),
            prior: Some(CameraPrior::default()),
            ..CameraCalibration::default()
        });
        let prior = CameraPrior {
            fx: 566.5,
            width: 1280,
            height: 800,
            sigma: 2.0,
            ..CameraPrior::default()
        };
        assert_round_trip(&prior);
        assert_eq!(prior.wire_len(), PRIOR_BYTES);
        assert_round_trip(&CameraExtrinsics::default());
        assert_round_trip(&KnownTagPoses {
            tags: vec![KnownTagValue {
                id: 3,
                side: 0.1651,
                reference_from_tag: Pose3::default(),
                placement_covariance: None,
                placement_sigma_m: Some(0.01),
                placement_sigma_rad: Some(0.005),
            }],
        });
        assert_round_trip(&TagPoses {
            stamp: crate::types::FrameStamp {
                timestamp_ns: 9,
                sequence: 4,
            },
            poses: InnerTagPoses {
                items: vec![TagPose {
                    id: 3,
                    translation: [0.1, -0.2, 1.5],
                    rotation: [0.0, 0.0, 0.0, 1.0],
                }],
            },
            covariances: vec![Some([[1.0; 6]; 6])],
            family: "apriltag_36h11".to_owned(),
            corners: vec![[[10.0, 20.0], [50.0, 20.0], [50.0, 60.0], [10.0, 60.0]]],
            reprojection_errors: vec![0.12],
            ambiguities: vec![0.04],
            decision_margins: vec![55.0],
        });
        assert_round_trip(&MultiTagPose::default());
    }
}
