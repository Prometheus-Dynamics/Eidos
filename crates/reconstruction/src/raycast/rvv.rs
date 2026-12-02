#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! `Raycaster::render` on riscv64 in RVV 1.0 (inline assembly in `.option
//! arch, +v`, the V bit read from `AT_HWCAP` by `eidos_frame::rvv`): each
//! ray's direction, depth range and clip against the allocated blocks run
//! in lanes, in batches of [`BATCH`] rays with the scalar's separate `f64`
//! operations. The walk through the block grid (hash lookups per ray) and
//! the hit's normal stay scalar. Written, untested on board.

use core::arch::asm;

use eidos_frame::rvv::available;

use super::{RaycastConfig, RenderedView, march};
use crate::mesh::normalize;
use crate::rays::RaysSoA;
use crate::volume::{Rigid, TsdfVolume, VoxelLookup};

const BATCH: usize = 16;

/// The volume and step sizes of the walk.
pub(super) struct Walk<'a> {
    pub volume: &'a TsdfVolume,
    pub block: f64,
    pub truncation: f64,
    pub min_step: f64,
    pub min_weight: f32,
}

/// `render`'s loop; `false`, with nothing done, without V.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_lanes(
    rays: RaysSoA<'_>,
    pose: &Rigid,
    config: &RaycastConfig,
    bounds: ([f64; 3], [f64; 3]),
    walk: &Walk<'_>,
    lookup: &mut VoxelLookup<'_>,
    view: &mut RenderedView,
) -> bool {
    if !available() {
        return false;
    }
    let mut index = [0usize; BATCH];
    let mut input = [0.0f64; 3 * BATCH];
    let mut len = 0;
    for pixel in 0..rays.x.len() {
        let rx = rays.x[pixel];
        if rx.is_nan() {
            continue;
        }
        index[len] = pixel;
        input[len] = f64::from(rx);
        input[BATCH + len] = f64::from(rays.y[pixel]);
        input[2 * BATCH + len] = f64::from(rays.range_per_depth[pixel]);
        len += 1;
        if len == BATCH {
            flush(
                &index, &input, len, pose, config, bounds, walk, lookup, view,
            );
            len = 0;
        }
    }
    flush(
        &index, &input, len, pose, config, bounds, walk, lookup, view,
    );
    true
}

#[allow(clippy::too_many_arguments)]
fn flush(
    index: &[usize; BATCH],
    input: &[f64; 3 * BATCH],
    n: usize,
    pose: &Rigid,
    config: &RaycastConfig,
    bounds: ([f64; 3], [f64; 3]),
    walk: &Walk<'_>,
    lookup: &mut VoxelLookup<'_>,
    view: &mut RenderedView,
) {
    let mut spans = [0.0; 5 * BATCH];
    ray_spans(input, n, pose, config, bounds, &mut spans);
    for lane in 0..n {
        finish(
            index[lane],
            input[2 * BATCH + lane],
            [spans[lane], spans[BATCH + lane], spans[2 * BATCH + lane]],
            spans[3 * BATCH + lane],
            spans[4 * BATCH + lane],
            pose,
            walk,
            lookup,
            view,
        );
    }
}

/// Directions (three columns), then start and end along the ray, clipped.
fn ray_spans(
    input: &[f64; 3 * BATCH],
    n: usize,
    pose: &Rigid,
    config: &RaycastConfig,
    (lo, hi): ([f64; 3], [f64; 3]),
    spans: &mut [f64; 5 * BATCH],
) {
    if n == 0 {
        return;
    }
    let r = pose.r;
    let k: [f64; 12] = [
        r[0][0],
        r[0][1],
        r[0][2],
        r[1][0],
        r[1][1],
        r[1][2],
        r[2][0],
        r[2][1],
        r[2][2],
        1.0,
        f64::from(config.min_depth),
        f64::from(config.max_depth),
    ];
    // SAFETY: V is present (checked by `render_lanes` and the test); the
    // columns hold `BATCH >= n` values.
    unsafe { setup_loop(input.as_ptr(), n, k.as_ptr(), spans.as_mut_ptr()) };
    let origin = pose.t;
    for axis in 0..3 {
        let table = [
            lo[axis] - origin[axis],
            hi[axis] - origin[axis],
            1e-12,
            f64::NEG_INFINITY,
        ];
        let outside = usize::from(origin[axis] < lo[axis] || origin[axis] > hi[axis]);
        // SAFETY: as above; columns of `spans` hold `BATCH` values each.
        unsafe {
            let base = spans.as_mut_ptr();
            clip_loop(
                base.add(axis * BATCH),
                base.add(3 * BATCH),
                base.add(4 * BATCH),
                n,
                table.as_ptr(),
                outside,
            )
        };
    }
}

/// The scalar remainder of a ray: the walk and the hit.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn finish(
    pixel: usize,
    per_depth: f64,
    direction: [f64; 3],
    s: f64,
    end: f64,
    pose: &Rigid,
    walk: &Walk<'_>,
    lookup: &mut VoxelLookup<'_>,
    view: &mut RenderedView,
) {
    if s >= end || s.is_nan() || end.is_nan() {
        return;
    }
    let origin = pose.t;
    let hit = march(
        lookup,
        walk.volume,
        origin,
        direction,
        s,
        end,
        walk.block,
        walk.truncation,
        walk.min_step,
        walk.min_weight,
    );
    let Some(root) = hit else { return };
    let p = [
        origin[0] + direction[0] * root,
        origin[1] + direction[1] * root,
        origin[2] + direction[2] * root,
    ];
    let Some(sample) = lookup.sample(p, walk.min_weight) else {
        return;
    };
    let g = sample.gradient;
    let r = pose.r;
    let n = normalize([
        (r[0][0] * f64::from(g[0]) + r[1][0] * f64::from(g[1]) + r[2][0] * f64::from(g[2])) as f32,
        (r[0][1] * f64::from(g[0]) + r[1][1] * f64::from(g[1]) + r[2][1] * f64::from(g[2])) as f32,
        (r[0][2] * f64::from(g[0]) + r[1][2] * f64::from(g[1]) + r[2][2] * f64::from(g[2])) as f32,
    ]);
    view.depth[pixel] = (root / per_depth) as f32;
    view.normals[pixel] = n;
    view.grey[pixel] = sample.grey;
}

#[inline(never)]
unsafe fn setup_loop(p: *const f64, n: usize, k: *const f64, out: *mut f64) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e64, m2, ta, ma",
        "vle64.v v8, ({p})",
        "addi {t}, {p}, 128",
        "vle64.v v10, ({t})",
        "addi {t}, {p}, 256",
        "vle64.v v12, ({t})",
        "vfdiv.vv v8, v8, v12",
        "vfdiv.vv v10, v10, v12",
        "fld {f}, 72({k})",
        "vfrdiv.vf v14, v12, {f}",
        "li {row}, 0",
        "3:",
        "slli {t}, {row}, 1",
        "add {t}, {t}, {row}",
        "slli {t}, {t}, 3",
        "add {t}, {t}, {k}",
        "fld {f}, 0({t})",
        "vfmul.vf v16, v8, {f}",
        "fld {f}, 8({t})",
        "vfmul.vf v18, v10, {f}",
        "vfadd.vv v16, v16, v18",
        "fld {f}, 16({t})",
        "vfmul.vf v18, v14, {f}",
        "vfadd.vv v16, v16, v18",
        "slli {t}, {row}, 7",
        "add {t}, {t}, {out}",
        "vse64.v v16, ({t})",
        "addi {row}, {row}, 1",
        "bltu {row}, {three}, 3b",
        "fld {f}, 80({k})",
        "vfmul.vf v16, v12, {f}",
        "addi {t}, {out}, 384",
        "vse64.v v16, ({t})",
        "fld {f}, 88({k})",
        "vfmul.vf v16, v12, {f}",
        "addi {t}, {out}, 512",
        "vse64.v v16, ({t})",
        "slli {t}, {vl}, 3",
        "add {p}, {p}, {t}",
        "add {out}, {out}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        row = out(reg) _,
        f = out(freg) _,
        n = inout(reg) n => _,
        p = inout(reg) p => _,
        out = inout(reg) out => _,
        k = in(reg) k,
        three = in(reg) 3usize,
        options(nostack),
    );
}

#[inline(never)]
unsafe fn clip_loop(
    d: *const f64,
    s: *mut f64,
    e: *mut f64,
    n: usize,
    k: *const f64,
    outside: usize,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e64, m2, ta, mu",
        "vle64.v v8, ({d})",
        "vle64.v v10, ({s})",
        "vle64.v v12, ({e})",
        // |d| < 1e-12: the axis does not clip; a ray outside the slab ends.
        "vfabs.v v14, v8",
        "fld {f}, 16({k})",
        "vmflt.vf v0, v14, {f}",
        "beqz {outside}, 3f",
        "fld {f}, 24({k})",
        "vfmerge.vfm v12, v12, {f}, v0",
        "3:",
        "vmnot.m v0, v0",
        "fld {f}, 0({k})",
        "vfrdiv.vf v14, v8, {f}",
        "fld {f}, 8({k})",
        "vfrdiv.vf v16, v8, {f}",
        "vfmin.vv v18, v14, v16",
        "vfmax.vv v20, v14, v16",
        "vfmax.vv v10, v10, v18, v0.t",
        "vfmin.vv v12, v12, v20, v0.t",
        "vse64.v v10, ({s})",
        "vse64.v v12, ({e})",
        "slli {t}, {vl}, 3",
        "add {d}, {d}, {t}",
        "add {s}, {s}, {t}",
        "add {e}, {e}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        f = out(freg) _,
        n = inout(reg) n => _,
        d = inout(reg) d => _,
        s = inout(reg) s => _,
        e = inout(reg) e => _,
        k = in(reg) k,
        outside = in(reg) outside,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose() -> Rigid {
        Rigid {
            r: [
                [0.936, -0.28, 0.2132],
                [0.3123, 0.9441, -0.1056],
                [-0.1717, 0.1683, 0.9707],
            ],
            t: [0.4, -0.25, 0.1],
        }
    }

    /// The scalar setup of a ray.
    fn scalar_span(
        ray: [f64; 3],
        pose: &Rigid,
        config: &RaycastConfig,
        (lo, hi): ([f64; 3], [f64; 3]),
    ) -> ([f64; 3], f64, f64) {
        let per_depth = ray[2];
        let local = [ray[0] / per_depth, ray[1] / per_depth, 1.0 / per_depth];
        let direction = pose.rotate(local);
        let origin = pose.t;
        let mut s = f64::from(config.min_depth) * per_depth;
        let mut end = f64::from(config.max_depth) * per_depth;
        for axis in 0..3 {
            let d = direction[axis];
            if d.abs() < 1e-12 {
                if origin[axis] < lo[axis] || origin[axis] > hi[axis] {
                    end = f64::NEG_INFINITY;
                }
                continue;
            }
            let (t0, t1) = ((lo[axis] - origin[axis]) / d, (hi[axis] - origin[axis]) / d);
            s = s.max(t0.min(t1));
            end = end.min(t0.max(t1));
        }
        (direction, s, end)
    }

    #[test]
    fn rvv_ray_spans_match_scalar() {
        crate::accel::conform(
            "eidos.reconstruction.tsdf_raycast",
            daedalus_accel::Backend::Rvv,
            || {
                if !available() {
                    return;
                }
                let config = RaycastConfig::default();
                let identity = Rigid {
                    r: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    t: [0.0, 0.0, 0.0],
                };
                let mut seed = 0x9e37_79b9_7f4a_7c15u64;
                let mut next = move || {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
                };
                for n in 0..=BATCH {
                    for round in 0..256 {
                        let mut input = [0.0; 3 * BATCH];
                        for i in 0..n {
                            let (x, y) = match (round + i) % 5 {
                                // Axis-parallel directions (the slab rule).
                                0 => (0.0, next()),
                                1 => (next(), 0.0),
                                2 => (0.0, 0.0),
                                _ => (next(), next()),
                            };
                            input[i] = x;
                            input[BATCH + i] = y;
                            input[2 * BATCH + i] = (1.0 + x * x + y * y).sqrt();
                        }
                        let inside = ([-3.0, -3.0, -3.0], [3.0, 3.0, 3.0]);
                        let outside = ([0.5, -3.0, 1.0], [0.9, 3.0, 3.0]);
                        for (p, bounds) in [
                            (identity, inside),
                            (identity, outside),
                            (pose(), inside),
                            (pose(), outside),
                        ] {
                            let mut spans = [0.0; 5 * BATCH];
                            ray_spans(&input, n, &p, &config, bounds, &mut spans);
                            for i in 0..n {
                                let ray = [input[i], input[BATCH + i], input[2 * BATCH + i]];
                                let (d, s, e) = scalar_span(ray, &p, &config, bounds);
                                assert_eq!(spans[i].to_bits(), d[0].to_bits());
                                assert_eq!(spans[BATCH + i].to_bits(), d[1].to_bits());
                                assert_eq!(spans[2 * BATCH + i].to_bits(), d[2].to_bits());
                                assert_eq!(spans[3 * BATCH + i].to_bits(), s.to_bits(), "{ray:?}");
                                assert_eq!(spans[4 * BATCH + i].to_bits(), e.to_bits(), "{ray:?}");
                            }
                        }
                    }
                }
            },
        );
    }
}
