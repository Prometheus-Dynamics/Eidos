//! Target detection for a calibration session: a frame in, the target's
//! views out, one [`TargetView`] per board or tag.
//!
//! - A chessboard or ChArUco board is one view per frame: its detected corners
//!   with their object points (see [`super::view`]).
//! - Tags without a layout are one view per tag: the tag's four corners with
//!   its own square's object points, as the live self-calibration takes them.
//! - Tags with a layout are one view per frame: every detected tag of the
//!   layout, its corners at their layout positions in the layout's plane.
//!   Several tags in one view fix the lens far better than one tag does.
//!
//! Each view carries its edge sharpness, measured on the frame's luma under
//! its corners, for the session's blur check.

use super::image::ChessboardScratch;
use super::view::{charuco_view, chessboard_view};
use super::{CharucoBoard, CharucoDetector, ChessboardBoard, ChessboardDetector};
use crate::EidosResult;
use crate::aruco::{TrackedTagArgs, TrackedTagDetector, TrackedTagOutput};
use crate::catalog::TrackedDetectorParams;
use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::{
    CalibrationPointPair, PixelCoordinate, Point2, TargetView, square_object_corners,
};
use eidos_core::catalog::OpParams;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{FrameLease, FrameRef};
use eidos_frame::BorrowedLuma;

/// The target a session detects.
#[derive(Clone, Debug, PartialEq)]
pub enum TargetSpec {
    Chessboard(ChessboardBoard),
    Charuco(CharucoBoard),
    /// Tags of `tag_size` metres (a square's side). With a `layout`, only its
    /// tags count, at their layout corners; otherwise each tag is its own
    /// square.
    Tags {
        dictionary: ArucoDictionaryKind,
        tag_size: f64,
        layout: Option<Vec<LayoutTag>>,
    },
}

/// One tag of a layout: its id and its corners in the layout's plane, in the
/// tag's corner order (top-left, top-right, bottom-right, bottom-left).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutTag {
    pub id: u32,
    pub corners: [Point2; 4],
}

/// Detects a [`TargetSpec`] frame by frame.
pub struct TargetDetector {
    spec: TargetSpec,
    chessboard: Option<(ChessboardDetector, ChessboardScratch)>,
    charuco: Option<CharucoDetector>,
    tags: Option<(TrackedTagDetector, TrackedTagOutput)>,
}

impl TargetDetector {
    pub fn new(spec: TargetSpec) -> Self {
        let (chessboard, charuco, tags) = match &spec {
            TargetSpec::Chessboard(board) => (
                Some((
                    ChessboardDetector::new(*board),
                    ChessboardScratch::default(),
                )),
                None,
                None,
            ),
            TargetSpec::Charuco(board) => (None, Some(CharucoDetector::new(board.clone())), None),
            TargetSpec::Tags { dictionary, .. } => {
                let mut params = TrackedDetectorParams::from_params(&[]);
                params.dictionary = *dictionary;
                (
                    None,
                    None,
                    Some((params.detector(), TrackedTagOutput::default())),
                )
            }
        };
        Self {
            spec,
            chessboard,
            charuco,
            tags,
        }
    }

    pub fn spec(&self) -> &TargetSpec {
        &self.spec
    }

    /// Forgets the tags' tracks (between unrelated images).
    pub fn reset(&mut self) {
        if let Some((detector, _)) = self.tags.as_mut() {
            detector.reset();
        }
    }

    /// The target's views in one frame. `frame` is the one-byte luma frame;
    /// `level` is its half-size pyramid level (the tags' threshold plane,
    /// used by the tag detector only).
    pub fn detect(
        &mut self,
        frame: &FrameLease,
        level: &FrameLease,
    ) -> EidosResult<Vec<TargetView>> {
        self.detect_ref(frame.into(), level.into())
    }

    /// [`TargetDetector::detect`] on borrowed views of the frame and its
    /// level ([`FrameRef`]: a frame of any pool or build, read in place).
    pub fn detect_ref(
        &mut self,
        frame: FrameRef<'_>,
        level: FrameRef<'_>,
    ) -> EidosResult<Vec<TargetView>> {
        match &self.spec {
            TargetSpec::Chessboard(board) => {
                let Some((detector, scratch)) = self.chessboard.as_mut() else {
                    return Ok(Vec::new());
                };
                let Some(found) = detector.detect_frame_ref_with_scratch(&frame, scratch)? else {
                    return Ok(Vec::new());
                };
                let Some(view) = chessboard_view(*board, &found) else {
                    return Ok(Vec::new());
                };
                let luma = BorrowedLuma::from_frame_ref(frame)?;
                Ok(vec![TargetView {
                    tag: 0,
                    sharpness: sharpness(&luma, &found.corners),
                    points: view.points,
                }])
            }
            TargetSpec::Charuco(board) => {
                let Some(detector) = self.charuco.as_mut() else {
                    return Ok(Vec::new());
                };
                let Some(found) = detector.detect_ref(&frame)? else {
                    return Ok(Vec::new());
                };
                let view = charuco_view(board, &found);
                let positions: Vec<PixelCoordinate> =
                    found.corners.iter().map(|c| c.position).collect();
                let luma = BorrowedLuma::from_frame_ref(frame)?;
                Ok(vec![TargetView {
                    tag: 0,
                    sharpness: sharpness(&luma, &positions),
                    points: view.points,
                }])
            }
            TargetSpec::Tags {
                tag_size, layout, ..
            } => {
                let Some((detector, out)) = self.tags.as_mut() else {
                    return Ok(Vec::new());
                };
                detector.apply_into(TrackedTagArgs { frame, level }, out)?;
                let luma = BorrowedLuma::from_frame_ref(frame)?;
                let object = square_object_corners(*tag_size);
                let mut views = Vec::new();
                let mut layout_points = Vec::new();
                let mut layout_sharpness = Vec::new();
                for (detection, refined) in out.validated.kept.items.iter().zip(&out.refined.items)
                {
                    let image = refined.corners.map(|p| PixelCoordinate {
                        u: f64::from(p.x),
                        v: f64::from(p.y),
                    });
                    let sharp = sharpness(&luma, &image);
                    match layout {
                        None => {
                            let points = (0..4)
                                .map(|i| {
                                    pair(
                                        Point2 {
                                            x: object[i].x,
                                            y: object[i].y,
                                        },
                                        image[i],
                                    )
                                })
                                .collect();
                            views.push(TargetView {
                                tag: detection.id,
                                points,
                                sharpness: sharp,
                            });
                        }
                        Some(layout) => {
                            let Some(tag) = layout.iter().find(|t| t.id == detection.id) else {
                                continue;
                            };
                            layout_points.extend((0..4).map(|i| pair(tag.corners[i], image[i])));
                            layout_sharpness.push(sharp);
                        }
                    }
                }
                if layout.is_some() && !layout_points.is_empty() {
                    let sharpness =
                        layout_sharpness.iter().sum::<f64>() / layout_sharpness.len().max(1) as f64;
                    views.push(TargetView {
                        tag: 0,
                        points: layout_points,
                        sharpness,
                    });
                }
                Ok(views)
            }
        }
    }
}

fn pair(object: Point2, image: PixelCoordinate) -> CalibrationPointPair {
    CalibrationPointPair {
        object,
        image: Point2 {
            x: image.u,
            y: image.v,
        },
    }
}

/// Edge sharpness of a view: the peak central gradient over the pixels in the
/// corners' box, divided by the box's contrast. A sharp edge changes
/// over one pixel, a blurred one over several, so its peak gradient is lower
/// for the same contrast (the total change across an edge is the same either
/// way, which is why the mean would not tell). About 1 is a one-pixel edge; 0 for a
/// box too small or too flat to tell.
pub fn sharpness(luma: &BorrowedLuma<'_>, corners: &[PixelCoordinate]) -> f64 {
    let (width, height) = (luma.width() as i64, luma.height() as i64);
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for c in corners {
        x0 = x0.min(c.u);
        y0 = y0.min(c.v);
        x1 = x1.max(c.u);
        y1 = y1.max(c.v);
    }
    let x0 = (x0.floor() as i64).max(1);
    let y0 = (y0.floor() as i64).max(1);
    let x1 = (x1.ceil() as i64).min(width - 2);
    let y1 = (y1.ceil() as i64).min(height - 2);
    if x1 - x0 < 4 || y1 - y0 < 4 {
        return 0.0;
    }
    let stride = luma.stride();
    let at = |x: i64, y: i64| f64::from(luma.data()[y as usize * stride + x as usize]);
    let (mut peak, mut low, mut high) = (0.0f64, f64::MAX, f64::MIN);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let gx = at(x + 1, y) - at(x - 1, y);
            let gy = at(x, y + 1) - at(x, y - 1);
            peak = peak.max(gx.abs() + gy.abs());
            let v = at(x, y);
            low = low.min(v);
            high = high.max(v);
        }
    }
    let range = high - low;
    if range < 16.0 {
        return 0.0;
    }
    peak / range
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame with a vertical edge at `x = 16` from 40 to 200 (sharp), or
    /// spread over `blur` pixels (a linear ramp).
    fn edge_frame(blur: usize) -> (Vec<u8>, usize, usize) {
        let (width, height) = (32usize, 32usize);
        let mut data = vec![0u8; width * height];
        for y in 0..height {
            for x in 0..width {
                let value = if blur == 0 {
                    if x < 16 { 40 } else { 200 }
                } else {
                    let t = ((x as f64 - (16.0 - blur as f64 / 2.0)) / blur as f64).clamp(0.0, 1.0);
                    (40.0 + 160.0 * t) as u8
                };
                data[y * width + x] = value;
            }
        }
        (data, width, height)
    }

    #[test]
    fn sharpness_falls_as_an_edge_blurs() {
        let corners = [
            PixelCoordinate { u: 8.0, v: 8.0 },
            PixelCoordinate { u: 24.0, v: 8.0 },
            PixelCoordinate { u: 24.0, v: 24.0 },
            PixelCoordinate { u: 8.0, v: 24.0 },
        ];
        let measure = |blur: usize| {
            let (data, width, height) = edge_frame(blur);
            let luma = BorrowedLuma::grey(&data, width, height, width).expect("luma");
            sharpness(&luma, &corners)
        };
        let sharp = measure(0);
        let soft = measure(4);
        let softer = measure(10);
        assert!(sharp > soft && soft > softer, "{sharp} {soft} {softer}");
        assert!(softer > 0.0);
        assert!(
            (sharp - 1.0).abs() < 0.2,
            "a one-pixel edge reads about 1: {sharp}"
        );
    }

    #[test]
    fn a_flat_view_has_no_sharpness() {
        let data = vec![90u8; 32 * 32];
        let luma = BorrowedLuma::grey(&data, 32, 32, 32).expect("luma");
        let corners = [
            PixelCoordinate { u: 4.0, v: 4.0 },
            PixelCoordinate { u: 28.0, v: 4.0 },
            PixelCoordinate { u: 28.0, v: 28.0 },
            PixelCoordinate { u: 4.0, v: 28.0 },
        ];
        assert_eq!(sharpness(&luma, &corners), 0.0);
    }
}
