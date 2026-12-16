"""Mapper gate v2: gate10 v1 (gate10_v1.py) judged against the spread of null builds too.

  python3 -I gate10.py BASE NEW --nulls N1,N2,N3 [--seeds N] [--k K]

BASE, NEW and each null are run prefixes: PREFIX_s0..s(N-1)_{all,off400,off1200,t300,synth}.json
in $MAPGATE_RUNS (run.sh writes them). A null is a build of BASE with a change of no physical
effect (nulls/, MANIFEST): the mapper is chaotic, so such a build moves the cells as much as
some real changes do. v1 judges NEW against the seed spread alone. v2 keeps every v1 statistic
and fails a cell only when NEW is worse than both the seed spread and the null spread:

- median: the cell is Holm-rejected exactly as in v1 (one-sided paired t, Holm over the 15 cells),
  AND NEW's mean paired difference (worse > 0) exceeds every null's mean paired difference
  (the null band, floored at 0);
- tail: NEW's second-worst seed is beyond v1's bound (base second-worst + K robust scales),
  AND beyond every null's second-worst seed.

Every report line shows, per cell, the seed spread (v1's CI of the paired differences and its
tail bound), the null spread (the nulls' mean differences and second-worst seeds) and NEW.
Exit status 0 = PASS, 1 = FAIL, 2 = missing inputs.

Synth only (MAPGATE_SYNTH_ONLY=1, run.sh sets it): only the synth run's 3 cells are judged, and
the real-recording runs need not exist (their files are not read). The rule is the same: Holm at
the same alpha over the judged cells, and the same tail and null tests. The report's first line
says the real-recording check was skipped. Without the flag a missing run is a missing input
(exit 2), as before.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gate10_v1 as v1  # noqa: E402


def load(prefix, n, runs=v1.RUNS):
    out = {}
    for r in runs:
        v = v1.scores(prefix, r, range(n))
        if any(x is None for x in v):
            return None, r
        out[r] = np.array(v, float)
    return out, None


def mean_diff(A, B, r, m, sign):
    return float(np.mean(sign * (B[r][:, m] - A[r][:, m])))


def second_worst(B, r, m, sign):
    s = np.sort(B[r][:, m])
    return s[-2] if sign > 0 else s[1]


def beyond(x, ref, sign):
    return x > ref if sign > 0 else x < ref


def present(prefix, n, r):
    """Whether every seed of run `r` of `prefix` has its output file."""
    return all(os.path.exists(os.path.join(v1.RUNS_DIR, f'{prefix}_s{k}_{r}.json')) for k in range(n))


def judge(A, B, runs):
    """v1.judge over `runs` only: the same per-cell statistics, Holm over the judged cells."""
    stats = {}
    for r in runs:
        for m, name, sign, count in v1.METRICS:
            stats[(r, name)] = (sign,) + v1.cell_stats(A[r], B[r], m, sign, count)
    order = sorted(stats, key=lambda c: stats[c][1])
    rejected, M = set(), len(order)
    for i, c in enumerate(order):
        if stats[c][1] <= v1.ALPHA / (M - i):
            rejected.add(c)
        else:
            break
    return stats, rejected


def compare(base, new, nulls, n, k):
    runs = v1.RUNS
    if os.environ.get('MAPGATE_SYNTH_ONLY') == '1':
        prefixes = [base, new] + nulls
        runs = ['synth']
        if not all(present(p, n, 'synth') for p in prefixes):
            print(f'synth only: missing synth seeds among s0..s{n-1} of {", ".join(prefixes)}'); return 2
        skipped = [r for r in v1.RUNS if r not in runs]
        print(f'SYNTH ONLY (MAPGATE_SYNTH_ONLY=1): the real-recording check is skipped; judged: '
              f'{", ".join(runs)} ({len(runs) * len(v1.METRICS)} cells); not judged: {", ".join(skipped) or "none"}')
    A, miss = load(base, n, runs)
    B, miss2 = load(new, n, runs)
    N = []
    for p in nulls:
        d, m = load(p, n, runs)
        if d is None:
            print(f'{p}: missing {m} seeds among s0..s{n-1}'); return 2
        N.append(d)
    if A is None or B is None:
        print(f'missing {miss or miss2} seeds among s0..s{n-1} of {base} or {new}'); return 2
    stats, rejected = judge(A, B, runs)
    rng = np.random.default_rng(0)
    print(f'gate v2: {new} vs {base}, {n} seeds a side paired by noise seed, nulls {",".join(nulls)}; '
          f'a cell fails only beyond both the seed spread (v1: Holm over {len(stats)} cells at {v1.ALPHA}; '
          f'second-worst <= base second-worst + {k} * 1.4826 MAD) and the null spread')
    verdict = True
    for r in runs:
        parts = []
        for m, name, sign, count in v1.METRICS:
            _, p, worst, bsd, base_worst, mean, t = stats[(r, name)]
            d = sign * (B[r][:, m] - A[r][:, m])
            bs = np.array([d[rng.integers(0, n, n)].mean() for _ in range(4000)])
            lo, hi = np.percentile(bs, [2.5, 97.5])
            null_d = [mean_diff(A, X, r, m, sign) for X in N]
            null_w = [second_worst(X, r, m, sign) for X in N]
            band = max(0.0, max(null_d))
            null_tail = max(null_w) if sign > 0 else min(null_w)
            bound = base_worst + k * bsd if sign > 0 else base_worst - k * bsd
            med_fail = (r, name) in rejected and mean > band
            tail_fail = beyond(worst, bound, sign) and beyond(worst, null_tail, sign)
            verdict &= not (med_fail or tail_fail)
            flag = ' FAIL-MEDIAN' if med_fail else (' (v1-rejected, within null)' if (r, name) in rejected else '')
            tflag = ' FAIL-TAIL' if tail_fail else (' (v1-out, within null)' if beyond(worst, bound, sign) else '')
            parts.append(
                f"{name}: med {np.median(A[r][:, m]):.4g}->{np.median(B[r][:, m]):.4g}, worse-by {mean:+.3g} "
                f"[seed CI {lo:+.3g}..{hi:+.3g}, p {p:.3f}; null {min(null_d):+.3g}..{max(null_d):+.3g}]{flag}; "
                f"2nd-worst {worst:.4g} [seed bound {bound:.4g}; null {min(null_w):.4g}..{max(null_w):.4g}]{tflag}")
        print(f'{r:8} ' + ' | '.join(parts))
    print('VERDICT', 'PASS' if verdict else 'FAIL')
    return 0 if verdict else 1


if __name__ == '__main__':
    a = sys.argv[1:]
    if len(a) < 2 or '--nulls' not in a:
        print(__doc__); sys.exit(2)
    nulls = a[a.index('--nulls') + 1].split(',')
    n = int(a[a.index('--seeds') + 1]) if '--seeds' in a else 10
    k = float(a[a.index('--k') + 1]) if '--k' in a else v1.CALIBRATION['k']
    sys.exit(compare(a[0], a[1], nulls, n, k))
