//! Synthetic-motion tests of the heading estimator: exact body rates and specific force of a
//! known motion, with gyro bias and white noise at the level of a MEMS IMU (0.44 deg/s and
//! 0.054 m/s^2 per sample at 1 kHz).

use super::*;

const G: f64 = 9.80665;
const RATE_HZ: u64 = 1000;
const STEP_NS: u64 = 1_000_000_000 / RATE_HZ;
const GYRO_SIGMA: f64 = 0.0077;
const ACCEL_SIGMA: f64 = 0.054;

/// Deterministic standard normal draws (xorshift64*, Box-Muller).
struct Noise(u64);

impl Noise {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let x = self.0.wrapping_mul(0x2545_f491_4f6c_dd1d);
        ((x >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        let (u1, u2) = (self.uniform(), self.uniform());
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }

    fn vec(&mut self, sigma: f64) -> [f64; 3] {
        [
            sigma * self.normal(),
            sigma * self.normal(),
            sigma * self.normal(),
        ]
    }
}

type Mat = [[f64; 3]; 3];

fn mat_mul(a: &Mat, b: &Mat) -> Mat {
    let mut out = [[0.0; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

fn transpose(a: &Mat) -> Mat {
    let mut out = [[0.0; 3]; 3];
    for (i, row) in a.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            out[j][i] = *v;
        }
    }
    out
}

fn rot_z(a: f64) -> Mat {
    let (s, c) = a.sin_cos();
    [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]]
}

fn rot_x(a: f64) -> Mat {
    let (s, c) = a.sin_cos();
    [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]]
}

fn apply(m: &Mat, v: [f64; 3]) -> [f64; 3] {
    mat_vec(&RotationMatrix3 { m: *m }, v)
}

/// A motion: world_from_board's yaw `psi(t)` about world up and tilt `theta(t)` about the
/// yawed x axis, with their rates; world_from_board = Rz(psi) Rx(theta).
struct Motion {
    psi: fn(f64) -> (f64, f64),
    theta: fn(f64) -> (f64, f64),
}

/// Samples of `motion` for `seconds` in the IMU axes of a chip mounted as `board_from_imu`,
/// with gyro bias `bias_imu` and noise. Accel in m/s^2, or in g with `in_g`.
fn samples(
    motion: &Motion,
    board_from_imu: &Mat,
    bias_imu: [f64; 3],
    seconds: f64,
    in_g: bool,
    seed: u64,
) -> Vec<(u64, [f64; 3], [f64; 3])> {
    let mut noise = Noise(seed);
    let n = (seconds * RATE_HZ as f64) as u64;
    (0..=n)
        .map(|k| {
            let t_ns = k * STEP_NS;
            let t = t_ns as f64 * 1e-9;
            let (psi, psi_dot) = (motion.psi)(t);
            let (theta, theta_dot) = (motion.theta)(t);
            let world_from_board = mat_mul(&rot_z(psi), &rot_x(theta));
            let world_from_imu = mat_mul(&world_from_board, board_from_imu);
            let imu_from_world = transpose(&world_from_imu);
            // World angular velocity: psi_dot about z plus theta_dot about the yawed x axis.
            let x_yawed = apply(&rot_z(psi), [1.0, 0.0, 0.0]);
            let omega_world = [
                theta_dot * x_yawed[0],
                theta_dot * x_yawed[1],
                psi_dot + theta_dot * x_yawed[2],
            ];
            let gyro_true = apply(&imu_from_world, omega_world);
            let accel_true = apply(&imu_from_world, [0.0, 0.0, G]);
            let gn = noise.vec(GYRO_SIGMA);
            let an = noise.vec(ACCEL_SIGMA);
            let unit = if in_g { 1.0 / G } else { 1.0 };
            (
                t_ns,
                [
                    gyro_true[0] + bias_imu[0] + gn[0],
                    gyro_true[1] + bias_imu[1] + gn[1],
                    gyro_true[2] + bias_imu[2] + gn[2],
                ],
                [
                    (accel_true[0] + an[0]) * unit,
                    (accel_true[1] + an[1]) * unit,
                    (accel_true[2] + an[2]) * unit,
                ],
            )
        })
        .collect()
}

fn angle_deg(a: [f64; 3], b: [f64; 3]) -> f64 {
    (dot(a, b) / (norm(a) * norm(b)))
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees()
}

/// Feeds every sample and checks the heading at each 60 Hz frame time (between samples) once
/// the first sample after it is in: the worst error in degrees against `psi`.
fn worst_heading_error_deg(
    est: &mut HeadingEstimator,
    s: &[(u64, [f64; 3], [f64; 3])],
    psi: fn(f64) -> (f64, f64),
) -> f64 {
    let psi0 = psi(0.0).0;
    let mut worst: f64 = 0.0;
    let mut frame_ns = 16_666_667u64;
    for &(t_ns, gyro, accel) in s {
        assert!(est.push(t_ns, gyro, accel));
        while frame_ns < t_ns {
            let got = est.estimate(frame_ns).heading_rad;
            let want = psi(frame_ns as f64 * 1e-9).0 - psi0;
            worst = worst.max((got - want).abs().to_degrees());
            frame_ns += 16_666_667;
        }
    }
    worst
}

const IDENTITY_MAT: Mat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// The chip's x axis points up: IMU x -> board z, IMU y -> board y, IMU z -> board -x.
const X_UP_MOUNT: Mat = [[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]];

#[test]
fn still_board_with_gyro_bias_learns_the_bias_and_holds_its_heading() {
    let bias = [0.004, -0.003, 0.002];
    let motion = Motion {
        psi: |_| (0.3, 0.0),
        theta: |_| (0.0, 0.0),
    };
    let s = samples(&motion, &IDENTITY_MAT, bias, 10.0, false, 7);
    let mut est = HeadingEstimator::default();
    let worst = worst_heading_error_deg(&mut est, &s, motion.psi);
    let learnt = est.gyro_bias_board().expect("bias learnt while still");
    for i in 0..3 {
        assert!(
            (learnt[i] - bias[i]).abs() < 5e-4,
            "bias {learnt:?} vs {bias:?}"
        );
    }
    // Unlearnt, the bias about up (0.002 rad/s) would turn the heading 1.15 deg in 10 s.
    assert!(worst < 0.05, "still heading moved {worst:.4} deg");
    let up = est.estimate(10_000_000_000).up_board;
    assert!(angle_deg(up, [0.0, 0.0, 1.0]) < 0.5, "up {up:?}");
}

#[test]
fn constant_yaw_rate_with_the_chip_x_axis_up_gives_the_turn_about_up() {
    // Still for 1 s, then 1 rad/s about up for 5 s. The chip's z is level, so a ZYX yaw
    // about it is no heading; the rate about up is all on the chip's x.
    fn psi(t: f64) -> (f64, f64) {
        if t < 1.0 { (0.0, 0.0) } else { (t - 1.0, 1.0) }
    }
    let motion = Motion {
        psi,
        theta: |_| (0.0, 0.0),
    };
    let bias = [0.003, 0.001, -0.004];
    // Accelerometer in g: the first sample picks the unit.
    let s = samples(&motion, &X_UP_MOUNT, bias, 6.0, true, 11);
    let mut est = HeadingEstimator::new(RotationMatrix3 { m: X_UP_MOUNT });
    let worst = worst_heading_error_deg(&mut est, &s, psi);
    assert!(worst < 0.3, "worst heading error {worst:.3} deg");
    let end = est.estimate(6_000_000_000);
    assert!((end.heading_rad - 5.0).abs().to_degrees() < 0.3, "{end:?}");
    assert!(angle_deg(end.up_board, [0.0, 0.0, 1.0]) < 0.5, "{end:?}");
    // The board-frame bias is the chip's turned by the mount.
    let learnt = est.gyro_bias_board().unwrap();
    let want = apply(&X_UP_MOUNT, bias);
    assert!(norm(sub(learnt, want)) < 5e-4, "{learnt:?} vs {want:?}");
}

#[test]
fn tilt_and_yaw_together_give_the_turn_about_up() {
    // Still for 1 s, then yawing (0.8 rad/s with a 1.3 rad/s wobble) while the board tilts
    // +-17 deg about its yawed x axis, on a mount turned about two axes.
    fn psi(t: f64) -> (f64, f64) {
        if t < 1.0 {
            (0.0, 0.0)
        } else {
            let u = t - 1.0;
            (
                0.8 * u + 0.5 * (1.3 * u).sin(),
                0.8 + 0.65 * (1.3 * u).cos(),
            )
        }
    }
    fn theta(t: f64) -> (f64, f64) {
        if t < 1.0 {
            (0.0, 0.0)
        } else {
            let u = t - 1.0;
            (0.3 * (0.7 * u).sin(), 0.21 * (0.7 * u).cos())
        }
    }
    let motion = Motion { psi, theta };
    let mount = mat_mul(&rot_x(2.2), &rot_z(-0.7));
    let s = samples(&motion, &mount, [-0.002, 0.004, 0.003], 9.0, false, 23);
    let mut est = HeadingEstimator::new(RotationMatrix3 { m: mount });
    let worst = worst_heading_error_deg(&mut est, &s, psi);
    assert!(worst < 0.3, "worst heading error {worst:.3} deg");
    // Up in the board frame at the end: world up seen from the tilted board.
    let t_end = 9.0;
    let want_up = apply(&transpose(&rot_x(theta(t_end).0)), [0.0, 0.0, 1.0]);
    let got = est.estimate(9_000_000_000).up_board;
    assert!(angle_deg(got, want_up) < 0.5, "up {got:?} vs {want_up:?}");
}

#[test]
fn stale_and_non_finite_samples_are_ignored_and_reset_forgets() {
    let mut est = HeadingEstimator::default();
    assert_eq!(est.estimate(0).status, HeadingStatus::NoSamples);
    assert!(
        !est.push(5, [0.0; 3], [0.0; 3]),
        "no acceleration for the first up"
    );
    assert!(est.push(10, [0.0, 0.0, 1.0], [0.0, 0.0, G]));
    assert!(
        !est.push(10, [0.0, 0.0, 1.0], [0.0, 0.0, G]),
        "same timestamp"
    );
    assert!(
        !est.push(9, [0.0, 0.0, 1.0], [0.0, 0.0, G]),
        "older timestamp"
    );
    assert!(!est.push(11, [f64::NAN, 0.0, 1.0], [0.0, 0.0, G]));
    assert!(est.push(1_000_010, [0.0, 0.0, 1.0], [0.0, 0.0, G]));
    let h = est.estimate(1_000_010).heading_rad;
    assert!((h - 1e-3).abs() < 1e-12, "{h}");
    // Halfway between the samples: interpolated.
    let mid = est.estimate(500_010).heading_rad;
    assert!((mid - 0.5e-3).abs() < 1e-12, "{mid}");
    // Past the newest: carried by its rate for at most 50 ms.
    let ahead = est.estimate(1_000_010 + 200_000_000).heading_rad;
    assert!((ahead - (1e-3 + 0.05)).abs() < 1e-9, "{ahead}");
    est.reset();
    assert_eq!(est.estimate(1_000_010).status, HeadingStatus::NoSamples);
    assert_eq!(est.newest_ns(), None);
}

/// One reading of a separate stream.
enum Reading {
    Gyro(u64, [f64; 3]),
    Accel(u64, [f64; 3]),
}

/// Gyro and accelerometer as separate streams at their own rates and phases, merged in
/// stamp order, in the IMU axes of a chip mounted as `board_from_imu`: gyro bias `bias_imu`,
/// white noise from the densities (rad/s/sqrt(Hz), m/s^2/sqrt(Hz)).
#[allow(clippy::too_many_arguments)]
fn streams(
    motion: &Motion,
    board_from_imu: &Mat,
    bias_imu: [f64; 3],
    seconds: f64,
    gyro_hz: f64,
    accel_hz: f64,
    gyro_density: f64,
    accel_density: f64,
    seed: u64,
) -> Vec<Reading> {
    let mut noise = Noise(seed);
    let truth = |t: f64| {
        let (psi, psi_dot) = (motion.psi)(t);
        let (theta, theta_dot) = (motion.theta)(t);
        let world_from_imu = mat_mul(&mat_mul(&rot_z(psi), &rot_x(theta)), board_from_imu);
        let imu_from_world = transpose(&world_from_imu);
        let x_yawed = apply(&rot_z(psi), [1.0, 0.0, 0.0]);
        let omega = [
            theta_dot * x_yawed[0],
            theta_dot * x_yawed[1],
            psi_dot + theta_dot * x_yawed[2],
        ];
        (
            apply(&imu_from_world, omega),
            apply(&imu_from_world, [0.0, 0.0, G]),
        )
    };
    let gyro_sigma = gyro_density * gyro_hz.sqrt();
    let accel_sigma = accel_density * accel_hz.sqrt();
    let mut out = Vec::new();
    // The accelerometer's clock starts 0.37 ms after the gyro's.
    let (mut kg, mut ka) = (0u64, 0u64);
    loop {
        let tg = kg as f64 / gyro_hz;
        let ta = 0.000_37 + ka as f64 / accel_hz;
        if tg.min(ta) > seconds {
            break;
        }
        if tg <= ta {
            let n = noise.vec(gyro_sigma);
            let g = truth(tg).0;
            out.push(Reading::Gyro(
                (tg * 1e9).round() as u64,
                [
                    g[0] + bias_imu[0] + n[0],
                    g[1] + bias_imu[1] + n[1],
                    g[2] + bias_imu[2] + n[2],
                ],
            ));
            kg += 1;
        } else {
            let n = noise.vec(accel_sigma);
            let a = truth(ta).1;
            out.push(Reading::Accel(
                (ta * 1e9).round() as u64,
                [a[0] + n[0], a[1] + n[1], a[2] + n[2]],
            ));
            ka += 1;
        }
    }
    out
}

#[test]
fn separate_gyro_and_accel_streams_learn_a_small_bias_about_up() {
    // A board's measured still bias about up (0.21 deg/s) and noise at the high end of the
    // measured spread: gyro 0.0156 deg/s/sqrt(Hz) at 1 kHz, accelerometer 166 ug/sqrt(Hz) at
    // 800 Hz, the two streams on their own stamps. Chip x axis up; still for 1 s, then
    // yawing with a tilt wobble.
    fn psi(t: f64) -> (f64, f64) {
        if t < 1.0 {
            (0.0, 0.0)
        } else {
            let u = t - 1.0;
            (1.2 * u + 0.4 * (2.0 * u).sin(), 1.2 + 0.8 * (2.0 * u).cos())
        }
    }
    fn theta(t: f64) -> (f64, f64) {
        if t < 1.0 {
            (0.0, 0.0)
        } else {
            let u = t - 1.0;
            (0.05 * (0.9 * u).sin(), 0.045 * (0.9 * u).cos())
        }
    }
    let motion = Motion { psi, theta };
    let bias_up = 0.21_f64.to_radians();
    let bias_board = [0.0012, -0.0009, bias_up];
    let bias_imu = apply(&transpose(&X_UP_MOUNT), bias_board);
    let s = streams(
        &motion,
        &X_UP_MOUNT,
        bias_imu,
        8.0,
        1000.0,
        800.0,
        0.0156_f64.to_radians(),
        166e-6 * G,
        31,
    );
    let mut est = HeadingEstimator::new(RotationMatrix3 { m: X_UP_MOUNT });
    let mut worst: f64 = 0.0;
    let mut frame_ns = 16_666_667u64;
    let mut learnt_at = None;
    for r in &s {
        match *r {
            Reading::Accel(t, a) => {
                assert!(est.push_accel(t, a));
            }
            Reading::Gyro(t, g) => {
                // Gyro readings before the first acceleration have no up yet.
                assert!(est.push_gyro(t, g) || t < 370_000);
                if learnt_at.is_none() && est.gyro_bias_board().is_some() {
                    learnt_at = Some(t);
                }
                while frame_ns < t {
                    let got = est.estimate(frame_ns).heading_rad;
                    let want = psi(frame_ns as f64 * 1e-9).0;
                    worst = worst.max((got - want).abs().to_degrees());
                    frame_ns += 16_666_667;
                }
            }
        }
    }
    // The bias about up is learnt within the first still second (the first window's limit
    // is 2.9 deg/s; this bias is 0.21 deg/s).
    let learnt_at = learnt_at.expect("bias learnt while still");
    assert!(learnt_at <= 200_000_000, "learnt at {learnt_at} ns");
    let learnt = est.gyro_bias_board().unwrap();
    assert!(
        (learnt[2] - bias_up).abs() < 3e-4,
        "bias about up {:.4} deg/s vs 0.21",
        learnt[2].to_degrees()
    );
    // Unlearnt, 0.21 deg/s would turn the heading 1.5 deg over the 7 s of motion.
    assert!(worst < 0.3, "worst heading error {worst:.3} deg");
}

/// The readings of `s` with stamps in `[from_ns, to_ns)` dropped.
fn without(s: Vec<Reading>, from_ns: u64, to_ns: u64, gyro_only: bool) -> Vec<Reading> {
    s.into_iter()
        .filter(|r| match *r {
            Reading::Gyro(t, _) => !(from_ns..to_ns).contains(&t),
            Reading::Accel(t, _) => gyro_only || !(from_ns..to_ns).contains(&t),
        })
        .collect()
}

#[test]
fn batches_with_gaps_and_separate_rates_follow_the_turn() {
    // Board axes (the provider's), gyro 1 kHz and accelerometer 800 Hz on their own stamps,
    // still for 1 s then yawing with a tilt wobble. Gaps: 80 ms of both streams at 3 s, 30 ms
    // of gyro only at 5 s; the heading integrates across them from the stamps.
    fn psi(t: f64) -> (f64, f64) {
        if t < 1.0 {
            (0.0, 0.0)
        } else {
            let u = t - 1.0;
            (
                0.9 * u + 0.3 * (1.5 * u).sin(),
                0.9 + 0.45 * (1.5 * u).cos(),
            )
        }
    }
    fn theta(t: f64) -> (f64, f64) {
        if t < 1.0 {
            (0.0, 0.0)
        } else {
            let u = t - 1.0;
            (0.04 * (0.7 * u).sin(), 0.028 * (0.7 * u).cos())
        }
    }
    let motion = Motion { psi, theta };
    let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let bias = [0.002, -0.001, 0.21_f64.to_radians()];
    let s = streams(
        &motion,
        &identity,
        bias,
        7.0,
        1000.0,
        800.0,
        0.014_f64.to_radians(),
        160e-6 * G,
        47,
    );
    let s = without(s, 3_000_000_000, 3_080_000_000, false);
    let s = without(s, 5_000_000_000, 5_030_000_000, true);

    // 20 ms batches, each list oldest first.
    let mut est = HeadingEstimator::default();
    let mut batch = ImuBatch {
        valid: true,
        ..ImuBatch::default()
    };
    let reading = |t: u64, v: [f64; 3]| crate::localization::ImuReading {
        at_ns: t,
        x: v[0],
        y: v[1],
        z: v[2],
        model: true,
    };
    let (mut used, mut total) = (0, 0);
    let mut worst: f64 = 0.0;
    let mut frame_ns = 16_666_667u64;
    let mut end_ns = 20_000_000u64;
    let mut i = 0;
    while i < s.len() {
        batch.gyro.clear();
        batch.accel.clear();
        while i < s.len() {
            match s[i] {
                Reading::Gyro(t, g) if t < end_ns => batch.gyro.push(reading(t, g)),
                Reading::Accel(t, a) if t < end_ns => batch.accel.push(reading(t, a)),
                _ => break,
            }
            i += 1;
        }
        total += batch.gyro.len() + batch.accel.len();
        used += est.push_batch(&batch);
        let newest = est.newest_ns().unwrap_or(0);
        while frame_ns <= newest {
            let e = est.estimate(frame_ns);
            let want = psi(frame_ns as f64 * 1e-9).0;
            worst = worst.max((e.heading_rad - want).abs().to_degrees());
            frame_ns += 16_666_667;
        }
        end_ns += 20_000_000;
    }
    // Every reading is used except gyro readings before the first acceleration (0.37 ms).
    assert_eq!(used, total - 1);
    assert!(worst < 0.3, "worst heading error {worst:.3} deg");

    // A batch from a provider that is down is skipped.
    batch.valid = false;
    batch.gyro.clear();
    batch.gyro.push(reading(end_ns, [0.0, 0.0, 5.0]));
    assert_eq!(est.push_batch(&batch), 0);
}

#[test]
fn sigma_grows_with_noise_and_bias_time_and_restarts_at_a_reference() {
    // Still for 1 s (ten still windows learn the bias), then turning at 1 rad/s; no noise
    // in the samples, so only the sigma model is under test.
    let config = HeadingConfig::default();
    let n2 = config.gyro_noise_density.powi(2);
    let mut est = HeadingEstimator::default();
    assert_eq!(est.estimate(0).status, HeadingStatus::NoSamples);
    let mut t = 0u64;
    let mut push_until = |est: &mut HeadingEstimator, until_ns: u64, rate: f64| {
        while t <= until_ns {
            est.push(t, [0.0, 0.0, rate], [0.0, 0.0, G]);
            t += 1_000_000;
        }
    };
    push_until(&mut est, 50_000_000, 0.0);
    assert_eq!(est.estimate(50_000_000).status, HeadingStatus::NoBias);
    push_until(&mut est, 1_000_000_000, 0.0);
    let at_still_end = est.estimate(1_000_000_000);
    assert!(at_still_end.valid());

    // A fix at 1 s: heading 2 rad, sigma 0.5 deg.
    let sigma_ref = 0.5_f64.to_radians();
    est.set_reference(1_000_000_000, 2.0, sigma_ref);
    let e = est.estimate(1_000_000_000);
    assert!((e.heading_rad - 2.0).abs() < 1e-12);
    assert!((e.sigma_heading_rad - sigma_ref).abs() < 1e-12);

    push_until(&mut est, 3_000_000_000, 1.0);
    let e = est.estimate(3_000_000_000);
    assert!(e.valid());
    assert!(
        (e.heading_rad - (2.0 + 2.0)).abs() < 2e-3,
        "{}",
        e.heading_rad
    );
    assert!((e.yaw_rate_rad_s - 1.0).abs() < 1e-9);
    // sigma^2 = sigma_ref^2 + N^2 T + (N^2 / still seconds) T^2, T = 2 s, still about 1 s
    // (the first window starts at the first reading).
    let still_s = 1.0;
    let want = (sigma_ref.powi(2) + n2 * 2.0 + n2 / still_s * 4.0).sqrt();
    assert!(
        (e.sigma_heading_rad / want - 1.0).abs() < 0.05,
        "sigma {:.5} deg vs {:.5} deg",
        e.sigma_heading_rad.to_degrees(),
        want.to_degrees()
    );
    // It grows with time, and a scale error adds to it as the board turns.
    let earlier = est.estimate(2_000_000_000);
    assert!(earlier.sigma_heading_rad < e.sigma_heading_rad);

    // Past the newest reading by up to 50 ms the rate carries it; beyond, it is outside.
    let ahead = est.estimate(3_040_000_000);
    assert!(ahead.valid());
    assert_eq!(
        ahead.status,
        HeadingStatus::Extrapolated {
            ahead_ns: 40_000_000
        }
    );
    assert!((ahead.heading_rad - e.heading_rad - 0.04).abs() < 1e-9);
    // Carried 40 ms: at least the yaw acceleration's term, 30 rad/s^2 * (0.04 s)^2 / 2.
    let carry = 0.5 * config.yaw_accel_sigma * 0.04 * 0.04;
    assert!(ahead.sigma_heading_rad > (e.sigma_heading_rad.powi(2) + carry * carry).sqrt());
    assert_eq!(
        est.estimate(3_100_000_000).status,
        HeadingStatus::OutsideHistory
    );
    assert_eq!(est.estimate(0).status, HeadingStatus::OutsideHistory);
}

#[test]
fn a_scale_error_widens_sigma_by_the_angle_turned() {
    let config = HeadingConfig {
        scale_error: 0.005,
        ..HeadingConfig::default()
    };
    let identity = RotationMatrix3 {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };
    let mut plain = HeadingEstimator::new(identity);
    let mut scaled = HeadingEstimator::with_config(identity, config);
    let mut t = 0u64;
    while t <= 2_000_000_000 {
        let rate = if t < 1_000_000_000 { 0.0 } else { 2.0 };
        plain.push(t, [0.0, 0.0, rate], [0.0, 0.0, G]);
        scaled.push(t, [0.0, 0.0, rate], [0.0, 0.0, G]);
        t += 1_000_000;
    }
    let (p, s) = (
        plain.estimate(2_000_000_000),
        scaled.estimate(2_000_000_000),
    );
    // Turned 2 rad: 0.5 % of it is 10 mrad, added in quadrature.
    let want = (p.sigma_heading_rad.powi(2) + 0.01_f64.powi(2)).sqrt();
    assert!(
        (s.sigma_heading_rad - want).abs() < 2e-4,
        "{} vs {}",
        s.sigma_heading_rad,
        want
    );
}

#[test]
fn sigma_matches_the_heading_error_over_many_drives_with_two_stops() {
    // Still 0.5 s, turning 4 s, still 0.4 s, turning back 8 s, at 200 Hz gyro and 160 Hz
    // accelerometer, a new bias and noise each drive. The second stop's bias is learnt from
    // both stops, so its error is correlated with the heading error the first bias left:
    // without that correlation the sigma at the end is a quarter too small.
    fn psi(t: f64) -> (f64, f64) {
        // Rate steps of +1, -1 and -1 rad/s at 0.5, 4.3 and 4.9 s, each a 0.2 s cosine ramp.
        const RAMP_S: f64 = 0.2;
        let (mut angle, mut rate) = (0.0, 0.0);
        for (t0, step) in [(0.5, 1.0), (4.3, -1.0), (4.9, -1.0)] {
            let x = (t - t0).clamp(0.0, f64::INFINITY);
            let (integral, share) = if x < RAMP_S {
                let u = std::f64::consts::PI * x / RAMP_S;
                (
                    0.5 * (x - RAMP_S / std::f64::consts::PI * u.sin()),
                    0.5 * (1.0 - u.cos()),
                )
            } else {
                (x - 0.5 * RAMP_S, 1.0)
            };
            angle += step * integral;
            rate += step * share;
        }
        (angle, rate)
    }
    fn theta(_: f64) -> (f64, f64) {
        (0.0, 0.0)
    }
    let motion = Motion { psi, theta };
    let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut draw = Noise(99);
    let (mut z2, mut beyond_2, drives) = (0.0, 0, 200);
    for drive in 0..drives {
        let bias = draw.vec(0.3_f64.to_radians());
        let s = streams(
            &motion,
            &identity,
            bias,
            12.9,
            200.0,
            160.0,
            0.014_f64.to_radians(),
            160e-6 * G,
            1000 + drive,
        );
        let mut est = HeadingEstimator::default();
        let mut referenced = false;
        for r in &s {
            match *r {
                Reading::Accel(t, a) => {
                    est.push_accel(t, a);
                }
                Reading::Gyro(t, g) => {
                    if est.push_gyro(t, g) && !referenced {
                        est.set_reference(t, 0.0, 0.0);
                        referenced = true;
                    }
                }
            }
        }
        let end = est.newest_ns().unwrap();
        let e = est.estimate(end);
        let z = (e.heading_rad - psi(end as f64 * 1e-9).0) / e.sigma_heading_rad;
        z2 += z * z;
        beyond_2 += usize::from(z.abs() > 2.0);
    }
    let z_rms = (z2 / f64::from(drives as u32)).sqrt();
    assert!(
        (0.85..=1.15).contains(&z_rms),
        "error over sigma: rms {z_rms:.2}"
    );
    assert!(beyond_2 <= 20, "{beyond_2} of {drives} beyond two sigma");
}

#[test]
fn up_sigma_is_the_accelerometer_offset_when_still_and_grows_without_readings() {
    let config = HeadingConfig::default();
    let mut est = HeadingEstimator::default();
    // Still for 1 s at 1 kHz: up from the still windows' means.
    for k in 0..=1000u64 {
        est.push(k * STEP_NS, [0.0, 0.0, 0.0], [0.0, 0.0, G]);
    }
    let still = est.up(1_000_000_000);
    assert!(still.valid());
    assert!(angle_deg(still.up_board, [0.0, 0.0, 1.0]) < 1e-9);
    // The offset (0.003 g) and the rig's own acceleration (0.01 g), with the averaged noise.
    let floor = config.accel_bias.hypot(config.accel_motion);
    assert!(still.sigma_rad >= floor);
    assert!(still.sigma_rad < floor * 1.01, "{}", still.sigma_rad);
    // Gyro only for 2 s: up is carried, its spread grows by the gyro noise and the learnt
    // bias's spread over the time since the last accelerometer reading.
    for k in 1001..=3000u64 {
        est.push_gyro(k * STEP_NS, [0.0, 0.0, 0.0]);
    }
    let carried = est.up(3_000_000_000);
    assert!(carried.sigma_rad > still.sigma_rad);
    // Past the newest reading it keeps growing, for 50 ms.
    assert!(est.up(3_040_000_000).sigma_rad > carried.sigma_rad);
    assert!(!est.up(3_100_000_000).valid());

    // One accelerometer reading (possibly taken while accelerating: the gate's tilt), then
    // gyro only with no still window (the bias prior): usable, and the spread is
    // gate^2 + N^2 t + prior^2 t^2 + offset^2 + motion^2.
    let mut fresh = HeadingEstimator::default();
    fresh.push(0, [0.0, 0.0, 0.0], [0.0, 0.0, G]);
    for k in 1..=2000u64 {
        fresh.push_gyro(k * STEP_NS, [0.0, 0.0, 0.0]);
    }
    let up = fresh.up(2_000_000_000);
    assert_eq!(up.status, HeadingStatus::NoBias);
    assert!(up.valid());
    let gate = (1.0f64 / (1.0 + UP_GATE)).acos();
    let expected = (gate * gate
        + config.gyro_noise_density.powi(2) * 2.0
        + config.bias_prior.powi(2) * 4.0
        + config.accel_bias.powi(2)
        + config.accel_motion.powi(2))
    .sqrt();
    assert!(
        (up.sigma_rad - expected).abs() < 1e-6 * expected.max(1.0) + 1e-9,
        "{} {expected}",
        up.sigma_rad
    );
}
