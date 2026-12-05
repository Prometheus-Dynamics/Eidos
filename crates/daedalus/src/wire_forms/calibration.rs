//! The crossing forms of the calibration graph's struct inputs: a plugin
//! node's input that no node of the plugin feeds is on the plugin's boundary,
//! and a constant's is too, so each needs one.
//!
//! [`CalibrationViewIds`] (`eidos:calibration_view_ids`) is fed by the host.
//! Its type expression is `{views: list<int>}`, so a host that writes the
//! value from that expression (daedalusd, a client's typed value) writes a
//! `u32` count and then each id as a little-endian `i64`. This form is exactly
//! those bytes, so the plugin reads what the host wrote. An id outside `u32`
//! names no view and the value is refused, never wrapped.
//!
//! [`CalibrationTarget`] (`eidos:calibration_target`) is the graph's constant.
//! Its fields go in its type expression's order and forms (a name as a
//! string, a count as an `i64`, a length as an `f64`); the optional `layout`
//! is a presence byte and then [`KnownTagPoses`]'s own packed form. A count
//! outside `u32` or a name no kind or dictionary has is refused.
//!
//! The node's outputs ([`CalibrationFrameView`], [`CalibrationCoverage`],
//! [`CalibrationReport`] with its [`ViewRms`]) are on the boundary too, read or
//! not: each is its fields in declaration order, in their own forms (an
//! optional is a presence byte and then the value, a list a `u32` count and
//! then the items).

use daedalus_types::{TypeExpr, WireForm};

use super::pose::{POSE3_BYTES, read_pose3, write_pose3};
use super::{Reader, STAMP_BYTES, Writer};
use crate::aruco::Dictionary;
use crate::calibration::{
    CalibrationCoverage, CalibrationFrameView, CalibrationReport, CalibrationTarget,
    CalibrationViewIds, TargetKind, ViewRms,
};
use crate::types::{
    BOOL_TYPE, FLOAT_LIST_TYPE, FLOAT_TYPE, KnownTagPoses, POSE_TYPE, STAMP_SEQUENCE,
    STAMP_TIMESTAMP, STRING_LIST_TYPE, STRING_TYPE, U32_TYPE, field_def,
};

// The outputs' type expressions, byte for byte (see the parent module): the
// counts and ids are the `u32`s they are. The inputs' expressions
// (`CalibrationTarget`, `CalibrationViewIds`) stay with their types: their
// forms are written to those.

const U32_LIST: TypeExpr = TypeExpr::List(&U32_TYPE);
const OPTIONAL_FLOAT: TypeExpr = TypeExpr::Optional(&FLOAT_TYPE);
const SIGMA_PAIR: [TypeExpr; 2] = [FLOAT_TYPE; 2];
/// The principal point's two sigmas, `[x, y]` pixels.
const SIGMA_PAIR_TYPE: TypeExpr = TypeExpr::Tuple(&SIGMA_PAIR);
const VIEW_RMS: TypeExpr = TypeExpr::Struct(&[
    field_def!("view_id", U32_TYPE),
    field_def!("tag", U32_TYPE),
    field_def!("rms_px", FLOAT_TYPE),
    field_def!("camera_from_target", POSE_TYPE),
]);

/// `eidos:calibration_view`: the frame's stamp first, as every frame-derived
/// output.
pub(crate) const CALIBRATION_FRAME_VIEW_EXPR: TypeExpr = TypeExpr::Struct(&[
    STAMP_TIMESTAMP,
    STAMP_SEQUENCE,
    field_def!("detected", BOOL_TYPE),
    field_def!("targets", U32_TYPE),
    field_def!("corner_count", U32_TYPE),
    field_def!("accepted", BOOL_TYPE),
    field_def!("acceptable", BOOL_TYPE),
    field_def!("accepted_count", U32_TYPE),
    field_def!("view_id", TypeExpr::Optional(&U32_TYPE)),
    field_def!("cells_added", U32_TYPE),
    field_def!("sharpness", FLOAT_TYPE),
    field_def!("reason", TypeExpr::Optional(&STRING_TYPE)),
]);
/// `eidos:calibration_coverage`.
pub(crate) const CALIBRATION_COVERAGE_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("grid", U32_TYPE),
    field_def!("cells", U32_TYPE),
    field_def!("counts", TypeExpr::List(&U32_LIST)),
]);
/// `eidos:calibration_report`.
pub(crate) const CALIBRATION_REPORT_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("pass", BOOL_TYPE),
    field_def!("reasons", STRING_LIST_TYPE),
    field_def!("error", TypeExpr::Optional(&STRING_TYPE)),
    field_def!("lens", STRING_TYPE),
    field_def!("lens_source", STRING_TYPE),
    field_def!("width", U32_TYPE),
    field_def!("height", U32_TYPE),
    field_def!("fx", OPTIONAL_FLOAT),
    field_def!("fy", OPTIONAL_FLOAT),
    field_def!("cx", OPTIONAL_FLOAT),
    field_def!("cy", OPTIONAL_FLOAT),
    field_def!("distortion", FLOAT_LIST_TYPE),
    field_def!("fov_horizontal_deg", OPTIONAL_FLOAT),
    field_def!("fov_vertical_deg", OPTIONAL_FLOAT),
    field_def!("fov_diagonal_deg", OPTIONAL_FLOAT),
    field_def!("views", U32_TYPE),
    field_def!("rms_px", FLOAT_TYPE),
    field_def!("mean_px", FLOAT_TYPE),
    field_def!("held_out_px", OPTIONAL_FLOAT),
    field_def!("focal_sigma", OPTIONAL_FLOAT),
    field_def!("principal_sigma_px", TypeExpr::Optional(&SIGMA_PAIR_TYPE)),
    field_def!("focal_asymmetry", FLOAT_TYPE),
    field_def!("iterations", U32_TYPE),
    field_def!("converged", BOOL_TYPE),
    field_def!("per_view", TypeExpr::List(&VIEW_RMS)),
    field_def!("coverage", CALIBRATION_COVERAGE_EXPR),
    field_def!("tilt_max_deg", FLOAT_TYPE),
    field_def!("tilt_spread_deg", FLOAT_TYPE),
]);

/// Bytes of one id on the wire: an `int` is an `i64`.
const ID_BYTES: usize = 8;

impl WireForm for CalibrationViewIds {
    fn wire_len(&self) -> usize {
        4 + ID_BYTES * self.views.len()
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let ids: Vec<i64> = self.views.iter().map(|&id| i64::from(id)).collect();
        ids.write_wire(out)
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let (ids, used) = Vec::<i64>::read_wire(bytes)?;
        let views = ids
            .into_iter()
            .map(|id| u32::try_from(id).ok())
            .collect::<Option<Vec<u32>>>()?;
        Some((Self { views }, used))
    }
}

fn kind_name(kind: TargetKind) -> &'static str {
    match kind {
        TargetKind::Chessboard => "chessboard",
        TargetKind::Charuco => "charuco",
        TargetKind::Tags => "tags",
    }
}

fn kind_of(name: &str) -> Option<TargetKind> {
    match name {
        "chessboard" => Some(TargetKind::Chessboard),
        "charuco" => Some(TargetKind::Charuco),
        "tags" => Some(TargetKind::Tags),
        _ => None,
    }
}

fn count(r: &mut Reader<'_>) -> Option<u32> {
    u32::try_from(r.read::<i64>()?).ok()
}

impl WireForm for CalibrationTarget {
    fn wire_len(&self) -> usize {
        let text = |name: &str| 4 + name.len();
        text(kind_name(self.kind))
            + 4 * 8
            + 3 * 8
            + text(self.dictionary.as_str())
            + 1
            + self.layout.as_ref().map_or(0, WireForm::wire_len)
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write(&kind_name(self.kind).to_owned());
        w.write(&i64::from(self.cols));
        w.write(&i64::from(self.rows));
        w.write_f64(self.square_m);
        w.write(&i64::from(self.squares_x));
        w.write(&i64::from(self.squares_y));
        w.write_f64(self.marker_m);
        w.write(&self.dictionary.name());
        w.write_f64(self.tag_size_m);
        match &self.layout {
            None => w.write_u8(0),
            Some(layout) => {
                w.write_u8(1);
                w.write(layout);
            }
        }
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let kind = kind_of(&r.read::<String>()?)?;
        let cols = count(&mut r)?;
        let rows = count(&mut r)?;
        let square_m = r.read_f64()?;
        let squares_x = count(&mut r)?;
        let squares_y = count(&mut r)?;
        let marker_m = r.read_f64()?;
        let dictionary = Dictionary::parse(&r.read::<String>()?)?;
        let tag_size_m = r.read_f64()?;
        let layout = match r.read_u8()? {
            0 => None,
            1 => Some(r.read::<KnownTagPoses>()?),
            _ => return None,
        };
        Some((
            Self {
                kind,
                cols,
                rows,
                square_m,
                squares_x,
                squares_y,
                marker_m,
                dictionary,
                tag_size_m,
                layout,
            },
            r.consumed(),
        ))
    }
}

impl WireForm for CalibrationFrameView {
    fn wire_len(&self) -> usize {
        STAMP_BYTES
            + 1
            + 4
            + 4
            + 1
            + 1
            + 4
            + self.view_id.wire_len()
            + 4
            + 8
            + self.reason.wire_len()
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_stamp(&self.stamp);
        w.write_bool(self.detected);
        w.write_u32(self.targets);
        w.write_u32(self.corner_count);
        w.write_bool(self.accepted);
        w.write_bool(self.acceptable);
        w.write_u32(self.accepted_count);
        w.write(&self.view_id);
        w.write_u32(self.cells_added);
        w.write_f64(self.sharpness);
        w.write(&self.reason);
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let view = Self {
            stamp: r.read_stamp()?,
            detected: r.read_bool()?,
            targets: r.read_u32()?,
            corner_count: r.read_u32()?,
            accepted: r.read_bool()?,
            acceptable: r.read_bool()?,
            accepted_count: r.read_u32()?,
            view_id: r.read()?,
            cells_added: r.read_u32()?,
            sharpness: r.read_f64()?,
            reason: r.read()?,
        };
        Some((view, r.consumed()))
    }
}

impl WireForm for CalibrationCoverage {
    fn wire_len(&self) -> usize {
        4 + 4 + self.counts.wire_len()
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_u32(self.grid);
        w.write_u32(self.cells);
        w.write(&self.counts);
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let coverage = Self {
            grid: r.read_u32()?,
            cells: r.read_u32()?,
            counts: r.read()?,
        };
        Some((coverage, r.consumed()))
    }
}

impl WireForm for ViewRms {
    fn wire_len(&self) -> usize {
        4 + 4 + 8 + POSE3_BYTES
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_u32(self.view_id);
        w.write_u32(self.tag);
        w.write_f64(self.rms_px);
        write_pose3(&mut w, &self.camera_from_target);
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let rms = Self {
            view_id: r.read_u32()?,
            tag: r.read_u32()?,
            rms_px: r.read_f64()?,
            camera_from_target: read_pose3(&mut r)?,
        };
        Some((rms, r.consumed()))
    }
}

impl WireForm for CalibrationReport {
    fn wire_len(&self) -> usize {
        let pair = 1 + if self.principal_sigma_px.is_some() {
            16
        } else {
            0
        };
        1 + self.reasons.wire_len()
            + self.error.wire_len()
            + self.lens.wire_len()
            + self.lens_source.wire_len()
            + 4
            + 4
            + [self.fx, self.fy, self.cx, self.cy]
                .iter()
                .map(WireForm::wire_len)
                .sum::<usize>()
            + self.distortion.wire_len()
            + [
                self.fov_horizontal_deg,
                self.fov_vertical_deg,
                self.fov_diagonal_deg,
            ]
            .iter()
            .map(WireForm::wire_len)
            .sum::<usize>()
            + 4
            + 8
            + 8
            + self.held_out_px.wire_len()
            + self.focal_sigma.wire_len()
            + pair
            + 8
            + 4
            + 1
            + self.per_view.wire_len()
            + self.coverage.wire_len()
            + 8
            + 8
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_bool(self.pass);
        w.write(&self.reasons);
        w.write(&self.error);
        w.write(&self.lens);
        w.write(&self.lens_source);
        w.write_u32(self.width);
        w.write_u32(self.height);
        for v in [self.fx, self.fy, self.cx, self.cy] {
            w.write(&v);
        }
        w.write(&self.distortion);
        for v in [
            self.fov_horizontal_deg,
            self.fov_vertical_deg,
            self.fov_diagonal_deg,
        ] {
            w.write(&v);
        }
        w.write_u32(self.views);
        w.write_f64(self.rms_px);
        w.write_f64(self.mean_px);
        w.write(&self.held_out_px);
        w.write(&self.focal_sigma);
        match self.principal_sigma_px {
            None => w.write_u8(0),
            Some([sx, sy]) => {
                w.write_u8(1);
                w.write_f64(sx);
                w.write_f64(sy);
            }
        }
        w.write_f64(self.focal_asymmetry);
        w.write_u32(self.iterations);
        w.write_bool(self.converged);
        w.write(&self.per_view);
        w.write(&self.coverage);
        w.write_f64(self.tilt_max_deg);
        w.write_f64(self.tilt_spread_deg);
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let report = Self {
            pass: r.read_bool()?,
            reasons: r.read()?,
            error: r.read()?,
            lens: r.read()?,
            lens_source: r.read()?,
            width: r.read_u32()?,
            height: r.read_u32()?,
            fx: r.read()?,
            fy: r.read()?,
            cx: r.read()?,
            cy: r.read()?,
            distortion: r.read()?,
            fov_horizontal_deg: r.read()?,
            fov_vertical_deg: r.read()?,
            fov_diagonal_deg: r.read()?,
            views: r.read_u32()?,
            rms_px: r.read_f64()?,
            mean_px: r.read_f64()?,
            held_out_px: r.read()?,
            focal_sigma: r.read()?,
            principal_sigma_px: match r.read_u8()? {
                0 => None,
                1 => Some([r.read_f64()?, r.read_f64()?]),
                _ => return None,
            },
            focal_asymmetry: r.read_f64()?,
            iterations: r.read_u32()?,
            converged: r.read_bool()?,
            per_view: r.read()?,
            coverage: r.read()?,
            tilt_max_deg: r.read_f64()?,
            tilt_spread_deg: r.read_f64()?,
        };
        Some((report, r.consumed()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{KnownTagValue, Pose3};
    use crate::wire_forms::assert_round_trip;

    /// `{views: [3, 7]}` as a host writes it from the type expression.
    fn host_bytes(ids: &[i64]) -> Vec<u8> {
        let mut bytes = (ids.len() as u32).to_le_bytes().to_vec();
        for id in ids {
            bytes.extend_from_slice(&id.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn view_ids_round_trip() {
        assert_round_trip(&CalibrationViewIds { views: vec![] });
        assert_round_trip(&CalibrationViewIds {
            views: vec![0, 3, 7, u32::MAX],
        });
    }

    /// The form is the host's: what daedalusd writes for `{views: list<int>}`
    /// reads back, and what the plugin writes is those same bytes.
    #[test]
    fn view_ids_are_the_bytes_a_host_writes() {
        let bytes = host_bytes(&[3, 7]);
        let ids = CalibrationViewIds::read_cell(&bytes).expect("host bytes read");
        assert_eq!(ids.views, vec![3, 7]);
        let mut out = vec![0u8; ids.cell_len()];
        assert_eq!(ids.write_cell(&mut out), bytes.len());
        assert_eq!(out, bytes);
    }

    #[test]
    fn targets_round_trip() {
        let chessboard = CalibrationTarget {
            kind: TargetKind::Chessboard,
            cols: 9,
            rows: 6,
            square_m: 0.025,
            ..CalibrationTarget::default()
        };
        assert_round_trip(&chessboard);
        assert_round_trip(&CalibrationTarget {
            kind: TargetKind::Charuco,
            squares_x: 7,
            squares_y: 5,
            square_m: 0.04,
            marker_m: 0.03,
            dictionary: Dictionary::Aruco4x4_50,
            ..CalibrationTarget::default()
        });
        assert_round_trip(&CalibrationTarget {
            kind: TargetKind::Tags,
            tag_size_m: 0.1651,
            layout: Some(KnownTagPoses {
                tags: vec![KnownTagValue {
                    id: 3,
                    side: 0.1651,
                    reference_from_tag: Pose3::default(),
                    placement_covariance: None,
                    placement_sigma_m: Some(0.01),
                    placement_sigma_rad: None,
                }],
            }),
            ..CalibrationTarget::default()
        });
    }

    /// A kind no target has, or a count outside `u32`, is refused.
    #[test]
    fn targets_with_unknown_names_or_counts_are_refused() {
        let target = CalibrationTarget::default();
        let mut bytes = vec![0u8; target.cell_len()];
        target.write_cell(&mut bytes);
        let mut unknown = bytes.clone();
        // The kind is a 4-byte length and then its name ("tags"): spell another.
        unknown[4] = b'x';
        assert!(CalibrationTarget::read_cell(&unknown).is_none());
        let mut negative = bytes;
        let cols = 4 + "tags".len();
        negative[cols..cols + 8].copy_from_slice(&(-1i64).to_le_bytes());
        assert!(CalibrationTarget::read_cell(&negative).is_none());
    }

    #[test]
    fn outputs_round_trip() {
        assert_round_trip(&CalibrationFrameView::default());
        assert_round_trip(&CalibrationFrameView {
            stamp: crate::types::FrameStamp {
                timestamp_ns: 1_764_892_800_123_456_789,
                sequence: 4_321,
            },
            detected: true,
            targets: 1,
            corner_count: 54,
            accepted: true,
            acceptable: true,
            accepted_count: 3,
            view_id: Some(2),
            cells_added: 5,
            sharpness: 0.31,
            reason: Some("duplicate_pose".into()),
        });
        let coverage = CalibrationCoverage {
            grid: 2,
            cells: 3,
            counts: vec![vec![0, 3], vec![5, 2]],
        };
        assert_round_trip(&coverage);
        assert_round_trip(&CalibrationReport::default());
        assert_round_trip(&CalibrationReport {
            pass: false,
            reasons: vec!["the fit gave a non-finite fx".into()],
            error: None,
            lens: "fisheye".into(),
            lens_source: "chosen".into(),
            width: 1280,
            height: 800,
            fx: Some(431.2),
            fy: Some(431.0),
            cx: Some(641.5),
            cy: None,
            distortion: vec![-0.035, 0.004, -0.001, 0.0002],
            fov_horizontal_deg: Some(172.4),
            fov_vertical_deg: None,
            fov_diagonal_deg: Some(201.3),
            views: 40,
            rms_px: 0.1755,
            mean_px: 0.169,
            held_out_px: Some(0.191),
            focal_sigma: None,
            principal_sigma_px: Some([3.5, 3.25]),
            focal_asymmetry: 0.0005,
            iterations: 35,
            converged: true,
            per_view: vec![ViewRms {
                view_id: 0,
                tag: 1,
                rms_px: 0.298,
                camera_from_target: Pose3 {
                    translation: crate::types::Vector3 {
                        x: 0.05,
                        y: -0.02,
                        z: 0.6,
                    },
                    ..Pose3::default()
                },
            }],
            coverage,
            tilt_max_deg: 64.05,
            tilt_spread_deg: 41.73,
        });
    }

    /// An id no view can have is refused, never wrapped onto another view.
    #[test]
    fn view_ids_outside_u32_are_refused() {
        assert!(CalibrationViewIds::read_cell(&host_bytes(&[-1])).is_none());
        assert!(CalibrationViewIds::read_cell(&host_bytes(&[1 << 32])).is_none());
        let mut extra = host_bytes(&[1]);
        extra.push(0);
        assert!(CalibrationViewIds::read_cell(&extra).is_none());
    }
}
