//! Pure-`f32`, zero-allocation, `#![no_std]` multi-tag board pose
//! disambiguation and rigid planar grid-board tracking for hardware-FPU 32-bit
//! MCUs (`riscv32imafc`, `xtensa`, `thumbv7em-eabihf`).
//!
//! Provides two complementary zero-alloc tools that eliminate single-tag planar
//! IPPE yaw-flip ambiguity whenever `>= 2` tags are visible simultaneously:
//!
//! 1. **Layout-free coplanar disambiguation** ([`disambiguate_coplanar_poses_f32`],
//!    [`disambiguate_coplanar_poses_with_prior_f32`]): requires **no** inter-tag
//!    coordinates or board spacing. Every tag mounted on a flat board or wall
//!    shares the same 3D camera-frame surface normal (`n = R[:, 2]`), whereas
//!    flipped IPPE ghost branches reflect across each tag's distinct viewing ray
//!    and disagree. Scoring all candidate normals with a truncated-quadratic
//!    consensus kernel selects the true branch for every tag in `O(M^2)` pure
//!    `f32` arithmetic.
//! 2. **Rigid planar grid-board 6-DOF solver and temporal tracker**
//!    ([`GridBoardLayoutF32`], [`estimate_grid_board_pose_f32`],
//!    [`TemporalGridBoardPoseTrackerF32`]): computes every tag's centered board
//!    pose on the fly (zero heap allocation, up to
//!    [`MAX_BOARD_OBSERVATIONS_F32`] = 64 simultaneous tags), fuses all observed
//!    tags jointly via [`estimate_multitag_pose_f32`] (both-branch IPPE seeding
//!    and two-stage Huber M-estimator IRLS), and maintains single-tag temporal
//!    rotation continuity plus [`Se3OneEuroFilterF32`] smoothing when occlusions
//!    briefly drop the visible tag count to 1.
//!
//! Contains zero heap allocations, zero `unsafe`, zero `f64`, zero `u64`
//! division, and zero `libm` trig/exp/sqrt calls.

use super::f32_filter::{OneEuroPoseConfigF32, Se3OneEuroFilterF32};
use super::f32_multitag::{
    MultiTagConfigF32, MultiTagPoseSolutionF32, Se3F32, TagFieldObservationF32, TagFieldPoseF32,
    estimate_multitag_pose_f32,
};
use super::f32_square::{
    PoseCandidateF32, PreparedCameraF32, SquarePoseSolutionF32, rsqrt_positive_f32,
    solve_square_pnp_prepared_f32,
};

/// Floor added to reprojection errors when computing IPPE error ratios.
const ERROR_FLOOR_PX_F32: f32 = 1e-6;

/// Identity 3x3 rotation matrix.
const IDENTITY_ROT_F32: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// Maximum simultaneous board tag observations fused on the stack with zero
/// heap allocation (matches the 64-tag dense board tracker capacity).
pub const MAX_BOARD_OBSERVATIONS_F32: usize = 64;

/// Configuration for layout-free coplanar surface-normal disambiguation
/// ([`disambiguate_coplanar_poses_f32`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoplanarDisambiguationConfigF32 {
    /// Maximum allowed `alt.rms_px / max(best.rms_px, noise_floor_px)` ratio
    /// for admitting a tag's alternative IPPE branch (default: `4.0`).
    pub max_error_ratio: f32,
    /// Sub-pixel noise floor in pixels applied to `best.rms_px` when evaluating
    /// `max_error_ratio` (default: `0.25`). Prevents lucky near-zero `best`
    /// residuals on noisy corners from rejecting a true sub-pixel `alt` branch.
    pub noise_floor_px: f32,
    /// Minimum dot-product improvement `dot(n*, n_alt) - dot(n*, n_best)`
    /// required to choose `alt` over `best` (default: `0.02`, prevents swapping
    /// near-identical head-on branches).
    pub min_normal_margin: f32,
    /// Consensus vote weight for unambiguous oblique tags (`ambiguity < 0.25`,
    /// default: `2.0`; ambiguous tags vote with weight `1.0`).
    pub clear_tag_weight: f32,
    /// Consensus vote weight for an optional temporal prior normal in
    /// [`disambiguate_coplanar_poses_with_prior_f32`] (default: `1.5`).
    pub prior_normal_weight: f32,
}

impl CoplanarDisambiguationConfigF32 {
    /// Balanced default for coplanar multi-tag walls and boards.
    pub const DEFAULT: Self = Self {
        max_error_ratio: 4.0,
        noise_floor_px: 0.25,
        min_normal_margin: 0.02,
        clear_tag_weight: 2.0,
        prior_normal_weight: 1.5,
    };
}

impl Default for CoplanarDisambiguationConfigF32 {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Summary returned by [`disambiguate_coplanar_poses_f32`] and
/// [`disambiguate_coplanar_poses_with_prior_f32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoplanarDisambiguationResultF32 {
    /// Number of disambiguated tag poses written into `out`.
    pub count: usize,
    /// Number of tags for which the alternative IPPE branch was chosen over
    /// `best` to match the coplanar surface-normal consensus.
    pub flipped_count: usize,
    /// Unit consensus surface normal (`+z` column `R[:, 2]` in camera frame)
    /// averaged across all selected coplanar poses.
    pub consensus_normal: [f32; 3],
    /// Mean cosine alignment `dot(consensus_normal, n_i)` across the selected
    /// tag normals (near `1.0` when all visible tags are cleanly coplanar).
    pub mean_normal_alignment: f32,
}

#[inline(always)]
fn rot_normal_f32(r: &[[f32; 3]; 3]) -> [f32; 3] {
    [r[0][2], r[1][2], r[2][2]]
}

#[inline(always)]
fn dot3_f32(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline(always)]
fn cross3_f32(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline(always)]
fn normalize3_f32(v: [f32; 3]) -> Option<[f32; 3]> {
    let n2 = dot3_f32(v, v);
    if !n2.is_finite() || n2 <= 1e-12 {
        return None;
    }
    let inv = rsqrt_positive_f32(n2);
    Some([v[0] * inv, v[1] * inv, v[2] * inv])
}

/// Smooth outlier-robust normal alignment kernel on `d = dot(n_a, n_b)`:
/// peaks sharply at `1.0` for normals agreeing within `~18 deg` (`1 - d < 0.05`)
/// so flipped IPPE ghost normals and corrupted corner outliers contribute near
/// zero, while retaining a small linear slope for wide-angle fallback.
#[inline(always)]
fn normal_consensus_kernel_f32(dot: f32) -> f32 {
    let d = dot.clamp(-1.0, 1.0);
    let inlier = (1.0 - (1.0 - d) * 20.0).max(0.0);
    inlier * inlier + 0.05 * d
}

#[inline(always)]
fn alt_admissible(
    sol: &SquarePoseSolutionF32,
    max_error_ratio: f32,
    noise_floor_px: f32,
) -> Option<PoseCandidateF32> {
    let alt = sol.alternative?;
    if !max_error_ratio.is_finite() || max_error_ratio < 1.0 {
        return None;
    }
    let floor = if noise_floor_px.is_finite() && noise_floor_px > ERROR_FLOOR_PX_F32 {
        noise_floor_px
    } else {
        ERROR_FLOOR_PX_F32
    };
    let best_err = sol.best.rms_px.max(floor);
    let alt_err = alt.rms_px.max(0.0);
    (alt_err <= best_err * max_error_ratio).then_some(alt)
}

#[inline(always)]
fn tag_vote_weight(sol: &SquarePoseSolutionF32, clear_weight: f32) -> f32 {
    if sol.ambiguity < 0.25 && clear_weight.is_finite() && clear_weight > 1.0 {
        clear_weight
    } else {
        1.0
    }
}

/// Disambiguates a slice of coplanar single-tag IPPE solutions
/// (`solutions[..n]`) **without** requiring known board coordinates or spacing,
/// writing the selected [`PoseCandidateF32`] for each tag into `out[..n]`.
///
/// Every tag on a flat surface shares the same camera-frame surface normal
/// (`R[:, 2]`), while flipped IPPE ghost solutions reflect across each tag's
/// distinct viewing ray and diverge. Whenever `>= 2` tags are visible, scoring
/// all candidate normals across the group identifies the true board normal and
/// selects the consistent IPPE branch for every tag.
pub fn disambiguate_coplanar_poses_f32(
    solutions: &[SquarePoseSolutionF32],
    config: &CoplanarDisambiguationConfigF32,
    out: &mut [PoseCandidateF32],
) -> CoplanarDisambiguationResultF32 {
    disambiguate_coplanar_poses_with_prior_f32(solutions, None, config, out)
}

/// Like [`disambiguate_coplanar_poses_f32`], additionally incorporating an
/// optional unit temporal `prior_normal` (e.g., `consensus_normal` from the
/// previous frame) so coplanar consensus and temporal continuity reinforce each
/// other — including single-tag frames (`solutions.len() == 1`).
pub fn disambiguate_coplanar_poses_with_prior_f32(
    solutions: &[SquarePoseSolutionF32],
    prior_normal: Option<[f32; 3]>,
    config: &CoplanarDisambiguationConfigF32,
    out: &mut [PoseCandidateF32],
) -> CoplanarDisambiguationResultF32 {
    let n = solutions.len().min(out.len());
    if n == 0 {
        return CoplanarDisambiguationResultF32 {
            count: 0,
            flipped_count: 0,
            consensus_normal: prior_normal
                .and_then(normalize3_f32)
                .unwrap_or([0.0, 0.0, 1.0]),
            mean_normal_alignment: 0.0,
        };
    }

    let sols = &solutions[..n];
    let prior = prior_normal.and_then(normalize3_f32);
    let max_ratio = if config.max_error_ratio.is_finite() && config.max_error_ratio >= 1.0 {
        config.max_error_ratio
    } else {
        1.0
    };
    let noise_floor = config.noise_floor_px;
    let min_margin = if config.min_normal_margin.is_finite() && config.min_normal_margin >= 0.0 {
        config.min_normal_margin
    } else {
        0.0
    };
    let clear_w = config.clear_tag_weight;
    let prior_w = if config.prior_normal_weight.is_finite() && config.prior_normal_weight > 0.0 {
        config.prior_normal_weight
    } else {
        0.0
    };

    // Single tag with no temporal prior: no coplanar partner exists, return `best`.
    if n == 1 && prior.is_none() {
        let best = sols[0].best;
        out[0] = best;
        let normal = normalize3_f32(rot_normal_f32(&best.camera_from_object.rotation))
            .unwrap_or([0.0, 0.0, 1.0]);
        return CoplanarDisambiguationResultF32 {
            count: 1,
            flipped_count: 0,
            consensus_normal: normal,
            mean_normal_alignment: 1.0,
        };
    }

    let score_candidate_normal = |cand_n: [f32; 3], prefer_best_bonus: f32| -> f32 {
        let mut score = prefer_best_bonus;
        for s in sols {
            let w = tag_vote_weight(s, clear_w);
            let n0 = rot_normal_f32(&s.best.camera_from_object.rotation);
            let mut best_d = dot3_f32(cand_n, n0);
            if let Some(alt) = alt_admissible(s, max_ratio, noise_floor) {
                let n1 = rot_normal_f32(&alt.camera_from_object.rotation);
                let d1 = dot3_f32(cand_n, n1);
                if d1 > best_d {
                    best_d = d1;
                }
            }
            score += w * normal_consensus_kernel_f32(best_d);
        }
        if let Some(pn) = prior {
            score += prior_w * normal_consensus_kernel_f32(dot3_f32(cand_n, pn));
        }
        score
    };

    // Evaluate every admissible branch normal (plus the temporal prior, if any)
    // as a consensus hypothesis.
    let mut best_normal = prior.unwrap_or_else(|| {
        normalize3_f32(rot_normal_f32(&sols[0].best.camera_from_object.rotation))
            .unwrap_or([0.0, 0.0, 1.0])
    });
    let mut best_score = if let Some(pn) = prior {
        score_candidate_normal(pn, 0.0)
    } else {
        f32::NEG_INFINITY
    };

    for s in sols {
        if let Some(n0) = normalize3_f32(rot_normal_f32(&s.best.camera_from_object.rotation)) {
            let sc = score_candidate_normal(n0, 1e-3);
            if sc > best_score {
                best_score = sc;
                best_normal = n0;
            }
        }
        if let Some(alt) = alt_admissible(s, max_ratio, noise_floor)
            && let Some(n1) = normalize3_f32(rot_normal_f32(&alt.camera_from_object.rotation))
        {
            let sc = score_candidate_normal(n1, 0.0);
            if sc > best_score {
                best_score = sc;
                best_normal = n1;
            }
        }
    }

    // Refine the consensus normal by weighted vector averaging of aligned
    // branches (only inliers with `dot > 0.90` contribute to suppress outliers).
    let mut acc = [0.0f32; 3];
    for s in sols {
        let w = tag_vote_weight(s, clear_w);
        let n0 = rot_normal_f32(&s.best.camera_from_object.rotation);
        let d0 = dot3_f32(best_normal, n0);
        let mut chosen_n = n0;
        let mut chosen_d = d0;
        if let Some(alt) = alt_admissible(s, max_ratio, noise_floor) {
            let n1 = rot_normal_f32(&alt.camera_from_object.rotation);
            let d1 = dot3_f32(best_normal, n1);
            if d1 > d0 + min_margin {
                chosen_n = n1;
                chosen_d = d1;
            }
        }
        if chosen_d > 0.90 {
            acc[0] += w * chosen_n[0];
            acc[1] += w * chosen_n[1];
            acc[2] += w * chosen_n[2];
        }
    }
    let consensus_normal = normalize3_f32(acc).unwrap_or(best_normal);

    // Final branch selection against the denoised consensus normal.
    let mut flipped_count = 0usize;
    let mut align_sum = 0.0f32;
    for (s, dst) in sols.iter().zip(out.iter_mut()) {
        let n0 = rot_normal_f32(&s.best.camera_from_object.rotation);
        let d0 = dot3_f32(consensus_normal, n0);
        let mut chosen = s.best;
        let mut chosen_d = d0;
        if let Some(alt) = alt_admissible(s, max_ratio, noise_floor) {
            let n1 = rot_normal_f32(&alt.camera_from_object.rotation);
            let d1 = dot3_f32(consensus_normal, n1);
            if d1 > d0 + min_margin {
                chosen = alt;
                chosen_d = d1;
                flipped_count += 1;
            }
        }
        *dst = chosen;
        align_sum += chosen_d.clamp(-1.0, 1.0);
    }

    CoplanarDisambiguationResultF32 {
        count: n,
        flipped_count,
        consensus_normal,
        mean_normal_alignment: align_sum / n as f32,
    }
}

/// Projects each coplanar tag pose in `poses` whose surface normal agrees with
/// `consensus_normal` (`dot(n_tag, n_board) >= max_align_angle_cos`) onto the
/// exact shared consensus board normal `consensus_normal` using closed-form
/// pure-`f32` Procrustes SO(3) alignment (`min ||R' - R||_F` subject to
/// `R'[:, 2] = n_board`).
///
/// For each inlier tag:
/// - Sets column 2 (`z`) to the unit `consensus_normal`.
/// - Computes the Frobenius-optimal in-plane tangent vector
///   `u = (x - dot(x, z) * z) + (y × z)`, which symmetrically combines both
///   live `(x, y)` in-plane roll axes (exact geodesic minimum-angle rotation
///   mapping `n_tag -> z`, preserving live in-plane roll with zero asymmetric
///   bias), normalizes `x' = normalize(u)`, and sets `y' = normalize(z × x')`
///   for an exact right-handed `SO(3)` rotation (`det(R') = +1`, `R'^T R' = I`).
/// - Leaves `translation` and `rms_px` untouched.
///
/// Tags whose surface normal disagrees with `consensus_normal`
/// (`dot(n_tag, n_board) < max_align_angle_cos`, e.g., a tag mounted on a
/// perpendicular wall or separate plane) are left completely untouched.
///
/// Returns the number of refined poses (`0` if `consensus_normal` is
/// zero/non-finite or `max_align_angle_cos` is non-finite). Zero heap
/// allocation, zero `unsafe`, zero `f64`, zero `u64` division, and zero
/// `libm` trig/exp/sqrt calls.
pub fn refine_coplanar_tag_orientations_f32(
    poses: &mut [PoseCandidateF32],
    consensus_normal: [f32; 3],
    max_align_angle_cos: f32,
) -> usize {
    if !max_align_angle_cos.is_finite() {
        return 0;
    }
    let Some(z) = normalize3_f32(consensus_normal) else {
        return 0;
    };

    let mut refined = 0usize;
    for pose in poses.iter_mut() {
        let r = pose.camera_from_object.rotation;
        let Some(n_tag) = normalize3_f32(rot_normal_f32(&r)) else {
            continue;
        };
        if dot3_f32(n_tag, z) < max_align_angle_cos {
            continue;
        }
        let x = [r[0][0], r[1][0], r[2][0]];
        let y = [r[0][1], r[1][1], r[2][1]];
        let xdz = dot3_f32(x, z);
        let x_perp = [x[0] - xdz * z[0], x[1] - xdz * z[1], x[2] - xdz * z[2]];
        let yz = cross3_f32(y, z);
        // Closed-form Frobenius-nearest SO(3) tangent projection:
        // `argmax_{x' ⟂ z} (x · x' + y · (z × x')) = normalize(x_perp + y × z)`.
        let u = [x_perp[0] + yz[0], x_perp[1] + yz[1], x_perp[2] + yz[2]];
        let Some(x_new) = normalize3_f32(u).or_else(|| normalize3_f32(x_perp)) else {
            continue;
        };
        let Some(y_new) = normalize3_f32(cross3_f32(z, x_new)) else {
            continue;
        };
        pose.camera_from_object.rotation = [
            [x_new[0], y_new[0], z[0]],
            [x_new[1], y_new[1], z[1]],
            [x_new[2], y_new[2], z[2]],
        ];
        refined += 1;
    }
    refined
}

/// Parametric planar grid board of equally sized square fiducial tags
/// (`cols × rows`, row-major sequential IDs starting at `first_tag_id`).
///
/// The board coordinate frame is right-handed and centered at the geometric
/// center of the grid (optimal numerical conditioning for single-precision
/// 6x6 Gauss-Newton / LM):
/// - `+x` right across columns (`0 .. cols - 1`)
/// - `+y` down across rows (`0 .. rows - 1`)
/// - `+z` into the board plane (matching each tag's local `+z` so every tag's
///   `board_from_tag.rotation` is the identity matrix)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridBoardLayoutF32 {
    /// Number of marker columns along `+x` (must be `>= 1`).
    pub cols: u16,
    /// Number of marker rows along `+y` (must be `>= 1`).
    pub rows: u16,
    /// Marker ID at row `0`, column `0`.
    pub first_tag_id: u32,
    /// Physical edge length of each square marker in metres (`> 0.0`).
    pub tag_size_m: f32,
    /// Physical edge-to-edge gap between adjacent markers in metres (`>= 0.0`).
    /// Center-to-center pitch is `tag_size_m + tag_spacing_m`.
    pub tag_spacing_m: f32,
}

impl GridBoardLayoutF32 {
    /// Creates a parametric planar grid-board layout.
    #[inline]
    pub const fn new(
        cols: u16,
        rows: u16,
        first_tag_id: u32,
        tag_size_m: f32,
        tag_spacing_m: f32,
    ) -> Self {
        Self {
            cols,
            rows,
            first_tag_id,
            tag_size_m,
            tag_spacing_m,
        }
    }

    /// Total number of tags in the grid (`cols * rows`).
    #[inline]
    pub const fn tag_count(&self) -> u32 {
        (self.cols as u32) * (self.rows as u32)
    }

    /// Returns `true` when dimensions and metric sizes are valid and finite.
    #[inline]
    pub fn is_valid(&self) -> bool {
        self.cols > 0
            && self.rows > 0
            && self.tag_size_m.is_finite()
            && self.tag_size_m > 0.0
            && self.tag_spacing_m.is_finite()
            && self.tag_spacing_m >= 0.0
    }

    /// Computes the centered 3D board-frame coordinates `[x, y, 0.0]` of
    /// `tag_id`, or `None` if the layout is invalid or `tag_id` is not on the
    /// board.
    #[inline]
    pub fn tag_center_in_board(&self, tag_id: u32) -> Option<[f32; 3]> {
        if !self.is_valid() {
            return None;
        }
        let offset = tag_id.checked_sub(self.first_tag_id)?;
        if offset >= self.tag_count() {
            return None;
        }
        let cols = self.cols as u32;
        let col = offset % cols;
        let row = offset / cols;
        let pitch = self.tag_size_m + self.tag_spacing_m;
        let x = (col as f32 - 0.5 * (self.cols - 1) as f32) * pitch;
        let y = (row as f32 - 0.5 * (self.rows - 1) as f32) * pitch;
        Some([x, y, 0.0])
    }

    /// Returns the known [`TagFieldPoseF32`] (`board_from_tag`) of `tag_id` on
    /// this board, or `None` if `tag_id` does not belong to the board or
    /// exceeds `u16::MAX`.
    #[inline]
    pub fn tag_field_pose(&self, tag_id: u32) -> Option<TagFieldPoseF32> {
        let id_u16 = u16::try_from(tag_id).ok()?;
        let center = self.tag_center_in_board(tag_id)?;
        Some(TagFieldPoseF32 {
            tag_id: id_u16,
            tag_size_m: self.tag_size_m,
            field_from_tag: Se3F32 {
                rotation: IDENTITY_ROT_F32,
                translation: center,
            },
        })
    }
}

/// One detected fiducial tag observation `(tag_id, distorted image corners)`
/// passed to [`estimate_grid_board_pose_f32`] or
/// [`TemporalGridBoardPoseTrackerF32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardTagObservationF32 {
    /// Decoded marker ID.
    pub tag_id: u32,
    /// Distorted pixel corners in marker order `(TL, TR, BR, BL)`.
    pub corners: [[f32; 2]; 4],
}

/// Maps `observations` belonging to `layout` into a fixed stack buffer
/// (deduplicating repeated tag IDs and capping at `MAX_BOARD_OBSERVATIONS_F32`).
fn collect_board_observations(
    layout: &GridBoardLayoutF32,
    observations: &[BoardTagObservationF32],
    buf: &mut [TagFieldObservationF32; MAX_BOARD_OBSERVATIONS_F32],
) -> usize {
    if !layout.is_valid() {
        return 0;
    }
    let mut count = 0usize;
    for obs in observations {
        if count >= MAX_BOARD_OBSERVATIONS_F32 {
            break;
        }
        let Some(field_pose) = layout.tag_field_pose(obs.tag_id) else {
            continue;
        };
        if buf[..count]
            .iter()
            .any(|prev| prev.field_pose.tag_id == field_pose.tag_id)
        {
            continue;
        }
        buf[count] = TagFieldObservationF32 {
            field_pose,
            corners: obs.corners,
        };
        count += 1;
    }
    count
}

#[inline]
fn empty_observation() -> TagFieldObservationF32 {
    TagFieldObservationF32 {
        field_pose: TagFieldPoseF32 {
            tag_id: 0,
            tag_size_m: 0.0,
            field_from_tag: Se3F32 {
                rotation: IDENTITY_ROT_F32,
                translation: [0.0; 3],
            },
        },
        corners: [[0.0; 2]; 4],
    }
}

/// Zero-allocation pure-`f32` rigid planar grid-board 6-DOF pose solver.
///
/// Maps up to [`MAX_BOARD_OBSERVATIONS_F32`] (64) detected board tags on the
/// stack and solves jointly with [`estimate_multitag_pose_f32`], evaluating
/// both IPPE branches of every tag across all `4 * N` corners and polishing
/// with two-stage Huber M-estimator IRLS. Whenever `>= 2` board tags are
/// visible, single-tag planar yaw-flip ambiguity is eliminated.
pub fn estimate_grid_board_pose_f32(
    layout: &GridBoardLayoutF32,
    observations: &[BoardTagObservationF32],
    camera: &PreparedCameraF32,
    config: &MultiTagConfigF32,
) -> Option<MultiTagPoseSolutionF32> {
    let mut buf = [empty_observation(); MAX_BOARD_OBSERVATIONS_F32];
    let count = collect_board_observations(layout, observations, &mut buf);
    if count == 0 {
        return None;
    }
    estimate_multitag_pose_f32(&buf[..count], camera, config)
}

/// Configuration for [`TemporalGridBoardPoseTrackerF32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TemporalBoardPoseConfigF32 {
    /// Joint multi-tag solver configuration used whenever `>= 2` board tags
    /// are visible (and on cold single-tag initialization when `min_tags <= 1`).
    pub multitag: MultiTagConfigF32,
    /// Adaptive 6-DOF 1-Euro smoother configuration applied to the board pose.
    pub smoother: OneEuroPoseConfigF32,
    /// Maximum allowed `alt / best` reprojection error ratio for temporal
    /// rotation-continuity branch selection when an occlusion temporarily
    /// leaves only 1 board tag visible (default: `3.0`).
    pub single_tag_max_error_ratio: f32,
    /// Consecutive missed frames (0 visible board tags) before resetting the
    /// temporal pose prior and 1-Euro filter (default: `8`).
    pub max_missed_frames: u32,
}

impl TemporalBoardPoseConfigF32 {
    /// Balanced default for real-time 30–120 FPS rigid board tracking.
    pub const DEFAULT: Self = Self {
        multitag: MultiTagConfigF32::DEFAULT,
        smoother: OneEuroPoseConfigF32::DEFAULT,
        single_tag_max_error_ratio: 3.5,
        max_missed_frames: 8,
    };

    /// Responsive AR-overlay preset for smooth 3D board overlays.
    pub const AR_OVERLAY: Self = Self {
        multitag: MultiTagConfigF32::DEFAULT,
        smoother: OneEuroPoseConfigF32::AR_OVERLAY,
        single_tag_max_error_ratio: 3.5,
        max_missed_frames: 8,
    };

    /// Crisp zero-lag AR-overlay preset for live moving boards: unfiltered
    /// zero-lag translation, light fast-reacting rotation smoothing with
    /// instant `> 35 deg` snap, and tighter `single_tag_max_error_ratio = 1.8`.
    pub const AR_ZERO_LAG: Self = Self {
        multitag: MultiTagConfigF32::DEFAULT,
        smoother: OneEuroPoseConfigF32::AR_ZERO_LAG,
        single_tag_max_error_ratio: 1.8,
        max_missed_frames: 8,
    };
}

impl Default for TemporalBoardPoseConfigF32 {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Per-frame output of [`TemporalGridBoardPoseTrackerF32::update`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardPoseTrackResultF32 {
    /// Unsmoothed single-frame `camera_from_board` pose.
    pub raw_camera_from_board: Se3F32,
    /// Temporally smoothed `camera_from_board` pose (via [`Se3OneEuroFilterF32`]).
    pub smoothed_camera_from_board: Se3F32,
    /// Inverse of `smoothed_camera_from_board`: camera pose in the board frame
    /// (`p_board = R * p_cam + t`).
    pub board_from_camera: Se3F32,
    /// Reprojection RMS error in pixels of the raw frame solve.
    pub rms_px: f32,
    /// Number of inlier board tags used in this frame.
    pub inlier_tags: u16,
    /// `true` when `>= 2` board tags were fused jointly (geometric multi-tag
    /// disambiguation); `false` when only 1 board tag was visible (temporal
    /// rotation continuity fallback).
    pub used_multitag_disambiguation: bool,
}

/// Pure-`f32`, zero-allocation temporal rigid grid-board 6-DOF pose tracker.
///
/// Combines joint multi-tag pose disambiguation ([`estimate_multitag_pose_f32`])
/// when `>= 2` board tags are visible, temporal IPPE rotation-continuity
/// fallback ([`SquarePoseSolutionF32::select_closest_rotation_mat`]) during
/// temporary 1-tag occlusions, and adaptive [`Se3OneEuroFilterF32`] smoothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TemporalGridBoardPoseTrackerF32 {
    layout: GridBoardLayoutF32,
    config: TemporalBoardPoseConfigF32,
    smoother: Se3OneEuroFilterF32,
    last_camera_from_board: Option<Se3F32>,
    missed_frames: u32,
}

impl TemporalGridBoardPoseTrackerF32 {
    /// Creates a new tracker for `layout` with `config`.
    #[inline]
    pub const fn new(layout: GridBoardLayoutF32, config: TemporalBoardPoseConfigF32) -> Self {
        Self {
            layout,
            config,
            smoother: Se3OneEuroFilterF32::new(config.smoother),
            last_camera_from_board: None,
            missed_frames: 0,
        }
    }

    /// Returns the board layout.
    #[inline]
    pub const fn layout(&self) -> GridBoardLayoutF32 {
        self.layout
    }

    /// Returns the tracker configuration.
    #[inline]
    pub const fn config(&self) -> TemporalBoardPoseConfigF32 {
        self.config
    }

    /// Returns the most recent raw `camera_from_board` pose, if tracked.
    #[inline]
    pub const fn last_pose(&self) -> Option<Se3F32> {
        self.last_camera_from_board
    }

    /// Clears the temporal pose prior and 1-Euro smoother state.
    #[inline]
    pub fn reset(&mut self) {
        self.smoother.reset();
        self.last_camera_from_board = None;
        self.missed_frames = 0;
    }

    /// Updates the board pose from the current frame's detected tag
    /// `observations` and elapsed frame period `dt_s` (seconds).
    ///
    /// Returns `None` if no valid board pose could be solved on this frame
    /// (incrementing the missed-frame counter and resetting state once
    /// `max_missed_frames` is exceeded).
    pub fn update(
        &mut self,
        observations: &[BoardTagObservationF32],
        camera: &PreparedCameraF32,
        dt_s: f32,
    ) -> Option<BoardPoseTrackResultF32> {
        let mut buf = [empty_observation(); MAX_BOARD_OBSERVATIONS_F32];
        let count = collect_board_observations(&self.layout, observations, &mut buf);
        if count == 0 {
            self.record_miss();
            return None;
        }

        // Case 1: `>= 2` board tags -> full geometric multi-tag disambiguation
        // + two-stage Huber IRLS.
        if count >= 2 {
            let Some(sol) =
                estimate_multitag_pose_f32(&buf[..count], camera, &self.config.multitag)
            else {
                self.record_miss();
                return None;
            };
            self.missed_frames = 0;
            self.last_camera_from_board = Some(sol.camera_from_field);
            let smoothed = self.smoother.update(sol.camera_from_field, dt_s);
            return Some(BoardPoseTrackResultF32 {
                raw_camera_from_board: sol.camera_from_field,
                smoothed_camera_from_board: smoothed,
                board_from_camera: smoothed.inverse(),
                rms_px: sol.rms_px,
                inlier_tags: sol.inlier_tags,
                used_multitag_disambiguation: true,
            });
        }

        // Case 2: Exactly 1 visible board tag.
        // If we already hold a tracked board rotation, select the single-tag
        // IPPE branch closest to the previous board rotation (all board tags
        // share `board_from_tag.rotation == I_3`, so `R_cam_tag == R_cam_board`).
        let obs = buf[0];
        if let Some(prev) = self.last_camera_from_board {
            let Some(sq) =
                solve_square_pnp_prepared_f32(&obs.corners, obs.field_pose.tag_size_m, camera)
            else {
                self.record_miss();
                return None;
            };
            let (chosen, _) = sq
                .select_closest_rotation_mat(prev.rotation, self.config.single_tag_max_error_ratio);
            let r = chosen.camera_from_object.rotation;
            let t_tag = chosen.camera_from_object.translation;
            let p_tag = obs.field_pose.field_from_tag.translation;
            // `p_cam = R * (p_board - p_tag) + t_tag = R * p_board + (t_tag - R * p_tag)`.
            let rp = [
                r[0][0] * p_tag[0] + r[0][1] * p_tag[1] + r[0][2] * p_tag[2],
                r[1][0] * p_tag[0] + r[1][1] * p_tag[1] + r[1][2] * p_tag[2],
                r[2][0] * p_tag[0] + r[2][1] * p_tag[1] + r[2][2] * p_tag[2],
            ];
            let raw = Se3F32 {
                rotation: r,
                translation: [t_tag[0] - rp[0], t_tag[1] - rp[1], t_tag[2] - rp[2]],
            };
            self.missed_frames = 0;
            self.last_camera_from_board = Some(raw);
            let smoothed = self.smoother.update(raw, dt_s);
            return Some(BoardPoseTrackResultF32 {
                raw_camera_from_board: raw,
                smoothed_camera_from_board: smoothed,
                board_from_camera: smoothed.inverse(),
                rms_px: chosen.rms_px,
                inlier_tags: 1,
                used_multitag_disambiguation: false,
            });
        }

        // Case 3: Cold start with 1 visible board tag.
        if self.config.multitag.min_tags > 1 {
            self.record_miss();
            return None;
        }
        let Some(sol) = estimate_multitag_pose_f32(&buf[..1], camera, &self.config.multitag) else {
            self.record_miss();
            return None;
        };
        self.missed_frames = 0;
        self.last_camera_from_board = Some(sol.camera_from_field);
        let smoothed = self.smoother.update(sol.camera_from_field, dt_s);
        Some(BoardPoseTrackResultF32 {
            raw_camera_from_board: sol.camera_from_field,
            smoothed_camera_from_board: smoothed,
            board_from_camera: smoothed.inverse(),
            rms_px: sol.rms_px,
            inlier_tags: sol.inlier_tags,
            used_multitag_disambiguation: false,
        })
    }

    #[inline]
    fn record_miss(&mut self) {
        self.missed_frames = self.missed_frames.saturating_add(1);
        if self.missed_frames > self.config.max_missed_frames {
            self.reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pnp::f32_multitag::{mat3_mul_f32, so3_exp_f32};
    use crate::pnp::f32_square::{CameraCalibrationF32, project_camera_point_f32};

    fn rot_error_deg(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> f32 {
        let mut tr = 0.0f32;
        for c in 0..3 {
            tr += a[0][c] * b[0][c] + a[1][c] * b[1][c] + a[2][c] * b[2][c];
        }
        let cos_t = ((tr - 1.0) * 0.5).clamp(-1.0, 1.0);
        cos_t.acos().to_degrees()
    }

    fn vec_l2_mm(a: [f32; 3], b: [f32; 3]) -> f32 {
        let dx = a[0] - b[0];
        let dy = a[1] - b[1];
        let dz = a[2] - b[2];
        (dx * dx + dy * dy + dz * dz).sqrt() * 1000.0
    }

    fn project_tag_corners(
        cal: &CameraCalibrationF32,
        cam_from_board: &Se3F32,
        tag_pose: &TagFieldPoseF32,
    ) -> [[f32; 2]; 4] {
        let half = tag_pose.tag_size_m * 0.5;
        let local = [
            [-half, -half, 0.0],
            [half, -half, 0.0],
            [half, half, 0.0],
            [-half, half, 0.0],
        ];
        let cam_from_tag = cam_from_board.compose(&tag_pose.field_from_tag);
        let mut out = [[0.0f32; 2]; 4];
        for (i, &p) in local.iter().enumerate() {
            let pc = cam_from_tag.transform_point(p);
            out[i] = project_camera_point_f32(pc, cal).expect("in front of camera");
        }
        out
    }

    fn make_noisy_corners(base: [[f32; 2]; 4], seed: &mut u32, amp_px: f32) -> [[f32; 2]; 4] {
        let mut out = base;
        for c in &mut out {
            for coord in c.iter_mut() {
                *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let u = ((*seed >> 8) as f32) * (1.0 / 16_777_216.0) * 2.0 - 1.0;
                *coord += u * amp_px;
            }
        }
        out
    }

    #[test]
    fn coplanar_disambiguation_eliminates_oblique_single_tag_flips_without_board_layout() {
        let cal = CameraCalibrationF32::pinhole(900.0, 900.0, 640.0, 480.0);
        let prep = PreparedCameraF32::new(&cal).expect("prepared");
        // Oblique board pose (20 deg yaw, 10 deg pitch) at 2.2 m where individual
        // small tags exhibit classic IPPE flip ambiguity under sub-pixel noise.
        let r_true = mat3_mul_f32(
            so3_exp_f32([0.0, 20.0f32.to_radians(), 0.0]),
            so3_exp_f32([10.0f32.to_radians(), 0.0, 0.0]),
        );
        let cam_from_board = Se3F32 {
            rotation: r_true,
            translation: [0.05, -0.04, 2.2],
        };
        let true_normal = rot_normal_f32(&r_true);

        // 4 coplanar tags at arbitrary positions AND arbitrary in-plane rotations
        // (0, 90, 180, 270 deg) — proving layout-free normal disambiguation works
        // even when tags are rotated differently in the plane!
        let positions: [([f32; 3], f32); 4] = [
            ([-0.42, -0.26, 0.0], 0.0),
            ([0.44, -0.24, 0.0], core::f32::consts::FRAC_PI_2),
            ([0.38, 0.28, 0.0], core::f32::consts::PI),
            ([-0.36, 0.30, 0.0], -core::f32::consts::FRAC_PI_2),
        ];
        let tag_size_m = 0.08f32;
        let tag_poses: [TagFieldPoseF32; 4] = core::array::from_fn(|i| TagFieldPoseF32 {
            tag_id: i as u16,
            tag_size_m,
            field_from_tag: Se3F32 {
                rotation: so3_exp_f32([0.0, 0.0, positions[i].1]),
                translation: positions[i].0,
            },
        });
        let true_rots: [[[f32; 3]; 3]; 4] =
            core::array::from_fn(|i| mat3_mul_f32(r_true, tag_poses[i].field_from_tag.rotation));
        let clean_corners: [[[f32; 2]; 4]; 4] =
            core::array::from_fn(|i| project_tag_corners(&cal, &cam_from_board, &tag_poses[i]));

        let mut seed = 0xDEAD_BEEFu32;
        let mut raw_flips = 0usize;
        let mut disambig_flips = 0usize;
        let cfg = CoplanarDisambiguationConfigF32::DEFAULT;

        for _trial in 0..40 {
            let mut sols = [SquarePoseSolutionF32 {
                best: PoseCandidateF32 {
                    camera_from_object: cam_from_board,
                    rms_px: 0.0,
                },
                alternative: None,
                ambiguity: 0.0,
            }; 4];
            for i in 0..4 {
                let noisy = make_noisy_corners(clean_corners[i], &mut seed, 0.45);
                sols[i] =
                    solve_square_pnp_prepared_f32(&noisy, tag_size_m, &prep).expect("square pnp");
                if rot_error_deg(sols[i].best.camera_from_object.rotation, true_rots[i]) > 15.0 {
                    raw_flips += 1;
                }
            }

            let mut out = [sols[0].best; 4];
            let res = disambiguate_coplanar_poses_f32(&sols, &cfg, &mut out);
            assert_eq!(res.count, 4);
            assert!(
                res.mean_normal_alignment > 0.98,
                "expected tight coplanar normal consensus, got {}",
                res.mean_normal_alignment
            );
            let n_err_deg = dot3_f32(res.consensus_normal, true_normal)
                .clamp(-1.0, 1.0)
                .acos()
                .to_degrees();
            assert!(
                n_err_deg < 6.0,
                "consensus normal drifted {n_err_deg:.2} deg from true normal"
            );
            for i in 0..4 {
                if rot_error_deg(out[i].camera_from_object.rotation, true_rots[i]) > 15.0 {
                    disambig_flips += 1;
                }
            }
        }

        assert!(
            raw_flips >= 10,
            "expected raw single-tag IPPE to flip on noisy oblique tags (got {raw_flips})"
        );
        assert_eq!(
            disambig_flips, 0,
            "coplanar disambiguation should eliminate all {raw_flips} raw flips, left {disambig_flips}"
        );
    }

    #[test]
    fn grid_board_pose_f32_crushes_ambiguity_and_rejects_outlier_mount_bump() {
        let cal = CameraCalibrationF32::pinhole(960.0, 960.0, 640.0, 480.0);
        let prep = PreparedCameraF32::new(&cal).expect("prepared");

        // 1. Dense 6x6 (36-tag) rigid grid board at oblique pose with 0.25 px noise.
        let layout36 = GridBoardLayoutF32::new(6, 6, 0, 0.045, 0.015);
        let r_true = mat3_mul_f32(
            so3_exp_f32([0.0, 22.0f32.to_radians(), 0.0]),
            so3_exp_f32([-12.0f32.to_radians(), 0.0, 6.0f32.to_radians()]),
        );
        let cam_from_board = Se3F32 {
            rotation: r_true,
            translation: [-0.03, 0.02, 1.1],
        };
        let mut seed = 0x1357_9BDFu32;
        let mut obs36 = [BoardTagObservationF32 {
            tag_id: 0,
            corners: [[0.0; 2]; 4],
        }; 36];
        for (i, slot) in obs36.iter_mut().enumerate() {
            let fp = layout36.tag_field_pose(i as u32).expect("tag in layout36");
            let c = make_noisy_corners(
                project_tag_corners(&cal, &cam_from_board, &fp),
                &mut seed,
                0.25,
            );
            *slot = BoardTagObservationF32 {
                tag_id: i as u32,
                corners: c,
            };
        }
        let sol36 =
            estimate_grid_board_pose_f32(&layout36, &obs36, &prep, &MultiTagConfigF32::DEFAULT)
                .expect("36-tag board pose");
        assert_eq!(sol36.inlier_tags, 36);
        let t_err_36 = vec_l2_mm(
            sol36.camera_from_field.translation,
            cam_from_board.translation,
        );
        let r_err_36 = rot_error_deg(sol36.camera_from_field.rotation, r_true);
        assert!(
            t_err_36 < 1.0 && r_err_36 < 0.2,
            "36-tag board accuracy degraded: t_err={t_err_36:.3} mm, r_err={r_err_36:.3} deg"
        );

        // 2. 3x2 (6-tag) board with a gross 10 px outlier bump on tag 2:
        //    two-stage Huber M-estimator IRLS must keep pose error tiny!
        let layout6 = GridBoardLayoutF32::new(3, 2, 10, 0.08, 0.03);
        let mut obs6 = [BoardTagObservationF32 {
            tag_id: 0,
            corners: [[0.0; 2]; 4],
        }; 6];
        for (i, slot) in obs6.iter_mut().enumerate() {
            let id = 10 + i as u32;
            let fp = layout6.tag_field_pose(id).expect("tag in layout6");
            let mut c = project_tag_corners(&cal, &cam_from_board, &fp);
            if i == 2 {
                for corner in &mut c {
                    corner[0] += 10.0;
                    corner[1] -= 7.0;
                }
            }
            *slot = BoardTagObservationF32 {
                tag_id: id,
                corners: c,
            };
        }
        let sol6 =
            estimate_grid_board_pose_f32(&layout6, &obs6, &prep, &MultiTagConfigF32::DEFAULT)
                .expect("6-tag board pose with outlier");
        let t_err_6 = vec_l2_mm(
            sol6.camera_from_field.translation,
            cam_from_board.translation,
        );
        let r_err_6 = rot_error_deg(sol6.camera_from_field.rotation, r_true);
        assert!(
            t_err_6 < 1.0 && r_err_6 < 0.2,
            "6-tag Huber outlier rejection failed: t_err={t_err_6:.3} mm, r_err={r_err_6:.3} deg"
        );
    }

    #[test]
    fn temporal_grid_board_tracker_holds_zero_flips_through_single_tag_occlusion() {
        let cal = CameraCalibrationF32::pinhole(900.0, 900.0, 640.0, 480.0);
        let prep = PreparedCameraF32::new(&cal).expect("prepared");
        let layout = GridBoardLayoutF32::new(3, 2, 0, 0.08, 0.04);
        let mut tracker =
            TemporalGridBoardPoseTrackerF32::new(layout, TemporalBoardPoseConfigF32::DEFAULT);

        let r_base = mat3_mul_f32(
            so3_exp_f32([0.0, 19.0f32.to_radians(), 0.0]),
            so3_exp_f32([9.0f32.to_radians(), 0.0, 0.0]),
        );
        let cam_from_board = Se3F32 {
            rotation: r_base,
            translation: [0.02, -0.01, 2.0],
        };
        let clean: [[[f32; 2]; 4]; 6] = core::array::from_fn(|i| {
            let fp = layout.tag_field_pose(i as u32).expect("tag");
            project_tag_corners(&cal, &cam_from_board, &fp)
        });

        let mut seed = 0xCAFE_BABEu32;
        let mut raw_single_flips = 0usize;
        let mut tracked_single_flips = 0usize;

        for frame in 0..45 {
            let mut obs = [BoardTagObservationF32 {
                tag_id: 0,
                corners: [[0.0; 2]; 4],
            }; 6];
            for i in 0..6 {
                obs[i] = BoardTagObservationF32 {
                    tag_id: i as u32,
                    corners: make_noisy_corners(clean[i], &mut seed, 0.5),
                };
            }
            if frame < 15 {
                let res = tracker
                    .update(&obs, &prep, 1.0 / 60.0)
                    .expect("multi-tag lock");
                assert!(res.used_multitag_disambiguation);
                assert!(
                    rot_error_deg(res.raw_camera_from_board.rotation, r_base) < 2.0,
                    "multi-tag frame {frame} drifted"
                );
            } else if frame < 35 {
                // Occlude 5 tags, leaving only tag 0 visible!
                let sq = solve_square_pnp_prepared_f32(&obs[0].corners, layout.tag_size_m, &prep)
                    .expect("sq");
                if rot_error_deg(sq.best.camera_from_object.rotation, r_base) > 15.0 {
                    raw_single_flips += 1;
                }
                let res = tracker
                    .update(&obs[..1], &prep, 1.0 / 60.0)
                    .expect("single-tag continuity");
                assert!(!res.used_multitag_disambiguation);
                assert_eq!(res.inlier_tags, 1);
                if rot_error_deg(res.raw_camera_from_board.rotation, r_base) > 15.0 {
                    tracked_single_flips += 1;
                }
                // Translation stays centered on the board origin, not the tag center.
                let t_err = vec_l2_mm(
                    res.smoothed_camera_from_board.translation,
                    cam_from_board.translation,
                );
                assert!(
                    t_err < 35.0,
                    "single-tag board translation jumped {t_err:.1} mm"
                );
            } else {
                // Restore 4 tags.
                let res = tracker
                    .update(&obs[..4], &prep, 1.0 / 60.0)
                    .expect("multi-tag resume");
                assert!(res.used_multitag_disambiguation);
                assert!(rot_error_deg(res.raw_camera_from_board.rotation, r_base) < 2.0);
            }
        }

        assert!(
            raw_single_flips >= 3,
            "expected raw single-tag IPPE to flip during occlusion (got {raw_single_flips})"
        );
        assert_eq!(
            tracked_single_flips, 0,
            "temporal board tracker should eliminate single-tag occlusion flips"
        );

        // Verify missed-frame expiry resets prior cleanly.
        for _ in 0..=tracker.config().max_missed_frames {
            assert!(tracker.update(&[], &prep, 1.0 / 60.0).is_none());
        }
        assert!(tracker.last_pose().is_none());
    }

    #[test]
    fn grid_board_layout_validation_and_edge_cases() {
        let cal = CameraCalibrationF32::pinhole(800.0, 800.0, 320.0, 240.0);
        let prep = PreparedCameraF32::new(&cal).expect("prepared");
        let bad = GridBoardLayoutF32::new(0, 2, 0, 0.05, 0.01);
        assert!(!bad.is_valid());
        assert!(bad.tag_field_pose(0).is_none());
        assert!(
            estimate_grid_board_pose_f32(&bad, &[], &prep, &MultiTagConfigF32::DEFAULT).is_none()
        );

        let layout = GridBoardLayoutF32::new(2, 2, 100, 0.1, 0.05);
        assert!(layout.tag_field_pose(99).is_none());
        assert!(layout.tag_field_pose(104).is_none());
        // Centered symmetric coordinates for 2x2 grid with pitch 0.15 m -> +/-0.075 m.
        let p0 = layout.tag_center_in_board(100).expect("id 100");
        let p3 = layout.tag_center_in_board(103).expect("id 103");
        assert!((p0[0] + 0.075).abs() < 1e-6 && (p0[1] + 0.075).abs() < 1e-6);
        assert!((p3[0] - 0.075).abs() < 1e-6 && (p3[1] - 0.075).abs() < 1e-6);
    }

    fn det3_f32(r: [[f32; 3]; 3]) -> f32 {
        r[0][0] * (r[1][1] * r[2][2] - r[1][2] * r[2][1])
            - r[0][1] * (r[1][0] * r[2][2] - r[1][2] * r[2][0])
            + r[0][2] * (r[1][0] * r[2][1] - r[1][1] * r[2][0])
    }

    fn rtr_max_err_f32(r: [[f32; 3]; 3]) -> f32 {
        let mut max_err = 0.0f32;
        for i in 0..3 {
            for j in 0..3 {
                let mut dot = 0.0f32;
                for row in &r {
                    dot += row[i] * row[j];
                }
                let expected = if i == j { 1.0 } else { 0.0 };
                max_err = max_err.max((dot - expected).abs());
            }
        }
        max_err
    }

    #[test]
    fn refine_coplanar_orientations_aligns_noisy_board_preserves_so3_roll_translation_and_spares_perpendicular_wall()
     {
        let deg = core::f32::consts::PI / 180.0;
        let r_board = so3_exp_f32([22.0 * deg, -14.0 * deg, 18.0 * deg]);
        let n_board = rot_normal_f32(&r_board);

        // 16 coplanar tags with independent ±5 deg tilt wobble and distinct live
        // in-plane rolls (0..360 deg), plus 2 off-board tags (90 deg perpendicular
        // wall + 45 deg separate plane).
        let mut poses = [PoseCandidateF32 {
            camera_from_object: super::super::f32_square::Se3TransformF32 {
                rotation: IDENTITY_ROT_F32,
                translation: [0.0, 0.0, 1.0],
            },
            rms_px: 0.2,
        }; 18];
        let mut orig_poses = poses;

        for idx in 0..16usize {
            let yaw_wobble = ((idx % 5) as f32 - 2.0) * 2.4 * deg; // up to ±4.8 deg
            let pitch_wobble = (((idx / 5) % 4) as f32 - 1.5) * 3.0 * deg; // up to ±4.5 deg
            let roll = (idx as f32) * 23.0 * deg; // distinct in-plane roll per tag
            // Compose: board frame -> local tilt wobble -> in-plane roll.
            let r_roll = so3_exp_f32([0.0, 0.0, roll]);
            let r_wobble = so3_exp_f32([yaw_wobble, pitch_wobble, 0.0]);
            let r_tag = mat3_mul_f32(mat3_mul_f32(r_board, r_wobble), r_roll);
            poses[idx] = PoseCandidateF32 {
                camera_from_object: super::super::f32_square::Se3TransformF32 {
                    rotation: r_tag,
                    translation: [
                        (idx % 4) as f32 * 0.12 - 0.18,
                        (idx / 4) as f32 * 0.12 - 0.18,
                        0.85 + 0.01 * idx as f32,
                    ],
                },
                rms_px: 0.15 + 0.02 * idx as f32,
            };
            orig_poses[idx] = poses[idx];
        }
        // Tag 16: perpendicular wall (90 deg rotated around Y).
        let r_wall = mat3_mul_f32(r_board, so3_exp_f32([0.0, 90.0 * deg, 0.0]));
        poses[16] = PoseCandidateF32 {
            camera_from_object: super::super::f32_square::Se3TransformF32 {
                rotation: r_wall,
                translation: [0.45, 0.0, 0.72],
            },
            rms_px: 0.31,
        };
        orig_poses[16] = poses[16];
        // Tag 17: separate 45 deg tilted plane (cos(45 deg) ~= 0.707 < 0.90).
        let r_oblique = mat3_mul_f32(r_board, so3_exp_f32([45.0 * deg, 0.0, 15.0 * deg]));
        poses[17] = PoseCandidateF32 {
            camera_from_object: super::super::f32_square::Se3TransformF32 {
                rotation: r_oblique,
                translation: [-0.42, 0.11, 0.91],
            },
            rms_px: 0.27,
        };
        orig_poses[17] = poses[17];

        // Verify raw board tags indeed had noticeable inter-tag tilt wobble before refinement.
        let mut raw_min_pair_dot = 1.0f32;
        for i in 0..16 {
            let ni = rot_normal_f32(&poses[i].camera_from_object.rotation);
            for j in (i + 1)..16 {
                let nj = rot_normal_f32(&poses[j].camera_from_object.rotation);
                raw_min_pair_dot = raw_min_pair_dot.min(dot3_f32(ni, nj));
            }
        }
        assert!(
            raw_min_pair_dot < 0.992,
            "expected > 7 deg raw inter-tag wobble, got min dot={raw_min_pair_dot}"
        );

        let refined = refine_coplanar_tag_orientations_f32(&mut poses, n_board, 0.90);
        assert_eq!(
            refined, 16,
            "exactly 16 coplanar board tags must be refined"
        );

        // Off-board tags (90 deg wall and 45 deg separate plane) must be untouched bit-for-bit.
        assert_eq!(poses[16], orig_poses[16]);
        assert_eq!(poses[17], orig_poses[17]);

        for i in 0..16 {
            let r = poses[i].camera_from_object.rotation;
            let det = det3_f32(r);
            assert!(
                (det - 1.0).abs() < 1e-5,
                "tag {i}: det(R)={det} deviated from +1"
            );
            let ortho_err = rtr_max_err_f32(r);
            assert!(
                ortho_err < 1e-5,
                "tag {i}: R^T R - I max error = {ortho_err}"
            );
            let ni = rot_normal_f32(&r);
            let align = dot3_f32(ni, n_board);
            assert!(
                align >= 0.999999,
                "tag {i}: normal alignment {align} < 0.999999"
            );
            // Translation and rms_px must be preserved bit-for-bit.
            assert_eq!(
                poses[i].camera_from_object.translation,
                orig_poses[i].camera_from_object.translation
            );
            assert_eq!(poses[i].rms_px, orig_poses[i].rms_px);
            // In-plane roll matches the true board-frame roll closely (< 0.5 deg).
            let roll = (i as f32) * 23.0 * deg;
            let r_true = mat3_mul_f32(r_board, so3_exp_f32([0.0, 0.0, roll]));
            let roll_err = rot_error_deg(r, r_true);
            assert!(
                roll_err < 0.5,
                "tag {i}: in-plane roll error {roll_err:.3} deg too large"
            );
        }
        // Every pair of refined board tags must stand mathematically parallel (>= 0.99999).
        for i in 0..16 {
            let ni = rot_normal_f32(&poses[i].camera_from_object.rotation);
            for j in (i + 1)..16 {
                let nj = rot_normal_f32(&poses[j].camera_from_object.rotation);
                let d = dot3_f32(ni, nj);
                assert!(
                    d >= 0.99999,
                    "tags ({i},{j}) normal dot={d} < 0.99999 after refinement"
                );
            }
        }

        // End-to-end noisy IPPE -> disambiguate_coplanar_poses_f32 -> refine_coplanar_tag_orientations_f32.
        let cal = CameraCalibrationF32::pinhole(920.0, 920.0, 640.0, 480.0);
        let prep = PreparedCameraF32::new(&cal).expect("prepared");
        let layout = GridBoardLayoutF32::new(4, 3, 0, 0.08, 0.03);
        let cam_from_board = Se3F32 {
            rotation: so3_exp_f32([16.0 * deg, -12.0 * deg, 10.0 * deg]),
            translation: [0.02, -0.01, 1.35],
        };
        let mut rng = 0x517C_C1B7u32;
        let mut sols = [SquarePoseSolutionF32 {
            best: orig_poses[0],
            alternative: None,
            ambiguity: 0.0,
        }; 12];
        for id in 0..12u32 {
            let fp = layout.tag_field_pose(id).expect("tag");
            let clean = project_tag_corners(&cal, &cam_from_board, &fp);
            let corners = make_noisy_corners(clean, &mut rng, 0.85);
            sols[id as usize] =
                solve_square_pnp_prepared_f32(&corners, layout.tag_size_m, &prep).expect("ippe");
        }
        let mut disamb = [orig_poses[0]; 12];
        let res = disambiguate_coplanar_poses_f32(
            &sols,
            &CoplanarDisambiguationConfigF32::DEFAULT,
            &mut disamb,
        );
        assert_eq!(res.count, 12);
        let refined_n =
            refine_coplanar_tag_orientations_f32(&mut disamb, res.consensus_normal, 0.90);
        assert_eq!(refined_n, 12);
        for i in 0..12 {
            let ri = disamb[i].camera_from_object.rotation;
            assert!((det3_f32(ri) - 1.0).abs() < 1e-5);
            assert!(rtr_max_err_f32(ri) < 1e-5);
            let ni = rot_normal_f32(&ri);
            for j in (i + 1)..12 {
                let nj = rot_normal_f32(&disamb[j].camera_from_object.rotation);
                assert!(dot3_f32(ni, nj) >= 0.99999);
            }
        }

        // Degenerate / non-finite guard checks leave poses completely untouched.
        let snap = poses[0];
        assert_eq!(
            refine_coplanar_tag_orientations_f32(&mut poses[..1], [0.0, 0.0, 0.0], 0.90),
            0
        );
        assert_eq!(
            refine_coplanar_tag_orientations_f32(&mut poses[..1], [f32::NAN, 0.0, 1.0], 0.90),
            0
        );
        assert_eq!(
            refine_coplanar_tag_orientations_f32(&mut poses[..1], n_board, f32::NAN),
            0
        );
        assert_eq!(
            refine_coplanar_tag_orientations_f32(&mut [], n_board, 0.90),
            0
        );
        assert_eq!(poses[0], snap);
    }

    #[test]
    #[ignore = "timing microbench for refine_coplanar_tag_orientations_f32 on 30 tags (AVG/P50/P90/P99/MAX)"]
    #[allow(clippy::print_stderr)]
    fn bench_refine_coplanar_tag_orientations_f32() {
        let deg = core::f32::consts::PI / 180.0;
        let r_board = so3_exp_f32([22.0 * deg, -14.0 * deg, 18.0 * deg]);
        let n_board = rot_normal_f32(&r_board);
        let mut template = [PoseCandidateF32 {
            camera_from_object: super::super::f32_square::Se3TransformF32 {
                rotation: r_board,
                translation: [0.0, 0.0, 1.0],
            },
            rms_px: 0.2,
        }; 30];
        for (idx, p) in template.iter_mut().enumerate() {
            let r_w = so3_exp_f32([
                ((idx % 3) as f32 - 1.0) * 3.0 * deg,
                ((idx % 5) as f32 - 2.0) * 2.0 * deg,
                (idx as f32) * 12.0 * deg,
            ]);
            p.camera_from_object.rotation = mat3_mul_f32(r_board, r_w);
        }
        const RUNS: usize = 200;
        const BATCH: usize = 200;
        let mut samples_us = [0.0f64; RUNS];
        let mut acc = 0usize;
        for sample in &mut samples_us {
            let t0 = std::time::Instant::now();
            for _ in 0..BATCH {
                let mut work = template;
                acc = acc.wrapping_add(refine_coplanar_tag_orientations_f32(
                    core::hint::black_box(&mut work),
                    core::hint::black_box(n_board),
                    core::hint::black_box(0.90),
                ));
            }
            *sample = t0.elapsed().as_secs_f64() * 1e6 / (BATCH as f64);
        }
        core::hint::black_box(acc);
        let avg = samples_us.iter().sum::<f64>() / RUNS as f64;
        samples_us.sort_by(|a, b| a.total_cmp(b));
        let p50 = samples_us[RUNS / 2];
        let p90 = samples_us[(RUNS * 90) / 100];
        let p99 = samples_us[(RUNS * 99) / 100];
        let max = samples_us[RUNS - 1];
        eprintln!(
            "refine_coplanar_tag_orientations_f32 (30 tags) | AVG={avg:.4} us | P50={p50:.4} us | P90={p90:.4} us | P99={p99:.4} us | MAX={max:.4} us"
        );
    }
}
