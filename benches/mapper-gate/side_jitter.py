"""Temporal side jitter of tracked tags: a cheap screen before a mapper-gate run.

  side_jitter.py BASE NEW     the two runs' detections of one recording, matched by (frame, id)

For each tag seen in frames t-1, t and t+1 by both runs, the second time difference of each side's
length, |s(t-1) - 2 s(t) + s(t+1)|. Smooth camera motion nearly cancels in it, so what is left is
mostly the detector's frame-to-frame noise in the tag's apparent size, which the map takes as depth
noise. Reported as an rms over the four sides, by the tag's shortest side in BASE. A corner
refinement that is more accurate per image but jitters more in time loses on the gate's real runs;
this shows it in seconds. The corner second difference is printed too, but it is dominated by
motion.

Inputs, either format:
  .jsonl  one line per frame: {"frame": F, "markers": [{"id": I, "corners": [[u, v] x4]}]}
          (the napa-compare tracked dumps)
  .csv    frame,id,u0,v0,..,u3,v3 per sighting (live_map_replay --tag-log)
"""
import csv
import json
import math
import sys

BINS = ((0, 40, '<40'), (40, 80, '40-80'), (80, math.inf, '>=80'))


def load(path):
    out = {}
    if path.endswith('.csv'):
        for row in csv.reader(open(path)):
            v = [float(x) for x in row[2:10]]
            out[(int(row[0]), int(row[1]))] = [v[0:2], v[2:4], v[4:6], v[6:8]]
    else:
        for line in open(path):
            r = json.loads(line)
            for m in r['markers']:
                out[(r['frame'], m['id'])] = m['corners']
    return out


def side(c, k):
    return math.dist(c[k], c[(k + 1) % 4])


def d2(run, f, i):
    p, q, r = run[(f - 1, i)], run[(f, i)], run[(f + 1, i)]
    corner = sum((p[k][0] - 2 * q[k][0] + r[k][0]) ** 2 + (p[k][1] - 2 * q[k][1] + r[k][1]) ** 2
                 for k in range(4)) / 4
    sides = sum((side(p, k) - 2 * side(q, k) + side(r, k)) ** 2 for k in range(4)) / 4
    return corner, sides


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    base, new = load(sys.argv[1]), load(sys.argv[2])
    keys = base.keys() & new.keys()
    acc = {name: [0, 0.0, 0.0, 0.0, 0.0] for _, _, name in BINS}
    for f, i in keys:
        if (f - 1, i) not in keys or (f + 1, i) not in keys:
            continue
        s = min(side(base[(f, i)], k) for k in range(4))
        a = acc[next(name for lo, hi, name in BINS if lo <= s < hi)]
        (cb, sb), (cn, sn) = d2(base, f, i), d2(new, f, i)
        a[0] += 1
        a[1] += cb
        a[2] += cn
        a[3] += sb
        a[4] += sn
    print('bin     triples  side d2 rms px (base -> new)  corner d2 rms px (base -> new)')
    for _, _, name in BINS:
        n, cb, cn, sb, sn = acc[name]
        if n:
            print(f'{name:6} {n:8}  {math.sqrt(sb / n):.4f} -> {math.sqrt(sn / n):.4f} '
                  f'({100 * (math.sqrt(sn / sb) - 1):+.1f}%)'
                  f'       {math.sqrt(cb / n):.3f} -> {math.sqrt(cn / n):.3f}')


if __name__ == '__main__':
    main()
