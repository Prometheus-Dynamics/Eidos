//! The heading of `eidos:localization.imu_fuse` ([`HeadingEstimator`]) against truth on a
//! rendered drive with simulated IMUs: four boards on one robot, each IMU in its camera's
//! axes (x right, y down, z forward) on its own clock, noisy samples at 1 kHz and 200 Hz.
//!
//! Set `EIDOS_DRIVE2_DIR` to the drive's folder (`boards.json`, `imu/<board>[_200hz]_noisy.csv`,
//! `cams/<board>_60fps.csv`); without it the test is skipped. The data is not in the repo.
//!
//! The estimator's board frame is the robot's body frame (x forward, y left, z up):
//! `board_from_imu` is `boards.json`'s `robot_from_imu` rotation. The floor is flat, so the
//! robot's yaw is the heading about up. Each camera frame's heading is taken at its
//! mid-exposure time on that board's clock, once the first sample at or after it is in, and
//! compared with the truth yaw after removing the first frame's offset.
//!
//! The old method, for comparison: the chip's raw gyro integrated into an orientation in the
//! chip's axes and its ZYX yaw taken as heading (what `imu_fuse` did with an orientation).
//!
//! The first test also checks the heading's sigma: the estimator is given the truth heading
//! at the first frame (`set_reference` with sigma 0), and the share of frames whose error is
//! within one and two sigma is printed per board and pooled (about 68 % and 95 % expected),
//! also for each frame taken as with 20 ms batches (up to 20 ms past the newest reading,
//! carried at its rate), with the largest error over sigma. One drive per board is one
//! draw of the learnt bias's error, which then holds for the whole drive, so a board's share
//! is near 0 or 1 by chance; the shares per board are also taken over 192 drives each, from
//! the drive's noise-free samples and its bias with new white noise at the drive's densities
//! (gyro 0.014 deg/s/sqrt(Hz), accelerometer 160 ug/sqrt(Hz)), and held to 68 % and 95 %.
//!
//! The second test runs the same samples through `eidos:localization.multi_pose_fuse`: the
//! truth rig pose (the robot's) locks it during the first 0.45 s at rest, then every camera
//! frame is a dropout and the node coasts on the IMU heading to the end (13.6 s), and the
//! coasted yaw is compared with truth. The old node's coasting, for comparison, turned the
//! last pose by the chip's raw gyro on the right (`q * dq`, chip axes taken as the rig's).
//!
//! The third test feeds `multi_pose_fuse` the way the IMU provider does: `imu_batch` every
//! 20 ms with the gyro readings (turned into board axes) and the accelerometer resampled to
//! 0.8 times the gyro's rate on its own stamps (800 Hz, or 160 Hz with the 200 Hz gyro), the
//! camera frames on ticks of their own without a batch. It runs twice: each frame after the
//! batch that covers its time (a frame reaching the node after its IMU readings, held to
//! the bar), and each frame as soon as its time is reached, up to 20 ms ahead of the newest
//! reading, so the heading is carried past it at the newest rate (printed: the error of
//! that carry when the robot speeds up or stops turning).
#![allow(clippy::print_stdout)] // the table is the output

use std::path::Path;

use eidos_calibration::{
    CalibrationStatus, MultiTagPose as InnerMultiTagPose, RotationMatrix3, Se3Transform,
    Translation3, se3_identity, se3_quaternion,
};
use eidos_daedalus::localization::{
    HeadingEstimator, ImuAttitudeConfig, ImuAttitudeState, ImuBatch, ImuReading, ImuSample,
    MultiPoseFuseConfig, MultiPoseFuseState, multi_pose_fuse,
};
use eidos_daedalus::types::{FrameStamp, MultiTagPose};

const BOARDS: [&str; 4] = ["front", "left", "left_front_corner", "right_front_corner"];
/// Worst heading error allowed on every board and rate, degrees.
const BAR_DEG: f64 = 0.46;
/// Shift of every board clock so no timestamp is negative (boards' offsets are within 0.5 s).
const CLOCK_SHIFT_S: f64 = 1.0;
/// The IMU provider's batch period in the batch runs.
const BATCH_NS: u64 = 20_000_000;

fn read_csv(path: &Path) -> (Vec<String>, Vec<Vec<f64>>) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines();
    let header = lines
        .next()
        .expect("header")
        .split(',')
        .map(str::to_owned)
        .collect();
    let rows = lines
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            l.split(',')
                .map(|v| v.trim().parse::<f64>().expect("number"))
                .collect()
        })
        .collect();
    (header, rows)
}

fn ns(t_s: f64) -> u64 {
    ((t_s + CLOCK_SHIFT_S) * 1e9).round() as u64
}

fn unwrap(angles: &[f64]) -> Vec<f64> {
    let mut out = Vec::with_capacity(angles.len());
    let mut offset = 0.0;
    for (i, &a) in angles.iter().enumerate() {
        if i > 0 {
            let d = a - angles[i - 1];
            if d > std::f64::consts::PI {
                offset -= 2.0 * std::f64::consts::PI;
            } else if d < -std::f64::consts::PI {
                offset += 2.0 * std::f64::consts::PI;
            }
        }
        out.push(a + offset);
    }
    out
}

/// Worst and RMS error in degrees after removing the first frame's offset.
fn errors(got: &[f64], truth: &[f64]) -> (f64, f64) {
    let (g0, t0) = (got[0], truth[0]);
    let errs: Vec<f64> = got
        .iter()
        .zip(truth)
        .map(|(g, t)| ((g - g0) - (t - t0)).to_degrees())
        .collect();
    let worst = errs.iter().fold(0.0f64, |m, e| m.max(e.abs()));
    let rms = (errs.iter().map(|e| e * e).sum::<f64>() / errs.len() as f64).sqrt();
    (worst, rms)
}

fn quat_mul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

/// The old method's heading at each frame: raw chip gyro integrated from identity, ZYX yaw.
fn old_method(imu: &[Vec<f64>], frames_ns: &[u64]) -> Vec<f64> {
    let mut q = [1.0, 0.0, 0.0, 0.0];
    let yaw = |q: [f64; 4]| {
        (2.0 * (q[0] * q[3] + q[1] * q[2])).atan2(1.0 - 2.0 * (q[2] * q[2] + q[3] * q[3]))
    };
    let mut out = Vec::with_capacity(frames_ns.len());
    let mut k = 0;
    let mut last_ns: Option<u64> = None;
    for &f in frames_ns {
        while k < imu.len() && last_ns.is_none_or(|t| t < f) {
            let t = ns(imu[k][0]);
            if let Some(prev) = last_ns {
                let dt = (t - prev) as f64 * 1e-9;
                let rv = [imu[k][1] * dt, imu[k][2] * dt, imu[k][3] * dt];
                let angle = (rv[0] * rv[0] + rv[1] * rv[1] + rv[2] * rv[2]).sqrt();
                let dq = if angle < 1e-12 {
                    [1.0, 0.5 * rv[0], 0.5 * rv[1], 0.5 * rv[2]]
                } else {
                    let s = (0.5 * angle).sin() / angle;
                    [(0.5 * angle).cos(), rv[0] * s, rv[1] * s, rv[2] * s]
                };
                q = quat_mul(q, dq);
                let n = q.iter().map(|v| v * v).sum::<f64>().sqrt();
                q = q.map(|v| v / n);
            }
            last_ns = Some(t);
            k += 1;
        }
        out.push(yaw(q));
    }
    unwrap(&out)
}

/// `boards.json`'s `robot_from_imu` rotation of `board`.
fn robot_from_imu(boards: &serde_json::Value, board: &str) -> [[f64; 3]; 3] {
    let entry = boards["boards"]
        .as_array()
        .expect("boards")
        .iter()
        .find(|b| b["name"] == board)
        .unwrap_or_else(|| panic!("{board} in boards.json"));
    let r = &entry["imu"]["robot_from_imu"]["R"];
    let mut m = [[0.0; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = r[i][j].as_f64().expect("R entry");
        }
    }
    m
}

/// Frames whose error is within one and two sigma.
#[derive(Default, Clone, Copy)]
struct Coverage {
    in_1: usize,
    in_2: usize,
    n: usize,
    /// Largest error over sigma.
    worst_z: f64,
}

impl Coverage {
    fn add(&mut self, err: f64, sigma: f64) {
        self.in_1 += usize::from(err.abs() <= sigma);
        self.in_2 += usize::from(err.abs() <= 2.0 * sigma);
        self.n += 1;
        if sigma > 0.0 {
            self.worst_z = self.worst_z.max(err.abs() / sigma);
        }
    }

    fn merge(&mut self, o: Coverage) {
        self.in_1 += o.in_1;
        self.in_2 += o.in_2;
        self.n += o.n;
        self.worst_z = self.worst_z.max(o.worst_z);
    }

    fn shares(&self) -> (f64, f64) {
        let n = self.n.max(1) as f64;
        (self.in_1 as f64 / n, self.in_2 as f64 / n)
    }
}

/// Deterministic standard normal draws (xorshift64*, Box-Muller).
struct Noise(u64);

impl Noise {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let v = self.0.wrapping_mul(0x2545_f491_4f6c_dd1d);
        ((v >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        let (u, v) = (self.uniform(), self.uniform());
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
    }
}

/// Sigma coverage over `drives` drives of one board: the drive's noise-free samples plus
/// its bias plus new white noise at the drive's densities, the truth heading given at the
/// first frame. Each frame is taken once its readings are in, and (second) as it would be
/// with the readings in 20 ms batches: up to 20 ms past the newest reading.
fn redrawn_coverage(
    dir: &Path,
    boards: &serde_json::Value,
    board: &str,
    rate: &str,
    drives: u64,
) -> (Coverage, Coverage) {
    const GYRO_DENSITY_DEG: f64 = 0.014;
    const ACCEL_DENSITY_G: f64 = 160e-6;
    let m = robot_from_imu(boards, board);
    let (suffix, hz) = if rate == "1 kHz" {
        ("", 1000.0_f64)
    } else {
        ("_200hz", 200.0)
    };
    let (_, clean) = read_csv(&dir.join(format!("imu/{board}{suffix}_true.csv")));
    let (_, bias) = read_csv(&dir.join(format!("imu/{board}{suffix}_bias.csv")));
    let (header, cams) = read_csv(&dir.join(format!("cams/{board}_60fps.csv")));
    let col = |name: &str| header.iter().position(|h| h == name).expect(name);
    let (c_t, c_yaw) = (col("t_mid_board_s"), col("robot_yaw_rad"));
    let frames_ns: Vec<u64> = cams.iter().map(|r| ns(r[c_t])).collect();
    let truth = unwrap(&cams.iter().map(|r| r[c_yaw]).collect::<Vec<_>>());
    let gyro_sigma = GYRO_DENSITY_DEG.to_radians() * hz.sqrt();
    let accel_sigma = ACCEL_DENSITY_G * 9.80665 * hz.sqrt();
    let n = clean.len().min(bias.len());
    let (mut coverage, mut ahead) = (Coverage::default(), Coverage::default());
    let mut samples = Vec::with_capacity(n);
    for drive in 0..drives {
        let mut noise = Noise(0x9e37_79b9_7f4a_7c15 ^ (drive * 1_000_003 + n as u64));
        samples.clear();
        for (c, b) in clean.iter().zip(&bias).take(n) {
            let g = [1, 2, 3].map(|j| c[j] + b[j] + gyro_sigma * noise.normal());
            let a = [4, 5, 6].map(|j| c[j] + b[j] + accel_sigma * noise.normal());
            samples.push((ns(c[0]), g, a));
        }
        let first_ns = samples[0].0;
        for batched in [false, true] {
            let mut est = HeadingEstimator::new(RotationMatrix3 { m });
            let mut k = 0;
            for (i, &f) in frames_ns.iter().enumerate() {
                // Batched: the readings up to the last 20 ms boundary at or before the frame.
                let until = if batched {
                    first_ns + (f.saturating_sub(first_ns) / BATCH_NS) * BATCH_NS
                } else {
                    u64::MAX
                };
                while k < n
                    && samples[k].0 <= until
                    && (batched || est.newest_ns().is_none_or(|t| t < f))
                {
                    let (t, g, a) = samples[k];
                    est.push(t, g, a);
                    k += 1;
                }
                if est.newest_ns().is_none() {
                    continue;
                }
                if i == 0 {
                    est.set_reference(f, truth[0], 0.0);
                }
                let h = est.estimate(f);
                let c = if batched { &mut ahead } else { &mut coverage };
                c.add(h.heading_rad - truth[i], h.sigma_heading_rad);
            }
        }
    }
    (coverage, ahead)
}

struct Row {
    board: &'static str,
    rate: &'static str,
    worst: f64,
    rms: f64,
    worst_up_deg: f64,
    old_worst: f64,
    old_rms: f64,
    sigma_end_deg: f64,
    coverage: Coverage,
    /// Frames as with 20 ms batches: up to 20 ms past the newest reading.
    coverage_ahead: Coverage,
    worst_ahead_deg: f64,
}

fn run_board(
    dir: &Path,
    boards: &serde_json::Value,
    board: &'static str,
    rate: &'static str,
) -> Row {
    let m = robot_from_imu(boards, board);
    let suffix = if rate == "1 kHz" { "" } else { "_200hz" };
    let (_, imu) = read_csv(&dir.join(format!("imu/{board}{suffix}_noisy.csv")));
    let (header, cams) = read_csv(&dir.join(format!("cams/{board}_60fps.csv")));
    let col = |name: &str| header.iter().position(|h| h == name).expect(name);
    let (c_t, c_yaw) = (col("t_mid_board_s"), col("robot_yaw_rad"));
    let frames_ns: Vec<u64> = cams.iter().map(|r| ns(r[c_t])).collect();
    let truth = unwrap(&cams.iter().map(|r| r[c_yaw]).collect::<Vec<_>>());

    let mut est = HeadingEstimator::new(RotationMatrix3 { m });
    let mut est_ahead = HeadingEstimator::new(RotationMatrix3 { m });
    let mut got = Vec::with_capacity(frames_ns.len());
    let mut worst_up_deg: f64 = 0.0;
    let (mut coverage, mut coverage_ahead) = (Coverage::default(), Coverage::default());
    let mut worst_ahead_deg: f64 = 0.0;
    let mut sigma_end_deg = 0.0;
    let (mut k, mut k_ahead) = (0, 0);
    let first_ns = ns(imu[0][0]);
    for (i, &f) in frames_ns.iter().enumerate() {
        while k < imu.len() && est.newest_ns().is_none_or(|t| t < f) {
            let s = &imu[k];
            est.push(ns(s[0]), [s[1], s[2], s[3]], [s[4], s[5], s[6]]);
            k += 1;
        }
        // As with 20 ms batches: the readings up to the last boundary at or before the frame.
        let until = first_ns + (f.saturating_sub(first_ns) / BATCH_NS) * BATCH_NS;
        while k_ahead < imu.len() && ns(imu[k_ahead][0]) <= until {
            let s = &imu[k_ahead];
            est_ahead.push(ns(s[0]), [s[1], s[2], s[3]], [s[4], s[5], s[6]]);
            k_ahead += 1;
        }
        if i == 0 {
            est.set_reference(f, truth[0], 0.0);
            est_ahead.set_reference(f, truth[0], 0.0);
        }
        if est_ahead.newest_ns().is_some() {
            let h = est_ahead.estimate(f);
            let err = h.heading_rad - truth[i];
            coverage_ahead.add(err, h.sigma_heading_rad);
            worst_ahead_deg = worst_ahead_deg.max(err.abs().to_degrees());
        }
        let h = est.estimate(f);
        got.push(h.heading_rad);
        coverage.add(h.heading_rad - truth[i], h.sigma_heading_rad);
        sigma_end_deg = h.sigma_heading_rad.to_degrees();
        // Truth up in the body frame is +z (flat floor).
        worst_up_deg = worst_up_deg.max(h.up_board[2].clamp(-1.0, 1.0).acos().to_degrees());
    }
    let (worst, rms) = errors(&got, &truth);
    let (old_worst, old_rms) = errors(&old_method(&imu, &frames_ns), &truth);
    Row {
        board,
        rate,
        worst,
        rms,
        worst_up_deg,
        old_worst,
        old_rms,
        sigma_end_deg,
        coverage,
        coverage_ahead,
        worst_ahead_deg,
    }
}

#[test]
fn heading_about_up_matches_truth_on_the_rendered_drive() {
    let Some(dir) = std::env::var_os("EIDOS_DRIVE2_DIR") else {
        println!("skipped: set EIDOS_DRIVE2_DIR to the rendered drive's folder");
        return;
    };
    let dir = Path::new(&dir);
    let boards: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("boards.json")).expect("boards.json"),
    )
    .expect("boards.json parses");

    let mut rows = Vec::new();
    for rate in ["1 kHz", "200 Hz"] {
        for board in BOARDS {
            rows.push(run_board(dir, &boards, board, rate));
        }
    }
    println!(
        "{:<20} {:>6}  {:>9} {:>8} {:>8}  {:>9} {:>8}",
        "board", "rate", "worst deg", "rms deg", "up deg", "old worst", "old rms"
    );
    for r in &rows {
        println!(
            "{:<20} {:>6}  {:>9.3} {:>8.3} {:>8.3}  {:>9.1} {:>8.1}",
            r.board, r.rate, r.worst, r.rms, r.worst_up_deg, r.old_worst, r.old_rms
        );
    }
    println!(
        "sigma: {:<20} {:>6}  {:>7} {:>7} {:>9}  {:>9} {:>9} {:>9} {:>11}",
        "board",
        "rate",
        "1 sigma",
        "2 sigma",
        "sigma end",
        "1 s ahead",
        "2 s ahead",
        "worst z",
        "worst ahead"
    );
    let (mut pooled, mut pooled_ahead) = (Coverage::default(), Coverage::default());
    for r in &rows {
        let ((c1, c2), (a1, a2)) = (r.coverage.shares(), r.coverage_ahead.shares());
        println!(
            "sigma: {:<20} {:>6}  {c1:>7.2} {c2:>7.2} {:>9.3}  {a1:>9.2} {a2:>9.2} {:>9.2} {:>11.3}",
            r.board, r.rate, r.sigma_end_deg, r.coverage_ahead.worst_z, r.worst_ahead_deg
        );
        pooled.merge(r.coverage);
        pooled_ahead.merge(r.coverage_ahead);
    }
    let ((c1, c2), (a1, a2)) = (pooled.shares(), pooled_ahead.shares());
    println!(
        "sigma: {:<20} {:>6}  {c1:>7.2} {c2:>7.2} {:>9}  {a1:>9.2} {a2:>9.2} {:>9.2}",
        "pooled", "", "", pooled_ahead.worst_z
    );
    const DRIVES: u64 = 192;
    println!(
        "sigma over {DRIVES} redrawn drives: {:<20} {:>6}  {:>7} {:>7} {:>7}  {:>9} {:>9} {:>9}",
        "board", "rate", "1 sigma", "2 sigma", "worst z", "1 s ahead", "2 s ahead", "worst z"
    );
    let mut redrawn = Vec::new();
    let (mut pooled, mut pooled_ahead) = (Coverage::default(), Coverage::default());
    for rate in ["1 kHz", "200 Hz"] {
        for board in BOARDS {
            let (c, a) = redrawn_coverage(dir, &boards, board, rate, DRIVES);
            let ((c1, c2), (a1, a2)) = (c.shares(), a.shares());
            println!(
                "sigma over {DRIVES} redrawn drives: {board:<20} {rate:>6}  {c1:>7.2} {c2:>7.2} {:>7.1}  {a1:>9.2} {a2:>9.2} {:>9.1}",
                c.worst_z, a.worst_z
            );
            pooled.merge(c);
            pooled_ahead.merge(a);
            redrawn.push((board, rate, c.shares(), a.shares()));
        }
    }
    let ((c1, c2), (a1, a2)) = (pooled.shares(), pooled_ahead.shares());
    println!(
        "sigma over {DRIVES} redrawn drives: {:<20} {:>6}  {c1:>7.2} {c2:>7.2} {:>7.1}  {a1:>9.2} {a2:>9.2} {:>9.1}",
        "pooled", "", pooled.worst_z, pooled_ahead.worst_z
    );
    // Neither much tighter nor much looser than a normal error: about 68 % within one sigma
    // and 95 % within two, per board and pooled, for frames inside the readings. Frames
    // carried up to 20 ms past them: at least 95 % within two sigma (the yaw acceleration is
    // bursty, so its one sigma is set for the bursts and is loose between them).
    // The bands are 0.62-0.74 and 0.93-0.97 to two digits.
    let (band_1, band_2) = (0.615..=0.745, 0.925..=0.975);
    for (board, rate, (c1, c2), (_, a2)) in redrawn {
        assert!(
            band_1.contains(&c1) && band_2.contains(&c2),
            "{board} {rate}: {c1:.2} within 1 sigma, {c2:.2} within 2 sigma"
        );
        assert!(
            a2 >= 0.95,
            "{board} {rate} 20 ms ahead: {a2:.2} within 2 sigma"
        );
    }
    assert!(
        band_1.contains(&c1) && band_2.contains(&c2),
        "pooled: {c1:.2} within 1 sigma, {c2:.2} within 2 sigma"
    );
    assert!(a2 >= 0.95, "pooled 20 ms ahead: {a2:.2} within 2 sigma");
    for r in &rows {
        assert!(
            r.coverage_ahead.worst_z <= 2.0,
            "{} {}: a frame 20 ms ahead is {:.2} sigma off",
            r.board,
            r.rate,
            r.coverage_ahead.worst_z
        );
        assert!(
            r.worst <= BAR_DEG,
            "{} {}: worst heading error {:.3} deg over {BAR_DEG}",
            r.board,
            r.rate,
            r.worst
        );
        assert!(
            r.old_worst > 5.0,
            "{} {}: the old method's error {:.2} deg no longer shows the bug",
            r.board,
            r.rate,
            r.old_worst
        );
    }
}

fn wrap_pi(a: f64) -> f64 {
    let t = std::f64::consts::TAU;
    a - t * ((a + std::f64::consts::PI) / t).floor()
}

fn zyx_yaw(q: [f64; 4]) -> f64 {
    (2.0 * (q[0] * q[3] + q[1] * q[2])).atan2(1.0 - 2.0 * (q[2] * q[2] + q[3] * q[3]))
}

/// A two-tag pose of the robot (the rig) at `(x, y, yaw)` on the floor.
fn rig_pose(t_ns: u64, x: f64, y: f64, yaw: f64) -> MultiTagPose {
    let (s, c) = yaw.sin_cos();
    let rig = Se3Transform {
        rotation: RotationMatrix3 {
            m: [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
        },
        translation: Translation3 { x, y, z: 0.0 },
    };
    MultiTagPose {
        stamp: FrameStamp {
            timestamp_ns: t_ns,
            sequence: 0,
        },
        pose: InnerMultiTagPose {
            status: CalibrationStatus::Calibrated,
            valid: true,
            camera_from_reference: se3_identity(),
            reference_from_camera: rig,
            reference_from_rig: Some(rig),
            rms_px: 0.3,
            inlier_tags: 2,
            ambiguity: 0.0,
            unknown_tags: 0,
            unsolved_tags: 0,
            tags: Vec::new(),
            ..Default::default()
        },
        covariance: None,
        corners: Default::default(),
    }
}

fn dropout(t_ns: u64) -> MultiTagPose {
    let mut p = rig_pose(t_ns, 0.0, 0.0, 0.0);
    p.pose.valid = false;
    p
}

fn imu_sample(row: &[f64]) -> ImuSample {
    ImuSample {
        timestamp_ns: ns(row[0]),
        gx: row[1],
        gy: row[2],
        gz: row[3],
        ax: row[4],
        ay: row[5],
        az: row[6],
        temp_c: 30.0,
        valid: true,
    }
}

/// `multi_pose_fuse` locked on truth at rest, then coasting on the IMU to the end: worst and
/// RMS yaw error (degrees) over the coasted frames, new node and old coasting rule.
fn run_multi_pose(
    dir: &Path,
    boards: &serde_json::Value,
    board: &str,
    rate: &str,
) -> (f64, f64, f64, f64) {
    let m = robot_from_imu(boards, board);
    let q = se3_quaternion(&Se3Transform {
        rotation: RotationMatrix3 { m },
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    });
    let cfg = MultiPoseFuseConfig {
        board_from_imu_qw: q.w,
        board_from_imu_qx: q.x,
        board_from_imu_qy: q.y,
        board_from_imu_qz: q.z,
        max_coast_ms: 20_000,
        ..MultiPoseFuseConfig::default()
    };
    let suffix = if rate == "1 kHz" { "" } else { "_200hz" };
    let (_, imu) = read_csv(&dir.join(format!("imu/{board}{suffix}_noisy.csv")));
    let (header, cams) = read_csv(&dir.join(format!("cams/{board}_60fps.csv")));
    let col = |name: &str| header.iter().position(|h| h == name).expect(name);
    let (c_true, c_t, c_x, c_y, c_yaw) = (
        col("t_mid_true_s"),
        col("t_mid_board_s"),
        col("robot_x"),
        col("robot_y"),
        col("robot_yaw_rad"),
    );

    let mut state = MultiPoseFuseState::default();
    let mut k = 0;
    let mut last: Option<ImuSample> = None;
    let mut old_q = [1.0, 0.0, 0.0, 0.0];
    let (mut new_errs, mut old_errs) = (Vec::new(), Vec::new());
    for row in &cams {
        let f = ns(row[c_t]);
        // Every sample before the frame goes in on its own tick (coasting, or standby before
        // the first fix).
        while k < imu.len() && ns(imu[k][0]) < f {
            let s = imu_sample(&imu[k]);
            let _ = multi_pose_fuse(
                None,
                None,
                None,
                None,
                Some(&s),
                None,
                None,
                None,
                None,
                None,
                None,
                cfg,
                &mut state,
            );
            if let Some(prev) = last {
                // The old coasting rule: the chip's raw rate applied on the rig's right.
                let dt = (s.timestamp_ns - prev.timestamp_ns) as f64 * 1e-9;
                let rv = [s.gx * dt, s.gy * dt, s.gz * dt];
                let angle = (rv[0] * rv[0] + rv[1] * rv[1] + rv[2] * rv[2]).sqrt();
                let dq = if angle < 1e-12 {
                    [1.0, 0.5 * rv[0], 0.5 * rv[1], 0.5 * rv[2]]
                } else {
                    let h = (0.5 * angle).sin() / angle;
                    [(0.5 * angle).cos(), rv[0] * h, rv[1] * h, rv[2] * h]
                };
                old_q = quat_mul(old_q, dq);
                let n = old_q.iter().map(|v| v * v).sum::<f64>().sqrt();
                old_q = old_q.map(|v| v / n);
            }
            last = Some(s);
            k += 1;
        }
        let Some(latest) = last else { continue };
        let truth = row[c_yaw];
        if row[c_true] < 0.45 {
            // At rest: the truth pose locks the node (with the newest sample again, so the
            // tick carries the IMU).
            let pose = rig_pose(f, row[c_x], row[c_y], truth);
            let (out, status) = multi_pose_fuse(
                Some(&pose),
                None,
                None,
                None,
                Some(&latest),
                None,
                None,
                None,
                None,
                None,
                None,
                cfg,
                &mut state,
            );
            assert!(out.pose.valid, "{board} {rate}: lock: {status}");
            let (s, c) = (0.5 * truth).sin_cos();
            old_q = [c, 0.0, 0.0, s];
        } else {
            let (out, status) = multi_pose_fuse(
                Some(&dropout(f)),
                None,
                None,
                None,
                Some(&latest),
                None,
                None,
                None,
                None,
                None,
                None,
                cfg,
                &mut state,
            );
            assert!(status.starts_with("IMU Coast"), "{board} {rate}: {status}");
            let rq = se3_quaternion(&out.pose.reference_from_rig.expect("rig"));
            let got = zyx_yaw([rq.w, rq.x, rq.y, rq.z]);
            new_errs.push(wrap_pi(got - truth).to_degrees());
            old_errs.push(wrap_pi(zyx_yaw(old_q) - truth).to_degrees());
        }
    }
    let stats = |e: &[f64]| {
        let worst = e.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let rms = (e.iter().map(|v| v * v).sum::<f64>() / e.len() as f64).sqrt();
        (worst, rms)
    };
    let (w, r) = stats(&new_errs);
    let (ow, or) = stats(&old_errs);
    (w, r, ow, or)
}

#[test]
fn multi_pose_fuse_coasts_on_the_imu_heading_over_the_rendered_drive() {
    let Some(dir) = std::env::var_os("EIDOS_DRIVE2_DIR") else {
        println!("skipped: set EIDOS_DRIVE2_DIR to the rendered drive's folder");
        return;
    };
    let dir = Path::new(&dir);
    let boards: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("boards.json")).expect("boards.json"),
    )
    .expect("boards.json parses");
    println!(
        "multi_pose_fuse coasting from 0.45 s: {:<20} {:>6}  {:>9} {:>8}  {:>9} {:>8}",
        "board", "rate", "worst deg", "rms deg", "old worst", "old rms"
    );
    let mut rows = Vec::new();
    for rate in ["1 kHz", "200 Hz"] {
        for board in BOARDS {
            let (w, r, ow, or) = run_multi_pose(dir, &boards, board, rate);
            println!(
                "multi_pose_fuse coasting from 0.45 s: {board:<20} {rate:>6}  {w:>9.3} {r:>8.3}  {ow:>9.1} {or:>8.1}"
            );
            rows.push((board, rate, w, ow));
        }
    }
    for (board, rate, w, ow) in rows {
        assert!(
            w <= BAR_DEG,
            "{board} {rate}: worst coasted yaw error {w:.3} deg over {BAR_DEG}"
        );
        assert!(
            ow > 5.0,
            "{board} {rate}: the old coasting's error {ow:.2} deg no longer shows the bug"
        );
    }
}

/// `multi_pose_fuse` fed by 20 ms batches (gyro turned into board axes, accelerometer
/// resampled to 0.8 times the gyro's rate on its own stamps), locked on truth at rest, then
/// coasting on the frames' own ticks, each after the batch covering it (`frame_after_batch`)
/// or as soon as its time is reached: worst and RMS yaw error (degrees) over the coasted
/// frames, how many batches went in, and when the worst was.
fn run_multi_pose_batches(
    dir: &Path,
    boards: &serde_json::Value,
    board: &str,
    rate: &str,
    frame_after_batch: bool,
) -> (f64, f64, usize, f64) {
    /// The accelerometer's stamps are offset from the gyro's.
    const ACCEL_PHASE_S: f64 = 0.37e-3;
    let m = robot_from_imu(boards, board);
    let rot = |v: [f64; 3]| [0, 1, 2].map(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2]);
    let reading = |t_s: f64, v: [f64; 3]| {
        let b = rot(v);
        ImuReading {
            at_ns: ns(t_s),
            x: b[0],
            y: b[1],
            z: b[2],
            model: true,
        }
    };
    let (suffix, gyro_hz) = if rate == "1 kHz" {
        ("", 1000.0)
    } else {
        ("_200hz", 200.0)
    };
    let (_, imu) = read_csv(&dir.join(format!("imu/{board}{suffix}_noisy.csv")));
    let gyro: Vec<ImuReading> = imu
        .iter()
        .map(|r| reading(r[0], [r[1], r[2], r[3]]))
        .collect();
    let accel_hz = 0.8 * gyro_hz;
    let (t_first, t_last) = (imu[0][0], imu[imu.len() - 1][0]);
    let mut accel = Vec::new();
    let mut j = 0;
    for n in 0.. {
        let t = t_first + ACCEL_PHASE_S + f64::from(n) / accel_hz;
        if t > t_last {
            break;
        }
        while j + 2 < imu.len() && imu[j + 1][0] < t {
            j += 1;
        }
        let (a, b) = (&imu[j], &imu[j + 1]);
        let f = (t - a[0]) / (b[0] - a[0]);
        accel.push(reading(t, [4, 5, 6].map(|c| a[c] + f * (b[c] - a[c]))));
    }

    let (header, cams) = read_csv(&dir.join(format!("cams/{board}_60fps.csv")));
    let col = |name: &str| header.iter().position(|h| h == name).expect(name);
    let (c_true, c_t, c_x, c_y, c_yaw) = (
        col("t_mid_true_s"),
        col("t_mid_board_s"),
        col("robot_x"),
        col("robot_y"),
        col("robot_yaw_rad"),
    );
    let cfg = MultiPoseFuseConfig {
        max_coast_ms: 20_000,
        ..MultiPoseFuseConfig::default()
    };
    let mut state = MultiPoseFuseState::default();
    let mut batch = ImuBatch {
        valid: true,
        ..ImuBatch::default()
    };
    let (mut gi, mut ai, mut batches) = (0, 0, 0);
    let mut batch_end = gyro[0].at_ns + BATCH_NS;
    // The same run with the fusion node on `imu_attitude`'s heading and up, in lockstep:
    // every output the same, bit for bit.
    let attitude = ImuAttitudeConfig::default();
    let mut imu_node = ImuAttitudeState::default();
    let mut wired_state = MultiPoseFuseState::default();
    let mut errs = Vec::new();
    for row in &cams {
        let f = ns(row[c_t]);
        let lead = if frame_after_batch { BATCH_NS } else { 0 };
        while batch_end < f + lead || (!frame_after_batch && batch_end == f) {
            batch.gyro.clear();
            batch.accel.clear();
            while gi < gyro.len() && gyro[gi].at_ns <= batch_end {
                batch.gyro.push(gyro[gi]);
                gi += 1;
            }
            while ai < accel.len() && accel[ai].at_ns <= batch_end {
                batch.accel.push(accel[ai]);
                ai += 1;
            }
            let own = multi_pose_fuse(
                None,
                None,
                None,
                None,
                None,
                None,
                Some(&batch),
                None,
                None,
                None,
                None,
                cfg,
                &mut state,
            );
            // The same batch through the IMU node (no frame: its newest reading's time),
            // the fusion node wired to its heading and up.
            let (up, heading) = imu_node.step(&attitude, None, Some(&batch), None);
            let wired = multi_pose_fuse(
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Some(&heading),
                Some(&up),
                None,
                None,
                cfg,
                &mut wired_state,
            );
            assert_eq!(*own.0, *wired.0, "{board} {rate}: batch tick");
            assert_eq!(*own.1, *wired.1, "{board} {rate}: batch tick");
            batches += 1;
            batch_end += BATCH_NS;
        }
        if batches == 0 {
            continue;
        }
        let truth = row[c_yaw];
        let pose = if row[c_true] < 0.45 {
            rig_pose(f, row[c_x], row[c_y], truth)
        } else {
            dropout(f)
        };
        let (out, status) = multi_pose_fuse(
            Some(&pose),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            cfg,
            &mut state,
        );
        // The wired path on the frame: the IMU node at the frame's time.
        let (up, heading) = imu_node.step(&attitude, Some(f), None, None);
        let wired = multi_pose_fuse(
            Some(&pose),
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&heading),
            Some(&up),
            None,
            None,
            cfg,
            &mut wired_state,
        );
        assert_eq!(
            *out, *wired.0,
            "{board} {rate}: frame at {:.3} s",
            row[c_true]
        );
        assert_eq!(
            *status, *wired.1,
            "{board} {rate}: frame at {:.3} s",
            row[c_true]
        );
        if row[c_true] < 0.45 {
            assert!(out.pose.valid, "{board} {rate}: lock: {status}");
        } else {
            assert!(status.starts_with("IMU Coast"), "{board} {rate}: {status}");
            let rq = se3_quaternion(&out.pose.reference_from_rig.expect("rig"));
            let got = zyx_yaw([rq.w, rq.x, rq.y, rq.z]);
            errs.push((row[c_true], wrap_pi(got - truth).to_degrees()));
        }
    }
    let (worst_t, worst) =
        errs.iter().fold(
            (0.0, 0.0f64),
            |m, &(t, v)| if v.abs() > m.1 { (t, v.abs()) } else { m },
        );
    let rms = (errs.iter().map(|(_, v)| v * v).sum::<f64>() / errs.len() as f64).sqrt();
    (worst, rms, batches, worst_t)
}

#[test]
fn multi_pose_fuse_coasts_on_imu_batches_over_the_rendered_drive() {
    let Some(dir) = std::env::var_os("EIDOS_DRIVE2_DIR") else {
        println!("skipped: set EIDOS_DRIVE2_DIR to the rendered drive's folder");
        return;
    };
    let dir = Path::new(&dir);
    let boards: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("boards.json")).expect("boards.json"),
    )
    .expect("boards.json parses");
    let mut rows = Vec::new();
    for frame_after_batch in [true, false] {
        let order = if frame_after_batch {
            "frame after its batch"
        } else {
            "frame up to 20 ms ahead"
        };
        for rate in ["1 kHz", "200 Hz"] {
            for board in BOARDS {
                let (w, r, n, wt) =
                    run_multi_pose_batches(dir, &boards, board, rate, frame_after_batch);
                println!(
                    "multi_pose_fuse on 20 ms batches, {order:<23}: {board:<20} {rate:>6}  worst {w:.3} deg (at {wt:.2} s)  rms {r:.3} deg  ({n} batches)"
                );
                if frame_after_batch {
                    rows.push((board, rate, w));
                }
            }
        }
    }
    for (board, rate, w) in rows {
        assert!(
            w <= BAR_DEG,
            "{board} {rate}: worst coasted yaw error {w:.3} deg over {BAR_DEG}"
        );
    }
}
