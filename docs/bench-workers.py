"""Compare fixed and automatic modes of trusted extracted VSIX workers against MATLAB reference files."""
from pathlib import Path
from itertools import permutations
import json
import subprocess
import sys
import tempfile

import numpy as np
from scipy.io import loadmat

here = Path(__file__).resolve().parents[1]/'test'/'perf'
portable, native, references, destination = map(Path, sys.argv[1:])
model = references/'parity'/'mfv_decay.slx'
workers = {'vsix': portable, 'native': native, 'auto': native}
keys = ['matrix', 'large', 'power', 'fourier', 'filtering', 'singular', 'response', 'simulation']
samples = []
for i, order in enumerate(permutations(workers)):
    trial = {}
    for key in order:
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            subprocess.run(['node', here/'worker.cjs', workers[key], out, model, key],
                           check=True, timeout=120)
            trial[key] = json.loads((out/f'{key}.json').read_text())
            for case in keys:
                ref = loadmat(references/'perf'/f'matlab-{case}.mat')['answer']
                actual = (np.array(json.loads((out/f'{key}-simulation.json').read_text()))[:, None]
                          if case == 'simulation' else loadmat(out/f'{key}-{case}.mat')['answer'])
                assert ref.shape == actual.shape and actual.size and np.isfinite(actual).all()
                np.testing.assert_allclose(actual, ref, rtol=2e-7, atol=2e-9)
    samples.append(trial)
    print('Series', i+1, 'checked', flush=True)
cases = {}
for case in ['cold', 'warm', *keys]:
    timings = {}
    for key in workers:
        data = np.array([s[key][case] for s in samples])
        assert data.shape == (6, 11 if case == 'cold' else 31)
        assert np.isfinite(data).all() and (data > 0).all()
        timings[key] = dict(p50=float(np.median(data)), p95=float(np.percentile(data,95)),
                            series=np.median(data, axis=1).tolist())
    ratios = np.array(timings['vsix']['series'])/np.array(timings['native']['series'])
    cases[case] = dict(timings=timings, ratios=ratios.tolist())
    print(case, *(round(t['p50'], 4) for t in timings.values()), 'native wins', int((ratios>1).sum()))
destination.write_text(json.dumps(dict(cases=cases, raw=samples), indent=2)+'\n', encoding='utf-8')
