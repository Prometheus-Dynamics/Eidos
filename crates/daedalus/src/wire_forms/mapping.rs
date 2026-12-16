//! The wire forms of the mapping and dense nodes' outputs (`eidos:map_*`,
//! `eidos:dense_*`), each with its type expression, byte for byte (see the
//! parent module).
//!
//! A form carries the whole value, so the plugin reads back what it wrote;
//! the expressions describe all of it, the nested mapper and camera records
//! included. Those records live in `eidos_mapping` and `eidos_calibration`,
//! which know nothing of Daedalus, so they are written and read here through
//! [`Part`], not a `WireForm` of their own.
//!
//! A name the nodes keep as a `&'static str` (a tracking state, a pose's
//! source, a timing stage, the dense backend) is a string on the wire. Read
//! back, it is the one interned copy of that name ([`intern`]): the names are
//! a small fixed set, so each is kept once, and a value that names more than
//! [`MAX_NAMES`] different ones, or a name over [`MAX_NAME_BYTES`], is
//! refused, so a host can't grow the plugin's memory.

use std::sync::{Arc, Mutex, PoisonError};

use daedalus_types::{TypeExpr, WireForm};
use eidos_calibration::{
    CameraCalibration as Camera, CameraIntrinsics, DistortionCoefficients, LensModel, Se3Transform,
    Sim3Transform,
};
use eidos_estimation::PoseSigma;
use eidos_mapping as mapping;

use super::pose::{
    COV_BYTES, COVARIANCE, MATRIX3, SE3, SE3_BYTES, TRANSLATION, read_se3, write_se3,
};
use super::{Reader, Writer, unit};
use crate::dense::{
    DenseChunk, DenseDepth, DenseMeshChunks, DenseStatus, DenseSubmapTransform, DenseTiming,
    DenseTransforms,
};
use crate::mapping::{
    MapDelta, MapDeltaLog, MapPoints, MapPose, MapSnapshot, MapTiming, MapTrajectory,
};
use crate::types::{
    BOOL_TYPE, F32_LIST_TYPE, F32_TYPE, FLOAT_TYPE, INT_TYPE, STRING_TYPE, U8_TYPE, U16_TYPE,
    U32_LIST_TYPE, U32_TYPE, U64_TYPE, USIZE_TYPE, field_def,
};

/// Most distinct names [`intern`] keeps.
pub(super) const MAX_NAMES: usize = 1024;
/// Longest name [`intern`] keeps, in bytes.
pub(super) const MAX_NAME_BYTES: usize = 256;

/// The `'static` copy of `name`: the one already kept, or a new one while
/// fewer than [`MAX_NAMES`] are kept. At most `MAX_NAMES * MAX_NAME_BYTES`
/// bytes are ever kept.
pub(super) fn intern(name: &str) -> Option<&'static str> {
    static NAMES: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(kept) = names.iter().find(|kept| **kept == name) {
        return Some(kept);
    }
    if names.len() >= MAX_NAMES || name.len() > MAX_NAME_BYTES {
        return None;
    }
    let kept: &'static str = Box::leak(name.to_owned().into_boxed_str());
    names.push(kept);
    Some(kept)
}

fn name_len(name: &str) -> usize {
    4 + name.len()
}

fn write_name(w: &mut Writer<'_>, name: &str) {
    w.write_len(name.len());
    w.write_bytes(name.as_bytes());
}

fn read_name(r: &mut Reader<'_>) -> Option<&'static str> {
    let len = r.read_len()?;
    intern(std::str::from_utf8(r.read_bytes(len)?).ok()?)
}

/// A record written and read inside another value's form.
trait Part: Sized {
    fn size(&self) -> usize;
    fn put(&self, w: &mut Writer<'_>);
    fn take(r: &mut Reader<'_>) -> Option<Self>;
}

impl<T: Part> Part for Vec<T> {
    fn size(&self) -> usize {
        4 + self.iter().map(Part::size).sum::<usize>()
    }
    fn put(&self, w: &mut Writer<'_>) {
        // The item count (`Vec::len`), then the items.
        w.write_len(Vec::len(self));
        for item in self {
            item.put(w);
        }
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        // Every part is at least one byte, so the count can't ask for more
        // room than the bytes left.
        super::read_vec_capped(r, 1, T::take)
    }
}

impl<T: Part> Part for Option<T> {
    fn size(&self) -> usize {
        1 + self.as_ref().map_or(0, Part::size)
    }
    fn put(&self, w: &mut Writer<'_>) {
        match self {
            None => w.write_u8(0),
            Some(value) => {
                w.write_u8(1);
                value.put(w);
            }
        }
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        match r.read_u8()? {
            0 => Some(None),
            1 => Some(Some(T::take(r)?)),
            _ => None,
        }
    }
}

impl Part for Se3Transform {
    fn size(&self) -> usize {
        SE3_BYTES
    }
    fn put(&self, w: &mut Writer<'_>) {
        write_se3(w, self);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        read_se3(r)
    }
}

/// A 6x6 covariance, row by row.
impl Part for [[f64; 6]; 6] {
    fn size(&self) -> usize {
        COV_BYTES
    }
    fn put(&self, w: &mut Writer<'_>) {
        for row in self {
            for &v in row {
                w.write_f64(v);
            }
        }
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        let mut m = [[0.0; 6]; 6];
        for row in &mut m {
            for v in row {
                *v = r.read_f64()?;
            }
        }
        Some(m)
    }
}

impl Part for PoseSigma {
    fn size(&self) -> usize {
        6 * 8
    }
    fn put(&self, w: &mut Writer<'_>) {
        for &v in self.position_m.iter().chain(&self.rotation_deg) {
            w.write_f64(v);
        }
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            position_m: [r.read_f64()?, r.read_f64()?, r.read_f64()?],
            rotation_deg: [r.read_f64()?, r.read_f64()?, r.read_f64()?],
        })
    }
}

impl Part for mapping::RigPose {
    fn size(&self) -> usize {
        SE3_BYTES + COV_BYTES
    }
    fn put(&self, w: &mut Writer<'_>) {
        self.reference_from_rig.put(w);
        self.covariance.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            reference_from_rig: Part::take(r)?,
            covariance: Part::take(r)?,
        })
    }
}

impl Part for mapping::Hypothesis {
    fn size(&self) -> usize {
        SE3_BYTES + 8 + 8 + 8 + name_len(self.source)
    }
    fn put(&self, w: &mut Writer<'_>) {
        self.pose.put(w);
        w.write_f64(self.weight);
        w.write_f64(self.rms_px);
        w.write(&self.kept);
        write_name(w, self.source);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            pose: Part::take(r)?,
            weight: r.read_f64()?,
            rms_px: r.read_f64()?,
            kept: r.read()?,
            source: read_name(r)?,
        })
    }
}

impl Part for mapping::PoseEstimate {
    fn size(&self) -> usize {
        SE3_BYTES
            + COV_BYTES
            + self.sigma.size()
            + name_len(self.source)
            + 8
            + 8
            + self.hypotheses.size()
            + 8
            + self.why.wire_len()
            + self.rig.size()
            + self.pose_from.size()
    }
    fn put(&self, w: &mut Writer<'_>) {
        self.reference_from_camera.put(w);
        self.covariance.put(w);
        self.sigma.put(w);
        write_name(w, self.source);
        w.write_f64(self.rms_px);
        w.write(&self.points);
        self.hypotheses.put(w);
        w.write(&self.chosen);
        w.write(&self.why);
        self.rig.put(w);
        self.pose_from.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            reference_from_camera: Part::take(r)?,
            covariance: Part::take(r)?,
            sigma: Part::take(r)?,
            source: read_name(r)?,
            rms_px: r.read_f64()?,
            points: r.read()?,
            hypotheses: Part::take(r)?,
            chosen: r.read()?,
            why: r.read()?,
            rig: Part::take(r)?,
            pose_from: Part::take(r)?,
        })
    }
}

/// What a pose rests on: the variant's index, as the camera's lens model.
impl Part for mapping::PoseFrom {
    fn size(&self) -> usize {
        4
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write_u32(match self {
            mapping::PoseFrom::Tags => 0,
            mapping::PoseFrom::TagsAndFeatures => 1,
            mapping::PoseFrom::Features => 2,
        });
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(match r.read_u32()? {
            0 => mapping::PoseFrom::Tags,
            1 => mapping::PoseFrom::TagsAndFeatures,
            2 => mapping::PoseFrom::Features,
            _ => return None,
        })
    }
}

impl Part for mapping::PredictedPose {
    fn size(&self) -> usize {
        SE3_BYTES + self.rig.size() + 8
    }
    fn put(&self, w: &mut Writer<'_>) {
        self.reference_from_camera.put(w);
        self.rig.put(w);
        w.write(&self.frames_since_pose);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            reference_from_camera: Part::take(r)?,
            rig: Part::take(r)?,
            frames_since_pose: r.read()?,
        })
    }
}

impl Part for mapping::WeakPose {
    fn size(&self) -> usize {
        SE3_BYTES
            + COV_BYTES
            + self.sigma.size()
            + name_len(self.source)
            + 4
            + 3 * 8
            + self.rig.size()
    }
    fn put(&self, w: &mut Writer<'_>) {
        self.reference_from_camera.put(w);
        self.covariance.put(w);
        self.sigma.put(w);
        write_name(w, self.source);
        w.write_u32(self.tag);
        w.write_f64(self.side_px);
        w.write_f64(self.view_deg);
        w.write_f64(self.rms_px);
        self.rig.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            reference_from_camera: Part::take(r)?,
            covariance: Part::take(r)?,
            sigma: Part::take(r)?,
            source: read_name(r)?,
            tag: r.read_u32()?,
            side_px: r.read_f64()?,
            view_deg: r.read_f64()?,
            rms_px: r.read_f64()?,
            rig: Part::take(r)?,
        })
    }
}

/// The self-calibration's uncertainty: a record with no fields yet.
impl Part for mapping::CalibrationUncertainty {
    fn size(&self) -> usize {
        0
    }
    fn put(&self, _: &mut Writer<'_>) {}
    fn take(_: &mut Reader<'_>) -> Option<Self> {
        Some(Self {})
    }
}

impl Part for mapping::CalibrationInfo {
    fn size(&self) -> usize {
        1 + 8 + 8 + 8 + self.uncertainty.size() + 4 + 1 + 8 + 8
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write_bool(self.estimated);
        w.write_f64(self.rms_px);
        w.write(&self.views);
        w.write(&self.frames);
        self.uncertainty.put(w);
        w.write_u32(self.revision);
        w.write_bool(self.converged);
        w.write(&self.width);
        w.write(&self.height);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            estimated: r.read_bool()?,
            rms_px: r.read_f64()?,
            views: r.read()?,
            frames: r.read()?,
            uncertainty: Part::take(r)?,
            revision: r.read_u32()?,
            converged: r.read_bool()?,
            width: r.read()?,
            height: r.read()?,
        })
    }
}

/// The mapper's camera: intrinsics, distortion, the undistortion's
/// iterations and the lens model's index.
impl Part for Camera {
    fn size(&self) -> usize {
        5 * 8 + 8 * 8 + 1 + 4
    }
    fn put(&self, w: &mut Writer<'_>) {
        let i = self.intrinsics;
        for v in [i.fx, i.fy, i.cx, i.cy, i.skew] {
            w.write_f64(v);
        }
        let d = self.distortion;
        for v in [d.k1, d.k2, d.k3, d.k4, d.k5, d.k6, d.p1, d.p2] {
            w.write_f64(v);
        }
        w.write_u8(self.undistort_iters);
        w.write_u32(match self.lens_model {
            LensModel::Pinhole => 0,
            LensModel::Fisheye => 1,
        });
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        let intrinsics = CameraIntrinsics {
            fx: r.read_f64()?,
            fy: r.read_f64()?,
            cx: r.read_f64()?,
            cy: r.read_f64()?,
            skew: r.read_f64()?,
        };
        let distortion = DistortionCoefficients {
            k1: r.read_f64()?,
            k2: r.read_f64()?,
            k3: r.read_f64()?,
            k4: r.read_f64()?,
            k5: r.read_f64()?,
            k6: r.read_f64()?,
            p1: r.read_f64()?,
            p2: r.read_f64()?,
        };
        let undistort_iters = r.read_u8()?;
        let lens_model = match r.read_u32()? {
            0 => LensModel::Pinhole,
            1 => LensModel::Fisheye,
            _ => return None,
        };
        Some(Self {
            intrinsics,
            distortion,
            undistort_iters,
            lens_model,
        })
    }
}

impl Part for mapping::AlignmentState {
    fn size(&self) -> usize {
        1 + 8 + 8
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write_bool(self.aligned);
        w.write(&self.matched_tags);
        w.write_f64(self.residual_m);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            aligned: r.read_bool()?,
            matched_tags: r.read()?,
            residual_m: r.read_f64()?,
        })
    }
}

impl Part for mapping::TrackedFeature {
    fn size(&self) -> usize {
        4 + 4 + 4
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write_u32(self.id);
        w.write_f32(self.u);
        w.write_f32(self.v);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            id: r.read_u32()?,
            u: r.read_f32()?,
            v: r.read_f32()?,
        })
    }
}

impl Part for mapping::PointBuffer {
    fn size(&self) -> usize {
        self.ids.wire_len()
            + self.xyz.wire_len()
            + self.observations.wire_len()
            + self.grey.wire_len()
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.ids);
        w.write(&self.xyz);
        w.write(&self.observations);
        w.write(&self.grey);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            ids: r.read()?,
            xyz: r.read()?,
            observations: r.read()?,
            grey: r.read()?,
        })
    }
}

impl Part for mapping::PosedFrame {
    fn size(&self) -> usize {
        8 + SE3_BYTES + self.sigma.size() + 1
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.frame);
        self.pose.put(w);
        self.sigma.put(w);
        w.write_bool(self.keyframe);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            frame: r.read()?,
            pose: Part::take(r)?,
            sigma: Part::take(r)?,
            keyframe: r.read_bool()?,
        })
    }
}

impl Part for mapping::TagRecord {
    fn size(&self) -> usize {
        4 + SE3_BYTES + 8 + COV_BYTES
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write_u32(self.id);
        self.pose.put(w);
        w.write(&self.placed);
        self.covariance.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            id: r.read_u32()?,
            pose: Part::take(r)?,
            placed: r.read()?,
            covariance: Part::take(r)?,
        })
    }
}

impl Part for mapping::KeyframeMove {
    fn size(&self) -> usize {
        8 + 2 * SE3_BYTES + 8
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.frame);
        self.from.put(w);
        self.to.put(w);
        w.write_f64(self.scale);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            frame: r.read()?,
            from: Part::take(r)?,
            to: Part::take(r)?,
            scale: r.read_f64()?,
        })
    }
}

impl Part for mapping::LoopCorrection {
    fn size(&self) -> usize {
        8 + 8 + 8 + self.moved.size()
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.from);
        w.write(&self.to);
        w.write_f64(self.miss_m);
        self.moved.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            from: r.read()?,
            to: r.read()?,
            miss_m: r.read_f64()?,
            moved: Part::take(r)?,
        })
    }
}

/// A similarity: its rotation's rows, its translation, its scale.
impl Part for Sim3Transform {
    fn size(&self) -> usize {
        SE3_BYTES + 8
    }
    fn put(&self, w: &mut Writer<'_>) {
        write_se3(
            w,
            &Se3Transform {
                rotation: self.rotation,
                translation: self.translation,
            },
        );
        w.write_f64(self.scale);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        let Se3Transform {
            rotation,
            translation,
        } = read_se3(r)?;
        Some(Self {
            rotation,
            translation,
            scale: r.read_f64()?,
        })
    }
}

impl Part for mapping::TrajectoryPose {
    fn size(&self) -> usize {
        8 + SE3_BYTES + self.sigma.size() + 1 + 8
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.frame);
        self.pose.put(w);
        self.sigma.put(w);
        w.write_bool(self.keyframe);
        w.write(&self.revision);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            frame: r.read()?,
            pose: Part::take(r)?,
            sigma: Part::take(r)?,
            keyframe: r.read_bool()?,
            revision: r.read()?,
        })
    }
}

impl Part for mapping::TrajectoryCorrection {
    fn size(&self) -> usize {
        8 + 8 + self.transform.size() + 8
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.from_seq);
        w.write(&self.to_seq);
        self.transform.put(w);
        w.write(&self.revision);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            from_seq: r.read()?,
            to_seq: r.read()?,
            transform: Part::take(r)?,
            revision: r.read()?,
        })
    }
}

impl Part for DenseChunk {
    fn size(&self) -> usize {
        8 + 8
            + name_len(self.kind)
            + 8
            + 8
            + self.positions.wire_len()
            + self.normals.wire_len()
            + self.grey.wire_len()
            + self.indices.wire_len()
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.submap);
        w.write(&self.revision);
        write_name(w, self.kind);
        w.write(&self.vertices);
        w.write(&self.triangles);
        w.write(&self.positions);
        w.write(&self.normals);
        w.write(&self.grey);
        w.write(&self.indices);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            submap: r.read()?,
            revision: r.read()?,
            kind: read_name(r)?,
            vertices: r.read()?,
            triangles: r.read()?,
            positions: r.read()?,
            normals: r.read()?,
            grey: r.read()?,
            indices: r.read()?,
        })
    }
}

impl Part for DenseSubmapTransform {
    fn size(&self) -> usize {
        8 + 8 + SE3_BYTES
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.submap);
        w.write(&self.revision);
        self.pose.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            submap: r.read()?,
            revision: r.read()?,
            pose: Part::take(r)?,
        })
    }
}

/// A stage's name and milliseconds.
impl Part for (&'static str, f64) {
    fn size(&self) -> usize {
        name_len(self.0) + 8
    }
    fn put(&self, w: &mut Writer<'_>) {
        write_name(w, self.0);
        w.write_f64(self.1);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some((read_name(r)?, r.read_f64()?))
    }
}

/// The `WireForm` of a type whose form is a [`Part`].
macro_rules! form_of_part {
    ($($ty:ty),* $(,)?) => {$(
        impl WireForm for $ty {
            fn wire_len(&self) -> usize {
                Part::size(self)
            }
            fn write_wire(&self, out: &mut [u8]) -> usize {
                let mut w = Writer::new(out);
                Part::put(self, &mut w);
                w.finish()
            }
            fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
                let mut r = Reader::new(bytes);
                let value = Part::take(&mut r)?;
                Some((value, r.consumed()))
            }
        }
    )*};
}

form_of_part!(
    MapPose,
    MapDelta,
    MapDeltaLog,
    MapSnapshot,
    MapTrajectory,
    MapTiming,
    DenseTiming,
    DenseDepth,
    DenseMeshChunks,
    DenseTransforms,
    DenseStatus,
);

impl Part for MapPose {
    fn size(&self) -> usize {
        8 + 8
            + 8
            + name_len(self.state)
            + self.reason.wire_len()
            + self.estimate.size()
            + self.weak.size()
            + self.calibration.size()
            + self.camera.size()
            + self.alignment.size()
            + self.features.size()
            + self.predicted.size()
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.frame);
        w.write(&self.t_ns);
        w.write(&self.sequence);
        write_name(w, self.state);
        w.write(&self.reason);
        self.estimate.put(w);
        self.weak.put(w);
        self.calibration.put(w);
        self.camera.put(w);
        self.alignment.put(w);
        self.features.put(w);
        self.predicted.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            frame: r.read()?,
            t_ns: r.read()?,
            sequence: r.read()?,
            state: read_name(r)?,
            reason: r.read()?,
            estimate: Part::take(r)?,
            weak: Part::take(r)?,
            calibration: Part::take(r)?,
            camera: Part::take(r)?,
            alignment: Part::take(r)?,
            features: Part::take(r)?,
            predicted: Part::take(r)?,
        })
    }
}

impl Part for MapDelta {
    fn size(&self) -> usize {
        8 + 8
            + self.points.points.size()
            + self.removed_point_ids.wire_len()
            + self.keyframes.size()
            + self.poses.size()
            + self.tags.size()
            + self.loop_corrections.size()
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.run_id);
        w.write(&self.seq);
        self.points.points.put(w);
        w.write(&self.removed_point_ids);
        self.keyframes.put(w);
        self.poses.put(w);
        self.tags.put(w);
        self.loop_corrections.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            run_id: r.read()?,
            seq: r.read()?,
            points: MapPoints {
                points: Part::take(r)?,
            },
            removed_point_ids: r.read()?,
            keyframes: Part::take(r)?,
            poses: Part::take(r)?,
            tags: Part::take(r)?,
            loop_corrections: Part::take(r)?,
        })
    }
}

impl Part for MapDeltaLog {
    fn size(&self) -> usize {
        8 + 8 + 8 + 1 + 8 + self.changes.size()
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.run_id);
        w.write(&self.from_seq);
        w.write(&self.to_seq);
        w.write_bool(self.truncated);
        w.write(&self.count);
        self.changes.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            run_id: r.read()?,
            from_seq: r.read()?,
            to_seq: r.read()?,
            truncated: r.read_bool()?,
            count: r.read()?,
            changes: Part::take(r)?,
        })
    }
}

impl Part for MapSnapshot {
    fn size(&self) -> usize {
        let s = &self.snapshot;
        8 + 8
            + s.calibration.size()
            + s.camera.size()
            + 8
            + s.alignment.size()
            + s.keyframes.wire_len()
            + s.keyframe_poses.size()
            + s.points.size()
            + s.tags.size()
    }
    fn put(&self, w: &mut Writer<'_>) {
        let s = &self.snapshot;
        w.write(&s.seq);
        w.write(&s.run_id);
        s.calibration.put(w);
        s.camera.put(w);
        w.write_f64(s.tag_size_m);
        s.alignment.put(w);
        w.write(&s.keyframes);
        s.keyframe_poses.put(w);
        s.points.put(w);
        s.tags.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            snapshot: mapping::MapSnapshot {
                seq: r.read()?,
                run_id: r.read()?,
                calibration: Part::take(r)?,
                camera: Part::take(r)?,
                tag_size_m: r.read_f64()?,
                alignment: Part::take(r)?,
                keyframes: r.read()?,
                keyframe_poses: Part::take(r)?,
                points: Part::take(r)?,
                tags: Part::take(r)?,
            },
        })
    }
}

impl Part for MapTrajectory {
    fn size(&self) -> usize {
        4 * 8 + self.changes.poses.size() + self.changes.corrections.size()
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.run_id);
        w.write(&self.epoch);
        w.write(&self.from_seq);
        w.write(&self.to_seq);
        self.changes.poses.put(w);
        self.changes.corrections.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            run_id: r.read()?,
            epoch: r.read()?,
            from_seq: r.read()?,
            to_seq: r.read()?,
            changes: mapping::TrajectoryDelta {
                poses: Part::take(r)?,
                corrections: Part::take(r)?,
            },
        })
    }
}

impl Part for MapTiming {
    fn size(&self) -> usize {
        8 + 8 + 8 + 8 + self.stages.size()
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.frame);
        w.write(&self.t_ns);
        w.write_f64(self.frame_ms);
        w.write_f64(self.map_ms);
        self.stages.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            frame: r.read()?,
            t_ns: r.read()?,
            frame_ms: r.read_f64()?,
            map_ms: r.read_f64()?,
            stages: Part::take(r)?,
        })
    }
}

impl Part for DenseTiming {
    fn size(&self) -> usize {
        // 17 counters and 9 times of eight bytes, the two names.
        26 * 8 + name_len(self.state) + name_len(self.backend)
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.frame);
        w.write(&self.t_ns);
        write_name(w, self.state);
        for v in [
            self.processed,
            self.keyframes,
            self.dropped_keyframes,
            self.dropped_no_neighbour,
            self.pending,
        ] {
            w.write(&v);
        }
        for v in [
            self.keyframe_rate,
            self.sweep_ms,
            self.fill_ms,
            self.integrate_ms,
            self.mesh_ms,
            self.budget_ms,
        ] {
            w.write_f64(v);
        }
        w.write(&self.budget_steps);
        w.write(&self.spacing);
        w.write_f64(self.cost_ms);
        for v in [
            self.arrived,
            self.dropped_blocks,
            self.submaps,
            self.blocks,
            self.volume_bytes,
        ] {
            w.write(&v);
        }
        write_name(w, self.backend);
        w.write_f64(self.gpu_ms);
        for v in [
            self.queued_sweeps,
            self.queued_integrations,
            self.mesh_pending,
        ] {
            w.write(&v);
        }
        w.write_f64(self.wait_ms);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            frame: r.read()?,
            t_ns: r.read()?,
            state: read_name(r)?,
            processed: r.read()?,
            keyframes: r.read()?,
            dropped_keyframes: r.read()?,
            dropped_no_neighbour: r.read()?,
            pending: r.read()?,
            keyframe_rate: r.read_f64()?,
            sweep_ms: r.read_f64()?,
            fill_ms: r.read_f64()?,
            integrate_ms: r.read_f64()?,
            mesh_ms: r.read_f64()?,
            budget_ms: r.read_f64()?,
            budget_steps: r.read()?,
            spacing: r.read()?,
            cost_ms: r.read_f64()?,
            arrived: r.read()?,
            dropped_blocks: r.read()?,
            submaps: r.read()?,
            blocks: r.read()?,
            volume_bytes: r.read()?,
            backend: read_name(r)?,
            gpu_ms: r.read_f64()?,
            queued_sweeps: r.read()?,
            queued_integrations: r.read()?,
            mesh_pending: r.read()?,
            wait_ms: r.read_f64()?,
        })
    }
}

impl Part for DenseDepth {
    fn size(&self) -> usize {
        5 * 8 + self.depth_mm.wire_len() + name_len(self.kind) + 2 * 8
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.frame);
        w.write(&self.timestamp_ns);
        w.write(&self.sequence);
        w.write(&self.width);
        w.write(&self.height);
        w.write(&self.depth_mm);
        write_name(w, self.kind);
        w.write_f64(self.scale);
        w.write_f64(self.shift);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            frame: r.read()?,
            timestamp_ns: r.read()?,
            sequence: r.read()?,
            width: r.read()?,
            height: r.read()?,
            depth_mm: r.read()?,
            kind: read_name(r)?,
            scale: r.read_f64()?,
            shift: r.read_f64()?,
        })
    }
}

impl Part for DenseMeshChunks {
    fn size(&self) -> usize {
        3 * 8 + self.chunks.size()
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.frame);
        w.write(&self.t_ns);
        w.write(&self.epoch);
        self.chunks.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            frame: r.read()?,
            t_ns: r.read()?,
            epoch: r.read()?,
            chunks: Part::take(r)?,
        })
    }
}

impl Part for DenseTransforms {
    fn size(&self) -> usize {
        3 * 8 + self.entries.size()
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.frame);
        w.write(&self.t_ns);
        w.write(&self.epoch);
        self.entries.put(w);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            frame: r.read()?,
            t_ns: r.read()?,
            epoch: r.read()?,
            entries: Part::take(r)?,
        })
    }
}

impl Part for DenseStatus {
    fn size(&self) -> usize {
        6 * 8 + name_len(&self.backend_detail) + 8
    }
    fn put(&self, w: &mut Writer<'_>) {
        w.write(&self.frame);
        w.write(&self.t_ns);
        w.write(&self.epoch);
        w.write(&self.keyframes);
        w.write(&self.submaps);
        w.write(&self.bytes);
        write_name(w, &self.backend_detail);
        w.write(&self.lost_volumes);
    }
    fn take(r: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            frame: r.read()?,
            t_ns: r.read()?,
            epoch: r.read()?,
            keyframes: r.read()?,
            submaps: r.read()?,
            bytes: r.read()?,
            backend_detail: Arc::from(r.read::<String>()?),
            lost_volumes: r.read()?,
        })
    }
}

// ---------------------------------------------------------------- expressions

const BYTES: TypeExpr = TypeExpr::Scalar(daedalus_types::Scalar::Bytes);
const XYZ: [TypeExpr; 3] = [FLOAT_TYPE; 3];
const XYZ_TYPE: TypeExpr = TypeExpr::Tuple(&XYZ);
/// A [`PoseSigma`]: metres along, and degrees about, x, y and z.
const SIGMA: TypeExpr = TypeExpr::Struct(&[
    field_def!("position_m", XYZ_TYPE),
    field_def!("rotation_deg", XYZ_TYPE),
]);
const RIG: TypeExpr = TypeExpr::Struct(&[
    field_def!("reference_from_rig", SE3),
    field_def!("covariance", COVARIANCE),
]);
const HYPOTHESIS: TypeExpr = TypeExpr::Struct(&[
    field_def!("pose", SE3),
    field_def!("weight", FLOAT_TYPE),
    field_def!("rms_px", FLOAT_TYPE),
    field_def!("kept", USIZE_TYPE),
    field_def!("source", STRING_TYPE),
]);
const POSE_ESTIMATE: TypeExpr = TypeExpr::Struct(&[
    field_def!("reference_from_camera", SE3),
    field_def!("covariance", COVARIANCE),
    field_def!("sigma", SIGMA),
    field_def!("source", STRING_TYPE),
    field_def!("rms_px", FLOAT_TYPE),
    field_def!("points", USIZE_TYPE),
    field_def!("hypotheses", TypeExpr::List(&HYPOTHESIS)),
    field_def!("chosen", USIZE_TYPE),
    field_def!("why", STRING_TYPE),
    field_def!("rig", TypeExpr::Optional(&RIG)),
    field_def!(
        "pose_from",
        TypeExpr::Enum(&[unit("Tags"), unit("TagsAndFeatures"), unit("Features")])
    ),
]);
/// A [`mapping::PredictedPose`]: a coasting frame's motion prediction.
const PREDICTED_POSE: TypeExpr = TypeExpr::Struct(&[
    field_def!("reference_from_camera", SE3),
    field_def!("rig", TypeExpr::Optional(&SE3)),
    field_def!("frames_since_pose", USIZE_TYPE),
]);
const WEAK_POSE: TypeExpr = TypeExpr::Struct(&[
    field_def!("reference_from_camera", SE3),
    field_def!("covariance", COVARIANCE),
    field_def!("sigma", SIGMA),
    field_def!("source", STRING_TYPE),
    field_def!("tag", U32_TYPE),
    field_def!("side_px", FLOAT_TYPE),
    field_def!("view_deg", FLOAT_TYPE),
    field_def!("rms_px", FLOAT_TYPE),
    field_def!("rig", TypeExpr::Optional(&RIG)),
]);
const NO_FIELDS: TypeExpr = TypeExpr::Struct(&[]);
const CALIBRATION_INFO: TypeExpr = TypeExpr::Struct(&[
    field_def!("estimated", BOOL_TYPE),
    field_def!("rms_px", FLOAT_TYPE),
    field_def!("views", USIZE_TYPE),
    field_def!("frames", USIZE_TYPE),
    field_def!("uncertainty", TypeExpr::Optional(&NO_FIELDS)),
    field_def!("revision", U32_TYPE),
    field_def!("converged", BOOL_TYPE),
    field_def!("width", USIZE_TYPE),
    field_def!("height", USIZE_TYPE),
]);
const INTRINSICS: TypeExpr = TypeExpr::Struct(&[
    field_def!("fx", FLOAT_TYPE),
    field_def!("fy", FLOAT_TYPE),
    field_def!("cx", FLOAT_TYPE),
    field_def!("cy", FLOAT_TYPE),
    field_def!("skew", FLOAT_TYPE),
]);
const DISTORTION: TypeExpr = TypeExpr::Struct(&[
    field_def!("k1", FLOAT_TYPE),
    field_def!("k2", FLOAT_TYPE),
    field_def!("k3", FLOAT_TYPE),
    field_def!("k4", FLOAT_TYPE),
    field_def!("k5", FLOAT_TYPE),
    field_def!("k6", FLOAT_TYPE),
    field_def!("p1", FLOAT_TYPE),
    field_def!("p2", FLOAT_TYPE),
]);
/// The mapper's camera ([`Camera`]).
const CAMERA: TypeExpr = TypeExpr::Struct(&[
    field_def!("intrinsics", INTRINSICS),
    field_def!("distortion", DISTORTION),
    field_def!("undistort_iters", U8_TYPE),
    field_def!(
        "lens_model",
        TypeExpr::Enum(&[unit("Pinhole"), unit("Fisheye")])
    ),
]);
const ALIGNMENT: TypeExpr = TypeExpr::Struct(&[
    field_def!("aligned", BOOL_TYPE),
    field_def!("matched_tags", USIZE_TYPE),
    field_def!("residual_m", FLOAT_TYPE),
]);
/// A [`mapping::PointBuffer`]: one row per point, in four columns.
pub(crate) const POINT_BUFFER_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("ids", U32_LIST_TYPE),
    field_def!("xyz", F32_LIST_TYPE),
    field_def!("observations", TypeExpr::List(&U16_TYPE)),
    field_def!("grey", BYTES),
]);
const POSED_FRAME: TypeExpr = TypeExpr::Struct(&[
    field_def!("frame", USIZE_TYPE),
    field_def!("pose", SE3),
    field_def!("sigma", SIGMA),
    field_def!("keyframe", BOOL_TYPE),
]);
const TAG: TypeExpr = TypeExpr::Struct(&[
    field_def!("id", U32_TYPE),
    field_def!("pose", SE3),
    field_def!("placed", USIZE_TYPE),
    field_def!("covariance", COVARIANCE),
]);
const KEYFRAME_MOVE: TypeExpr = TypeExpr::Struct(&[
    field_def!("frame", USIZE_TYPE),
    field_def!("from", SE3),
    field_def!("to", SE3),
    field_def!("scale", FLOAT_TYPE),
]);
const LOOP_CORRECTION: TypeExpr = TypeExpr::Struct(&[
    field_def!("from", USIZE_TYPE),
    field_def!("to", USIZE_TYPE),
    field_def!("miss_m", FLOAT_TYPE),
    field_def!("moved", TypeExpr::List(&KEYFRAME_MOVE)),
]);
/// A [`Sim3Transform`]: rotation rows, translation, scale.
const SIM3: TypeExpr = TypeExpr::Struct(&[
    field_def!("rotation", TypeExpr::Tuple(&MATRIX3)),
    field_def!("translation", TRANSLATION),
    field_def!("scale", FLOAT_TYPE),
]);
const TRAJECTORY_POSE: TypeExpr = TypeExpr::Struct(&[
    field_def!("frame", USIZE_TYPE),
    field_def!("pose", SE3),
    field_def!("sigma", SIGMA),
    field_def!("keyframe", BOOL_TYPE),
    field_def!("revision", U64_TYPE),
]);
const TRAJECTORY_CORRECTION: TypeExpr = TypeExpr::Struct(&[
    field_def!("from_seq", USIZE_TYPE),
    field_def!("to_seq", USIZE_TYPE),
    field_def!("transform", SIM3),
    field_def!("revision", U64_TYPE),
]);
/// A [`mapping::TrackedFeature`]: a track's id and its pixel.
const TRACKED_FEATURE: TypeExpr = TypeExpr::Struct(&[
    field_def!("id", U32_TYPE),
    field_def!("u", F32_TYPE),
    field_def!("v", F32_TYPE),
]);
const TIMING_STAGE: TypeExpr = TypeExpr::Struct(&[
    field_def!("name", STRING_TYPE),
    field_def!("ms", FLOAT_TYPE),
]);

/// `eidos:map_pose`.
pub(crate) const MAP_POSE_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("frame", U64_TYPE),
    field_def!("t_ns", INT_TYPE),
    field_def!("sequence", U64_TYPE),
    field_def!("state", STRING_TYPE),
    field_def!("reason", STRING_TYPE),
    field_def!("estimate", TypeExpr::Optional(&POSE_ESTIMATE)),
    field_def!("weak", TypeExpr::Optional(&WEAK_POSE)),
    field_def!("calibration", CALIBRATION_INFO),
    field_def!("camera", TypeExpr::Optional(&CAMERA)),
    field_def!("alignment", ALIGNMENT),
    field_def!("features", TypeExpr::List(&TRACKED_FEATURE)),
    field_def!("predicted", TypeExpr::Optional(&PREDICTED_POSE)),
]);
/// `eidos:map_delta`.
pub(crate) const MAP_DELTA_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("run_id", U64_TYPE),
    field_def!("seq", U64_TYPE),
    field_def!("points", POINT_BUFFER_EXPR),
    field_def!("removed_point_ids", U32_LIST_TYPE),
    field_def!("keyframes", TypeExpr::List(&POSED_FRAME)),
    field_def!("poses", TypeExpr::List(&POSED_FRAME)),
    field_def!("tags", TypeExpr::List(&TAG)),
    field_def!("loop_corrections", TypeExpr::List(&LOOP_CORRECTION)),
]);
/// `eidos:map_delta_log`: the merged deltas are `changes`.
pub(crate) const MAP_DELTA_LOG_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("run_id", U64_TYPE),
    field_def!("from_seq", U64_TYPE),
    field_def!("to_seq", U64_TYPE),
    field_def!("truncated", BOOL_TYPE),
    field_def!("count", U64_TYPE),
    field_def!("changes", MAP_DELTA_EXPR),
]);
/// `eidos:map_snapshot`.
pub(crate) const MAP_SNAPSHOT_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("seq", U64_TYPE),
    field_def!("run_id", U64_TYPE),
    field_def!("calibration", CALIBRATION_INFO),
    field_def!("camera", CAMERA),
    field_def!("tag_size_m", FLOAT_TYPE),
    field_def!("alignment", ALIGNMENT),
    field_def!("keyframes", TypeExpr::List(&USIZE_TYPE)),
    field_def!("keyframe_poses", TypeExpr::List(&POSED_FRAME)),
    field_def!("points", POINT_BUFFER_EXPR),
    field_def!("tags", TypeExpr::List(&TAG)),
]);
/// `eidos:map_trajectory`.
pub(crate) const MAP_TRAJECTORY_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("run_id", U64_TYPE),
    field_def!("epoch", U64_TYPE),
    field_def!("from_seq", U64_TYPE),
    field_def!("to_seq", U64_TYPE),
    field_def!("poses", TypeExpr::List(&TRAJECTORY_POSE)),
    field_def!("corrections", TypeExpr::List(&TRAJECTORY_CORRECTION)),
]);
/// `eidos:map_timing`.
pub(crate) const MAP_TIMING_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("frame", U64_TYPE),
    field_def!("t_ns", INT_TYPE),
    field_def!("frame_ms", FLOAT_TYPE),
    field_def!("map_ms", FLOAT_TYPE),
    field_def!("stages", TypeExpr::List(&TIMING_STAGE)),
]);

/// `eidos:dense_timing`: its fields in declaration order.
pub(crate) const DENSE_TIMING_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("frame", U64_TYPE),
    field_def!("t_ns", INT_TYPE),
    field_def!("state", STRING_TYPE),
    field_def!("processed", U64_TYPE),
    field_def!("keyframes", U64_TYPE),
    field_def!("dropped_keyframes", U64_TYPE),
    field_def!("dropped_no_neighbour", U64_TYPE),
    field_def!("pending", U64_TYPE),
    field_def!("keyframe_rate", FLOAT_TYPE),
    field_def!("sweep_ms", FLOAT_TYPE),
    field_def!("fill_ms", FLOAT_TYPE),
    field_def!("integrate_ms", FLOAT_TYPE),
    field_def!("mesh_ms", FLOAT_TYPE),
    field_def!("budget_ms", FLOAT_TYPE),
    field_def!("budget_steps", U64_TYPE),
    field_def!("spacing", U64_TYPE),
    field_def!("cost_ms", FLOAT_TYPE),
    field_def!("arrived", U64_TYPE),
    field_def!("dropped_blocks", U64_TYPE),
    field_def!("submaps", U64_TYPE),
    field_def!("blocks", U64_TYPE),
    field_def!("volume_bytes", U64_TYPE),
    field_def!("backend", STRING_TYPE),
    field_def!("gpu_ms", FLOAT_TYPE),
    field_def!("queued_sweeps", U64_TYPE),
    field_def!("queued_integrations", U64_TYPE),
    field_def!("mesh_pending", U64_TYPE),
    field_def!("wait_ms", FLOAT_TYPE),
]);
/// `eidos:dense_depth`.
pub(crate) const DENSE_DEPTH_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("frame", U64_TYPE),
    field_def!("timestamp_ns", U64_TYPE),
    field_def!("sequence", U64_TYPE),
    field_def!("width", U64_TYPE),
    field_def!("height", U64_TYPE),
    field_def!("depth_mm", TypeExpr::List(&U16_TYPE)),
    field_def!("kind", STRING_TYPE),
    field_def!("scale", FLOAT_TYPE),
    field_def!("shift", FLOAT_TYPE),
]);
const DENSE_CHUNK: TypeExpr = TypeExpr::Struct(&[
    field_def!("submap", U64_TYPE),
    field_def!("revision", U64_TYPE),
    field_def!("kind", STRING_TYPE),
    field_def!("vertices", U64_TYPE),
    field_def!("triangles", U64_TYPE),
    field_def!("positions", BYTES),
    field_def!("normals", BYTES),
    field_def!("grey", BYTES),
    field_def!("indices", BYTES),
]);
/// `eidos:dense_mesh_chunks`.
pub(crate) const DENSE_MESH_CHUNKS_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("frame", U64_TYPE),
    field_def!("t_ns", INT_TYPE),
    field_def!("epoch", U64_TYPE),
    field_def!("chunks", TypeExpr::List(&DENSE_CHUNK)),
]);
const DENSE_TRANSFORM: TypeExpr = TypeExpr::Struct(&[
    field_def!("submap", U64_TYPE),
    field_def!("revision", U64_TYPE),
    field_def!("pose", SE3),
]);
/// `eidos:dense_transforms`.
pub(crate) const DENSE_TRANSFORMS_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("frame", U64_TYPE),
    field_def!("t_ns", INT_TYPE),
    field_def!("epoch", U64_TYPE),
    field_def!("entries", TypeExpr::List(&DENSE_TRANSFORM)),
]);
/// `eidos:dense_status`.
pub(crate) const DENSE_STATUS_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("frame", U64_TYPE),
    field_def!("t_ns", INT_TYPE),
    field_def!("epoch", U64_TYPE),
    field_def!("keyframes", U64_TYPE),
    field_def!("submaps", U64_TYPE),
    field_def!("bytes", U64_TYPE),
    field_def!("backend_detail", STRING_TYPE),
    field_def!("lost_volumes", U64_TYPE),
]);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_kept_once_and_a_long_one_refused() {
        let first = intern("tracking").unwrap();
        let again = intern(&String::from("tracking")).unwrap();
        assert!(std::ptr::eq(first, again));
        assert!(intern(&"x".repeat(MAX_NAME_BYTES + 1)).is_none());
    }

    #[test]
    fn a_cut_value_is_refused() {
        let timing = MapTiming {
            frame: 4,
            t_ns: 9,
            frame_ms: 1.0,
            map_ms: 0.5,
            stages: vec![("track", 0.25)],
        };
        let mut bytes = vec![0; timing.wire_len()];
        assert_eq!(timing.write_wire(&mut bytes), bytes.len());
        for cut in 0..bytes.len() {
            assert!(
                MapTiming::read_wire(&bytes[..cut]).is_none(),
                "cut at {cut}"
            );
        }
        assert_eq!(MapTiming::read_wire(&bytes), Some((timing, bytes.len())));
    }
}
