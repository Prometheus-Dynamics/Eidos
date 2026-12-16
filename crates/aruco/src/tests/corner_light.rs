//! The refiner in linear light ([`InputTransfer`]): a blurred step rendered
//! in light and stored gamma-encoded refines onto its true edge when the
//! refiner knows the curve, and inside it when it reads the codes; codes
//! read as they are (unknown colour space, `Linear`, or a caller's identity
//! table) give the refiner's results bit for bit.

use crate::{
    ArucoQuad, ArucoQuads, CornerRefineQuadsArgs, CornerRefiner, CornerRefinerConfig,
    InputTransfer, LinearizationTable, PointF, PointI, RefinedCorners,
};
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, FrameLeaseCompat as _, MediaFormat, Resolution,
};

const EXTENT: usize = 200;

/// A dark square of `side` px rotated `angle` degrees about the frame's
/// centre, in light (`black`, `white` in 0..1): 8x8 area samples a pixel,
/// then a Gaussian blur of `sigma` px. Returns the light and the corners.
fn render(side: f64, angle: f64, sigma: f64, black: f64, white: f64) -> (Vec<f64>, [PointF; 4]) {
    let c = EXTENT as f64 * 0.5 + 0.3;
    let (s, co) = angle.to_radians().sin_cos();
    let h = side * 0.5;
    let corners =
        [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(u, v)| (c + co * u - s * v, c + s * u + co * v));
    let inside = |x: f64, y: f64| {
        let (dx, dy) = (x - c, y - c);
        let (u, v) = (co * dx + s * dy, -s * dx + co * dy);
        u.abs() < h && v.abs() < h
    };
    let mut img = vec![0.0f64; EXTENT * EXTENT];
    for y in 0..EXTENT {
        for x in 0..EXTENT {
            let mut dark = 0u32;
            for sy in 0..8 {
                for sx in 0..8 {
                    let px = x as f64 + (f64::from(sx) + 0.5) / 8.0 - 0.5;
                    let py = y as f64 + (f64::from(sy) + 0.5) / 8.0 - 0.5;
                    dark += u32::from(inside(px, py));
                }
            }
            let k = f64::from(dark) / 64.0;
            img[y * EXTENT + x] = black * k + white * (1.0 - k);
        }
    }
    let reach = (4.0 * sigma).ceil() as isize;
    let kernel: Vec<f64> = (-reach..=reach)
        .map(|i| (-(i as f64).powi(2) / (2.0 * sigma * sigma)).exp())
        .collect();
    let norm: f64 = kernel.iter().sum();
    let at = |i: isize| i.clamp(0, EXTENT as isize - 1) as usize;
    for pass in 0..2 {
        let src = img.clone();
        for y in 0..EXTENT {
            for x in 0..EXTENT {
                let mut sum = 0.0;
                for (k, w) in kernel.iter().enumerate() {
                    let o = k as isize - reach;
                    sum += w * if pass == 0 {
                        src[y * EXTENT + at(x as isize + o)]
                    } else {
                        src[at(y as isize + o) * EXTENT + x]
                    };
                }
                img[y * EXTENT + x] = sum / norm;
            }
        }
    }
    let corners = corners.map(|(x, y)| PointF {
        x: x as f32,
        y: y as f32,
    });
    (img, corners)
}

fn srgb_encode(l: f64) -> f64 {
    if l <= 0.003_130_8 {
        12.92 * l
    } else {
        1.055 * l.powf(1.0 / 2.4) - 0.055
    }
}

fn frame(codes: &[u8], color: ColorSpace) -> FrameLease {
    let res = Resolution::new(EXTENT as u32, EXTENT as u32).expect("res");
    let format = MediaFormat::new(FourCc::GREY, res, color, ColorRange::Full);
    let mut frame = eidos_core::allocate_host_frame(format, 0, None, None).expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[..EXTENT].copy_from_slice(&codes[y * EXTENT..(y + 1) * EXTENT]);
        });
    frame
}

fn refine(frame: &FrameLease, coarse: [PointF; 4], config: CornerRefinerConfig) -> [PointF; 4] {
    let quad = ArucoQuad {
        corners: coarse.map(|p| PointI {
            x: p.x.round() as i32,
            y: p.y.round() as i32,
        }),
    };
    let mut out = RefinedCorners::default();
    CornerRefiner::new(config)
        .apply_quads_into(
            CornerRefineQuadsArgs {
                frame: frame.into(),
                quads: &ArucoQuads { items: vec![quad] },
            },
            &mut out,
        )
        .expect("refine");
    assert!(out.items[0].refined, "not refined");
    out.items[0].corners
}

/// The mean outward shift of the refined square's edges, px: each corner of
/// a square moves `sqrt(2)` times its edges' shift along its diagonal.
fn edge_shift(got: [PointF; 4], truth: [PointF; 4]) -> f64 {
    let c = truth.iter().fold((0.0, 0.0), |a, p| {
        (a.0 + f64::from(p.x) * 0.25, a.1 + f64::from(p.y) * 0.25)
    });
    let r = |p: PointF| (f64::from(p.x) - c.0).hypot(f64::from(p.y) - c.1);
    let mut sum = 0.0;
    for t in truth {
        let g = got
            .iter()
            .copied()
            .min_by(|a, b| {
                let d = |p: &PointF| (p.x - t.x).hypot(p.y - t.y);
                d(a).total_cmp(&d(b))
            })
            .expect("corner");
        sum += r(g) - r(t);
    }
    sum * 0.25 / core::f64::consts::SQRT_2
}

fn with(input_transfer: InputTransfer) -> CornerRefinerConfig {
    CornerRefinerConfig {
        input_transfer,
        ..CornerRefinerConfig::DEFAULT
    }
}

#[test]
fn srgb_frames_refine_onto_the_edge_in_light() {
    // Sides on the gradient-centroid polish (40, 64 px) and the lobe polish
    // (96, 120 px); blur 0.6 to 1.0 px.
    for (side, angle, sigma) in [
        (40.0, 17.0, 0.6),
        (64.0, 31.0, 0.8),
        (96.0, 9.0, 0.7),
        (120.0, 23.0, 1.0),
    ] {
        let (light, truth) = render(side, angle, sigma, 0.03, 0.8);
        let codes: Vec<u8> = light
            .iter()
            .map(|&l| (srgb_encode(l) * 255.0).round() as u8)
            .collect();
        let coarse = truth.map(|p| PointF {
            x: p.x + 0.8,
            y: p.y - 0.6,
        });
        let srgb = frame(&codes, ColorSpace::Srgb);
        let unknown = frame(&codes, ColorSpace::Unknown);
        let in_light = edge_shift(refine(&srgb, coarse, CornerRefinerConfig::DEFAULT), truth);
        let forced = edge_shift(refine(&unknown, coarse, with(InputTransfer::Srgb)), truth);
        let codes_read = edge_shift(
            refine(&unknown, coarse, CornerRefinerConfig::DEFAULT),
            truth,
        );
        assert!(
            in_light.abs() <= 0.03,
            "side {side}: sRGB frame edge {in_light:+.4} px"
        );
        assert_eq!(in_light, forced, "side {side}: from the frame vs forced");
        assert!(
            codes_read < -0.08,
            "side {side}: codes read as they are should sit inside, {codes_read:+.4} px"
        );
    }
}

#[test]
fn codes_read_as_they_are_give_the_same_corners() {
    let (light, truth) = render(72.0, 13.0, 0.8, 0.05, 0.85);
    let codes: Vec<u8> = light
        .iter()
        .map(|&l| (srgb_encode(l) * 255.0).round() as u8)
        .collect();
    let coarse = truth.map(|p| PointF {
        x: p.x - 0.7,
        y: p.y + 0.9,
    });
    let identity: [f32; 256] = core::array::from_fn(|c| c as f32);
    let identity: &'static LinearizationTable =
        Box::leak(Box::new(LinearizationTable::new(&identity).expect("table")));
    for config in [CornerRefinerConfig::DEFAULT, CornerRefinerConfig::FAST] {
        let unknown = frame(&codes, ColorSpace::Unknown);
        let srgb = frame(&codes, ColorSpace::Srgb);
        let want = refine(&unknown, coarse, config);
        let linear = CornerRefinerConfig {
            input_transfer: InputTransfer::Linear,
            ..config
        };
        let table = CornerRefinerConfig {
            input_transfer: InputTransfer::Table(identity),
            ..config
        };
        assert_eq!(
            refine(&srgb, coarse, linear),
            want,
            "Linear on an sRGB frame"
        );
        assert_eq!(
            refine(&unknown, coarse, linear),
            want,
            "Linear on an unknown frame"
        );
        // The table walks with an identity table are the code walks bit for
        // bit, whichever backend runs the code walks.
        assert_eq!(refine(&unknown, coarse, table), want, "identity table");
    }
}

#[test]
fn a_black_level_pedestal_moves_no_edge() {
    let (light, truth) = render(56.0, 21.0, 0.7, 0.15, 0.8);
    let codes: Vec<u8> = light.iter().map(|&l| (l * 255.0).round() as u8).collect();
    let raised: Vec<u8> = codes.iter().map(|&c| c + 16).collect();
    let coarse = truth.map(|p| PointF {
        x: p.x + 0.5,
        y: p.y + 0.7,
    });
    let config = with(InputTransfer::Linear);
    let base = refine(&frame(&codes, ColorSpace::Unknown), coarse, config);
    let lifted = refine(&frame(&raised, ColorSpace::Unknown), coarse, config);
    for (a, b) in base.iter().zip(&lifted) {
        assert!(
            (a.x - b.x).hypot(a.y - b.y) < 1e-3,
            "pedestal moved {a:?} to {b:?}"
        );
    }
    assert!(
        edge_shift(base, truth).abs() <= 0.03,
        "{}",
        edge_shift(base, truth)
    );
}
