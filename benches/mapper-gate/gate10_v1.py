# Gate v1, frozen 2026-11-06 (judging logic as used until then; only the input paths and the scoring
# import changed for the repo, see GATE-CHANGES.md). The mapper gate: 20 noise seeds a side, calibrated (user decision 2026-10-31; one tool, the name kept).
#   python3 -I gate10_v1.py BASE NEW [--seeds N] [--k K]   judge NEW_s0..s(N-1) against BASE_s0..s(N-1) (N = 20)
#   python3 -I gate10_v1.py --selfcheck PREFIX M [SPLITS]   identical-build false-fail rate against k, from
#        random N/N splits of PREFIX's M seeds of one build (M = 2N: seeds s0..s(M-1)), plus a bootstrap check.
# Runs: all, off400, off1200, t300, synth. Metrics per run: posed frames (higher is better), jumps (lower), error cm
# (lower; real = refined vs the offline path, synth = live ATE vs ground truth, scored as score.py) = 15 cells.
# NEW passes when, in every cell:
#  - median: the paired differences NEW_sK - BASE_sK (worse > 0) are not significantly worse: one-sided paired
#    t-test per cell (p = 1 when every difference is 0), Holm-corrected over the 15 cells at family-wise 0.05;
#  - worst case (tail): NEW's second-worst seed <= BASE's second-worst + K * BASE's robust scale over its N seeds
#    (posed: second-lowest >= second-lowest - K scale); scale = 1.4826 * MAD (the SD of a normal sample), floored
#    at 1 for counts (posed, jumps). The second-worst seed and the MAD keep a single rare seed (a 1-in-40 event of
#    the base build itself, e.g. all-tags posed 1967 against 1979, room error 1.21 cm against 0.85) from deciding
#    the cell; the plain worst + K SD form needs K ~ 13 for 5% false fails (2026-10-31), where its bounds mean
#    nothing (off1200 posed >= 931, t300 error <= 36 cm).
# K is calibrated with --selfcheck so that an identical build fails the whole rule (medians + tail) in <= 5% of
# random 20/20 splits of a 40-seed sample of one build. Bootstrap draws (with replacement) are printed too, but they
# overstate the false fails of an order statistic (a rare seed drawn twice becomes the second-worst).
# Calibration 2026-10-31: see CALIBRATION. The relocalisation (TF/TL/WM/WF), turnaway (tagless max) and room
# ground-truth checks are separate hard checks. Exit status 0 = PASS.
import sys, os, math, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import score as _score
RUNS_DIR = os.environ.get('MAPGATE_RUNS', 'runs')  # PREFIX_sK_RUN.json files (run.sh writes them)
RUNS = ['all', 'off400', 'off1200', 't300', 'synth']
METRICS = [(0, 'posed', -1, True), (1, 'jumps', 1, True), (2, 'err', 1, False)]  # index, name, worse sign, count
ALPHA = 0.05
K_DEFAULT = None  # set from the calibration below
# --selfcheck DB40 40 4000 (dev b9aa2575: D29 s0-4 + its rebuilds' s5-39, identical outputs at seed 0), 2026-10-31:
# whole-rule false fails over 4000 random 20/20 splits: k 3 8.7%, 3.25 5.5%, 3.5 3.6%, 4 2.0%; medians alone 1.2%.
CALIBRATION = {'k': 3.5, 'false_fail': 0.036, 'prefix': 'DB40', 'splits': 4000}

def betacf(a, b, x):
    # Continued fraction of the incomplete beta (Lentz).
    tiny, qab, qap, qam = 1e-300, a + b, a + 1.0, a - 1.0
    c, d = 1.0, 1.0 - qab * x / qap
    d = 1.0 / (d if abs(d) > tiny else tiny)
    h = d
    for m in range(1, 300):
        m2 = 2 * m
        aa = m * (b - m) * x / ((qam + m2) * (a + m2))
        d = 1.0 + aa * d; d = 1.0 / (d if abs(d) > tiny else tiny)
        c = 1.0 + aa / c; c = c if abs(c) > tiny else tiny
        h *= d * c
        aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2))
        d = 1.0 + aa * d; d = 1.0 / (d if abs(d) > tiny else tiny)
        c = 1.0 + aa / c; c = c if abs(c) > tiny else tiny
        de = d * c; h *= de
        if abs(de - 1.0) < 1e-14:
            break
    return h

def betai(a, b, x):
    if x <= 0.0: return 0.0
    if x >= 1.0: return 1.0
    bt = math.exp(math.lgamma(a + b) - math.lgamma(a) - math.lgamma(b) + a * math.log(x) + b * math.log(1.0 - x))
    if x < (a + 1.0) / (a + b + 2.0):
        return bt * betacf(a, b, x) / a
    return 1.0 - bt * betacf(b, a, 1.0 - x) / b

def t_sf(t, df):
    """P(T > t) for Student t with df degrees of freedom."""
    if math.isinf(t): return 0.0 if t > 0 else 1.0
    p = 0.5 * betai(df / 2.0, 0.5, df / (df + t * t))
    return p if t > 0 else 1.0 - p

def scores(prefix, run, seeds):
    score = _score.synth if run == 'synth' else _score.real
    out = []
    for k in seeds:
        f = os.path.join(RUNS_DIR, f'{prefix}_s{k}_{run}.json')
        out.append(score(f) if os.path.exists(f) else None)
    return out

def cell_stats(A, B, m, sign, count):
    """(p one-sided worse, worst, bound_sd, base_worst, mean diff (worse > 0), t)."""
    n = len(A)
    d = sign * (B[:, m] - A[:, m])
    mean, sd = d.mean(), d.std(ddof=1)
    if np.all(d == 0):
        p, t = 1.0, 0.0
    elif sd == 0:
        p, t = (0.0, math.inf) if mean > 0 else (1.0, -math.inf)
    else:
        t = mean / (sd / math.sqrt(n)); p = t_sf(t, n - 1)
    a = A[:, m]
    bsd = 1.4826 * float(np.median(np.abs(a - np.median(a))))
    bsd = max(bsd, 1.0) if count else max(bsd, 1e-9)
    sa, sb = np.sort(a), np.sort(B[:, m])
    # The tail statistic: the second-worst seed.
    if sign > 0:
        worst, base_worst = sb[-2], sa[-2]
    else:
        worst, base_worst = sb[1], sa[1]
    return p, worst, bsd, base_worst, mean, t

def judge(Adict, Bdict):
    """Per-cell stats and the Holm rejections: ({(run, name): stats}, set of rejected cells)."""
    stats = {}
    for r in RUNS:
        for m, name, sign, count in METRICS:
            stats[(r, name)] = (sign,) + cell_stats(Adict[r], Bdict[r], m, sign, count)
    # Holm step-down over all cells.
    order = sorted(stats, key=lambda c: stats[c][1])
    rejected, M = set(), len(order)
    for i, c in enumerate(order):
        if stats[c][1] <= ALPHA / (M - i):
            rejected.add(c)
        else:
            break
    return stats, rejected

def worst_ok(st, k):
    sign, p, worst, bsd, base_worst, mean, t = st
    return worst <= base_worst + k * bsd if sign > 0 else worst >= base_worst - k * bsd

def passes(Adict, Bdict, k):
    stats, rejected = judge(Adict, Bdict)
    return not rejected and all(worst_ok(st, k) for st in stats.values())

def compare(base, new, n, k):
    A, B = {}, {}
    for r in RUNS:
        a, b = scores(base, r, range(n)), scores(new, r, range(n))
        if any(x is None for x in a + b):
            print(f'{r}: missing seeds among s0..s{n-1} of {base} or {new}'); return 2
        A[r], B[r] = np.array(a, float), np.array(b, float)
    stats, rejected = judge(A, B)
    rng = np.random.default_rng(0)
    print(f'gate: {new} vs {base}, {n} seeds a side paired by noise seed; medians: one-sided paired t, Holm over '
          f'{len(stats)} cells at {ALPHA}; second-worst <= base second-worst + {k} * 1.4826 MAD (counts: >= 1)')
    verdict = not rejected
    for r in RUNS:
        parts = []
        for m, name, sign, count in METRICS:
            st = stats[(r, name)]
            _, p, worst, bsd, base_worst, mean, t = st
            d = sign * (B[r][:, m] - A[r][:, m])
            bs = np.array([d[rng.integers(0, n, n)].mean() for _ in range(4000)])
            lo, hi = np.percentile(bs, [2.5, 97.5])
            wok = worst_ok(st, k)
            verdict &= wok
            bound = base_worst + k * bsd if sign > 0 else base_worst - k * bsd
            parts.append(f"{name}: med {np.median(A[r][:, m]):.4g}->{np.median(B[r][:, m]):.4g}, worse-by {mean:+.3g} "
                         f"(CI {lo:+.3g}..{hi:+.3g}, t {t:+.2f}, p {p:.3f}{' REJECTED' if (r, name) in rejected else ''}); "
                         f"2nd-worst {worst:.4g} vs bound {bound:.4g}{'' if wok else ' OUT'}")
        print(f'{r:8} ' + ' | '.join(parts))
    print('VERDICT', 'PASS' if verdict else 'FAIL')
    return 0 if verdict else 1

def selfcheck(prefix, total, splits):
    n = total // 2
    data = {}
    for r in RUNS:
        v = scores(prefix, r, range(total))
        if any(x is None for x in v):
            print(f'{prefix}: {r} lacks some of seeds 0..{total-1}'); return 2
        data[r] = np.array(v, float)
    ks = [x / 4 for x in range(0, 81)]
    rng = np.random.default_rng(1)
    def rates(draw):
        med_fail = 0
        fails = np.zeros(len(ks))
        need = []  # per split, the smallest k at which the worst checks pass (inf if the medians fail)
        for _ in range(splits):
            Ad, Bd = draw()
            stats, rejected = judge(Ad, Bd)
            if rejected:
                med_fail += 1; need.append(math.inf); continue
            kmin = 0.0
            for st in stats.values():
                sign, p, worst, bsd, base_worst, mean, t = st
                excess = (worst - base_worst) if sign > 0 else (base_worst - worst)
                kmin = max(kmin, excess / bsd if bsd > 0 else (math.inf if excess > 0 else 0.0))
            need.append(kmin)
        need = np.array(need)
        return med_fail / splits, [(k, float(np.mean(need > k))) for k in ks]
    def split():
        idx = rng.permutation(total)
        return ({r: data[r][idx[:n]] for r in RUNS}, {r: data[r][idx[n:2 * n]] for r in RUNS})
    def boot():
        return ({r: data[r][rng.integers(0, total, n)] for r in RUNS}, {r: data[r][rng.integers(0, total, n)] for r in RUNS})
    for label, draw in [(f'random {n}/{n} splits', split), (f'bootstrap {n}+{n} draws', boot)]:
        med, curve = rates(draw)
        chosen = next((k for k, f in curve if f <= 0.05), None)
        print(f'selfcheck {prefix} ({total} seeds of one build), {splits} {label}: medians alone fail {100*med:.1f}%')
        print('  k: ' + ' '.join(f'{k:g}:{100*f:.1f}%' for k, f in curve if k in (0, 1, 2, 2.5, 3, 3.25, 3.5, 3.75, 4, 5, 6, 8, 10, 15, 20)))
        print(f'  smallest k with whole-rule false-fail <= 5%: {chosen}')
    return 0

if __name__ == '__main__':
    a = sys.argv[1:]
    if a and a[0] == '--selfcheck':
        sys.exit(selfcheck(a[1], int(a[2]), int(a[3]) if len(a) > 3 else 2000))
    n = int(a[a.index('--seeds') + 1]) if '--seeds' in a else 20
    k = float(a[a.index('--k') + 1]) if '--k' in a else CALIBRATION.get('k', K_DEFAULT)
    if k is None:
        print('no calibrated k: run --selfcheck and record it in CALIBRATION, or pass --k'); sys.exit(2)
    sys.exit(compare(a[0], a[1], n, k))
