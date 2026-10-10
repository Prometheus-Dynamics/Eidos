//! Undistortion maps through the existing remap: straight lines come out
//! straight, the map inverts through the calibration, and the remap matches
//! a scalar bilinear oracle for luma and packed colour.
use super::*;
use crate::{undistort_frame, undistort_remap_plan};
use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, NewCamera,
    PixelCoordinate, UndistortRemap, distort_norm,
};

const SIZE: (u32, u32) = (1280, 800);
const LINE_SIGMA: f64 = 1.0;

fn calibrations() -> [CameraCalibration; 2] {
    [
        CameraCalibration {
            intrinsics: CameraIntrinsics::new(900.0, 900.0, 639.5, 399.5),
            distortion: DistortionCoefficients {
                k1: -0.28,
                k2: 0.09,
                k3: -0.012,
                p1: 0.0007,
                p2: -0.0004,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        },
        CameraCalibration {
            intrinsics: CameraIntrinsics::new(500.0, 500.0, 639.5, 399.5),
            distortion: DistortionCoefficients {
                k1: 0.03,
                k2: -0.008,
                k3: 0.0015,
                k4: -0.0003,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 5,
            lens_model: LensModel::Fisheye,
        },
    ]
}

/// A straight line in the output camera: horizontal at row `v`, or vertical
/// at column `u`.
#[derive(Clone, Copy)]
enum Line {
    Horizontal(f64),
    Vertical(f64),
}

/// Source-pixel positions of a straight output-camera line through the
/// forward lens model, sampled every 0.1 output pixel.
fn distorted_curve(
    calibration: &CameraCalibration,
    new_camera: CameraIntrinsics,
    line: Line,
) -> Vec<(f64, f64)> {
    let mut curve = Vec::new();
    for step in 0..12800 {
        let t = f64::from(step) * 0.1;
        let pixel = match line {
            Line::Horizontal(v) => PixelCoordinate { u: t, v },
            Line::Vertical(u) => PixelCoordinate { u, v: t },
        };
        let normalized = new_camera.normalize(pixel);
        let distorted = distort_norm(normalized, calibration.distortion, calibration.lens_model);
        let source = calibration.intrinsics.project_normalized(distorted);
        curve.push((source.u, source.v));
    }
    curve
}

/// Renders the distorted image of the lines: a Gaussian ridge of width
/// [`LINE_SIGMA`] splatted along each curve (maximum over the splats).
fn render_distorted(
    calibration: &CameraCalibration,
    new_camera: CameraIntrinsics,
    lines: &[Line],
) -> Vec<u8> {
    let (width, height) = (SIZE.0 as usize, SIZE.1 as usize);
    let mut image = vec![0u8; width * height];
    for &line in lines {
        for (u, v) in distorted_curve(calibration, new_camera, line) {
            let (cx, cy) = (u.round() as i64, v.round() as i64);
            for y in (cy - 3)..=(cy + 3) {
                for x in (cx - 3)..=(cx + 3) {
                    if x < 0 || y < 0 || x >= width as i64 || y >= height as i64 {
                        continue;
                    }
                    let d2 = (x as f64 - u).powi(2) + (y as f64 - v).powi(2);
                    let value =
                        (255.0 * (-d2 / (2.0 * LINE_SIGMA * LINE_SIGMA)).exp()).round() as u8;
                    let pixel = &mut image[y as usize * width + x as usize];
                    *pixel = (*pixel).max(value);
                }
            }
        }
    }
    image
}

/// Least-squares line `y = a + b x` and the largest absolute residual.
fn fit_line(points: &[(f64, f64)]) -> (f64, f64, f64) {
    let n = points.len() as f64;
    let sx: f64 = points.iter().map(|p| p.0).sum();
    let sy: f64 = points.iter().map(|p| p.1).sum();
    let sxx: f64 = points.iter().map(|p| p.0 * p.0).sum();
    let sxy: f64 = points.iter().map(|p| p.0 * p.1).sum();
    let b = (n * sxy - sx * sy) / (n * sxx - sx * sx);
    let a = (sy - b * sx) / n;
    let residual = points
        .iter()
        .map(|p| (p.1 - (a + b * p.0)).abs())
        .fold(0.0, f64::max);
    (a, b, residual)
}

/// Intensity-weighted centre of each output column (horizontal lines) or
/// row (vertical lines), in a window of +-5 around the expected position.
/// Columns or rows within 8 of a crossing line are skipped.
fn measured_centres(image: &[u8], line: Line, crossings: &[f64]) -> Vec<(f64, f64)> {
    let (width, height) = (SIZE.0 as usize, SIZE.1 as usize);
    let mut centres = Vec::new();
    match line {
        Line::Horizontal(v) => {
            for u in 60..(width - 60) {
                if crossings.iter().any(|c| (u as f64 - c).abs() < 8.0) {
                    continue;
                }
                let (mut sum, mut moment) = (0.0, 0.0);
                for y in (v as usize - 5)..=(v as usize + 5) {
                    let w = f64::from(image[y * width + u]);
                    sum += w;
                    moment += w * y as f64;
                }
                centres.push((u as f64, moment / sum));
            }
        }
        Line::Vertical(u) => {
            for v in 60..(height - 60) {
                if crossings.iter().any(|c| (v as f64 - c).abs() < 8.0) {
                    continue;
                }
                let (mut sum, mut moment) = (0.0, 0.0);
                for x in (u as usize - 5)..=(u as usize + 5) {
                    let w = f64::from(image[v * width + x]);
                    sum += w;
                    moment += w * x as f64;
                }
                centres.push((v as f64, moment / sum));
            }
        }
    }
    centres
}

#[test]
fn straight_lines_come_out_straight_for_both_lens_models() {
    let horizontal = [180.0, 420.0, 660.0];
    let vertical = [330.0, 650.0, 960.0];
    let lines: Vec<Line> = horizontal
        .iter()
        .map(|&v| Line::Horizontal(v))
        .chain(vertical.iter().map(|&u| Line::Vertical(u)))
        .collect();
    for calibration in calibrations() {
        let map = UndistortRemap::build(
            &calibration,
            SIZE,
            SIZE,
            NewCamera::Balanced { balance: 0.0 },
        )
        .expect("map");
        let new_camera = map.new_intrinsics;
        let plan = undistort_remap_plan(&map).expect("plan");
        let distorted = render_distorted(&calibration, new_camera, &lines);

        // The source lines must be visibly curved, or the test proves nothing.
        let curved = distorted_curve(&calibration, new_camera, Line::Horizontal(180.0));
        let (_, _, bend) = fit_line(&curved);
        assert!(
            bend > 2.0,
            "{:?}: source line only bends {bend} px",
            calibration.lens_model
        );

        let src = luma_frame(SIZE.0, SIZE.1, 0, &distorted);
        let mut dst = luma_frame(SIZE.0, SIZE.1, 0, &vec![0; (SIZE.0 * SIZE.1) as usize]);
        undistort_frame(
            &mut Remapper::new(),
            &src,
            &mut dst,
            &plan,
            Interpolation::Linear,
        )
        .expect("undistort");
        let out = visible_luma_bytes(&dst, SIZE.0 as usize, SIZE.1 as usize);

        for &v in &horizontal {
            let centres = measured_centres(&out, Line::Horizontal(v), &vertical);
            let (_, slope, residual) = fit_line(&centres);
            let offset = centres.iter().map(|c| (c.1 - v).abs()).fold(0.0, f64::max);
            assert!(
                residual < 0.1,
                "{:?} h{v}: residual {residual}",
                calibration.lens_model
            );
            assert!(
                slope.abs() < 1e-3,
                "{:?} h{v}: slope {slope}",
                calibration.lens_model
            );
            assert!(
                offset < 0.1,
                "{:?} h{v}: offset {offset}",
                calibration.lens_model
            );
        }
        for &u in &vertical {
            let centres = measured_centres(&out, Line::Vertical(u), &horizontal);
            let (_, slope, residual) = fit_line(&centres);
            let offset = centres.iter().map(|c| (c.1 - u).abs()).fold(0.0, f64::max);
            assert!(
                residual < 0.1,
                "{:?} v{u}: residual {residual}",
                calibration.lens_model
            );
            assert!(
                slope.abs() < 1e-3,
                "{:?} v{u}: slope {slope}",
                calibration.lens_model
            );
            assert!(
                offset < 0.1,
                "{:?} v{u}: offset {offset}",
                calibration.lens_model
            );
        }
    }
}

fn pattern(y: usize, x: usize, channel: usize) -> u8 {
    ((y * 13 + x * 7 + channel * 31 + (x * y) % 17) % 256) as u8
}

/// The scalar bilinear oracle: clamp border, `f32` fractions, round half away
/// from zero, for `channels` interleaved bytes per pixel.
fn linear_clamp_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    channels: usize,
    map: &[PointF],
) -> Vec<u8> {
    let mut out = vec![0u8; map.len() * channels];
    let clamp = |x: i32, y: i32, c: usize| {
        let x = x.clamp(0, width as i32 - 1) as usize;
        let y = y.clamp(0, height as i32 - 1) as usize;
        f32::from(src[(y * width + x) * channels + c])
    };
    for (index, point) in map.iter().enumerate() {
        let x0 = point.x.floor() as i32;
        let y0 = point.y.floor() as i32;
        let wx = point.x - x0 as f32;
        let wy = point.y - y0 as f32;
        for c in 0..channels {
            // The same fused operation order as the crate's bilinear taps.
            let p00 = clamp(x0, y0, c);
            let p10 = clamp(x0 + 1, y0, c);
            let p01 = clamp(x0, y0 + 1, c);
            let p11 = clamp(x0 + 1, y0 + 1, c);
            let top = p00.mul_add(1.0 - wx, p10 * wx);
            let bottom = p01.mul_add(1.0 - wx, p11 * wx);
            let value = top.mul_add(1.0 - wy, bottom * wy);
            out[index * channels + c] = value.round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

#[test]
fn undistortion_remap_matches_the_scalar_oracle_for_luma_and_packed_colour() {
    let (w, h) = (SIZE.0 as usize, SIZE.1 as usize);
    for calibration in calibrations() {
        let map = UndistortRemap::build(
            &calibration,
            SIZE,
            SIZE,
            NewCamera::Balanced { balance: 0.5 },
        )
        .expect("map");
        let plan = undistort_remap_plan(&map).expect("plan");
        let mut remapper = Remapper::new();

        let luma_src: Vec<u8> = (0..h)
            .flat_map(|y| (0..w).map(move |x| pattern(y, x, 0)))
            .collect();
        let src = luma_frame(SIZE.0, SIZE.1, 0, &luma_src);
        let mut dst = luma_frame(SIZE.0, SIZE.1, 0, &vec![0; w * h]);
        undistort_frame(&mut remapper, &src, &mut dst, &plan, Interpolation::Linear).expect("luma");
        let expected = linear_clamp_oracle(&luma_src, w, h, 1, &map_points(&map));
        let got = visible_luma_bytes(&dst, w, h);
        let diffs: Vec<usize> = (0..expected.len())
            .filter(|&i| got[i] != expected[i])
            .collect();
        assert!(
            diffs.is_empty(),
            "{:?}: luma remap differs from the oracle at {} pixels",
            calibration.lens_model,
            diffs.len()
        );

        let mut rgba_src = FrameFixture::new(FixtureSize {
            width: SIZE.0,
            height: SIZE.1,
        })
        .format(FixtureFormat::Rgba)
        .build()
        .expect("rgba src");
        let packed: Vec<u8> = (0..h)
            .flat_map(|y| (0..w).flat_map(move |x| (0..4).map(move |c| pattern(y, x, c))))
            .collect();
        rgba_src
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                row.data()
                    .copy_from_slice(&packed[y * w * 4..(y + 1) * w * 4]);
            });
        let mut rgba_dst = FrameFixture::new(FixtureSize {
            width: SIZE.0,
            height: SIZE.1,
        })
        .format(FixtureFormat::Rgba)
        .build()
        .expect("rgba dst");
        undistort_frame(
            &mut remapper,
            &rgba_src,
            &mut rgba_dst,
            &plan,
            Interpolation::Linear,
        )
        .expect("packed");
        let expected = linear_clamp_oracle(&packed, w, h, 4, &map_points(&map));
        assert!(
            visible_plane_bytes(&rgba_dst, w * 4, h) == expected,
            "{:?}: rgba",
            calibration.lens_model
        );
    }
}

fn map_points(map: &UndistortRemap) -> Vec<PointF> {
    map.points
        .iter()
        .map(|p| PointF { x: p[0], y: p[1] })
        .collect()
}
