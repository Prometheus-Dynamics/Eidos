#!/usr/bin/env python3
"""Scores live_map_replay and dense_map_replay outputs against a synthetic
scene written by `synth_scene` (numpy only).

  python3 -I eval_synth.py SCENE_DIR [--pose RUN.json ...]
      [--dense DENSE.json --align LIVE.json] [--json OUT.json]

Pose (per --pose run, keys `live` and `refined` when present):
  ATE   rigid (rotation + translation, no scale) alignment of the posed
        positions to the ground truth, then RMSE, median and p90 of the
        position error (metres); rotation error after the same alignment.
  RPE   relative pose error over 1 and 30 frames (translation RMSE in
        metres, rotation RMSE in degrees), from the raw poses.
  jumps frame-to-frame steps whose length differs from the ground-truth
        step by more than 10 cm.
  posed the fraction of ground-truth frames with a pose.

Dense (--dense, the dense_map_replay output; --align is the live_map_replay
output whose poses the map was built from, which gives the map-to-world
transform by rigid alignment of its positions):
  accuracy      distance from each reconstructed mesh vertex to the nearest
                ground-truth surface sample, per class (the class of that
                sample). Median and p90, metres.
  completeness  fraction of ground-truth surface samples that were seen (in
                a quarter-size gt depth map, within 5 cm) and lie within 3 cm
                of the reconstructed surface, per class.
Nearest neighbours use a 10 cm grid (exact within 10 cm; larger distances
are upper bounds).
"""
import argparse
import json
import math
import os

import numpy as np

CLASSES = ["floor", "wall", "box", "pole", "tag"]
REPORT_CLASSES = ["floor", "wall", "box", "pole", "tag"]
JUMP_M = 0.10
SEEN_TOL_M = 0.05
COMPLETE_M = 0.03
FINE_M = 0.01
SAMPLE_SPACING_M = 0.01
CELL_M = 0.10


def rigid_align(src, dst):
    """R, t with R src + t ~ dst (Kabsch, no scale)."""
    ms, md = src.mean(axis=0), dst.mean(axis=0)
    h = (src - ms).T @ (dst - md)
    u, _, vt = np.linalg.svd(h)
    d = np.sign(np.linalg.det(vt.T @ u.T))
    r = vt.T @ np.diag([1.0, 1.0, d]) @ u.T
    return r, md - r @ ms


def angle_deg(r):
    c = np.clip((np.trace(r, axis1=-2, axis2=-1) - 1.0) / 2.0, -1.0, 1.0)
    return np.degrees(np.arccos(c))


def load_gt(scene_dir):
    gt = json.load(open(os.path.join(scene_dir, "gt_poses.json")))
    poses = gt["poses"]
    frames = np.array([p["frame"] for p in poses])
    pos = np.array([p["position"] for p in poses], dtype=float)
    rot = np.array([p["rotation"] for p in poses], dtype=float)
    return len(poses), frames, pos, rot


def pose_metrics(run, key, n_gt, gt_pos, gt_rot):
    entries = [e for e in run.get(key, []) if 0 <= e["frame"] < n_gt]
    if len(entries) < 3:
        return {"posed": len(entries), "posed_fraction": len(entries) / n_gt}
    frames = np.array([e["frame"] for e in entries])
    pos = np.array([e["position"] for e in entries], dtype=float)
    rot = np.array([e["rotation"] for e in entries], dtype=float)
    r_al, t_al = rigid_align(pos, gt_pos[frames])
    al = pos @ r_al.T + t_al
    err = np.linalg.norm(al - gt_pos[frames], axis=1)
    rot_err = angle_deg(np.einsum("ij,njk->nik", r_al, rot).transpose(0, 2, 1) @ gt_rot[frames])

    out = {
        "posed": int(len(entries)),
        "posed_fraction": len(entries) / n_gt,
        "ate_rmse_m": float(np.sqrt((err ** 2).mean())),
        "ate_median_m": float(np.median(err)),
        "ate_p90_m": float(np.percentile(err, 90)),
        "rot_median_deg": float(np.median(rot_err)),
    }
    index = {int(f): i for i, f in enumerate(frames)}
    for delta in (1, 30):
        t_err, r_err = [], []
        for f, i in index.items():
            j = index.get(f + delta)
            if j is None:
                continue
            rel_e = np.linalg.inv(np.block([[rot[i], pos[i][:, None]], [np.zeros((1, 3)), np.ones((1, 1))]])) @ \
                np.block([[rot[j], pos[j][:, None]], [np.zeros((1, 3)), np.ones((1, 1))]])
            gi, gj = gt_rot[f], gt_pos[f]
            gt_i = np.block([[gi, gj[:, None]], [np.zeros((1, 3)), np.ones((1, 1))]])
            gt_j = np.block([[gt_rot[f + delta], gt_pos[f + delta][:, None]], [np.zeros((1, 3)), np.ones((1, 1))]])
            rel_g = np.linalg.inv(gt_i) @ gt_j
            e = np.linalg.inv(rel_g) @ rel_e
            t_err.append(np.linalg.norm(e[:3, 3]))
            r_err.append(float(angle_deg(e[:3, :3])))
        if t_err:
            out[f"rpe{delta}_trans_rmse_m"] = float(np.sqrt(np.mean(np.square(t_err))))
            out[f"rpe{delta}_rot_rmse_deg"] = float(np.sqrt(np.mean(np.square(r_err))))
    jumps = 0
    max_step = 0.0
    for f, i in index.items():
        j = index.get(f + 1)
        if j is None:
            continue
        step_e = al[j] - al[i]
        step_g = gt_pos[f + 1] - gt_pos[f]
        d = float(np.linalg.norm(step_e - step_g))
        max_step = max(max_step, d)
        if d > JUMP_M:
            jumps += 1
    out["jumps_over_10cm"] = jumps
    out["max_step_error_m"] = max_step
    return out


def parse_ply(path):
    with open(path) as f:
        n_vert = n_face = 0
        while True:
            line = f.readline()
            if line.startswith("element vertex"):
                n_vert = int(line.split()[2])
            elif line.startswith("element face"):
                n_face = int(line.split()[2])
            elif line.startswith("end_header"):
                break
        verts = np.loadtxt([f.readline() for _ in range(n_vert)], dtype=float).reshape(-1, 3)
        faces = []
        cls = []
        for _ in range(n_face):
            parts = f.readline().split()
            faces.append([int(parts[1]), int(parts[2]), int(parts[3])])
            cls.append(int(parts[4]))
    return verts, np.array(faces, dtype=np.int64), np.array(cls, dtype=np.int64)


def sample_triangles(verts, faces, cls, spacing, seed):
    """Uniform samples on each triangle, about one per spacing^2 of area."""
    a, b, c = verts[faces[:, 0]], verts[faces[:, 1]], verts[faces[:, 2]]
    area = 0.5 * np.linalg.norm(np.cross(b - a, c - a), axis=1)
    counts = np.maximum(1, np.ceil(area / spacing ** 2).astype(np.int64))
    counts[area <= 0] = 0
    idx = np.repeat(np.arange(len(faces)), counts)
    rng = np.random.default_rng(seed)
    r1 = np.sqrt(rng.random(len(idx)))
    r2 = rng.random(len(idx))
    wa, wb, wc = 1 - r1, r1 * (1 - r2), r1 * r2
    pts = wa[:, None] * a[idx] + wb[:, None] * b[idx] + wc[:, None] * c[idx]
    labels = cls[idx] if cls is not None else None
    return pts, labels


class Grid:
    """Points bucketed into 10 cm cells, for nearest-neighbour queries."""

    def __init__(self, pts, cell):
        self.cell = cell
        self.pts = pts
        cells = np.floor(pts / cell).astype(np.int64)
        self.origin = cells.min(axis=0) - 2
        self.dims = cells.max(axis=0) - self.origin + 3
        keys = self._key(cells)
        self.order = np.argsort(keys, kind="stable")
        skeys = keys[self.order]
        uniq, start, count = np.unique(skeys, return_index=True, return_counts=True)
        self.table = {int(k): (int(s), int(c)) for k, s, c in zip(uniq, start, count)}

    def _key(self, cells):
        c = cells - self.origin
        return c[..., 0] + self.dims[0] * (c[..., 1] + self.dims[1] * c[..., 2])

    def nearest(self, q):
        """Distance and index of the nearest point of the grid for each row of
        `q`. Points outside the 27-cell neighbourhood give an upper bound."""
        dist = np.full(len(q), np.inf)
        best = np.full(len(q), -1, dtype=np.int64)
        qcells = np.floor(q / self.cell).astype(np.int64)
        # Queries outside the grid's box get no candidates from it.
        inside = np.all((qcells - self.origin >= 1) & (qcells - self.origin <= self.dims - 2), axis=1)
        qkeys = np.full(len(q), -1, dtype=np.int64)
        qkeys[inside] = self._key(qcells[inside])
        offsets = [(dx, dy, dz) for dx in (-1, 0, 1) for dy in (-1, 0, 1) for dz in (-1, 0, 1)]
        off_keys = [dx + self.dims[0] * (dy + self.dims[1] * dz) for dx, dy, dz in offsets]
        order = np.argsort(qkeys, kind="stable")
        sk = qkeys[order]
        uniq, start, count = np.unique(sk, return_index=True, return_counts=True)
        for key, s, c in zip(uniq, start, count):
            if key < 0:
                continue
            members = order[s:s + c]
            parts = []
            for ok in off_keys:
                hit = self.table.get(int(key + ok))
                if hit is not None:
                    st, cn = hit
                    parts.append(self.order[st:st + cn])
            if not parts:
                continue
            cand = np.concatenate(parts)
            d2 = ((q[members, None, :] - self.pts[cand][None, :, :]) ** 2).sum(axis=2)
            k = d2.argmin(axis=1)
            dist[members] = np.sqrt(d2[np.arange(len(members)), k])
            best[members] = cand[k]
        return dist, best


def observed_mask(pts, depth_dir, keyframes, gt_pos, gt_rot, intr):
    """True for points seen, within SEEN_TOL_M, in any keyframe's depth."""
    fx, fy, cx, cy = intr["fx"], intr["fy"], intr["cx"], intr["cy"]
    k1, k2, k3, k4 = intr["k"]
    h, w = 200, 320
    seen = np.zeros(len(pts), dtype=bool)
    for f in keyframes:
        path = os.path.join(depth_dir, f"{f:06d}.f32")
        if not os.path.exists(path):
            continue
        depth = np.fromfile(path, dtype="<f4").reshape(h, w)
        pc = (pts - gt_pos[f]) @ gt_rot[f]
        x, y, z = pc[:, 0], pc[:, 1], pc[:, 2]
        rho = np.maximum(np.hypot(x, y), 1e-9)
        th = np.arctan2(rho, z)
        t2 = th * th
        thd = th * (1 + k1 * t2 + k2 * t2 * t2 + k3 * t2 * t2 * t2 + k4 * t2 * t2 * t2 * t2)
        u = np.rint(cx + fx * thd * x / rho).astype(np.int64)
        v = np.rint(cy + fy * thd * y / rho).astype(np.int64)
        ok = (z > 0.1) & (u >= 0) & (u < w) & (v >= 0) & (v < h)
        d = np.zeros(len(pts))
        d[ok] = depth[v[ok], u[ok]]
        seen |= ok & (d > 0) & (np.abs(d - z) < SEEN_TOL_M)
    return seen


def dense_metrics(dense_path, align_path, scene_dir, seed=0):
    dense = json.load(open(dense_path))
    live = json.load(open(align_path))
    gt_n, gt_frames, gt_pos, gt_rot = load_gt(scene_dir)
    entries = {int(e["frame"]): e["position"] for e in live.get("live", []) if e["frame"] < gt_n}
    frames = sorted(entries)
    map_pos = np.array([entries[f] for f in frames], dtype=float)
    r_a, t_a = rigid_align(map_pos, gt_pos[frames])
    resid = np.linalg.norm(map_pos @ r_a.T + t_a - gt_pos[frames], axis=1)

    verts = np.array(dense["mesh"]["positions"], dtype=float).reshape(-1, 3)
    tris = np.array(dense["mesh"]["triangles"], dtype=np.int64).reshape(-1, 3)
    verts_w = verts @ r_a.T + t_a

    gv, gf, gc = parse_ply(os.path.join(scene_dir, "gt_mesh.ply"))
    gt_pts, gt_lab = sample_triangles(gv, gf, gc, SAMPLE_SPACING_M, seed)
    rec_pts, _ = sample_triangles(verts_w, tris, None, SAMPLE_SPACING_M, seed + 1)

    scene = json.load(open(os.path.join(scene_dir, "scene.json")))
    intr = scene["depth"]["intrinsics"]
    keyframes = list(range(0, gt_n, 6))
    seen = observed_mask(gt_pts, os.path.join(scene_dir, "gt_depth"), keyframes, gt_pos, gt_rot, intr)

    gt_grid = Grid(gt_pts, CELL_M)
    acc_d, acc_idx = gt_grid.nearest(verts_w)
    acc_cls = gt_lab[acc_idx]
    rec_grid = Grid(rec_pts, CELL_M)
    comp_d, _ = rec_grid.nearest(gt_pts)

    out = {
        "vertices": int(len(verts)),
        "triangles": int(len(tris)),
        "alignment_rms_m": float(np.sqrt((resid ** 2).mean())),
        "accuracy": {},
        "completeness": {},
        "gt_observed_fraction": float(seen.mean()),
    }
    finite = np.isfinite(acc_d)
    out["accuracy"]["all_median_m"] = float(np.median(acc_d[finite]))
    out["accuracy"]["all_p90_m"] = float(np.percentile(acc_d[finite], 90))
    out["accuracy"]["all_over_10cm"] = float((acc_d[finite] > 0.10).mean())
    for ci, name in enumerate(CLASSES):
        if name not in REPORT_CLASSES:
            continue
        sel = finite & (acc_cls == ci)
        if sel.sum() > 0:
            out["accuracy"][name] = {
                "median_m": float(np.median(acc_d[sel])),
                "p90_m": float(np.percentile(acc_d[sel], 90)),
                "vertices": int(sel.sum()),
            }
        obs = seen & (gt_lab == ci)
        tot = gt_lab == ci
        if obs.sum() > 0:
            out["completeness"][name] = {
                "within_3cm": float((comp_d[obs] <= COMPLETE_M).mean()),
                "observed_samples": int(obs.sum()),
            }
        out["completeness"][name + "_all_samples"] = float((comp_d[tot] <= COMPLETE_M).mean()) if tot.sum() else None
        # Fine detail: completeness within 1 cm (thin structure, edges).
        if obs.sum() > 0:
            out["completeness"][name + "_within_1cm"] = float((comp_d[obs] <= FINE_M).mean())
    obs_all = seen
    out["completeness"]["all_within_3cm"] = float((comp_d[obs_all] <= COMPLETE_M).mean()) if obs_all.sum() else None
    out["completeness"]["all_within_1cm"] = float((comp_d[obs_all] <= FINE_M).mean()) if obs_all.sum() else None
    return out


def fmt_pose(name, key, m):
    if "ate_rmse_m" not in m:
        return f"pose {name} [{key}]: posed {m['posed']} ({100 * m['posed_fraction']:.1f}%), too few for metrics"
    return (f"pose {name} [{key}]: posed {m['posed']} ({100 * m['posed_fraction']:.1f}%) "
            f"ATE rmse {m['ate_rmse_m']:.3f} m median {m['ate_median_m']:.3f} p90 {m['ate_p90_m']:.3f}; "
            f"RPE1 {m.get('rpe1_trans_rmse_m', float('nan')):.4f} m {m.get('rpe1_rot_rmse_deg', float('nan')):.3f} deg, "
            f"RPE30 {m.get('rpe30_trans_rmse_m', float('nan')):.4f} m {m.get('rpe30_rot_rmse_deg', float('nan')):.3f} deg; "
            f"jumps>10cm {m['jumps_over_10cm']}")


def fmt_dense(name, m):
    parts = []
    for c in REPORT_CLASSES:
        a = m["accuracy"].get(c)
        k = m["completeness"].get(c)
        acc = f"acc {a['median_m'] * 100:.1f}/{a['p90_m'] * 100:.1f} cm" if a else "acc n/a"
        comp = f"comp {100 * k['within_3cm']:.0f}%" if k else "comp n/a"
        fine = m["completeness"].get(c + "_within_1cm")
        comp += f" (1cm {100 * fine:.0f}%)" if fine is not None else ""
        parts.append(f"{c} {acc} {comp}")
    return f"dense {name}: " + "; ".join(parts) + f"; all acc median {m['accuracy']['all_median_m'] * 100:.1f} cm"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("scene_dir")
    ap.add_argument("--pose", action="append", default=[])
    ap.add_argument("--dense")
    ap.add_argument("--align")
    ap.add_argument("--json")
    args = ap.parse_args()

    summary = {"scene": os.path.basename(os.path.normpath(args.scene_dir)), "pose": {}, "dense": {}}
    n_gt, _, gt_pos, gt_rot = load_gt(args.scene_dir)
    for path in args.pose:
        run = json.load(open(path))
        name = os.path.basename(path)
        summary["pose"][name] = {}
        for key in ("live", "refined"):
            if key not in run:
                continue
            m = pose_metrics(run, key, n_gt, gt_pos, gt_rot)
            summary["pose"][name][key] = m
            print(fmt_pose(name, key, m))
    if args.dense:
        if not args.align:
            ap.error("--dense needs --align (the live_map_replay output the map came from)")
        m = dense_metrics(args.dense, args.align, args.scene_dir)
        name = os.path.basename(args.dense)
        summary["dense"][name] = m
        print(fmt_dense(name, m))
    if args.json:
        with open(args.json, "w") as f:
            json.dump(summary, f, indent=2)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
