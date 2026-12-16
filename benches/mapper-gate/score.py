"""Scores of one live_map_replay output for the mapper gate.

  real(path)  -> (posed frames, jumps, median error cm): the recording runs. The error is the
                 refined path against the offline path (`smoothed` in $MAPGATE_REF).
  synth(path) -> (posed frames, jumps over 10 cm, live ATE median cm): the synth scene
                 ($MAPGATE_SYNTH), scored by eval_synth.py (cached next to the run).
"""
import json
import os
import subprocess
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
_OFF = None


def _offline():
    global _OFF
    if _OFF is None:
        ref = os.environ.get('MAPGATE_REF')
        if not ref:
            sys.exit('set MAPGATE_REF to the recording\'s reference map (camera + smoothed path)')
        _OFF = {p['frame']: np.array(p['position']) for p in json.load(open(ref))['smoothed']}
    return _OFF


def real(path):
    off = _offline()
    d = json.load(open(path))
    live = d['live']

    def jump(a, b):
        dd = np.linalg.norm(np.array(b['position']) - np.array(a['position']))
        return dd > 0.25 and dd / max(1, b['frame'] - a['frame']) > 0.1

    j = sum(1 for a, b in zip(live, live[1:]) if jump(a, b))
    e = [np.linalg.norm(np.array(p['position']) - off[p['frame']]) for p in d.get('refined', []) if p['frame'] in off]
    return len(live), j, 100 * float(np.median(e)) if e else float('nan')


def synth(path):
    scene = os.environ.get('MAPGATE_SYNTH')
    if not scene:
        sys.exit('set MAPGATE_SYNTH to the synth scene directory')
    cache = path + '.gt.json'
    if not os.path.exists(cache) or os.path.getmtime(cache) < os.path.getmtime(path):
        subprocess.run([sys.executable, '-I', os.path.join(HERE, 'eval_synth.py'), scene, '--pose', path, '--json', cache],
                       capture_output=True, check=True)
    r = list(json.load(open(cache))['pose'].values())[0]['live']
    return r['posed'], r['jumps_over_10cm'], 100 * r['ate_median_m']
